# CyberChef CLI — Outil de Transformation et d'Analyse de Données en Rust

Une application en ligne de commande (CLI) performante, modulaire et sécurisée inspirée de la plateforme CyberChef. Développé en **Rust (Édition 2024)**, cet utilitaire fournit 15 opérations essentielles pour l'encodage, le hachage cryptographique et l'analyse de texte (extraction d'indicateurs de compromission ou IOCs).

## 📊 Architecture et Modularité

Le projet applique une séparation stricte des concepts pour garantir l'extensibilité du code :

* **`src/main.rs`** : Point d'entrée de l'application. Gère le parsing des arguments, la génération automatique de l'aide et le routage des commandes via la crate `clap`.
* **`src/operations/mod.rs`** : Hub de centralisation qui expose les différents sous-modules d'opérations.
* **`src/operations/encoding.rs`** : Logique d'encodage et de décodage (Base64, Hexadécimal, URL). Intègre une gestion robuste des erreurs de décodage avec `anyhow`.
* **`src/operations/hashes.rs`** : Implémentation des primitives de hachage cryptographique (MD5, SHA-1, SHA-256, SHA-512) s'appuyant sur l'écosystème *RustCrypto*.
* **`src/operations/text_ops.rs`** : Algorithmes de manipulation de texte (ROT13), extracteurs réguliers (Regex) pour l'analyse de flux (IP, e-mails, domaines) et calcul de l'entropie de Shannon.

---

## 🚀 Guide d'Exécution

### 1. Mode Développement (Dans le conteneur `rust-labs`)
Utile pour compiler à la volée, exécuter les tests unitaires et modifier le code.

```bash
# Emplacement : HP@3dd494efbf68:/workspace/cyberchef_cli$

# Lancement de la suite de tests unitaires
cargo test

# Exécution d'une commande d'encodage
cargo run -- to-base64 "SupNum"

```

### 2. Mode Production (Depuis le terminal Windows PowerShell)

L'application est conteneurisée via un fichier `Dockerfile` multi-stage basé sur `rust:alpine` (étape de compilation) et `alpine:latest` (étape d'exécution), garantissant une image finale ultra-légère et isolée.

```powershell
# Emplacement : PS C:\Users\HP\compose-recipes\rust-venv\workspace\cyberchef_cli>

# Construction de l'image Docker
docker build -t cyberchef-cli-app .

# Exécution d'une opération via le conteneur jetable (--rm)
docker run --rm cyberchef-cli-app to-base64 "SupNum 2026"

```

---

## 🛠️ Liste des 15 Opérations Disponibles

| Catégorie | Commande | Description | Exemple d'appel Docker |
| --- | --- | --- | --- |
| **Encoding** | `to-base64` | Encodage standard en Base64 | `docker run --rm cyberchef-cli-app to-base64 "SupNum"` |
|  | `from-base64` | Décodage Base64 vers texte brut | `docker run --rm cyberchef-cli-app from-base64 "U3VwTnVt"` |
|  | `to-hex` | Encodage de texte en chaîne Hexadécimale | `docker run --rm cyberchef-cli-app to-hex "Rust"` |
|  | `from-hex` | Décodage d'une chaîne Hexadécimale | `docker run --rm cyberchef-cli-app from-hex "52757374"` |
|  | `to-url` | Encodage des caractères spéciaux (URL Encode) | `docker run --rm cyberchef-cli-app to-url "a & b"` |
|  | `from-url` | Décodage d'URL (URL Decode) | `docker run --rm cyberchef-cli-app from-url "a%20%26%20b"` |
| **Hashes** | `md5` | Calcul de l'empreinte MD5 (128 bits) | `docker run --rm cyberchef-cli-app md5 "admin"` |
|  | `sha1` | Calcul de l'empreinte SHA-1 (160 bits) | `docker run --rm cyberchef-cli-app sha1 "secret"` |
|  | `sha256` | Calcul de l'empreinte SHA-256 (256 bits) | `docker run --rm cyberchef-cli-app sha256 "SupNum"` |
|  | `sha512` | Calcul de l'empreinte SHA-512 (512 bits) | `docker run --rm cyberchef-cli-app sha512 "root"` |
| **Text Ops** | `rot13` | Chiffrement par substitution monoalphabétique | `docker run --rm cyberchef-cli-app rot13 "Hello"` |
|  | `extract-ips` | Extraction Regex des adresses IPv4 dans un texte | `docker run --rm cyberchef-cli-app extract-ips "Log: 10.0.0.1"` |
|  | `extract-emails` | Extraction Regex des adresses e-mails | `docker run --rm cyberchef-cli-app extract-emails "test@supnum.mr"` |
|  | `extract-domains` | Extraction Regex des noms de domaines / FQDN | `docker run --rm cyberchef-cli-app extract-domains "www.google.com"` |
|  | `entropy` | Calcul de l'entropie de Shannon (complexité) | `docker run --rm cyberchef-cli-app entropy "chaotique123!"` |

---

## 🧪 Robustesse et Tests

Le projet intègre des tests unitaires automatisés (`#[cfg(test)]`) couvrant l'ensemble des modules critiques. Ils valident :

1. La conformité des algorithmes de hachage par rapport aux valeurs de référence officielles.
2. Le comportement des décodeurs face à des chaînes mal formées ou corrompues (gestion des bulles d'erreurs avec `Result` et `anyhow`).

```

```