# Notoca : œufs de Pâques et jours spéciaux (propositions)

Propositions du 29/11/2026, tirées d'une recherche sur ce que font les jeux aimés (Animal Crossing, Minecraft,
NetHack, Pokémon Or/Argent, les Doodles de Google, Celeste, Wordle) et sur ce que Notoca permet. Rien n'est
encore dans le code. Les dates et les numéros de défi sont calculés à partir du défi n° 1, le lundi 30/11/2026.

## 1. Ce qu'on retient des autres jeux

| Enchante | Culpabilise |
|---|---|
| Une surprise sans condition (« Minceraft », 1 écran titre sur 10 000) | Une exclusivité datée, perdue à jamais |
| Ce qui revient chaque semaine ou chaque année (Pâques recalculée chaque année) | Une récompense pour avoir joué ce jour-là |
| Ce qu'on peut revoir après coup (la bibliothèque des Doodles) | Un compteur « 3/12 secrets » |
| Sans effet sur le jeu (les fraises de Celeste) | Un effet sur le jeu (la chance de NetHack à la pleine lune) |
| Le même jour pour tous les joueurs | Une notification, un rappel |

Deux mises en garde :
- Le Bunny Day d'Animal Crossing (2020) a dû être corrigé en plein événement : les œufs encombraient tout.
  Un événement décore, il n'encombre pas.
- Le « jeu sur rendez-vous » (Zagal, Björk et Lewis, 2013) est un motif sombre : rien ne doit obliger à revenir
  un jour précis.

## 2. Règles

1. **Décor, jamais règle.** Aucun événement ne touche la grille, le chrono, les étoiles, les indices, la série
   ou le message partagé.
2. **Le défi du jour ne change jamais.** Sa liste est figée et épinglée par un test. Remplacer la grille de
   certains jours ferait voir une autre grille sous le même « #n » à qui a une version pas à jour ou un cache web
   périmé. Les événements sont une couche de décor à part.
3. **Jamais pendant une grille.** L'accueil, la Vitrine, le Rideau, l'écran de fin ; pendant une grille, seul le
   ciel du fond peut changer.
4. **Court.** À l'écran de fin, 1,5 s au plus, un toucher l'écourte. Une cérémonie par écran : déblocage,
   puis événement, puis moment rare. En Mode vitesse, seul le décor fixe reste.
5. **Rien à manquer.** Ce qui est daté revient chaque année, et l'Almanach permet de revoir ce qui est passé,
   même sans avoir joué ce jour-là. Les secrets ne sont jamais listés.
6. **Rien à gagner, rien à compter.** Aucun déblocage, aucun « x/y », aucun lien avec la série.
7. **Lisibilité et accessibilité.** Les couleurs, motifs et contours de la grille ne changent pas. Au plus
   3 éclats par seconde (WCAG 2.3.1). En Animations réduites, une image fixe. Chaque son a son équivalent visuel.
8. **Sans mots, déterministe, le même jour pour tous.** La date et l'heure locales, des graines fixes (le n° du
   défi, l'année), des tests qui épinglent les dates de 2027 à 2030.
9. **Un interrupteur** « Calendrier vivant », allumé par défaut.
10. **Aucune date personnelle dans le code**, qui est public.

## 3. Le socle technique

