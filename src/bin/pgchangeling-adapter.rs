//! Shadow-replay adapter: one JSON request per line on stdin, one JSON answer per line on
//! stdout. Requests look like `{"fn": "inflection:<name>", "args": [...], "kwargs": {...}}`.
//! Answers are `{"result": ...}`, `{"error": "<Python exception type>"}` or `{"unsupported": true}`.
//!
//! A request may carry the module globals as they stood before the call:
//! `{"state": {"inflection:UNCOUNTABLES": [words]}}`. When it does, pluralize, singularize and
//! tableize use exactly that uncountable set instead of the built-in one.

use pgchangeling_inflection as inf;
use inf::PyError;
use serde_json::{json, Map, Value};
use std::io::{self, BufRead, Write};

/// Python truthiness of a JSON value.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64() != Some(0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

/// Bind positional and keyword arguments to named parameters with defaults, as Python
/// does; any mismatch is a `TypeError`.
fn bind(params: &[(&str, Option<Value>)], args: &[Value], kwargs: &Map<String, Value>)
        -> Result<Vec<Value>, PyError> {
    if args.len() > params.len() {
        return Err(PyError::TypeError);
    }
    let mut slots: Vec<Option<Value>> = args.iter().cloned().map(Some).collect();
    slots.resize(params.len(), None);
    for (k, v) in kwargs {
        let i = params.iter().position(|(n, _)| n == k).ok_or(PyError::TypeError)?;
        if slots[i].is_some() {
            return Err(PyError::TypeError);
        }
        slots[i] = Some(v.clone());
    }
    slots
        .into_iter()
        .zip(params)
        .map(|(s, (_, d))| s.or_else(|| d.clone()).ok_or(PyError::TypeError))
        .collect()
}

/// Python `repr(float)`.
// Each cast to usize is of a positive `decpt` (or of `-decpt` where `decpt <= 0`).
#[allow(clippy::cast_sign_loss)]
fn py_float_repr(f: f64) -> String {
    if f.is_nan() {
        return "nan".into();
    }
    if f.is_infinite() {
        return if f > 0.0 { "inf".into() } else { "-inf".into() };
    }
    let sci = format!("{f:e}"); // shortest round-trip digits, e.g. "-1.2345e3"
    let (mant, exp) = sci.split_once('e').unwrap();
    let exp: i32 = exp.parse().unwrap();
    let neg = mant.starts_with('-');
    let digits: String = mant.chars().filter(char::is_ascii_digit).collect();
    let decpt = exp + 1;
    let sign = if neg { "-" } else { "" };
    if decpt > -4 && decpt <= 16 {
        let body = if decpt <= 0 {
            format!("0.{}{}", "0".repeat((-decpt) as usize), digits)
        } else if decpt as usize >= digits.len() {
            format!("{}{}.0", digits, "0".repeat(decpt as usize - digits.len()))
        } else {
            format!("{}.{}", &digits[..decpt as usize], &digits[decpt as usize..])
        };
        format!("{sign}{body}")
    } else {
        let m = if digits.len() > 1 {
            format!("{}.{}", &digits[..1], &digits[1..])
        } else {
            digits.clone()
        };
        let e = decpt - 1;
        format!("{}{}e{}{:02}", sign, m, if e < 0 { '-' } else { '+' }, e.abs())
    }
}

/// `abs(int(f)) % 100` for a finite float.
// `t` is a whole number in [0, 9e18) where it is cast to u64, and each remainder cast to
// u32 is below 100; the exponent field cast to i64 is 11 bits.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap)]
fn float_mod100(f: f64) -> Result<u32, PyError> {
    if f.is_nan() {
        return Err(PyError::ValueError);
    }
    if f.is_infinite() {
        return Err(PyError::OverflowError);
    }
    let t = f.trunc().abs();
    if t < 9.0e18 {
        return Ok((t as u64 % 100) as u32);
    }
    // t = mantissa * 2^exp exactly.
    let bits = t.to_bits();
    let exp = ((bits >> 52) & 0x7ff) as i64 - 1075;
    let mant = (bits & ((1u64 << 52) - 1)) | (1u64 << 52);
    let mut r = mant % 100;
    for _ in 0..exp {
        r = r * 2 % 100;
    }
    Ok(r as u32)
}

/// Python's default `sys.int_max_str_digits`: `int()` of a string with more digits raises
/// `ValueError`, and so does `str()` of an int that long.
const INT_MAX_STR_DIGITS: usize = 4300;

