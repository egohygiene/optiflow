// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

// Private compatibility boundary for the timestamp strings already stored in
// Optiflow records. This intentionally preserves Chrono 0.4.45's accepted grammar
// and UTC output; it does not introduce calendar arithmetic or change records.
use time::{Date, Month, OffsetDateTime, Time, UtcOffset};

/// Emit the existing UTC RFC 3339 representation, including a numeric offset.
pub(crate) fn now_rfc3339() -> String {
    format_utc(OffsetDateTime::now_utc())
}

/// Check the legacy record grammar without normalizing or rewriting the input.
///
/// Compatibility includes lowercase t/z, a single ASCII date/time space,
/// arbitrarily long ASCII fractions, U+2212 negative offsets, and second 60 at
/// any otherwise valid local date and time. The latter preserves the previous
/// validity predicate; this function does not establish a real leap-second date.
pub(crate) fn is_rfc3339(value: &str) -> bool {
    legacy_rfc3339(value).is_some()
}

fn legacy_rfc3339(value: &str) -> Option<()> {
    let bytes = value.as_bytes();
    let head = bytes.get(..19)?;
    if head[4] != b'-'
        || head[7] != b'-'
        || !matches!(head[10], b'T' | b't' | b' ')
        || head[13] != b':'
        || head[16] != b':'
    {
        return None;
    }

    // Exactly four unsigned ASCII year digits, including year zero. Calendar
    // validation stays with the maintained library rather than a local calendar.
    let year = i32::from(two_digits(&head[..2])?) * 100 + i32::from(two_digits(&head[2..4])?);
    let month = Month::try_from(two_digits(&head[5..7])?).ok()?;
    Date::from_calendar_date(year, month, two_digits(&head[8..10])?).ok()?;

    let second = two_digits(&head[17..19])?;
    if second > 60 {
        return None;
    }
    Time::from_hms(
        two_digits(&head[11..13])?,
        two_digits(&head[14..16])?,
        second.min(59),
    )
    .ok()?;

    let mut cursor = 19;
    if bytes.get(cursor) == Some(&b'.') {
        cursor += 1;
        let first_digit = cursor;
        while bytes.get(cursor).is_some_and(u8::is_ascii_digit) {
            cursor += 1;
        }
        if cursor == first_digit {
            return None;
        }
    }

    // The validated prefix and fraction are ASCII, so cursor is a UTF-8
    // boundary. Only the historical U+2212 offset sign may be non-ASCII.
    let suffix = value.get(cursor..)?;
    if matches!(suffix, "Z" | "z") {
        return Some(());
    }
    let offset = suffix
        .strip_prefix('+')
        .or_else(|| suffix.strip_prefix('-'))
        .or_else(|| suffix.strip_prefix('\u{2212}'))?
        .as_bytes();
    if offset.len() != 5 || offset[2] != b':' {
        return None;
    }
    if two_digits(&offset[..2])? > 23 || two_digits(&offset[3..])? > 59 {
        return None;
    }
    Some(())
}

fn two_digits(value: &[u8]) -> Option<u8> {
    match value {
        [first, second] if first.is_ascii_digit() && second.is_ascii_digit() => {
            Some((first - b'0') * 10 + (second - b'0'))
        }
        _ => None,
    }
}

