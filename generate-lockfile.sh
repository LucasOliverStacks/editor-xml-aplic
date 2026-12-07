#!/bin/sh
set -eu
cd "$(dirname "$0")"
# Sem atualização involuntária: preservar resolução existente, inclusive ao mudar a versão do app.
# Para atualizar dependências deliberadamente, use cargo update no mesmo ambiente e revise o diff.
docker run --rm \
    --user "$(id -u):$(id -g)" \
    -e CARGO_HOME=/tmp/cargo-home \
    -v "$PWD:/app" -w /app \
    rust:1.85-slim-bookworm cargo fetch
test -s Cargo.lock
printf '%s\n' 'Cargo.lock pronto. Revise e versione o arquivo.'
