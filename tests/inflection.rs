use shapeshift_inflection::*;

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
