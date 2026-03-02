//! Интерфейсы чтения и записи: работа с любым источником и приёмником.
//!
//! Парсеры не привязаны к файлам: им достаточно трейтов [`Read`] и [`Write`] из стандартной
//! библиотеки. Так один и тот же код работает с файлом, stdin, срезом байт и т.д.

use std::io::{Read, Write};

use crate::error::Result;
use crate::model::Record;

/// Чтение списка записей из любого источника с [`Read`] (файл, буфер, сеть и т.п.).
pub trait ParseRecords {
    /// Прочитать и разобрать все записи из `reader`. При ошибке формата возвращается `Err`.
    fn parse_from<R: Read>(reader: &mut R) -> Result<Vec<Record>>;
}

/// Запись списка записей в любой приёмник с [`Write`] (файл, stdout, буфер и т.п.).
pub trait WriteRecords {
    /// Записать все `records` в `writer`.
    fn write_to<W: Write>(records: &[Record], writer: &mut W) -> Result<()>;
}
