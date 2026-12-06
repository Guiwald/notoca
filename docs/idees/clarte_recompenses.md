# Rendre les récompenses compréhensibles (6/12/2026)

## La demande du propriétaire

> « Il va falloir faire en sorte que tout soit plus clair : il y a plein de trucs que je ne comprends pas, à
> quoi ça sert, et comment les obtenir aussi, dans les rewards. »

Il demande aussi trois autres choses, traitées ailleurs :
- un nouveau nom pour le bouton « Univers » de l'accueil, qui ouvre la Vitrine dont le premier onglet s'appelle aussi « Univers » ;
- les réglages pendant une partie ;
- une musique simple dès le début.

Ce document fait d'abord l'inventaire de ce que le jeu donne et de ce qu'il en dit à l'écran (v1.3.0, `main`).
Il propose ensuite des changements. Rien n'est codé avant le choix du propriétaire.

## 1. D'où viennent les récompenses

Il n'y a pas de monnaie. Tout se débloque en franchissant des seuils (`src/progress.rs`). Il y a quatre sources.

**Les étoiles (le Sentier).**
- Une grille gagnée donne 1 étoile, plus 1 sans erreur, plus 1 sous le temps visé (`play.rs`, `finish`), soit 3 au plus.
- Les défis du jour comptent aussi.
- Les croix automatiques ne donnent pas d'étoiles, ni les cartes postales.
- Seize bornes jalonnent le Sentier :

| Étoiles | Ce qu'on gagne |
|---|---|
| 10 | l'univers Atelier |
| 20 | l'univers Flotte |
| 30 | le son de pose Flûte |
| 40 | l'effet de victoire Kintsugi |
| 60 | l'univers Jardin |
| 90 | le cadre Bois |
| 105 | le son Sifflet |
| 120 | l'effet Feu d'artifice |
| 150 | l'effet Constellation |
| 200 | l'effet de pose Étincelles |
| 235 | le son Puce |
| 270 | le cadre Ardoise |
| 340 | le cadre Laiton |
| 420 | l'effet Pluie d'étoiles |
| 510 | le cadre Néon |
| 600 | l'insigne Ciel plein |

**La patine.** Ce sont les grilles gagnées dans un univers : chaque victoire compte pour l'univers qu'on joue,
quel que soit le mode.
- 5 victoires : personnage 1 ;
- 10 victoires : la musique de l'univers ;
- 15 victoires : saison 1 ;
- 30 victoires : personnage 2 ;
- 50 victoires : saison 2 ;
- 80 victoires : personnage 3.

**Les récompenses de mode.**
- Une seconde clé pour deux univers :
  - la Flotte s'ouvre aussi en réussissant l'Épreuve d'Expert ;
  - le Jardin, avec 10 médailles d'or.
- Les personnages de prestige :
  - porc-épic (Pré) : chapitre E4 d'Expert fini ;
  - aviateur (Pré) : palier 5 du Chrono ;
  - dorée (Atelier) : 30 médailles d'or ;
  - intercepteur (Flotte) : palier 8 du Chrono ;
  - lanterne (Jardin) : les 11 tampons du Carnet.
- Le Chrono donne aussi :
  - le sablier : palier 2 ;
  - le Fantôme : palier 4 ;
  - la comète : palier 6 ;
  - l'effet Photo-finish : palier 10 ;
  - le chrono doré : palier 12.
- Lucifer : l'effet Aube à la première grille vaincue.

**Les insignes.** Il y en a douze, chacune avec un seuil :
- 600 étoiles ;
- 100, 300 et 1 000 grilles gagnées ;
- le palier 12 du Chrono, puis l'or sur les 12 paliers ;
- 1, 12 et 30 grilles Lucifer vaincues ;
- 10 grilles Lucifer au premier essai ;
- 11 tampons du Carnet ;
- 3 colliers complets ;
- une série de 30 jours ;
- 50 grilles Difficile ou Expert sans erreur ni indice.

Trois objets sont gagnés mais ne se montrent nulle part, faute d'univers en v1 : une clé de Lucifer et deux
personnages d'univers à venir. Ils ne gênent personne aujourd'hui.

## 2. Ce que le jeu en dit aujourd'hui

**À l'accueil.**
- Une fine barre montre la vignette de la prochaine borne et « 3/10 ★ ». La toucher ouvre le Sentier : un chemin
  de vignettes, chacune avec son nombre d'étoiles, sans un mot.
- Le bouton « Univers » ouvre la Vitrine. Un point s'y allume quand il y a du nouveau.
- Nulle part le jeu ne dit comment se gagne une étoile.

**À la fin d'une grille**, la cérémonie montre l'objet nouveau et sa sorte : « Nouvel effet de victoire »,
« Nouveau personnage · Le Pré ». Elle ne donne ni son nom, ni ce qu'il fait. « Essayer » l'équipe.

