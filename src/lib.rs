//! A Rust port of the Python `inflection` library (0.5.1), itself a port of Ruby on Rails'
//! inflector. Behaviour follows the Python original, including the parts that come from
//! Python's `re` and `str` semantics:
//!
//! * `$` matches at the end of the string or just before a final `\n`;
//! * under `(?i)` the letter `i` also matches U+0130 and U+0131, as Python's `re` does;
//! * `\w` and `\b` use Python's definition of a word character (letters, numbers, `_`);
//! * `str.title()` and `str.capitalize()` use titlecase, not uppercase, for the first letter.
//!
//! # Example
//!
//! ```
//! use pgchangeling_inflection::{camelize, ordinalize, parameterize, pluralize, singularize, underscore};
//!
//! assert_eq!(pluralize("octopus"), "octopi");
//! assert_eq!(singularize("people"), "person");
//! assert_eq!(camelize("device_type", true).unwrap(), "DeviceType");
//! assert_eq!(underscore("HTMLTidyGenerator"), "html_tidy_generator");
//! assert_eq!(parameterize("Donald E. Knuth", "-").unwrap(), "donald-e-knuth");
//! assert_eq!(ordinalize(1003), "1003rd");
//! ```
//!
//! Original Python code: Copyright (C) 2012-2020 Janne Vanhala, MIT licence.

mod tables;

use regex::{Captures, Regex};
use std::fmt::Write as _;
use std::sync::OnceLock;

/// The Python exception type the original would raise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PyError {
    TypeError,
    ValueError,
    IndexError,
    KeyError,
    AttributeError,
    OverflowError,
    PatternError,
}

impl PyError {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            PyError::TypeError => "TypeError",
            PyError::ValueError => "ValueError",
            PyError::IndexError => "IndexError",
            PyError::KeyError => "KeyError",
            PyError::AttributeError => "AttributeError",
            PyError::OverflowError => "OverflowError",
            PyError::PatternError => "PatternError",
        }
    }
}

// ---------------------------------------------------------------------------------------
// Python regex emulation
// ---------------------------------------------------------------------------------------

/// Python's `\w` as the members of a `regex` class: `str.isalnum()` and `_`. `\d` and `\s`
/// likewise are `str.isdecimal()` and `str.isspace()`. All three come from the reference
/// Python's tables (`src/tables.rs`), not from `regex`'s own Unicode data.
fn py_class(escape: char) -> &'static str {
    static W: OnceLock<String> = OnceLock::new();
    static D: OnceLock<String> = OnceLock::new();
    static S: OnceLock<String> = OnceLock::new();
    let members = |table: &[(u32, u32)], extra: &str| -> String {
        let mut out = String::from(extra);
        for &(a, b) in table {
            let _ = write!(out, r"\x{{{a:x}}}-\x{{{b:x}}}");
        }
        out
    };
    match escape {
        'w' => W.get_or_init(|| members(tables::ALNUM, "_")),
        'd' => D.get_or_init(|| members(tables::DECIMAL, "")),
        _ => S.get_or_init(|| members(tables::SPACE, "")),
    }
}

/// Whether `c` lies in one of the sorted, disjoint ranges of `table`.
fn in_ranges(table: &[(u32, u32)], c: char) -> bool {
    let cp = u32::from(c);
    let i = table.partition_point(|&(a, _)| a <= cp);
    i > 0 && cp <= table[i - 1].1
}

/// The entry for `c` in a sorted char map.
fn map_char(table: &'static [(char, &'static str)], c: char) -> Option<&'static str> {
    table.binary_search_by(|(k, _)| k.cmp(&c)).ok().map(|i| table[i].1)
}

/// Under `(?i)`, Python's `re` treats these four as one letter; `regex` does not.
fn is_i_like(c: char) -> bool {
    matches!(c, 'i' | 'I' | '\u{130}' | '\u{131}')
}

/// Where the translator stands with respect to repeats: Python refuses a repeat of a
/// repeat ("multiple repeat") and of an assertion ("nothing to repeat"), which `regex`
/// accepts.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Last {
    /// Nothing a repeat may follow is right before (the start, `(`, `|`, an assertion).
    Nothing,
    /// An atom: a repeat may follow.
    Atom,
    /// A repeat, which a lazy `?` may still follow.
    Repeat,
    /// A repeat with its lazy `?`.
    Modified,
}

/// A Python repeat `{m}`, `{m,}`, `{,n}`, `{m,n}` or `{,}` starting at `chars[k]` (a `{`):
/// its bounds and its length. Anything else, `{}` and `{a}` included, is a literal `{`.
fn py_repeat(chars: &[char], k: usize) -> Option<(Option<u64>, Option<u64>, bool, usize)> {
    let close = k + chars[k..].iter().position(|&c| c == '}')?;
    let inner: String = chars[k + 1..close].iter().collect();
    if inner.is_empty() {
        return None;
    }
    let num = |s: &str| -> Option<Option<u64>> {
        if s.is_empty() {
            Some(None)
        } else if s.chars().all(|c| c.is_ascii_digit()) {
            s.parse().ok().map(Some)
        } else {
            None
        }
    };
    match inner.split_once(',') {
        Some((lo, hi)) => Some((num(lo)?, num(hi)?, true, close + 1 - k)),
        None => Some((num(&inner)?, None, false, close + 1 - k)),
    }
}

