# Architecture du projet

## Modules

- `src/main.rs` : point d'entrée, modes texte/TUI et orchestration du pipeline.
- `src/config.rs` : configuration PostgreSQL issue des variables d'environnement.
- `src/postgres.rs` : métadonnées, requêtes d'export, streaming et écriture.
- `src/parquet.rs` : schémas Arrow, batches, identifiants SQL et chemins.
- `src/datafusion.rs` : chargement des Parquet, requête d'exemple et résultat.
- `src/tui.rs` : progression Ratatui/Crossterm et restauration du terminal.
- `src/lib.rs` : exposition du module partagé `config`.
- `tests/postgres_availability.rs` : test d'intégration PostgreSQL conditionnel.

`src/main.rs` reste le point d'entrée binaire. Ne pas dupliquer une fonction ou
un type déjà disponible dans un module existant.

## Pipeline

```text
PG* + configuration
        |
        v
src/config.rs
        |
        v
src/postgres.rs -> métadonnées + flux
        |
        v
src/parquet.rs -> parquet/<schema>/<table>.parquet
        |
        v
src/datafusion.rs -> SessionContext + QueryResults
        |
        v
console ou src/tui.rs
```

## Configuration PostgreSQL

- `PGPASSWORD` est obligatoire.
- `PGHOST` vaut `localhost` par défaut.
- `PGPORT` est valide uniquement sur 16 bits lorsqu'il est fourni.
- `PGUSER` vaut `myuser` par défaut.
- `PGDATABASE` vaut `mydb` par défaut.

Ne jamais écrire de secret dans le code, les tests, les journaux ou la
documentation.

## PostgreSQL et export

`src/postgres.rs` découvre les tables depuis `pg_catalog.pg_tables`, à
l'exclusion de `information_schema` et des schémas commençant par `pg_`. Il
découvre ensuite les colonnes depuis `information_schema.columns`.

Les identifiants dynamiques sont échappés avec des guillemets doubles. Les
valeurs de requête sont paramétrées avec `$1`, `$2`, etc. La lecture utilise
`query_raw()` et des batches bornés.

## Arrow et Parquet

`src/parquet.rs` crée actuellement un schéma nullable de type `Utf8` pour chaque
colonne. Les valeurs PostgreSQL sont exportées sous forme de texte afin d'éviter
une conversion implicite.

Toute nouvelle correspondance PostgreSQL → Arrow doit être explicite, testée,
documentée et observée dans les tests.

Chaque fichier est écrit dans :

```text
parquet/<composant-schéma-encodé>/<composant-table-encodé>.parquet
```

L'encodage des composants doit empêcher tout nom de produire un chemin hors de
`parquet/`. Le writer doit être fermé avec `close()` après les écritures.

## DataFusion

`src/datafusion.rs` charge les exportations `public/actor.parquet`,
`public/film_actor.parquet` et `public/film.parquet`, puis exécute la requête
d'exemple reliant les films aux acteurs.

Ne pas supposer que ces fichiers existent : vérifier le chemin et retourner une
erreur contextualisée. Conserver la requête reproductible tant qu'un changement
n'est pas demandé explicitement.

## TUI

La TUI n'est active que si `--tui` est demandé et si stdin/stdout sont des
terminaux. Hors TUI, conserver des logs lisibles.

Les événements représentent au minimum : connexion, export démarré, table
démarrée, table terminée, requête, succès et échec.

Le terminal doit être restauré dans tous les cas : mode brut, écran alternatif
et curseur. Les erreurs du pipeline et de restauration doivent être combinées.
