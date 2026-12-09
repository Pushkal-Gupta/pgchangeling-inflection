use pgchangeling_inflection::*;

#[test]
fn pluralize_rules_irregulars_and_uncountables() {
    assert_eq!(pluralize("post"), "posts");
    assert_eq!(pluralize("octopus"), "octopi");
    assert_eq!(pluralize("CamelOctopus"), "CamelOctopi");
    assert_eq!(pluralize("person"), "people");
    assert_eq!(pluralize("Cow"), "Kine");
    assert_eq!(pluralize("sheep"), "sheep");
    assert_eq!(pluralize("query"), "queries");
    assert_eq!(pluralize(""), "");
}

#[test]
fn singularize_rules_and_word_boundary_for_uncountables() {
    assert_eq!(singularize("people"), "person");
    assert_eq!(singularize("octopi"), "octopus");
    assert_eq!(singularize("analyses"), "analysis");
    assert_eq!(singularize("goldfish"), "goldfish");
    assert_eq!(singularize("gold fish"), "gold fish");
    assert_eq!(singularize("ors"), "or");
}

#[test]
fn case_and_title_helpers() {
    assert_eq!(camelize("device_type", true).unwrap(), "DeviceType");
    assert_eq!(camelize("device_type", false).unwrap(), "deviceType");
    assert_eq!(camelize("", false), Err(PyError::IndexError));
    assert_eq!(underscore("HTMLTidyGenerator"), "html_tidy_generator");
    assert_eq!(titleize("x-men: the last stand"), "X Men: The Last Stand");
    assert_eq!(titleize("david's code"), "David's Code");
    assert_eq!(humanize("author_id"), "Author");
    assert_eq!(tableize("fancyCategory"), "fancy_categories");
}

#[test]
fn parameterize_and_transliterate() {
    assert_eq!(parameterize("Donald E. Knuth", "-").unwrap(), "donald-e-knuth");
    assert_eq!(parameterize("Squeeze   separators", "__sep__").unwrap(),
               "squeeze__sep__separators");
    assert_eq!(parameterize("x", "\\q"), Err(PyError::PatternError));
    assert_eq!(transliterate("\u{c6}r\u{f8}sk\u{f8}bing"), "rskbing");
}

#[test]
fn ordinals() {
    assert_eq!(ordinal(-1021), "st");
    assert_eq!(ordinal(112), "th");
    assert_eq!(ordinalize(1003), "1003rd");
    assert_eq!(ordinalize(-11), "-11th");
}

#[test]
fn custom_uncountable_set_replaces_the_builtin_one() {
    let mut words: Vec<String> = Uncountables::builtin().words().to_vec();
    words.push("ors".into());
    let with_ors = Uncountables::new(words).unwrap();
    assert_eq!(singularize_with("ors", &with_ors), "ors");
    assert_eq!(singularize_with("Ors", &with_ors), "Ors");
    assert_eq!(singularize_with("doors", &with_ors), "door");
    assert_eq!(pluralize_with("ors", &with_ors), "ors");
    assert_eq!(tableize_with("Ors", &with_ors), "ors");
    // The built-in set is unchanged.
    assert_eq!(singularize("ors"), "or");

    // A set without "sheep" no longer protects it.
    let no_sheep = Uncountables::new(["fish"]).unwrap();
    assert_eq!(pluralize_with("sheep", &no_sheep), "sheeps");
    assert_eq!(singularize_with("fish", &no_sheep), "fish");
    assert_eq!(pluralize_with("fish", &no_sheep), "fish");

    // Words are patterns in the original; an invalid one is a PatternError.
    assert_eq!(Uncountables::new(["("]).err(), Some(PyError::PatternError));
}

#[test]
fn group_names_in_a_separator_follow_python_identifiers() {
    // Python checks a \g<name> with str.isidentifier() (XID_Start, XID_Continue): a bad
    // name is a pattern error, a good one an unknown group.
    assert_eq!(parameterize("x y", "\\g<a\u{b2}>"), Err(PyError::PatternError));
    assert_eq!(parameterize("x y", "\\g<\u{2160}>"), Err(PyError::IndexError));
    assert_eq!(parameterize("x y", "\\g<a\u{663}>"), Err(PyError::IndexError));
    assert_eq!(parameterize("x y", "\\g<_a1>"), Err(PyError::IndexError));
    assert_eq!(parameterize("x y", "\\g<1a>"), Err(PyError::PatternError));
}

