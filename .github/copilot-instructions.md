# Instructions permanentes pour ce dépôt

## Projet

Ce dépôt est une application Rust exemplifiant un pipeline de données :
PostgreSQL vers Apache Arrow/Parquet, puis interrogation des fichiers avec Apache DataFusion.

- Édition Rust : 2024.
- Runtime asynchrone : Tokio.
- Accès PostgreSQL : `tokio-postgres`.
- Formats de données : Apache Arrow et Parquet.
- Moteur de requête : Apache DataFusion 56.
- Interface optionnelle : Ratatui et Crossterm.
- Gestion des erreurs : `anyhow`.
- Journalisation : `tracing` et `tracing-subscriber`.

Ne pas changer les technologies principales ou les versions du projet sans demander une justification explicite.

## Architecture

Respecter la séparation actuelle des responsabilités :

- `src/main.rs` orchestre le pipeline et les modes texte/TUI.
- `src/config.rs` lit la configuration PostgreSQL depuis les variables d'environnement.
- `src/postgres.rs` découvre les tables, construit les requêtes d'export et écrit les données.
- `src/parquet.rs` construit les schémas Arrow, les `RecordBatch` et encode les composants de chemin.
- `src/datafusion.rs` charge les fichiers Parquet et exécute la requête d'exemple.
- `src/tui.rs` affiche la progression avec Ratatui.
- `src/lib.rs` expose les modules partagés.
- `tests/postgres_availability.rs` vérifie la disponibilité réelle de PostgreSQL.

`src/main.rs` est le point d'entrée binaire. Éviter de dupliquer des fonctions ou des types déjà disponibles dans un module existant.

Le pipeline standard doit rester :

1. Lire la configuration PostgreSQL.
2. Se connecter à PostgreSQL.
3. Lister les schémas utilisateur et leurs tables.
4. Exporter chaque table dans `parquet/<schema>/<table>.parquet`.
5. Charger les fichiers Parquet dans DataFusion.
6. Exécuter la requête d'exemple.
7. Afficher le résultat en texte ou dans le TUI.

Toute modification doit préserver ce déroulement global sauf demande contraire explicite.

## Configuration PostgreSQL

- `PGPASSWORD` est obligatoire.
- `PGHOST` vaut `localhost` par défaut.
- `PGPORT` est optionnel.
- `PGUSER` vaut `myuser` par défaut.
- `PGDATABASE` vaut `mydb` par défaut.

Conserver la configuration dans les variables d'environnement.

- Ne jamais écrire de mot de passe ou de secret dans le code, les tests, les journaux ou la documentation.
- Valider `PGPORT` comme entier valide sur 16 bits.
- Préférer les méthodes typées de `tokio-postgres`.
- Paramétrer les valeurs de requête.
- Toujours entourer les noms de schéma, de table et de colonne avec des identifiants SQL correctement échappés.
- Ne jamais interpoler directement une valeur utilisateur dans du SQL.

## Export PostgreSQL vers Parquet

- Exporter les tables des schémas utilisateur, pas les schémas système.
- Préserver les lignes, les colonnes et les valeurs NULL.
- Les colonnes sont actuellement exportées sous forme de texte afin d'éviter les conversions implicites.
- Utiliser un flux de lecture PostgreSQL plutôt que charger une table entière en mémoire.
- Conserver les batches bornés, avec une taille adaptée aux ressources disponibles.
- Construire des `RecordBatch` Arrow cohérents avec le schéma de sortie.
- Finaliser chaque fichier Parquet avec `close()` après l'écriture.
- Supprimer ou remplacer les fichiers incomplets en cas d'échec lorsque cela est sûr.
- Encoder les composants de chemin de manière stable.
- Empêcher les noms de schéma ou de table de produire des chemins en dehors de `parquet/`.
- Ajouter des contextes `anyhow` utiles à chaque opération susceptible d'échouer.

Ne pas introduire de conversion PostgreSQL vers Arrow silencieuse ou ambiguë.
Toute nouvelle correspondance de types doit être explicite, testée et documentée.

## DataFusion et Arrow

- Respecter la version Apache DataFusion définie dans `Cargo.toml`.
- Réutiliser les API déjà utilisées dans le projet.
- Ne jamais inventer une API DataFusion ou Arrow.
- Éviter les conversions inutiles de `RecordBatch`.
- Privilégier les opérations vectorisées.
- Limiter les copies et les allocations intermédiaires.
- Prévoir des tests sur les valeurs NULL et les cas limites.
- Ne pas supposer que les fichiers `actor.parquet`, `film_actor.parquet` ou `film.parquet` existent sans vérification ni erreur contextualisée.

