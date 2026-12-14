//! Reading values the way 0.20.4 did, never failing, and writing JSON exactly as 0.20.4's `kotlinx.serialization`
//! wrote it (no spaces; a decimal number as Java's `Double.toString`; strings escaped the same), so a file made here
//! is byte for byte the file 0.20.4 would have made.

use serde_json::{Map, Value};

/// A whole number: a JSON number (a fraction cut short) or text holding one.
pub fn opt_i64(o: &Map<String, Value>, key: &str) -> Option<i64> {
    value_i64(o.get(key)?)
}

/// [`opt_i64`] for a value on its own.
pub fn value_i64(v: &Value) -> Option<i64> {
    match v {
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(f64_to_i64)),
        Value::String(s) => {
            let t = s.trim();
            t.parse::<i64>()
                .ok()
                .or_else(|| t.parse::<f64>().ok().map(f64_to_i64))
        }
        _ => None,
    }
}

/// Java's `(long) d`: NaN is 0, and the ends saturate (`as` does the same in Rust).
fn f64_to_i64(d: f64) -> i64 {
    if d.is_nan() {
        0
    } else {
        d as i64
    }
}

/// A whole number that fits an `Int`, held at the ends.
pub fn opt_i32(o: &Map<String, Value>, key: &str) -> Option<i64> {
    opt_i64(o, key).map(|n| n.clamp(i64::from(i32::MIN), i64::from(i32::MAX)))
}

/// A decimal number: a JSON number or text holding one (never NaN or infinite).
pub fn opt_f64(o: &Map<String, Value>, key: &str) -> Option<f64> {
    let d = match o.get(key)? {
        Value::Number(n) => n.as_f64()?,
        Value::String(s) => s.trim().parse::<f64>().ok()?,
        _ => return None,
    };
    d.is_finite().then_some(d)
}

/// true or false: a JSON boolean, or the text "true" or "false" in any case.
pub fn opt_bool(o: &Map<String, Value>, key: &str) -> Option<bool> {
    match o.get(key)? {
        Value::Bool(b) => Some(*b),
        Value::String(s) if s.eq_ignore_ascii_case("true") => Some(true),
        Value::String(s) if s.eq_ignore_ascii_case("false") => Some(false),
        _ => None,
    }
}

/// Text: a JSON string, or a number or boolean as text. Null or missing is `None` (null clears a field).
pub fn opt_str(o: &Map<String, Value>, key: &str) -> Option<String> {
    match o.get(key)? {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

/// Text only when it really is a JSON string (0.20.4's phone sync: `isString`).
pub fn opt_string_only(o: &Map<String, Value>, key: &str) -> Option<String> {
    o.get(key).and_then(Value::as_str).map(str::to_string)
}

/// The first `max` characters of `s`.
pub fn take(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

/// Java's `String.hashCode()` (over UTF-16 units): 0.20.4's notification ids and a list's automatic colour.
pub fn java_hash(s: &str) -> i32 {
    s.encode_utf16()
        .fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(i32::from(c)))
}

/// Java's `Double.toString`: `0.0`, `-1.5`, `1234567.0`, `1.0E7`, `1.0E-4`.
pub fn java_double(d: f64) -> String {
    if !d.is_finite() {
        // 0.20.4 never wrote one (kotlinx refuses them); 0 keeps the file readable everywhere
        return "0.0".into();
    }
    if d == 0.0 {
        return if d.is_sign_negative() { "-0.0" } else { "0.0" }.into();
    }
    // the shortest digits that read back the same, as "d.ddde<exp>"
    let sci = format!("{:e}", d.abs());
    let (mantissa, exp) = sci.split_once('e').unwrap_or((sci.as_str(), "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let sign = if d < 0.0 { "-" } else { "" };
    let abs = d.abs();
    if (1e-3..1e7).contains(&abs) {
        let n = digits.len() as i32;
        let body = if exp >= 0 {
            let int_len = exp + 1;
            if n <= int_len {
                format!("{digits}{}.0", "0".repeat((int_len - n) as usize))
            } else {
                let (a, b) = digits.split_at(int_len as usize);
                format!("{a}.{b}")
            }
        } else {
            format!("0.{}{digits}", "0".repeat((-exp - 1) as usize))
        };
        format!("{sign}{body}")
    } else {
        let (first, rest) = digits.split_at(digits.len().min(1));
        let rest = if rest.is_empty() { "0" } else { rest };
        format!("{sign}{first}.{rest}E{exp}")
    }
}

/// Writes JSON as 0.20.4's `kotlinx.serialization` did: no spaces, keys in order, decimals as Java writes them.
pub fn kotlin_text(v: &Value) -> String {
    let mut out = String::new();
    write(v, &mut out);
    out
}

fn write(v: &Value, out: &mut String) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => {
            if n.is_f64() {
                out.push_str(&java_double(n.as_f64().unwrap_or(0.0)));
            } else {
                out.push_str(&n.to_string());
            }
        }
        Value::String(s) => out.push_str(&quoted(s)),
        Value::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write(x, out);
            }
            out.push(']');
        }
        Value::Object(o) => {
            out.push('{');
            for (i, (k, x)) in o.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&quoted(k));
                out.push(':');
                write(x, out);
            }
            out.push('}');
        }
    }
}