/// Copy a character class `[...]` that starts at `chars[k]` (just after its `[`). Returns
/// the class in `regex` syntax and the index after its `]`.
fn translate_class(chars: &[char], mut k: usize, ci: bool) -> Result<(String, usize), PyError> {
    let at = |k: usize| chars.get(k).copied().ok_or(PyError::PatternError);
    let mut class = String::from("[");
    let mut members: Vec<char> = Vec::new();
    let mut has_i = false;
    if at(k)? == '^' {
        class.push('^');
        k += 1;
    }
    // A `]` first in the class is a member, as in Python.
    let mut first = true;
    loop {
        let c = at(k)?;
        if c == ']' && !first {
            break;
        }
        first = false;
        if c == '\\' {
            let n = at(k + 1)?;
            match n {
                'w' | 'd' | 's' => {
                    class.push_str(py_class(n));
                    has_i |= n == 'w';
                }
                'W' | 'D' | 'S' => {
                    class.push_str("[^");
                    class.push_str(py_class(n.to_ascii_lowercase()));
                    class.push(']');
                }
                // Inside a class Python reads `\b` as a backspace.
                'b' => class.push_str(r"\x08"),
                '0' => {
                    k = push_nul_escape(chars, k, &mut class);
                    members.push('\0');
                    continue;
                }
                _ if n.is_ascii_alphabetic() && !"adDfnrsStvwWxuUN".contains(n) => {
                    return Err(PyError::PatternError);
                }
                // A punctuation or non-ASCII character after `\` is itself.
                _ if !n.is_ascii_alphanumeric() => {
                    has_i |= is_i_like(n);
                    push_class_char(&mut class, n);
                }
                _ => {
                    class.push('\\');
                    class.push(n);
                }
            }
            members.push('\0');
            k += 2;
        } else if c == '-' && !members.is_empty() && at(k + 1)? != ']' {
            let lo = *members.last().unwrap_or(&'\0');
            let hi = at(k + 1)?;
            if ['i', 'I', '\u{130}', '\u{131}'].iter().any(|c| (lo..=hi).contains(c)) {
                has_i = true;
            }
            class.push('-');
            push_class_char(&mut class, hi);
            members.push(hi);
            k += 2;
        } else {
            if is_i_like(c) {
                has_i = true;
            }
            push_class_char(&mut class, c);
            members.push(c);
            k += 1;
        }
    }
    if ci && has_i {
        class.push_str("iI\u{130}\u{131}");
    }
    class.push(']');
    Ok((class, k + 1))
}

/// A literal member of a class: `regex` reads `[`, `]`, `&&` and `~~` in a class as syntax
/// that Python does not have, so those characters are escaped.
fn push_class_char(class: &mut String, c: char) {
    if matches!(c, '[' | ']' | '&' | '~' | '-' | '^' | '\\') {
        class.push('\\');
    }
    class.push(c);
}

/// Translate a Python `re` pattern to `regex` syntax: the library's own patterns, and the
/// uncountable words callers give, which Python reads as patterns. `\b` and `\B` become
/// `regex`'s, whose word characters differ from Python's only outside letters, numbers and
/// `_` (marks, connector punctuation).
///
/// # Errors
///
/// `PatternError` for a pattern Python's `re` refuses in ways `regex` would not notice (an
/// unterminated class or escape, a global flag after the start, a repeat of a repeat) or
/// would panic on.
fn translate(pattern: &str) -> Result<String, PyError> {
    let (ci, body) = match pattern.strip_prefix("(?i)") {
        Some(rest) => (true, rest),
        None => (false, pattern),
    };
    let mut out = String::from(if ci { "(?i)" } else { "" });
    let chars: Vec<char> = body.chars().collect();
    let mut k = 0;
    let mut last = Last::Nothing;
    let mut dollars = 0;
    while k < chars.len() {
        let c = chars[k];
        match c {
            '\\' => (k, last) = translate_escape(&chars, k, ci, &mut out)?,
            '[' => {
                let (class, next) = translate_class(&chars, k + 1, ci)?;
                out.push_str(&class);
                k = next;
                last = Last::Atom;
            }
            '(' if chars.get(k + 1) == Some(&'?') => {
                let comment = chars.get(k + 2) == Some(&'#');
                k = translate_group_start(&chars, k, &mut out)?;
                // A comment is not there for what follows: `x(?#c)*` repeats `x`.
                if !comment {
                    last = Last::Nothing;
                }
            }
            '*' | '+' | '?' => {
                match (last, c) {
                    (Last::Repeat, '?') => last = Last::Modified,
                    (Last::Atom, _) => last = Last::Repeat,
                    // A repeat of a repeat, or of nothing (an assertion, the start). A
                    // possessive repeat (`a*+`, Python 3.11) is refused too: `regex` has
                    // none, and reading it as two repeats would answer differently.
                    _ => return Err(PyError::PatternError),
                }
                out.push(c);
                k += 1;
            }
            '{' => (k, last) = translate_brace(&chars, k, last, &mut out)?,
            '}' => {
                out.push_str(r"\}");
                k += 1;
                last = Last::Atom;
            }
            '$' => {
                // The first `$` names its newline, which `sub_with` reads.
                out.push_str(if dollars == 0 { r"(?:(?P<pynl>\n)?\z)" } else { r"(?:\n?\z)" });
                dollars += 1;
                k += 1;
                last = Last::Nothing;
            }
            '(' | '|' | '^' => {
                out.push(c);
                k += 1;
                last = Last::Nothing;
            }
            _ => {
                if ci && is_i_like(c) {
                    out.push_str("[iI\u{130}\u{131}]");
                } else {
                    out.push(c);
                }
                k += 1;
                last = Last::Atom;
            }
        }
    }
    Ok(out)
}

