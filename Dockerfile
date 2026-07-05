# Stage 1: Compilation de l'application
FROM rust:alpine AS builder
RUN apk add --no-cache musl-dev

WORKDIR /usr/src/cyberchef_cli
COPY . .

# Compilation en mode Release pour optimiser les performances et la taille
RUN cargo build --release

# Stage 2: Image finale d'exécution minimale
FROM alpine:latest

# Récupération du binaire compilé depuis le stage précédent
COPY --from=builder /usr/src/cyberchef_cli/target/release/cyberchef_cli /usr/local/bin/cyberchef_cli

# Définition du point d'entrée par défaut
ENTRYPOINT ["cyberchef_cli"]