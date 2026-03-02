//! Реализации форматов: CSV, Text, Bin.
//!
//! Каждый формат — отдельный модуль. Здесь общий переключатель по имени формата
//! и функции [`parse_records`] / [`write_records`] для удобного вызова из CLI.

mod bin;
mod csv;
mod text;

pub use bin::BinFormat;
pub use csv::CsvFormat;
pub use text::TextFormat;

use std::io::{Read, Write};

use crate::error::{Error, Result};
use crate::model::Record;
use crate::traits::{ParseRecords, WriteRecords};

/// Поддерживаемые форматы ввода/вывода.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Csv,
    Text,
    Bin,
}

impl Format {
    /// Определить формат по строке (как вводит пользователь в CLI).
    ///
    /// Допустимые значения: `csv`, `text` или `txt`, `bin` или `binary`.
    /// Регистр не важен. При неизвестном значении возвращается ошибка с подсказкой.
    pub fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_lowercase().as_str() {
            "csv" => Ok(Format::Csv),
            "text" | "txt" => Ok(Format::Text),
            "bin" | "binary" => Ok(Format::Bin),
            other => Err(Error::UnsupportedFormat(format!(
                "'{}' (поддерживаются: csv, text, binary)",
                other
            ))),
        }
    }
}

/// Прочитать все записи из `reader` в указанном формате.
///
/// Источником может быть файл, буфер в памяти, stdin и всё, что реализует [`Read`].
/// При ошибке формата в сообщении указывается контекст (номер строки или записи).
///
/// # Пример
///
/// ```
/// use std::io::Cursor;
/// use ypbanklib::{Format, parse_records};
///
/// let csv = "TX_ID,TX_TYPE,FROM_USER_ID,TO_USER_ID,AMOUNT,TIMESTAMP,STATUS,DESCRIPTION\n\
/// 1,DEPOSIT,0,100,500,1633036800000,SUCCESS,\"test\"";
/// let mut reader = Cursor::new(csv);
/// let records = parse_records(Format::Csv, &mut reader).expect("разбор");
/// assert_eq!(records.len(), 1);
/// assert_eq!(records[0].tx_id, 1);
/// ```
pub fn parse_records<R: Read>(format: Format, reader: &mut R) -> Result<Vec<Record>> {
    match format {
        Format::Csv => CsvFormat::parse_from(reader),
        Format::Text => TextFormat::parse_from(reader),
        Format::Bin => BinFormat::parse_from(reader),
    }
}

/// Записать все записи в `writer` в указанном формате.
///
/// Приёмником может быть файл, stdout, буфер в памяти и всё, что реализует [`Write`].
///
/// # Пример
///
/// ```
/// use std::io::Cursor;
/// use ypbanklib::{Format, Record, TxType, TxStatus, write_records};
///
/// let records = vec![
///     Record::new(1, TxType::Deposit, 0, 100, 5000, 1633036800000, TxStatus::Success, "пополнение".into()),
/// ];
/// let mut buf = Vec::new();
/// write_records(Format::Text, &records, &mut buf).expect("запись");
/// let text = String::from_utf8(buf).expect("UTF-8");
/// assert!(text.contains("TX_ID: 1"));
/// ```
pub fn write_records<W: Write>(format: Format, records: &[Record], writer: &mut W) -> Result<()> {
    match format {
        Format::Csv => CsvFormat::write_to(records, writer),
        Format::Text => TextFormat::write_to(records, writer),
        Format::Bin => BinFormat::write_to(records, writer),
    }
}