/// Translate the escape at `chars[k]` (a `\`); returns the index after it and what it is.
fn translate_escape(chars: &[char], k: usize, ci: bool, out: &mut String)
                    -> Result<(usize, Last), PyError> {
    let n = chars.get(k + 1).copied().ok_or(PyError::PatternError)?;
    let mut next = k + 2;
    match n {
        'Z' => out.push_str(r"\z"),
        'w' | 'd' | 's' => {
            out.push('[');
            out.push_str(py_class(n));
            out.push(']');
        }
        'W' | 'D' | 'S' => {
            out.push_str("[^");
            out.push_str(py_class(n.to_ascii_lowercase()));
            out.push(']');
        }
        '0' => next = push_nul_escape(chars, k, out),
        // Python knows no other escape of an ASCII letter (`regex` knows `\p`).
        _ if n.is_ascii_alphabetic() && !"abBdDfnrsStvwWxuUNAZz".contains(n) => {
            return Err(PyError::PatternError);
        }
        // A punctuation or non-ASCII character after `\` is itself.
        _ if !n.is_ascii_alphanumeric() => {
            if ci && is_i_like(n) {
                out.push_str("[iI\u{130}\u{131}]");
            } else {
                out.push_str(&regex::escape(n.encode_utf8(&mut [0u8; 4])));
            }
        }
        _ => {
            out.push('\\');
            out.push(n);
        }
    }
    // Python refuses a repeat of an assertion: nothing to repeat.
    let last = if matches!(n, 'A' | 'b' | 'B' | 'Z') { Last::Nothing } else { Last::Atom };
    Ok((next, last))
}

/// `\0` at `chars[k]` and up to two more octal digits: a character code, written as
/// `\x{..}`. Returns the index after it.
fn push_nul_escape(chars: &[char], k: usize, out: &mut String) -> usize {
    let mut next = k + 2;
    let mut code = 0;
    while next < k + 4 {
        match chars.get(next).and_then(|d| d.to_digit(8)) {
            Some(d) => {
                code = code * 8 + d;
                next += 1;
            }
            None => break,
        }
    }
    let _ = write!(out, r"\x{{{code:x}}}");
    next
}

/// Translate the `{` at `chars[k]`: a repeat, or else a literal `{`.
fn translate_brace(chars: &[char], k: usize, last: Last, out: &mut String)
                   -> Result<(usize, Last), PyError> {
    let Some((lo, hi, comma, len)) = py_repeat(chars, k) else {
        out.push_str(r"\{");
        return Ok((k + 1, Last::Atom));
    };
    if last != Last::Atom {
        return Err(PyError::PatternError);
    }
    if let (Some(a), Some(b)) = (lo, hi) {
        if a > b {
            return Err(PyError::PatternError);
        }
    }
    out.push('{');
    out.push_str(&lo.unwrap_or(0).to_string());
    if comma {
        out.push(',');
        if let Some(b) = hi {
            out.push_str(&b.to_string());
        }
    }
    out.push('}');
    Ok((k + len, Last::Repeat))
}

/// Copy the start of a `(?...` group at `chars[k]` and return the index after it. A comment
/// `(?#...)` is dropped; flags are copied as written, so `i` among them is not widened; a
/// global flag group is refused, as Python refuses one after the start of a pattern, and so
/// is `(?<name>`, which Python does not read.
fn translate_group_start(chars: &[char], k: usize, out: &mut String) -> Result<usize, PyError> {
    let at = |k: usize| chars.get(k).copied().ok_or(PyError::PatternError);
    match at(k + 2)? {
        // A comment ends at the first `)` that is not escaped.
        '#' => {
            let mut j = k + 3;
            loop {
                match at(j)? {
                    ')' => return Ok(j + 1),
                    '\\' => j += 2,
                    _ => j += 1,
                }
            }
        }
        '<' if !matches!(at(k + 3)?, '=' | '!') => Err(PyError::PatternError),
        c if "aiLmsux-".contains(c) => {
            let mut j = k + 2;
            while "aiLmsux-".contains(at(j)?) {
                j += 1;
            }
            if at(j)? != ':' {
                return Err(PyError::PatternError);
            }
            // Python reads a flag repeated on one side of the `-` once; `regex` refuses
            // the repeat, so each side keeps its first copy of each flag.
            out.push_str("(?");
            let mut side = String::new();
            for &f in &chars[k + 2..j] {
                if f == '-' {
                    out.push_str(&std::mem::take(&mut side));
                    out.push('-');
                } else if !side.contains(f) {
                    side.push(f);
                }
            }
            out.push_str(&side);
            out.push(':');
            Ok(j + 1)
        }
        ':' | '=' | '!' | '>' | 'P' | '(' | '<' => {
            out.push_str("(?");
            Ok(k + 2)
        }
        _ => Err(PyError::PatternError),
    }
}

/// Translate a fixed Python replacement template (`\1` group references only).
fn translate_template(t: &str) -> String {
    let mut out = String::new();
    let mut it = t.chars().peekable();
    while let Some(c) = it.next() {
        if c == '\\' {
            let d = it.next().expect("template ends in a backslash");
            assert!(d.is_ascii_digit(), "unsupported escape in a rule template");
            out.push_str("${");
            out.push(d);
            out.push('}');
        } else if c == '$' {
            out.push_str("$$");
        } else {
            out.push(c);
        }
    }
    out
}

/// A compiled Python pattern.
pub struct PyRe {
    re: Regex,
}

impl PyRe {
    /// Compile a pattern this crate knows to be valid.
    ///
    /// # Panics
    ///
    /// If the pattern does not compile; [`PyRe::try_new`] is for patterns from callers.
    #[must_use]
    pub fn new(pattern: &str) -> PyRe {
        PyRe::try_new(pattern).expect("pattern compiles")
    }

    /// Compile a pattern that may not be valid, as Python's `re.compile` would refuse.
    ///
    /// # Errors
    ///
    /// `PatternError` when the pattern does not compile.
    pub fn try_new(pattern: &str) -> Result<PyRe, PyError> {
        Regex::new(&translate(pattern)?)
            .map(|re| PyRe { re })
            .map_err(|_| PyError::PatternError)
    }

    /// `re.search(pattern, s) is not None`
    #[must_use]
    pub fn search(&self, s: &str) -> bool {
        self.re.is_match(s)
    }

