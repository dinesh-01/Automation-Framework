use std::path::Path;

use md5::Md5;
use rand::RngExt;
use rust_slim::fixture;
use sha1::Sha1;
use sha2::{Digest, Sha224, Sha256, Sha384, Sha512};

/// Slim fixture `utils.Common`: string, date, random-data and hashing helpers.
///
/// Indexes and lengths count UTF-16 code units, the same as Java strings.
#[derive(Default)]
pub struct Common;

#[fixture("utils.Common")]
impl Common {
    pub fn check_if_string_exists_in(
        &self,
        value_to_check: String,
        validate_in_string: String,
    ) -> bool {
        validate_in_string.contains(&value_to_check)
    }

    /// Index of the first occurrence, or -1.
    pub fn get_index_of(&self, value_to_check: String, get_index_in_string: String) -> i64 {
        match get_index_in_string.find(&value_to_check) {
            Some(byte_index) => utf16_len(&get_index_in_string[..byte_index]),
            None => -1,
        }
    }

    pub fn check_if_string_are_equal(&self, first: String, second: String) -> bool {
        first == second
    }

    pub fn check_if_string_are_equal_ignore_case(&self, first: String, second: String) -> bool {
        first.to_lowercase() == second.to_lowercase()
    }

    /// False when the list contains the value `false`.
    pub fn check_if_string_are_equal_in_array(&self, args: Vec<String>) -> bool {
        !args.iter().any(|value| value == "false")
    }

    /// Returns the input unchanged when `start_index` is negative.
    pub fn get_sub_string(
        &self,
        input: String,
        start_index: i64,
        end_index: i64,
    ) -> Result<String, String> {
        if start_index < 0 {
            return Ok(input);
        }
        utf16_substring(&input, start_index, end_index)
    }

    /// `separator` is a regular expression, as in Java `String.split`.
    pub fn split_string(
        &self,
        input: String,
        separator: String,
        value: i64,
    ) -> Result<String, String> {
        let parts = java_split(&input, &separator)?;
        usize::try_from(value)
            .ok()
            .and_then(|index| parts.get(index).cloned())
            .ok_or_else(|| format!("Index {value} out of bounds for length {}", parts.len()))
    }

    /// Text between the first `start` and the next `end`; null when not found.
    pub fn get_sub_string_by_string(
        &self,
        input: String,
        start: String,
        end: String,
    ) -> Option<String> {
        substring_between(&input, &start, &end)
    }

    pub fn get_string_length(&self, input: String) -> i64 {
        utf16_len(&input)
    }

    pub fn get_current_date_time_stamp(&self, formats: String) -> String {
        chrono::Local::now()
            .format(date_format(&formats))
            .to_string()
    }

    /// Random number between `min` and `max`, both included.
    pub fn get_random_number(&self, min: i64, max: i64) -> Result<i64, String> {
        if min > max {
            return Err(format!("min {min} is greater than max {max}"));
        }
        Ok(rand::rng().random_range(min..=max))
    }

    pub fn get_random_ip(&self) -> String {
        let mut rng = rand::rng();
        let octets: [u8; 4] = rng.random();
        format!("{}.{}.{}.{}", octets[0], octets[1], octets[2], octets[3])
    }

    pub fn get_random_value_from_array(&self, args: Vec<String>) -> Result<String, String> {
        if args.is_empty() {
            return Err("the list is empty".into());
        }
        let index = rand::rng().random_range(0..args.len());
        Ok(args[index].clone())
    }

