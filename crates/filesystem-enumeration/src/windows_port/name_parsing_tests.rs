use super::*;
use std::os::windows::ffi::OsStrExt;

fn file_names_buffer(name: &[u16], name_length_override: Option<u32>) -> Vec<u8> {
    let name_length = name_length_override.unwrap_or(size_of_val(name) as u32);
    let mut bytes = vec![0u8; 12];
    bytes[8..12].copy_from_slice(&name_length.to_ne_bytes());
    for word in name {
        bytes.extend_from_slice(&word.to_ne_bytes());
    }
    bytes
}

#[test]
fn parses_unpaired_surrogate_name_without_replacement() {
    let words = [0xD800u16, 0x0066, 0x006C, 0x0070];
    let buffer = file_names_buffer(&words, None);
    let name = parse_file_names_information(&buffer, buffer.len()).expect("name parses");
    assert!(name.to_str().is_none());
    assert_eq!(name.encode_wide().collect::<Vec<_>>(), words);
}

#[test]
fn rejects_truncated_and_malformed_file_names_information() {
    assert_eq!(parse_file_names_information(&[], 0), Err(PortError::Other));
    for (name, declared, information_adjustment) in [
        (&[][..], Some(0u32), None),
        (&[0x0041u16][..], Some(3u32), None),
        (&[0x0041u16, 0x0042][..], Some(4u32), Some(2usize)),
        (&[0x0041u16][..], Some(8u32), None),
    ] {
        let buffer = file_names_buffer(name, declared);
        let information = information_adjustment
            .map(|subtract| buffer.len().saturating_sub(subtract))
            .unwrap_or(buffer.len());
        assert_eq!(
            parse_file_names_information(&buffer, information),
            Err(PortError::Other)
        );
    }

    let valid = file_names_buffer(&[b'o' as u16, b'k' as u16], None);
    assert_eq!(
        parse_file_names_information(&valid, valid.len()).expect("valid name parses"),
        OsStr::new("ok")
    );
}
