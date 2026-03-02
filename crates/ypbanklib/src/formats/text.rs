//! Текстовый формат: блоки «ключ: значение», по одному блоку на операцию.
//!
//! Блоки разделяются пустой строкой. Порядок полей внутри блока может быть любым.
//! Строки, начинающиеся с `#`, считаются комментариями и пропускаются.
//! DESCRIPTION пишется в двойных кавычках; внутри кавычки удваиваются.

use std::io::{Read, Write};

use crate::error::{Error, Result};
use crate::model::{Record, TxStatus, TxType};
use crate::traits::{ParseRecords, WriteRecords};

/// Парсер/писатель формата YPBank Text.
pub struct TextFormat;

fn parse_tx_type(s: &str) -> Result<TxType> {
    match s.trim().to_uppercase().as_str() {
        "DEPOSIT" => Ok(TxType::Deposit),
        "TRANSFER" => Ok(TxType::Transfer),
        "WITHDRAWAL" => Ok(TxType::Withdrawal),
        _ => Err(Error::Parse(format!("неизвестный тип операции: {}", s))),
    }
}

fn parse_status(s: &str) -> Result<TxStatus> {
    match s.trim().to_uppercase().as_str() {
        "SUCCESS" => Ok(TxStatus::Success),
        "FAILURE" => Ok(TxStatus::Failure),
        "PENDING" => Ok(TxStatus::Pending),
        _ => Err(Error::Parse(format!("неизвестный статус: {}", s))),
    }
}

fn tx_type_str(t: TxType) -> &'static str {
    match t {
        TxType::Deposit => "DEPOSIT",
        TxType::Transfer => "TRANSFER",
        TxType::Withdrawal => "WITHDRAWAL",
    }
}

fn status_str(s: TxStatus) -> &'static str {
    match s {
        TxStatus::Success => "SUCCESS",
        TxStatus::Failure => "FAILURE",
        TxStatus::Pending => "PENDING",
    }
}

/// Убираем обрамляющие кавычки у DESCRIPTION: "foo" → foo, "" внутри заменяем на ".
fn unquote_description(s: &str) -> String {
    let s = s.trim();
    if s.starts_with('"') && s.ends_with('"') && s.len() >= 2 {
        s[1..s.len() - 1].replace("\"\"", "\"")
    } else {
        s.to_string()
    }
}

impl ParseRecords for TextFormat {
    fn parse_from<R: Read>(reader: &mut R) -> Result<Vec<Record>> {
        let mut records = Vec::new();
        let mut content = String::new();
        reader.read_to_string(&mut content)?;
        let mut current: std::collections::HashMap<String, String> =
            std::collections::HashMap::new();

        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() {
                if !current.is_empty() {
                    let record_index = records.len() + 1;
                    let record = text_block_to_record(&current, record_index)?;
                    records.push(record);
                    current.clear();
                }
                continue;
            }
            if line.starts_with('#') {
                continue;
            }
            if let Some((key, value)) = line.split_once(':') {
                let key = key.trim().to_string();
                let value = value.trim().to_string();
                current.insert(key, value);
            }
        }
        if !current.is_empty() {
            let record_index = records.len() + 1;
            let record = text_block_to_record(&current, record_index)?;
            records.push(record);
        }
        Ok(records)
    }
}

/// Собрать одну запись из накопленной карты ключ→значение (один блок).
fn text_block_to_record(
    m: &std::collections::HashMap<String, String>,
    record_index: usize,
) -> Result<Record> {
    let ctx = |msg: &str| format!("запись {}: {}", record_index, msg);
    let get = |k: &str| {
        m.get(k)
            .map(|s| s.as_str())
            .ok_or_else(|| Error::Parse(ctx(&format!("нет поля {}", k))))
    };
    let tx_id = get("TX_ID")?
        .parse::<u64>()
        .map_err(|_| Error::Parse(ctx("поле TX_ID не число")))?;
    let tx_type = parse_tx_type(get("TX_TYPE")?).map_err(|e| Error::Parse(ctx(&e.to_string())))?;
    let from_user_id = get("FROM_USER_ID")?
        .parse::<u64>()
        .map_err(|_| Error::Parse(ctx("поле FROM_USER_ID не число")))?;
    let to_user_id = get("TO_USER_ID")?
        .parse::<u64>()
        .map_err(|_| Error::Parse(ctx("поле TO_USER_ID не число")))?;
    let amount = get("AMOUNT")?
        .parse::<i64>()
        .map_err(|_| Error::Parse(ctx("поле AMOUNT не число")))?;
    let timestamp = get("TIMESTAMP")?
        .parse::<u64>()
        .map_err(|_| Error::Parse(ctx("поле TIMESTAMP не число")))?;
    let status = parse_status(get("STATUS")?).map_err(|e| Error::Parse(ctx(&e.to_string())))?;
    let description = unquote_description(get("DESCRIPTION")?);

    Ok(Record::new(
        tx_id,
        tx_type,
        from_user_id,
        to_user_id,
        amount,
        timestamp,
        status,
        description,
    ))
}

impl WriteRecords for TextFormat {
    fn write_to<W: Write>(records: &[Record], writer: &mut W) -> Result<()> {
        for (i, r) in records.iter().enumerate() {
            if i > 0 {
                writeln!(writer)?;
            }
            writeln!(writer, "TX_ID: {}", r.tx_id)?;
            writeln!(writer, "TX_TYPE: {}", tx_type_str(r.tx_type))?;
            writeln!(writer, "FROM_USER_ID: {}", r.from_user_id)?;
            writeln!(writer, "TO_USER_ID: {}", r.to_user_id)?;
            writeln!(writer, "AMOUNT: {}", r.amount)?;
            writeln!(writer, "TIMESTAMP: {}", r.timestamp)?;
            writeln!(writer, "STATUS: {}", status_str(r.status))?;
            writeln!(
                writer,
                "DESCRIPTION: \"{}\"",
                r.description.replace('"', "\"\"")
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn text_roundtrip() {
        let text = r#"# Record 1
TX_ID: 1234567890123456
TX_TYPE: DEPOSIT
FROM_USER_ID: 0
TO_USER_ID: 9876543210987654
AMOUNT: 10000
TIMESTAMP: 1633036800000
STATUS: SUCCESS
DESCRIPTION: "Terminal deposit"

TX_ID: 2312321321321321
TIMESTAMP: 1633056800000
STATUS: FAILURE
TX_TYPE: TRANSFER
FROM_USER_ID: 1231231231231231
TO_USER_ID: 9876543210987654
AMOUNT: 1000
DESCRIPTION: "User transfer"
"#;
        let mut cur = Cursor::new(text);
        let records = TextFormat::parse_from(&mut cur).expect("parse");
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].tx_id, 1234567890123456);
        assert_eq!(records[0].tx_type, TxType::Deposit);
        assert_eq!(records[0].description, "Terminal deposit");
        assert_eq!(records[1].tx_type, TxType::Transfer);
        assert_eq!(records[1].status, TxStatus::Failure);

        let mut out = Vec::new();
        TextFormat::write_to(&records, &mut out).expect("write");
        let out_str = String::from_utf8(out).expect("utf8");
        assert!(out_str.contains("TX_ID: 1234567890123456"));
        assert!(out_str.contains("DESCRIPTION: \"Terminal deposit\""));

        let mut cur2 = std::io::Cursor::new(out_str.as_bytes());
        let reparsed = TextFormat::parse_from(&mut cur2).expect("reparse");
        assert_eq!(records.len(), reparsed.len());
        for (a, b) in records.iter().zip(reparsed.iter()) {
            assert_eq!(a, b);
        }
    }
}
