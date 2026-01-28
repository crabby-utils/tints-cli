use crate::error::{Result, TintsError};

/// Parse and validate a hex color string.
/// Accepts formats: "1E70F6", "#1E70F6", "FFF", "#FFF"
pub fn parse_hex(input: &str) -> Result<String> {
    let hex = input.trim().trim_start_matches('#');

    // Expand 3-digit hex to 6-digit
    let hex = if hex.len() == 3 {
        hex.chars()
            .flat_map(|c| [c, c])
            .collect::<String>()
    } else {
        hex.to_string()
    };

    // Validate length
    if hex.len() != 6 {
        return Err(TintsError::InvalidHex(format!(
            "'{}' is not a valid hex color (expected 6 characters)",
            input
        )));
    }

    // Validate characters
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(TintsError::InvalidHex(format!(
            "'{}' contains invalid characters",
            input
        )));
    }

    Ok(hex.to_uppercase())
}

/// Convert hex string to RGB tuple (0-255)
pub fn hex_to_rgb(hex: &str) -> (u8, u8, u8) {
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
    (r, g, b)
}

/// Convert RGB tuple to hex string (uppercase, no #)
pub fn rgb_to_hex(r: u8, g: u8, b: u8) -> String {
    format!("{:02X}{:02X}{:02X}", r, g, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_hex_valid() {
        assert_eq!(parse_hex("1E70F6").unwrap(), "1E70F6");
        assert_eq!(parse_hex("#1E70F6").unwrap(), "1E70F6");
        assert_eq!(parse_hex("1e70f6").unwrap(), "1E70F6");
        assert_eq!(parse_hex("#1e70f6").unwrap(), "1E70F6");
    }

    #[test]
    fn test_parse_hex_3digit() {
        assert_eq!(parse_hex("FFF").unwrap(), "FFFFFF");
        assert_eq!(parse_hex("#fff").unwrap(), "FFFFFF");
        assert_eq!(parse_hex("ABC").unwrap(), "AABBCC");
    }

    #[test]
    fn test_parse_hex_invalid() {
        assert!(parse_hex("GGGGGG").is_err());
        assert!(parse_hex("12345").is_err());
        assert!(parse_hex("1234567").is_err());
        assert!(parse_hex("").is_err());
    }

    #[test]
    fn test_hex_to_rgb() {
        assert_eq!(hex_to_rgb("FFFFFF"), (255, 255, 255));
        assert_eq!(hex_to_rgb("000000"), (0, 0, 0));
        assert_eq!(hex_to_rgb("1E70F6"), (30, 112, 246));
    }

    #[test]
    fn test_rgb_to_hex() {
        assert_eq!(rgb_to_hex(255, 255, 255), "FFFFFF");
        assert_eq!(rgb_to_hex(0, 0, 0), "000000");
        assert_eq!(rgb_to_hex(30, 112, 246), "1E70F6");
    }
}
