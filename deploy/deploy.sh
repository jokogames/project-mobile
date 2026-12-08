#!/usr/bin/env bash
# Publishes a NEON·FORGE release: packs the download page with the APK and the
# Linux server binary, uploads it, then runs setup.sh and install.sh remotely.
#
#   DEPLOY_HOST=example.org DEPLOY_USER=root ./deploy/deploy.sh <version> <apk> <server-binary>
#
# Environment:
#   DEPLOY_HOST      target machine (required)
#   DEPLOY_USER      SSH user with root rights (default: root)
#   DEPLOY_SSH_KEY   private key file (default: ~/.ssh/id_ed25519)
#   DEPLOY_PATH      URL path of the page (default: /project-mobile)
set -euo pipefail
cd "$(dirname "$0")/.."

version=${1:?version expected, e.g. v0.2.0}
apk=${2:?APK path expected}
server_bin=${3:?server binary path expected}
host=${DEPLOY_HOST:?DEPLOY_HOST is not set}
user=${DEPLOY_USER:-root}
key=${DEPLOY_SSH_KEY:-$HOME/.ssh/id_ed25519}
path=${DEPLOY_PATH:-/project-mobile}
target="$user@$host"
ssh_opts=(-i "$key" -o BatchMode=yes -o ConnectTimeout=20)

say() { printf '==> %s\n' "$*"; }
die() { echo "error: $*" >&2; exit 1; }
[[ -f "$apk" ]] || die "no APK at $apk"
[[ -f "$server_bin" ]] || die "no server binary at $server_bin"
[[ -f "$key" ]] || die "no SSH key at $key"

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
say "staging $version"
mkdir -p "$stage/site"
cp deploy/setup.sh deploy/install.sh "$stage/"
cp deploy/site/* "$stage/site/"
cp "$apk" "$stage/site/neonforge.apk"
cp "$server_bin" "$stage/site/neon-server-linux-x86_64"
apk_mb=$(awk -v s="$(wc -c < "$apk")" 'BEGIN { printf "%.0f", s / 1048576 }')
sed -i "s/@VERSION@/$version/g; s/@APK_MB@/$apk_mb/g; s/@DATE@/$(date -u +%Y-%m-%d)/g" "$stage/site/index.html"
tar -czf "$stage.tar.gz" -C "$stage" .

remote=/tmp/project-mobile-deploy
say "uploading to $host"
scp "${ssh_opts[@]}" "$stage.tar.gz" "$target:$remote.tar.gz"
rm -f "$stage.tar.gz"
say "installing"
# shellcheck disable=SC2029 # $remote is expanded locally on purpose.
ssh "${ssh_opts[@]}" "$target" "set -e
rm -rf $remote && mkdir -p $remote
tar -xzf $remote.tar.gz -C $remote
cd $remote && sh setup.sh && sh install.sh
rm -rf $remote $remote.tar.gz"

url="https://$host$path/"
say "checking $url"
page=$(curl -s -o /dev/null -w '%{http_code}' "$url")
apk_code=$(curl -sI -o /dev/null -w '%{http_code}' "${url}neonforge.apk")
echo "    page $page, apk $apk_code"
[[ "$page" == 200 && "$apk_code" == 200 ]] || die "the release is not reachable at $url"
say "online at $url"
