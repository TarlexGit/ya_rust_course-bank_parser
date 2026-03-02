//! Бинарный формат
//! Каждая запись начинается с 8 байт: магическая подпись `YPBN` (4 байта) и размер тела (4 байта, big-endian).
//! Дальше идут поля подряд, без выравнивания. Многобайтовые числа — big-endian.
//! Структура тела (46 байт минимум + описание):
//! TX_ID(8) TX_TYPE(1) FROM_USER_ID(8) TO_USER_ID(8) AMOUNT(8) TIMESTAMP(8) STATUS(1) DESC_LEN(4) DESCRIPTION(N).
//!
//! Длина поля DESCRIPTION ограничена константой [`MAX_DESCRIPTION_LEN`] (1 MiB) при чтении и записи.

use std::io::{Read, Write};

use crate::error::{Error, Result};
use crate::model::{Record, TxStatus, TxType};
use crate::traits::{ParseRecords, WriteRecords};

/// Магические байты в начале каждой записи (буквы YPBN).
const MAGIC: [u8; 4] = [0x59, 0x50, 0x42, 0x4E];

/// Максимальная длина поля DESCRIPTION в байтах (1 MiB). Защита от битых или вредоносных данных.
pub const MAX_DESCRIPTION_LEN: usize = 1024 * 1024;

/// Парсер/писатель формата YPBank Bin.
pub struct BinFormat;

// --- чтение примитивов (big-endian) ---

fn read_exact<R: Read>(r: &mut R, buf: &mut [u8]) -> Result<()> {
    r.read_exact(buf).map_err(Error::Io)
}

fn read_u32_be<R: Read>(r: &mut R) -> Result<u32> {
    let mut buf = [0u8; 4];
    read_exact(r, &mut buf)?;
    Ok(u32::from_be_bytes(buf))
}

fn read_u64_be<R: Read>(r: &mut R) -> Result<u64> {
    let mut buf = [0u8; 8];
    read_exact(r, &mut buf)?;
    Ok(u64::from_be_bytes(buf))
}

fn read_i64_be<R: Read>(r: &mut R) -> Result<i64> {
    let mut buf = [0u8; 8];
    read_exact(r, &mut buf)?;
    Ok(i64::from_be_bytes(buf))
}

fn read_u8<R: Read>(r: &mut R) -> Result<u8> {
    let mut buf = [0u8; 1];
    read_exact(r, &mut buf)?;
    Ok(buf[0])
}

fn write_all<W: Write>(w: &mut W, buf: &[u8]) -> Result<()> {
    w.write_all(buf).map_err(Error::Io)
}

// --- преобразование enum ↔ байт (по спецификации) ---

fn tx_type_from_byte(b: u8) -> Result<TxType> {
    match b {
        0 => Ok(TxType::Deposit),
        1 => Ok(TxType::Transfer),
        2 => Ok(TxType::Withdrawal),
        _ => Err(Error::Parse(format!(
            "неверный байт типа операции: {:#04x}",
            b
        ))),
    }
}

fn tx_type_to_byte(t: TxType) -> u8 {
    match t {
        TxType::Deposit => 0,
        TxType::Transfer => 1,
        TxType::Withdrawal => 2,
    }
}

fn status_from_byte(b: u8) -> Result<TxStatus> {
    match b {
        0 => Ok(TxStatus::Success),
        1 => Ok(TxStatus::Failure),
        2 => Ok(TxStatus::Pending),
        _ => Err(Error::Parse(format!(
            "неверный байт статуса: {:#04x}",
            b
        ))),
    }
}

fn status_to_byte(s: TxStatus) -> u8 {
    match s {
        TxStatus::Success => 0,
        TxStatus::Failure => 1,
        TxStatus::Pending => 2,
    }
}

// --- одна запись: прочитать / записать ---

