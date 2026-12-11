use serde_json::value::RawValue;

pub fn or_empty<'a>(value: Option<&&'a RawValue>) -> Option<&'a RawValue> {
    value
        .copied()
        .filter(|raw| !matches!(raw.get(), "false" | "null" | "\"\""))
}

pub fn tostring(raw: &RawValue) -> String {
    if raw.get().starts_with('"') {
        serde_json::from_str(raw.get()).unwrap_or_default()
    } else {
        let mut out = String::new();
        compact(raw, &mut out);
        out
    }
}

fn compact(raw: &RawValue, out: &mut String) {
    let text = raw.get();
    match text.as_bytes().first() {
        Some(b'"') => {
            if let Ok(decoded) = serde_json::from_str::<String>(text) {
                json_string(&decoded, out);
            } else {
                out.push_str(text);
            }
        }
        Some(b'[') => {
            if let Ok(values) = serde_json::from_str::<Vec<&RawValue>>(text) {
                out.push('[');
                for (index, value) in values.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    compact(value, out);
                }
                out.push(']');
            } else {
                out.push_str(text);
            }
        }
        Some(b'{') => {
            if let Some(fields) = object_fields(text) {
                out.push('{');
                for (index, (key, value)) in fields.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    json_string(key, out);
                    out.push(':');
                    compact(value, out);
                }
                out.push('}');
            } else {
                out.push_str(text);
            }
        }
        Some(b'-' | b'0'..=b'9') => number(text, out),
        _ => out.push_str(text),
    }
}

pub(crate) fn object_fields(text: &str) -> Option<Vec<(String, &RawValue)>> {
    let mut rest = text.strip_prefix('{')?.trim_end();
    if let Some(inner) = rest.strip_suffix('}') {
        rest = inner.trim_end();
    }
    let mut fields: Vec<(String, &RawValue)> = Vec::new();
    while !rest.is_empty() {
        rest = rest.trim_start();
        let mut stream = serde_json::Deserializer::from_str(rest).into_iter::<String>();
        let key = stream.next()?.ok()?;
        rest = rest[stream.byte_offset()..].trim_start();
        rest = rest.strip_prefix(':')?.trim_start();
        let mut stream = serde_json::Deserializer::from_str(rest).into_iter::<&RawValue>();
        let value = stream.next()?.ok()?;
        rest = rest[stream.byte_offset()..].trim_start();
        if let Some(tail) = rest.strip_prefix(',') {
            rest = tail.trim_start();
        }
        if let Some(slot) = fields.iter_mut().find(|(k, _)| *k == key) {
            slot.1 = value;
        } else {
            fields.push((key, value));
        }
    }
    Some(fields)
}

pub(crate) fn json_string(decoded: &str, out: &mut String) {
    let encoded = serde_json::to_string(decoded).unwrap_or_default();
    out.push_str(&encoded.replace('\u{7f}', "\\u007f"));
}

pub(crate) fn number(text: &str, out: &mut String) {
    let (neg, unsigned) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let (mantissa, exp) = match unsigned.find(['e', 'E']) {
        Some(i) => (&unsigned[..i], &unsigned[i + 1..]),
        None => (unsigned, "0"),
    };
    let (int, frac) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let joined = format!("{int}{frac}");
    let trimmed = joined.trim_start_matches('0');
    let mut coefficient = if trimmed.is_empty() { "0" } else { trimmed };
    let parsed = exp.parse::<i64>().unwrap_or_else(|_| {
        if exp.starts_with('-') {
            i64::MIN
        } else {
            i64::MAX
        }
    });
    let min_exp = -1_147_483_646i64;
    let max_exp = 999_999_999i64;
    let mut exponent = parsed.saturating_sub(frac.len() as i64);
    let rounded;
    if exponent < min_exp {
        let removed = min_exp.saturating_sub(exponent);
        rounded = round_coefficient(coefficient, removed);
        coefficient = &rounded;
        exponent = min_exp;
    }
    let adjusted = exponent.saturating_add(coefficient.len() as i64 - 1);
    if neg {
        out.push('-');
    }
    if adjusted > max_exp {
        out.push_str(if coefficient == "0" {
            "0E+999999999"
        } else {
            "1.7976931348623157e+308"
        });
        return;
    }
    if exponent > 0 || adjusted < -6 {
        let (first, rest) = coefficient.split_at(1);
        out.push_str(first);
        if !rest.is_empty() {
            out.push('.');
            out.push_str(rest);
        }
        out.push('E');
        if adjusted >= 0 {
            out.push('+');
        }
        out.push_str(&adjusted.to_string());
        return;
    }
    let point = coefficient.len() as i64 + exponent;
    if point <= 0 {
        out.push_str("0.");
        for _ in 0..-point {
            out.push('0');
        }
        out.push_str(coefficient);
    } else {
        let point = point as usize;
        let (whole, part) = coefficient.split_at(point);
        out.push_str(whole);
        if !part.is_empty() {
            out.push('.');
            out.push_str(part);
        }
    }
}

fn round_coefficient(coefficient: &str, removed: i64) -> String {
    if removed > coefficient.len() as i64 {
        return "0".into();
    }
    let (kept, dropped) = coefficient.split_at(coefficient.len() - removed as usize);
    if dropped.as_bytes()[0] < b'5' {
        return if kept.is_empty() {
            "0".into()
        } else {
            kept.into()
        };
    }
    let mut digits = kept.as_bytes().to_vec();
    for digit in digits.iter_mut().rev() {
        if *digit != b'9' {
            *digit += 1;
            return String::from_utf8(digits).expect("decimal digits");
        }
        *digit = b'0';
    }
    let mut out = "1".to_string();
    out.push_str(std::str::from_utf8(&digits).expect("decimal digits"));
    out
}

#[cfg(test)]
mod tests {
    use super::tostring;
    use serde_json::value::RawValue;

    fn raw(text: &str) -> &RawValue {
        serde_json::from_str(text).unwrap()
    }

    #[test]
    fn tostring_keeps_object_order_and_compacts() {
        assert_eq!(tostring(raw("{\"z\":1,\"a\":2}")), "{\"z\":1,\"a\":2}");
        assert_eq!(tostring(raw("{\"a\":2,\"z\":1}")), "{\"a\":2,\"z\":1}");
        assert_eq!(
            tostring(raw("{\n  \"a\": {\n    \"b\": 1\n  },\n  \"c\": 2\n}")),
            "{\"a\":{\"b\":1},\"c\":2}"
        );
        assert_eq!(tostring(raw("[false]")), "[false]");
        assert_eq!(tostring(raw("true")), "true");
        assert_eq!(tostring(raw("1")), "1");
        assert_eq!(tostring(raw("\"s\"")), "s");
    }

    #[test]
    fn tostring_numbers_keep_raw_precision() {
        assert_eq!(tostring(raw("1.00e1")), "10.0");
        assert_eq!(tostring(raw("12e-9")), "1.2E-8");
        assert_eq!(tostring(raw("-0")), "-0");
        assert_eq!(tostring(raw("1e-6")), "0.000001");
        assert_eq!(tostring(raw("1e-1000000000")), "1E-1000000000");
        assert_eq!(tostring(raw("99e999999999")), "1.7976931348623157e+308");
        assert_eq!(tostring(raw("-0e1000000000")), "-0E+999999999");
        assert_eq!(tostring(raw("1275e-1147483648")), "1.3E-1147483645");
        assert_eq!(tostring(raw("1e-2147483647")), "0E-1147483646");
    }
}
