---
name: rust-development
description: >
  Développer, corriger, refactoriser et tester le code Rust de ce dépôt.
  Utiliser ce skill lors de toute modification Rust, Cargo.toml ou test Rust,
  ainsi que pour les interactions avec Tokio, tokio-postgres, Apache Arrow,
  Apache Parquet ou Apache DataFusion.
---

# Développement Rust

## Utilisation

Avant toute modification, lire :

1. `Cargo.toml` et les modules concernés.
2. [Architecture du dépôt](../references/architecture.md).
3. [Conventions Rust du dépôt](../references/coding-standards.md).
4. Les tests existants et les implémentations similaires.

## Workflow

1. Identifier le comportement actuel et les fichiers concernés.
2. Faire une modification minimale qui préserve les API publiques.
3. Adapter les tests aux comportements ajoutés ou corrigés.
4. Exécuter les validations du dépôt.

## Validation

Exécuter au minimum :

```bash
cargo fmt --all -- --check
cargo check --all-targets
cargo test
```

Lorsque les outils sont disponibles :

```bash
cargo clippy --all-targets --all-features -- -D warnings
```

Pour PostgreSQL, exécuter séparément :

```bash
cargo test --test postgres_availability
```

Ce test dépend de `PGPASSWORD` et d'une instance PostgreSQL accessible.
Ne pas prétendre qu'il a réussi lorsqu'il n'a pas été exécuté.

Utiliser [.github/rust-development/scripts/check.sh](../../.github/rust-development/scripts/check.sh)
pour lancer les contrôles standard disponibles.
