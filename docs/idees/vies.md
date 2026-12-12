# Le mode « avec vies »

Conception décidée avec le propriétaire le 30/11/2026, par un grill en huit questions. Elle rouvre une
décision du brief (« erreurs comptées, sans vies »), mais seulement pour qui allume le réglage.

Le 12/12/2026, le propriétaire a demandé les vies par défaut (« Il faut mettre le système de vies par
défault. ») : le réglage est allumé pour une sauvegarde neuve (règle 1). Les sauvegardes existantes ne
changent pas ; la question de les allumer aussi lui est posée.

## D'où ça vient

Une joueuse habituée du genre (retour n° 2 de `docs/retours_joueurs.md`) préfère jouer avec des vies. Sans
vies, dit-elle, elle clique n'importe où et n'est pas motivée à réussir. Ce qu'elle aime dans une appli
concurrente : elle sait qu'elle a trois vies, et parfois elle décide d'en sacrifier une. Ce qu'il lui faut,
ce sont des **sanctions immédiates**. Ses proches décrivent aussi des indices qu'on regagne en jouant.

Le constat de départ : une pièce fausse est refusée et expliquée. Elle coûte une erreur, mais elle renseigne.
Deviner ne coûte donc presque rien : seule la 2e étoile y perd.

## Ce que dit la recherche

- **Le prix d'un pari.** Pour qu'on arrête de deviner, un pari doit coûter plus cher qu'un indice. Si un
  indice coûte une vie, un pari entre deux cases coûte en moyenne une demi-vie (une chance sur deux de tomber
  juste) : le pari reste plus rentable. C'est le calcul déjà fait pour la Traversée
  (`docs/idees/roguelike/verdict.md`, les braises).
- **Une vie gratuite paie les paris.** Un bouclier qui pardonne encourage la devinette
  (`docs/idees/roguelike/proposition_A.md`).
- **Les indices gagnés.** Sur 50 000 élèves d'un jeu éducatif (Refraction), les indices gagnés font jouer
  plus longtemps, sans améliorer les résultats (O'Rourke, Ballweber et Popović, L@S 2014,
  [dblp](https://dblp.uni-trier.de/rec/conf/lats/ORourkeBP14.html)). Dans *Professor Layton*, les pièces
  d'indice sont rares et se dépensent avec soin ([wiki](https://layton.fandom.com/wiki/Hints)).
- **Pas de monnaie à prix.** Le verdict (§11, les « Éclats ») a refusé une monnaie : elle donne l'air d'un jeu
  à achats et oblige à compter. Le jeu a déjà un modèle plus simple : les jours de repos du défi (gagnés, deux
  au plus en réserve, jamais achetés).

## Les règles

1. **Un réglage « Vies »,** dans les Réglages, sous « Croix automatiques ». Allumé, un petit cœur s'affiche
   en haut de la liste des niveaux (un témoin, pas un bouton).
   - Éteint au départ jusqu'au 12/12/2026 ; **allumé** depuis pour une sauvegarde neuve. Une sauvegarde plus
     ancienne garde son réglage : celle qui n'a pas le champ (d'avant la v1.3) se relit sans vies, car un champ
     absent prend le défaut de son type (faux), pas celui de la sauvegarde neuve (test
     `lives_fields_default_and_round_trip`).
   - À la première grille avec des cœurs, une phrase les présente une fois, avant toute erreur : « Une erreur
     coûte un cœur. Tu en as trois. » (le texte du réglage). Un nouveau joueur sait ce que sont les cœurs
     avant de pouvoir perdre une grille.
2. **Où il s'applique :** la campagne de Facile à Expert, la réserve libre et les cartes postales de
   l'Almanach, c'est-à-dire là où les erreurs sont seulement comptées. **Pas** au défi du jour (son « ❌ »
   partagé est déjà une sanction publique, et la série ne doit pas casser sur un pari), ni au Chrono (une
   erreur y coûte du temps), ni en Lucifer (il a ses trois flammes), ni à l'Épreuve et à la Porte (une erreur
   y fait perdre), ni au tutoriel.
3. **Trois cœurs par grille.** Une pièce refusée coûte un cœur, même en Facile quand l'indice s'ouvre de
   lui-même. Une croix fausse ne coûte rien : la vérifier donnerait la solution.
4. **Le refus reste expliqué** (fil rouge, case barrée). Un cœur sacrifié achète une information : c'est le
   sacrifice volontaire que la joueuse aime.