/// `abs(int(s)) % 100` for a decimal digit string (Python `int()` on str), in any of the
/// scripts whose digits Python reads. More than 4,300 digits is a `ValueError`; signs,
/// whitespace and underscores do not count, leading zeros do.
fn str_mod100(s: &str) -> Result<u32, PyError> {
    let s = s.trim_matches(|c: char| c.is_whitespace());
    let s = s.strip_prefix(['+', '-']).unwrap_or(s);
    if s.is_empty() || s.starts_with('_') || s.ends_with('_') || s.contains("__") {
        return Err(PyError::ValueError);
    }
    let digits: Vec<u32> = s
        .chars()
        .filter(|&c| c != '_')
        .map(|c| inf::py_decimal_digit(c).ok_or(PyError::ValueError))
        .collect::<Result<_, _>>()?;
    if digits.len() > INT_MAX_STR_DIGITS {
        return Err(PyError::ValueError);
    }
    Ok(digits.iter().fold(0, |acc, d| (acc * 10 + d) % 100))
}

/// For ordinal/ordinalize: (|int(number)| % 100, str(number)).
fn ordinal_arg(v: &Value) -> Result<(u32, String), PyError> {
    match v {
        Value::Bool(b) => Ok((u32::from(*b), if *b { "True" } else { "False" }.into())),
        Value::Number(n) => {
            let text = n.to_string();
            if text.contains(['.', 'e', 'E']) {
                let f: f64 = text.parse().map_err(|_| PyError::ValueError)?;
                Ok((float_mod100(f)?, py_float_repr(f)))
            } else {
                // An int: no digit limit on reading it, only on formatting it (ordinalize).
                let mag = text.trim_start_matches('-');
                let m = mag.bytes().fold(0, |acc, d| (acc * 10 + u32::from(d - b'0')) % 100);
                let display = if mag.chars().all(|c| c == '0') { "0".to_string() } else { text };
                Ok((m, display))
            }
        }
        Value::String(s) => Ok((str_mod100(s)?, s.clone())),
        _ => Err(PyError::TypeError),
    }
}

fn need_str(v: &Value) -> Result<&str, PyError> {
    v.as_str().ok_or(PyError::TypeError)
}

/// A JSON integer that fits in i64. With `arbitrary_precision`, `as_i64` parses the
/// number's text, so a float (`1.0`, `1e3`) gives `None`.
fn small_int(v: &Value) -> Option<i64> {
    v.as_number().and_then(serde_json::Number::as_i64)
}

/// The uncountable set named by the request's state, if it carries one.
fn uncountables_from_state(req: &Value) -> Option<Result<inf::Uncountables, PyError>> {
    let words = req.get("state")?.get("inflection:UNCOUNTABLES")?;
    Some(match words.as_array() {
        Some(list) => list
            .iter()
            .map(|w| w.as_str().map(str::to_string).ok_or(PyError::TypeError))
            .collect::<Result<Vec<_>, _>>()
            .and_then(inf::Uncountables::new),
        None => Err(PyError::TypeError),
    })
}