La requête DataFusion actuelle doit rester reproductible tant qu'une modification n'en redéfinit pas explicitement le comportement.

## Interface TUI

- `--tui` n'est actif que si l'entrée et la sortie sont des terminaux interactifs.
- Hors TUI, conserver un affichage journalisé et lisible dans la console.
- Ne jamais initialiser `tracing_subscriber` dans le mode TUI.
- Communiquer la progression uniquement avec des événements explicites.
- Restaurer le terminal dans tous les cas : mode brut désactivé, écran alternatif quitté et curseur restauré.
- Gérer conjointement les erreurs de la tâche principale et les erreurs de restauration du terminal.
- Conserver les logs TUI bornés.

Toute modification TUI doit préserver les états connexion, export, requête, succès et échec.

## Conventions Rust

- Respecter `snake_case`, `PascalCase` et `SCREAMING_SNAKE_CASE`.
- Favoriser les fonctions courtes avec une responsabilité unique.
- Éviter les abstractions inutiles.
- Utiliser les références lorsque la propriété n'est pas nécessaire.
- Éviter les appels `clone()` inutiles.
- Préférer `&str` à `&String` et `&[T]` à `&Vec<T>`.
- Utiliser `Arc<T>` uniquement pour un partage de propriété justifié.
- Ne pas conserver un mutex synchrone pendant un `.await`.
- Éviter les opérations bloquantes dans les fonctions async.
- Utiliser `spawn_blocking` pour une opération bloquante appropriée.
- Ne pas créer de runtime Tokio imbriqué.
- Ne pas utiliser `unsafe` sans justification technique explicite.
- Utiliser `Result<T, E>` pour les erreurs récupérables.
- Préférer la propagation avec `?` et des contextes `anyhow`.
- Éviter `unwrap()` et `expect()` dans le code de production, sauf invariant documenté.

## Tests

Toute modification fonctionnelle doit avoir des tests adaptés.

Prévoir :

- Tests unitaires pour les fonctions pures.
- Tests d'identifiants SQL échappés.
- Tests d'encodage des chemins.
- Tests de schéma Arrow et de `RecordBatch`.
- Tests de configuration avec plusieurs variables d'environnement.
- Tests d'erreurs et de cas limites.
- Tests des valeurs NULL.
- Tests d'intégration PostgreSQL uniquement lorsque la base est disponible.

Ne pas supprimer un test existant pour faire passer une modification.
Ne pas supposer que PostgreSQL est disponible dans les tests unitaires.

## Validation obligatoire

Après chaque modification Rust, exécuter au minimum :

```bash
cargo fmt --all -- --check
cargo check --all-targets
cargo test
```

Lorsqu'elles sont disponibles et compatibles avec le dépôt, exécuter également :

```bash
cargo clippy --all-targets --all-features -- -D warnings
```

Pour le test de disponibilité PostgreSQL :

```bash
cargo test --test postgres_availability
```

Ce test nécessite `PGPASSWORD` et une instance PostgreSQL accessible.
Si cette dépendance externe n'est pas disponible, indiquer clairement que le test n'a pas été exécuté.

Le script local `.github/instructions/scripts/check.sh` peut lancer les contrôles standard.
Ne jamais déclarer une validation réussie si la commande n'a pas été exécutée.

## Modification du code existant

Avant de modifier :

1. Lire `Cargo.toml`, les modules concernés et les tests existants.
2. Identifier le comportement actuel.
3. Rechercher une implémentation similaire dans le dépôt.
4. Faire une modification minimale.
5. Préserver les API publiques sans demande contraire.
6. Adapter les tests.
7. Exécuter les validations disponibles.

Ne pas ajouter de dépendance sans justification.
Ne pas refactoriser un module sans rapport avec la demande.
Ne pas inclure de fichiers générés sous `parquet/`, `target/` ou de données locales dans les modifications.

## Documentation et réponse finale

Documenter les API publiques uniquement lorsqu'elles sont nouvelles ou significativement modifiées.
Éviter les commentaires qui répètent simplement le code.

Après une modification, fournir :

- Les fichiers modifiés.
- Un résumé des changements.
- La justification technique.
- Les commandes de validation exécutées.
- Les résultats obtenus.
- Les tests ou validations non exécutés et leurs raisons.

Rester concis, factuel et précis.