#[test]
fn uncountable_patterns_match_only_after_a_python_word_boundary() {
    // singularize searches r'(?i)\b(%s)\Z' % word: \b needs a word character on exactly
    // one side, and the search tries every start, not only the leftmost match.
    let range = Uncountables::new(["[a-c-e]xes"]).unwrap();
    assert_eq!(singularize_with("-xes", &range), "-x");
    assert_eq!(singularize_with("dxes", &range), "dx");
    assert_eq!(singularize_with("exes", &range), "exes");
    let dash = Uncountables::new(["-xes"]).unwrap();
    assert_eq!(singularize_with("a-xes", &dash), "a-xes");
    assert_eq!(singularize_with("-xes", &dash), "-x");
    let later = Uncountables::new(["[b-]?xes"]).unwrap();
    assert_eq!(singularize_with("ab-xes", &later), "ab-xes");
    let stars = Uncountables::new(["x*es"]).unwrap();
    assert_eq!(singularize_with("foxes", &stars), "fox");
}

#[test]
fn decimal_digits_are_pythons_unicode_decimals() {
    // Python's int() reads every character with a Unicode decimal value (issue #1):
    // int("٣") is 3, so ordinal("٣") is "rd".
    assert_eq!(py_decimal_digit('7'), Some(7));
    assert_eq!(py_decimal_digit('\u{663}'), Some(3));
    assert_eq!(py_decimal_digit('\u{ff11}'), Some(1));
    assert_eq!(py_decimal_digit('\u{1d7d1}'), Some(3));
    assert_eq!(py_decimal_digit('\u{1e959}'), Some(9));
    // Numeric but not decimal: a superscript, a Roman numeral, a fraction.
    assert_eq!(py_decimal_digit('\u{b2}'), None);
    assert_eq!(py_decimal_digit('\u{2163}'), None);
    assert_eq!(py_decimal_digit('\u{bd}'), None);
    assert_eq!(py_decimal_digit('a'), None);
}

#[test]
fn parameterize_takes_a_separator_of_100_kb() {
    // Release testing's security probe: the original answers these (slowly); the port
    // built regular expressions from the separator, which past about 100 KB no longer
    // compiled (a panic), and below that matched in time that grew with its square.
    let sep = format!("{}!", "a".repeat(99_999));
    assert_eq!(parameterize("x", &sep).unwrap(), "x");
    let got = parameterize("Donald E. Knuth", &sep).unwrap();
    assert_eq!(got, format!("donald{sep}e{sep}knuth"));
    let dots = format!("{}A", ".".repeat(99_999));
    let want = format!("donald{d}e{d}knuth", d = dots.to_lowercase());
    assert_eq!(parameterize("Donald E. Knuth", &dots).unwrap(), want);
}

#[test]
fn parameterize_trims_a_separator_at_either_end_ignoring_case() {
    // re.sub(r"(?i)^{sep}|{sep}$", "", s): one match at the start, and one at the end or
    // before a final newline.
    assert_eq!(parameterize("-a-", "-").unwrap(), "a");
    assert_eq!(parameterize("XaX", "x").unwrap(), "a");
    assert_eq!(parameterize("ab", "AB").unwrap(), "");
    assert_eq!(parameterize("\u{130}a\u{130}", "i").unwrap(), "a");
}

