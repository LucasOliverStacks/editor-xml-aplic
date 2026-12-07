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
# Capture the actual checkout, not the event SHA (PRs may build merge commits).
commit=unknown
state=Unknown
if sha=$(git rev-parse --verify HEAD 2>/dev/null); then
    commit=$sha
    if changes=$(git status --porcelain --untracked-files=all 2>/dev/null); then
        if [ -z "$changes" ]; then state=Clean; else state=Dirty; fi
    fi
fi
origin=Local
run_number=
run_attempt=
run_id=
workflow=
if [ "${GITHUB_ACTIONS:-}" = true ]; then
    origin="GitHub Actions"
    run_number=${GITHUB_RUN_NUMBER:-}
    run_attempt=${GITHUB_RUN_ATTEMPT:-}
    run_id=${GITHUB_RUN_ID:-}
    workflow=${GITHUB_WORKFLOW:-}
fi
build_date=$(date -u +%Y-%m-%dT%H:%M:%SZ)
if ! DOCKER_BUILDKIT=1 docker build --target export --output type=local,dest=dist \
    --build-arg "APP_GIT_SHA=$commit" --build-arg "APP_GIT_STATE=$state" \
    --build-arg "APP_BUILD_ORIGIN=$origin" --build-arg "APP_BUILD_DATE=$build_date" \
    --build-arg "APP_RUN_NUMBER=$run_number" --build-arg "APP_RUN_ATTEMPT=$run_attempt" \
    --build-arg "APP_RUN_ID=$run_id" --build-arg "APP_WORKFLOW=$workflow" .; then
    echo 'Build falhou. Se o Cargo indicar lockfile desatualizado, execute ./generate-lockfile.sh e revise o diff.' >&2
    exit 1
fi
