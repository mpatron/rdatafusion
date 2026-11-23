#!/bin/bash
set -euo pipefail
# -e : arrête le script dès qu’une commande échoue (code de retour différent de 0).
# -u : provoque une erreur si une variable n’est pas définie.
# -o pipefail : fait échouer une chaîne de commandes si une seule commande du pipeline échoue.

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
  --volume database:/var/lib/postgresql/data:Z \
  ${POSTGRES_IMAGE}:${POSTGRES_VERSION}
podman ps --pod --all