/// `singularize` searches each uncountable word as `r'(?i)\b(%s)\Z'`: the word sits inside
/// one group, so its alternatives and parentheses stay inside it, and Python's pattern syntax
/// applies (`\b`, scoped flags, comments, `{,n}`, a literal `{`, a class that starts with `]`
/// or holds `[`, `&&` or `~~`). The expected answers are inflection 0.5.1's on Python 3.14.7.
#[test]
fn an_uncountable_word_is_searched_as_one_python_group() {
    let subjects = ["cats", "Cats", "dogs", "x", "x{}", "x{a}", "a&s", "~s", "[s", "]s", "-s", "ss"];
    let expected: &[(&str, [&str; 12])] = &[
        ("c|zz", ["cat", "Cat", "dog", "x", "x{}", "x{a}", "a&", "~", "[", "]", "-", "ss"]),
        ("x)(", ["cat", "Cat", "dog", "x", "x{}", "x{a}", "a&", "~", "[", "]", "-", "ss"]),
        ("\\b", ["cats", "Cats", "dogs", "x", "x{}", "x{a}", "a&s", "~s", "[s", "]s", "-s", "ss"]),
        ("a\\b", ["cat", "Cat", "dog", "x", "x{}", "x{a}", "a&", "~", "[", "]", "-", "ss"]),
        ("(?i:c)ats", ["cats", "Cats", "dog", "x", "x{}", "x{a}", "a&", "~", "[", "]", "-", "ss"]),
        ("(?-i:C)ats", ["cat", "Cats", "dog", "x", "x{}", "x{a}", "a&", "~", "[", "]", "-", "ss"]),
        ("(?#c)", ["cats", "Cats", "dogs", "x", "x{}", "x{a}", "a&s", "~s", "[s", "]s", "-s", "ss"]),
        ("[\\b]", ["cat", "Cat", "dog", "x", "x{}", "x{a}", "a&", "~", "[", "]", "-", "ss"]),
        ("a{,2}", ["cats", "Cats", "dogs", "x", "x{}", "x{a}", "a&s", "~s", "[s", "]s", "-s", "ss"]),
        ("x{}", ["cat", "Cat", "dog", "x", "x{}", "x{a}", "a&", "~", "[", "]", "-", "ss"]),
        ("x{a}", ["cat", "Cat", "dog", "x", "x{}", "x{a}", "a&", "~", "[", "]", "-", "ss"]),
        ("s{1}", ["cat", "Cat", "dog", "x", "x{}", "x{a}", "a&s", "~s", "[s", "]s", "-s", "ss"]),
        ("a$|s$", ["cat", "Cat", "dog", "x", "x{}", "x{a}", "a&s", "~s", "[s", "]s", "-s", "ss"]),
        ("[]s]", ["cat", "Cat", "dog", "x", "x{}", "x{a}", "a&s", "~s", "[s", "]s", "-s", "ss"]),
        ("[a&&b]s", ["cat", "Cat", "dog", "x", "x{}", "x{a}", "a&s", "~", "[", "]", "-", "ss"]),
        ("[[]s", ["cat", "Cat", "dog", "x", "x{}", "x{a}", "a&", "~", "[", "]", "-", "ss"]),
        ("[~~]s", ["cat", "Cat", "dog", "x", "x{}", "x{a}", "a&", "~", "[", "]", "-", "ss"]),
        ("c[^\\W]ts", ["cats", "Cats", "dog", "x", "x{}", "x{a}", "a&", "~", "[", "]", "-", "ss"]),
        ("\\Ws", ["cat", "Cat", "dog", "x", "x{}", "x{a}", "a&s", "~", "[", "]", "-", "ss"]),
        ("(?:c|d)ats", ["cats", "Cats", "dog", "x", "x{}", "x{a}", "a&", "~", "[", "]", "-", "ss"]),
        ("(?P<n>c)ats", ["cats", "Cats", "dog", "x", "x{}", "x{a}", "a&", "~", "[", "]", "-", "ss"]),
        ("a{1,2}?", ["cat", "Cat", "dog", "x", "x{}", "x{a}", "a&", "~", "[", "]", "-", "ss"]),
        ("s+?", ["cat", "Cat", "dog", "x", "x{}", "x{a}", "a&s", "~s", "[s", "]s", "-s", "ss"]),
        ("[a-c-e]xes", ["cat", "Cat", "dog", "x", "x{}", "x{a}", "a&", "~", "[", "]", "-", "ss"]),
        // An escaped punctuation or non-ASCII character is itself; `\0` is a character code.
        ("[\\<]s", ["cat", "Cat", "dog", "x", "x{}", "x{a}", "a&", "~", "[", "]", "-", "ss"]),
        ("\\0", ["cat", "Cat", "dog", "x", "x{}", "x{a}", "a&", "~", "[", "]", "-", "ss"]),
        ("c\\-?ats", ["cats", "Cats", "dog", "x", "x{}", "x{a}", "a&", "~", "[", "]", "-", "ss"]),
        ("\\\u{130}s", ["cat", "Cat", "dog", "x", "x{}", "x{a}", "a&", "~", "[", "]", "-", "ss"]),
    ];
    for (word, answers) in expected {
        let set = Uncountables::new([*word]).unwrap_or_else(|e| panic!("{word:?}: {e:?}"));
        for (subject, answer) in subjects.iter().zip(answers) {
            assert_eq!(singularize_with(subject, &set), *answer, "{word:?} on {subject:?}");
        }
    }
}

/// Words Python's `re` refuses inside `r'(?i)\b(%s)\Z'` are a `PatternError`, never a panic:
/// an unterminated class or escape, an unterminated comment, a global flag after the start,
/// a repeat of a repeat or of an assertion, a reversed range, `(?<name>` (not Python
/// syntax), `[]`, and escapes Python does not know (`\p`, `\q`).
#[test]
fn a_malformed_uncountable_word_is_a_pattern_error_not_a_panic() {
    let malformed = ["[ab", "[a\\", "[a-", "a\\", "\\", "(?#c", "(?x) c", "(?i)x", "a**",
                     "a{2}*", "a+*", "a?*", "a*?*", "a{2,1}", "(?<n>c)", "[]", "s$*", "\\b?",
                     "^+", "\\pL", "\\q", "[\\q]", "?\\:"];
    for word in malformed {
        let got = std::panic::catch_unwind(|| Uncountables::new([word]).err());
        assert_eq!(got.ok().flatten(), Some(PyError::PatternError), "{word:?}");
    }
}