fn call(name: &str, args: &[Value], kwargs: &Map<String, Value>,
        uncountables: &inf::Uncountables) -> Option<Result<Value, PyError>> {
    let one = |p: &str| bind(&[(p, None)], args, kwargs).map(|mut v| v.remove(0));
    let s = |r: String| Ok(Value::String(r));
    let res = match name {
        "camelize" => (|| {
            let b = bind(&[("string", None), ("uppercase_first_letter", Some(json!(true)))],
                         args, kwargs)?;
            let upper = truthy(&b[1]);
            match &b[0] {
                Value::String(st) => s(inf::camelize(st, upper)?),
                Value::Array(a) if !upper => match a.first() {
                    None => Err(PyError::IndexError),
                    Some(Value::String(_)) => Err(PyError::TypeError),
                    Some(_) => Err(PyError::AttributeError),
                },
                Value::Object(_) if !upper => Err(PyError::KeyError),
                _ => Err(PyError::TypeError),
            }
        })(),
        "dasherize" => one("word").and_then(|w| match w {
            Value::String(w) => s(inf::dasherize(&w)),
            _ => Err(PyError::AttributeError),
        }),
        "humanize" => one("word").and_then(|w| s(inf::humanize(need_str(&w)?))),
        // An int that fits in i64 goes through the library's own ordinal and ordinalize,
        // so the tapes check them too; any other number, a bool or a string is read here.
        "ordinal" => one("number").and_then(|n| match small_int(&n) {
            Some(i) => Ok(json!(inf::ordinal(i))),
            None => ordinal_arg(&n).map(|(m, _)| json!(inf::ordinal_suffix_mod100(m))),
        }),
        "ordinalize" => one("number").and_then(|n| match small_int(&n) {
            Some(i) => Ok(json!(inf::ordinalize(i))),
            None => ordinal_arg(&n).and_then(|(m, d)| {
                // str() of an int refuses more than 4,300 digits.
                let int = n.as_number().is_some_and(|x| !x.to_string().contains(['.', 'e', 'E']));
                if int && d.trim_start_matches('-').len() > INT_MAX_STR_DIGITS {
                    return Err(PyError::ValueError);
                }
                Ok(json!(format!("{}{}", d, inf::ordinal_suffix_mod100(m))))
            }),
        }),
        "parameterize" => (|| {
            let b = bind(&[("string", None), ("separator", Some(json!("-")))], args, kwargs)?;
            let st = need_str(&b[0])?;
            let sep = need_str(&b[1])?;
            s(inf::parameterize(st, sep)?)
        })(),
        "pluralize" => one("word").and_then(|w| match w {
            Value::String(w) => s(inf::pluralize_with(&w, uncountables)),
            ref other if !truthy(other) => Ok(other.clone()),
            _ => Err(PyError::AttributeError),
        }),
        "singularize" => one("word").and_then(|w| s(inf::singularize_with(need_str(&w)?, uncountables))),
        "tableize" => one("word").and_then(|w| s(inf::tableize_with(need_str(&w)?, uncountables))),
        "titleize" => one("word").and_then(|w| s(inf::titleize(need_str(&w)?))),
        "transliterate" => one("string").and_then(|w| s(inf::transliterate(need_str(&w)?))),
        "underscore" => one("word").and_then(|w| s(inf::underscore(need_str(&w)?))),
        _ => return None,
    };
    Some(res)
}

fn answer(line: &str) -> Value {
    let Ok(req) = serde_json::from_str::<Value>(line) else {
        return json!({"unsupported": true});
    };
    let name = req.get("fn").and_then(Value::as_str).unwrap_or("");
    let Some(name) = name.strip_prefix("inflection:") else {
        return json!({"unsupported": true});
    };
    let empty_args = Vec::new();
    let empty_kwargs = Map::new();
    let args = req.get("args").and_then(Value::as_array).unwrap_or(&empty_args);
    let kwargs = req.get("kwargs").and_then(Value::as_object).unwrap_or(&empty_kwargs);
    // Only these functions read UNCOUNTABLES in the original.
    let reads_set = matches!(name, "pluralize" | "singularize" | "tableize");
    let custom = match uncountables_from_state(&req).filter(|_| reads_set) {
        None => None,
        Some(Ok(u)) => Some(u),
        Some(Err(e)) => return json!({"error": e.name()}),
    };
    let uncountables = custom.as_ref().unwrap_or_else(|| inf::Uncountables::builtin());
    match call(name, args, kwargs, uncountables) {
        None => json!({"unsupported": true}),
        Some(Ok(v)) => json!({"result": v}),
        Some(Err(e)) => json!({"error": e.name()}),
    }
}

fn main() {
    let stdin = io::stdin();
    let mut out = io::stdout().lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let a = answer(&line);
        writeln!(out, "{a}").unwrap();
        out.flush().unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::answer;
    use serde_json::json;

    fn ask(fn_name: &str, arg: &str) -> serde_json::Value {
        answer(&format!(r#"{{"fn": "inflection:{fn_name}", "args": [{arg}], "kwargs": {{}}}}"#))
    }

    /// Python's `int()` reads at most 4,300 digits from a string; an int argument has no
    /// limit for ordinal, but ordinalize formats it with `str()`, which has the same limit.
    /// A tape cannot hold an int that long (Python's json refuses it), so it is tested here.
    #[test]
    fn the_int_digit_limit() {
        let digits = |n: usize| "1".repeat(n);
        assert_eq!(ask("ordinal", &format!("\"{}\"", digits(4300))), json!({"result": "th"}));
        assert_eq!(ask("ordinal", &format!("\"{}\"", digits(4301))), json!({"error": "ValueError"}));
        assert_eq!(ask("ordinalize", &format!("\"{}\"", digits(4301))),
                   json!({"error": "ValueError"}));
        assert_eq!(ask("ordinal", &digits(4301)), json!({"result": "th"}));
        assert_eq!(ask("ordinal", &format!("-{}2", digits(5000))), json!({"result": "th"}));
        assert_eq!(ask("ordinalize", &digits(4300)),
                   json!({"result": format!("{}th", digits(4300))}));
        assert_eq!(ask("ordinalize", &digits(4301)), json!({"error": "ValueError"}));
    }
}
