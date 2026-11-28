//! Pomocnicze operacje na tekście plików `.asm` i na napisach pokazywanych użytkownikowi.

/// Usuwa komentarz (`;` poza cudzysłowem) i białe znaki na końcu linii.
#[must_use]
pub fn strip_comment(line: &str) -> &str {
    let mut in_string = false;
    let mut escaped = false;
    for (index, ch) in line.char_indices() {
        match ch {
            '\\' if in_string => {
                escaped = !escaped;
                continue;
            }
            '"' if !escaped => in_string = !in_string,
            ';' if !in_string => return line.get(..index).unwrap_or(line).trim_end(),
            _ => {}
        }
        escaped = false;
    }
    line.trim_end()
}

/// Zamienia znaki sterujące (także sekwencje ANSI, CWE-150) na `\u{…}`, żeby napis z niezaufanego źródła
/// nie zmienił terminala ani konsoli launchera.
#[must_use]
pub fn sanitize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        if ch.is_control() {
            out.push_str(&ch.escape_unicode().to_string());
        } else {
            out.push(ch);
        }
    }
    out
}

/// Dzieli argumenty makra po przecinkach poza cudzysłowem i nawiasami; przycina białe znaki.
#[must_use]
pub fn split_args(args: &str) -> Vec<&str> {
    let mut result = Vec::new();
    let mut depth: u32 = 0;
    let mut in_string = false;
    let mut start = 0;
    for (index, ch) in args.char_indices() {
        match ch {
            '"' => in_string = !in_string,
            '(' if !in_string => depth = depth.saturating_add(1),
            ')' if !in_string => depth = depth.saturating_sub(1),
            ',' if !in_string && depth == 0 => {
                result.push(args.get(start..index).unwrap_or("").trim());
                start = index.saturating_add(1);
            }
            _ => {}
        }
    }
    let last = args.get(start..).unwrap_or("").trim();
    if !last.is_empty() || !result.is_empty() {
        result.push(last);
    }
    result
}

/// Dzieli linię na słowo kluczowe i resztę (argumenty), np. `"const_def 1"` → `("const_def", "1")`.
#[must_use]
pub fn keyword(line: &str) -> (&str, &str) {
    let trimmed = line.trim();
    match trimmed.find(char::is_whitespace) {
        Some(index) => (
            trimmed.get(..index).unwrap_or(""),
            trimmed.get(index..).unwrap_or("").trim(),
        ),
        None => (trimmed, ""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn komentarz_poza_napisem() {
        assert_eq!(strip_comment("ld a, 5 ; komentarz"), "ld a, 5");
        assert_eq!(strip_comment("db \"A;B\" ; x"), "db \"A;B\"");
        assert_eq!(strip_comment("db \"a\\\"b;c\""), "db \"a\\\"b;c\"");
    }

    #[test]
    fn znaki_sterujace_sa_zamieniane() {
        assert_eq!(sanitize("RED\u{1b}[2J"), "RED\\u{1b}[2J");
        assert_eq!(sanitize("Zażółć"), "Zażółć");
    }

    #[test]
    fn argumenty_makra() {
        assert_eq!(split_args("PALLET_TOWN, 10, 9"), vec!["PALLET_TOWN", "10", "9"]);
        assert_eq!(split_args("LOW(1, 2), \"a,b\""), vec!["LOW(1, 2)", "\"a,b\""]);
        assert_eq!(split_args(""), Vec::<&str>::new());
        assert_eq!(keyword("  const_skip 2"), ("const_skip", "2"));
        assert_eq!(keyword("const_skip"), ("const_skip", ""));
    }
}
