# macroquad 0.4.16, copié et corrigé pour Notoca

`macroquad` est le moteur du jeu (auteur : Fedor Logachev, licence MIT/Apache-2.0, dépôt
<https://github.com/not-fl3/macroquad>). Ce dossier en est une copie : la version 0.4.16 publiée sur crates.io, commit
`5e9b5ca912ac65962c05c0da842a4a70eaae34b9`. Les exemples et les tests d'intégration sont omis. `Cargo.toml` est celui du
dépôt d'origine, sans ce qui ne servait qu'à eux.

Deux fichiers diffèrent : `src/text/atlas.rs` et `src/lib.rs`.

`src/text/atlas.rs` est celui de macroquad lui-même, au commit `8d602d3f8ebb8a3a582ee15d92983bbb81ee3ef6` (18/08/2026,
« text: avoid spurious font atlas growth », ticket 1054), pris tel quel, avec ses tests. Au 25/12/2026, aucune version
publiée ne contient ce commit : la 0.4.16 est la dernière.

`src/lib.rs` a quelques lignes de plus, écrites pour Notoca (voir « Le toucher annulé »).

Le `Cargo.toml` de Notoca substitue cette copie à la version de crates.io par `[patch.crates-io]`. Dès qu'une version de
macroquad publiée contient ce commit et relâche la souris simulée d'un toucher annulé, retirer cette ligne et ce dossier,
et prendre cette version.

## Le défaut de l'atlas

macroquad range les lettres déjà dessinées dans une seule image, l'atlas, qu'il double de côté quand elle est pleine. En
0.4.16 :
- **une lettre qui finit à un pixel du bord fait doubler l'atlas**, au lieu de passer à la ligne ;
- à chaque doublement, les lettres sont reposées dans un ordre tiré au hasard, ce qui perd de la place.

L'atlas doublait donc sans raison, dès 107 lettres. Mesuré sur l'émulateur (1080×2400, 25/12/2026), à l'accueil :

| | v1.4.2 | v1.5.0 sans la correction | v1.5.0 corrigée |
|---|---|---|---|
| un lancement ordinaire | 144 Mo | 155 Mo | 86 Mo |
| au tout premier lancement, après la leçon | 343 Mo | 1 155 Mo (pic à 1,8 Go) | 94 Mo |

En 1.5.0, l'atlas atteignait 16384×16384 après la leçon : le titre de l'accueil devenait un pavé noir, et Android a tué
le jeu une fois, faute de mémoire.

## Le toucher annulé

Quand Android ou le navigateur reprend un geste (geste Retour, volet des notifications), le toucher finit en `Cancelled`,
pas en `Ended`. La 0.4.16 ne relâche la souris simulée que pour `Ended` : `is_mouse_button_down` restait vrai jusqu'au
toucher suivant. Une croix s'effaçait seule, et la loupe des grandes grilles restait ouverte.

Dans `touch_event`, un toucher `Cancelled` retire maintenant le bouton de `mouse_down`, sans rien mettre dans
`mouse_released` : ce serait un toucher de plus. `src/play.rs` y reconnaît un geste repris par le système.
