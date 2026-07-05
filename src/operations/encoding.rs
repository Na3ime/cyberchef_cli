use base64::{Engine as _, engine::general_purpose};

/// 1. Encode une chaîne en Base64
pub fn to_base64(input: &str) -> String {
    general_purpose::STANDARD.encode(input)
}

/// 2. Décode une chaîne Base64 en texte brut
pub fn from_base64(input: &str) -> Result<String, anyhow::Error> {
    let bytes = general_purpose::STANDARD.decode(input)?;
    let text = String::from_utf8(bytes)?;
    Ok(text)
}

/// 3. Encode une chaîne en Hexadécimal
pub fn to_hex(input: &str) -> String {
    hex::encode(input)
}

/// 4. Décode une chaîne Hexadécimale en texte brut
pub fn from_hex(input: &str) -> Result<String, anyhow::Error> {
    let bytes = hex::decode(input)?;
    let text = String::from_utf8(bytes)?;
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base64() {
        assert_eq!(to_base64("SupNum"), "U3VwTnVt");
        assert_eq!(from_base64("U3VwTnVt").unwrap(), "SupNum");
    }

    #[test]
    fn test_hex() {
        assert_eq!(to_hex("Rust"), "52757374");
        assert_eq!(from_hex("52757374").unwrap(), "Rust");
    }
}

/// 9. URL Encode
pub fn to_url(input: &str) -> String {
    urlencoding::encode(input).into_owned()
}

/// 10. URL Decode
pub fn from_url(input: &str) -> Result<String, anyhow::Error> {
    let decoded = urlencoding::decode(input)?;
    Ok(decoded.into_owned())
}
