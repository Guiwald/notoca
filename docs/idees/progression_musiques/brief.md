# Brief : le rythme des déblocages, et des musiques d'ambiance à gagner

Ce brief est donné tel quel à chaque chercheur. Les chercheurs travaillent chacun de leur côté ; un juge les
départagera.

## Le jeu

Notoca, jeu de logique « une pièce par ligne, colonne et région, jamais collées ». Lire
`docs/idees/roguelike/brief.md` (« Le jeu tel qu'il est », « Pour qui », « Contraintes »), `docs/idees/verdict.md`
§4 (progression et déblocages de la v1) et le code de la progression : `src/progress.rs` (Sentier, patine,
récompenses de mode, insignes, Carnet), `src/collection.rs` (Vitrine, cérémonie des déblocages), `src/sfx.rs`
(tous les sons sont synthétisés par le code au chargement, en WAV en mémoire, joués par macroquad ; aucun
fichier audio).

## Ce que le propriétaire a dit en jouant à la v1.1 (30/11/2026)

Ses mots, tels quels :

> « Les nouveaux trucs, à tester, il faut peut-être les nommer, et nommer ce que c'est : nouveau personnage,
> nouveau thème, etc. Par contre, récupérer un nouveau personnage et un nouveau thème en 8 niveaux seulement,
> c'est bien s'il y a des dizaines et des dizaines de surprises, mais sinon on a tout dès le début et ensuite
> plus rien. J'aime beaucoup les effets spéciaux, et j'aime bien qu'il n'y ait pas de musique. Peut-on ajouter
> en récompenses/bonus/easter eggs par exemple des musiques, d'ambiance ? »

Constats : Flotte s'ouvre à 20 étoiles (environ 8 grilles Facile), Jardin à 60 ; l'Atelier est offert dès le
début, sans que rien ne le dise ; ensuite les déblocages s'espacent beaucoup (Sentier de 600 étoiles, patine
jusqu'à 80 grilles par univers).

## La question

1. **Le rythme** : comment répartir les déblocages pour qu'il y ait des surprises régulières sur toute la vie du
   jeu (des centaines de grilles, des mois de défis), sans donner tout au début ni laisser de longs déserts ?
   Combien de déblocages faut-il, de quelle nature (univers, pièces, saisons, effets, cadres, musiques, fêtes,
   cartes postales, secrets…), et à quels seuils ? Comment les présenter (les nommer : « nouvel univers »,
   « nouvelle pièce »… sans trop de texte, six langues) ?
2. **Des musiques d'ambiance à gagner** : pas de musique par défaut (le propriétaire aime le silence) ; des
   ambiances à débloquer et à activer, une par univers ou plus. Comment les **générer par le code** comme les
   sons actuels (synthèse, séquenceur procédural, boucles, harmonie avec la note jouée à chaque pose), sans
   fichier audio, légères en mémoire et en calcul sur un téléphone et en WebAssembly ? Comment éviter la lassitude
   (variations, longueur des boucles, silence entre les phrases) ? Quel lien avec la mélodie de victoire, qui
   existe déjà ?

## Contraintes

- Pas de monnaie, pas de rareté artificielle, rien qui culpabilise ; les scores avec croix automatiques (🪄) ne
  comptent pas pour les chemins « à la main » (voir `docs/plan_v1.md`, v1.0.0).
- Ne pas dévaluer ce qui est déjà gagné par les joueurs (des sauvegardes existent) : on peut ajouter des paliers,
  pas en retirer.
- Six langues ; le moins de texte possible.
- Un seul développeur, Rust et macroquad ; tout dessin et tout son par le code.

## Ce qu'on attend

Un document en français, d'environ 3 000 à 4 500 mots :

1. **Précédents**, avec sources : rythme des déblocages dans des jeux de réflexion aimés (et la théorie : boucles
   de récompense, « surprise and delight », courbes de progression), musiques d'ambiance génératives (*Mini
   Metro*, *Proteus*, *Brian Eno*, *Spore*, *Monument Valley*, *Alto*…).
2. **Une nouvelle courbe** des déblocages : un tableau complet (seuil, nature, nom), qui garde tout ce qui existe
   et l'étale ; combien de surprises sur 100, 300, 1 000 grilles et un an de défis.
3. **La présentation** d'un déblocage (nommer sans trop de mots) et l'Atelier offert dès le début.
4. **Les musiques** : leur conception (synthèse, structure, variations), une par univers ou plus, comment elles
   s'activent, ce qu'elles coûtent (mémoire, calcul, temps de chargement), comment les tester.
5. **Un plan** en étapes, avec coûts (S/M/L), et ce qu'il ne faut pas faire.
6. **Questions** pour le propriétaire (cinq au plus).

Être honnête : ce qui est vérifié, ce qui est supposé, ce qui serait une mauvaise idée.
