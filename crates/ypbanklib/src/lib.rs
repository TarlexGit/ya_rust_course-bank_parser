//! Библиотека YPBank: чтение и запись банковских операций в разных форматах.
//!
//! Поддерживаются три формата: CSV (таблица), Text (ключ–значение), Bin (бинарный).
//! Парсеры работают с любым источником, реализующим [`Read`], и пишут в любой приёмник с [`Write`] —
//! это могут быть файлы, stdin/stdout, буферы в памяти и т.д.

pub mod error;
pub mod formats;
pub mod model;
pub mod traits;

pub use error::Error;
pub use formats::{parse_records, write_records, Format};
pub use model::{Record, TxStatus, TxType};
pub use traits::{ParseRecords, WriteRecords};

#[cfg(test)]
mod integration_tests {
    use std::io::Cursor;

    use super::{parse_records, write_records, Format, TxStatus, TxType};

    #[test]
    fn csv_to_text_roundtrip() {
        let csv = "TX_ID,TX_TYPE,FROM_USER_ID,TO_USER_ID,AMOUNT,TIMESTAMP,STATUS,DESCRIPTION\n1,DEPOSIT,0,2,100,1633036800000,SUCCESS,\"pay\"";
        let mut r = Cursor::new(csv);
        let records = parse_records(Format::Csv, &mut r).expect("parse csv");
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].tx_id, 1);
        assert_eq!(records[0].tx_type, TxType::Deposit);
        assert_eq!(records[0].status, TxStatus::Success);

        let mut text_buf = Vec::new();
        write_records(Format::Text, &records, &mut text_buf).expect("write text");
        let text = String::from_utf8(text_buf).expect("utf8");
        assert!(text.contains("TX_ID: 1"));
        assert!(text.contains("DESCRIPTION: \"pay\""));

        let mut text_reader = Cursor::new(text.as_bytes());
        let reparsed = parse_records(Format::Text, &mut text_reader).expect("parse text");
        assert_eq!(records, reparsed);
    }

    #[test]
    fn csv_to_bin_roundtrip() {
        let csv = "TX_ID,TX_TYPE,FROM_USER_ID,TO_USER_ID,AMOUNT,TIMESTAMP,STATUS,DESCRIPTION\n42,WITHDRAWAL,100,0,500,1700000000000,PENDING,\"test desc\"";
        let mut r = Cursor::new(csv);
        let records = parse_records(Format::Csv, &mut r).expect("parse csv");
        assert_eq!(records[0].tx_type, TxType::Withdrawal);
        assert_eq!(records[0].status, TxStatus::Pending);

        let mut bin_buf = Vec::new();
        write_records(Format::Bin, &records, &mut bin_buf).expect("write bin");

        let mut bin_reader = Cursor::new(&bin_buf);
        let reparsed = parse_records(Format::Bin, &mut bin_reader).expect("parse bin");
        assert_eq!(records, reparsed);
    }

    #[test]
    fn text_to_csv_roundtrip() {
        let text = "TX_ID: 7\nTX_TYPE: TRANSFER\nFROM_USER_ID: 10\nTO_USER_ID: 20\nAMOUNT: 999\nTIMESTAMP: 1633036800000\nSTATUS: SUCCESS\nDESCRIPTION: \"hello world\"\n";
        let mut r = Cursor::new(text);
        let records = parse_records(Format::Text, &mut r).expect("parse text");
        assert_eq!(records.len(), 1);

        let mut csv_buf = Vec::new();
        write_records(Format::Csv, &records, &mut csv_buf).expect("write csv");
        let csv_str = String::from_utf8(csv_buf).expect("utf8");
        assert!(csv_str.contains("TRANSFER"));

        let mut csv_reader = Cursor::new(csv_str.as_bytes());
        let reparsed = parse_records(Format::Csv, &mut csv_reader).expect("parse csv");
        assert_eq!(records, reparsed);
    }
}