5. **Les ampoules 💡 :** une réserve de 0 à 3, gardée d'une grille à l'autre.
   - Un indice prend une ampoule et ne coûte pas de cœur. L'indice entier (ses trois temps) ne prend qu'une
     ampoule.
   - Sans ampoule, un indice coûte un cœur. Au dernier cœur sans ampoule, le bouton de l'indice est grisé :
     un indice ne fait jamais perdre la grille.
   - En Facile, les indices restent gratuits : ni ampoule ni cœur.
   - On gagne une ampoule par grille gagnée avec les vies, **sans erreur, sans indice et sans croix
     automatiques** (la grille « sans faute » de l'insigne « Sans faute 50 »), même rejouée. Le plafond de 3
     empêche les stocks.
   - On en reçoit 3 la première fois qu'on allume les vies, et seulement cette fois-là. Une sauvegarde
     neuve les reçoit d'emblée, avec les vies allumées : les éteindre puis les rallumer n'en redonne pas.
6. **À zéro cœur,** la grille est perdue et se vide (pièces, croix, cases barrées). « Réessayer » la relance
   tout de suite, vide, avec trois cœurs. Rien d'autre n'est perdu ni noté : ni les étoiles déjà gagnées, ni
   la campagne, ni les ampoules en réserve. Les ampoules dépensées dans la grille perdue ne reviennent pas.
   « Recommencer », dans la pause, rend aussi les trois cœurs : il fait perdre le même travail qu'une défaite.
7. **Les étoiles ne changent pas.** Un indice fait toujours perdre la 2e étoile, même payé par une ampoule :
   l'ampoule protège le cœur, pas l'étoile. Pas d'autre récompense ; la carte de fin dit « +1 💡 » quand on
   gagne une ampoule.
8. **L'affichage.**
   - Trois cœurs à la place du compteur d'erreurs, en haut à droite (comme les flammes de Lucifer, qui
     restent à Lucifer). Une erreur éteint un cœur, qui rétrécit. Le dernier cœur bat doucement.
   - Le nombre d'ampoules est écrit sur le bouton de l'indice ; à 0, le bouton porte un petit cœur (l'indice
     coûtera un cœur).
   - La carte de fin montre les cœurs qui restent, et « +1 💡 ».
9. **Les croix automatiques** restent permises avec les vies. Une grille 🪄 ne rapporte ni étoile ni ampoule.
10. **Une grille garde la règle de son ouverture.** Changer le réglage en cours de partie ne la change pas
    (sinon, éteindre les vies au dernier cœur sauverait la grille). La règle est notée dans la grille en
    cours (`Resume.lives`) et relue à la reprise.

## Écarté

| Idée | Raison |
|---|---|
| Un mode à part, avec ses grilles | Le besoin est une sanction dans les grilles qu'elle joue déjà. Un mode à part, c'est la Traversée (rogue-like), qui a déjà ses braises. |
| Des vies imposées en Difficile et Expert | Elles s'imposeraient à tous, y compris aux débutants. |
| Des vies au défi du jour | Un pari raté casserait la série, et les messages ne se compareraient plus. |
| Un indice qui coûte simplement une vie | Le pari (une demi-vie en moyenne) resterait plus rentable que l'indice. |
| Des vies gratuites à gagner | Une vie de plus rend le pari moins cher : l'inverse du but. Possible plus tard sur la même réserve, si la joueuse le demande. |
| Des points avec des prix | Une monnaie, déjà refusée par le verdict (§11). |
| Garder les pièces justes à la défaite | Il n'y aurait plus de sanction. |
| Compter les défaites | Une trace de plus pour un réglage personnel ; la demande est une sanction, pas une statistique. |
| Couper les croix automatiques avec les vies | Un choix de moins, sans gain : une grille 🪄 ne rapporte déjà rien. |

## Dans le code

- `src/save.rs` : `SaveData.lives` (le réglage, vrai dans `SaveData::default()`), `bulbs` (0 à 3),
  `bulbs_given` (les 3 offertes) ; `Resume.lives` et `Resume.bulb_hints` (les indices payés par une ampoule).
- `src/play.rs` : `hearts` (la règle de cette grille) ; les cœurs reprennent `lives` et `flames_out` de
  Lucifer. Cœurs perdus = erreurs + indices qui n'étaient ni gratuits ni payés par une ampoule. La phrase de
  la première grille avec des cœurs est un conseil (`tips`, « hearts ») donné dans `Play::update`.
- `src/vies.rs` : le dessin du cœur et le compte des cœurs (testé).
- `src/main.rs` : la ligne de réglage (id 14) et le témoin de la liste des niveaux.
- `src/i18n.rs` : cinq textes, six langues.

## À vérifier avec la joueuse

- Si ses « ❌ » restent hauts au défi du jour, rouvrir la question des vies au défi.
- Si elle regrette les vies gratuites, les ajouter sur la même réserve (une ampoule rallume un cœur).