/// Прочитать одну запись. Если в начале конец потока (ни одного байта) — возвращаем `Ok(None)`.
/// `record_index` — номер читаемой записи (с 1), используется в сообщениях об ошибках.
fn read_one_record<R: Read>(reader: &mut R, record_index: usize) -> Result<Option<Record>> {
    let ctx = |msg: &str| format!("запись {}: {}", record_index, msg);
    let mut magic_buf = [0u8; 4];
    match reader.read_exact(&mut magic_buf) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(e) => return Err(Error::Io(e)),
    }
    if magic_buf != MAGIC {
        return Err(Error::Parse(ctx(&format!(
            "неверная подпись: ожидалось YPBN ({:02x?}), получено {:02x?}",
            MAGIC, magic_buf
        ))));
    }

    let record_size = read_u32_be(reader)?;

    // фиксированная часть: 8+1+8+8+8+8+1+4 = 46 байт
    if record_size < 46 {
        return Err(Error::Parse(ctx(&format!(
            "размер записи слишком мал: {} (минимум 46 байт)",
            record_size
        ))));
    }

    let tx_id = read_u64_be(reader)?;
    let tx_type = tx_type_from_byte(read_u8(reader)?)
        .map_err(|e| Error::Parse(ctx(&e.to_string())))?;
    let from_user_id = read_u64_be(reader)?;
    let to_user_id = read_u64_be(reader)?;
    let amount = read_i64_be(reader)?;
    let timestamp = read_u64_be(reader)?;
    let status = status_from_byte(read_u8(reader)?)
        .map_err(|e| Error::Parse(ctx(&e.to_string())))?;
    let desc_len = read_u32_be(reader)? as usize;

    if desc_len > MAX_DESCRIPTION_LEN {
        return Err(Error::Parse(ctx(&format!(
            "длина описания {} превышает лимит {} байт",
            desc_len, MAX_DESCRIPTION_LEN
        ))));
    }

    let expected_body = 46 + desc_len;
    if (record_size as usize) != expected_body {
        return Err(Error::Parse(ctx(&format!(
            "размер записи не сходится: в заголовке {} байт, по полям {} (длина описания {})",
            record_size, expected_body, desc_len
        ))));
    }

    let mut desc_buf = vec![0u8; desc_len];
    read_exact(reader, &mut desc_buf)?;
    let description = String::from_utf8(desc_buf)
        .map_err(|e| Error::Parse(ctx(&format!("описание не в UTF-8: {}", e))))?;

    Ok(Some(Record {
        tx_id,
        tx_type,
        from_user_id,
        to_user_id,
        amount,
        timestamp,
        status,
        description,
    }))
}

/// Записать одну запись (заголовок + тело) в writer.
fn write_one_record<W: Write>(writer: &mut W, record: &Record, record_index: usize) -> Result<()> {
    let desc_bytes = record.description.as_bytes();
    let desc_len = desc_bytes.len();
    if desc_len > MAX_DESCRIPTION_LEN {
        return Err(Error::Parse(format!(
            "запись {}: длина описания {} превышает лимит {} байт",
            record_index, desc_len, MAX_DESCRIPTION_LEN
        )));
    }
    let desc_len = desc_len as u32;
    let body_size: u32 = 46 + desc_len;

    write_all(writer, &MAGIC)?;
    write_all(writer, &body_size.to_be_bytes())?;

    write_all(writer, &record.tx_id.to_be_bytes())?;
    write_all(writer, &[tx_type_to_byte(record.tx_type)])?;
    write_all(writer, &record.from_user_id.to_be_bytes())?;
    write_all(writer, &record.to_user_id.to_be_bytes())?;
    write_all(writer, &record.amount.to_be_bytes())?;
    write_all(writer, &record.timestamp.to_be_bytes())?;
    write_all(writer, &[status_to_byte(record.status)])?;
    write_all(writer, &desc_len.to_be_bytes())?;
    write_all(writer, desc_bytes)?;

    Ok(())
}

impl ParseRecords for BinFormat {
    fn parse_from<R: Read>(reader: &mut R) -> Result<Vec<Record>> {
        let mut records = Vec::new();
        while let Some(record) = read_one_record(reader, records.len() + 1)? {
            records.push(record);
        }
        Ok(records)
    }
}

