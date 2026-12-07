#!/bin/sh
set -eu
cd "$(dirname "$0")"
if [ ! -f Cargo.lock ]; then
    if [ "${CI:-false}" = true ] || [ "${CI:-}" = 1 ]; then
        echo 'Cargo.lock ausente na CI. Gere e versione o arquivo antes da build.' >&2
        exit 1
    fi
    echo 'Cargo.lock ausente. Gerando automaticamente...'
    ./generate-lockfile.sh
    test -s Cargo.lock
fi
if ! DOCKER_BUILDKIT=1 docker build --target export --output type=local,dest=dist .; then
    echo 'Build falhou. Se o Cargo indicar lockfile desatualizado, execute ./generate-lockfile.sh e revise o diff.' >&2
    exit 1
fi
