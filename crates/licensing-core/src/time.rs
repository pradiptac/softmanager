//! Instant parsing: epoch millis strings or RFC3339 / ISO-8601.

pub fn parse_instant_ms(raw: &str) -> Option<i64> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    if let Ok(n) = s.parse::<i64>() {
        return Some(n);
    }
    parse_rfc3339_ms(s)
}

fn parse_rfc3339_ms(s: &str) -> Option<i64> {
    // 2026-12-13T18:11:33Z / 2026-12-13T18:11:33.123Z / with offset
    let t = s
        .strip_suffix('Z')
        .or_else(|| s.strip_suffix('z'))
        .unwrap_or(s);
    let (datetime, offset_min) = if let Some(i) = t.rfind('+') {
        let off = parse_offset(&t[i..])?;
        (&t[..i], off)
    } else if let Some(i) = t.rfind('-') {
        // distinguish date dashes from timezone
        if i > 10 {
            let off = parse_offset(&t[i..])?;
            (&t[..i], off)
        } else {
            (t, 0)
        }
    } else {
        (t, 0)
    };
    let (date, time) = datetime
        .split_once('T')
        .or_else(|| datetime.split_once(' '))?;
    let mut dp = date.split('-');
    let y: i64 = dp.next()?.parse().ok()?;
    let mo: i64 = dp.next()?.parse().ok()?;
    let d: i64 = dp.next()?.parse().ok()?;
    let (hms, frac) = match time.split_once('.') {
        Some((a, b)) => (a, b),
        None => (time, "0"),
    };
    let mut tp = hms.split(':');
    let h: i64 = tp.next()?.parse().ok()?;
    let mi: i64 = tp.next()?.parse().ok()?;
    let se: i64 = tp.next().unwrap_or("0").parse().ok()?;
    let mut ms: i64 = 0;
    if !frac.is_empty() {
        let digits: String = frac
            .chars()
            .filter(|c| c.is_ascii_digit())
            .take(3)
            .collect();
        if !digits.is_empty() {
            let pad = format!("{digits:0<3}");
            ms = pad.parse().unwrap_or(0);
        }
    }
    let days = days_from_civil(y, mo, d)?;
    let total_ms = (((days * 24 + h) * 60 + mi - offset_min) * 60 + se) * 1000 + ms;
    Some(total_ms)
}

fn parse_offset(raw: &str) -> Option<i64> {
    let sign = if raw.starts_with('+') {
        1
    } else if raw.starts_with('-') {
        -1
    } else {
        return None;
    };
    let rest = &raw[1..];
    let (hh, mm) = if rest.contains(':') {
        let mut p = rest.split(':');
        (
            p.next()?.parse::<i64>().ok()?,
            p.next().unwrap_or("0").parse().ok()?,
        )
    } else if rest.len() >= 2 {
        (
            rest[..2].parse().ok()?,
            if rest.len() >= 4 {
                rest[2..4].parse().ok()?
            } else {
                0
            },
        )
    } else {
        return None;
    };
    Some(sign * (hh * 60 + mm))
}

fn days_from_civil(y: i64, m: i64, d: i64) -> Option<i64> {
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146097 + doe - 719468)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn millis_passthrough() {
        assert_eq!(parse_instant_ms("1700000000000"), Some(1700000000000));
    }

    #[test]
    fn rfc3339_z() {
        let ms = parse_instant_ms("2026-01-01T00:00:00.000Z").unwrap();
        assert!(ms > 1_700_000_000_000);
    }
}