/// A string in quotes, escaped as kotlinx and serde_json both do.
fn quoted(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into())
}

/// A decimal number as a JSON value that stays a decimal (`1.0`, not `1`).
pub fn decimal(d: f64) -> Value {
    serde_json::Number::from_f64(if d.is_finite() { d } else { 0.0 })
        .map(Value::Number)
        .unwrap_or(Value::Null)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn opt_reads_like_0_20_4() {
        let v = json!({"a": 5, "b": "7", "c": 2.9, "d": "true", "e": null, "f": [1], "g": 1e300, "h": "x"});
        let o = v.as_object().cloned().unwrap_or_default();
        assert_eq!(opt_i64(&o, "a"), Some(5));
        assert_eq!(opt_i64(&o, "b"), Some(7));
        assert_eq!(opt_i64(&o, "c"), Some(2));
        assert_eq!(opt_i64(&o, "e"), None);
        assert_eq!(opt_i64(&o, "f"), None);
        assert_eq!(opt_i64(&o, "h"), None);
        assert_eq!(opt_i32(&o, "g"), Some(i64::from(i32::MAX)));
        assert_eq!(opt_f64(&o, "c"), Some(2.9));
        assert_eq!(opt_f64(&o, "h"), None);
        assert_eq!(opt_bool(&o, "d"), Some(true));
        assert_eq!(opt_str(&o, "a").as_deref(), Some("5"));
        assert_eq!(opt_string_only(&o, "a"), None);
        assert_eq!(opt_str(&o, "e"), None);
        assert_eq!(take("héllo", 2), "hé");
    }

    #[test]
    fn java_hash_codes() {
        assert_eq!(java_hash(""), 0);
        assert_eq!(java_hash("a"), 97);
        assert_eq!(java_hash("To do"), 80_916_528);
        assert_eq!(java_hash("House"), 69_916_416);
        // wraps like Java's int
        assert_eq!(java_hash("t_0123456789abcdef0123"), -494_785_131);
    }

    #[test]
    fn doubles_as_java_writes_them() {
        for (d, s) in [
            (0.0, "0.0"),
            (-0.0, "-0.0"),
            (1.0, "1.0"),
            (-1.0, "-1.0"),
            (2.5, "2.5"),
            (-3.0, "-3.0"),
            (0.001, "0.001"),
            (0.0001, "1.0E-4"),
            (1234567.0, "1234567.0"),
            (9999999.0, "9999999.0"),
            (1e7, "1.0E7"),
            (1.5e10, "1.5E10"),
            (123.456, "123.456"),
            (0.1, "0.1"),
            (f64::NAN, "0.0"),
        ] {
            assert_eq!(java_double(d), s, "{d}");
        }
    }

    #[test]
    fn written_without_spaces() {
        let v = json!({"a": [1, decimal(2.0), "x\"/é\n"], "b": null, "c": true});
        assert_eq!(
            kotlin_text(&v),
            r#"{"a":[1,2.0,"x\"/é\n"],"b":null,"c":true}"#
        );
    }
}
