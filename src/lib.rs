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
//! use shapeshift_inflection::{camelize, ordinalize, parameterize, pluralize, singularize, underscore};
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
use std::sync::OnceLock;
use unicode_normalization::UnicodeNormalization;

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

const PY_WORD: &str = r"\p{L}\p{N}_";

/// Under `(?i)`, Python's `re` treats these four as one letter; `regex` does not.
fn is_i_like(c: char) -> bool {
    matches!(c, 'i' | 'I' | '\u{130}' | '\u{131}')
}

/// Translate a Python `re` pattern (the subset this library uses) to `regex` syntax.
/// `\b` is not supported here; the two places that use it are handled by hand.
fn translate(pattern: &str) -> String {
    let (ci, body) = match pattern.strip_prefix("(?i)") {
        Some(rest) => (true, rest),
        None => (false, pattern),
    };
    let mut out = String::from(if ci { "(?i)" } else { "" });
    let chars: Vec<char> = body.chars().collect();
    let mut k = 0;
    while k < chars.len() {
        let c = chars[k];
        if c == '\\' {
            let n = chars[k + 1];
            match n {
                'Z' => out.push_str(r"\z"),
                'w' => {
                    out.push('[');
                    out.push_str(PY_WORD);
                    out.push(']');
                }
                'b' => panic!("\\b must be handled by hand"),
                _ => {
                    out.push('\\');
                    out.push(n);
                }
            }
            k += 2;
        } else if c == '[' {
            // Copy the class; note whether it can match `i`.
            let mut class = String::from("[");
            let mut members: Vec<char> = Vec::new();
            let mut has_i = false;
            k += 1;
            if k < chars.len() && chars[k] == '^' {
                class.push('^');
                k += 1;
            }
            while chars[k] != ']' {
                if chars[k] == '\\' {
                    let n = chars[k + 1];
                    if n == 'w' {
                        class.push_str(PY_WORD);
                        has_i = true;
                    } else {
                        class.push('\\');
                        class.push(n);
                        members.push('\0');
                    }
                    k += 2;
                } else if chars[k] == '-' && !members.is_empty() && chars[k + 1] != ']' {
                    let lo = *members.last().unwrap();
                    let hi = chars[k + 1];
                    if (lo..=hi).contains(&'i') || (lo..=hi).contains(&'I') {
                        has_i = true;
                    }
                    class.push('-');
                    class.push(hi);
                    members.push(hi);
                    k += 2;
                } else {
                    if is_i_like(chars[k]) {
                        has_i = true;
                    }
                    class.push(chars[k]);
                    members.push(chars[k]);
                    k += 1;
                }
            }
            if ci && has_i {
                class.push_str("\u{130}\u{131}");
            }
            class.push(']');
            out.push_str(&class);
            k += 1;
        } else if c == '$' {
            out.push_str(r"(?:(?P<pynl>\n)?\z)");
            k += 1;
        } else if ci && is_i_like(c) {
            out.push_str("[iI\u{130}\u{131}]");
            k += 1;
        } else {
            out.push(c);
            k += 1;
        }
    }
    out
}

