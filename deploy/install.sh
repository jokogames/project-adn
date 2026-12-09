#!/bin/sh
# Installs a new build of adn on a machine setup.sh has prepared. Runs as root, from the
# directory the archive was unpacked into. It replaces the site directory (the landing page and
# the lab at /play) and nothing else: built beside the old one and swapped in, so nobody loading
# the page meanwhile gets half a module.
set -eu

NAME=adn
WEB_DIR=/var/www/html/$NAME

[ -d "$WEB_DIR" ] || { echo "error: there is no $WEB_DIR: run setup.sh first" >&2; exit 1; }

echo "==> installing the landing page and the lab"
rm -rf "$WEB_DIR.new" "$WEB_DIR.old"
cp -r site "$WEB_DIR.new"
chown -R root:root "$WEB_DIR.new"
chmod -R a+rX "$WEB_DIR.new"
mv "$WEB_DIR" "$WEB_DIR.old"
mv "$WEB_DIR.new" "$WEB_DIR"
rm -rf "$WEB_DIR.old"
echo "==> done"
