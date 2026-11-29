# Brief : une direction « rogue-like » pour Notoca

Ce brief est donné tel quel à chaque chercheur. Il décrit le jeu tel qu'il existe, la question posée, les
contraintes, et ce qu'on attend. Les chercheurs travaillent chacun de leur côté ; un juge les départagera.

## Le jeu tel qu'il est (v1, décembre 2026)

Notoca est un jeu de logique **original** du genre « une pièce par ligne, colonne et région » (le genre du
*Star Battle* à une étoile, connu aussi par *Queens*). On ne recrée aucun jeu existant : ni nom, ni
personnages, ni visuels, ni niveaux.

**Règles.** Une grille N×N (5×5 à 11×11) découpée en N régions de couleur. Il faut poser N pièces (des
hérissons, dans l'univers de départ) : **une par ligne, une par colonne, une par région**, et **deux pièces ne
se touchent jamais**, même par un coin. Chaque grille a **une solution unique**, trouvable par la seule
logique. Toucher une case y met une croix ; la toucher à nouveau y pose une pièce. Le jeu connaît la solution :
une pièce fausse est refusée et compte une erreur.

**Variantes de règles** (déjà dans le moteur) :
- *Deux par ligne* : deux pièces par ligne, colonne et région (grandes grilles) ;
- *Piquants longs* : deux pièces ne peuvent pas non plus être à un saut de cavalier l'une de l'autre.

**Le solveur humain** rejoue chaque grille avec 9 techniques classées, toujours la plus simple qui avance :
Voisines, Complète, Dernières cases, Confinement, Étouffement, Paire, Triplet, Quadruplet, Impasse (supposer
une pièce mène à une contradiction). Il donne pour chaque grille : les techniques utilisées et combien de
fois, la plus difficile, un **score** (somme des poids des pas : 0, 0, 1, 2, 3, 6, 10, 15, 25) et un **temps
cible** (10 s + 0,6 s × cases + 1,4 s × score). Il sert aussi aux **indices** : le jeu surligne une zone et
explique la prochaine déduction en une phrase.

**Le générateur** fabrique des grilles uniques à un profil donné (taille, variante, technique la plus
difficile permise, fenêtre de score, nombre d'Impasses). Vitesses mesurées sur un ordinateur (10 fils) :
de 45 000 bonnes grilles par minute (9×9 faciles) à environ 50 par minute (11×11 à deux Impasses). Sur un
téléphone ou en WebAssembly, compter dix à cent fois moins. Les grilles difficiles sont donc **générées
d'avance** et embarquées dans le jeu ; les faciles pourraient l'être sur l'appareil.

**Modes existants :**
- **Campagne** : Facile, Moyen, Difficile (50 grilles chacune), puis Expert (50, avec les variantes), puis
  **Lucifer** (30 grilles extrêmes, trois erreurs font perdre la grille, ni indice ni croix automatiques).
  Trois étoiles par grille (finie, sans erreur, sous le temps cible), médailles de temps.
- **Défi du jour** : la même grille pour toute la famille, une liste figée d'avance ; un message à partager
  façon Wordle (temps, médaille, erreurs, une case par pièce dans l'ordre de pose), une série, un collier de
  perles par mois.
- **Chrono** : 12 paliers ; une manche = plusieurs grilles d'affilée avec un budget de temps ; une erreur coûte
  5, 10 puis 15 s ; chaque palier atteint reste acquis ; un « Fantôme » montre le rythme du record.
- **Réserve libre** : des grilles en plus après chaque campagne.

**Progression, sans monnaie :** le Sentier (les étoiles débloquent univers, effets, cadres), la patine (les
grilles gagnées dans un univers débloquent ses variantes et saisons), le **Carnet de déductions** (11 cartes :
les 9 techniques et les 2 variantes ; une carte reçoit le tampon « maîtrisée » après 3 grilles qui l'exigent,
résolues sans indice), 12 insignes sans mots. Quatre univers interchangeables (Le Pré, Atelier, Flotte,
Jardin) : la même grille, un autre habillage (couleurs, pièce, sons).

**Brouillon :** un mode où l'on pose des pions fantômes, jamais vérifiés, pour essayer une hypothèse.

## Pour qui

- Trois adultes d'une même famille qui **adorent le genre** et y jouent beaucoup, dont une joueuse **très forte
  et très rapide**.
- Le développeur, qui **découvre le genre**.
- Android et version web installable, hors ligne.
- Jeu personnel : **ni monétisation, ni publicité, ni compte, ni serveur, ni vies limitées dans le temps, ni
  attente forcée, ni notification**. La progression reste sur l'appareil.

## La question

**Peut-on, et comment, donner à Notoca une direction « rogue-like » (ou rogue-lite) ?** Par exemple : des
parties (« runs ») faites d'une suite de grilles, des choix entre plusieurs chemins, des modificateurs qui
changent les règles ou les outils, des ressources qui s'usent (temps, erreurs, indices), une fin de partie
possible, une progression d'une partie à l'autre. Tout cela est à étudier, rien n'est décidé : on peut
conclure qu'une partie seulement de ces idées convient à un jeu de déduction à solution unique.

**Et, si possible, que ce soit instructif.** La partie devrait apprendre quelque chose au joueur : au minimum
les techniques de déduction (le Carnet existe déjà), peut-être davantage (raisonner par hypothèse, repérer
une contrainte cachée, s'organiser). Comment une partie rogue-like peut-elle être aussi un bon apprentissage :
entraînement ciblé sur les techniques mal maîtrisées, difficulté qui s'adapte, retours qui expliquent, sans
devenir une leçon ennuyeuse ni un examen ?

## Contraintes

- **La logique reste reine.** Chaque grille garde une solution unique, trouvable sans deviner. Un modificateur
  qui rendrait une grille ambiguë, ou qui obligerait à deviner, est exclu. Les règles et les outils changés
  par la partie doivent rester vérifiables par le solveur.
- **Pas de hasard qui punit la compétence.** Le hasard peut choisir les grilles, les offres, les chemins ;
  il ne doit jamais faire perdre un joueur qui a bien raisonné.
- **Zéro fuite** : aucune aide ne doit révéler la solution en dehors des indices prévus (pas de barre de
  progression par région, pas de couleur qui change selon les régions trouvées, rien qui « attend » une case).
- **Sans texte ou presque.** Six langues (français, anglais, italien, espagnol, valencien, irlandais) : chaque
  mot coûte six traductions. Les modificateurs doivent se comprendre par des pictogrammes et un exemple joué.
- **Un seul développeur.** Rust et macroquad : dessin vectoriel par le code, sons synthétisés, pas d'images.
  Coût réel à donner (S, M, L) et ce qui demande d'étendre le générateur ou le solveur.
- **Sans manipulation.** Pas de rareté artificielle, de récompense pour avoir joué tel jour, de « encore une
  partie » fabriqué par des boucles de récompense aléatoire ; pas de puissance qui rend le jeu trivial
  (une progression permanente qui facilite tout casse la logique du genre).
- **Partage familial sans serveur** : un message texte comme celui du défi du jour est possible (une graine
  de partie partagée, par exemple, pour que toute la famille joue la même).
- La partie doit pouvoir **s'interrompre à tout moment** et reprendre plus tard.

## Ce qu'on attend de chaque chercheur

Un document en français, structuré, d'environ 3 000 à 5 000 mots :

1. **Précédents.** Ce que font les jeux rogue-like de réflexion ou de logique (par exemple *Slay the Spire*,
   *Balatro*, *Luck be a Landlord*, *Desktop Dungeons*, *Dicey Dungeons*, *DemonCrawl* et les démineurs
   rogue-like, *Hexcells*, *Tametsi*, *Peglin*, *Cobalt Core*, *Backpack Hero*, *Into the Breach*, les jeux de
   type picross ou sudoku qui ont essayé la formule, et d'autres). Qu'est-ce qui marche, qu'est-ce qui échoue,
   surtout quand le cœur du jeu est une déduction exacte ? Citer des sources (avec liens) pour les faits.
2. **Apprendre en jouant.** Ce que disent la recherche et la pratique : pratique délibérée, répétition espacée,
   entrelacement, difficulté désirable, exemples travaillés et étayage qui s'efface, zone proximale,
   rétroaction. Comment des jeux l'ont fait (*The Witness*, *Baba Is You*, *Opus Magnum*, *SpaceChem*, les
   écoles d'échecs, Duolingo, etc.), et ce qui s'applique à des grilles de déduction. Sources.
3. **Ce que veut dire « rogue-like » pour Notoca.** Les briques possibles (structure d'une partie, carte et
   choix, ressources, modificateurs de règles, outils à usage limité, rencontres spéciales, « boss », fin de
   partie, progression d'une partie à l'autre), chacune jugée : plaisir durable, tenue pour des joueurs
   rodés, accueil d'un débutant, valeur d'apprentissage, faisabilité, risques. Être concret : donner des
   exemples de modificateurs ou de rencontres, dire comment le solveur et le générateur les vérifient.
4. **Une proposition de mode** cohérente, avec son nom provisoire, le déroulé d'une partie type (de la première
   à la dernière grille), ce qui se gagne, ce qui se perd, ce qui reste d'une partie à l'autre, comment le mode
   apprend (et à qui), comment il se partage, comment il s'intègre aux modes et à la progression existants
   (Carnet, insignes, univers) sans les dévaluer.
5. **Un plan pour y aller** : les étapes (avec un premier essai au générateur et un prototype jouable minimal),
   ce qui est à vérifier avant de s'engager, le coût de chaque étape (S/M/L), et ce qu'il ne faut surtout pas
   faire.
6. **Questions ouvertes** pour le propriétaire.

Être honnête : dire ce qui est vérifié, ce qui est supposé, et ce qui serait une mauvaise idée.

## Retours du propriétaire (29/11/2026 au soir, après un test avec une joueuse débutante)

Ces retours sont arrivés après le brief ; ils comptent autant que lui.

- **Le tutoriel muet n'a pas suffi** : la joueuse n'a pas compris ce qu'il fallait faire, ni la règle « une par
  couleur ». Chaque étape d'un apprentissage doit expliquer exactement un élément, de façon évidente ; une
  phrase courte est permise. Il sera refait pour la v1.0 (une règle par étape, puis les premières déductions).
- **Les croix automatiques sont vécues comme un « mode triche ».** Les scores faits avec et sans elles ne se
  mélangent jamais (records et médailles à part, marqués 🪄). Certains chemins de progression peuvent les
  accepter, d'autres seulement les parties sans elles.
- **Pour le rogue-like** : utiliser ces deux façons de jouer pour des « événements » différents.