/// Translate a fixed Python replacement template (`\1` group references only).
fn translate_template(t: &str) -> String {
    let mut out = String::new();
    let mut it = t.chars().peekable();
    while let Some(c) = it.next() {
        if c == '\\' {
            let d = it.next().expect("template ends in a backslash");
            assert!(d.is_ascii_digit(), "unsupported escape in a rule template");
            out.push_str(&format!("${{{}}}", d));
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
    pub fn new(pattern: &str) -> PyRe {
        PyRe::try_new(pattern).expect("pattern compiles")
    }

    /// Compile a pattern that may not be valid, as Python's `re.compile` would refuse.
    pub fn try_new(pattern: &str) -> Result<PyRe, PyError> {
        Regex::new(&translate(pattern))
            .map(|re| PyRe { re })
            .map_err(|_| PyError::PatternError)
    }

    /// `re.search(pattern, s) is not None`
    pub fn search(&self, s: &str) -> bool {
        self.re.is_match(s)
    }

    /// `re.sub(pattern, f, s)` with Python's handling of `$` before a final newline.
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
    static RE: OnceLock<Regex> = OnceLock::new();
    if c == '_' || c.is_ascii_alphanumeric() {
        return true;
    }
    if c.is_ascii() {
        return false;
    }
    let re = RE.get_or_init(|| Regex::new(r"^[\p{L}\p{N}]$").unwrap());
    let mut buf = [0u8; 4];
    re.is_match(c.encode_utf8(&mut buf))
}

// ---------------------------------------------------------------------------------------
// Python str emulation
// ---------------------------------------------------------------------------------------

fn is_cased(c: char) -> bool {
    c.is_lowercase() || c.is_uppercase() || tables::LT.binary_search(&c).is_ok()
}

fn title_char(c: char, out: &mut String) {
    match tables::TITLE_MAP.binary_search_by(|(k, _)| k.cmp(&c)) {
        Ok(i) => out.push_str(tables::TITLE_MAP[i].1),
        Err(_) => out.extend(c.to_uppercase()),
    }
}

/// Lowercase `chars[i]` in context (Greek final sigma), as `str.lower()` does.
fn lower_in_context(chars: &[char], i: usize, out: &mut String) {
    let c = chars[i];
    if c != '\u{3a3}' {
        out.extend(c.to_lowercase());
        return;
    }
    let whole: String = chars.iter().collect::<String>().to_lowercase();
    let offset = chars[..i].iter().collect::<String>().to_lowercase().len();
    out.push(whole[offset..].chars().next().unwrap());
}

/// Python `str.title()`.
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
        s.chars().map(|c| format!("[{}{}]", c, c.to_uppercase())).collect()
    };
    let (s0, s_rest) = split_first(singular);
    let (p0, p_rest) = split_first(plural);
    if s0.to_uppercase() == p0.to_uppercase() {
        plurals.insert(0, (format!("(?i)({}){}$", s0, s_rest), format!(r"\1{}", p_rest)));
        plurals.insert(0, (format!("(?i)({}){}$", p0, p_rest), format!(r"\1{}", p_rest)));
        singulars.insert(0, (format!("(?i)({}){}$", p0, p_rest), format!(r"\1{}", s_rest)));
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
    /// by `singularize`; a word that is not a valid pattern gives `PatternError`.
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
            .map(|u| PyRe::try_new(&format!(r"(?i){}\Z", u)))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Uncountables { words, res })
    }

    /// The set the original module starts with.
    pub fn builtin() -> &'static Uncountables {
        &inflector().uncountables
    }

    /// The words in the set, sorted.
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
pub fn camelize(string: &str, uppercase_first_letter: bool) -> Result<String, PyError> {
    static RE: OnceLock<PyRe> = OnceLock::new();
    if uppercase_first_letter {
        let re = RE.get_or_init(|| PyRe::new(r"(?:^|_)(.)"));
        Ok(re.sub_with(string, |c| c[1].to_uppercase()))
    } else {
        let first = string.chars().next().ok_or(PyError::IndexError)?;
        let mut out: String = first.to_lowercase().collect();
        out.extend(camelize(string, true)?.chars().skip(1));
        Ok(out)
    }
}

/// Replace underscores with dashes.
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
    let word = lower.sub_with(&word, |c| c[1].to_lowercase());
    first.sub_with(&word, |c| c[0].to_uppercase())
}

/// The ordinal suffix for `|number| % 100`.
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

/// The suffix that denotes the position of `number` in an ordered sequence.
pub fn ordinal(number: i64) -> &'static str {
    ordinal_suffix_mod100((number.unsigned_abs() % 100) as u32)
}

/// `number` followed by its ordinal suffix.
pub fn ordinalize(number: i64) -> String {
    format!("{}{}", number, ordinal(number))
}

/// A piece of a Python replacement template.
enum Piece {
    Lit(String),
    Whole,
}

/// Parse a Python `re.sub` replacement template for a pattern with no groups.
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

