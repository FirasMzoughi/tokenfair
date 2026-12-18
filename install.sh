#!/bin/sh
# One-command setup for Tokenfair with Docker and Caddy (HTTPS).
#   git clone https://github.com/FirasMzoughi/tokenfair && cd tokenfair && ./install.sh
set -eu

say() { printf '\033[1;32m==>\033[0m %s\n' "$1"; }
die() { printf '\033[1;31merror:\033[0m %s\n' "$1" >&2; exit 1; }

command -v docker >/dev/null 2>&1 || die "Docker is not installed. See https://docs.docker.com/engine/install/"
docker compose version >/dev/null 2>&1 || die "Docker Compose v2 is missing (docker compose)."

hex() { head -c 24 /dev/urandom | od -An -tx1 | tr -d ' \n'; }

if [ ! -f .env ]; then
  cp .env.example .env
  sed -i.bak \
    -e "s/^TOKENFAIR_SERVER_KEY=.*/TOKENFAIR_SERVER_KEY=tf_sk_$(hex)/" \
    -e "s/^TOKENFAIR_BROWSER_KEY=.*/TOKENFAIR_BROWSER_KEY=tf_pk_$(hex)/" \
    -e "s/^TOKENFAIR_MOBILE_KEY=.*/TOKENFAIR_MOBILE_KEY=tf_mk_$(hex)/" \
    -e "s/^TOKENFAIR_ADMIN_KEY=.*/TOKENFAIR_ADMIN_KEY=tf_admin_$(hex)/" .env
  rm -f .env.bak
  chmod 600 .env
  if [ -t 0 ]; then
    printf 'Domain for HTTPS (press Enter for localhost): '
    read -r domain || domain=""
    if [ -n "${domain:-}" ]; then
      sed -i.bak "s/^TOKENFAIR_DOMAIN=.*/TOKENFAIR_DOMAIN=${domain}/" .env && rm -f .env.bak
    fi
  fi
  say "Created .env with new Tokenfair keys."
else
  say "Keeping your existing .env."
fi

[ -f tokenfair.toml ] || { cp tokenfair.example.toml tokenfair.toml; say "Created tokenfair.toml from the example."; }

if ! grep -Eq '^(GROQ_API_KEY|GEMINI_API_KEY|CLOUDFLARE_API_TOKEN|OPENROUTER_API_KEY|MISTRAL_API_KEY)=.+' .env; then
  say "No provider key yet. Add at least one free key to .env, then run: docker compose up -d"
fi

say "Building and starting Tokenfair..."
docker compose up -d --build

domain=$(grep '^TOKENFAIR_DOMAIN=' .env | cut -d= -f2)
say "Done. Open https://${domain:-localhost}"
say "Your keys are in .env (server, browser, mobile and admin). Keep that file private."
