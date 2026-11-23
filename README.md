# PostgreSQL/dvdrental -> DataFusion -> parquet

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

### Installation du pod

~~~bash
# === Variables de travail ===
PG_DB="mydb"
PG_USER="myuser"
PG_PASSWORD="HelloWorld!"
POSTGRES_PODNAME="pg"
POSTGRES_IMAGE="docker.io/library/postgres"
POSTGRES_VERSION="19"
# POSTGRES_VERSION="latest"
GREEN='\033[0;32m'
NOCOLOR='\033[0m'
# ============================

# === Podman =================
podman volume create --ignore database
printf "${PG_PASSWORD}" | podman secret create --replace mysecretpostgrespassword -
podman secret inspect mysecretpostgrespassword --showsecret | jq '.[].SecretData'
if podman pod exists ${POSTGRES_PODNAME} ; then
  echo "Le pod ${POSTGRES_PODNAME} existe déjà."
else
  podman pod create --name ${POSTGRES_PODNAME} --publish 9876:80 --publish 5432:5432
  echo "Le pod ${POSTGRES_PODNAME} a été créé."
fi
# podman pod rm postgres
podman pull docker.io/dpage/pgadmin4:latest
podman run --detach --rm --pod=${POSTGRES_PODNAME} --name web \
  --replace \
  --env PGADMIN_DEFAULT_EMAIL=${PG_USER}@example.com \
  --secret mysecretpostgrespassword,type=env,target=PGADMIN_DEFAULT_PASSWORD \
  dpage/pgadmin4:latest
podman pull ${POSTGRES_IMAGE}:${POSTGRES_VERSION}
podman run --detach --rm --pod=${POSTGRES_PODNAME} --name db \
  --replace \
  --env POSTGRES_DB=${PG_DB} \
  --env POSTGRES_USER=${PG_USER} \
  --env POSTGRES_PASSWORD="${PG_PASSWORD}" \
  --secret mysecretpostgrespassword,type=env,target=POSTGRES_PASSWORD \
  --volume database:/var/lib/postgresql/data:Z \
  ${POSTGRES_IMAGE}:${POSTGRES_VERSION}
podman ps --pod --all

podman run --detach --rm --name db \
  --replace --publish 5432:5432 \
  --env POSTGRES_DB=${PG_DB} \
  --env POSTGRES_USER=${PG_USER} \
  --env POSTGRES_PASSWORD="${PG_PASSWORD}" \
  ${POSTGRES_IMAGE}:${POSTGRES_VERSION}

PGPASSWORD="${PG_PASSWORD}" psql --host=127.0.0.1 --port=5432 --username=myuser --dbname=mydb
# ============================

# === Affichage ==============
echo -e "${GREEN}"'Login into bash with psql :'"${NOCOLOR}"
echo -e "${GREEN}"'  PGPASSWORD="${PG_PASSWORD}" psql -h localhost -U ${PG_USER} ${PG_DB}'"${NOCOLOR}"
echo -e "${GREEN}"'or'"${NOCOLOR}"
echo -e "${GREEN}""  PGPASSWORD="${PG_PASSWORD}" psql -h localhost -U ${PG_USER} ${PG_DB}""${NOCOLOR}"
echo -e "${GREEN}"'Login browser :'"${NOCOLOR}"
echo -e "${GREEN}"'  - url      : http://localhost:9876'"${NOCOLOR}"
echo -e "${GREEN}"'  - login    :' "${PG_USER}@example.com""${NOCOLOR}"
echo -e "${GREEN}"'  - password :' "$(podman secret inspect mysecretpostgrespassword --showsecret | jq '.[].SecretData')""${NOCOLOR}"
# ============================
~~~

### Configuration de pgadmin4

![Nommer le serveur](images/pgadmin1.png "Nommer le serveur")

![Mettre ip 0.0.0.0](images/pgadmin2.png "Mettre ip 0.0.0.0")

![Connecter](images/pgadmin3.png "Connecter")

### Suppression du pod

~~~bash
sudo ls -la $(podman volume inspect database | jq '.[].Mountpoint' | tr -d '"')
podman pod stop --ignore ${POSTGRES_PODNAME}
podman pod rm --ignore --force ${POSTGRES_PODNAME}
podman volume rm database
podman ps --pod --all
~~~
