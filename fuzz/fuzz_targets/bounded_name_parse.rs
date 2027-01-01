#![no_main]

use libfuzzer_sys::fuzz_target;
use sagnir_change::{ChangeTitle, TITLE_MAX_BYTES};

fuzz_target!(|data: &[u8]| {
    if let Ok(input) = core::str::from_utf8(data) {
        let title = ChangeTitle::new(input);
        if let Ok(name) = sagnir_core::BoundedName::new(input) {
            assert_eq!(title.map(ChangeTitle::as_str), Ok(name.as_str()));
        }
        if let Ok(title) = title {
            assert_eq!(title.as_str(), input);
            assert!(!input.is_empty());
            assert!(input.len() <= TITLE_MAX_BYTES);
            assert_eq!(input.trim(), input);
            assert!(!input.chars().any(char::is_control));
        }
    }
});