impl WriteRecords for BinFormat {
    fn write_to<W: Write>(records: &[Record], writer: &mut W) -> Result<()> {
        for (i, record) in records.iter().enumerate() {
            write_one_record(writer, record, i + 1)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn sample_records() -> Vec<Record> {
        vec![
            Record {
                tx_id: 1000000000000000,
                tx_type: TxType::Deposit,
                from_user_id: 0,
                to_user_id: 9876543210987654,
                amount: 10000,
                timestamp: 1633036800000,
                status: TxStatus::Success,
                description: "Terminal deposit".to_string(),
            },
            Record {
                tx_id: 2312321321321321,
                tx_type: TxType::Transfer,
                from_user_id: 1231231231231231,
                to_user_id: 9876543210987654,
                amount: -500,
                timestamp: 1633056800000,
                status: TxStatus::Failure,
                description: "User transfer".to_string(),
            },
            Record {
                tx_id: 3213213213213213,
                tx_type: TxType::Withdrawal,
                from_user_id: 9876543210987654,
                to_user_id: 0,
                amount: 100,
                timestamp: 1633066800000,
                status: TxStatus::Pending,
                description: String::new(),
            },
        ]
    }

    #[test]
    fn roundtrip_bin() {
        let records = sample_records();
        let mut buf = Vec::new();
        BinFormat::write_to(&records, &mut buf).expect("write failed");

        let mut cursor = Cursor::new(&buf);
        let parsed = BinFormat::parse_from(&mut cursor).expect("parse failed");

        assert_eq!(records.len(), parsed.len());
        for (orig, read) in records.iter().zip(parsed.iter()) {
            assert_eq!(orig, read);
        }
    }

    #[test]
    fn single_record_roundtrip() {
        let rec = Record {
            tx_id: 42,
            tx_type: TxType::Deposit,
            from_user_id: 0,
            to_user_id: 123,
            amount: 999,
            timestamp: 1700000000000,
            status: TxStatus::Success,
            description: "Hello, YPBank!".to_string(),
        };
        let mut buf = Vec::new();
        write_one_record(&mut buf, &rec, 1).expect("write_one_record");

        assert_eq!(&buf[0..4], &MAGIC);

        let mut cursor = Cursor::new(&buf);
        let parsed = read_one_record(&mut cursor, 1)
            .expect("read_one_record")
            .expect("expected Some(record)");
        assert_eq!(rec, parsed);
    }

    #[test]
    fn empty_input_yields_empty_vec() {
        let data: &[u8] = &[];
        let mut cursor = Cursor::new(data);
        let records = BinFormat::parse_from(&mut cursor).expect("parse empty");
        assert!(records.is_empty());
    }

    #[test]
    fn bad_magic_returns_error() {
        let bad = [0x00, 0x01, 0x02, 0x03, 0x00, 0x00, 0x00, 0x2E];
        let mut cursor = Cursor::new(&bad);
        let err = BinFormat::parse_from(&mut cursor).unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("неверная подпись"),
            "ожидалось сообщение о неверной подписи, получено: {}",
            msg
        );
    }

    #[test]
    fn description_over_limit_rejected() {
        let rec = Record {
            tx_id: 1,
            tx_type: TxType::Deposit,
            from_user_id: 0,
            to_user_id: 1,
            amount: 0,
            timestamp: 0,
            status: TxStatus::Success,
            description: "x".repeat(MAX_DESCRIPTION_LEN + 1),
        };
        let mut buf = Vec::new();
        let err = BinFormat::write_to(&[rec], &mut buf).unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("превышает лимит") && msg.contains("запись 1"),
            "ожидалась ошибка о превышении лимита с контекстом записи, получено: {}",
            msg
        );
    }

    #[test]
    fn empty_description_roundtrip() {
        let rec = Record {
            tx_id: 7,
            tx_type: TxType::Withdrawal,
            from_user_id: 100,
            to_user_id: 0,
            amount: 1,
            timestamp: 1,
            status: TxStatus::Pending,
            description: String::new(),
        };
        let mut buf = Vec::new();
        BinFormat::write_to(&[rec.clone()], &mut buf).expect("write");

        let mut cursor = Cursor::new(&buf);
        let parsed = BinFormat::parse_from(&mut cursor).expect("parse");
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0], rec);
    }
}