/// Under `(?i)` Python's `re` treats i, I, U+0130 and U+0131 as one letter, in a class too:
/// `[\u{131}]` matches all four, and `[^\u{131}]` none of them.
#[test]
fn a_class_with_a_dotless_i_matches_every_i_under_ignorecase() {
    let set = Uncountables::new(["[\u{131}]s+"]).unwrap();
    for word in ["is", "Is", "\u{130}s", "\u{131}s"] {
        assert_eq!(singularize_with(word, &set), word, "{word:?}");
    }
    let not = Uncountables::new(["[^\u{131}]s"]).unwrap();
    assert_eq!(singularize_with("is", &not), "i");
    assert_eq!(singularize_with("xs", &not), "xs");
}

/// `[\W]` under `(?i)` holds no letter, and a range over U+0130 holds every i.
#[test]
fn ignorecase_classes_widen_i_only_when_they_hold_an_i() {
    let non_word = Uncountables::new(["[\\W]s"]).unwrap();
    assert_eq!(singularize_with("is", &non_word), "i");
    assert_eq!(singularize_with("-s", &non_word), "-");
    let range = Uncountables::new(["[\u{100}-\u{140}]s"]).unwrap();
    assert_eq!(singularize_with("is", &range), "is");
}

/// `\0` is a character code in a class too, and an escaped `)` does not end a comment.
#[test]
fn a_nul_escape_in_an_uncountable_class_and_an_escape_in_a_comment() {
    let set = Uncountables::new(["x[\\0a]s"]).unwrap();
    assert_eq!(singularize_with("xas", &set), "xas");
    assert_eq!(singularize_with("x\0s", &set), "x\0s");
    assert_eq!(singularize_with("xbs", &set), "xb");
    // `?#\)` makes `\b(?#\))\Z`: a comment holding `\)`, then the end.
    let comment = Uncountables::new(["?#\\)"]).unwrap();
    assert_eq!(singularize_with("cats", &comment), "cats");
    assert_eq!(singularize_with("dogs", &comment), "dogs");
    let repeat = Uncountables::new(["x(?#c)*s"]).unwrap();
    assert_eq!(singularize_with("xxs", &repeat), "xxs");
    assert_eq!(Uncountables::new(["x)(?#\\"]).err(), Some(PyError::PatternError));
}

/// Pattern syntax `regex` lacks is refused, never read as something else: Python answers
/// these (README, "Known divergences"), the port raises `PatternError`.
#[test]
fn python_only_pattern_syntax_is_refused_not_misread() {
    for word in ["a*+", "\\w{1,2}+", "(?=s)", "(?<!x)s", "(?>s)", "(c)\\1", "\\N{DIGIT ONE}"] {
        assert_eq!(Uncountables::new([word]).err(), Some(PyError::PatternError), "{word:?}");
    }
}

/// Case mapping, decomposition and character classes come from the reference Python
/// (3.14.7, Unicode 16.0), not from the Rust toolchain or a crate: these characters are new
/// in Unicode 17, or their case partner is, and Python 3.14.7 leaves them as they are.
#[test]
fn unicode_follows_the_reference_python_not_the_toolchain() {
    assert_eq!(underscore("\u{a7ce}"), "\u{a7ce}");
    assert_eq!(titleize("\u{a7d3}"), "\u{a7d3}");
    assert_eq!(camelize("\u{a7d4}", false).unwrap(), "\u{a7d4}");
    assert_eq!(camelize("\u{16e9d}_x", true).unwrap(), "\u{16e9d}X");
    assert_eq!(transliterate("\u{209d}"), "");
    assert_eq!(parameterize("\u{a7f1}", "-").unwrap(), "");
    // The final sigma rule, with Python's Cased and Case_Ignorable.
    assert_eq!(underscore("A\u{3a3}"), "a\u{3c2}");
    assert_eq!(underscore("A\u{3a3}\u{345}"), "a\u{3c2}\u{345}");
}

/// Python takes a flag repeated in a scoped group, `(?ii:c)`, as given once; `regex`
/// refuses the repeat, so the translator drops it. A flag turned on and off is still an
/// error on both sides.
#[test]
fn a_repeated_scoped_flag_is_read_once() {
    let on = Uncountables::new(["(?ii:c)ats"]).unwrap();
    assert_eq!(singularize_with("Cats", &on), "Cats");
    assert_eq!(singularize_with("dogs", &on), "dog");
    let off = Uncountables::new(["(?-ii:c)ats"]).unwrap();
    assert_eq!(singularize_with("Cats", &off), "Cat");
    assert_eq!(singularize_with("cats", &off), "cats");
    assert_eq!(Uncountables::new(["(?i-i:c)"]).err(), Some(PyError::PatternError));
}
