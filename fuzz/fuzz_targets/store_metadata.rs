#![no_main]

use libfuzzer_sys::fuzz_target;
use sagnir_store::{
    CONFIG_FILE_MAX, REALM_FILE_MAX, parse_config_toml, parse_realm_toml, write_config_toml,
    write_realm_toml,
};

fuzz_target!(|data: &[u8]| {
    let Ok(input) = core::str::from_utf8(data) else {
        return;
    };
    if let Ok(config) = parse_config_toml(input) {
        let mut output = [0; CONFIG_FILE_MAX];
        let decoded = write_config_toml(config, &mut output)
            .ok()
            .and_then(|len| core::str::from_utf8(&output[..len]).ok())
            .and_then(|text| parse_config_toml(text).ok());
        assert_eq!(decoded, Some(config));
    }
    if let Ok(realm) = parse_realm_toml(input) {
        let mut output = [0; REALM_FILE_MAX];
        let decoded = write_realm_toml(realm, &mut output)
            .ok()
            .and_then(|len| core::str::from_utf8(&output[..len]).ok())
            .and_then(|text| parse_realm_toml(text).ok());
        assert_eq!(decoded, Some(realm));
    }
});
