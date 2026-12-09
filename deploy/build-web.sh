#!/usr/bin/env bash
# Builds what goes online into target/deploy/site: the landing page (index.html, with the version
# and the date filled in) and the lab in the browser under play/ (page, JavaScript bindings,
# module). Needs the wasm32-unknown-unknown target and wasm-bindgen at the version of Cargo.lock
# (deploy/tools.sh installs it); wasm-opt, when there is one, shrinks the module.
#
#   ./deploy/build-web.sh            the web profile, built for size (what goes online)
#   ./deploy/build-web.sh --dev      a quick unoptimized build, to try something
set -euo pipefail
cd "$(dirname "$0")/.."

NAME=adn
profile=web
[[ "${1:-}" == "--dev" ]] && profile=dev

have() { command -v "$1" >/dev/null; }
bindgen=$(grep -A1 '^name = "wasm-bindgen"$' Cargo.lock | sed -n 's/^version = "\(.*\)"$/\1/p')
have wasm-bindgen || { echo "wasm-bindgen is missing: cargo install wasm-bindgen-cli --version $bindgen --locked" >&2; exit 1; }
installed=$(wasm-bindgen --version | awk '{print $NF}')
[[ "$installed" == "$bindgen" ]] || { echo "wasm-bindgen $installed does not match $bindgen in Cargo.lock" >&2; exit 1; }

cargo build --locked --profile "$profile" --target wasm32-unknown-unknown -p adn --bin "$NAME"
out_dir=$profile; [[ "$profile" == dev ]] && out_dir=debug

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
site=target/deploy/site
rm -rf "$site"
mkdir -p "$site/play"
sed -e "s|__VERSION__|$version|g" -e "s|__DATE__|$(date -u +%d/%m/%Y)|g" \
    deploy/site/index.html > "$site/index.html"
cp -r web/. "$site/play/"
wasm-bindgen --target web --no-typescript --out-dir "$site/play" --out-name "$NAME" \
    "target/wasm32-unknown-unknown/$out_dir/$NAME.wasm"

module="$site/play/${NAME}_bg.wasm"
if [[ "$profile" == web ]] && have wasm-opt; then
    wasm-opt -Oz --strip-debug --strip-producers --enable-bulk-memory --enable-sign-ext --enable-nontrapping-float-to-int \
        --enable-mutable-globals --enable-reference-types --enable-multivalue \
        "$module" -o "$module.opt" && mv -f "$module.opt" "$module"
fi
echo "built: $site ($(du -h "$module" | cut -f1) module)"
