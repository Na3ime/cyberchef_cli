use regex::Regex;

/// 11. Chiffrement ROT13
pub fn rot13(input: &str) -> String {
    input
        .chars()
        .map(|c| match c {
            'a'..='m' | 'A'..='M' => ((c as u8) + 13) as char,
            'n'..='z' | 'N'..='Z' => ((c as u8) - 13) as char,
            _ => c,
        })
        .collect()
}

/// 12. Extraction d'adresses IPv4 (Utile pour les logs de sécurité)
pub fn extract_ips(input: &str) -> Vec<String> {
    let re = Regex::new(r"\b(?:[0-9]{1,3}\.){3}[0-9]{1,3}\b").unwrap();
    re.find_iter(input)
        .map(|mat| mat.as_str().to_string())
        .collect()
}

/// 13. Extraction d'adresses E-mail
pub fn extract_emails(input: &str) -> Vec<String> {
    let re = Regex::new(r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}").unwrap();
    re.find_iter(input)
        .map(|mat| mat.as_str().to_string())
        .collect()
}

/// 14. Extraction de domaines suspect/URLs
pub fn extract_domains(input: &str) -> Vec<String> {
    let re = Regex::new(r"\b[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}\b").unwrap();
    re.find_iter(input)
        .map(|mat| mat.as_str().to_string())
        .collect()
}

/// 15. Calcul de l'entropie de Shannon (pour détecter les chaînes chiffrées/obfusquées)
pub fn shannon_entropy(input: &str) -> f64 {
    if input.is_empty() {
        return 0.0;
    }
    let mut counts = [0usize; 256];
    for &b in input.as_bytes() {
        counts[b as usize] += 1;
    }
    let len = input.len() as f64;
    counts
        .iter()
        .filter(|&&c| c > 0)
        .map(|&c| {
            let p = c as f64 / len;
            -p * p.log2()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_ops() {
        assert_eq!(rot13("Hello"), "Uryyb");
        assert_eq!(
            extract_ips("Mon IP est 192.168.1.1 et 10.0.0.254"),
            vec!["192.168.1.1", "10.0.0.254"]
        );
        assert!(shannon_entropy("aaaaa") < shannon_entropy("r4Nd0m!"));
    }
}
