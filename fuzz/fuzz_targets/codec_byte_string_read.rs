#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok((payload, rest)) = sagnir_codec::read_byte_string(data, 4096) {
        let mut buffer = [0; 4096 + sagnir_codec::U64_BYTES];
        let consumed = data.len() - rest.len();
        assert!(sagnir_codec::write_byte_string(&mut buffer[..consumed], payload).is_ok());
        assert_eq!(buffer[..consumed], data[..consumed]);
    }
});
