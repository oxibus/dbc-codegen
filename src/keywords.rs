const KEYWORDS: [&str; 52] = [
    // https://doc.rust-lang.org/stable/reference/keywords.html
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for",
    "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where",
    "while", "async", "await", "dyn", "abstract", "become", "box", "do", "final", "macro",
    "override", "priv", "typeof", "unsized", "virtual", "yield", "try", "union",
];

pub fn is_keyword(x: &str) -> bool {
    KEYWORDS.contains(&x.to_lowercase().as_str())
}

/// Whether a generated name is a keyword, which depends on the case: `gen` is one, but `Gen` is not.
pub fn is_generated_keyword(name: &str) -> bool {
    // Reserved since the 2024 edition. Not in the list to keep existing names like `Gen`
    name == "gen" || KEYWORDS.contains(&name)
}

#[test]
fn value_is_a_keyword() {
    assert!(is_keyword("type"));
    assert!(is_keyword("TYPE"));
}

#[test]
fn value_is_not_a_keyword() {
    assert!(!is_keyword("rpms"));
}
