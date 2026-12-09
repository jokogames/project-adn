# adn

Un labo, entre l'outil et le jeu, où l'on observe des formes de vie évoluer. On ne dirige jamais
une forme de vie : on change les réglages du labo et la vitesse du temps, et on regarde.

En ligne : `https://jokogames.com/adn/`, le labo dans le navigateur sur `/adn/play/`.
Téléchargements (Windows, Linux, macOS, Android) sur la
[dernière release](https://github.com/jokogames/project-adn/releases/latest).

## Ce qu'il y a dedans

- **Un ADN inventé** : 64 bases (A, C, G, T), lues quatre par quatre en 16 gènes. Un gène est un
  nombre en base 4, de AAAA (0) à TTTT (255) : une mutation sur sa dernière base le change à peine,
  sur sa première elle peut le renverser. Les gènes : taille, lobes, relief, irrégularité,
  membrane, réparation, teinte, éclat, dérive, errance, pulsation, noyau, fertilité, stabilité,
  longévité, rotation.
- **Le labo** : un carré d'eau, 100 formes de vie au départ, qui dérivent seules.
- **La fusion** : deux formes adultes et reposées qui se touchent font naître une nouvelle forme.
  Les deux ADN sont copiés avec quelques erreurs, croisés en un à trois points, quelques gènes sont
  mêlés base par base, et plus rarement un gène est dupliqué sur son voisin ou inversé. Les parents
  restent, et se reposent avant la fusion suivante. Une population maximale freine les naissances.
- **Les rayons** : des bandes de lumière traversent le labo au hasard, de largeur, force et durée
  variables. Ils usent la membrane (qui se répare lentement), peuvent la rompre (la forme se
  dissout) et changent parfois une base de l'ADN, selon la stabilité de la forme.
- **La vieillesse** : chaque forme s'éteint au bout de sa longévité.

Dans le labo : **Espace** met en pause, **+ / −** change la vitesse (×¼ à ×64), **N** lance un
nouveau labo, un **clic** sur une forme affiche son ADN, gène par gène. Le panneau **Réglages**
change le labo à tout moment (la population de départ vaut pour le prochain labo).

## Lancer

```sh
cargo run --release -p adn                 # le labo, dans une fenêtre
cargo run --release -p adn-headless -- --labs 4 --seconds 3600 --every 300
```

`adn-headless` fait tourner plusieurs labos à la fois, sans fenêtre et aussi vite que la machine
le permet (Tokio), et affiche leur évolution : pratique pour essayer des réglages sur des heures
de temps du labo. `--help` liste tous les réglages.

## Organisation

| Dossier | Contenu |
|---|---|
| `sim/` | La simulation, en Rust pur, sans rendu, déterministe et testée |
| `app/` | Le labo Bevy (fenêtre, web, Android) |
| `headless/` | Le programme sans fenêtre, avec Tokio |
| `android/` | La bibliothèque native et le projet Gradle de l'APK |
| `web/` | La page du labo dans le navigateur |
| `deploy/` | Construction du site, installation sur le serveur |
| `docs/` | Notes de conception, déploiement, Android |

## Publier

La CI ne tourne que sur un tag `v*` (la version de `Cargo.toml`) : elle vérifie, construit les
quatre téléchargements et le site, publie la release GitHub puis met le site en ligne. Voir
[docs/deploy.md](docs/deploy.md).

## Licence

Domaine public ([Unlicense](LICENSE)). La police Saira est sous licence OFL
(`app/assets/fonts/OFL.txt`).