    /// `re.sub(pattern, f, s)` with Python's handling of `$` before a final newline.
    ///
    /// # Panics
    ///
    /// Never: group 0 of a match always exists.
    pub fn sub_with<F: FnMut(&Captures) -> String>(&self, s: &str, mut f: F) -> String {
        let mut out = String::with_capacity(s.len() + 8);
        let mut last = 0;
        let mut ended_on_newline = false;
        for caps in self.re.captures_iter(s) {
            let m = caps.get(0).unwrap();
            out.push_str(&s[last..m.start()]);
            out.push_str(&f(&caps));
            ended_on_newline = caps.name("pynl").is_some();
            if ended_on_newline {
                out.push('\n');
            }
            last = m.end();
        }
        out.push_str(&s[last..]);
        // Python's `$` also matches at the very end after matching before the final
        // newline; an empty pattern then matches a second time.
        if ended_on_newline {
            if let Some(caps) = self.re.captures_at(s, s.len()) {
                if caps.get(0).unwrap().start() == s.len() {
                    out.push_str(&f(&caps));
                }
            }
        }
        out
    }

    /// `re.sub(pattern, template, s)` for a template already in `regex` syntax.
    fn sub_template(&self, s: &str, template: &str) -> String {
        self.sub_with(s, |caps| {
            let mut dst = String::new();
            caps.expand(template, &mut dst);
            dst
        })
    }
}

struct Rule {
    re: PyRe,
    template: String,
}

fn is_py_word(c: char) -> bool {
    c == '_' || in_ranges(tables::ALNUM, c)
}

// ---------------------------------------------------------------------------------------
// Python str emulation
// ---------------------------------------------------------------------------------------

fn is_cased(c: char) -> bool {
    in_ranges(tables::CASED, c)
}

fn upper_char(c: char, out: &mut String) {
    match map_char(tables::UPPER_MAP, c) {
        Some(u) => out.push_str(u),
        None => out.push(c),
    }
}

fn title_char(c: char, out: &mut String) {
    match map_char(tables::TITLE_MAP, c) {
        Some(t) => out.push_str(t),
        None => upper_char(c, out),
    }
}

/// Lowercase `chars[i]` in context, as `str.lower()` does: a capital sigma after a cased
/// character and not before one, case-ignorable characters skipped, is final.
fn lower_in_context(chars: &[char], i: usize, out: &mut String) {
    let c = chars[i];
    if c == '\u{3a3}' {
        let ignorable = |c: &&char| in_ranges(tables::CASE_IGNORABLE, **c);
        let before = chars[..i].iter().rev().find(|c| !ignorable(c)).is_some_and(|&c| is_cased(c));
        let after = chars[i + 1..].iter().find(|c| !ignorable(c)).is_some_and(|&c| is_cased(c));
        out.push(if before && !after { '\u{3c2}' } else { '\u{3c3}' });
        return;
    }
    match map_char(tables::LOWER_MAP, c) {
        Some(l) => out.push_str(l),
        None => out.push(c),
    }
}

/// Python `str.lower()`.
fn py_lower(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    for i in 0..chars.len() {
        lower_in_context(&chars, i, &mut out);
    }
    out
}

/// Python `str.upper()`.
fn py_upper(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        upper_char(c, &mut out);
    }
    out
}

/// Python `str.title()`.
#[must_use]
pub fn py_title(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut previous_is_cased = false;
    for (i, &c) in chars.iter().enumerate() {
        if previous_is_cased {
            lower_in_context(&chars, i, &mut out);
        } else {
            title_char(c, &mut out);
        }
        previous_is_cased = is_cased(c);
    }
    out
}

/// Python `str.capitalize()` (3.8 and later: titlecase first character).
#[must_use]
pub fn py_capitalize(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    for i in 0..chars.len() {
        if i == 0 {
            title_char(chars[0], &mut out);
        } else {
            lower_in_context(&chars, i, &mut out);
        }
    }
    out
}

// ---------------------------------------------------------------------------------------
// Rules
// ---------------------------------------------------------------------------------------

const PLURALS: &[(&str, &str)] = &[
    (r"(?i)(quiz)$", r"\1zes"),
    (r"(?i)^(oxen)$", r"\1"),
    (r"(?i)^(ox)$", r"\1en"),
    (r"(?i)(m|l)ice$", r"\1ice"),
    (r"(?i)(m|l)ouse$", r"\1ice"),
    (r"(?i)(passer)s?by$", r"\1sby"),
    (r"(?i)(matr|vert|ind)(?:ix|ex)$", r"\1ices"),
    (r"(?i)(x|ch|ss|sh)$", r"\1es"),
    (r"(?i)([^aeiouy]|qu)y$", r"\1ies"),
    (r"(?i)(hive)$", r"\1s"),
    (r"(?i)([lr])f$", r"\1ves"),
    (r"(?i)([^f])fe$", r"\1ves"),
    (r"(?i)sis$", "ses"),
    (r"(?i)([ti])a$", r"\1a"),
    (r"(?i)([ti])um$", r"\1a"),
    (r"(?i)(buffal|potat|tomat)o$", r"\1oes"),
    (r"(?i)(bu)s$", r"\1ses"),
    (r"(?i)(alias|status)$", r"\1es"),
    (r"(?i)(octop|vir)i$", r"\1i"),
    (r"(?i)(octop|vir)us$", r"\1i"),
    (r"(?i)^(ax|test)is$", r"\1es"),
    (r"(?i)s$", "s"),
    (r"$", "s"),
];

