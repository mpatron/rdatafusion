# Architecture du projet

Ce dépôt est une application Rust qui exporte des tables PostgreSQL vers
Apache Parquet, puis interroge les fichiers avec Apache DataFusion.

## Stack technique

- Rust édition 2024.
- Tokio pour l'exécution asynchrone.
- `tokio-postgres` pour PostgreSQL.
- Apache Arrow et Parquet pour les batches et les fichiers.
- Apache DataFusion 56 pour l'enregistrement et l'interrogation des fichiers.
- `anyhow` pour les erreurs applicatives contextualisées.
- `tracing` et `tracing-subscriber` pour les logs.
- Ratatui et Crossterm pour l'interface TUI optionnelle.

Ne pas remplacer ces composants ni modifier leurs versions sans justification
explicite et sans mise à jour cohérente des tests et de cette documentation.

## Pipeline principal

Le déroulement standard est le suivant :

1. Lire la configuration PostgreSQL depuis les variables d'environnement.
2. Se connecter avec `tokio-postgres`.
3. Découvrir les tables des schémas utilisateur.
4. Exporter chaque table dans `parquet/<schema>/<table>.parquet`.
5. Charger les fichiers Parquet dans DataFusion.
6. Exécuter la requête d'exemple reproductible.
7. Afficher le résultat dans la console ou dans la TUI.

Ce pipeline doit rester valide lors d'une modification normale.

## Responsabilités des modules

### Point d'entrée

- `src/main.rs` initialise la journalisation hors TUI.
- Il orchestre le pipeline, les événements de progression et les modes texte/TUI.
- Il crée le dossier `parquet/`.
- Il ne doit pas dupliquer la logique des autres modules.

### Configuration

- `src/lib.rs` expose les modules partagés.
- `src/config.rs` lit `PGPASSWORD`, `PGHOST`, `PGPORT`, `PGUSER` et
  `PGDATABASE`.
- `PGPASSWORD` est obligatoire.
- Les valeurs par défaut sont `localhost`, `myuser` et `mydb`.
- `PGPORT` doit être un entier valide sur 16 bits.

### PostgreSQL

`src/postgres.rs` est responsable de :

- l'établissement de la connexion ;
- la découverte des tables des schémas utilisateur ;
- la découverte des colonnes ;
- la construction des requêtes d'export ;
- le streaming des lignes ;
- l'écriture par batches Parquet ;
- la finalisation des fichiers.

Les schémas système, dont `information_schema` et les schémas commençant par
`pg_`, ne sont pas exportés. Les noms de schéma, de table et de colonne doivent
être échappés comme identifiants SQL.

### Arrow et Parquet

`src/parquet.rs` est responsable de :

- la construction du schéma Arrow ;
- la création des `RecordBatch` ;
- la conversion des colonnes en `Option<String>` ;
- l'échappement des identifiants SQL ;
- l'encodage stable des composants de chemin.

Les colonnes PostgreSQL sont actuellement exportées sous forme de texte afin
d'éviter une conversion implicite. Toute nouvelle correspondance de type doit
être explicite, testée et documentée.

### DataFusion

`src/datafusion.rs` :

- crée un `SessionContext` ;
- enregistre les fichiers `actor`, `film_actor` et `film` du schéma `public` ;
- exécute la requête de jointure reproductible ;
- collecte les batches ;
- fournit les données structurées et leur représentation lisible.

Les fichiers attendus ne doivent pas être supposés présents sans vérification
ni erreur contextualisée.

### TUI

`src/tui.rs` affiche l'avancement avec Ratatui et Crossterm.

La TUI est activée seulement si `--tui` est demandé et si l'entrée et la sortie
sont des terminaux interactifs. Elle reçoit des événements explicites pour les
états de connexion, d'export, de requête, de succès et d'échec.

Le terminal brut, l'écran alternatif et le curseur doivent être restaurés dans
tous les cas. Les erreurs de la tâche principale et celles de restauration
doivent être gérées conjointement.

## Flux des données

```text
Variables d'environnement
        |
        v
src/config.rs
        |
        v
src/postgres.rs ----> PostgreSQL
        |
        v
src/parquet.rs ----> parquet/<schema>/<table>.parquet
        |
        v
src/datafusion.rs --> QueryResults
        |
        v
Console ou src/tui.rs
```

## Chemins de sortie

Les composants de schéma et de table sont encodés avant la construction du
chemin. Le résultat attendu reste sous `parquet/` :

- schéma : `parquet/<schema-encodé>/`
- table : `parquet/<schema-encodé>/<table-encodée>.parquet`

Un nom contenant `/`, des espaces ou des caractères non ASCII ne doit jamais
produire un chemin en dehors du dossier de sortie.

## Tests

- Les tests unitaires couvrent les fonctions pures et les modules concernés.
- `tests/postgres_availability.rs` vérifie PostgreSQL uniquement lorsqu'une
  instance accessible est configurée.
- Les tests ne doivent pas supposer que PostgreSQL est disponible.
- Les tests liés à PostgreSQL doivent être isolés et ne jamais écrire de
  mot de passe ou de secret dans les assertions, les journaux ou le code.
