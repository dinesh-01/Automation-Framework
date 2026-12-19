use rust_slim::fixture;

/// Slim fixture `utils.Regex`.
///
/// Patterns use `fancy-regex`, which supports the Java features most often
/// used in tests (look-around, back-references) on top of the `regex` syntax.
#[derive(Default)]
pub struct Regex;

#[fixture("utils.Regex")]
impl Regex {
    /// Number of matches of `value` (a regular expression) in `content`.
    pub fn total_count_of_string(&self, content: String, value: String) -> Result<i64, String> {
        let pattern = fancy_regex::Regex::new(&value).map_err(|e| e.to_string())?;
        tracing::info!("{value}");
        let mut count = 0;
        for found in pattern.find_iter(&content) {
            found.map_err(|e| e.to_string())?;
            count += 1;
        }
        Ok(count)
    }

    /// Keeps only the digits of `content`.
    pub fn remove_number_from_string(&self, content: String) -> String {
        content.chars().filter(char::is_ascii_digit).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_matches_and_keeps_digits() {
        let regex = Regex;
        assert_eq!(
            regex
                .total_count_of_string("a1 b22 c333".into(), "\\d+".into())
                .unwrap(),
            3
        );
        assert_eq!(
            regex
                .total_count_of_string("abab".into(), "a(?=b)".into())
                .unwrap(),
            2
        );
        assert!(regex.total_count_of_string("x".into(), "(".into()).is_err());
        assert_eq!(
            regex.remove_number_from_string("Order #12-34".into()),
            "1234"
        );
    }
}
