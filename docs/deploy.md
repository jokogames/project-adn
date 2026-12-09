# Deployment

Everything goes out from a version tag: `git tag v0.1.0 && git push origin v0.1.0`, the tag
matching `[workspace.package] version` in `Cargo.toml`. The CI workflow then:

1. checks (format, Clippy, tests) and builds Windows, Linux, macOS, Android and the web site;
2. publishes the GitHub release, marked latest, with `adn-windows.exe`, `adn-linux.tar.gz`,
   `adn-macos.tar.gz` and `adn-android.apk` (the landing page links to
   `releases/latest/download/...`); macOS runners are scarce, and when none comes within 40
   minutes the release goes out without the macOS build;
3. uploads the site and runs, as root on the server, `deploy/setup.sh` (once: the web directory and
   an Apache include in the TLS virtual host, checked with `apache2ctl configtest` and restored if
   it fails) then `deploy/install.sh` (swaps the site in).

The site is static: the landing page at `/adn/` and the lab at `/adn/play/`.

## Secrets

| Secret | What |
|---|---|
| `DEPLOY_HOST` | The server's domain |
| `DEPLOY_SSH_KEY` | A private key the server's root accepts, dedicated to this repository |
| `DEPLOY_USER` | Optional, `root` by default |
| `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD` | Optional, see [android.md](android.md) |

## By hand

`deploy/deploy.sh --server root@<host>` builds and installs from a Linux or macOS machine (or
Git Bash), needing `deploy/tools.sh`'s wasm-bindgen and wasm-opt.