- `src/calendrier.rs` (bibliothèque, pur, testé) : `evenements(jour, minute, langue) -> Vec<Evenement>`.
- **Pâques** par le comput grégorien (Meeus, Jones et Butcher, 11 étapes d'entiers). Tests : 28/03/2027,
  16/04/2028, 01/04/2029, 21/04/2030. Mardi gras = Pâques − 47 (le 29/02 en 2028).
- **Solstices et équinoxes** par le polynôme de Meeus (le solstice de juin 2028 tombe le 20/06 : pas de date fixe).
- **Pleines lunes** : une table des instants de 2026 à 2050 (catalogue de la NASA, environ 1,3 Ko), convertis une
  fois en dates de l'heure d'Espagne (certaines passent minuit), puis le mois moyen au-delà.
- **Heure locale** : `platform::today()` et `tz_offset_min()` existent déjà sur le web et sur Android.
- Écarté : secouer le téléphone (miniquad n'a pas d'accéléromètre) ; une « mélodie cachée » (la solution est une
  permutation, aucun air n'est possible) ; un effet sur le jeu ; une grille du défi remplacée.

## 4. Les idées retenues, par lot

### Lot 1 : la v1.1 « Calendrier vivant », avant le 20/12/2026

Le 24/12/2026 est déjà le défi n° 25 : ce lot vise Noël.

| Idée | Quand | Ce qu'on voit |
|---|---|---|
| Le socle | toujours | `calendrier.rs`, le réglage « Calendrier vivant » |
| Moments rares | 1 victoire sur 40 environ ; au défi, graine = n° du défi | Un bébé hérisson, une comète, une hirondelle… 1,5 s, la même pour tous ce jour-là |
| Le logo qui ne se touche pas | glisser une lettre de NOTOCA | Les lettres se repoussent : impossible d'en faire toucher deux |
| NOTACO | 1 lancement sur 1 000 | Deux lettres du logo interverties, qui se remettent en place |
| Nadal | 24–26/12 | Neige fine, houx au cadre ; grelots à la victoire |
| Inocentada | 28/12 | Un bonhomme de papier dans le dos d'une pièce, sur l'écran de fin ; un toucher le décolle |
| Les douze raisins | 31/12, 23:59:48 → 00:00, hors grille | Douze coups de cloche, un grain à chacun, puis une gerbe douce |
| Fève et Befana | 6/1 | Une fève sous une pièce tirée par la date, qui reçoit une couronne ; un balai traverse le ciel |
| Numéros brodés | #100 (9/3/2027), #365, #500, #1000, #1470 | Le numéro brodé sur le Rideau du défi |

### Lot 2 : avant février 2027

| Idée | Quand | Ce qu'on voit |
|---|---|---|
| L'Almanach | onglet de la Vitrine | Les jours passés, avec « revoir » ; jamais de liste des secrets |
| Brigid, Chandeleur, Carnaval | 1/2, 2/2, Pâques − 47 | Croix de joncs ; une crêpe qui saute sur l'accueil ; des loups vénitiens hors grille |
| Le cœur qui ne touche pas | 14/2 | Les deux pièces les plus proches s'envoient un cœur de papier sans se toucher |
| Fallas | 1–19/3 (mascletà à 14:00), plantà le 15, cremà le 19 au soir | Une salve de 2 s au plus ; une falla de gemmes qui grandit dans le décor, brûlée par la 1re victoire du 19 |
| Pádraig | 1–17/3 | Des trèfles dans le décor, une harpe le 17 |
| Jour de π | 14/3 | L'onde d'Atelier trace un cercle |
| Pâques | Pâques et la veille | Trois œufs cachés hors grille, chacun s'ouvre sur un hérisson nouveau-né |
| Poisson d'avril | 1/4 | Un poisson de papier dans le dos d'une pièce |
| Toca madera | mardi 13, vendredi 13, vendredi 17 | Un chat noir passe ; à la victoire, chaque pièce touche du bois (du fer en italien) |
| Pleine lune, hérissons noctambules | 3 jours autour de la pleine lune ; 22:00–06:00 | Une lune pleine ; la nuit, les hérissons lèvent le museau, des lucioles |
| Hibernation | accueil, du 1/11 à l'équinoxe de printemps | Un hérisson dort sous les feuilles ; touché, il éternue ; au printemps, il s'étire |

### Lot 3 : le reste de l'année 2027

Solstice et Sant Joan (21–24/6), étoiles filantes (10–13/8 ; le #256 tombe le 12/8/2027), éclipse du 2/8/2027,
Mocadorà (9/10, défi #314), Samhain et son navet creusé (31/10–2/11), l'anniversaire du jeu (30/11, défi #366 :
une bougie sur le logo, et rejouer le #1 montre son premier temps), sept touchers sur une pièce du diorama
(un secret par univers), le code Konami sur le web.

### À part : les cartes postales

Des grilles bonus dont une région dessine un cœur, un trèfle ou les lettres NOTOCA, dans l'Almanach, hors
Sentier et hors série. Il faut d'abord apprendre au générateur à figer des régions (coût L, essai au générateur
avant de promettre quoi que ce soit).

## 5. Questions ouvertes

1. **Les dates personnelles** (anniversaires) : un réglage « Dates à fêter » gardé dans la seule sauvegarde du
   joueur, ou un « code cadeau » privé qui encode la date sans nom ?
2. **Les fêtes régionales pour toutes les langues** (Fallas, Brigid, Inocentada), seule la matière du « toca
   madera » suivant la langue : d'accord ?
3. **Les cartes postales** valent-elles un essai au générateur ?
4. **Une mascletà franchement sonore**, au volume des effets : acceptable ?
5. **L'Almanach** montre-t-il les dates à venir en silhouette, ou seulement les dates passées ?

## 6. Réponses du propriétaire (30/11/2026)

1. **Les dates personnelles** : oui aux deux. Un réglage « Dates à fêter » gardé dans la seule sauvegarde du
   joueur, et un code cadeau privé. Aucune date ni aucun nom dans le code public.
2. **Les fêtes régionales pour toutes les langues** : oui.
3. **Les cartes postales** : oui, à faire. Le propriétaire propose certaines de ses photos, retravaillées, si
   besoin : seulement des silhouettes qu'il aura choisies, sachant qu'elles deviendraient publiques (le
   dépôt et la version web le sont).
4. **Une mascletà franchement sonore** : oui (au volume des effets, réglable).
5. **L'Almanach** : les fêtes à venir en silhouette, oui.
6. **Ajout : des modes secrets**, qu'on découvre en jouant d'une certaine façon. Recherche approfondie à faire
   sur ce qui est possible et sur la manière de l'implémenter (`docs/idees/modes_secrets/`).

## 7. Ce qui est fait

- **Lot 1** (v1.1.0) : le socle, les moments rares, le logo qui ne se touche pas, NOTACO, Nadal, Inocentada,
  les douze raisins (sur les coups de minuit), fève et Befana, les numéros brodés ; l'Almanach ; les dates à
  fêter et leur code cadeau ; les cartes postales.
- **Lots 2 et 3** (v1.2.0) : toutes les fêtes des tableaux du §4, de Brigid à l'anniversaire du jeu, avec la
  pleine lune, les nuits et l'hibernation. L'Almanach passe à trois pages de fêtes, plus une page de cartes
  postales. La première victoire du soir du 19 mars brûle la falla de l'accueil pour l'année.
- **Pas encore faits** : rejouer le #1 le jour de l'anniversaire pour revoir son premier temps ; sept
  touchers sur une pièce du diorama ; le code Konami sur le web ; les œufs et les loups à l'écran de fin.