**Dans la Vitrine**, une ligne en haut dit « Tout se gagne en jouant. Rien ne s'achète. »

| Onglet | Ce qu'il contient | Ce que ça fait | Ce que l'écran dit |
|---|---|---|---|
| **Univers** | 4 univers, puis le tiroir de chacun : 3 personnages, 1 ou 2 de prestige, 2 saisons, la musique. Une ligne de patine : « 🦔 47 · 03/2027 ». | L'univers change tout l'habillage : couleurs, pièces, décor, musique. Un personnage change la pièce posée ; une saison, les couleurs et le ciel ; la musique allume l'ambiance. | Le nom de l'univers et son petit diorama. Fermé : un cadenas et des barres sans mots (« ★ 3/10 », une icône d'Épreuve, « 🥇 2/10 »). Les objets du tiroir sont des vignettes sans nom ; un objet fermé montre « 🦔 3/5 » (« ⏱ 3/5 » pour un prestige du Chrono, un cadenas pour les autres) et, au toucher, « Gagne 5 grilles dans cet univers ». Pour le porc-épic, la dorée et la lanterne, le toucher dit seulement « Se gagne en jouant ». La ligne de patine n'est expliquée nulle part. |
| **Effets** | 18 vignettes mêlées : 6 effets de victoire, 1 effet de pose (Étincelles), 4 cadres, 4 récompenses du Chrono (sablier, Fantôme, comète, chrono doré), 3 sons de pose. | Effet de victoire : l'animation de fin de grille. Étincelles : une gerbe à chaque pièce. Cadre : le bord du plateau. Sablier et chrono doré : l'icône du chronomètre. Fantôme : la barre du rythme de son record, au Chrono. Comète : une traînée derrière le doigt, au Chrono. Son : le son de chaque pièce posée. | Aucune vignette n'a de nom. Fermée, elle montre « ★ 23/40 » ou « ⏱ 3/6 » ; au toucher, « 40 étoiles sur le Sentier ». Pour l'Aube, le toucher dit seulement « Se gagne en jouant ». Ouverte, un toucher l'équipe ou la retire, sans un mot. On n'en garde qu'une par sorte (une victoire, un cadre, un son…), mais ces sortes ne se voient pas. |
| **Insignes** | Les 12 insignes. | Rien : ce sont des trophées. | Le dessin, bronze, argent ou or, et un compte « 37/100 ». Pas un mot, et le toucher ne fait rien : le choix « sans mots » vient du verdict §4.6. |
| **Carnet** | 11 cartes : les 9 techniques de déduction, puis « Deux par ligne » et « Piquants longs ». | Une carte s'ouvre quand une grille ou un indice s'en sert. Trois grilles qui l'exigent, résolues sans indice, lui donnent le tampon « maîtrisée ». Les 11 tampons donnent un insigne et la lanterne du Jardin. | Le nom de la carte, trois points et un tampon rouge. Au toucher, la phrase de la technique. Rien ne dit ce que valent les points ni le tampon. |
| **Colliers** | Les 5 derniers mois. | Une perle par défi du jour fini (brillante le jour même, mate s'il est rattrapé) ; 20 perles font un collier complet. 3 colliers donnent un insigne. | « 12/2026 · 5/20 » et le collier dessiné. Rien ne dit d'où viennent les perles. |
| **Almanach** | 25 fêtes de l'année du jeu, puis 13 cartes postales. | Les fêtes passées se revoient. Une carte postale est une grille d'une forme spéciale, ouverte à sa date. | Les dates, les fêtes voilées à venir, les formes des cartes. Rien ne dit ce qu'est l'Almanach ni que les cartes se jouent. |

Il y a aussi un tiroir caché, les secrets, ouvert par une clé dorée après le premier secret. Il reste
volontairement sans explication : le verdict des secrets le veut ainsi.

## 3. Pourquoi c'est obscur

1. **Les objets n'ont pas de nom à l'écran**, ni dans la Vitrine, ni au Sentier, ni à la cérémonie. Les noms
   (Kintsugi, Ardoise…) n'existent que dans le code.
2. **Rien ne dit ce que fait un objet**, ni où on le verra : à la victoire, à chaque pièce, autour du plateau,
   ou seulement au Chrono.
3. **Les sources ne sont pas expliquées** : ce qu'est une étoile et comment en avoir trois, la patine, une
   médaille d'or, l'Épreuve, un palier du Chrono.
4. **« Se gagne en jouant »** est la seule condition donnée pour trois prestiges (porc-épic, dorée, lanterne) et
   pour l'Aube.
5. **Les collections n'ont pas de mode d'emploi** : les Insignes (des nombres sans mots), les points du Carnet,
   les perles des Colliers, l'Almanach.
6. **Équiper se fait en silence** : un toucher change le rendu du jeu sans le dire. On ne voit pas non plus
   qu'on n'en garde qu'un par sorte.
7. **Les noms se répètent** : le bouton « Univers » ouvre la Vitrine, dont le premier onglet est aussi
   « Univers ». Ce point est traité à part (le nom est demandé au propriétaire).

## 4. Propositions

**A. La fiche d'un objet (le cœur).** Toucher une vignette, ouverte ou non, dans la Vitrine, au Sentier ou à la
cérémonie, ouvre une petite fiche :
- le nom (« Kintsugi ») et la sorte (« Effet de victoire ») ;
- l'objet en grand, animé (un effet se joue en petit ; un son se fait entendre) ;
- une phrase pour dire ce qu'il fait : « À la fin d'une grille, l'or coule le long des frontières. » ;
- comment on l'obtient, avec la progression :
  - « 40 étoiles sur le Sentier » et la barre 23/40 ;
  - pour un prestige : « Finis le chapitre E4 d'Expert » ;
- pour un objet gagné, « Utiliser » ou « Retirer », et « En service » quand il l'est.

La fiche remplace les messages qui passent et le toucher qui équipe en silence.

Coût :
- un nom et une phrase par objet, environ 45 objets, dans les six langues, soit environ 90 textes ;
- une fiche dessinée dans `collection.rs`.

**B. Un « ? » par onglet.** Un rond « ? » en haut de chaque onglet ouvre quatre lignes au plus. Par exemple :
- Insignes : « Des trophées : ils ne changent rien au jeu. Chacun se gagne en atteignant un nombre, montré sous
  lui. »
- Colliers : « Chaque défi du jour fini ajoute une perle au collier du mois. 20 perles font un collier
  complet. »
- Carnet : « Une carte par technique de déduction. Trois grilles qui l'exigent, résolues sans indice,
  lui donnent le tampon “maîtrisée”. »
- Almanach : « Les fêtes de l'année : touche une fête passée pour la revoir. Les cartes postales sont des
  grilles à jouer, chacune ouverte à sa date. »

Coût : 6 textes, dans les six langues.

**C. Les étoiles expliquées là où on les gagne.**
- La carte de fin dit pourquoi on a 1, 2 ou 3 étoiles : « ★ gagnée · ★ sans erreur · ☆ en moins de 1:30 ».
- L'écran du Sentier dit en une ligne : « Chaque grille donne jusqu'à 3 étoiles : gagnée, sans erreur, sous le
  temps. »

Coût : quelques textes et la carte de fin (`play.rs`).

**D. Des sous-titres dans l'onglet Effets.** Les 18 vignettes se rangent sous trois titres courts :
- « À la victoire » : les effets de victoire ;
- « Pendant la partie » : Étincelles, les sons, les cadres ;
- « Au Chrono » : le sablier, le Fantôme, la comète, le chrono doré.

Cela rend visible la règle « une seule par sorte ». Coût faible.

**E. Revoir les onglets.** Par exemple : Univers, Décor (effets, cadres, sons), Trophées (insignes, colliers,
Carnet), Almanach. C'est un plus grand chantier. Je ne le conseille pas avant d'avoir vu ce que A à D
suffisent à éclaircir.

**F. Les insignes avec des mots.** Le verdict §4.6 les voulait sans mots. La demande du propriétaire va dans
l'autre sens. Je propose de garder le dessin sans mots, et de mettre les mots dans la fiche (A) : « Cent
hérissons · 100 grilles gagnées · 37/100 ».

## 5. Recommandation

**A, B, C et D ensemble, dans la même version.** Ils répondent aux deux questions du propriétaire :
- « à quoi ça sert » : la fiche, les sous-titres et le « ? » ;
- « comment l'obtenir » : la fiche et les étoiles expliquées.

Ils ne changent aucune règle et ne touchent pas à la sauvegarde. Il faut environ 110 textes nouveaux dans les
six langues, à faire relire (l'irlandais et le valencien surtout). Je garde E pour plus tard, et F passe par la
fiche.

Ordre de travail proposé :
1. les noms et les phrases des objets (relus à part) ;
2. la fiche (A) ;
3. les étoiles (C) ;
4. le « ? » (B) et les sous-titres (D).

## 6. Questions au propriétaire

1. La fiche d'un objet au toucher (A) : oui ?
2. Le « ? » de chaque onglet (B) : oui ?
3. Les étoiles expliquées à la fin d'une grille et au Sentier (C) : oui ?
4. Les sous-titres de l'onglet Effets (D) : oui ? Et faut-il revoir les onglets eux-mêmes (E), maintenant ou
   plus tard ?
5. Les insignes : des mots dans la fiche seulement (F), ou aussi sous le dessin ?
