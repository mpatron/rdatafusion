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
unzip tests/dvdrental/dvdrental.zip.bin -d /tmp
PGPASSWORD="${PG_PASSWORD}" pg_restore --host=localhost --username=${PG_USER} --dbname=${PG_DB} --verbose --clean --if-exists --no-owner /tmp/dvdrental.tar
PGPASSWORD="${PG_PASSWORD}" psql --host=localhost --username=${PG_USER} --dbname=${PG_DB} --command='\dt+'
~~~

## Run

~~~bash
cargo fmt --
cargo build
PGPASSWORD="${PG_PASSWORD}"  target/debug/rdatafusion
~~~
