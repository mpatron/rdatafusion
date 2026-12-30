# Conventions Rust du dépôt

## Code

- Respecter l'édition Rust 2024 et les technologies déclarées dans `Cargo.toml`.
- Favoriser les fonctions courtes ayant une responsabilité unique.
- Respecter `snake_case`, `PascalCase` et `SCREAMING_SNAKE_CASE`.
- Préférer les références lorsque la propriété n'est pas nécessaire.
- Préférer `&str` à `&String` et `&[T]` à `&Vec<T>`.
- Eviter les clones et conversions intermédiaires inutiles.
- Utiliser `Arc<T>` uniquement pour un partage de propriété justifié.
- Ne pas utiliser `unsafe` sans justification technique explicite.
- Ne pas ajouter de dépendance sans justification.

## Erreurs et asynchrone

- Utiliser `Result<T, E>` pour les opérations récupérables.
- Propager avec `?` et contextualiser avec `anyhow::Context`.
- Eviter `unwrap()` et `expect()` dans le code de production.
- Eviter les opérations bloquantes dans les fonctions async.
- Utiliser `spawn_blocking` pour une opération bloquante appropriée.
- Ne pas conserver de mutex synchrone pendant un `.await`.
- Ne pas créer de runtime Tokio imbriqué.

## PostgreSQL

- Utiliser les méthodes typées de `tokio-postgres`.
- Paramétrer les valeurs de requête.
- Échapper les noms de schéma, table et colonne comme identifiants SQL.
- Ne jamais interpoler une valeur utilisateur dans du SQL.
- Exporter avec `SELECT` uniquement.
- Ne pas exporter les schémas système.
- Préserver les valeurs NULL.
- Lire via un flux plutôt que charger une table entière en mémoire.
- Conserver les batches bornés.

## Arrow, Parquet et DataFusion

- Construire des schémas Arrow cohérents avec les résultats exportés.
- Utiliser des `RecordBatch` cohérents et limiter les copies.
- Privilégier les opérations vectorisées.
- Finaliser chaque fichier Parquet avec `close()`.
- Supprimer ou remplacer un fichier incomplet lorsqu'une telle opération est sûre.
- Ne jamais inventer une API DataFusion ou Arrow.
- Respecter Apache DataFusion 56.
- Ne jamais effectuer une conversion PostgreSQL → Arrow silencieuse ou ambiguë.
- Prévoir des tests pour les valeurs NULL et les cas limites.

## TUI

- Ne pas initialiser `tracing_subscriber` en mode TUI.
- Communiquer uniquement avec des événements explicites.
- Conserver les états connexion, export, requête, succès et échec.
- Limiter les journaux affichés.
- Restaurer le mode brut, l'écran alternatif et le curseur dans tous les cas.
- Combiner les erreurs du pipeline avec les erreurs de restauration.

## Tests

Toute modification fonctionnelle doit avoir des tests adaptés.

Prévoir selon le changement :

- Tests unitaires des fonctions pures.
- Tests d'identifiants SQL échappés.
- Tests d'encodage des chemins.
- Tests de schéma Arrow et de `RecordBatch`.
- Tests de configuration avec plusieurs variables d'environnement.
- Tests d'erreurs, d'entrées vides et de valeurs NULL.
- Tests de progression TUI.
- Test d'intégration PostgreSQL uniquement si l'instance est disponible.

Ne pas supprimer un test existant. Ne pas supposer PostgreSQL disponible.

## Journalisation et documentation

- Utiliser `tracing` pour les événements techniques.
- Hors TUI, conserver des logs lisibles et configurables.
- Ne jamais journaliser un mot de passe ou un secret.
- Documenter les API publiques uniquement lorsqu'elles sont nouvelles ou
  significativement modifiées.
- Eviter les commentaires qui répètent le code.