    /// `type` is `numeric`, `alpha` or `alphanumeric` (the default).
    pub fn get_random_string(
        &self,
        size_of_string: String,
        r#type: String,
    ) -> Result<String, String> {
        let length: usize = size_of_string.trim().parse().map_err(|e| format!("{e}"))?;
        let characters: &[u8] = match r#type.to_uppercase().as_str() {
            "ALPHA" => b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ",
            "NUMERIC" => b"1234567890",
            _ => b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890",
        };
        let mut rng = rand::rng();
        let value: String = (0..length)
            .map(|_| characters[rng.random_range(0..characters.len())] as char)
            .collect();
        tracing::info!(
            "Generating random string of {type} type and of {length} characters length."
        );
        Ok(value)
    }

    /// Integer arithmetic with Java `int` semantics (32-bit, wrapping).
    pub fn get_result_of_calculation(
        &self,
        number1: i32,
        operator: String,
        number2: i32,
    ) -> Result<i32, String> {
        match operator.trim() {
            "+" => Ok(number1.wrapping_add(number2)),
            "-" => Ok(number1.wrapping_sub(number2)),
            "*" => Ok(number1.wrapping_mul(number2)),
            "/" if number2 == 0 => Err("/ by zero".into()),
            "/" => Ok(number1.wrapping_div(number2)),
            _ => {
                tracing::error!("Invalid operator provided");
                Ok(0)
            }
        }
    }

    /// Hex digest. `algorithm` is MD5, SHA-1, SHA-224, SHA-256, SHA-384 or SHA-512.
    pub fn hash_string(&self, message: String, algorithm: String) -> Result<String, String> {
        let bytes = message.as_bytes();
        let digest = match algorithm.to_uppercase().replace('_', "-").as_str() {
            "MD5" => Md5::digest(bytes).to_vec(),
            "SHA-1" | "SHA1" | "SHA" => Sha1::digest(bytes).to_vec(),
            "SHA-224" => Sha224::digest(bytes).to_vec(),
            "SHA-256" => Sha256::digest(bytes).to_vec(),
            "SHA-384" => Sha384::digest(bytes).to_vec(),
            "SHA-512" => Sha512::digest(bytes).to_vec(),
            other => return Err(format!("{other} MessageDigest not available")),
        };
        Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
    }

    pub fn upper_case(&self, message: String) -> String {
        message.to_uppercase()
    }

    /// `path_type` `fullpath` returns the absolute path; anything else returns null.
    pub fn get_path(&self, file_name: String, path_type: String) -> Option<String> {
        match path_type.as_str() {
            "fullpath" => std::path::absolute(Path::new(&file_name))
                .ok()
                .map(|path| path.to_string_lossy().into_owned()),
            _ => None,
        }
    }

    /// `operator` is one of `<`, `>`, `<=`, `>=`, `equal`, `!=`.
    pub fn comparison_result(&self, number1: i64, operator: String, number2: i64) -> bool {
        match operator.trim() {
            "<" => number1 < number2,
            ">" => number1 > number2,
            "<=" => number1 <= number2,
            ">=" => number1 >= number2,
            "equal" | "==" => number1 == number2,
            "!=" => number1 != number2,
            _ => {
                tracing::error!("Invalid operator provided");
                false
            }
        }
    }

    pub fn get_trim(&self, value: String) -> String {
        value.trim().to_string()
    }
}

/// Maps the formats supported by the Java fixture to chrono patterns.
fn date_format(formats: &str) -> &'static str {
    match formats {
        "dd-MM-yyyy HH-mm-ss" => "%d-%m-%Y %H-%M-%S",
        "yMMdd" => "%Y%m%d",
        "yMMddHHmmss" => "%Y%m%d%H%M%S",
        "dd-MM-yyyy-HH-mm-ss" => "%d-%m-%Y-%H-%M-%S",
        "yyyy/MM/dd HH:mm:ss" => "%Y/%m/%d %H:%M:%S",
        _ => "%Y-%m-%d",
    }
}

pub(crate) fn utf16_len(value: &str) -> i64 {
    value.encode_utf16().count() as i64
}

pub(crate) fn utf16_substring(value: &str, start: i64, end: i64) -> Result<String, String> {
    let units: Vec<u16> = value.encode_utf16().collect();
    let len = units.len() as i64;
    if start < 0 || end > len || start > end {
        return Err(format!("begin {start}, end {end}, length {len}"));
    }
    String::from_utf16(&units[start as usize..end as usize]).map_err(|e| e.to_string())
}

pub(crate) fn substring_between(input: &str, start: &str, end: &str) -> Option<String> {
    let from = input.find(start)? + start.len();
    let to = input[from..].find(end)? + from;
    Some(input[from..to].to_string())
}

