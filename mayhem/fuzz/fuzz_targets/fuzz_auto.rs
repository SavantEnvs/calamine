// Fuzzes calamine::open_workbook_auto_from_rs: format sniffing (zip / CFB) dispatching to every parser.
#![no_main]
use calamine::{open_workbook_auto_from_rs, Reader};
use libfuzzer_sys::{fuzz_target, Corpus};
use std::io::Cursor;

fuzz_target!(|data: &[u8]| -> Corpus {
    let mut workbook = match open_workbook_auto_from_rs(Cursor::new(data)) {
        Ok(wb) => wb,
        Err(_) => return Corpus::Reject,
    };
    for name in workbook.sheet_names() {
        if let Ok(range) = workbook.worksheet_range(&name) {
            let _ = range.used_cells().count();
        }
        let _ = workbook.worksheet_formula(&name);
    }
    let _ = workbook.defined_names().len();
    let _ = workbook.pictures().map(|p| p.len());
    let _ = workbook.vba_project();
    Corpus::Keep
});
