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

## Dans le jeu

- **Dans une grille** : la musique de l'univers si elle est gagnée (10 grilles, le Pré compris), sinon la
  musique de base, accordée sur l'univers. Toujours rien au tutoriel, au Chrono, en Lucifer, à l'Épreuve ni à
  la Porte. La banque ne se charge pas pendant le tutoriel.
- **« Ambiance »** : toujours visible dans les réglages, allumée au 2e cran pour une sauvegarde neuve. Une
  ancienne sauvegarde sans aucune musique l'allume une fois (`amb_base`). Une qui en avait une garde son
  réglage. Un test couvre ces trois cas.
- **Sur l'ordinateur**, `NOTOCA_BASE=piano|harpe|electrique` essaie une autre candidate.
- **Pas vérifié** :
  - une vraie grille jouée avec la musique de base (le séquenceur de `Play` suit la même règle, lue dans le code) ;
  - le téléphone et le web, mémoire comprise : la banque (de 5 à 10 Mo décodée, 17 Mo en épique dans
    l'application) est désormais chargée pour tout le monde, sauf au tutoriel. Avant, le réglage par défaut ne
    coûtait rien.
- **Questions ouvertes** :
  - la musique au tutoriel (aujourd'hui, rien) ;
  - le toucher d'une musique dans la Vitrine. Il éteint « Ambiance » s'il est allumé, ce qui est maintenant le
    cas par défaut. Le premier toucher coupe donc toute la musique, celle de base comprise. « Essayer » à la
    cérémonie ne fait plus rien pour une musique, puisque « Ambiance » est déjà allumé.

## Le chargement, un son par image (8/12)

- **La musique de base** : le jeu fabrique la banque un son par image (`FabriqueBase`), au lieu de la
  synthétiser d'un bloc. Pour la harpe épique, la pire image passe de 70 à 11 ms en natif et de 148 à 18 ms en
  wasm (sous node, sur un Mac).
- **Les musiques gagnées** : leurs banques se fabriquent de même (`FabriqueUnivers`), mais leur pire image, un
  bourdon, dépasse encore une image à 60 i/s (16,7 ms) en wasm pour deux univers. Sous node, sur un Mac : la
  Flotte passe de 119 à 47 ms (de 41 à 13 ms en natif), l'Atelier de 89 à 30 ms ; le Pré, son soir et le
  Jardin restent sous 16 ms. Couper les bourdons en plusieurs images n'est pas fait.
- **Le prix** : la musique démarre environ 13 images plus tard.
- **La garantie** : deux tests comparent, au bit près, les banques fabriquées son par son à la synthèse d'un
  bloc d'avant, recopiée dans les tests (`fabrique_son_par_son_identique`, `fabrique_univers_son_par_son_identique`).

## L'aperçu d'une musique gagnée (retour du 6/12)

- `src/apercu.rs`. Dans la cérémonie, un ▶ s'affiche sur la croche. La toucher fait entendre la montée de
  l'univers à plein pendant 12 s, avec une pose simulée toutes les 1,1 s, puis un fondu. Un second toucher
  l'arrête. Dans la Vitrine, allumer une musique lance son aperçu.
- Rien n'est sauvegardé : si « Ambiance » est éteint, l'aperçu emprunte le 2e cran. Il s'arrête quand une
  grille commence, quand on change d'écran ou quand la cérémonie se ferme.
- Le toucher lui-même n'a pas été essayé : la cérémonie demande 10 grilles gagnées.

## Écouter

- `cargo run --release --example audition_bases -- <dossier>` rend en WAV une partie simulée de 37 s et chaque
  musique seule.
- Dans le jeu, sur l'ordinateur : `NOTOCA_BASE=harpe NOTOCA_ECOUTE=base cargo run --release` (ou
  `NOTOCA_ECOUTE=<univers 0 à 3>`). Vérification sans écouter, à -60 dB, le jeu se fermant ensuite :
  `NOTOCA_APERCU=base` ou `NOTOCA_APERCU=<univers 0 à 3>` (la banque prête en 0,2 s environ).
- `cargo run --release --example audition_epique -- <dossier>` produit les extraits et les mesures de
  l'habillage.
- Les fichiers restent hors du dépôt.

## Toujours ouvert

- La stéréo, plus large au casque, n'est pas faite (elle double la mémoire sur le web).