const SINGULARS: &[(&str, &str)] = &[
    (r"(?i)(database)s$", r"\1"),
    (r"(?i)(quiz)zes$", r"\1"),
    (r"(?i)(matr)ices$", r"\1ix"),
    (r"(?i)(vert|ind)ices$", r"\1ex"),
    (r"(?i)(passer)sby$", r"\1by"),
    (r"(?i)^(ox)en", r"\1"),
    (r"(?i)(alias|status)(es)?$", r"\1"),
    (r"(?i)(octop|vir)(us|i)$", r"\1us"),
    (r"(?i)^(a)x[ie]s$", r"\1xis"),
    (r"(?i)(cris|test)(is|es)$", r"\1is"),
    (r"(?i)(shoe)s$", r"\1"),
    (r"(?i)(o)es$", r"\1"),
    (r"(?i)(bus)(es)?$", r"\1"),
    (r"(?i)(m|l)ice$", r"\1ouse"),
    (r"(?i)(x|ch|ss|sh)es$", r"\1"),
    (r"(?i)(m)ovies$", r"\1ovie"),
    (r"(?i)(s)eries$", r"\1eries"),
    (r"(?i)([^aeiouy]|qu)ies$", r"\1y"),
    (r"(?i)([lr])ves$", r"\1f"),
    (r"(?i)(tive)s$", r"\1"),
    (r"(?i)(hive)s$", r"\1"),
    (r"(?i)([^f])ves$", r"\1fe"),
    (r"(?i)(t)he(sis|ses)$", r"\1hesis"),
    (r"(?i)(s)ynop(sis|ses)$", r"\1ynopsis"),
    (r"(?i)(p)rogno(sis|ses)$", r"\1rognosis"),
    (r"(?i)(p)arenthe(sis|ses)$", r"\1arenthesis"),
    (r"(?i)(d)iagno(sis|ses)$", r"\1iagnosis"),
    (r"(?i)(b)a(sis|ses)$", r"\1asis"),
    (r"(?i)(a)naly(sis|ses)$", r"\1nalysis"),
    (r"(?i)([ti])a$", r"\1um"),
    (r"(?i)(n)ews$", r"\1ews"),
    (r"(?i)(ss)$", r"\1"),
    (r"(?i)s$", ""),
];

pub const UNCOUNTABLES: &[&str] = &[
    "equipment",
    "fish",
    "information",
    "jeans",
    "money",
    "rice",
    "series",
    "sheep",
    "species",
];

const IRREGULARS: &[(&str, &str)] = &[
    ("person", "people"),
    ("man", "men"),
    ("human", "humans"),
    ("child", "children"),
    ("sex", "sexes"),
    ("move", "moves"),
    ("cow", "kine"),
    ("zombie", "zombies"),
];

fn upper_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_lowercase().chain(c).collect(),
        None => String::new(),
    }
}

fn split_first(s: &str) -> (String, &str) {
    let f = s.chars().next().unwrap();
    (f.to_string(), &s[f.len_utf8()..])
}

/// `_irregular` from the original, applied to the rule lists in the same order.
fn irregular(singular: &str, plural: &str, plurals: &mut Vec<(String, String)>,
             singulars: &mut Vec<(String, String)>) {
    let caseinsensitive = |s: &str| -> String {
        s.chars().fold(String::new(), |mut out, c| {
            out.push('[');
            out.push(c);
            out.extend(c.to_uppercase());
            out.push(']');
            out
        })
    };
    let (s0, s_rest) = split_first(singular);
    let (p0, p_rest) = split_first(plural);
    if s0.to_uppercase() == p0.to_uppercase() {
        plurals.insert(0, (format!("(?i)({s0}){s_rest}$"), format!(r"\1{p_rest}")));
        plurals.insert(0, (format!("(?i)({p0}){p_rest}$"), format!(r"\1{p_rest}")));
        singulars.insert(0, (format!("(?i)({p0}){p_rest}$"), format!(r"\1{s_rest}")));
    } else {
        plurals.insert(0, (format!("{}{}$", s0.to_uppercase(), caseinsensitive(s_rest)),
                           upper_first(plural)));
        plurals.insert(0, (format!("{}{}$", s0.to_lowercase(), caseinsensitive(s_rest)),
                           lower_first(plural)));
        plurals.insert(0, (format!("{}{}$", p0.to_uppercase(), caseinsensitive(p_rest)),
                           upper_first(plural)));
        plurals.insert(0, (format!("{}{}$", p0.to_lowercase(), caseinsensitive(p_rest)),
                           lower_first(plural)));
        singulars.insert(0, (format!("{}{}$", p0.to_uppercase(), caseinsensitive(p_rest)),
                             upper_first(singular)));
        singulars.insert(0, (format!("{}{}$", p0.to_lowercase(), caseinsensitive(p_rest)),
                             lower_first(singular)));
    }
}

/// A set of uncountable words, the module-level `UNCOUNTABLES` of the original, with the
/// patterns `singularize` builds from it (`r'(?i)\b(%s)\Z' % word`). The built-in set is
/// [`Uncountables::builtin`]; a caller whose Python state changed the set passes its own.
pub struct Uncountables {
    words: Vec<String>,
    res: Vec<PyRe>,
}

impl Uncountables {
    /// Build the set from words. As in Python, each word is used as a regular expression
    /// by `singularize`.
    ///
    /// # Errors
    ///
    /// `PatternError` for a word that is not a valid pattern.
    pub fn new<I, S>(words: I) -> Result<Uncountables, PyError>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut words: Vec<String> = words.into_iter().map(Into::into).collect();
        words.sort();
        words.dedup();
        let res = words
            .iter()
            .map(|u| PyRe::try_new(&format!(r"(?i)({u})\Z")))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Uncountables { words, res })
    }

    /// The set the original module starts with.
    #[must_use]
    pub fn builtin() -> &'static Uncountables {
        &inflector().uncountables
    }

    /// The words in the set, sorted.
    #[must_use]
    pub fn words(&self) -> &[String] {
        &self.words
    }

    fn contains(&self, word: &str) -> bool {
        self.words.iter().any(|w| w == word)
    }
}

struct Inflector {
    plurals: Vec<Rule>,
    singulars: Vec<Rule>,
    uncountables: Uncountables,
}

