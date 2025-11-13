//! # viot-ui
//!
//! User interface functionality for the viot project.
//!
//! This is a placeholder implementation for initial crate publication.

/// Returns a UI greeting message.
///
/// # Examples
///
/// ```
/// let message = viot_ui::ui_hello();
/// assert_eq!(message, "Hello from viot-ui!");
/// ```
pub fn ui_hello() -> &'static str {
    "Hello from viot-ui!"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ui_hello() {
        assert_eq!(ui_hello(), "Hello from viot-ui!");
    }
}
