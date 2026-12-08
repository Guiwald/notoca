# La musique de base

La musique qui joue dans une grille tant que celle de l'univers n'est pas gagnée. Elle est synthétisée dans le
code, comme les ambiances des univers : rien n'est sous licence, elle se publie sans question.

## D'où elle vient

- Retour du 6/12 : « il faut en mettre une, simple, par défaut. Puis gagner les suivantes. »
- Le 7/12 : « il faut une musique de base, différente de celle du prés au niveau 10 ».

## Les trois candidates (7/12)

- **Trois candidates** synthétisées (`Base` dans `src/ambiance.rs`) : piano feutré, harpe, piano électrique.
  Chacune s'accorde sur la gamme des poses de l'univers où l'on joue. Elle suit les règles des ambiances : des
  vagues, 29,3 s de sons, des attaques de 60 ms (la harpe, pincée, joue sous les poses).
- Le piano joue de courts gestes, et sa nappe a la tierce : au Pré, il garde le registre et la tonalité de
  l'ocarina. Un test mesure la distance spectrale de chaque candidate aux quatre ambiances.

## L'habillage (8/12)

- **La demande** : rendre les trois candidates « épiques » avec des effets (salle, échos…), puis les reproposer.
- **Le choix technique** :
  - Le jeu n'a pas d'effets en temps réel, donc les effets sont **cuits dans les sons** quand la banque se
    construit. Ils vivent dans `src/ambiance_effets.rs` : réverbération à 8 lignes (matrice de Hadamard),
    écho filtré, chorus, trémolo, filtres.
  - L'habillage de chaque candidate est dans `habillage()` (`src/ambiance.rs`).
  - Il y a trois habillages, `Grandeur::{Nue, Retenue, Epique}`, et le jeu prend `GRANDEUR_CHOISIE`.
  - `Nue` donne exactement les sons du 7/12, pour comparer.
- **Ce qui coûte** : les queues de salle allongent chaque note.
  - La banque passe de 29 s à 40 s (retenue) ou 49 s (épique), sous un plafond propre aux musiques de base,
    `PLAFOND_BANQUE_BASE_SECS` = 50 s. Les univers gardent 30 s.
  - En mémoire : 17 Mo dans l'application et 9 Mo sur le web en épique, contre 10 et 6.
  - La synthèse prend environ deux fois plus longtemps (jusqu'à 0,2 s en wasm sur un Mac).

## Le choix (8/12/2026, vers 1 h 50)

- **La harpe, en épique**, choisie à l'écoute des 20 extraits (les trois candidates, avant, retenue et épique,
  seules et en partie) : `BASE_CHOISIE = Base::Harpe`, `GRANDEUR_CHOISIE = Grandeur::Epique`. La harpe était
  déjà la candidate retenue, parce que c'est la plus différente de la musique du Pré.
- Le piano feutré, le piano électrique et le réglage « retenue » restent dans le code, pour comparer. Les
  retirer est une décision à part, pas prise.
- L'épique laisse un peu moins de place aux poses que l'avant : pour la harpe, le pire moment après une pose
  passe de +10,4 à +6,8 dB au-dessus de la musique (+12,4 dB en médiane).

## Écouter

- `cargo run --release --example audition_bases -- <dossier>` rend en WAV une partie simulée de 37 s et chaque
  musique seule.
- `cargo run --release --example audition_epique -- <dossier>` produit les extraits et les mesures de
  l'habillage.
- Les fichiers restent hors du dépôt.

## Toujours ouvert

- La stéréo, plus large au casque, n'est pas faite (elle double la mémoire sur le web).