fn inflector() -> &'static Inflector {
    static INF: OnceLock<Inflector> = OnceLock::new();
    INF.get_or_init(|| {
        let own = |l: &[(&str, &str)]| -> Vec<(String, String)> {
            l.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
        };
        let mut plurals = own(PLURALS);
        let mut singulars = own(SINGULARS);
        for (s, p) in IRREGULARS {
            irregular(s, p, &mut plurals, &mut singulars);
        }
        let compile = |l: Vec<(String, String)>| -> Vec<Rule> {
            l.into_iter()
                .map(|(p, t)| Rule { re: PyRe::new(&p), template: translate_template(&t) })
                .collect()
        };
        Inflector {
            plurals: compile(plurals),
            singulars: compile(singulars),
            uncountables: Uncountables::new(UNCOUNTABLES.iter().copied())
                .expect("built-in uncountables compile"),
        }
    })
}

fn apply_rules(rules: &[Rule], word: &str) -> String {
    for rule in rules {
        if rule.re.search(word) {
            return rule.re.sub_template(word, &rule.template);
        }
    }
    word.to_string()
}

// ---------------------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------------------

/// Convert strings to CamelCase. Raises `IndexError` for an empty string when
/// `uppercase_first_letter` is false, as the original does.
///
/// # Errors
///
/// `IndexError` for an empty string with `uppercase_first_letter` false.
pub fn camelize(string: &str, uppercase_first_letter: bool) -> Result<String, PyError> {
    static RE: OnceLock<PyRe> = OnceLock::new();
    if uppercase_first_letter {
        let re = RE.get_or_init(|| PyRe::new(r"(?:^|_)(.)"));
        Ok(re.sub_with(string, |c| py_upper(&c[1])))
    } else {
        let first = string.chars().next().ok_or(PyError::IndexError)?;
        let mut out = py_lower(first.encode_utf8(&mut [0u8; 4]));
        out.extend(camelize(string, true)?.chars().skip(1));
        Ok(out)
    }
}

/// Replace underscores with dashes.
#[must_use]
pub fn dasherize(word: &str) -> String {
    word.replace('_', "-")
}

/// Capitalize the first word, turn underscores into spaces and strip a trailing `_id`.
pub fn humanize(word: &str) -> String {
    static RES: OnceLock<(PyRe, PyRe, PyRe)> = OnceLock::new();
    let (id, lower, first) = RES.get_or_init(|| {
        (PyRe::new(r"_id$"), PyRe::new(r"(?i)([a-z\d]*)"), PyRe::new(r"^\w"))
    });
    let word = id.sub_with(word, |_| String::new());
    let word = word.replace('_', " ");
    let word = lower.sub_with(&word, |c| py_lower(&c[1]));
    first.sub_with(&word, |c| py_upper(&c[0]))
}

/// The ordinal suffix for `|number| % 100`.
#[must_use]
pub fn ordinal_suffix_mod100(m: u32) -> &'static str {
    if (11..=13).contains(&m) {
        "th"
    } else {
        match m % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        }
    }
}

/// The decimal value Python gives `c` (`unicodedata.decimal(c)`), which is what `int()`
/// reads as a digit: the ASCII digits and every other character of Unicode category Nd,
/// such as `'\u{663}'` (Arabic-Indic three). `None` for anything else, including
/// characters that are numeric but not decimal (superscripts, Roman numerals, fractions).
#[must_use]
pub fn py_decimal_digit(c: char) -> Option<u32> {
    let cp = u32::from(c);
    let i = tables::DECIMAL_ZERO.partition_point(|&z| z <= cp).checked_sub(1)?;
    let d = cp - tables::DECIMAL_ZERO[i];
    (d < 10).then_some(d)
}

/// The suffix that denotes the position of `number` in an ordered sequence.
#[must_use]
pub fn ordinal(number: i64) -> &'static str {
    ordinal_suffix_mod100((number.unsigned_abs() % 100) as u32)
}

/// `number` followed by its ordinal suffix.
#[must_use]
pub fn ordinalize(number: i64) -> String {
    format!("{}{}", number, ordinal(number))
}

/// A piece of a Python replacement template.
enum Piece {
    Lit(String),
    Whole,
}

/// Parse a Python `re.sub` replacement template for a pattern with no groups.
// The short names follow the escape letters of Python's own template parser.
#[allow(clippy::many_single_char_names)]
fn parse_py_template(t: &str) -> Result<Vec<Piece>, PyError> {
    let chars: Vec<char> = t.chars().collect();
    let mut out = Vec::new();
    let mut lit = String::new();
    let mut k = 0;
    let oct = |c: char| ('0'..='7').contains(&c);
    while k < chars.len() {
        let c = chars[k];
        k += 1;
        if c != '\\' {
            lit.push(c);
            continue;
        }
        let Some(&e) = chars.get(k) else { return Err(PyError::PatternError) };
        k += 1;
        match e {
            'g' => {
                if chars.get(k) != Some(&'<') {
                    return Err(PyError::PatternError);
                }
                k += 1;
                let start = k;
                while k < chars.len() && chars[k] != '>' {
                    k += 1;
                }
                if k >= chars.len() {
                    return Err(PyError::PatternError);
                }
                let name: String = chars[start..k].iter().collect();
                k += 1;
                if !name.is_empty() && name.chars().all(|c| c.is_ascii_digit()) {
                    if name.trim_start_matches('0').is_empty() {
                        out.push(Piece::Lit(std::mem::take(&mut lit)));
                        out.push(Piece::Whole);
                    } else {
                        return Err(PyError::PatternError);
                    }
                } else if name.is_empty() || !is_identifier(&name) {
                    return Err(PyError::PatternError);
                } else {
                    return Err(PyError::IndexError);
                }
            }
            '0' => {
                let mut v = 0u32;
                let mut n = 0;
                while n < 2 && k < chars.len() && oct(chars[k]) {
                    v = v * 8 + chars[k].to_digit(8).unwrap();
                    k += 1;
                    n += 1;
                }
                lit.push(char::from_u32(v & 0xff).unwrap());
            }
            d if d.is_ascii_digit() => {
                let mut isoctal = false;
                if k < chars.len() && chars[k].is_ascii_digit() {
                    let d2 = chars[k];
                    k += 1;
                    if oct(d) && oct(d2) && k < chars.len() && oct(chars[k]) {
                        let v = d.to_digit(8).unwrap() * 64
                            + d2.to_digit(8).unwrap() * 8
                            + chars[k].to_digit(8).unwrap();
                        k += 1;
                        if v > 0o377 {
                            return Err(PyError::PatternError);
                        }
                        lit.push(char::from_u32(v).unwrap());
                        isoctal = true;
                    }
                }
                if !isoctal {
                    // A group reference; the pattern has no groups.
                    return Err(PyError::PatternError);
                }
            }
            'a' => lit.push('\u{7}'),
            'b' => lit.push('\u{8}'),
            'f' => lit.push('\u{c}'),
            'n' => lit.push('\n'),
            'r' => lit.push('\r'),
            't' => lit.push('\t'),
            'v' => lit.push('\u{b}'),
            '\\' => lit.push('\\'),
            e if e.is_ascii_alphabetic() => return Err(PyError::PatternError),
            e => {
                lit.push('\\');
                lit.push(e);
            }
        }
    }
    out.push(Piece::Lit(lit));
    Ok(out)
}

