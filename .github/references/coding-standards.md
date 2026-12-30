# Conventions Rust du dépôt

Ces règles complètent les conventions générales Rust et sont adaptées à
l'architecture de ce projet.

## Organisation du code

- Respecter l'édition Rust 2024 déclarée dans `Cargo.toml`.
- Respecter la séparation actuelle des modules :
  configuration, PostgreSQL, Arrow/Parquet, DataFusion et TUI.
- Favoriser les fonctions courtes ayant une responsabilité unique.
- Eviter les modules, fonctions ou types dupliqués.
- Utiliser les API déjà présentes avant d'ajouter une abstraction.
- Ne pas refactoriser un module sans rapport avec la demande.
- Ne pas ajouter de dépendance sans justification technique.

## Nommage

- `snake_case` pour les fonctions, variables et modules.
- `PascalCase` pour les structures, enums et traits.
- `SCREAMING_SNAKE_CASE` pour les constantes.
- Utiliser des noms précis, en accord avec les responsabilités PostgreSQL,
  Arrow/Parquet, DataFusion ou TUI.

## Ownership et références

- Utiliser une référence lorsque la propriété n'est pas nécessaire.
- Préférer `&str` à `&String` pour les paramètres textuels.
- Préférer `&[T]` à `&Vec<T>`.
- Eviter les appels `clone()` inutiles.
- Utiliser `Arc<T>` uniquement pour un partage de propriété justifié.
- Ne pas garder de mutex synchrone pendant un `.await`.
- Ne pas utiliser `unsafe` sans justification technique explicite.

## Erreurs

- Utiliser `Result<T, E>` pour toute opération récupérable.
- Propager les erreurs avec `?`.
- Utiliser `anyhow::Context` pour ajouter le contexte utile à chaque opération
  susceptible d'échouer :
  connexion, métadonnées, lecture des lignes, batch, fichier et finalisation.
- Eviter `unwrap()` et `expect()` dans le code de production.
- Leur usage peut être limité à un test ou à un invariant documenté.
- Ne jamais fournir une erreur silencieuse ou un succès factice.

## Asynchrone

- Respecter le runtime Tokio existant.
- Ne pas créer de runtime Tokio imbriqué.
- Eviter les opérations bloquantes dans une tâche async.
- Utiliser `spawn_blocking` pour une opération bloquante appropriée.
- Ne pas maintenir de mutex synchrone pendant une attente `.await`.
- Gérer explicitement les erreurs des tâches et des opérations TUI.

## PostgreSQL

- Lire `PGPASSWORD` depuis l'environnement ; ne jamais le mettre en dur.
- Valider `PGPORT` comme entier sur 16 bits.
- Utiliser les méthodes typées de `tokio-postgres`.
- Paramétrer les valeurs de requête avec `$1`, `$2`, etc.
- Entourer les schémas, tables et colonnes dynamiques avec des identifiants SQL
  correctement échappés.
- Ne jamais interpoler directement une valeur utilisateur dans du SQL.
- Exporter avec `SELECT` uniquement.
- Ne pas exporter les schémas système.
- Préserver les valeurs NULL.

## Streaming et batches

- Lire les tables via le flux PostgreSQL, sans charger toute la table en mémoire.
- Conserver des batches bornés.
- Construire des `RecordBatch` Arrow cohérents avec le schéma de sortie.
- Finaliser chaque fichier Parquet avec `close()`.
- Supprimer ou remplacer un fichier incomplet lorsqu'une telle opération est sûre.
- Ajouter un contexte à toutes les opérations de fichier et d'écriture.

## Encodage Arrow et chemins

- Les colonnes sont actuellement représentées comme `Utf8` avec une valeur
  optionnelle.
- Utiliser une correspondance PostgreSQL vers Arrow explicite et documentée.
- Ne jamais effectuer une conversion silencieuse ou ambiguë.
- Rejeter ou signaler clairement un type PostgreSQL non pris en charge.
- Encoder les composants de chemin de manière stable.
- Empêcher tout nom de schéma ou de table de produire un chemin hors de
  `parquet/`.

## DataFusion

- Respecter Apache DataFusion 56 et les types Apache Arrow.
- Réutiliser les API utilisées dans le projet.
- Ne jamais inventer une API DataFusion ou Arrow.
- Privilégier les opérations vectorisées.
- Eviter les copies et conversions intermédiaires inutiles.
- Vérifier la présence des fichiers avant toute requête sensible.
- Conserver la requête d'exemple reproductible, sauf modification explicite.
- Prévoir des tests pour les valeurs NULL et les cas limites.

## Interface TUI

- Initialiser `tracing_subscriber` uniquement hors mode TUI.
- Activer `--tui` uniquement lorsque stdin et stdout sont des terminaux.
- Communiquer la progression uniquement avec des événements explicites.
- Conserver les états connexion, export, requête, succès et échec.
- Restaurer en tous les cas :
  - le mode brut ;
  - l'écran alternatif ;
  - le curseur.
- Conserver les logs TUI bornés.
- Gérer ensemble les erreurs du pipeline et les erreurs de restauration.

## Tests

Toute modification fonctionnelle doit avoir des tests adaptés.

Ajouter des tests unitaires pour :

- les fonctions pures ;
- les identifiants SQL échappés ;
- l'encodage des composants de chemin ;
- les schémas Arrow ;
- les `RecordBatch` ;
- les valeurs NULL ;
- la configuration et les différentes variables d'environnement ;
- les erreurs et les cas limites ;
- la construction des requêtes d'export ;
- les transitions de progression de la TUI.

Ne pas supprimer un test existant pour faire passer une modification.
Ne pas supposer que PostgreSQL est disponible dans les tests unitaires.
Ajouter un test d'intégration PostgreSQL uniquement lorsque la base est
accessible et que les données sont isolées ou nettoyées.

## Journalisation

- Utiliser `tracing` pour les événements techniques.
- Hors TUI, afficher des logs lisibles et configurables.
- Ne pas initialiser `tracing_subscriber` dans le mode TUI.
- Ne jamais journaliser un mot de passe ou un secret.
- Inclure des chemins, noms de table ou comptages uniquement lorsque cela est
  utile au diagnostic.

## Validation

Après toute modification Rust, exécuter au minimum :

```bash
cargo fmt --all -- --check
cargo check --all-targets
cargo test
```

Lorsque les outils sont disponibles :

```bash
cargo clippy --all-targets --all-features -- -D warnings
```

Pour le test de disponibilité PostgreSQL :

```bash
cargo test --test postgres_availability
```

Ce test nécessite `PGPASSWORD` et une instance PostgreSQL accessible. S'il n'est
pas disponible, indiquer clairement qu'il n'a pas été exécuté.

Le script [.github/scripts/check.sh](/home/mickael/Documents/rust/rdatafusion/.github/scripts/check.sh)
peut lancer les contrôles standard.

Ne jamais déclarer une validation réussie si la commande n'a pas été exécutée.

## Documentation

- Documenter les API publiques uniquement lorsqu'elles sont nouvelles ou
  significativement modifiées.
- Utiliser Rustdoc pour les fonctions publiques concernées.
- Eviter les commentaires qui répètent simplement le code.
- Ne pas inclure de fichiers générés sous `parquet/`, `target/` ou de données
  locales dans les modifications.
