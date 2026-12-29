// Fuzzes calamine::vba::VbaProject::new: CFB container, dir-stream decompression, module/reference parsing.
#![no_main]
use calamine::vba::VbaProject;
use libfuzzer_sys::{fuzz_target, Corpus};
use std::io::Cursor;

fuzz_target!(|data: &[u8]| -> Corpus {
    let mut cur = Cursor::new(data);
    let vba = match VbaProject::new(&mut cur) {
        Ok(v) => v,
        Err(_) => return Corpus::Reject,
    };
    for name in vba.get_module_names() {
        let _ = vba.get_module(name);
        let _ = vba.get_module_raw(name);
    }
    for r in vba.get_references() {
        let _ = r.is_missing();
    }
    Corpus::Keep
});
