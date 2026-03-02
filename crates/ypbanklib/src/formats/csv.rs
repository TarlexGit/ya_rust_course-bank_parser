//! Формат CSV: первая строка — заголовок с именами колонок, дальше по одной строке на операцию.
//!
//! Поля в строке разделены запятыми. Описание (DESCRIPTION) всегда в кавычках; внутри кавычек
//! двойная кавычка экранируется удвоением. Порядок колонок задаётся заголовком.

use std::io::{Read, Write};

use crate::error::{Error, Result};
use crate::model::{Record, TxStatus, TxType};
use crate::traits::{ParseRecords, WriteRecords};

/// Парсер/писатель формата YPBank CSV.
pub struct CsvFormat;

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

impl ParseRecords for CsvFormat {
    fn parse_from<R: Read>(reader: &mut R) -> Result<Vec<Record>> {
        let mut buf = String::new();
        reader.read_to_string(&mut buf)?;
        let lines: Vec<&str> = buf.lines().collect();
        if lines.is_empty() {
            return Ok(Vec::new());
        }
        let header = lines[0].trim();
        let col_map = parse_csv_header(header)?;
        let mut records = Vec::new();
        for (line_index, line) in lines.iter().skip(1).enumerate() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            // Нумерация строк с 1; строка 1 — заголовок, данные со строки 2
            let line_number = line_index + 2;
            let record = parse_csv_row(line, &col_map, line_number)?;
            records.push(record);
        }
        Ok(records)
    }
}

impl WriteRecords for CsvFormat {
    fn write_to<W: Write>(records: &[Record], writer: &mut W) -> Result<()> {
        writeln!(
            writer,
            "TX_ID,TX_TYPE,FROM_USER_ID,TO_USER_ID,AMOUNT,TIMESTAMP,STATUS,DESCRIPTION"
        )?;
        for r in records {
            let desc_escaped = escape_csv_field(&r.description);
            writeln!(
                writer,
                "{},{},{},{},{},{},{},{}",
                r.tx_id,
                tx_type_str(r.tx_type),
                r.from_user_id,
                r.to_user_id,
                r.amount,
                r.timestamp,
                status_str(r.status),
                desc_escaped
            )?;
        }
        Ok(())
    }
}

/// Оборачиваем поле в кавычки и экранируем кавычки внутри (стандарт CSV).
fn escape_csv_field(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

/// Индексы колонок по имени (вычисляются из первой строки).
#[derive(Default)]
struct CsvColumns {
    tx_id: Option<usize>,
    tx_type: Option<usize>,
    from_user_id: Option<usize>,
    to_user_id: Option<usize>,
    amount: Option<usize>,
    timestamp: Option<usize>,
    status: Option<usize>,
    description: Option<usize>,
}

fn parse_csv_header(header: &str) -> Result<CsvColumns> {
    let parts: Vec<&str> = header.split(',').map(|s| s.trim()).collect();
    let mut col = CsvColumns::default();
    for (i, name) in parts.iter().enumerate() {
        match *name {
            "TX_ID" => col.tx_id = Some(i),
            "TX_TYPE" => col.tx_type = Some(i),
            "FROM_USER_ID" => col.from_user_id = Some(i),
            "TO_USER_ID" => col.to_user_id = Some(i),
            "AMOUNT" => col.amount = Some(i),
            "TIMESTAMP" => col.timestamp = Some(i),
            "STATUS" => col.status = Some(i),
            "DESCRIPTION" => col.description = Some(i),
            _ => {}
        }
    }
    if col.tx_id.is_none()
        || col.tx_type.is_none()
        || col.from_user_id.is_none()
        || col.to_user_id.is_none()
        || col.amount.is_none()
        || col.timestamp.is_none()
        || col.status.is_none()
        || col.description.is_none()
    {
        return Err(Error::Parse(
            "строка 1: в заголовке CSV не хватает обязательных колонок".to_string(),
        ));
    }
    Ok(col)
}

fn parse_csv_row(line: &str, col: &CsvColumns, line_number: usize) -> Result<Record> {
    let ctx = |msg: &str| format!("строка {}: {}", line_number, msg);
    let fields = parse_csv_line(line).map_err(|e| Error::Parse(ctx(&e.to_string())))?;
    let get = |idx: Option<usize>| idx.and_then(|i| fields.get(i)).map(|s| s.as_str());

    let tx_id = get(col.tx_id)
        .ok_or_else(|| Error::Parse(ctx("нет поля TX_ID")))?
        .parse::<u64>()
        .map_err(|_| Error::Parse(ctx("поле TX_ID не число")))?;
    let tx_type = parse_tx_type(
        get(col.tx_type).ok_or_else(|| Error::Parse(ctx("нет поля TX_TYPE")))?,
    )
    .map_err(|e| Error::Parse(ctx(&e.to_string())))?;
    let from_user_id = get(col.from_user_id)
        .ok_or_else(|| Error::Parse(ctx("нет поля FROM_USER_ID")))?
        .parse::<u64>()
        .map_err(|_| Error::Parse(ctx("поле FROM_USER_ID не число")))?;
    let to_user_id = get(col.to_user_id)
        .ok_or_else(|| Error::Parse(ctx("нет поля TO_USER_ID")))?
        .parse::<u64>()
        .map_err(|_| Error::Parse(ctx("поле TO_USER_ID не число")))?;
    let amount = get(col.amount)
        .ok_or_else(|| Error::Parse(ctx("нет поля AMOUNT")))?
        .parse::<i64>()
        .map_err(|_| Error::Parse(ctx("поле AMOUNT не число")))?;
    let timestamp = get(col.timestamp)
        .ok_or_else(|| Error::Parse(ctx("нет поля TIMESTAMP")))?
        .parse::<u64>()
        .map_err(|_| Error::Parse(ctx("поле TIMESTAMP не число")))?;
    let status = parse_status(
        get(col.status).ok_or_else(|| Error::Parse(ctx("нет поля STATUS")))?,
    )
    .map_err(|e| Error::Parse(ctx(&e.to_string())))?;
    let description = get(col.description)
        .ok_or_else(|| Error::Parse(ctx("нет поля DESCRIPTION")))?
        .to_string();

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

/// Разбить строку CSV на поля с учётом кавычек (запятая внутри кавычек не разделяет).
fn parse_csv_line(line: &str) -> Result<Vec<String>> {
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => {
                fields.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(c),
        }
    }
    fields.push(cur.trim().to_string());
    Ok(fields)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn csv_roundtrip() {
        let csv = "TX_ID,TX_TYPE,FROM_USER_ID,TO_USER_ID,AMOUNT,TIMESTAMP,STATUS,DESCRIPTION\n1000000000000000,DEPOSIT,0,9223372036854775807,100,1633036860000,FAILURE,\"Record number 1\"";
        let mut cur = Cursor::new(csv);
        let records = CsvFormat::parse_from(&mut cur).expect("parse");
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].tx_id, 1000000000000000);
        assert_eq!(records[0].tx_type, TxType::Deposit);
        assert_eq!(records[0].amount, 100);
        assert_eq!(records[0].status, TxStatus::Failure);
        assert_eq!(records[0].description, "Record number 1");

        let mut out = Vec::new();
        CsvFormat::write_to(&records, &mut out).expect("write");
        let out_str = String::from_utf8(out).expect("utf8");
        assert!(out_str.contains("1000000000000000"));
        assert!(out_str.contains("Record number 1"));
    }
}
