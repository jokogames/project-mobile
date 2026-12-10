#!/bin/sh
# Installs a new NEON·FORGE page on a machine prepared by setup.sh. Runs as root from the directory
# the archive was unpacked into (the CI's Deploy job does this). The page is swapped in one rename
# so visitors never see a half copy; the old address's directory is emptied (it only redirects).
set -eu

WEB_DIR=/var/www/html/mobile
OLD_DIR=/var/www/html/project-mobile

[ -d "$WEB_DIR" ] || { echo "error: $WEB_DIR is missing: run setup.sh first" >&2; exit 1; }
[ -f site/index.html ] || { echo "error: no site/ in $(pwd)" >&2; exit 1; }

new="$WEB_DIR.new"
old="$WEB_DIR.old"
rm -rf "$new" "$old"
cp -r site "$new"
chmod -R u=rwX,go=rX "$new"
mv "$WEB_DIR" "$old"
mv "$new" "$WEB_DIR"
rm -rf "$old"
if [ -d "$OLD_DIR" ] && [ -n "$(ls -A "$OLD_DIR")" ]; then
    echo "==> emptying the old $OLD_DIR"
    find "$OLD_DIR" -mindepth 1 -delete
fi
echo "==> installed in $WEB_DIR"
