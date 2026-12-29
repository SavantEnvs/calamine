// Fuzzes calamine::open_workbook_from_rs::<Xlsx<_>> on an in-memory buffer (no file I/O).
#![no_main]
use calamine::{open_workbook_from_rs, Xlsx, Reader};
use libfuzzer_sys::{fuzz_target, Corpus};
use std::io::Cursor;

fuzz_target!(|data: &[u8]| -> Corpus {
    let mut workbook: Xlsx<_> = match open_workbook_from_rs(Cursor::new(data)) {
        Ok(wb) => wb,
        Err(_) => return Corpus::Reject,
    };
    for name in workbook.sheet_names() {
        if let Ok(range) = workbook.worksheet_range(&name) {
            let (h, w) = range.get_size();
            let _ = h * w;
            let _ = range.used_cells().count();
        }
        if let Ok(formula) = workbook.worksheet_formula(&name) {
            let _ = formula.rows().flat_map(|r| r.iter().filter(|f| !f.is_empty())).count();
        }
        let _ = workbook.merge_cells_by_sheet_name(&name);
        let _ = workbook.hyperlinks_by_sheet_name(&name);
    }
    let _ = workbook.defined_names().len();
    let _ = workbook.pictures().map(|p| p.len());
    if let Ok(Some(vba)) = workbook.vba_project() {
        for module_name in vba.get_module_names() {
            if vba.get_module(module_name).is_ok() {
                for r in vba.get_references() {
                    let _ = r.is_missing();
                }
            }
        }
    }
    Corpus::Keep
});
