//! ypbankcompare: compare two YPBank record files (any supported format).

use std::fs::File;
use std::io::BufReader;

use ypbanklib::{parse_records, Format, Record};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const USAGE: &str = "\
Usage: ypbankcompare --file1 <file> --format1 <fmt> --file2 <file> --format2 <fmt>

Formats: csv, text (txt), binary (bin)

Example:
  ypbankcompare --file1 data.csv --format1 csv --file2 data.bin --format2 binary";

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{}", USAGE);
        return Ok(());
    }

    let (file1, fmt1, file2, fmt2) = parse_args(&args)?;

    let f1 = File::open(&file1).map_err(|e| format!("Cannot open '{}': {}", file1, e))?;
    let records1 = parse_records(fmt1, &mut BufReader::new(f1))
        .map_err(|e| format!("Parse error ({}): {}", file1, e))?;

    let f2 = File::open(&file2).map_err(|e| format!("Cannot open '{}': {}", file2, e))?;
    let records2 = parse_records(fmt2, &mut BufReader::new(f2))
        .map_err(|e| format!("Parse error ({}): {}", file2, e))?;

    match compare_records(&records1, &records2) {
        Ok(()) => {
            println!(
                "The transaction records in '{}' and '{}' are identical.",
                file1, file2
            );
        }
        Err(msg) => {
            eprintln!("{}", msg);
            std::process::exit(1);
        }
    }

    Ok(())
}

fn compare_records(a: &[Record], b: &[Record]) -> std::result::Result<(), String> {
    if a.len() != b.len() {
        return Err(format!(
            "Record count mismatch: {} vs {}",
            a.len(),
            b.len()
        ));
    }
    for (i, (r1, r2)) in a.iter().zip(b.iter()).enumerate() {
        if r1 != r2 {
            return Err(format!(
                "Transaction at index {} does not match:\n  left:  {:?}\n  right: {:?}",
                i, r1, r2
            ));
        }
    }
    Ok(())
}

fn parse_args(args: &[String]) -> Result<(String, Format, String, Format)> {
    let mut file1 = None;
    let mut format1 = None;
    let mut file2 = None;
    let mut format2 = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--file1" => {
                i += 1;
                file1 = args.get(i).cloned();
                i += 1;
            }
            "--format1" => {
                i += 1;
                if let Some(s) = args.get(i) {
                    format1 = Some(Format::from_str(s).map_err(|e| e.to_string())?);
                }
                i += 1;
            }
            "--file2" => {
                i += 1;
                file2 = args.get(i).cloned();
                i += 1;
            }
            "--format2" => {
                i += 1;
                if let Some(s) = args.get(i) {
                    format2 = Some(Format::from_str(s).map_err(|e| e.to_string())?);
                }
                i += 1;
            }
            _ => i += 1,
        }
    }

    let file1 = file1.ok_or(format!("Missing --file1 <path>\n\n{}", USAGE))?;
    let format1 = format1.ok_or(format!("Missing --format1 <csv|text|binary>\n\n{}", USAGE))?;
    let file2 = file2.ok_or(format!("Missing --file2 <path>\n\n{}", USAGE))?;
    let format2 = format2.ok_or(format!("Missing --format2 <csv|text|binary>\n\n{}", USAGE))?;

    Ok((file1, format1, file2, format2))
}
