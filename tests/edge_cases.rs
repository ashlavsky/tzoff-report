use tzoff::{format_offset, offset_minutes, parse_instant};

#[test]
fn formats_signed_offsets() {
    assert_eq!(format_offset(-300), "-05:00");
    assert_eq!(format_offset(330), "+05:30");
}

#[test]
fn rejects_unknown_zone() {
    let ts = parse_instant("2024-01-01T00:00Z").unwrap();
    assert!(offset_minutes("Mars/Olympus", ts).is_err());
}
