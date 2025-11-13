//! # viot-markup
//!
//! Markup functionality for the viot project.
//!
//! This is a placeholder implementation for initial crate publication.

/// Parses a simple markup string and returns a processed version.
///
/// # Examples
///
/// ```
/// let result = viot_markup::parse_markup("Hello, world!");
/// assert_eq!(result, "Parsed: Hello, world!");
/// ```
pub fn parse_markup(input: &str) -> String {
    format!("Parsed: {}", input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_markup() {
        let result = parse_markup("Hello, world!");
        assert_eq!(result, "Parsed: Hello, world!");
    }
}
