use tzoff::{format_offset, offset_minutes, parse_instant, zone_specs};

#[test]
fn parses_epoch() {
    assert_eq!(parse_instant("1970-01-01T00:00Z").unwrap(), 0);
}

#[test]
fn rejects_short_instant() {
    assert!(parse_instant("2024-01-01T00:00").is_err());
}

#[test]
fn berlin_switches_to_summer_time() {
    let before = parse_instant("2024-03-31T00:30Z").unwrap();
    let after = parse_instant("2024-03-31T01:30Z").unwrap();
    assert_eq!(offset_minutes("Europe/Berlin", before).unwrap(), 60);
    assert_eq!(offset_minutes("Europe/Berlin", after).unwrap(), 120);
}

#[test]
fn new_york_switches_to_daylight_time() {
    let before = parse_instant("2024-03-10T06:59Z").unwrap();
    let after = parse_instant("2024-03-10T07:00Z").unwrap();
    assert_eq!(offset_minutes("America/New_York", before).unwrap(), -300);
    assert_eq!(offset_minutes("America/New_York", after).unwrap(), -240);
}

#[test]
fn kolkata_is_half_hour_offset() {
    let ts = parse_instant("2024-01-01T00:00Z").unwrap();
    assert_eq!(offset_minutes("Asia/Kolkata", ts).unwrap(), 330);
    assert_eq!(format_offset(330), "+05:30");
}

#[test]
fn unknown_zone_is_reported() {
    let ts = parse_instant("2024-01-01T00:00Z").unwrap();
    assert!(offset_minutes("Mars/Olympus", ts).is_err());
}

#[test]
fn zone_table_is_not_empty() {
    assert!(zone_specs().len() >= 4);
}
