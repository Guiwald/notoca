# Notoca

Un jeu de logique : poser une pièce par ligne, une par colonne et une par région, sans que deux pièces se
touchent jamais, même en diagonale. *No toca* : « ne touche pas ».

Écrit en Rust avec [macroquad](https://github.com/not-fl3/macroquad), jouable dans le navigateur
(WebAssembly, installable et hors ligne) et sur Android (APK).

- **Jouer dans le navigateur** : https://guiwald.github.io/notoca/
- **Android** : l'APK est sur la page [Releases](https://github.com/Guiwald/notoca/releases) (voir
  `docs/android.md`).

## Règles

- Touche une case : une croix (« pas de pièce ici ») ; touche-la encore : la croix s'en va. Touche une case
  deux fois, vite : une pièce. Glisse le doigt pour poser des croix en série, ou pour les effacer si tu pars
  d'une croix.
- Une pièce mal placée est refusée et compte une erreur.
- Chaque grille a une seule solution, trouvable par la seule logique.
- Trois étoiles par grille : finie, sans erreur, sous le temps cible. Médailles de temps bronze, argent, or.
- Campagnes Facile, Moyen, Difficile, puis Expert et Lucifer à débloquer.
- Six langues : français, anglais, italien, castillan, valencien et irlandais.

## Développement

```bash
cargo run --release                         # version bureau
cargo test --release                        # règles, solveurs, générateur, campagnes
cargo run --release --example genlevels     # régénère les campagnes (assets/levels_*.json)
./scripts/build_web.sh                      # version web dans dist/
python3 -m http.server -d dist 8796
```

- `src/puzzle.rs`, `src/exact.rs`, `src/human.rs`, `src/gen.rs` : grilles, solveur exact (unicité), solveur à
  techniques humaines (difficulté et indices), générateur.
- `src/game.rs` : une partie, sans rendu (gestes, vérification, erreurs, annulation, indices).
- `src/campaign.rs`, `src/daily.rs` : campagnes et défi du jour.
- `src/main.rs`, `src/play.rs`, `src/univers.rs`, `src/gfx.rs`, `src/sfx.rs`, `src/save.rs`, `src/i18n.rs` :
  l'application (menus, partie, univers dessinés par le code, sons synthétisés, sauvegarde, traductions).
- `docs/idees/` : le brainstorming de game design (deux propositions et le verdict du juge).

Jeu original : il reprend les règles d'un genre classique de puzzle logique (le *Star Battle* à une étoile),
avec son propre nom, ses propres graphismes (tout est dessiné par le code), ses sons (synthétisés) et ses
grilles (générées).

## Crédits

- Police [Lilita One](https://fonts.google.com/specimen/Lilita+One) (Juan Montoreano), licence SIL OFL 1.1
  (`assets/fonts/OFL.txt`).
- Code sous licence MIT.
