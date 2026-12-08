#!/bin/sh
# Prepares a machine for NEON·FORGE, once, as root. Idempotent: running it again
# changes nothing that is already right.
#
# The game ships as a static download page; it only needs a directory under the
# web server's document root (default /var/www/html/project-mobile, served at
# https://<host>/project-mobile/). Override with WEB_DIR=...
set -eu

WEB_DIR=${WEB_DIR:-/var/www/html/project-mobile}

if [ ! -d "$(dirname "$WEB_DIR")" ]; then
    echo "error: $(dirname "$WEB_DIR") does not exist: is a web server installed?" >&2
    exit 1
fi
if [ ! -d "$WEB_DIR" ]; then
    echo "==> creating $WEB_DIR"
    install -d -m 755 "$WEB_DIR"
fi
echo "==> set up"
