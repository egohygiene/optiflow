// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

// Temporary standalone compatibility probe, never a product dependency or
// release test. Materialize this as src/main.rs and the exact reviewed adapter
// as src/timestamp.rs in an isolated Cargo workspace. Python 3 is required only
// to print SHA-256 receipts for the exact compile-time input bytes.
use std::error::Error;
use std::io::Write;
use std::process::{Command, Stdio};

mod adapter {
    include!("timestamp.rs");

    pub(super) fn format_for_parity(value: time::OffsetDateTime) -> String {
        format_utc(value)
    }
}

const MAX_PARSER_CASES: usize = 100_000;
const MAX_FORMATTER_CASES: usize = 60_000;
const SEED: u64 = 0x4f70_7469_666c_6f77;
const NANOS: [u32; 14] = [
    0,
    1,
    10,
    100,
    999,
    1_000,
    1_001,
    999_999,
    1_000_000,
    1_000_001,
    123_000_000,
    123_456_000,
    123_456_789,
    999_999_999,
];

#[derive(Default)]
struct Probe {
    parser_cases: usize,
    formatter_cases: usize,
    mismatches: usize,
    first_mismatches: Vec<String>,
}

impl Probe {
    fn mismatch(&mut self, message: String) {
        self.mismatches += 1;
        if self.first_mismatches.len() < 10 {
            self.first_mismatches.push(message);
        }
    }

    fn parser(&mut self, label: &str, input: &str, expected: Option<bool>) {
        self.parser_cases += 1;
        assert!(self.parser_cases <= MAX_PARSER_CASES, "parser case budget exceeded");
        let old = chrono::DateTime::parse_from_rfc3339(input).is_ok();
        let new = adapter::is_rfc3339(input);
        if old != new || expected.is_some_and(|wanted| old != wanted || new != wanted) {
            self.mismatch(format!(
                "parser {label}: input={} expected={expected:?} chrono={old} adapter={new}",
                preview(input)
            ));
        }
    }

    fn formatter(&mut self, label: &str, seconds: i64, nanos: u32) {
        self.formatter_cases += 1;
        assert!(
            self.formatter_cases <= MAX_FORMATTER_CASES,
            "formatter case budget exceeded"
        );
        let Some(old) = chrono::DateTime::<chrono::Utc>::from_timestamp(seconds, nanos) else {
            self.mismatch(format!(
                "formatter {label}: Chrono rejected seconds={seconds} nanos={nanos}"
            ));
            return;
        };
        let new = match time::OffsetDateTime::from_unix_timestamp(seconds)
            .and_then(|value| value.replace_nanosecond(nanos))
        {
            Ok(value) => value,
            Err(error) => {
                self.mismatch(format!(
                    "formatter {label}: Time rejected seconds={seconds} nanos={nanos}: {error}"
                ));
                return;
            }
        };
        let old = old.to_rfc3339();
        let new = adapter::format_for_parity(new);
        if old != new {
            self.mismatch(format!(
                "formatter {label}: seconds={seconds} nanos={nanos} chrono={old:?} adapter={new:?}"
            ));
        }
    }
}

fn preview(input: &str) -> String {
    let mut characters = input.chars();
    let prefix: String = characters.by_ref().take(100).collect();
    if characters.next().is_some() {
        format!("{prefix:?}...[{} bytes]", input.len())
    } else {
        format!("{input:?}")
    }
}

