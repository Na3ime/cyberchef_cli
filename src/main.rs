use clap::{Parser, Subcommand};

// On déclare notre dossier d'opérations comme un module
mod operations;

#[derive(Parser)]
#[command(name = "cyberchef_cli")]
#[command(about = "Un outil CLI inspiré de CyberChef en Rust", version = "0.1.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// 1. Encoder du texte en Base64
    ToBase64 { text: String },

    /// 2. Décoder une chaîne Base64 en texte brut
    FromBase64 { b64_string: String },

    /// 3. Encoder du texte en Hexadécimal
    ToHex { text: String },

    /// 4. Décoder une chaîne Hexadécimale en texte brut
    FromHex { hex_string: String },

    /// 9. URL Encode
    ToUrl { text: String },
    /// 10. URL Decode
    FromUrl { text: String },
    /// 5. Hash MD5
    Md5 { text: String },
    /// 6. Hash SHA-1
    Sha1 { text: String },
    /// 7. Hash SHA-256
    Sha256 { text: String },
    /// 8. Hash SHA-512
    Sha512 { text: String },
    /// 11. Appliquer ROT13
    Rot13 { text: String },
    /// 12. Extraire les IPs d'un texte
    ExtractIps { text: String },
    /// 13. Extraire les E-mails d'un texte
    ExtractEmails { text: String },
    /// 14. Extraire les Domaines d'un texte
    ExtractDomains { text: String },
    /// 15. Calculer l'entropie de Shannon
    Entropy { text: String },
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Commands::ToBase64 { text } => {
            let result = operations::encoding::to_base64(text);
            println!("{}", result);
        }
        Commands::FromBase64 { b64_string } => {
            match operations::encoding::from_base64(b64_string) {
                Ok(decoded) => println!("{}", decoded),
                Err(e) => eprintln!("Erreur de décodage Base64 : {}", e),
            }
        }
        Commands::ToHex { text } => {
            let result = operations::encoding::to_hex(text);
            println!("{}", result);
        }
        Commands::FromHex { hex_string } => match operations::encoding::from_hex(hex_string) {
            Ok(decoded) => println!("{}", decoded),
            Err(e) => eprintln!("Erreur de décodage Hexadécimal : {}", e),
        },
        Commands::ToUrl { text } => println!("{}", operations::encoding::to_url(text)),
        Commands::FromUrl { text } => match operations::encoding::from_url(text) {
            Ok(dec) => println!("{}", dec),
            Err(e) => eprintln!("Erreur URL Decode : {}", e),
        },
        Commands::Md5 { text } => println!("{}", operations::hashes::fn_md5(text)),
        Commands::Sha1 { text } => println!("{}", operations::hashes::fn_sha1(text)),
        Commands::Sha256 { text } => println!("{}", operations::hashes::fn_sha256(text)),
        Commands::Sha512 { text } => println!("{}", operations::hashes::fn_sha512(text)),

        Commands::Rot13 { text } => println!("{}", operations::text_ops::rot13(text)),
        Commands::ExtractIps { text } => println!("{:?}", operations::text_ops::extract_ips(text)),
        Commands::ExtractEmails { text } => {
            println!("{:?}", operations::text_ops::extract_emails(text))
        }
        Commands::ExtractDomains { text } => {
            println!("{:?}", operations::text_ops::extract_domains(text))
        }
        Commands::Entropy { text } => {
            println!("{:.4}", operations::text_ops::shannon_entropy(text))
        }
    }
}
