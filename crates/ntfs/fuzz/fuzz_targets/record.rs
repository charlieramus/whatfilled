//! One file record, and everything stored inside it.
#![no_main]

use libfuzzer_sys::fuzz_target;
use whatfilled_ntfs::{Content, FileName, FileRecord, StandardInfo};

fuzz_target!(|data: &[u8]| {
    let Ok(record) = FileRecord::parse(data) else {
        return;
    };
    assert_eq!(record.bytes.len(), data.len());
    let mut seen = 0;
    for attribute in record.attributes() {
        seen += 1;
        if let Ok(attribute) = attribute
            && let Content::Resident(value) = attribute.content
        {
            let _ = StandardInfo::parse(value);
            let _ = FileName::parse(value);
        }
    }
    // The shortest attribute is 24 bytes, and one error may follow the last.
    assert!(seen <= data.len() / 24 + 1);
});