fn source_hash(label: &str, bytes: &[u8]) -> Result<(), Box<dyn Error>> {
    let mut child = Command::new("python3")
        .args([
            "-I",
            "-c",
            "import hashlib,sys; print(hashlib.sha256(sys.stdin.buffer.read()).hexdigest())",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .ok_or("Python SHA-256 stdin is unavailable")?
        .write_all(bytes)?;
    let output = child.wait_with_output()?;
    if !output.status.success() {
        return Err(format!("Python SHA-256 failed for {label}").into());
    }
    let digest = String::from_utf8(output.stdout)?;
    let digest = digest.trim();
    if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(format!("Python SHA-256 produced an invalid receipt for {label}").into());
    }
    println!("TIMESTAMP_PARITY_SHA256 {label} {digest}");
    Ok(())
}

fn source_receipts() -> Result<(), Box<dyn Error>> {
    source_hash("src/timestamp.rs", include_bytes!("timestamp.rs"))?;
    source_hash("src/main.rs", include_bytes!("main.rs"))?;
    source_hash("Cargo.toml", include_bytes!("../Cargo.toml"))?;
    source_hash("Cargo.lock", include_bytes!("../Cargo.lock"))?;
    Ok(())
}

fn expected_table(probe: &mut Probe) {
    for (input, expected) in [
        ("0000-01-01T00:00:00Z", true),
        ("0000-02-29T00:00:00+23:59", true),
        ("0001-01-01T00:00:00-23:59", true),
        ("1900-02-28T12:34:60Z", true),
        ("2000-02-29t23:59:60z", true),
        ("2026-12-06 01:02:03Z", true),
        ("2026-12-06T01:02:03.0Z", true),
        ("2026-12-06T01:02:03.12345678901234567890Z", true),
        ("2026-12-06T01:02:03-00:00", true),
        ("2026-12-06T01:02:03\u{2212}00:00", true),
        ("2026-12-06T01:02:03\u{2212}23:59", true),
        ("2026-12-06T00:00:60.999999999999999999Z", true),
        ("9999-12-31t23:59:60-23:59", true),
        ("", false),
        ("2026-12-06", false),
        ("2026-12-06T01:02:03", false),
        ("+2026-12-06T01:02:03Z", false),
        ("-0000-12-06T01:02:03Z", false),
        ("-0001-12-06T01:02:03Z", false),
        ("10000-12-06T01:02:03Z", false),
        ("2026-00-06T01:02:03Z", false),
        ("2026-13-06T01:02:03Z", false),
        ("2026-12-00T01:02:03Z", false),
        ("2026-04-31T01:02:03Z", false),
        ("1900-02-29T01:02:03Z", false),
        ("2026-12-06T24:00:00Z", false),
        ("2026-12-06T01:60:00Z", false),
        ("2026-12-06T01:02:61Z", false),
        ("2026-12-06_01:02:03Z", false),
        ("2026-12-06\t01:02:03Z", false),
        ("2026-12-06\n01:02:03Z", false),
        ("2026-12-06\u{00a0}01:02:03Z", false),
        ("2026-12-06  01:02:03Z", false),
        (" 2026-12-06T01:02:03Z", false),
        ("2026-12-06T01:02:03Z ", false),
        ("2026-12-06T01:02:03Z\n", false),
        ("2026-12-06T01:02:03.Z", false),
        ("2026-12-06T01:02:03,1Z", false),
        ("2026-12-06T01:02:03.\u{ff11}Z", false),
        ("2026-12-06T01:02:03.1_0Z", false),
        ("2026-12-06T01:02:03+24:00", false),
        ("2026-12-06T01:02:03+00:60", false),
        ("2026-12-06T01:02:03+0000", false),
        ("2026-12-06T01:02:03+00", false),
        ("2026-12-06T01:02:03+00:00:00", false),
        ("2026-12-06T01:02:03\u{ff0b}00:00", false),
        ("2026-12-06T01:02:03\u{2013}00:00", false),
        ("2026-12-06T01:02:03Z[UTC]", false),
        ("2026-12-06T01:02:03ZZ", false),
        ("2026-12-06T01:02:03Z\0", false),
    ] {
        probe.parser("explicit_expected", input, Some(expected));
    }
}

fn parser_grids(probe: &mut Probe) {
    for year in [0, 1, 4, 100, 400, 1582, 1900, 2000, 2024, 2100, 9999] {
        for month in 0..=13 {
            for day in 0..=32 {
                let input = format!("{year:04}-{month:02}-{day:02}T12:34:56Z");
                probe.parser("calendar_grid", &input, None);
            }
        }
    }
    for hour in 0..=25 {
        for minute in [0, 1, 34, 59, 60, 99] {
            for second in [0, 1, 59, 60, 61, 99] {
                let input = format!("2026-12-06T{hour:02}:{minute:02}:{second:02}Z");
                probe.parser("clock_grid", &input, None);
            }
        }
    }
    for sign in ["+", "-", "\u{2212}"] {
        for hour in 0..=25 {
            for minute in 0..=61 {
                let input = format!("2026-12-06T12:34:60{sign}{hour:02}:{minute:02}");
                probe.parser("offset_grid", &input, None);
            }
        }
    }
    for length in [0, 1, 2, 3, 6, 9, 10, 20, 1024, 4096] {
        for pattern in ["0", "9", "1234567890"] {
            let fraction: String = pattern.chars().cycle().take(length).collect();
            for second in ["03", "60"] {
                for zone in ["Z", "z", "+00:00", "-23:59", "\u{2212}23:59"] {
                    let input = format!("2026-12-06T01:02:{second}.{fraction}{zone}");
                    probe.parser("fraction_grid", &input, None);
                }
            }
        }
    }
    for whitespace in [" ", "\t", "\r", "\n", "\u{00a0}", "\u{2028}", "\0"] {
        probe.parser(
            "leading_whitespace",
            &format!("{whitespace}2026-12-06T01:02:03Z"),
            Some(false),
        );
        probe.parser(
            "trailing_whitespace",
            &format!("2026-12-06T01:02:03Z{whitespace}"),
            Some(false),
        );
    }
}

fn parser_mutations(probe: &mut Probe) {
    // All inputs are fixed synthetic strings. Mutations include every ASCII
    // control at every byte boundary rather than only printable alternatives.
    for seed in [
        "0000-02-29T00:00:00Z",
        "2026-12-06t01:02:03z",
        "2026-12-06 01:02:60+23:59",
        "2026-12-06T01:02:03.1234567890123-00:00",
        "9999-12-31T23:59:60\u{2212}23:59",
    ] {
        for index in 0..seed.len() {
            for replacement in 0..=127_u8 {
                let mut bytes = seed.as_bytes().to_vec();
                bytes[index] = replacement;
                if let Ok(input) = String::from_utf8(bytes) {
                    probe.parser("ascii_byte_mutation", &input, None);
                }
            }
        }
    }
    let seed = "2026-12-06T01:02:03Z";
    for scalar in [
        '\u{2212}',
        '\u{ff0b}',
        '\u{2013}',
        '\u{0660}',
        '\u{ff10}',
        '\u{00a0}',
        '\u{2028}',
    ] {
        for index in 0..=seed.len() {
            let mut input = seed.to_owned();
            input.insert(index, scalar);
            probe.parser("unicode_insertion", &input, None);
        }
    }
}

fn unix_seconds(year: i32, month: time::Month, day: u8, hour: u8, minute: u8, second: u8) -> i64 {
    time::Date::from_calendar_date(year, month, day)
        .unwrap()
        .with_hms(hour, minute, second)
        .unwrap()
        .assume_utc()
        .unix_timestamp()
}

fn formatter_cases(probe: &mut Probe) {
    use time::Month::{December, February, January, March};
    for seconds in [
        -1,
        0,
        1,
        unix_seconds(-9999, January, 1, 0, 0, 0),
        unix_seconds(-1, December, 31, 23, 59, 59),
        unix_seconds(0, February, 29, 0, 0, 0),
        unix_seconds(1, January, 1, 0, 0, 0),
        unix_seconds(1900, March, 1, 0, 0, 0),
        unix_seconds(2000, February, 29, 23, 59, 59),
        unix_seconds(2026, December, 6, 1, 2, 3),
        unix_seconds(9999, December, 31, 23, 59, 59),
    ] {
        for nanos in NANOS {
            probe.formatter("fixed_boundary", seconds, nanos);
        }
    }

    // A deterministic LCG samples the shared representable instant range. It is
    // a finite case selector, not a source of security randomness.
    let minimum = unix_seconds(-9999, January, 1, 0, 0, 0);
    let maximum = unix_seconds(9999, December, 31, 23, 59, 59);
    let span = u64::try_from(maximum - minimum + 1).unwrap();
    let mut state = SEED;
    for _ in 0..4096 {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let seconds = minimum + i64::try_from(state % span).unwrap();
        for nanos in NANOS {
            probe.formatter("seeded_shared_range", seconds, nanos);
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    source_receipts()?;
    println!(
        "TIMESTAMP_PARITY_SCOPE chrono=0.4.45 time=0.3.55 seed={SEED:#018x} parser_limit={MAX_PARSER_CASES} formatter_limit={MAX_FORMATTER_CASES}"
    );
    let mut probe = Probe::default();
    expected_table(&mut probe);
    parser_grids(&mut probe);
    parser_mutations(&mut probe);
    formatter_cases(&mut probe);

    let now = adapter::now_rfc3339();
    probe.parser("current_clock_shape", &now, Some(true));
    if !now.ends_with("+00:00") {
        probe.mismatch("current clock output lacks the numeric UTC suffix".to_owned());
    }
    for message in &probe.first_mismatches {
        eprintln!("TIMESTAMP_PARITY_MISMATCH {message}");
    }
    println!(
        "TIMESTAMP_PARITY_COMPLETE parser_cases={} formatter_cases={} mismatches={}",
        probe.parser_cases, probe.formatter_cases, probe.mismatches
    );
    if probe.mismatches != 0 {
        return Err("timestamp compatibility probe found mismatches".into());
    }
    Ok(())
}
