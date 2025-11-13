//! # viot
//!
//! The main viot library providing core functionality.
//!
//! This is a placeholder implementation for initial crate publication.

/// Returns a greeting message.
///
/// # Examples
///
/// ```
/// let message = viot::hello();
/// assert_eq!(message, "Hello from viot!");
/// ```
pub fn hello() -> &'static str {
    "Hello from viot!"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hello() {
        assert_eq!(hello(), "Hello from viot!");
    }
}
