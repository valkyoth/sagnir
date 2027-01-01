#![no_main]

use libfuzzer_sys::fuzz_target;
use sagnir_object::{HEADER_LEN, parse_object_header, write_object_header};

fuzz_target!(|data: &[u8]| {
    if let Ok(parsed) = parse_object_header(data) {
        let mut out = [0; HEADER_LEN];
        assert_eq!(
            write_object_header(&mut out, parsed.header).map(|tail| tail.len()),
            Ok(0)
        );
        assert_eq!(out, data[..HEADER_LEN]);
        assert_eq!(
            HEADER_LEN + parsed.body.len() + parsed.rest.len(),
            data.len()
        );
    }
});
