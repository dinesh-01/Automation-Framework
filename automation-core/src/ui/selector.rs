/// Turns the `(identifier, findBy)` pair used by the wiki pages into a
/// Playwright selector. `findBy` is one of `id`, `name`, `xpath`,
/// `cssselector` (or `css`), `classname`, `linktext`, `tagname`.
pub fn selector(identifier: &str, find_by: &str) -> Result<String, String> {
    Ok(match find_by.to_lowercase().as_str() {
        "id" => format!("[id=\"{}\"]", css_quoted_attribute_value(identifier)),
        "name" => format!("[name=\"{}\"]", css_quoted_attribute_value(identifier)),
        "xpath" => format!("xpath={identifier}"),
        "linktext" => format!("a:text-is(\"{}\")", playwright_quoted_text(identifier)),
        "cssselector" | "css" | "tagname" => identifier.to_string(),
        "classname" => format!("[class~=\"{}\"]", css_quoted_attribute_value(identifier)),
        _ => return Err(format!("Unsupported findBy: {find_by}")),
    })
}

/// Attribute names in CSS selectors (whitelist avoids injection via the name side).
pub fn require_safe_css_attribute_name(name: &str) -> Result<&str, String> {
    let mut chars = name.chars();
    let valid = chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | ':' | '-'));
    if valid {
        Ok(name)
    } else {
        Err(format!("Invalid attribute name: {name}"))
    }
}

/// Escapes a value for use inside a double-quoted CSS attribute selector.
pub fn css_quoted_attribute_value(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len() + 8);
    for c in value.chars() {
        match c {
            '\\' => escaped.push_str("\\\\"),
            '"' => escaped.push_str("\\\""),
            '\n' => escaped.push_str("\\A "),
            '\r' => {}
            c if (c as u32) < 0x20 => escaped.push_str(&format!("\\{:06X} ", c as u32)),
            c => escaped.push(c),
        }
    }
    escaped
}

/// Escapes text for Playwright `:text-is("...")` selectors.
fn playwright_quoted_text(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_selectors_like_the_java_fixture() {
        assert_eq!(selector("user", "id").unwrap(), "[id=\"user\"]");
        assert_eq!(selector("q", "NAME").unwrap(), "[name=\"q\"]");
        assert_eq!(selector("//a", "xpath").unwrap(), "xpath=//a");
        assert_eq!(selector("Home", "linktext").unwrap(), "a:text-is(\"Home\")");
        assert_eq!(
            selector("button[type=\"submit\"]", "cssselector").unwrap(),
            "button[type=\"submit\"]"
        );
        assert_eq!(selector("p", "tagname").unwrap(), "p");
        assert_eq!(selector("btn", "classname").unwrap(), "[class~=\"btn\"]");
        assert!(selector("x", "partiallinktext").is_err());
    }

    #[test]
    fn escapes_values_so_they_cannot_break_out() {
        assert_eq!(
            selector("a\"] , *[x=\"", "id").unwrap(),
            "[id=\"a\\\"] , *[x=\\\"\"]"
        );
        assert_eq!(
            css_quoted_attribute_value("a\\b\nc\rd\u{1}"),
            "a\\\\b\\A cd\\000001 "
        );
        assert_eq!(
            selector("say \"hi\"", "linktext").unwrap(),
            "a:text-is(\"say \\\"hi\\\"\")"
        );
    }

    #[test]
    fn attribute_names_are_whitelisted() {
        assert!(require_safe_css_attribute_name("data-test_id").is_ok());
        assert!(require_safe_css_attribute_name("id]").is_err());
        assert!(require_safe_css_attribute_name("1id").is_err());
        assert!(require_safe_css_attribute_name("").is_err());
    }
}
