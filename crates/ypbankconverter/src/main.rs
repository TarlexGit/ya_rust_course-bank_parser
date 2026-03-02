//! ypbankconverter: convert between YPBank formats, output to stdout.

use std::fs::File;
use std::io::{BufReader, BufWriter, Write};

use ypbanklib::{parse_records, write_records, Format};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const USAGE: &str = "\
Usage: ypbankconverter --input <file> --input-format <fmt> --output-format <fmt>

Formats: csv, text (txt), binary (bin)

Example:
  ypbankconverter --input data.csv --input-format csv --output-format text > out.txt";

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{}", USAGE);
        return Ok(());
    }

    let (input_path, input_fmt, output_fmt) = parse_args(&args)?;

    let file =
        File::open(&input_path).map_err(|e| format!("Cannot open '{}': {}", input_path, e))?;
    let mut reader = BufReader::new(file);

    let records =
        parse_records(input_fmt, &mut reader).map_err(|e| format!("Parse error: {}", e))?;

    let stdout = std::io::stdout();
    let mut writer = BufWriter::new(stdout.lock());
    write_records(output_fmt, &records, &mut writer)
        .map_err(|e| format!("Write error: {}", e))?;
    writer.flush()?;

    Ok(())
}

fn parse_args(args: &[String]) -> Result<(String, Format, Format)> {
    let mut input = None;
    let mut input_format = None;
    let mut output_format = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--input" => {
                i += 1;
                input = args.get(i).cloned();
                i += 1;
            }
            "--input-format" => {
                i += 1;
                if let Some(s) = args.get(i) {
                    input_format = Some(Format::from_str(s).map_err(|e| e.to_string())?);
                }
                i += 1;
            }
            "--output-format" => {
                i += 1;
                if let Some(s) = args.get(i) {
                    output_format = Some(Format::from_str(s).map_err(|e| e.to_string())?);
                }
                i += 1;
            }
            _ => i += 1,
        }
    }

    let input = input.ok_or(format!("Missing --input <path>\n\n{}", USAGE))?;
    let input_fmt =
        input_format.ok_or(format!("Missing --input-format <csv|text|binary>\n\n{}", USAGE))?;
    let output_fmt =
        output_format.ok_or(format!("Missing --output-format <csv|text|binary>\n\n{}", USAGE))?;

    Ok((input, input_fmt, output_fmt))
}
