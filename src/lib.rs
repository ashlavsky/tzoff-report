use std::io::{BufRead, BufReader};

pub mod zones;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DstRule {
    None,
    Eu,
    Us,
}

#[derive(Clone, Debug)]
pub struct ZoneSpec {
    pub name: String,
    pub standard: i32,
    pub dst: i32,
    pub rule: DstRule,
}

pub fn zone_specs() -> Vec<ZoneSpec> {
    let reader = BufReader::new(zones::ZONE_TABLE.as_bytes());
    let mut zones = Vec::new();
    for line in reader.lines().map_while(Result::ok) {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() != 4 {
            continue;
        }
        let standard = parts[1].parse::<i32>().unwrap_or(0);
        let dst = parts[2].parse::<i32>().unwrap_or(0);
        let rule = match parts[3] {
            "eu" => DstRule::Eu,
            "us" => DstRule::Us,
            _ => DstRule::None,
        };
        zones.push(ZoneSpec {
            name: parts[0].to_string(),
            standard,
            dst,
            rule,
        });
    }
    zones
}

pub fn find_zone(name: &str) -> Option<ZoneSpec> {
    zone_specs().into_iter().find(|zone| zone.name == name)
}

pub fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        2 => 28,
        _ => 0,
    }
}

pub fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year as i64 - 1 } else { year as i64 };
    let era = (if y >= 0 { y } else { y - 399 }) / 400;
    let yoe = y - era * 400;
    let m = month as i64;
    let d = day as i64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719468;
    let era = (if z >= 0 { z } else { z - 146096 }) / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    (year as i32, m as u32, d as u32)
}

fn weekday_from_days(days: i64) -> i64 {
    (days + 4).rem_euclid(7)
}

pub fn last_sunday(year: i32, month: u32) -> u32 {
    let last = days_in_month(year, month);
    let weekday = weekday_from_days(days_from_civil(year, month, last));
    (last as i64 - weekday) as u32
}

pub fn nth_sunday(year: i32, month: u32, n: u32) -> u32 {
    let first = weekday_from_days(days_from_civil(year, month, 1));
    let offset = (7 - first).rem_euclid(7);
    1 + offset as u32 + (n - 1) * 7
}

fn timestamp_utc(year: i32, month: u32, day: u32, hour: i64) -> i64 {
    days_from_civil(year, month, day) * 86400 + hour * 3600
}

fn year_from_timestamp(ts: i64) -> i32 {
    civil_from_days(ts.div_euclid(86400)).0
}

pub fn dst_active(rule: DstRule, ts: i64) -> bool {
    match rule {
        DstRule::None => false,
        DstRule::Eu => {
            let year = year_from_timestamp(ts);
            let start = timestamp_utc(year, 3, last_sunday(year, 3), 1);
            let end = timestamp_utc(year, 10, last_sunday(year, 10), 1);
            ts >= start && ts < end
        }
        DstRule::Us => {
            let year = year_from_timestamp(ts);
            let start = timestamp_utc(year, 3, nth_sunday(year, 3, 2), 7);
            let end = timestamp_utc(year, 11, nth_sunday(year, 11, 1), 6);
            ts >= start && ts < end
        }
    }
}

pub fn parse_instant(input: &str) -> Result<i64, String> {
    if !input.is_ascii() {
        return Err("instant must be ASCII".to_string());
    }
    if input.len() != 17 {
        return Err("expected YYYY-MM-DDTHH:MMZ".to_string());
    }
    let bytes = input.as_bytes();
    if bytes[4] != b'-' || bytes[7] != b'-' || bytes[10] != b'T' || bytes[13] != b':' || bytes[16] != b'Z' {
        return Err("expected YYYY-MM-DDTHH:MMZ".to_string());
    }
    let year = input[0..4].parse::<i32>().map_err(|_| "bad year".to_string())?;
    let month = input[5..7].parse::<u32>().map_err(|_| "bad month".to_string())?;
    let day = input[8..10].parse::<u32>().map_err(|_| "bad day".to_string())?;
    let hour = input[11..13].parse::<u32>().map_err(|_| "bad hour".to_string())?;
    let minute = input[14..16].parse::<u32>().map_err(|_| "bad minute".to_string())?;
    if month < 1 || month > 12 {
        return Err("month out of range".to_string());
    }
    if day < 1 || day > days_in_month(year, month) {
        return Err("day out of range".to_string());
    }
    if hour > 23 {
        return Err("hour out of range".to_string());
    }
    if minute > 59 {
        return Err("minute out of range".to_string());
    }
    Ok(days_from_civil(year, month, day) * 86400 + hour as i64 * 3600 + minute as i64 * 60)
}

pub fn offset_minutes(name: &str, ts: i64) -> Result<i32, String> {
    let zone = find_zone(name).ok_or_else(|| format!("unknown zone: {name}"))?;
    let mut offset = zone.standard;
    if dst_active(zone.rule, ts) {
        offset += zone.dst;
    }
    Ok(offset)
}

pub fn format_offset(minutes: i32) -> String {
    let sign = if minutes < 0 { '-' } else { '+' };
    let total = minutes.abs();
    format!("{sign}{:02}:{:02}", total / 60, total % 60)
}

pub const USAGE: &str = "Usage: tzoff <ZONE> --at <INSTANT>\n       tzoff --list\n       tzoff --help\n";

pub fn run<I: Iterator<Item = String>>(args: I) -> i32 {
    let args: Vec<String> = args.collect();
    if args.is_empty() {
        eprint!("{USAGE}");
        return 2;
    }
    if args[0] == "--help" {
        print!("{USAGE}");
        return 0;
    }
    if args[0] == "--list" {
        for zone in zone_specs() {
            println!("{}", zone.name);
        }
        return 0;
    }
    let zone = &args[0];
    let mut at: Option<String> = None;
    let mut index = 1;
    while index < args.len() {
        match args[index].as_str() {
            "--at" => {
                index += 1;
                if index >= args.len() {
                    eprintln!("missing value for --at");
                    return 2;
                }
                at = Some(args[index].clone());
            }
            "--help" => {
                print!("{USAGE}");
                return 0;
            }
            other => {
                eprintln!("unexpected argument: {other}");
                return 2;
            }
        }
        index += 1;
    }
    let Some(at) = at else {
        eprintln!("missing --at");
        return 2;
    };
    match parse_instant(&at) {
        Ok(ts) => match offset_minutes(zone, ts) {
            Ok(offset) => {
                println!("{}\t{}", zone, format_offset(offset));
                0
            }
            Err(err) => {
                eprintln!("{err}");
                2
            }
        },
        Err(err) => {
            eprintln!("invalid instant: {err}");
            2
        }
    }
}
