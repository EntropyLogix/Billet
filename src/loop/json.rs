use crate::jq_text::{json_string, number, object_fields};
use serde_json::value::RawValue;

#[derive(Clone, Debug, PartialEq)]
pub enum J {
    Null,
    Bool(bool),
    Num(String),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

fn from_raw(raw: &RawValue) -> Option<J> {
    let text = raw.get();
    Some(match text.as_bytes().first()? {
        b'n' => J::Null,
        b't' => J::Bool(true),
        b'f' => J::Bool(false),
        b'"' => J::Str(serde_json::from_str(text).ok()?),
        b'[' => {
            let items: Vec<&RawValue> = serde_json::from_str(text).ok()?;
            J::Arr(items.into_iter().map(from_raw).collect::<Option<_>>()?)
        }
        b'{' => J::Obj(
            object_fields(text)?
                .into_iter()
                .map(|(key, value)| Some((key, from_raw(value)?)))
                .collect::<Option<_>>()?,
        ),
        _ => J::Num(text.to_string()),
    })
}

fn parse_stream(bytes: &[u8]) -> Option<Vec<J>> {
    let text = std::str::from_utf8(bytes).ok()?;
    let mut out = Vec::new();
    for item in serde_json::Deserializer::from_str(text).into_iter::<Box<RawValue>>() {
        out.push(from_raw(&item.ok()?)?);
    }
    Some(out)
}

fn unicode_escape(bytes: &[u8]) -> Option<u16> {
    let hex = bytes.strip_prefix(br"\u")?.get(..4)?;
    u16::from_str_radix(std::str::from_utf8(hex).ok()?, 16).ok()
}

fn repair_strings(bytes: &[u8]) -> Vec<u8> {
    const REPLACEMENT: &[u8] = b"\xef\xbf\xbd";
    let mut out = Vec::with_capacity(bytes.len());
    let mut quoted = false;
    let mut i = 0;
    while i < bytes.len() {
        let mut end = i + 1;
        match bytes[i] {
            b'"' => quoted = !quoted,
            b'\\' if quoted => match unicode_escape(&bytes[i..]) {
                Some(0xdc00..=0xdfff) => {
                    out.extend_from_slice(REPLACEMENT);
                    i += 6;
                    continue;
                }
                Some(0xd800..=0xdbff)
                    if matches!(unicode_escape(&bytes[i + 6..]), Some(0xdc00..=0xdfff)) =>
                {
                    end = i + 12;
                }
                Some(_) => end = i + 6,
                None => end = (i + 2).min(bytes.len()),
            },
            b if quoted && !b.is_ascii() => {
                let width = match b {
                    0xc2..=0xdf => 2,
                    0xe0..=0xef => 3,
                    0xf0..=0xf4 => 4,
                    _ => 1,
                };
                while end - i < width && bytes.get(end).is_some_and(|b| (0x80..=0xbf).contains(b)) {
                    end += 1;
                }
                if std::str::from_utf8(&bytes[i..end]).is_err() {
                    out.extend_from_slice(REPLACEMENT);
                    i = end;
                    continue;
                }
            }
            _ => {}
        }
        out.extend_from_slice(&bytes[i..end]);
        i = end;
    }
    out
}

pub fn stream(bytes: &[u8]) -> Option<Vec<J>> {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    parse_stream(bytes).or_else(|| parse_stream(&repair_strings(bytes)))
}

impl J {
    pub fn fields(&self) -> Option<&[(String, J)]> {
        match self {
            J::Obj(fields) => Some(fields),
            _ => None,
        }
    }

    pub fn arr(&self) -> Option<&[J]> {
        match self {
            J::Arr(items) => Some(items),
            _ => None,
        }
    }

    pub fn get(&self, key: &str) -> Option<&J> {
        self.fields()?
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }

    pub fn has(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    pub fn str(&self) -> Option<&str> {
        match self {
            J::Str(text) => Some(text),
            _ => None,
        }
    }

    pub fn is(&self, text: &str) -> bool {
        self.str() == Some(text)
    }

    pub fn num(&self) -> Option<f64> {
        match self {
            J::Num(text) => Some(text.parse::<f64>().unwrap_or(f64::NAN)),
            _ => None,
        }
    }

    pub fn tojson(&self) -> String {
        let mut out = String::new();
        self.write(&mut out, None, 0);
        out
    }

    pub fn pretty(&self) -> String {
        let mut out = String::new();
        self.write(&mut out, Some(2), 0);
        out
    }

    fn write(&self, out: &mut String, indent: Option<usize>, depth: usize) {
        let open = |out: &mut String, depth: usize| {
            if let Some(step) = indent {
                out.push('\n');
                out.push_str(&" ".repeat(step * depth));
            }
        };
        match self {
            J::Null => out.push_str("null"),
            J::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
            J::Num(text) => number(text, out),
            J::Str(text) => json_string(text, out),
            J::Arr(items) if items.is_empty() => out.push_str("[]"),
            J::Obj(fields) if fields.is_empty() => out.push_str("{}"),
            J::Arr(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    open(out, depth + 1);
                    item.write(out, indent, depth + 1);
                }
                open(out, depth);
                out.push(']');
            }
            J::Obj(fields) => {
                out.push('{');
                for (i, (key, value)) in fields.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    open(out, depth + 1);
                    json_string(key, out);
                    out.push(':');
                    if indent.is_some() {
                        out.push(' ');
                    }
                    value.write(out, indent, depth + 1);
                }
                open(out, depth);
                out.push('}');
            }
        }
    }

    pub fn set(&mut self, key: &str, value: J) {
        if let J::Obj(fields) = self {
            match fields.iter_mut().find(|(k, _)| k == key) {
                Some(slot) => slot.1 = value,
                None => fields.push((key.to_string(), value)),
            }
        }
    }

    pub fn entry(&mut self, key: &str) -> &mut J {
        if !matches!(self, J::Obj(_)) {
            *self = J::Obj(Vec::new());
        }
        let J::Obj(fields) = self else { unreachable!() };
        let at = match fields.iter().position(|(k, _)| k == key) {
            Some(at) => {
                if matches!(fields[at].1, J::Null) {
                    fields[at].1 = J::Obj(Vec::new());
                }
                at
            }
            None => {
                fields.push((key.to_string(), J::Obj(Vec::new())));
                fields.len() - 1
            }
        };
        &mut fields[at].1
    }
}

pub fn cntrl(text: &str) -> bool {
    text.chars()
        .any(|c| matches!(c, '\u{0}'..='\u{1f}' | '\u{7f}'..='\u{9f}'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_order_and_last_duplicate() {
        let values = stream(br#"{"b": 1, "a": [1, {}], "b": 2.50}"#).unwrap();
        assert_eq!(values.len(), 1);
        assert_eq!(values[0].tojson(), r#"{"b":2.50,"a":[1,{}]}"#);
        assert_eq!(
            values[0].pretty(),
            "{\n  \"b\": 2.50,\n  \"a\": [\n    1,\n    {}\n  ]\n}"
        );
    }

    #[test]
    fn streams_values_and_rejects_bad_text() {
        assert_eq!(stream(b" {} {}\n").unwrap().len(), 2);
        assert_eq!(stream(b"").unwrap().len(), 0);
        assert!(stream(b"{} x").is_none());
        assert!(stream(b"\xff").is_none());
    }

    #[test]
    fn sets_nested_keys() {
        let mut value = stream(br#"{"n": {"/a": {"dir": "x", "k": 1}}}"#)
            .unwrap()
            .remove(0);
        value.entry("n").entry("/a").set("dir", J::Str("y".into()));
        value.entry("n").entry("/b").set("dir", J::Str("z".into()));
        assert_eq!(
            value.tojson(),
            r#"{"n":{"/a":{"dir":"y","k":1},"/b":{"dir":"z"}}}"#
        );
        let mut empty = J::Obj(Vec::new());
        empty.entry("n").entry("/r").set("dir", J::Str("d".into()));
        assert_eq!(empty.tojson(), r#"{"n":{"/r":{"dir":"d"}}}"#);
    }

    #[test]
    fn control_characters_are_c0_del_and_c1() {
        assert!(cntrl("a\u{1}"));
        assert!(cntrl("a\u{85}"));
        assert!(!cntrl("a\u{200b}b"));
        assert!(!cntrl("a\u{e000}b"));
    }
}
