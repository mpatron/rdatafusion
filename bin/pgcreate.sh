#!/bin/bash
set -euo pipefail
# -e : arrête le script dès qu’une commande échoue (code de retour différent de 0).
# -u : provoque une erreur si une variable n’est pas définie.
# -o pipefail : fait échouer une chaîne de commandes si une seule commande du pipeline échoue.

# === Variables de travail ===
# Voir le fichier .envrc pour les variables d'environnement et direnv pour le charger.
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
  --secret mysecretpostgrespassword,type=env,target=POSTGRES_PASSWORD \
  --volume database:/var/lib/postgresql:Z \
  ${POSTGRES_IMAGE}:${POSTGRES_VERSION}
podman ps --pod --all
# ============================

# === Affichage ==============
echo -e "${GREEN}"'Login into bash with psql :'"${NOCOLOR}"
echo -e "${GREEN}"'  PGPASSWORD="${PG_PASSWORD}" psql --host=localhost --username=${PG_USER} --dbname=${PG_DB}'"${NOCOLOR}"
echo -e "${GREEN}"'or'"${NOCOLOR}"
echo -e "${GREEN}""  PGPASSWORD="${PG_PASSWORD}" psql --host=localhost --username=${PG_USER} --dbname=${PG_DB}""${NOCOLOR}"
echo -e "${GREEN}"'Login browser :'"${NOCOLOR}"
echo -e "${GREEN}"'  - url      : http://localhost:9876'"${NOCOLOR}"
echo -e "${GREEN}"'  - login    :' "${PG_USER}@example.com""${NOCOLOR}"
echo -e "${GREEN}"'  - password :' "$(podman secret inspect mysecretpostgrespassword --showsecret | jq '.[].SecretData')""${NOCOLOR}"
# ============================

export PGPASSWORD="${PG_PASSWORD}"