/// Python `str.isidentifier()`: `_` or `XID_Start`, then `XID_Continue`.
fn is_identifier(s: &str) -> bool {
    let mut chars = s.chars();
    chars.next().is_some_and(|c| in_ranges(tables::XID_START, c))
        && chars.all(|c| in_ranges(tables::XID_CONTINUE, c))
}

fn expand_pieces(pieces: &[Piece], whole: &str) -> String {
    let mut s = String::new();
    for p in pieces {
        match p {
            Piece::Lit(l) => s.push_str(l),
            Piece::Whole => s.push_str(whole),
        }
    }
    s
}

/// Replace special characters so the string can be part of a pretty URL.
///
/// # Errors
///
/// `PatternError` for a separator that is not a valid replacement template, as Python's
/// `re.sub` refuses it, and `IndexError` for a `\g<name>` group the pattern lacks.
pub fn parameterize(string: &str, separator: &str) -> Result<String, PyError> {
    static UNWANTED: OnceLock<PyRe> = OnceLock::new();
    let string = transliterate(string);
    let pieces = parse_py_template(separator)?;
    let unwanted = UNWANTED.get_or_init(|| PyRe::new(r"(?i)[^a-z0-9\-_]+"));
    let mut string = unwanted.sub_with(&string, |c| expand_pieces(&pieces, &c[0]));
    let mut sep_chars = separator.chars();
    if let Some(last) = sep_chars.next_back() {
        // Python builds two patterns from the separator here. They are literal text, so
        // they are matched as text: a pattern built from a long separator would not
        // compile past about 100 KB, and below that would match in quadratic time.
        string = collapse_repeats(&string, sep_chars.as_str(), last, &pieces);
        string = trim_separator(&string, separator)?;
    }
    Ok(py_lower(&string))
}

/// `re.sub(re.escape(sep) + "{2,}", template, s)`: the separator without its last
/// character, then that character two or more times (the quantifier binds to it alone),
/// leftmost first and greedy, each match replaced by the template.
fn collapse_repeats(s: &str, head: &str, last: char, pieces: &[Piece]) -> String {
    let bytes = s.as_bytes();
    let needle = head.as_bytes();
    // run[i]: how many `last` characters start at byte i (0 off a character boundary).
    let step = last.len_utf8();
    let mut run = vec![0usize; bytes.len() + 1];
    for (i, c) in s.char_indices().rev() {
        if c == last {
            run[i] = run[i + step] + 1;
        }
    }
    let mut out = String::with_capacity(s.len());
    let mut pos = 0;
    for j in occurrences(bytes, needle) {
        if j < pos {
            continue;
        }
        let after = j + needle.len();
        let n = run[after];
        if n >= 2 {
            let end = after + n * step;
            out.push_str(&s[pos..j]);
            out.push_str(&expand_pieces(pieces, &s[j..end]));
            pos = end;
        }
    }
    out.push_str(&s[pos..]);
    out
}

/// Every start of `needle` in `hay`, overlapping ones included, in order (Knuth, Morris
/// and Pratt, so linear in both lengths). An empty needle occurs at every character
/// boundary. Matches of valid UTF-8 in valid UTF-8 start on character boundaries.
fn occurrences(hay: &[u8], needle: &[u8]) -> Vec<usize> {
    if needle.is_empty() {
        return (0..=hay.len()).filter(|&i| i == hay.len() || (hay[i] & 0xc0) != 0x80).collect();
    }
    let mut fail = vec![0usize; needle.len()];
    let mut k = 0;
    for i in 1..needle.len() {
        while k > 0 && needle[i] != needle[k] {
            k = fail[k - 1];
        }
        if needle[i] == needle[k] {
            k += 1;
        }
        fail[i] = k;
    }
    let mut out = Vec::new();
    k = 0;
    for (i, &b) in hay.iter().enumerate() {
        while k > 0 && b != needle[k] {
            k = fail[k - 1];
        }
        if b == needle[k] {
            k += 1;
        }
        if k == needle.len() {
            out.push(i + 1 - k);
            k = fail[k - 1];
        }
    }
    out
}

