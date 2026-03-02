# bank_parser

Workspace для парсинга и конвертации данных YPBank (CSV, Text, Bin).

## Подготовка данных

Предварительно подготовьте деррикторию с данными, например по пути: `../data_examples/Примеры_файлов/`

## Крейты

- **ypbanklib** — библиотека: трейты парсинга/записи (`ParseRecords`, `WriteRecords`), модель `Record`, форматы `csv`, `text`, `bin` (bin — заглушка).
- **ypbankconverter** — CLI конвертер: читает файл, выводит в stdout в выбранном формате.
- **ypbankcompare** — CLI сравнение двух файлов записей.

## Сборка и тесты

```bash
cargo build
cargo test
```

## Использование

Бинарники лежат в `target/debug/` (или `target/release/` после `cargo build --release`). Запускать можно так:

**Вариант 1** — через `cargo run` (из корня `bank_parser/`):

```bash
cargo run -p ypbankconverter -- --input <файл> --input-format <csv|text|binary> --output-format <csv|text|binary> > output.txt
```

**Вариант 2** — после `cargo build` вызвать бинарник напрямую:

```bash
./target/debug/ypbankconverter --input <файл> --input-format csv --output-format text > output.txt
```

### Конвертер (вывод в stdout)

```bash
cargo run -p ypbankconverter -- --input ../data_examples/Примеры_файлов/records_example.csv --input-format csv --output-format csv > output.txt
```

### Сравнение

```bash
cargo run -p ypbankcompare -- --file1 records1.csv --format1 csv --file2 records2.txt --format2 text
```

## Форматы

- **YPBankCsv** — таблица с заголовком (TX_ID, TX_TYPE, FROM_USER_ID, TO_USER_ID, AMOUNT, TIMESTAMP, STATUS, DESCRIPTION).
- **YPBankText** — ключ: значение, блоки разделены пустой строкой, комментарии `#`.
- **YPBankBin** — бинарный формат (реализация — заглушка).

### Примеры запуска

Примеры запуска конвертаций в текст

#### csv -> txt (алиас работает)

    cargo run -p ypbankconverter -- --input ../data_examples/Примеры_файлов/records_example.csv --input-format csv --output-format txt > output.txt

#### text -> csv

    cargo run -p ypbankconverter -- --input ../data_examples/Примеры_файлов/records_example.txt --input-format text --output-format csv > output.txt

#### сравнение csv и text

сравнение с примерами в дериктории выше

    cargo run -p ypbankcompare -- --file1 ../data_examples/Примеры_файлов/records_example.csv --format1 csv --file2 ../data_examples/Примеры_файлов/records_example.txt --format2 text

сравнение со сгенерироваными (после предыдущих команд)

    cargo run -p ypbankcompare -- --file1 ./output.csv --format1 csv --file2 ./output.txt --format2 text