// Only this module and its fixed-instant tests format timestamps. The current
// clock has no leap-second representation; legacy leap-second strings remain
// accepted by is_rfc3339 without conversion to an instant.
fn format_utc(value: OffsetDateTime) -> String {
    let utc = value.to_offset(UtcOffset::UTC);
    let year = utc.year();
    let year = if (0..=9999).contains(&year) {
        format!("{year:04}")
    } else {
        // Preserve the old emitter/parser asymmetry for representable negative
        // years: the emitter uses a signed year; the record parser rejects it.
        format!("{year:+05}")
    };
    let nanos = utc.nanosecond();
    let fraction = if nanos == 0 {
        String::new()
    } else if nanos.is_multiple_of(1_000_000) {
        format!(".{:03}", nanos / 1_000_000)
    } else if nanos.is_multiple_of(1_000) {
        format!(".{:06}", nanos / 1_000)
    } else {
        format!(".{nanos:09}")
    };
    format!(
        "{year}-{:02}-{:02}T{:02}:{:02}:{:02}{fraction}+00:00",
        u8::from(utc.month()),
        utc.day(),
        utc.hour(),
        utc.minute(),
        utc.second()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixed(seconds: i64, nanos: u32) -> OffsetDateTime {
        OffsetDateTime::from_unix_timestamp(seconds)
            .unwrap()
            .replace_nanosecond(nanos)
            .unwrap()
    }

    #[test]
    fn accepts_existing_record_timestamp_forms() {
        for value in [
            "0000-02-29T00:00:00Z",
            "0000-01-01T00:00:00+23:59",
            "0001-01-01T00:00:00-23:59",
            "1900-02-28T12:34:60Z",
            "2000-02-29t23:59:60z",
            "2026-12-06 01:02:03Z",
            "2026-12-06T01:02:03.0Z",
            "2026-12-06T01:02:03.12345678901234567890+00:00",
            "2026-12-06T01:02:03-00:00",
            "2026-12-06T01:02:03\u{2212}00:00",
            "2026-12-06T01:02:03\u{2212}23:59",
            "2026-12-06T00:00:60.999999999999999999Z",
            "9999-12-31t23:59:60-23:59",
        ] {
            assert!(is_rfc3339(value), "legacy timestamp rejected: {value:?}");
        }
        let long_fraction = format!("2026-12-06T01:02:03.{}z", "9".repeat(4096));
        assert!(is_rfc3339(&long_fraction));
    }

    #[test]
    fn rejects_timestamp_forms_outside_the_existing_authority_grammar() {
        for value in [
            "",
            "2026-12-06",
            "2026-12-06T01:02:03",
            "+2026-12-06T01:02:03Z",
            "-0001-12-06T01:02:03Z",
            "10000-12-06T01:02:03Z",
            "2026-00-06T01:02:03Z",
            "2026-13-06T01:02:03Z",
            "2026-12-00T01:02:03Z",
            "2026-04-31T01:02:03Z",
            "1900-02-29T01:02:03Z",
            "2026-12-06T24:00:00Z",
            "2026-12-06T01:60:00Z",
            "2026-12-06T01:02:61Z",
            "2026-12-06_01:02:03Z",
            "2026-12-06\t01:02:03Z",
            "2026-12-06\n01:02:03Z",
            "2026-12-06\u{00a0}01:02:03Z",
            "2026-12-06  01:02:03Z",
            " 2026-12-06T01:02:03Z",
            "2026-12-06T01:02:03Z ",
            "2026-12-06T01:02:03Z\n",
            "2026-12-06T01:02:03.Z",
            "2026-12-06T01:02:03,1Z",
            "2026-12-06T01:02:03.\u{ff11}Z",
            "2026-12-06T01:02:03.1_0Z",
            "2026-12-06T01:02:03+24:00",
            "2026-12-06T01:02:03+00:60",
            "2026-12-06T01:02:03+0000",
            "2026-12-06T01:02:03+00",
            "2026-12-06T01:02:03+00:00:00",
            "2026-12-06T01:02:03\u{ff0b}00:00",
            "2026-12-06T01:02:03\u{2013}00:00",
            "2026-12-06T01:02:03Z[UTC]",
            "2026-12-06T01:02:03ZZ",
            "2026-12-06T01:02:03Z\0",
        ] {
            assert!(!is_rfc3339(value), "authority grammar broadened: {value:?}");
        }
    }

    #[test]
    fn emits_numeric_utc_offset_and_legacy_fraction_widths() {
        for (nanos, fraction) in [
            (0, ""),
            (1, ".000000001"),
            (10, ".000000010"),
            (100, ".000000100"),
            (1_000, ".000001"),
            (1_001, ".000001001"),
            (999_999, ".000999999"),
            (1_000_000, ".001"),
            (1_000_001, ".001000001"),
            (100_000_000, ".100"),
            (123_000_000, ".123"),
            (123_400_000, ".123400"),
            (123_456_000, ".123456"),
            (123_456_789, ".123456789"),
            (999_999_999, ".999999999"),
        ] {
            assert_eq!(
                format_utc(fixed(0, nanos)),
                format!("1970-01-01T00:00:00{fraction}+00:00")
            );
        }
        assert_eq!(format_utc(fixed(-1, 0)), "1969-12-31T23:59:59+00:00");
    }

    #[test]
    fn formatting_uses_the_instant_in_utc() {
        let offset = UtcOffset::from_hms(5, 30, 0).unwrap();
        assert_eq!(
            format_utc(fixed(0, 1_000_000).to_offset(offset)),
            "1970-01-01T00:00:00.001+00:00"
        );
    }

    #[test]
    fn preserves_year_zero_and_the_signed_year_emitter_parser_asymmetry() {
        let at = |year| {
            Date::from_calendar_date(year, Month::January, 2)
                .unwrap()
                .with_hms(3, 4, 5)
                .unwrap()
                .assume_utc()
        };
        let zero = format_utc(at(0));
        assert_eq!(zero, "0000-01-02T03:04:05+00:00");
        assert!(is_rfc3339(&zero));
        let negative = format_utc(at(-1));
        assert_eq!(negative, "-0001-01-02T03:04:05+00:00");
        assert!(!is_rfc3339(&negative));
    }
}
