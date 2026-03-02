//! Типы ошибок при разборе и записи данных.
//!
//! Все операции библиотеки возвращают [`Result<T, Error>`]. Ошибки делятся на три вида:
//! сбой ввода-вывода, неизвестный формат и ошибка разбора данных.

use std::fmt;

/// Результат операций библиотеки: либо значение, либо наша ошибка.
pub type Result<T> = std::result::Result<T, Error>;

/// Возможные ошибки при работе с форматами.
#[derive(Debug)]
pub enum Error {
    /// Ошибка чтения/записи (файл недоступен, обрыв потока и т.п.).
    Io(std::io::Error),
    /// Указано имя формата, которое мы не поддерживаем.
    UnsupportedFormat(String),
    /// Данные не соответствуют ожидаемому формату (битый заголовок, неверное поле и т.д.).
    Parse(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "ошибка ввода-вывода: {}", e),
            Error::UnsupportedFormat(s) => write!(f, "неподдерживаемый формат: {}", s),
            Error::Parse(s) => write!(f, "ошибка разбора: {}", s),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}
