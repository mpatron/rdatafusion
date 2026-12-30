# PostgreSQL/dvdrental -> DataFusion -> parquet

Ceci est un exemple pour montrer que rust est non seulement rapide mais aussi la puissance de DataFusion.

## Exporter les tables PostgreSQL en Parquet

Le programme exporte chaque table des schémas utilisateur dans un fichier
`parquet/<schema>/<table>.parquet`. Les identifiants de chemin sont encodés si
nécessaire. Les colonnes sont exportées en texte afin de prendre en charge les
différents types PostgreSQL sans conversion implicite.

Définir `PGPASSWORD` ainsi que, si nécessaire, `PGHOST`, `PGPORT`, `PGUSER` et
`PGDATABASE`, puis lancer :

~~~bash
cargo run
~~~

Les valeurs par défaut de connexion sont `localhost`, `myuser` et `mydb`.

Pour suivre l'export dans un tableau de bord terminal Ratatui :

~~~bash
cargo run -- --tui
~~~

Le mode tableau de bord nécessite un terminal interactif. Il affiche la
progression des exports, les événements récents et le résultat DataFusion ;
appuyez sur une touche pour revenir au terminal. Sans terminal interactif,
l'application conserve son affichage texte habituel.

## Structure du code

- `src/main.rs` orchestre l’application.
- `src/config.rs` lit la configuration PostgreSQL depuis l’environnement.
- `src/postgres.rs` gère la connexion et l’export des tables.
- `src/parquet.rs` construit les schémas et fichiers Arrow/Parquet.
- `src/datafusion.rs` charge les fichiers Parquet et exécute la requête d’exemple.
- `src/tui.rs` affiche la progression dans le mode terminal interactif.

## Copilot

Faire le "/create-skill" dans vscode.

## podman

~~~bash
podman kill $(podman ps -q)
podman kill --all
podman rm $(podman ps -a -q)
podman rm --force --all
podman rmi $(podman images -q)
podman rmi --all --force
podman image prune --all --force
podman container prune --force
podman volume prune --force
podman network prune --force
podman system prune --all --force
podman system prune --external --force
~~~

## Installation de postgresql avec podman dans un pod (♥♥ préféré ♥♥)

PostgreSQL et pdAdmin 4, en même temps dans un pod pour un petit developpement rapide ou non.

### Lancement dans podman

Lancer bin/pgcreate.sh

### Configuration de pgadmin4

![Nommer le serveur](images/pgadmin1.png "Nommer le serveur")

![Mettre ip 0.0.0.0](images/pgadmin2.png "Mettre ip 0.0.0.0")

![Connecter](images/pgadmin3.png "Connecter")

### Suppression du pod

Lancer bin/pgdelete.sh

### Debug

Voir s'il y a des données

~~~bash
sudo ls -la $(podman volume inspect database | jq '.[].Mountpoint' | tr -d '"')
~~~

## DVDRental

Il faut charger la base dvdrental.

~~~bash
unzip data/dvdrental.zip.bin -d /tmp
PG_PASSWORD=$(podman secret inspect mysecretpostgrespassword --showsecret | jq '.[].SecretData')
PGPASSWORD="${PG_PASSWORD}" pg_restore --host=localhost --username=${PG_USER} --dbname=${PG_DB} --verbose --clean --if-exists --no-owner /tmp/dvdrental.tar
PGPASSWORD="${PG_PASSWORD}" psql --host=localhost --username=${PG_USER} --dbname=${PG_DB} --command="VACUUM (VERBOSE, ANALYZE);"
PGPASSWORD="${PG_PASSWORD}" psql --host=localhost --username=${PG_USER} --dbname=${PG_DB} --command='\dt+'
~~~

## Run

~~~bash
# Pour afficher toutes les dépendances ayant une mise à jour disponible :
# sudo dnf install openssl-devel pkgconf-pkg-config
cargo install cargo-outdated
cargo outdated
# Pour mettre à jour toutes les dépendances vers les dernières versions autorisées :
cargo install cargo-edit
cargo upgrade --verbose --verbose
cargo update
# Pour formater le code
cargo fmt --
# Pour lancer les tests (la base PostgreSQL doit être démarrée et PGPASSWORD défini)
cargo test
# Pour lancer uniquement le test d'intégration PostgreSQL
cargo test --test postgres_availability
# Pour compiler le code
cargo build
# cargo build --release
# Pour le lancer
PGPASSWORD="${PG_PASSWORD}" target/debug/rdatafusion
# PGPASSWORD="${PG_PASSWORD}" time -v target/release/rdatafusion
~~~

Pour information sur la taille des livrables

~~~bash
user@localhost:~$ ls -lah target/{release,debug}/rdatafusion
-rwxr-xr-x. 2 user user 1,2G 16 déc.  11:12 target/debug/rdatafusion
-rwxr-xr-x. 2 user user 183M 16 déc.  11:17 target/release/rdatafusion
~~~

## Resulats

