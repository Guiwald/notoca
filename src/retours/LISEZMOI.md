# Retours — le bouton « Donner mon avis »

Ce dossier vient du module Retours (`~/Projets/retours/integration/retours/`, dépôt privé `Guiwald/retours`).
**Il se copie tel quel dans `src/retours/` et ne se modifie jamais ici** : pour le mettre à jour, on recopie le
dossier entier. Sa version est dans `mod.rs` (`VERSION`) et dans `retours_calque.js`.

| Fichier | Rôle |
|---|---|
| `mod.rs` | l'avis, l'adresse de la page, `ouvrir(&avis)`, `ouvert()`, le libellé du bouton dans chaque langue (`libelle`), le commit figé à la compilation |
| `android.rs` | sous Android (macroquad), le panneau Chrome qui monte du bas |
| `retours_calque.js` | sur le web, le calque par-dessus le jeu ; la page du jeu le charge avant le `.wasm` |
| `build.rs` | facultatif : le commit des versions construites à la main, inclus par le `build.rs` du projet |

Le projet, de son côté, **ajoute** des lignes et n'en modifie aucune : `mod retours;`, le bouton qui appelle
`retours::ouvrir`, la pause sur `retours::ouvert()`, et sur le web la ligne `<script src="retours_calque.js">` (avec la
copie du fichier dans la version construite). Chacune porte un marqueur en commentaire. Un fichier qui n'existe que
pour le module (le fichier du bouton, un `build.rs` de deux lignes) le porte sur sa première ligne.

Le marqueur, c'est le mot « module » suivi d'un tiret et de « retours ». Ce dossier ne l'écrit jamais d'un seul
tenant, pour que cette commande ne liste que les lignes du projet :

    git grep -n 'module-retour[s]'

**Débrancher** : supprimer ce dossier et les fichiers dont la première ligne porte le marqueur, puis chaque ligne
que liste la commande. Le projet revient à son état d'avant.
