// Fuzzes Xlsx styles/number formats and the chrono date/time conversions of every cell.
#![no_main]
use calamine::{open_workbook_from_rs, DataType, Reader, Xlsx};
use libfuzzer_sys::{fuzz_target, Corpus};
use std::io::Cursor;

fuzz_target!(|data: &[u8]| -> Corpus {
    let mut workbook: Xlsx<_> = match open_workbook_from_rs(Cursor::new(data)) {
        Ok(wb) => wb,
        Err(_) => return Corpus::Reject,
    };
    for name in workbook.sheet_names() {
        if let Ok(range) = workbook.worksheet_range(&name) {
            for row in range.rows() {
                for cell in row {
                    let _ = cell.as_datetime();
                    let _ = cell.as_date();
                    let _ = cell.as_time();
                    let _ = cell.as_duration();
                    let _ = cell.as_f64();
                    let _ = cell.as_string();
                }
            }
        }
    }
    let _ = workbook.pictures_with_metadata().len();
    Corpus::Keep
});