~~~bash
user@localhost:~$ PGPASSWORD="${PG_PASSWORD}"  target/debug/rdatafusion
2026-11-23T22:03:17.186733Z  INFO rdatafusion: Starting PostgreSQL export
2026-11-23T22:03:17.186836Z  INFO rdatafusion: Connecting to PostgreSQL
2026-11-23T22:03:17.253361Z  INFO rdatafusion: Connected to PostgreSQL
2026-11-23T22:03:17.253463Z  INFO rdatafusion: Created output directory output=parquet
2026-11-23T22:03:17.256145Z  INFO rdatafusion: Found PostgreSQL tables to export table_count=15
2026-11-23T22:03:17.256182Z  INFO rdatafusion: Starting table export schema="public" table="actor"
2026-11-23T22:03:17.268155Z  INFO rdatafusion: Table export completed schema="public" table="actor" rows=200 output=parquet/public/actor.parquet
2026-11-23T22:03:17.268265Z  INFO rdatafusion: Starting table export schema="public" table="address"
2026-11-23T22:03:17.288756Z  INFO rdatafusion: Table export completed schema="public" table="address" rows=603 output=parquet/public/address.parquet
2026-11-23T22:03:17.288878Z  INFO rdatafusion: Starting table export schema="public" table="category"
2026-11-23T22:03:17.292907Z  INFO rdatafusion: Table export completed schema="public" table="category" rows=16 output=parquet/public/category.parquet
2026-11-23T22:03:17.292986Z  INFO rdatafusion: Starting table export schema="public" table="city"
2026-11-23T22:03:17.303680Z  INFO rdatafusion: Table export completed schema="public" table="city" rows=600 output=parquet/public/city.parquet
2026-11-23T22:03:17.303796Z  INFO rdatafusion: Starting table export schema="public" table="country"
2026-11-23T22:03:17.308553Z  INFO rdatafusion: Table export completed schema="public" table="country" rows=109 output=parquet/public/country.parquet
2026-11-23T22:03:17.308630Z  INFO rdatafusion: Starting table export schema="public" table="customer"
2026-11-23T22:03:17.327276Z  INFO rdatafusion: Table export completed schema="public" table="customer" rows=599 output=parquet/public/customer.parquet
2026-11-23T22:03:17.327374Z  INFO rdatafusion: Starting table export schema="public" table="film"
2026-11-23T22:03:17.362067Z  INFO rdatafusion: Table export completed schema="public" table="film" rows=1000 output=parquet/public/film.parquet
2026-11-23T22:03:17.362165Z  INFO rdatafusion: Starting table export schema="public" table="film_actor"
2026-11-23T22:03:17.401235Z  INFO rdatafusion: Table export completed schema="public" table="film_actor" rows=5462 output=parquet/public/film_actor.parquet
2026-11-23T22:03:17.401325Z  INFO rdatafusion: Starting table export schema="public" table="film_category"
2026-11-23T22:03:17.413319Z  INFO rdatafusion: Table export completed schema="public" table="film_category" rows=1000 output=parquet/public/film_category.parquet
2026-11-23T22:03:17.413457Z  INFO rdatafusion: Starting table export schema="public" table="inventory"
2026-11-23T22:03:17.458522Z  INFO rdatafusion: Table export completed schema="public" table="inventory" rows=4581 output=parquet/public/inventory.parquet
2026-11-23T22:03:17.458607Z  INFO rdatafusion: Starting table export schema="public" table="language"
2026-11-23T22:03:17.462349Z  INFO rdatafusion: Table export completed schema="public" table="language" rows=6 output=parquet/public/language.parquet
2026-11-23T22:03:17.462401Z  INFO rdatafusion: Starting table export schema="public" table="payment"
2026-11-23T22:03:17.676638Z  INFO rdatafusion: Table export completed schema="public" table="payment" rows=14596 output=parquet/public/payment.parquet
2026-11-23T22:03:17.676740Z  INFO rdatafusion: Starting table export schema="public" table="rental"
2026-11-23T22:03:17.937786Z  INFO rdatafusion: Table export completed schema="public" table="rental" rows=16044 output=parquet/public/rental.parquet
2026-11-23T22:03:17.937883Z  INFO rdatafusion: Starting table export schema="public" table="staff"
2026-11-23T22:03:17.942557Z  INFO rdatafusion: Table export completed schema="public" table="staff" rows=2 output=parquet/public/staff.parquet
2026-11-23T22:03:17.942638Z  INFO rdatafusion: Starting table export schema="public" table="store"
2026-11-23T22:03:17.946945Z  INFO rdatafusion: Table export completed schema="public" table="store" rows=2 output=parquet/public/store.parquet
2026-11-23T22:03:17.947079Z  INFO rdatafusion: Loading Parquet files into DataFusion
2026-11-23T22:03:17.949688Z  INFO rdatafusion: Registering Parquet files
2026-11-23T22:03:17.954763Z  INFO rdatafusion: Executing DataFusion query
+---------------------+-------------+
| title               | actor_count |
+---------------------+-------------+
| Lambs Cincinatti    | 15          |
| Boondock Ballroom   | 13          |
| Chitty Lock         | 13          |
| Dracula Crystal     | 13          |
| Crazy Home          | 13          |
| Random Go           | 13          |
| Mummy Creatures     | 13          |
| Titanic Boondock    | 12          |
| Arabia Dogma        | 12          |
| Hellfighters Sierra | 12          |
+---------------------+-------------+
2026-11-23T22:03:18.005111Z  INFO rdatafusion: End DataFusion query
2026-11-23T22:03:18.005312Z  INFO rdatafusion: Program completed successfully
user@localhost:~$
~~~

## datafusion-cli

~~~bash
# https://datafusion.apache.org/user-guide/cli/datasources.html
cargo install datafusion-cli
datafusion-cli -c "show all;"
cd ~/Documents/rust/rdatafusion/tests
ls -la data
datafusion-cli -c "select * from data"

datafusion-cli -c "
CREATE EXTERNAL TABLE actor STORED AS PARQUET LOCATION 'parquet/public/actor.parquet';
CREATE EXTERNAL TABLE customer STORED AS PARQUET LOCATION 'parquet/public/customer.parquet';
CREATE EXTERNAL TABLE payment STORED AS PARQUET LOCATION 'parquet/public/payment.parquet';
select count(*) from actor;
SELECT customer.customer_id, customer.first_name, customer.last_name, payment.amount
FROM customer
LEFT JOIN payment ON customer.customer_id = payment.customer_id
ORDER BY payment.amount DESC
LIMIT 10;
"
~~~