/// `re.sub("(?i)^" + esc + "|" + esc + "$", "", s)`: the separator, ignoring case as
/// Python's `re` does, at the start, and at the end or just before a final newline. Each
/// match is as many characters as the separator, so at most three places can match.
fn trim_separator(s: &str, separator: &str) -> Result<String, PyError> {
    let sep: Vec<char> = separator.chars().collect();
    let chars: Vec<(usize, char)> = s.char_indices().collect();
    let (n, m) = (chars.len(), sep.len());
    if n < m {
        return Ok(s.to_string());
    }
    // One small pattern per distinct separator character, as the translator writes it.
    let mut same: Vec<(char, PyRe)> = Vec::new();
    let mut eq_at = |p: usize| -> Result<bool, PyError> {
        for (k, &want) in sep.iter().enumerate() {
            let got = chars[p + k].1;
            if got == want {
                continue;
            }
            let i = if let Some(i) = same.iter().position(|(c, _)| *c == want) {
                i
            } else {
                let mut buf = [0u8; 4];
                let one = regex::escape(want.encode_utf8(&mut buf));
                same.push((want, PyRe::try_new(&format!("(?i)^(?:{one})\\z"))?));
                same.len() - 1
            };
            let re = &same[i].1;
            if !re.search(got.encode_utf8(&mut [0u8; 4])) {
                return Ok(false);
            }
        }
        Ok(true)
    };
    let ends_nl = chars.last().is_some_and(|&(_, c)| c == '\n');
    let mut cuts: Vec<(usize, usize)> = Vec::new();
    if eq_at(0)? {
        cuts.push((0, m));
    }
    let mut ends = vec![n - m];
    if ends_nl && n > m {
        ends.insert(0, n - 1 - m);
    }
    for p in ends {
        let free = cuts.last().map_or(0, |&(_, e)| e);
        if p >= free && p > 0 && eq_at(p)? {
            cuts.push((p, p + m));
        }
    }
    let byte = |i: usize| if i == n { s.len() } else { chars[i].0 };
    let mut out = String::with_capacity(s.len());
    let mut last = 0;
    for (a, b) in cuts {
        out.push_str(&s[byte(last)..byte(a)]);
        last = b;
    }
    out.push_str(&s[byte(last)..]);
    Ok(out)
}

/// The plural form of a word.
#[must_use]
pub fn pluralize(word: &str) -> String {
    pluralize_with(word, Uncountables::builtin())
}

/// `pluralize` with the given uncountable set in place of the built-in one.
#[must_use]
pub fn pluralize_with(word: &str, uncountables: &Uncountables) -> String {
    if word.is_empty() || uncountables.contains(&py_lower(word)) {
        return word.to_string();
    }
    apply_rules(&inflector().plurals, word)
}

/// The singular form of a word.
#[must_use]
pub fn singularize(word: &str) -> String {
    singularize_with(word, Uncountables::builtin())
}

/// `singularize` with the given uncountable set in place of the built-in one.
#[must_use]
pub fn singularize_with(word: &str, uncountables: &Uncountables) -> String {
    let inf = inflector();
    // r'(?i)\b(%s)\Z': some match must start at a word boundary, a place with a word
    // character on exactly one side. Python's search tries every start, so a match whose
    // start is not a boundary sends the search on to the next character.
    let word_before = |i: usize| word[..i].chars().next_back().is_some_and(is_py_word);
    let word_after = |i: usize| word[i..].chars().next().is_some_and(is_py_word);
    for re in &uncountables.res {
        let mut from = 0;
        while let Some(m) = re.re.find_at(word, from) {
            if word_before(m.start()) != word_after(m.start()) {
                return word.to_string();
            }
            match word[m.start()..].chars().next() {
                Some(c) => from = m.start() + c.len_utf8(),
                None => break,
            }
        }
    }
    apply_rules(&inf.singulars, word)
}

/// The table name for a model name.
#[must_use]
pub fn tableize(word: &str) -> String {
    tableize_with(word, Uncountables::builtin())
}

/// `tableize` with the given uncountable set in place of the built-in one.
#[must_use]
pub fn tableize_with(word: &str, uncountables: &Uncountables) -> String {
    pluralize_with(&underscore(word), uncountables)
}

/// Capitalize all the words to make a nicer looking title.
#[must_use]
pub fn titleize(word: &str) -> String {
    let base = py_title(&humanize(&underscore(word)));
    // re.sub(r"\b('?\w)", lambda m: m.group(1).capitalize(), base)
    let chars: Vec<char> = base.chars().collect();
    let word_at = |i: usize| i < chars.len() && is_py_word(chars[i]);
    let mut out = String::with_capacity(base.len());
    let mut p = 0;
    while p < chars.len() {
        let boundary = (p > 0 && word_at(p - 1)) != word_at(p);
        let len = if !boundary {
            0
        } else if chars[p] == '\'' && word_at(p + 1) {
            2
        } else { usize::from(word_at(p)) };
        if len == 0 {
            out.push(chars[p]);
            p += 1;
        } else {
            let group: String = chars[p..p + len].iter().collect();
            out.push_str(&py_capitalize(&group));
            p += len;
        }
    }
    out
}

/// Replace non-ASCII characters with an ASCII approximation, dropping the rest.
#[must_use]
pub fn transliterate(string: &str) -> String {
    // NFKD then dropping what is not ASCII: canonical reordering moves only combining
    // marks, never an ASCII character, so each character can be decomposed on its own.
    let mut out = String::with_capacity(string.len());
    for c in string.chars() {
        if c.is_ascii() {
            out.push(c);
        } else if let Some(a) = map_char(tables::NFKD_ASCII, c) {
            out.push_str(a);
        }
    }
    out
}

/// An underscored, lowercase form of the expression.
pub fn underscore(word: &str) -> String {
    static RES: OnceLock<(PyRe, PyRe)> = OnceLock::new();
    let (a, b) = RES.get_or_init(|| {
        (PyRe::new(r"([A-Z]+)([A-Z][a-z])"), PyRe::new(r"([a-z\d])([A-Z])"))
    });
    let word = a.sub_template(word, "${1}_${2}");
    let word = b.sub_template(&word, "${1}_${2}");
    py_lower(&word.replace('-', "_"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translate_adds_dotted_i() {
        assert_eq!(translate(r"(?i)(hive)$").unwrap(), "(?i)(h[iI\u{130}\u{131}]ve)(?:(?P<pynl>\\n)?\\z)");
    }

    #[test]
    fn dollar_before_final_newline() {
        assert_eq!(pluralize("bus\n"), "buses\n");
        assert_eq!(pluralize("abc\n"), "abcs\ns");
    }
}