fn is_identifier(s: &str) -> bool {
    let mut it = s.chars();
    match it.next() {
        Some(c) if c == '_' || c.is_alphabetic() => {}
        _ => return false,
    }
    it.all(|c| c == '_' || c.is_alphanumeric())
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
pub fn parameterize(string: &str, separator: &str) -> Result<String, PyError> {
    static UNWANTED: OnceLock<PyRe> = OnceLock::new();
    let string = transliterate(string);
    let pieces = parse_py_template(separator)?;
    let unwanted = UNWANTED.get_or_init(|| PyRe::new(r"(?i)[^a-z0-9\-_]+"));
    let mut string = unwanted.sub_with(&string, |c| expand_pieces(&pieces, &c[0]));
    if !separator.is_empty() {
        let mut sep_chars = separator.chars();
        let last = sep_chars.next_back().unwrap();
        let head = regex::escape(sep_chars.as_str());
        let tail = regex::escape(&last.to_string());
        let esc = format!("{}{}", head, tail);
        let repeated = PyRe::new(&format!("{}(?:{}){{2,}}", head, tail));
        string = repeated.sub_with(&string, |c| expand_pieces(&pieces, &c[0]));
        let ends = PyRe::new(&format!("(?i)^{}|{}$", esc, esc));
        string = ends.sub_with(&string, |_| String::new());
    }
    Ok(string.to_lowercase())
}

/// The plural form of a word.
pub fn pluralize(word: &str) -> String {
    pluralize_with(word, Uncountables::builtin())
}

/// `pluralize` with the given uncountable set in place of the built-in one.
pub fn pluralize_with(word: &str, uncountables: &Uncountables) -> String {
    if word.is_empty() || uncountables.contains(&word.to_lowercase()) {
        return word.to_string();
    }
    apply_rules(&inflector().plurals, word)
}

/// The singular form of a word.
pub fn singularize(word: &str) -> String {
    singularize_with(word, Uncountables::builtin())
}

/// `singularize` with the given uncountable set in place of the built-in one.
pub fn singularize_with(word: &str, uncountables: &Uncountables) -> String {
    let inf = inflector();
    for re in &uncountables.res {
        // r'(?i)\b(%s)\Z': the match must start at a word boundary.
        if let Some(m) = re.re.find(word) {
            let before = word[..m.start()].chars().next_back();
            if before.map_or(true, |c| !is_py_word(c)) {
                return word.to_string();
            }
        }
    }
    apply_rules(&inf.singulars, word)
}

/// The table name for a model name.
pub fn tableize(word: &str) -> String {
    tableize_with(word, Uncountables::builtin())
}

/// `tableize` with the given uncountable set in place of the built-in one.
pub fn tableize_with(word: &str, uncountables: &Uncountables) -> String {
    pluralize_with(&underscore(word), uncountables)
}

/// Capitalize all the words to make a nicer looking title.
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
        } else if word_at(p) {
            1
        } else {
            0
        };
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
pub fn transliterate(string: &str) -> String {
    string.nfkd().filter(|c| c.is_ascii()).collect()
}

/// An underscored, lowercase form of the expression.
pub fn underscore(word: &str) -> String {
    static RES: OnceLock<(PyRe, PyRe)> = OnceLock::new();
    let (a, b) = RES.get_or_init(|| {
        (PyRe::new(r"([A-Z]+)([A-Z][a-z])"), PyRe::new(r"([a-z\d])([A-Z])"))
    });
    let word = a.sub_template(word, "${1}_${2}");
    let word = b.sub_template(&word, "${1}_${2}");
    word.replace('-', "_").to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translate_adds_dotted_i() {
        assert_eq!(translate(r"(?i)(hive)$"), "(?i)(h[iI\u{130}\u{131}]ve)(?:(?P<pynl>\\n)?\\z)");
    }

    #[test]
    fn dollar_before_final_newline() {
        assert_eq!(pluralize("bus\n"), "buses\n");
        assert_eq!(pluralize("abc\n"), "abcs\ns");
    }
}
