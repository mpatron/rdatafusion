# Instructions permanentes pour ce dépôt

## Projet

Application Rust exemplifiant le pipeline PostgreSQL → Apache Arrow/Parquet →
Apache DataFusion.

- Rust édition 2024 ; Tokio ; `tokio-postgres`.
- Apache DataFusion 56 ; Apache Arrow/Parquet.
- `anyhow` pour les erreurs ; `tracing` pour les journaux.
- Ratatui/Crossterm pour la TUI optionnelle.

Ne pas changer ces technologies ou leurs versions sans justification explicite.

## Pipeline permanent

1. Lire la configuration PostgreSQL.
2. Se connecter.
3. Lister les schémas utilisateur et leurs tables.
4. Exporter dans `parquet/<schema>/<table>.parquet`.
5. Charger les Parquet dans DataFusion.
6. Exécuter la requête d'exemple.
7. Afficher le résultat en texte ou dans la TUI.

## Exigences principales

- Préserver les fonctionnalités et la séparation des modules existants.
- Conserver `PGPASSWORD` obligatoire et les valeurs par défaut documentées.
- Protéger les identifiants SQL, les composants de chemin et les secrets.
- Préserver les valeurs NULL et utiliser des conversions PostgreSQL → Arrow
  explicites.
- Utiliser le streaming PostgreSQL avec des batches bornés.
- Finaliser les fichiers Parquet et contextualiser les erreurs avec `anyhow`.
- Conserver la TUI terminal-safe et ses états connexion, export, requête,
  succès et échec.
- Ne pas supprimer de tests existants ni supposer PostgreSQL disponible.
- Ne pas inclure de fichiers générés sous `parquet/`, `target/` ou de données
  locales dans les modifications.

## Références

- [Architecture du dépôt](references/architecture.md)
- [Conventions Rust du dépôt](references/coding-standards.md)
- [Script de validation](rust-development/scripts/check.sh)
