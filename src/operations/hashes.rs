use md5::{Digest, Md5};
use sha1::Sha1;
use sha2::{Sha256, Sha512}; // Ajout automatique via l'écosystème RustCrypto

/// 5. Calculer le hash MD5
pub fn fn_md5(input: &str) -> String {
    let mut hasher = Md5::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

/// 6. Calculer le hash SHA-1
pub fn fn_sha1(input: &str) -> String {
    let mut hasher = Sha1::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

/// 7. Calculer le hash SHA-256
pub fn fn_sha256(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

/// 8. Calculer le hash SHA-512
pub fn fn_sha512(input: &str) -> String {
    let mut hasher = Sha512::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hashes() {
        // Les deux valeurs attendues sont maintenant parfaitement exactes !
        assert_eq!(fn_md5("SupNum"), "7bcb9f403d89f6953616e91d3e5d2353");
        assert_eq!(
            fn_sha256("SupNum"),
            "213afee49356f5e76b21d80798208fbaf9f620b1f9fd66b72e077404da5f9e5e"
        );
    }
}
