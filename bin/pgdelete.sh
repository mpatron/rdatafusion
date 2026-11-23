#!/bin/bash
set -euo pipefail
# -e : arrête le script dès qu’une commande échoue (code de retour différent de 0).
# -u : provoque une erreur si une variable n’est pas définie.
# -o pipefail : fait échouer une chaîne de commandes si une seule commande du pipeline échoue.

# === Variables de travail ===
# Voir le fichier .envrc pour les variables d'environnement
# ============================

# === Podman =================
podman pod stop --ignore ${POSTGRES_PODNAME}
podman pod rm --ignore --force ${POSTGRES_PODNAME}
podman volume rm database
# ============================