/// Java `String.split(regex)`: no leading empty string for a zero-width match
/// at the start, and trailing empty strings removed.
pub(crate) fn java_split(input: &str, separator: &str) -> Result<Vec<String>, String> {
    if input.is_empty() {
        return Ok(vec![String::new()]);
    }
    let regex = fancy_regex::Regex::new(separator).map_err(|e| e.to_string())?;
    let mut parts = Vec::new();
    let mut last = 0;
    for found in regex.find_iter(input) {
        let found = found.map_err(|e| e.to_string())?;
        if found.end() == 0 {
            continue;
        }
        if found.start() == found.end() && found.start() == last && last != 0 {
            continue;
        }
        parts.push(input[last..found.start()].to_string());
        last = found.end();
    }
    parts.push(input[last..].to_string());
    while parts.len() > 1 && parts.last().is_some_and(String::is_empty) {
        parts.pop();
    }
    if parts.len() == 1 && parts[0].is_empty() {
        parts.clear();
    }
    Ok(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf16_index_and_length_match_java() {
        let common = Common;
        assert_eq!(common.get_index_of("b".into(), "😀b".into()), 2);
        assert_eq!(common.get_index_of("z".into(), "abc".into()), -1);
        assert_eq!(common.get_string_length("😀".into()), 2);
        assert_eq!(common.get_sub_string("hello".into(), 1, 3).unwrap(), "el");
        assert_eq!(
            common.get_sub_string("hello".into(), -1, 3).unwrap(),
            "hello"
        );
        assert!(common.get_sub_string("hello".into(), 2, 9).is_err());
    }

    #[test]
    fn split_follows_java_rules() {
        assert_eq!(java_split("a,b,,c,,", ",").unwrap(), ["a", "b", "", "c"]);
        assert_eq!(java_split("a1b22c", "\\d+").unwrap(), ["a", "b", "c"]);
        assert_eq!(java_split("abc", "").unwrap(), ["a", "b", "c"]);
        assert_eq!(java_split(",a", ",").unwrap(), ["", "a"]);
        assert_eq!(java_split("", ",").unwrap(), [""]);
        assert!(java_split(",,", ",").unwrap().is_empty());
        let common = Common;
        assert_eq!(
            common
                .split_string("x|y|z".into(), "\\|".into(), 2)
                .unwrap(),
            "z"
        );
        assert!(common.split_string("x|y".into(), "\\|".into(), 5).is_err());
    }

    #[test]
    fn comparison_uses_the_requested_operator() {
        let common = Common;
        assert!(common.comparison_result(1, "<".into(), 2));
        assert!(!common.comparison_result(2, "<".into(), 1));
        assert!(common.comparison_result(2, ">=".into(), 2));
        assert!(common.comparison_result(3, "equal".into(), 3));
        assert!(common.comparison_result(3, "!=".into(), 4));
        assert!(!common.comparison_result(3, "??".into(), 4));
    }

    #[test]
    fn calculation_uses_java_int_semantics() {
        let common = Common;
        assert_eq!(
            common.get_result_of_calculation(7, "/".into(), 2).unwrap(),
            3
        );
        assert_eq!(
            common
                .get_result_of_calculation(i32::MAX, "+".into(), 1)
                .unwrap(),
            i32::MIN
        );
        assert!(common.get_result_of_calculation(1, "/".into(), 0).is_err());
        assert_eq!(
            common.get_result_of_calculation(1, "%".into(), 2).unwrap(),
            0
        );
    }

    #[test]
    fn hashes_match_known_digests() {
        let common = Common;
        assert_eq!(
            common.hash_string("abc".into(), "MD5".into()).unwrap(),
            "900150983cd24fb0d6963f7d28e17f72"
        );
        assert_eq!(
            common.hash_string("abc".into(), "SHA-1".into()).unwrap(),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
        assert_eq!(
            common.hash_string("abc".into(), "SHA-256".into()).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert!(common.hash_string("abc".into(), "CRC".into()).is_err());
    }

    #[test]
    fn date_formats_and_substrings() {
        assert_eq!(date_format("yMMdd"), "%Y%m%d");
        assert_eq!(date_format("anything"), "%Y-%m-%d");
        assert_eq!(substring_between("a[b]c", "[", "]").as_deref(), Some("b"));
        assert_eq!(substring_between("abc", "[", "]"), None);
    }

    #[test]
    fn random_values_respect_their_bounds() {
        let common = Common;
        for _ in 0..200 {
            let n = common.get_random_number(3, 5).unwrap();
            assert!((3..=5).contains(&n));
        }
        assert!(common.get_random_number(5, 3).is_err());
        let s = common
            .get_random_string("12".into(), "numeric".into())
            .unwrap();
        assert_eq!(s.len(), 12);
        assert!(s.chars().all(|c| c.is_ascii_digit()));
        assert_eq!(common.get_random_ip().split('.').count(), 4);
        assert!(common.check_if_string_are_equal_in_array(vec!["true".into()]));
        assert!(!common.check_if_string_are_equal_in_array(vec!["true".into(), "false".into()]));
    }
}
