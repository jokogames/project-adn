#!/usr/bin/env bash
# Builds the site and puts it online from a Linux or macOS machine (or Git Bash), doing what the
# CI workflow's Deploy job does. The machine is always named, never written here.
#
#   ./deploy/deploy.sh --server root@host               build, upload, set up if needed, install
#   ./deploy/deploy.sh --server root@host --skip-build  upload what was built last time
#   ./deploy/deploy.sh --key ~/.ssh/other ...           another SSH key (default ~/.ssh/id_ed25519)
set -euo pipefail
cd "$(dirname "$0")/.."

NAME=adn
server=
key="$HOME/.ssh/id_ed25519"
skip_build=false
while (($#)); do
    case "$1" in
        --server) shift; server="$1" ;;
        --key) shift; key="$1" ;;
        --skip-build) skip_build=true ;;
        *) echo "unknown option: $1" >&2; exit 2 ;;
    esac
    shift
done
[[ -n "$server" ]] || { echo "the machine is needed: --server root@host" >&2; exit 2; }

$skip_build || ./deploy/build-web.sh
[[ -f target/deploy/site/play/index.html ]] || { echo "nothing built: run without --skip-build" >&2; exit 1; }
cp deploy/setup.sh deploy/install.sh target/deploy/
tar -czf target/deploy.tar.gz -C target/deploy setup.sh install.sh site

archive=/tmp/$NAME-deploy.tar.gz
scp -i "$key" -o BatchMode=yes target/deploy.tar.gz "$server:$archive"
ssh -i "$key" -o BatchMode=yes "$server" "set -e; rm -rf /tmp/$NAME-deploy; mkdir -p /tmp/$NAME-deploy; tar -xzf $archive -C /tmp/$NAME-deploy; cd /tmp/$NAME-deploy; sh setup.sh; sh install.sh; rm -rf /tmp/$NAME-deploy $archive"

url="https://${server##*@}/$NAME/"
page=$(curl -s -o /dev/null -w '%{http_code}' "$url")
play=$(curl -s -o /dev/null -w '%{http_code}' "${url}play/")
module=$(curl -s -I -o /dev/null -w '%{http_code} (%{content_type})' "${url}play/${NAME}_bg.wasm")
echo "page $page, lab $play, module $module"
[[ "$page" == 200 && "$play" == 200 && "$module" == 200* ]] || { echo "the page, the lab or its module did not answer 200" >&2; exit 1; }
echo "live at $url"
