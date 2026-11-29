# Recherche et idées : le puzzle de régions (chercheur Claude)

Ce document suit le brief `brief.md`. Il a deux parties : une **synthèse de recherche** (ce qui rend les jeux
du genre et les grands puzzles durables), puis les **huit familles d'idées** demandées. Chaque idée donne :
ce que c'est, pourquoi c'est du bon game design (avec sa source), comment elle s'insère dans les décisions
déjà prises, un coût (S, M, L) et un risque.

**Méthode.**

- Recherche en ligne : avis de joueurs sur plusieurs applis du genre, guides de résolution, entretiens et
  articles de designers, documentation technique de macroquad.
- Sources marquées **[lu]** : j'ai lu la page elle-même. Sources marquées **[résumé]** : je n'en ai qu'un
  résumé de recherche. Les secondes sont formulées avec prudence et sans citation.
- Avis de joueurs : ce sont des **petits échantillons**, sur des applis différentes (la taille est donnée
  à chaque fois). Ils indiquent des tendances, pas des statistiques.
- Variantes de règles d'Expert : je les ai **testées par force brute** (petits scripts Python jetables).
  J'ai compté les placements valides de 5×5 à 11×11, puis essayé un générateur naïf de régions jusqu'à
  obtenir une solution unique. Les résultats sont au chapitre 6.

**Légende des coûts.**

- **S** : quelques jours.
- **M** : une à deux semaines.
- **L** : plus, ou dépendance technique incertaine.

Les coûts sont estimés pour un développeur seul en Rust + macroquad.

---

## 0. Synthèse de recherche : ce qui rend ces jeux durables

### 0.1 Ce que disent les joueurs du genre

| Source (taille de l'échantillon) | Ce qu'ils aiment | Ce qui les lasse ou les fait partir |
|---|---|---|
| Appli « Queens » générique, 20 avis lus sur un agrégateur [lu](https://justuseapp.com/en/app/6737204850/queens-logic-board-puzzle/reviews) | Le cœur du jeu, la variété des tailles (8×8, 9×9) | Publicités, **perte de progression après une mise à jour**, indices qui ne disent pas « pourquoi », grilles qui semblent demander de deviner, sensation de « roue de hamster » |
| *Star Battle Go* (Krazydad), synthèse d'avis [lu](https://game-solver.com/star-battle-go-logic-puzzles/) | Interface épurée, croix automatiques autour d'une étoile, tutoriel | **Trou entre Facile et Difficile** (demande d'un niveau intermédiaire), soupçon de devinette, lignes de grille et bords de région **trop semblables**, Annuler **trop près** de la grille. Demandes : indices qui expliquent, chrono et stats **masquables**, glisser pour marquer plusieurs cases, apprendre les techniques avancées |
| *Queen Rules*, synthèse d'avis [lu](https://game-solver.com/queen-rules/) | Beauté, sons apaisants, pas de pub, pas de chrono imposé | Répétitif : « le monde 2 aussi facile que le monde 1 » ; musique impossible à couper sans couper les effets |
| Appli à loutres, 10 avis visibles sur 266 [lu](https://mwm.ai/apps/pawdoku-logic-puzzle/6782894084) | Indices qui expliquent le raisonnement | Pubs ; un joueur daltonien parti pour une appli **à motifs activables** ; **une barre de progression qui révélait l'ordre de la solution** |
| Fil Hacker News sur Queens [lu](https://hn.svelte.dev/item/44275900) | Le 2★ Star Battle comme étape suivante pour qui trouve Queens trop simple | Queens vu comme une version « en moins de deux minutes » ; les grilles dures ont souvent un **goulot** (un seul endroit où l'information se trouve) |

Ce qui ressort : les joueurs partent à cause de l'**injustice** (devinette, perte de données, fuite de la
solution), de la **monotonie** (même difficulté sous des tailles différentes) et du **bruit** (pubs, sons non
réglables). Ils restent pour la **clarté**, les **indices qui enseignent** et une **difficulté qui monte
vraiment**. Notre jeu n'a ni pub ni monétisation : il reste à gagner sur la justice, la clarté et la courbe.

### 0.2 Douze principes qui rendent un puzzle durable

1. **Le plaisir vient d'apprendre, la lassitude de ne plus rien apprendre.**
   - Raph Koster définit le fun comme la maîtrise mentale d'un problème, et l'ennui comme l'absence de
     choses nouvelles à apprendre ([Theory of Fun, 10 ans après](https://www.raphkoster.com/wp-content/uploads/2026/07/Theory-of-Fun-10-Years-Later.pdf), [résumé]).
   - Conséquence : la campagne doit introduire des **techniques**, pas seulement des tailles. C'est
     exactement le reproche fait à *Queen Rules*.
2. **Le jeu a le devoir d'enseigner.**
   - Zach Gage estime qu'un jeu est responsable de faire progresser ses joueurs
     ([Six Colors](https://sixcolors.com/post/2024/08/interview-game-developer-zach-gage-on-pile-up-poker-and-resisting-dark-patterns/), [lu]).
   - Il ne veut pas d'un indice qui donne la réponse ([hey.gg](https://hey.gg/blog/zachgage), [lu]).
   - Dans *Good Sudoku*, le solveur repart **de ce que le joueur a déjà noté**. L'indice montre la prochaine
     étape logique **et nomme la stratégie** ; à force de voir une technique, on l'apprend
     ([Medium](https://medium.com/from-the-aether/good-sudoku-is-a-roguelike-11dcc2e92baa), [lu]).
   - Si le joueur est dans une impasse, le jeu le dit et peut revenir au dernier état encore soluble
     ([MacStories](https://www.macstories.net/reviews/game-day-good-sudoku/), [lu]).
3. **Retirer la corvée, garder la pensée.**
   - Pour Gage, tout ce qu'on enlève de l'assiette du joueur l'aide à mieux penser ([hey.gg](https://hey.gg/blog/zachgage), [lu]).
   - Les notes automatiques de *Good Sudoku* suppriment la comptabilité pour laisser la logique
     ([Vice](https://www.vice.com/en/article/good-sudoku-is-making-me-good-at-sudoku), [lu]).
   - Chez nous, c'est le rôle des croix automatiques et du glisser.
4. **La difficulté est un rythme, pas une rampe.**
   - Le postmortem de *Puzzledorf* montre qu'une courbe qui monte sans cesse fait croire au joueur qu'il
     régresse. Une grille facile après une dure lui fait sentir qu'il a progressé ([ModDB](https://www.moddb.com/tutorials/reflections-on-difficulty-pacing-in-puzzledorf), [lu]).
   - Les courbes peuvent s'emboîter à plusieurs échelles ([Game Developer](https://www.gamedeveloper.com/design/doing-difficulty-right-fractal-curves), [lu]).
5. **Logique pure et solution unique : c'est le contrat de confiance.**
   - Le soupçon de devinette revient dans plusieurs avis.
   - Pour Grandmaster Puzzles, les Star Battle doivent avoir une solution unique atteignable par la seule
     logique ([GMPuzzles](https://www.gmpuzzles.com/blog/?p=350), [lu]).
6. **La rareté crée le rituel, et le rituel crée la conversation.**
   - Wordle demandait « trois minutes par jour ».
   - La même grille pour tous fait naître la discussion.
   - La grille d'emojis raconte la partie sans rien dévoiler, et Wardle a refusé d'y mettre un lien
     ([Game Developer](https://www.gamedeveloper.com/marketing/josh-wardle-reflects-on-the-the-unconventional-road-to-wordle-s-success), [lu]).
   - Gage trouve qu'un jeu devient plus intéressant quand on le contraint ([Six Colors](https://sixcolors.com/post/2024/08/interview-game-developer-zach-gage-on-pile-up-poker-and-resisting-dark-patterns/), [lu]).
7. **Les séries sont à double tranchant.**
   - Une série motive tant qu'elle tient. Une fois cassée, elle démotive fortement.
   - Gage invite à chercher le plaisir d'une belle série sans la frustration de briser quelque chose de
     parfait ([Axios](https://www.axios.com/snapping-wordle-streak-e1eeb55d-e268-4e81-81a0-a8e36726276b.html), [lu]).
8. **Mieux vaut des récompenses qui informent que des récompenses qui contrôlent.**
   - La recherche sur l'« effet de surjustification » est discutée. Elle suggère qu'un retour inattendu
     qui renseigne sur la compétence soutient la motivation. Des récompenses attendues et conditionnelles
     peuvent au contraire l'éroder ([Wikipédia](https://en.wikipedia.org/wiki/Overjustification_effect), [résumé]).
   - Conséquence : des déblocages qui **célèbrent une maîtrise** plutôt qu'une monnaie à accumuler.
9. **On collectionne ce qui est difficile à obtenir et ce qui a une histoire.**
   - Jamie Madigan s'appuie sur des travaux sur la collection numérique. Il en tire deux ressorts :
     - la **difficulté d'obtention**, par le temps, le talent ou le social ;
     - l'**authenticité** : la « patine » d'un objet qui garde son histoire, et les métadonnées montrant
       où et quand on l'a eu ([Psychology of Games](https://www.psychologyofgames.com/2019/12/why-do-people-collect-virtual-items/), [lu]).
10. **Changer d'habillage renouvelle sans changer les règles.**
    - Pour un critique, le grand truc de *Lumines* contre l'ennui, c'est le changement de « skin ». Le
      jeu change à peine ; fond, blocs, effets et musique changent ([GamesBeat](https://gamesbeat.com/lumines-remastered-review-a-classic-puzzler-rough-around-the-edges/), [lu]).
    - C'est exactement notre système d'univers.
    - *Monument Valley* visait un écran qui soit une œuvre en soi ([GDC Vault](https://gdcvault.com/play/1020878/Designing-Monument-Valley-Less-Game), [résumé]).
11. **Le son peut être de l'information.**
    - Dans *Mini Metro*, la musique est générée par les événements du jeu. La boucle de jeu sert de
      séquenceur. Le son traduit l'état du réseau, avec des plafonds pour éviter la saturation
      ([Designing Sound](https://designingsound.org/2016/02/18/the-programmed-music-of-mini-metro-interview-with-rich-vreeland-disasterpeace), [lu]).
    - *Peggle Blast* a synthétisé la plupart de ses effets pour tenir dans 5 Mo. Monter la hauteur du même
      son au fil d'une série crée de l'excitation sans nouvel asset ([Audiogang](https://www.audiogang.org/realtime-synthesis-for-sound-creation-in-peggle-blast/), [lu]).
12. **Clarté et accessibilité d'abord, « juice » ensuite.**
    - Retours abondants (particules, sons, petites animations), oui. Mais tout « juice » n'est pas bon
      ([Juice it or lose it, GDC](https://gdcvault.com/play/1016487/), [résumé]).
    - La couleur doit toujours être doublée d'un motif, comme l'a fait le jeu *Tint* ([résumé](https://assistivetechnologyblog.com/puzzle-game-tint-combines-colors-and-patterns-for-color-blind-players)).
    - Sur Android, une cible tactile devrait faire 48 dp ([Google](https://support.google.com/accessibility/android/answer/7101858), [résumé]). Une 11×11 en portrait n'y arrive pas : il faudra compenser (§8).

### 0.3 Trois leçons pour les modes rapides

- **Puzzle Storm (Lichess)** [lu](https://lichess.org/page/storm).
  - Le chrono part de 3 minutes.
  - Chaque bon coup remplit une barre de combo qui **rajoute des secondes**.
  - Une erreur **vide la barre et coûte 10 s**.
  - Les puzzles durcissent au fil de la course.
- **Puzzle Rush (Chess.com)** [résumé](https://www.chess.com/news/view/puzzle-rush-chess-coms-new-addictive-feature) :
  3 ou 5 minutes, trois erreurs et c'est fini, difficulté croissante. Le mode plaît aussi bien aux débutants
  qu'aux grands maîtres.
- **Temps imposés** [résumé](https://altego.itch.io/hono/devlog/452494/important-update-informations-adding-medals-and-change-time-limits).
  - Un picross indépendant fixe le bronze à la limite, l'argent à la moitié, l'or au quart.
  - Ailleurs, des joueurs disent que des temps trop stricts, ratés de quelques secondes, finissent par
    frustrer.
  - Le chrono doit donc rester **optionnel hors du mode Chrono**. Ça tombe bien : c'est déjà décidé.

### 0.4 Ce que fait le solveur humain (base de la courbe)

Un solveur de Queens « sans retour arrière » décrit une échelle de règles qui sert de squelette à notre
classement ([règles](https://mspiegel.github.io/queens-without-backtracking/QUEENS.html),
[heuristiques](https://mspiegel.github.io/queens-without-backtracking/HEURISTICS.html), [lu]).

1. Le halo d'une pièce posée : sa ligne, sa colonne, sa région et ses 8 voisines.
2. La dernière case libre d'une région, d'une ligne ou d'une colonne.
3. La région confinée dans une ligne (et l'inverse).
4. Les formes de régions : toute case touchée par **toutes** les positions possibles d'une région est
   exclue (domino, L, T…).
5. N régions dans N lignes : le principe des tiroirs.
6. La contradiction courte : « si je pose ici, une région n'a plus de place ».

Seule la règle 1 est automatisée par LinkedIn. Les techniques nommées par Krazydad (blocs 2×2, grappes,
« colocataires »…) concernent surtout les **2★** ([Krazydad](https://krazydad.com/twonottouch/adv_tutorial), [lu]).
Elles serviront donc pour Expert.

---

## 1. Nom du jeu : cinq propositions

Critères :

- deux ou trois syllabes ouvertes ;
- des consonnes stables d'une langue à l'autre (pas de « j », « ch », « u » ambigu, « th », « z ») ;
- un « c » toujours dur, que l'irlandais lit toujours « k » ;
- un sens lié à la **règle** (une seule, bord, ne pas toucher, chacun chez soi), jamais à un univers.

Collisions : vérifiées par une recherche dédiée par nom (App Store et web, mode standard). Ce n'est pas une
recherche de marque.

Sens et prononciations : ils viennent de ma connaissance des langues, sans source vérifiée. Ils sont **à
faire confirmer par un locuteur** de chaque langue, surtout pour l'irlandais.

### 1.1 Orla ★ ma recommandation

- **Sens.**
  - En castillan et en valencien, *orla* est une **bordure** ornementale.
  - En italien, *orlo* est l'ourlet, le bord.
  - En français, l'*orle* est une bordure en héraldique.
  - En anglais et en irlandais, **Orla** (*Orlaith*) est un prénom irlandais courant, « princesse d'or ».
  - Le jeu, c'est des régions et leurs bords.
- **Sonorité.** OR-la, deux syllabes, aucune lettre piège dans les six langues. Chaleureux, court, facile à
  dire à table.
- **Risque.**
  - Aucun jeu nommé « Orla » trouvé.
  - Un jeu de puzzle iOS indépendant s'appelle **« Orlu »** : très proche à l'écrit.
  - Orla Kiely est une marque de mode connue pour ses motifs : association, pas conflit.
  - Pour un jeu personnel, risque faible.

### 1.2 Noli

- **Sens.**
  - Du latin *noli me tangere*, « ne me touche pas » : la règle de non-contact en deux syllabes.
  - Le motif est connu dans toute la peinture européenne.
  - C'est aussi le nom savant de la balsamine « ne-me-touchez-pas » (*Impatiens noli-tangere*), dont les
    fruits éclatent au toucher. Joli clin d'œil pour une animation.
- **Sonorité.** NO-li, identique partout.
- **Risque.**
  - Proche phonétiquement de **Nikoli**, l'éditeur japonais emblématique des puzzles logiques. Un connaisseur
    peut y voir un écho.
  - Noli est aussi une ville de Ligurie.
  - Légère connotation religieuse.
  - Aucun jeu « Noli » trouvé.

### 1.3 Una

- **Sens.**
  - « Une » en italien, castillan et valencien (et presque en français).
  - **Úna** est un prénom irlandais classique.
  - Le nom dit la règle (une par ligne, colonne, région) et la promesse (une seule solution).
- **Sonorité.** OU-na (« u-na » en français), impossible à rater.
- **Risque.**
  - Mot ultra-courant, donc introuvable dans une recherche. Sans importance pour un jeu familial.
  - Aucun jeu de logique « Una » trouvé.

### 1.4 Ermita

- **Sens.**
  - L'ermite : chacun seul dans son territoire, sans voisin.
  - En valencien et en castillan, l'*ermita* est la petite chapelle isolée du paysage.
  - En italien *eremita*, en français *ermite*, en anglais *hermit*.
- **Sonorité.** er-MI-ta, trois syllabes ouvertes.
- **Risque.**
  - Un jeu de logique iOS s'appelle **ERMO** (colonnes de couleurs) : ressemblance réelle.
  - Connotation religieuse et un peu mélancolique (la solitude).
  - En irlandais, aucun sens : prononçable mais opaque.

### 1.5 Comarca

- **Sens.**
  - En valencien et en castillan, la *comarca* est la **région**, l'unité de territoire. C'est le cœur du
    jeu.
  - Pas de sens en français, anglais ou irlandais. Pas d'usage courant en italien.
- **Sonorité.** co-MAR-ca, avec des « c » durs que les six langues lisent pareil.
- **Risque.**
  - Dans les traductions espagnoles de Tolkien, *La Comarca* est la Comté : association agréable mais
    connue.
  - Ton un peu administratif.
  - Évoque la campagne, donc légèrement un univers.
  - Aucun jeu trouvé.

**Écartés.**

- *Isola* : un jeu de plateau du même nom existe.
- *Tesela* et *Tessel* : plusieurs applis de puzzle à tuiles portent ces noms ou *Tessera*.
- Tout ce qui évoque reines, couronnes, étoiles, chats ou loutres : trop proche des jeux existants.

---

## 2. Univers : huit habillages

### 2.0 Principes communs à tous les univers

- **Une raison physique de ne pas se toucher.**
  - Chaque univers donne une raison **visible** à la règle de non-contact : piquants, boucliers,
    tentacules, flammes…
  - Le tutoriel muet (§7) s'appuie dessus : quand deux pièces se touchent, l'univers montre pourquoi c'est
    impossible.
  - Pourquoi c'est bon : une règle qu'on peut **voir** n'a pas besoin d'être lue. *The Witness* enseigne ses
    règles sans un mot, par les puzzles eux-mêmes ([Engadget](https://www.engadget.com/2014/06/12/the-witness-and-the-joy-of-intuition/), [résumé]).
- **Le motif de région fait partie du décor.**
  - Chaque univers a **ses** motifs de région : mousse, trèfle, sable ratissé, carreaux… Ce n'est pas un
    calque posé dessus.
  - Ils servent de double codage pour les daltoniens.
  - Un mode « motifs forts » commun reste disponible pour l'accessibilité maximale.
- **Huit couleurs de région distinctes au maximum par univers, plus des motifs.**
  - Une 11×11 compte 11 régions. Les trois dernières régions réutilisent une teinte avec un motif très
    différent.
  - Les bords de région sont **épais et sombres**, les lignes de grille **fines et claires**. Un avis de
    *Star Battle Go* reprochait justement leur ressemblance.
- **Un « timbre » par univers.**
  - Chaque univers a une petite banque de notes **pré-synthétisées au chargement** : les sons de pose, de
    croix et de victoire.
  - macroquad ne joue un son qu'avec deux réglages, `looped` et `volume`, sans hauteur variable
    ([docs.rs](https://docs.rs/macroquad/latest/macroquad/audio/struct.PlaySoundParams.html), [lu]).
  - Toute note qui « monte » passe donc par une banque : 15 notes (3 octaves pentatoniques) × 2 ou
    3 timbres. Une demi-seconde à 22 kHz fait environ 22 Ko par note. Total : moins de 1 Mo en mémoire par
    univers, généré en une fraction de seconde.
  - On encode un en-tête WAV en mémoire et on passe le tout à `load_sound_from_bytes`. La fonction détecte
    le format automatiquement : le support du WAV est **à vérifier** sur Android et en WebAssembly.
- **Dessin par le code.**
  - macroquad fournit cercles, polygones, triangles et lignes.
  - Les maillages (`Mesh`) acceptent des couleurs par sommet : dégradés gratuits.
  - Les cibles de rendu et les matériaux GLSL ES (WebGL 1) permettent lueurs et ombres douces.
  - Les particules se font par un petit système maison.
  - Chaque univers a une **taille** : S (formes simples), M (personnage animé, motifs procéduraux), L (effets
    de lumière coûteux, animation riche).

### 2.1 Hérissons : « Le Pré »

- **Pièces.**
  - Un hérisson vu de dessus, roulé en boule quand il est posé, qui se déroule doucement.
  - La croix est une feuille morte.
- **Régions.**
  - Parcelles d'un pré : mousse (points), trèfle (petits trèfles), gravier (cailloux), feuilles (traits
    obliques), herbe haute (traits verticaux), terre (hachures)…
- **Pourquoi pas de contact.**
  - Les piquants. Si on pose un hérisson contre un autre, les deux se hérissent et sursautent.
  - Le refus a donc une raison drôle et visible.
- **Palette.** Verts tendres, ocre, terre, crème. Lumière d'automne.
- **Sons.**
  - Pose : pincement boisé (algorithme de Karplus-Strong, un bruit court bouclé dans une ligne à retard
    filtrée, presque gratuit en calcul ([Stanford CCRMA](https://ccrma.stanford.edu/~jos/pasp/Karplus_Strong_Algorithm.html), [résumé])).
  - Croix : froissement (bruit filtré).
  - Victoire : petit reniflement (bruit passe-bande très bref).
- **Victoire.** Tous se déroulent en vague, reniflent, et des lucioles montent du pré.
- **Variantes à débloquer.**
  - Hérisson bébé, hérisson albinos, hérisson à pomme (une pomme piquée sur le dos), bonnet d'hiver.
  - Le **porc-épic** sert de pièce de la variante Expert « Piquants longs » (§6).
- **Dessin.** **M** : ellipse + éventail de triangles + museau ; roulé/déroulé par interpolation d'échelle ;
  textures de pré en petits motifs répétés.
- **Pourquoi c'est bon.**
  - Le propriétaire l'aime.
  - La règle s'y explique toute seule : c'est l'univers idéal du tutoriel.
- **Insertion.** Univers de départ et du tutoriel muet.
- **Risque.** Lisibilité si les piquants débordent de la case : garder le corps bien dans 70 % de la case.

### 2.2 Formes : « Atelier » (le géométrique)

- **Pièces.**
  - Disques pleins.
  - Variantes : carré, losange, anneau, hexagone, goutte.
  - Pas d'étoile, pour garder nos distances avec *Star Battle*.
- **Régions.** Aplats francs, chacun avec un motif graphique : rayures, points, quadrillage, chevrons,
  vagues, damier.
- **Pourquoi pas de contact.**
  - Les formes se **repoussent** comme des aimants de même pôle.
  - Si on en pose une trop près, un champ de lignes se tord un instant.
- **Palette.** Primaires adoucies sur papier crème. Version sombre encre et néon.
- **Sons.**
  - Sinus purs, une **note par ligne** dans une gamme pentatonique : résoudre fait une mélodie (voir §8).
  - Croix : clic très court.
- **Victoire.** Les formes rebondissent en cascade et jouent un accord ; les aplats glissent en arrière-plan.
- **Variantes à débloquer.** Les cinq formes, des bichromies (deux couleurs par pièce), un trait « fait main ».
- **Dessin.** **S**.
- **Pourquoi c'est bon.**
  - La lisibilité maximale est un service rendu à la joueuse rapide.
  - Le Chrono et Lucifer ont besoin d'un univers « neutre ».
- **Insertion.** Univers de départ n° 2, conseillé par défaut en Chrono et en Lucifer.
- **Risque.** Froid pour le débutant : c'est pourquoi on démarre avec les hérissons.

### 2.3 Vaisseaux : « Flotte »

- **Pièces.**
  - Petits vaisseaux vus de dessus, réacteur allumé.
  - Un **bouclier** ovale s'affiche à la pose.
- **Régions.** Secteurs d'une nébuleuse : dégradés, avec des densités de points lumineux et des motifs de
  poussière différents.
- **Pourquoi pas de contact.** Deux boucliers qui se touchent crépitent et se repoussent.
- **Palette.** Bleu nuit, magenta, cyan, orange des réacteurs.
- **Sons.**
  - Pose : bip en synthèse FM.
  - Croix : « ping » de radar.
  - Victoire : souffle de réacteur (bruit filtré balayé).
- **Victoire.** Chaque vaisseau allume ses réacteurs et saute dans l'hyperespace. Les traînées laissées
  tracent une figure.
- **Variantes à débloquer.** Soucoupe, fusée, sonde, cargo ; couleurs de réacteur ; traînées.
- **Dessin.** **M** : formes polygonales, lueur additive simple.
- **Pourquoi c'est bon.**
  - Idée du propriétaire.
  - Contraste fort avec le pré, donc vraie sensation de « nouveau monde ».
  - Le thème de l'espace qui « boucle » sert la variante **Monde rond** (§6) : on sort d'un côté, on rentre
    de l'autre.
- **Insertion.** Premier univers débloqué.
- **Risque.** Les fonds très sombres fatiguent les yeux. Garder un contraste fort entre régions malgré la nuit.

### 2.4 Jardin de pierres : « Sable »

- **Pièces.** Des galets.
- **Régions.**
  - Du sable ratissé, chaque région avec un **ratissage différent** : lignes droites, vagues, damier,
    spirales.
  - Le motif **est** l'identité de la région : l'univers est nativement lisible par les daltoniens.
- **Pourquoi pas de contact.**
  - Chaque galet est entouré de ses cercles ratissés.
  - Deux galets voisins mêleraient leurs ondes. Le refus brouille le sable un instant.
- **Palette.** Sable, gris doux, mousse, un seul accent rouge (une feuille d'érable).
- **Sons.**
  - Pose : bloc de bois.
  - Croix : grattement de râteau.
  - Victoire : carillon en synthèse FM type cloche.
  - Ambiance : vent doux.
- **Victoire.** Les cercles autour de chaque galet s'élargissent et le sable se re-ratisse en une seule
  grande figure. Une feuille tombe.
- **Variantes à débloquer.** Galet moussu, pierre fendue, galet noir, petite lanterne de pierre.
- **Dessin.** **M** : arcs concentriques limités aux cases de la région ; un shader simple est possible.
- **Pourquoi c'est bon.** Calme, original, et le motif double la couleur de façon élégante (principe 12).
- **Insertion.** Déblocage « étoiles » n° 2.
- **Risque.** Les ratissages fins se lisent mal sur petit écran : prévoir des motifs larges à partir de 10×10.

### 2.5 Azulejos : « Faïence »

- **Pièces.** Des médaillons émaillés (rosaces géométriques procédurales).
- **Régions.**
  - Panneaux de carreaux aux motifs géométriques différents : bleu cobalt, vert cuivre, jaune, manganèse.
  - Inspiré de la tradition méditerranéenne de la céramique (faïence valencienne, majolique italienne),
    sans copier de motif existant.
- **Pourquoi pas de contact.**
  - Un médaillon est une pièce maîtresse qui veut son cadre de carreaux simples.
  - Deux médaillons voisins « cassent » le dessin : le refus fait apparaître une fêlure.
- **Palette.** Blanc d'étain, bleu cobalt, jaune, vert.
- **Sons.**
  - Pose : tintement de céramique (FM aigu, chute rapide).
  - Croix : « tac » d'argile.
- **Victoire.**
  - Les carreaux se retournent en vague et révèlent une grande rosace.
  - La rosace est générée à partir des positions de la solution : chaque grille a **sa** rosace.
- **Variantes à débloquer.** Rosaces à 4, 6 ou 8 branches ; glaçures ; carreaux de bordure.
- **Dessin.** **M** : les motifs géométriques procéduraux sont le terrain idéal du dessin par le code.
- **Pourquoi c'est bon.**
  - Un clin d'œil culturel qui parle aux langues du jeu.
  - La rosace propre à chaque grille donne de l'authenticité (principe 9).
- **Insertion.** Déblocage par le **Carnet de déductions** (§3).
- **Risque.** Les motifs riches gênent la lecture des pièces. Désaturer les carreaux, garder des médaillons
  très contrastés.

### 2.6 Abysses : « Méduses »

- **Pièces.** Des méduses bioluminescentes qui pulsent.
- **Régions.** Couches d'eau et récifs : teintes de bleu, de vert et de rose, avec des motifs de bulles,
  d'algues, de rides et de sable.
- **Pourquoi pas de contact.**
  - Les tentacules piquent : même logique que les piquants, comprise sans un mot.
  - Le refus fait se contracter les deux méduses.
- **Palette.** Bleu profond, turquoise, rose néon.
- **Sons.**
  - Pose : bulle (sinus à glissando montant, pré-synthétisé).
  - Ambiance : nappe grave filtrée.
- **Victoire.** Les méduses pulsent à l'unisson et montent vers la surface dans une pluie de plancton.
- **Variantes à débloquer.** Méduse-lune, méduse à longs filaments, nautile, poisson-lanterne.
- **Dessin.** **M** : demi-ellipse + tentacules en sinusoïdes animées + lueur additive.
- **Pourquoi c'est bon.**
  - L'animation lente apaise.
  - C'est une **récompense du Chrono** (avec une seconde clé, §3) : un monde calme gagné dans le mode le
    plus nerveux, joli contrepoint.
- **Insertion.** Récompense du palier 6 du Chrono, ou de 250 étoiles.
- **Risque.** Les pulsations permanentes peuvent distraire : bouton « animations réduites ».

### 2.7 Lanternes : « Fête de nuit »

- **Pièces.** Lanternes de papier flottant sur un lac.
- **Régions.** Bassins séparés par des roseaux, avec des motifs de reflets, nénuphars, roseaux et rides.
- **Pourquoi pas de contact.** Deux lanternes qui se touchent, et le papier prendrait feu : le refus fait
  vaciller les deux flammes.
- **Palette.** Nuit indigo, ors, orangés.
- **Sons.**
  - Pose : petite cloche.
  - Croix : clapotis.
  - Victoire : gong lointain.
- **Victoire.** Toutes les lanternes s'envolent ; le ciel pâlit.
- **Variantes à débloquer.** Lanternes rondes ou cubiques, papiers de couleur, lucioles.
- **Dessin.** **M à L** : les halos lumineux demandent une cible de rendu et un flou, à surveiller sur les
  téléphones modestes en WebAssembly.
- **Pourquoi c'est bon.** C'est l'univers de la **lumière**, en écho à Lucifer, le « porteur de lumière »
  (§6). Il récompense l'Expert.
- **Insertion.** Récompense du premier chapitre Expert, ou d'une grille Lucifer, ou de 500 étoiles.
- **Risque.** Le coût GPU : prévoir une version sans flou (halo en dégradé radial).

### 2.8 Boîte à musique : « Mécanique »

- **Pièces.** Les picots d'un cylindre de boîte à musique.
- **Régions.** Bandes de couleur d'une partition perforée, avec des motifs de portées, pointillés et tirets.
- **Pourquoi pas de contact.**
  - Deux picots voisins accrocheraient la même lame du peigne.
  - Le refus fait un petit « clonk » désaccordé.
- **Palette.** Laiton, bois de rose, ivoire.
- **Sons.**
  - Timbre de boîte à musique : sinus avec harmoniques légèrement inharmoniques, attaque nette.
  - Chaque **ligne** est une note de la gamme, chaque **colonne** un temps.
- **Victoire.**
  - La manivelle tourne et la grille **joue sa propre mélodie**.
  - Une pièce par colonne donne une note par temps.
  - Une pièce par ligne : chaque note n'est jouée qu'une fois.
  - L'absence de contact interdit deux notes voisines sur deux temps qui se suivent. Chaque solution est
    donc un air « à sauts », unique.
- **Variantes à débloquer.** Cylindre doré, petite danseuse, perforations en cœur.
- **Dessin.** **S à M** : visuel simple, le travail est dans le son.
- **Pourquoi c'est bon.**
  - Il transforme la solution en objet sonore partagé : la famille entend la même « mélodie du jour ».
  - C'est la sonification à la *Mini Metro* (principe 11).
  - L'idée sert aussi de victoire universelle (§8).
- **Insertion.** Récompense des **défis du jour** : 7 jours joués, pas forcément d'affilée.
- **Risque.** Des mélodies peu musicales sur certaines grilles. Choisir des gammes pentatoniques : aucune
  note ne « frotte » jamais.

### 2.9 Les trois premiers et l'ordre de déblocage

Chaque déblocage a **deux clés**, voir §3.2. La première convient à tout le monde, la seconde va plus vite
pour la joueuse experte.

| Ordre | Univers | Clé « pour tous » | Clé « experte » | Pourquoi à cette place |
|---|---|---|---|---|
| 1 | **Hérissons** | dès le début | — | tutoriel, chaleur, idée du propriétaire |
| 2 | **Formes** | dès le début | — | lisibilité maximale pour la joueuse rapide |
| 3 | **Vaisseaux** | 20 étoiles (première soirée) | réussir l'Épreuve d'entrée (§3.3) | un premier cadeau très tôt ; idée du propriétaire |
| 4 | Jardin de pierres | 60 étoiles | 10 médailles d'or | calme, récompense de la régularité |
| 5 | Boîte à musique | 7 défis du jour joués | (même clé) | la clé est la même pour tous : le jour égalise |
| 6 | Azulejos | 8 cartes du Carnet de déductions | finir le chapitre 3 de Difficile | récompense d'avoir appris |
| 7 | Abysses | 250 étoiles | palier 6 du Chrono | contrepoint calme au mode nerveux |
| 8 | Lanternes | 500 étoiles | 1er chapitre Expert ou 1 grille Lucifer | lumière, écho de Lucifer |

**Pourquoi deux univers au départ.**

- Les hérissons donnent la chaleur et l'explication de la règle.
- Les formes donnent la lisibilité.
- Le troisième arrive **dans la première heure** : la promesse « ça se débloque en jouant » est tenue vite.
- Les suivants s'espacent, de quelques jours à quelques semaines.

---

## 3. Progression et déblocages

**Principe directeur.**

- Pas de monnaie à dépenser ni de boutique : on débloque en **franchissant des seuils**.
- Une monnaie fait naître des comptes, des regrets et l'impression d'un jeu « free-to-play ».
- Un seuil **informe** : « tu as fait 60 étoiles ». C'est le type de récompense qui soutient la motivation
  (principe 8).

### 3.1 Le Sentier

- **Quoi.**
  - Un écran unique : un chemin dessiné, jalonné de **bornes**.
  - Chaque borne est un déblocage : univers, variante de pièce, palette, effet de victoire.
  - Le chemin avance avec le total d'étoiles, toutes difficultés confondues.
  - La prochaine borne est toujours visible, avec sa silhouette et le nombre d'étoiles restant.
- **Pourquoi c'est bon.**
  - Un but proche et visible.
  - Pas de dépense, donc pas d'arbitrage stressant.
  - L'étoile, qui récompense trois choses différentes (finir, sans erreur, sous le temps), mesure la
    progression sans imposer un style de jeu.
- **Insertion.** Utilise les trois étoiles déjà décidées, communes à Facile, Moyen, Difficile et Expert.
- **Coût.** S.
- **Risque.** Lassitude si les bornes sont trop serrées. Une borne toutes les 15 à 40 étoiles, puis tous les
  60 à 100 étoiles après la 10e.

### 3.2 Deux clés par serrure

- **Quoi.**
  - Chaque gros déblocage (univers, Expert, Lucifer) s'ouvre par **l'une ou l'autre** de deux conditions.
  - Une clé « régularité » (étoiles, jours joués) que tout le monde atteint.
  - Une clé « maîtrise » (médailles d'or, paliers du Chrono, Lucifer) que la joueuse rapide atteint vite.
  - Exemple : Abysses s'ouvre à 250 étoiles **ou** au palier 6 du Chrono.
- **Pourquoi c'est bon.**
  - Personne n'est enfermé dehors : le développeur débutant arrive à tout par la régularité.
  - L'experte n'a pas à « moudre » des grilles faciles.
  - Pour Madigan, la difficulté d'obtention passe par le temps, le talent ou le social ([Psychology of Games](https://www.psychologyofgames.com/2019/12/why-do-people-collect-virtual-items/), [lu]). Offrir **deux** de ces voies sert deux profils.
- **Insertion.** S'applique au tableau du §2.9 et au déblocage d'Expert et de Lucifer.
- **Coût.** S.
- **Risque.** Une condition « maîtrise » trop facile : régler avec les temps réels de la famille.

### 3.3 Épreuve d'entrée

- **Quoi.**
  - Au premier lancement, après le tutoriel (qu'on peut passer), un bouton discret avec une icône de flèche
    qui saute des marches.
  - Il propose **une grille Difficile 9×9** à résoudre sans erreur et sans indice.
  - Réussie, elle débloque tout de suite Expert et l'univers Vaisseaux, et acquiert les trois premiers
    paliers du Chrono (donc la Course, §4.2).
  - Une seconde épreuve, plus tard, ouvre la « Porte de Lucifer » (§6).
- **Pourquoi c'est bon.**
  - On respecte la compétence acquise ailleurs.
  - La joueuse qui joue déjà beaucoup au genre ne doit pas traverser Facile pour atteindre son plafond.
  - L'échec ne coûte rien : on peut retenter quand on veut.
- **Insertion.**
  - Expert est « à débloquer » : l'épreuve est la seconde clé (§3.2).
  - Les campagnes Facile, Moyen et Difficile restent ouvertes dès le début, comme décidé.
- **Coût.** S, la grille est un niveau comme un autre.
- **Risque.** L'experte saute aussi le Carnet de déductions : il se remplit tout seul quand elle résout des
  grilles qui demandent ces techniques (§3.6).

### 3.4 La Courtepointe

- **Quoi.**
  - Chaque grille résolue devient un **carré de tissu** dans une courtepointe : la miniature de ses régions
    à ses couleurs, avec son motif.
  - Les étoiles y sont brodées, la date notée au dos (en touchant le carré).
  - Une courtepointe par difficulté, et une pour les défis du jour sous forme de calendrier.
  - Toucher un carré permet de **rejouer** la grille pour battre son temps.
- **Pourquoi c'est bon.**
  - C'est la collection « authentique » : chaque carré vient d'une partie réelle, avec son histoire
    (principe 9).
  - Elle grossit à chaque partie, donc chaque partie compte.
  - Elle répond à une demande d'avis : retrouver les grilles déjà résolues et y revenir ([Star Battle Go](https://game-solver.com/star-battle-go-logic-puzzles/), [lu]).
- **Insertion.** Utilise les records par grille et les étoiles déjà décidés ; le motif de région sert de
  double codage.
- **Coût.** M : une miniature de 8×8 cases par grille, défilement, stockage de la date.
- **Risque.** Une courtepointe de 500 carrés devient illisible. Grouper par chapitre, zoom par pincement.

### 3.5 Patine et saisons des pièces

- **Quoi.**
  - Dans chaque univers, les variantes de pièces et les palettes se gagnent **en jouant dans cet univers** :
    10, 30 puis 60 grilles.
  - Le hérisson gagne par exemple une feuille sur le dos, puis une écharpe.
  - Chaque univers a trois « saisons » de palette (automne, hiver, printemps pour le pré).
  - Une petite fiche par pièce indique « 47 grilles, depuis le 3 mars ».
- **Pourquoi c'est bon.**
  - C'est la « patine » d'un objet qui garde son histoire (principe 9).
  - On encourage à **essayer** chaque univers sans le forcer.
- **Insertion.** S'ajoute aux univers interchangeables ; ne touche pas aux règles.
- **Coût.** S par univers : de petites variantes de dessin et un compteur.
- **Risque.** Trop de variantes dilue la valeur. Trois ou quatre par univers au maximum.

### 3.6 Le Carnet de déductions

- **Quoi.**
  - Un carnet de **cartes de techniques** (dernière place, couloir, ombre portée, comptes…, voir §7.1).
  - Chaque carte montre une mini-animation muette de la technique sur une grille de 5×5, avec une phrase
    courte.
  - Une carte s'ouvre la première fois que le joueur la voit dans un indice ou qu'il résout une grille qui
    l'exige.
  - Elle reçoit un tampon **« maîtrisée »** quand il a résolu sans indice trois grilles qui l'exigent.
- **Pourquoi c'est bon.**
  - C'est une collection qui **enseigne**. Gage utilise de petits objectifs qui apprennent en jouant ([hey.gg](https://hey.gg/blog/zachgage), [lu]).
  - *Good Sudoku* rend les stratégies apprenables en les nommant ([Medium](https://medium.com/from-the-aether/good-sudoku-is-a-roguelike-11dcc2e92baa), [lu]).
  - L'experte y trouve un objectif de complétion ; le débutant, un manuel.
- **Insertion.**
  - S'appuie directement sur le solveur qui classe les techniques humaines.
  - Les indices renvoient à la carte.
- **Coût.** M : une dizaine de mini-animations. Texte × 6 langues : environ 12 phrases courtes à traduire.
- **Risque.** Des noms de techniques jargonnants : préférer des noms imagés et des pictogrammes.

### 3.7 La Vitrine

- **Quoi.**
  - L'écran de collection : une étagère de **petits dioramas vivants**, un par univers.
  - Chaque diorama est une grille 4×4 où les pièces jouent leur animation au repos.
  - Les univers verrouillés sont des **silhouettes** dans l'ombre, avec les pictogrammes de leurs deux clés
    et une barre de progression pour chacune.
  - Un tiroir sous chaque diorama montre ses variantes et ses saisons.
  - Quand un univers se débloque, ses pièces « arrivent » sur l'étagère, par une courte cérémonie.
- **Pourquoi c'est bon.**
  - Une silhouette avec une condition claire crée de la curiosité, et un chemin visible pour la satisfaire.
  - Le diorama vivant donne envie : l'univers se **montre**, il ne se décrit pas.
- **Insertion.** Lieu unique pour changer d'univers, déjà décidé.
- **Coût.** M.
- **Risque.** Les silhouettes peuvent sembler frustrantes si les deux clés sont trop lointaines : toujours
  avoir au moins une clé à portée de quelques jours.

### 3.8 Insignes plutôt que titres

- **Quoi.**
  - Des insignes **dessinés et chiffrés, sans mots** : un hérisson doré « 100 », un éclair « palier 12 »,
    une aube « Lucifer 3/12 ».
  - On en choisit un à afficher dans le message partagé.
- **Pourquoi c'est bon.**
  - Un titre en mots coûte six traductions et vieillit mal.
  - Un insigne se lit dans les six langues.
- **Insertion.** S'affiche dans le message du défi du jour (§5) et sur la carte de profil (§3.9).
- **Coût.** S à M : une douzaine d'insignes procéduraux.
- **Risque.** Inflation : douze insignes au maximum, chacun rare.

### 3.9 Carte de profil partageable

- **Quoi.**
  - Un message texte à partager par WhatsApp.
  - Exemple : « Orla · 412 étoiles · 63 or · palier 9 · Lucifer 2/12 », plus l'insigne choisi.
- **Pourquoi c'est bon.**
  - Même mécanique de fierté que le défi du jour, sans serveur.
  - Le texte se lit partout.
- **Insertion.** Réutilise le module de partage du défi du jour.
- **Coût.** S.
- **Risque.** Concurrence malsaine dans la famille : rester factuel, sans classement imposé.

### 3.10 Rythme et équilibre débutant / experte

| Moment | Débutant (le développeur) | Experte rapide |
|---|---|---|
| Première séance | tutoriel muet, 20 étoiles en Facile, Vaisseaux débloqués, 3 cartes du Carnet | Épreuve d'entrée réussie, Expert et Vaisseaux ouverts, premiers paliers du Chrono |
| Première semaine | 60 étoiles, Jardin de pierres ; 7 défis, Boîte à musique | 10 médailles d'or, Jardin ; Boîte à musique (même clé pour tous) ; palier 6, Abysses |
| Premier mois | Moyen bien entamé, 8 cartes, Azulejos | chapitre 1 d'Expert, Lanternes ; Porte de Lucifer |
| Long terme | Difficile, puis l'épreuve d'entrée d'Expert « pour voir » | Lucifer (les Douze), records du Chrono, tampons « maîtrisée » |

**Ce qui récompense chacun.**

- **Le débutant** : étoiles, Carnet, patine des pièces, courtepointe. C'est la récompense de la régularité
  et de l'apprentissage.
- **L'experte** : médailles d'or, paliers, Lucifer, tampons « maîtrisée », insignes rares. C'est la
  récompense de la maîtrise.
- **Les deux** : les jours joués, une clé identique pour tous, qui égalise.

---

## 4. Mode Chrono

Le Chrono est un mode à part : contre la montre, avec des paliers acquis et des récompenses propres. Il
reprend les règles déjà décidées :

- une erreur coûte des secondes ;
- aucun indice ;
- le jeu refuse toute pose fausse.

### 4.1 L'Échelle : douze paliers acquis

- **Quoi.**
  - Le Chrono est une échelle de **12 paliers**.
  - Chaque palier est une **manche** : trois grilles à enchaîner dans un temps total.
  - Réussir une manche acquiert le palier **pour toujours** et ouvre le suivant.
  - On peut rejouer n'importe quel palier acquis pour améliorer sa médaille :
    - bronze : manche réussie ;
    - argent : au moins 25 % du temps restant ;
    - or : au moins 45 % du temps restant.
  - Les grilles sont tirées d'une réserve propre à chaque palier : rejouer ne redonne pas les mêmes.
- **Pourquoi c'est bon.**
  - Un palier acquis ne se perd jamais : la pression reste dans la manche, jamais dans la progression.
  - Les médailles par palier donnent un plafond à l'experte sans bloquer le débutant au bronze.
  - Puzzle Storm durcit ses puzzles au fil de la course ([Lichess](https://lichess.org/page/storm), [lu]), Puzzle Rush aussi ([Chess.com](https://www.chess.com/news/view/puzzle-rush-chess-coms-new-addictive-feature), [résumé]). Ici, le durcissement est **découpé en marches**.
- **Insertion.** C'est la forme concrète des « paliers acquis ». Les médailles de temps existent déjà.
- **Coût.** M : sélection des réserves, écran d'échelle, enchaînement des grilles.
- **Risque.**
  - Des temps mal réglés : ce sont des valeurs de départ, **à calibrer** sur les temps réels de la famille.
  - Le jeu peut enregistrer les temps localement et proposer au développeur un réglage en fin de test.

| Palier | Grilles de la manche | Techniques maximales (§7.1) | Temps total (départ, à calibrer) |
|---|---|---|---|
| 1 | 3 × 5×5 | T1–T2 | 2:30 |
| 2 | 3 × 6×6 | T2 | 2:30 |
| 3 | 3 × 7×7 | T3 | 3:00 |
| 4 | 7×7, 7×7, 8×8 | T3 | 3:00 |
| 5 | 3 × 8×8 | T3 | 3:00 |
| 6 | 3 × 8×8 | T4 | 3:00 |
| 7 | 3 × 9×9 | T4 | 4:00 |
| 8 | 3 × 9×9 | T4 | 3:15 |
| 9 | 3 × 10×10 | T4 | 4:30 |
| 10 | 3 × 10×10 | T5 | 4:30 |
| 11 | 3 × 11×11 | T5 | 6:00 |
| 12 | « Sprint » : 5 × 8×8 | T4 | 3:30 |

### 4.2 La Course (record sans fin)

- **Quoi.**
  - Ouverte au palier 3 : une course sans fin.
  - Le chrono part de **2:00**.
  - Chaque grille résolue rend du temps : +20 s pour une 5×5, et environ 5 s de plus par taille.
  - Les grilles grandissent toutes les trois.
  - Une barre d'**élan** se remplit à chaque pièce bien posée. Pleine, elle donne +5 s et grandit pour la
    suivante.
  - Une erreur **vide la barre** et coûte du temps.
  - Le score est le nombre de grilles ; le record se partage en un toucher.
- **Pourquoi c'est bon.**
  - C'est la boucle de Puzzle Storm : du temps gagné par la justesse, perdu par l'erreur ([Lichess](https://lichess.org/page/storm), [lu]).
  - Le format voisin de Puzzle Rush passe pour plaire aussi bien aux débutants qu'aux très forts ([Chess.com](https://www.chess.com/news/view/puzzle-rush-chess-coms-new-addictive-feature), [résumé]).
  - La progression des grilles est **la même pour tous**, donc les records familiaux sont comparables.
- **Insertion.** Respecte « erreur = secondes perdues ». Les médailles de la manche ne s'y appliquent pas.
- **Coût.** S, une fois l'Échelle faite.
- **Risque.** L'élan pousse à aller vite, donc à deviner : voir 4.3.

### 4.3 Pénalité croissante, contre la devinette

- **Quoi.**
  - Dans une même grille, la 1re erreur coûte 5 s, la 2e 10 s, la 3e 15 s.
  - Chaque erreur vide la barre d'élan.
  - La pénalité revient à 5 s à la grille suivante.
- **Pourquoi c'est bon.**
  - Le jeu refuse les poses fausses : chaque essai donne une information.
  - Avec une pénalité fixe et faible, « essayer les deux cases » coûte en moyenne moins cher que réfléchir.
  - La pénalité croissante et la perte d'élan rendent la devinette perdante. La logique reste la stratégie
    gagnante (principe 5).
- **Insertion.** Précise la règle « une erreur coûte des secondes ».
- **Coût.** S.
- **Risque.** Une sensation de punition : afficher la pénalité en petit, sans son agressif.

### 4.4 Des grilles « fluides » pour le Chrono

- **Quoi.**
  - Les réserves du Chrono sont filtrées par le solveur.
  - Techniques plafonnées par palier (tableau 4.1).
  - **Pas de goulot** : à chaque étape, au moins deux déductions disponibles.
  - Pas de très grande région « vide ».
- **Pourquoi c'est bon.**
  - La vitesse mesure la **fluidité**, pas la découverte : on exerce une maîtrise acquise.
  - Koster sépare ce plaisir de l'apprentissage ([Koster](https://www.raphkoster.com/wp-content/uploads/2026/07/Theory-of-Fun-10-Years-Later.pdf), [résumé]).
  - Un goulot en course chronométrée est vécu comme une injustice.
- **Insertion.** Utilise la mesure de difficulté par type de raisonnement, déjà décidée.
- **Coût.** S : un filtre de plus dans le générateur.
- **Risque.** Des grilles monotones. Varier les formes de régions et les tailles à l'intérieur des manches.

### 4.5 Croix automatiques et équité

- **Quoi.**
  - Les croix automatiques restent un choix en Chrono.
  - Mais les **records sont séparés** (avec et sans), et l'icône des croix auto suit le record partagé.
- **Pourquoi c'est bon.** La joueuse qui les refuse ne se compare pas à celui qui les utilise. Chacun garde
  son confort.
- **Insertion.** Prolonge la règle de l'icône du défi du jour.
- **Coût.** S.
- **Risque.** Deux tableaux de records. L'écran montre par défaut celui du réglage actuel.

### 4.6 Récompenses propres au Chrono

| Palier | Récompense | Nature |
|---|---|---|
| 2 | Cadran « sablier » pour le chrono | cosmétique d'interface |
| 3 | Ouverture de la Course | mode |
| 4 | **Le Fantôme** : sur la barre du chrono, une fine ligne montre le rythme de ton record (pièces posées en fonction du temps) | outil de dépassement de soi |
| 6 | Clé « experte » d'Abysses | univers |
| 8 | Traînée « comète » quand on glisse pour poser des croix | effet de geste |
| 10 | Victoire « photo-finish » : arrêt sur image et flash, utilisable partout | effet de victoire |
| 12 | Insigne « éclair » et chrono doré | insigne |

- **Pourquoi c'est bon.**
  - Les récompenses du Chrono **parlent de vitesse**, donc elles ont du sens dans leur mode.
  - Le Fantôme fait courir contre soi-même plutôt que contre les autres.
- **Insertion.** Ce sont les « récompenses propres » demandées.
- **Coût.** M en tout.
- **Risque.** Le Fantôme peut stresser. Il est masquable, comme le chrono.

---

## 5. Défi du jour et partage

### 5.1 Le message partagé

Exemple (le nom du jeu est à remplacer) :

```
Orla · jour 128 · 8×8
🟩🟩🟩🟧🟩🟩🟦🟩
⏱️ 1:47 🥈 · ❌ 1 · 💡 1
📿 série 12
```

Ici, ❌ compte les poses refusées et 💡 les indices. L'indice compte aussi comme une erreur pour les
étoiles et les médailles (règle décidée), mais on les affiche à part : le récit est plus juste.

- **Quoi.**
  - Une case par pièce, **dans l'ordre où elles ont été posées** :
    - 🟩 : pièce posée sans erreur depuis la précédente ;
    - 🟧 : pièce posée après au moins une erreur ;
    - 🟦 : pièce posée après un indice.
  - Puis le temps, la médaille, les erreurs, les indices.
  - L'icône 🪄 s'ajoute si les croix automatiques étaient activées (c'est déjà décidé).
  - L'icône ⏳ s'ajoute si le défi a été joué un autre jour.
  - La longueur de la ligne donne la taille de la grille.
  - Variante possible : une ligne « courbe » (▁▂▅▇█…) des pièces posées par dixième du temps. Elle
    montre où l'on a calé.
- **Pourquoi c'est bon.**
  - Comme chez Wordle, le message **raconte** la partie (les hésitations, le moment de l'erreur) sans rien
    dévoiler.
  - Il ne contient **aucune position ni couleur de région**, donc aucune fuite : pas de risque comme la
    barre de l'appli à loutres qui donnait l'ordre de la solution ([avis](https://mwm.ai/apps/pawdoku-logic-puzzle/6782894084), [lu]).
  - Pas de lien, comme Wordle : le message est un cadeau, pas une pub ([Game Developer](https://www.gamedeveloper.com/marketing/josh-wardle-reflects-on-the-the-unconventional-road-to-wordle-s-success), [lu]).
- **Insertion.** C'est le format « à cases colorées » prévu ; les emojis carrés s'affichent bien dans
  WhatsApp.
- **Coût.**
  - S pour le texte.
  - Le partage en un toucher : API de partage du navigateur pour la version web ; pour l'APK, un appel
    Android par JNI (non fourni par macroquad). À chiffrer en M côté APK.
- **Risque.** Un rendu des emojis variable selon les téléphones : garder des carrés de couleur standard.

### 5.2 Le Rideau : un chrono équitable

- **Quoi.**
  - Le défi s'ouvre sur un **rideau** (dans le style de l'univers) qui cache la grille.
  - Le chrono démarre quand on le lève.
  - La pause referme le rideau.
  - L'appli passée en arrière-plan se met en pause d'elle-même.
- **Pourquoi c'est bon.** Sans rideau, on peut étudier la grille avant de « commencer ». Dans un classement
  familial, l'équité perçue compte plus que tout.
- **Insertion.** Le chrono reste masquable : seul le départ change.
- **Coût.** S.
- **Risque.** Aucun notable.

### 5.3 Une semaine en pente

- **Quoi.**
  - Lundi 6×6 facile, mardi 7×7, mercredi 7×7 moyen, jeudi 8×8, vendredi 8×8 difficile, samedi 9×9 ou
    10×10 difficile.
  - **Dimanche curieux** : une variante d'Expert en version douce (7×7 ou 8×8) qui fait découvrir les
    règles d'Expert à toute la famille.
- **Pourquoi c'est bon.**
  - Les mots croisés du New York Times sont réputés monter en difficulté du lundi au samedi
    ([Wikiwand](https://wikiwand.com/en/New_York_Times_crossword_puzzle), [résumé]).
  - Le débutant gagne le lundi, l'experte attend le samedi : chacun a « son » jour.
  - Le dimanche prépare Expert sans le dévoiler.
- **Insertion.** Les grilles sont fixées à l'avance dans le jeu : on en génère par exemple **1 100** (trois
  ans) à la compilation. Le jour se calcule sur la date locale, sans serveur.
- **Coût.** S.
- **Risque.**
  - Fuseaux horaires : si deux joueurs ne sont pas dans le même fuseau, ils peuvent avoir un jour différent
    pendant une heure ou deux autour de minuit. Acceptable.

### 5.4 La série souple et le Collier

- **Quoi.**
  - La série d'affilée existe, mais protégée par des **jours de repos gagnés** : un par semaine complète,
    deux en réserve au maximum, utilisés automatiquement.
  - La **meilleure série** reste affichée pour toujours.
  - Un **Collier** par mois : une perle par jour joué, colorée selon la médaille. Un jour manqué fait un
    nœud ; un défi rattrapé plus tard (5.5) donne une perle mate.
  - Le collier fini (20 perles ou plus) entre dans la Vitrine.
- **Pourquoi c'est bon.**
  - Gage propose de garder le plaisir d'une belle série sans la frustration de casser un objet parfait
    ([Axios](https://www.axios.com/snapping-wordle-streak-e1eeb55d-e268-4e81-81a0-a8e36726276b.html), [lu]).
  - Duolingo présente ses jours de gel comme une souplesse pour les jours sans ([blog Duolingo](https://blog.duolingo.com/how-duolingo-streak-builds-habit), [résumé]). Ici, ils se **gagnent**, ils ne s'achètent pas.
  - Le collier valorise le **cumul**, pas la perfection.
- **Insertion.** « Séries (jours d'affilée) » demandées ; aucune attente forcée.
- **Coût.** S à M.
- **Risque.** Une série qui devient une corvée. Pas de notification, jamais de message culpabilisant.

### 5.5 L'Archive et le rattrapage

- **Quoi.**
  - Tous les défis passés restent jouables.
  - Joués en retard, ils comptent pour le collier (perle mate) et portent ⏳ dans le message. Ils ne
    touchent pas à la série.
- **Pourquoi c'est bon.**
  - Un jour manqué n'est pas perdu : on enlève la pression sans casser le rituel.
  - Les grilles fixées à l'avance le rendent gratuit.
- **Insertion.** Directe.
- **Coût.** S.
- **Risque.** Jouer l'archive en boucle. Il reste la campagne pour ça ; l'archive n'a pas de récompense
  propre.

### 5.6 Le tableau familial par collage

- **Quoi.**
  - Un bouton « coller les résultats » lit un ou plusieurs messages copiés depuis WhatsApp, reconnaît le
    format et remplit un **tableau familial de la semaine** sur l'appareil.
  - Chacun peut ajouter à son message un emblème (un emoji choisi) pour être reconnu sans nom.
- **Pourquoi c'est bon.**
  - Le classement familial devient visible **sans serveur ni compte** : le message *est* la donnée.
  - *Puzzmo* réserve ses classements et ses groupes à ses abonnés : il les traite comme une vraie valeur
    ajoutée ([Game Developer](https://www.gamedeveloper.com/design/puzzmo-co-creator-zach-gage-on-building-newspaper-games-that-can-last-forever), [lu]). Ici, on les offre sans serveur.
- **Insertion.** Prolonge le « classement familial sans serveur ».
- **Coût.** M.
- **Risque.**
  - Lire le presse-papiers : support à vérifier sur Android dans macroquad/miniquad, permission dans le
    navigateur.
  - Repli simple : un champ où l'on colle à la main.

### 5.7 Défi lancé

- **Quoi.**
  - Depuis n'importe quelle grille de campagne résolue, « lancer le défi » partage un **code de grille**
    (par exemple `M-07-04`) avec son temps.
  - Le destinataire tape le code (ou ouvre un lien vers la version web statique, avec le code après le
    `#`) et joue la même grille.
- **Pourquoi c'est bon.** Du jeu social à la demande, entre deux défis du jour, toujours sans serveur.
- **Insertion.** Les grilles de campagne sont fixes et identifiées.
- **Coût.** M, à cause du lien profond sur Android.
- **Risque.** Faible.

---

## 6. Expert et Lucifer

### 6.0 Comment une variante reste vérifiable

Toute variante modifie l'un de ces trois leviers.

1. **Le voisinage** (qui « touche » qui) : monde rond, piquants longs, haies.
2. **Les comptes** (combien par ligne, colonne, région, diagonale) : deux par ligne, diagonales, miroir.
3. **Des indices posés sur la grille** : phares, girouettes.

Dans les trois cas, le **vérificateur d'unicité** reste le même. C'est une recherche avec propagation où
seule la fonction « voisins » ou la liste des contraintes de comptage change. Le **classeur de techniques
humaines** reçoit une ou deux règles nouvelles par variante ; elles sont décrites ci-dessous.

La génération suit toujours le même ordre :

1. Tirer une **solution** valide pour la variante.
2. Faire pousser les régions depuis les pièces.
3. Modifier les bords des régions, ou ajouter des indices, jusqu'à ce que la solution soit **unique**.
4. Faire classer la grille par le solveur humain.

Pour les variantes à indices (phares, girouettes), on ajoute les indices un par un en choisissant celui qui
élimine le plus de solutions restantes.

**Tests de faisabilité (force brute Python, faits pour ce document).**

Placements valides d'une pièce par ligne et par colonne, selon la règle de contact :

| N | Classique | Monde rond | Piquants longs | Diagonales | Miroir 180° |
|---|---|---|---|---|---|
| 5 | 14 | 10 | **0** | 10 | 2 |
| 6 | 90 | 36 | **0** | 4 | 14 |
| 7 | 646 | 322 | 2 | 40 | 14 |
| 8 | 5 242 | 2 832 | 20 | 92 | 122 |
| 9 | 47 622 | 27 954 | 158 | 352 | 122 |
| 10 | 479 306 | 299 260 | 1 960 | 724 | 1 262 |
| 11 | 5 296 790 | 3 474 482 | 26 302 | 2 680 | 1 262 |

- **Deux pièces** par ligne et par colonne, sans contact : impossible jusqu'en 7×7, possible dès 8×8.
  GMPuzzles tient le 8×8 pour la taille triviale du deux-pièces et préfère au moins 10×10 ([GMPuzzles](https://www.gmpuzzles.com/blog/?p=350), [lu]).
- **Générateur naïf** (régions poussées depuis la solution, puis bords modifiés au hasard ; une mutation est
  gardée si elle n'augmente pas le nombre de solutions). Grilles rendues uniques en 400 mutations :
  - classique 8×8 : 1/10, et 10×10 : 0/5 ;
  - monde rond 8×8 : 7/10, et 10×10 : 0/5 ;
  - piquants longs 9×9 : 8/10, et 11×11 : 1/5 ;
  - diagonales 8×8 : 10/10, et 10×10 : 5/5 ;
  - miroir 9×9 : 8/10.
- **Indices.**
  - Sur des régions aléatoires 8×8 qui avaient 33 à 650 solutions, il a suffi de **4 à 5 phares** pour
    une solution unique (8 essais sur 8).
  - Avec des girouettes horizontales seules, 5 à 8.
- **Lecture.**
  - Le classique s'en sort mal **parce que le générateur est naïf** (400 mutations au hasard). Le vrai
    générateur du jeu doit faire mieux de toute façon.
  - À la même aune, les variantes atteignent l'unicité **au moins aussi facilement** que la règle de base,
    parce qu'elles ajoutent des contraintes.
  - Ce qui est montré : l'unicité en 8×8 et 9×9 pour toutes les variantes testées, et en 10×10 pour les
    diagonales.
  - Ce qui **n'est pas montré** : l'unicité aux tailles d'Expert pour le monde rond (10×10) et les piquants
    longs (11×11). Le générateur naïf y échoue comme pour le classique en 10×10. Il faudra vérifier avec le
    vrai générateur avant de figer ces tailles.
  - Deux limites sûres : les piquants longs à partir de **9×9** ; les diagonales jamais en 6×6 (seulement
    4 placements).
- **Non testé** : la qualité « humaine » des grilles. C'est le rôle du classeur de techniques.

### 6.1 Deux par ligne, colonne et région (décidé)

- **Règle.** Deux pièces par ligne, colonne et région, sans contact. En 10×10 et 11×11.
- **Déductions nouvelles.**
  - Un **carré de 2×2** contient au plus une pièce. Deux lignes voisines de 10 cases forment cinq carrés
    2×2 et portent quatre pièces : quatre carrés sur cinq sont occupés, un seul est vide.
  - Une région qui se scinde en **grappes** de la taille d'un 2×2 a une pièce par grappe.
  - Une case qui touche toutes les autres cases d'une région à deux pièces ne peut pas en porter.
  - Les **coalitions** : deux régions contenues dans deux lignes s'approprient ces deux lignes.
  - Ces techniques sont documentées pour le 2★ ([Krazydad](https://krazydad.com/twonottouch/adv_tutorial), [lu]). Il faut leur donner des noms propres au jeu.
- **Propagation ajoutée.** Les comptes passent de 1 à 2, plus les règles « carré de quatre » et
  « grappes » dans le classeur.
- **Pourquoi c'est bon.** C'est l'étape suivante reconnue par les joueurs qui trouvent Queens trop simple
  ([HN](https://hn.svelte.dev/item/44275900), [lu]).
- **Insertion.** Chapitre 2 d'Expert.
- **Coût.** M, surtout le classeur.
- **Risque.** Le saut est brutal : une leçon muette dédiée et des 10×10 très guidées en premier.

### 6.2 Phares

- **Règle.**
  - Quelques cases portent un **phare** : elles ne contiennent pas de pièce et montrent combien de pièces
    les touchent (sur les 8 voisines).
  - Avec une pièce par ligne, la valeur ne peut être que **0, 1 ou 2** (vérifié par force brute). On
    l'affiche donc par **des points**, pas des chiffres : lisible dans les six langues.
- **Déduction nouvelle.**
  - Le **comptage local**. Un phare à 0 vide sa couronne.
  - Un phare à 2 n'admet que **dix** paires de cases dans sa couronne : deux lignes et deux colonnes
    différentes, sans contact. Croisé avec les régions voisines, il en reste souvent une seule.
  - Un phare à 1 dit qu'exactement une voisine porte une pièce. Si une région ne peut se loger que dans sa
    couronne, toutes les autres voisines sont vides.
  - On combine un raisonnement « démineur » avec les comptes de lignes. C'est irréductible aux techniques
    de base, car l'indice ne parle ni de ligne ni de région.
- **Propagation ajoutée.** Une contrainte de somme sur 8 cases, triviale à vérifier.
- **Génération.** Partir de régions qui ont **plusieurs** solutions, puis ajouter des phares jusqu'à
  l'unicité. Cela permet des régions plus libres, voire de **grandes régions** impossibles autrement.
- **Thème par univers.** Ver luisant (pré), balise radar (vaisseaux), lanterne de pierre (jardin).
- **Pourquoi c'est bon.**
  - Une nouvelle famille de déductions (de type démineur, mais sans hasard) avec un vocabulaire visuel
    minimal.
  - Elle relance l'apprentissage au moment où les techniques de base sont maîtrisées (principe 1).
- **Insertion.** Chapitre d'Expert ; idéal pour le « dimanche curieux » (§5.3).
- **Coût.** S à M.
- **Risque.** Confusion entre phare et croix : un phare est un objet de l'univers, jamais une marque du
  joueur.

### 6.3 Girouettes

- **Règle.** Une case vide porte une flèche : la pièce de **sa ligne** (← ou →) ou de **sa colonne**
  (↑ ou ↓) se trouve de ce côté.
- **Déduction nouvelle.**
  - L'**élimination par demi-ligne**.
  - Combinée à « région confinée dans une ligne », elle crée des chaînes : la girouette vide la moitié
    gauche de la ligne, ce qui confine une région, qui vide une autre ligne…
  - C'est nouveau parce que la contrainte est **orientée**.
- **Propagation ajoutée.** Une inégalité sur la colonne (ou la ligne) de la pièce.
- **Génération.** Comme les phares (tests : 5 à 8 girouettes horizontales en 8×8).
- **Thème.** Panneau de bois (pré), vecteur de navigation (vaisseaux), courant marin (abysses).
- **Pourquoi c'est bon.** Elle se comprend sans un mot : une flèche se lit partout.
- **Insertion.** Chapitre d'Expert, ou dimanche curieux.
- **Coût.** S.
- **Risque.** Trop d'indices rendent la grille triviale : en garder le minimum nécessaire à l'unicité.

### 6.4 Monde rond

- **Règle.**
  - Le bord droit touche le bord gauche, le haut touche le bas.
  - Le non-contact s'applique **à travers les bords**, et les régions peuvent passer d'un bord à l'autre.
- **Déductions nouvelles.**
  - Plus de bord ni de coin « sûrs » : toutes les cases ont 8 voisines.
  - Une pièce dans un coin exclut les trois autres coins.
  - Les réflexes appuyés sur les bords tombent : il faut **lire la grille comme un anneau**.
  - Les formes de régions qui traversent le bord créent des « ombres portées » invisibles au premier coup
    d'œil.
- **Propagation ajoutée.** Seule la fonction de voisinage change (modulo N).
- **Thème.** Vaisseaux : on sort d'un côté, on revient de l'autre.
- **Aide visuelle.** Une demi-colonne et une demi-ligne « fantômes » de l'autre bord, en transparence
  autour de la grille. Au premier passage, une animation montre la grille qui s'enroule en anneau.
- **Pourquoi c'est bon.**
  - Elle **casse les automatismes** sans ajouter d'indice.
  - Sa version sans lignes ni colonnes existe chez des auteurs de puzzles britanniques, preuve que l'idée est
    jouable ([UK Puzzles](https://www.ukpuzzles.org/ukpl/library/Advanced%20Star%20Battle%20IB%202023.pdf), [résumé]).
- **Insertion.** Chapitre d'Expert.
- **Coût.** M, à cause des fantômes de bord.
- **Risque.** La lisibilité sur 11×11 : réserver aux 8×8 à 10×10.

### 6.5 Piquants longs (le porc-épic)

- **Règle.** Deux pièces ne peuvent pas non plus être à un **saut de cavalier** l'une de l'autre (deux cases
  dans un sens, une dans l'autre).
- **Déductions nouvelles.**
  - Deux lignes voisines ont leurs pièces à **au moins trois colonnes** d'écart.
  - Deux lignes séparées d'une ligne ne les ont jamais à une colonne d'écart.
  - Le halo d'une pièce devient une couronne 5×5 trouée.
  - Les régions étroites se vident beaucoup plus vite.
- **Propagation ajoutée.** Le voisinage gagne 8 cases.
- **Tailles.** Pas de solution en 5×5 et 6×6, seulement 2 en 7×7 : **9×9 à 11×11** uniquement. L'unicité
  est montrée en 9×9 ; en 11×11, elle reste à confirmer avec le vrai générateur (§6.0).
- **Thème.** Le porc-épic, grand cousin du hérisson : ses piquants portent plus loin. C'est une raison
  visuelle parfaite, et une variante de pièce désirable.
- **Pourquoi c'est bon.** La règle s'explique par le personnage, et la géométrie nouvelle oblige à
  réapprendre le halo.
- **Insertion.** Chapitre d'Expert ; débloque la pièce « porc-épic » dans le pré.
- **Coût.** S.
- **Risque.** Le motif du cavalier est difficile à visualiser : montrer ses 8 cases en surbrillance pendant
  une seconde à chaque pose (sauf en Lucifer).

### 6.6 Diagonales

- **Règle.** En plus, **au plus une pièce par diagonale**, dans les deux sens. Ce sont les vraies dames des
  échecs.
- **Déductions nouvelles.**
  - Chaque pièce élimine **ses deux diagonales entières** : des éliminations à longue distance.
  - Une région allongée en diagonale devient un « couloir » d'un nouveau genre.
  - Le non-contact devient automatique (un contact en coin est sur une diagonale, un contact de côté sur
    une ligne ou une colonne). Ce qui compte, ce sont les diagonales lointaines croisées avec les régions.
- **Propagation ajoutée.** 2 × (2N − 1) contraintes « au plus une ».
- **Tailles.** Jamais en 6×6 (seulement 4 placements). C'est la variante qui atteint le plus facilement
  l'unicité dans nos tests (10/10 en 8×8).
- **Thème.** Projecteurs, lasers, rayons de lanterne : on montre les deux rayons diagonaux à la pose.
- **Pourquoi c'est bon.** Les humains voient mal les diagonales : c'est une vraie difficulté perceptive,
  idéale pour **Lucifer**.
- **Insertion.** Dernier chapitre d'Expert, et pièce maîtresse de Lucifer.
- **Coût.** S.
- **Risque.** La fatigue visuelle : montrer les rayons en surimpression légère (hors Lucifer).

### 6.7 Miroir

- **Règle.** La solution est **symétrique par rotation d'un demi-tour** autour du centre. Les régions, elles,
  ne le sont pas.
- **Déductions nouvelles.**
  - Toute croix a une croix jumelle, toute pièce une pièce jumelle.
  - Pour un N impair, la pièce de la ligne du milieu est sa propre jumelle : elle est donc **au centre**.
    C'est une première déduction ravissante.
  - On raisonne sur des **paires** de régions et de lignes.
- **Propagation ajoutée.** Une contrainte d'égalité entre cases symétriques.
- **Tailles.** 7×7 à 11×11 (assez de placements).
- **Thème.** Le kaléidoscope (formes), la rosace (azulejos).
- **Pourquoi c'est bon.** C'est une contrainte globale qui donne un « aha » immédiat, puis une logique de
  paires originale.
- **Insertion.** Chapitre d'Expert. Combinée aux 2★ en Lucifer.
- **Coût.** S. Aide visuelle : la jumelle s'allume à chaque pose.
- **Risque.** Faible.

### 6.8 Haies

- **Règle.** Certains bords entre deux cases portent une **haie** épaisse. Deux pièces séparées par une
  haie **peuvent** se toucher.
- **Déduction nouvelle.**
  - Elle **désapprend** les automatismes : un carré 2×2 traversé par une haie peut porter deux pièces, et
    le halo d'une pièce s'arrête aux haies.
  - C'est moins une nouvelle technique qu'un **exercice d'attention**, donc un bon chapitre de transition.
- **Propagation ajoutée.** Le voisinage perd des paires.
- **Génération.** Tirer des solutions où certaines pièces se touchent à travers une haie, sinon la haie est
  décorative (non testé ici, mais trivial pour le vérificateur).
- **Thème.** La haie du pré, la cloison du vaisseau.
- **Pourquoi c'est bon.** Une respiration entre deux chapitres durs : une règle simple qui surprend.
- **Insertion.** Premier chapitre de variantes d'Expert.
- **Coût.** S.
- **Risque.** Une haie décorative, sans effet, trompe le joueur. Le générateur exige que chaque haie
  serve.

### 6.9 Fausse bonne idée écartée : soleils et lunes

- **L'idée.** Deux espèces de pièces, une de chaque par ligne, colonne et région. Deux pièces de même espèce
  ne se touchent pas.
- **Pourquoi on l'écarte.**
  - Chaque espèce forme à elle seule une solution « une par ligne, colonne et région » **des mêmes
    régions**. Le puzzle revient à trouver deux solutions disjointes d'une même grille.
  - Échanger soleils et lunes donne une seconde solution, sauf à poser une pièce d'avance.
  - On double la comptabilité sans créer de raisonnement nouveau.

### 6.10 Structure d'Expert

| Chapitre | Contenu | Taille | Rôle |
|---|---|---|---|
| E1 | Grandes grilles, une pièce, techniques T5–T6 | 10×10, 11×11 | marche après Difficile |
| E2 | Deux par ligne | 10×10 | le grand saut, très guidé |
| E3 | Haies | 9×9, 10×10 | respiration, attention |
| E4 | Phares | 8×8 à 11×11 | comptage local |
| E5 | Girouettes | 8×8 à 11×11 | demi-lignes |
| E6 | Monde rond | 8×8 à 10×10 (10×10 à confirmer) | casser les réflexes |
| E7 | Miroir | 9×9 à 11×11 | paires |
| E8 | Piquants longs | 9×9 à 11×11 (11×11 à confirmer) | nouveau halo |
| E9 | Diagonales | 9×9 à 11×11 | perception |
| E10 | Mélanges (deux variantes) | 10×10, 11×11 | antichambre de Lucifer |

- Chaque chapitre compte une dizaine de grilles.
- La première est une **leçon muette** : une grille où la nouvelle déduction est le seul goulot.
- Une **icône de variante** est gravée sur le cadre de la grille pour toujours la rappeler.

### 6.11 Lucifer : l'étoile du matin

- **Quoi.**
  - *Lucifer*, en latin, c'est le « porteur de lumière », le nom de l'étoile du matin. On joue sur ce sens
    plutôt que sur le diable.
  - Une grille Lucifer se joue **de nuit** : seule la grille est éclairée, entièrement lisible.
  - Chaque pièce juste ajoute un peu de lumière au ciel autour.
  - Les **trois erreurs permises** sont trois flammes qui s'éteignent une à une.
  - La victoire est **l'aube** : le jour se lève et l'étoile du matin brille. L'effet « aube » devient
    ensuite un effet de victoire utilisable partout.
- **Pourquoi c'est bon.**
  - Un nom imposé reçoit une identité forte, mémorable et non clivante.
  - Le récit visuel (de la nuit à l'aube) rend la réussite **solennelle** sans rien ajouter aux règles.
- **Insertion.** Respecte les trois erreurs, l'absence d'indice et de croix automatiques.
- **Coût.** M.
- **Risque.** L'obscurité ne doit jamais toucher la grille : le contraste de la grille est celui de
  l'univers « Formes ».

### 6.12 Les Douze et le Livre des aurores

- **Quoi.**
  - Lucifer commence par **douze grilles nommées** : *la Herse*, *le Puits*, *l'Escalier*…
  - Elles sont générées en masse puis **choisies à la main** par le développeur, et testées par la joueuse
    experte.
  - Chacune a une **déduction signature** (un goulot unique, une combinaison de variantes).
  - Le **Livre des aurores** garde, pour chaque grille vaincue, la date, le nombre de tentatives et le temps.
  - Après les Douze, une réserve générée « Lucifer libre » reste ouverte pour toujours.
- **Pourquoi c'est bon.**
  - Nikoli défend la grille faite main pour la « communication » entre auteur et solveur ([Nikoli](https://www.nikoli.co.jp/en/?p=24258), [résumé]). Ici, l'œil humain choisit parmi les grilles du générateur.
  - Le livre donne une patine authentique (principe 9) : « vaincue au 4e essai, un dimanche de mars ».
- **Insertion.** Lucifer est la difficulté ultime déjà décidée. Les Douze sont son « mur » mémorable.
- **Coût.** M (sélection et écran du livre).
- **Risque.** Une grille jugée injuste. Le solveur doit **prouver** qu'aucune devinette n'est nécessaire
  (§6.13).

### 6.13 La mesure Lucifer

- **Quoi.** Une grille n'est « Lucifer » que si le solveur humain :
  - a besoin de la **contradiction** (T6, voire T7) plusieurs fois ;
  - rencontre au moins trois **goulots** (une seule déduction disponible) ;
  - réussit **sans retour arrière** au-delà d'une profondeur fixée.
- **Pourquoi c'est bon.**
  - La difficulté vient du raisonnement, pas de la taille (décision du brief).
  - Les goulots sont ce que les joueurs forts décrivent comme le cœur d'une grille dure ([HN](https://hn.svelte.dev/item/44275900), [lu]).
- **Insertion.** C'est la mesure de difficulté déjà décidée, poussée à l'extrême.
- **Coût.** M, dans le classeur.
- **Risque.** Des grilles « dures par lassitude » (trop longues). Plafonner le nombre total d'étapes.

### 6.14 Le pion fantôme

- **Quoi.**
  - Un **bouton « brouillon »** (un crayon, sous la grille) fait passer en mode hypothèse. Dans ce mode, un
    toucher pose un pion fantôme : semi-transparent, **non vérifié**, qui montre son halo.
  - Il sert à tester une hypothèse (« si je pose ici… ») sans risquer d'erreur.
  - Un second toucher retire le fantôme ; ressortir du mode efface tous les fantômes d'un coup.
  - Les gestes décidés (toucher pour une croix, toucher encore pour une pièce) ne changent pas hors du
    mode. L'appui maintenu reste réservé à la loupe (§8.6).
- **Pourquoi c'est bon.**
  - Le jeu refuse toute pose fausse et compte l'erreur. Or, en Lucifer, trois erreurs font perdre la grille.
  - Sans brouillon, la contradiction, technique reine de Lucifer, se fait de tête. C'est épuisant sur 11×11.
  - Le fantôme n'étant pas vérifié, il ne dévoile rien.
- **Insertion.** Ajoute un mode sans toucher aux deux gestes décidés. Disponible dès Difficile, autorisé en
  Lucifer.
- **Coût.** M.
- **Risque.** Oublier qu'on est en mode brouillon : la grille prend une teinte de papier calque tant qu'il
  est actif. Le mode est présenté par la leçon muette du chapitre E1.

### 6.15 Perdre sans punir, et la Porte

- **Quoi.**
  - Après trois erreurs, la grille est perdue. On peut la **retenter tout de suite**, sans attente, et le
    Livre compte la tentative.
  - **L'aube dorée** récompense une victoire au premier essai, **l'aube** les autres.
  - Lucifer s'ouvre par la fin du chapitre E2 d'Expert **ou** par la **Porte** : une épreuve 11×11 réussie
    sans erreur.
- **Pourquoi c'est bon.** La défaite reste un vrai enjeu sans retenir le joueur dehors ; les deux clés
  suivent le §3.2.
- **Insertion.** Respecte « trois erreurs font perdre la grille », sans vies ni attente.
- **Coût.** S.
- **Risque.** Retenter en boucle une même grille déjà mémorisée. Pour l'aube dorée, seule la première
  tentative compte.

---

## 7. Courbe de difficulté et tutoriel sans texte

### 7.1 L'échelle des techniques (une pièce par ligne)

Elle reprend la hiérarchie du solveur sans retour arrière ([mspiegel](https://mspiegel.github.io/queens-without-backtracking/HEURISTICS.html), [lu]). Les noms
sont propres au jeu, et chacun a un pictogramme.

| Rang | Nom | Ce qu'on voit | Où elle apparaît |
|---|---|---|---|
| T1 | **Halo** | une pièce posée exclut sa ligne, sa colonne, sa région et ses 8 voisines (c'est ce que font les croix automatiques) | tutoriel |
| T2 | **Dernière place** | une ligne, une colonne ou une région n'a plus qu'une case possible | tutoriel, Facile |
| T3 | **Couloir** | une région tient tout entière dans une ligne : le reste de la ligne est exclu ; et l'inverse | Facile (fin) |
| T4 | **Ombre portée** | une case touchée par **toutes** les places possibles d'une région est exclue (domino, L, T…) | Moyen |
| T5 | **Comptes** | N régions enfermées dans N lignes : les autres régions sortent de ces lignes | Moyen (fin), Difficile |
| T6 | **Si… alors** | une hypothèse mène en une ou deux étapes à une région ou une ligne vide | Difficile (fin), Expert |
| T7 | **Longue chaîne** | une hypothèse plus profonde | Lucifer |

Les variantes d'Expert ajoutent leurs propres rangs (§6) : carré de quatre, grappes, comptage local,
demi-ligne, anneau, paires.

### 7.2 Mesurer la difficulté

- **Quoi.** Le classeur rejoue la grille en appliquant toujours la technique la plus simple disponible.
  Il note :
  - **le rang le plus élevé** nécessaire ;
  - **le nombre d'usages** des rangs T4 et plus ;
  - **le nombre de goulots** (étapes où une seule déduction est disponible) ;
  - **le nombre total d'étapes**.
  Le **temps cible** (la troisième étoile) et les seuils de médailles en découlent, puis sont recalibrés
  avec les temps réels de la famille.
- **Pourquoi c'est bon.**
  - Le rang décrit la **nature** de l'effort, les goulots sa **dureté**, les étapes sa **longueur**.
  - On distingue ainsi une grille longue d'une grille profonde, et on évite le reproche « Difficile n'est
    qu'un Facile plus grand » ([Queen Rules](https://game-solver.com/queen-rules/), [lu]).
- **Insertion.** C'est la mesure par type de raisonnement déjà décidée.
- **Coût.** M.
- **Risque.** Des goulots mal comptés si le solveur applique plusieurs règles à la fois : compter une
  déduction élémentaire par étape.

### 7.3 Tailles et techniques par difficulté

| Difficulté | Tailles | Techniques | Grilles |
|---|---|---|---|
| Facile | 5×5 → 7×7 | T1–T3 | 6 chapitres de 10 |
| Moyen | 7×7 → 8×8 | T2–T4, T5 en fin | 8 chapitres de 10 |
| Difficile | 8×8 → 9×9, quelques 10×10 | T4–T5, T6 en fin | 10 chapitres de 10 |
| Expert | 10×10, 11×11 et variantes | T5–T6 et rangs des variantes | 10 chapitres (§6.10) |
| Lucifer | 11×11 (ou 10×10 à deux pièces), variantes | T6–T7, goulots | les Douze + réserve libre |

Trois remarques :

- Le passage de Facile à Moyen est **le trou dont se plaignent les joueurs** de *Star Battle Go* ([avis](https://game-solver.com/star-battle-go-logic-puzzles/), [lu]). Le Moyen doit donc commencer
  **en dessous** de la fin du Facile.
- Après la progression faite main, chaque difficulté garde une **réserve libre** générée, pour jouer sans
  fin.
- L'expérience doit tenir compte du refus des poses fausses : une grille qui pousse à tester coûte des
  erreurs. Une grille ne doit donc **jamais** demander d'essai que le solveur ne justifierait pas.

### 7.4 Le chapitre en dents de scie

Chaque chapitre de dix grilles suit le même dessin :

| N° | Rôle |
|---|---|
| 1 | **Leçon** : nouvelle technique, seule et sur une petite grille |
| 2–3 | Pratique de la technique, tailles moyennes |
| 4 | **Respiration** : grille facile, pour se sentir fort |
| 5–7 | Montée : la technique mêlée aux anciennes |
| 8 | **Pic** : la plus dure du chapitre |
| 9 | Respiration |
| 10 | **Carte postale** : une grille particulièrement belle (régions symétriques, univers mis en valeur) |

- **Pourquoi c'est bon.** C'est le rythme tension-détente recommandé par *Puzzledorf* et les courbes
  fractales ([ModDB](https://www.moddb.com/tutorials/reflections-on-difficulty-pacing-in-puzzledorf), [Game Developer](https://www.gamedeveloper.com/design/doing-difficulty-right-fractal-curves), [lu]). La leçon isolée vient du principe d'introduire une mécanique sans enjeu avant de la combiner.
- **Insertion.** Structure la progression de chaque difficulté.
- **Coût.** S, c'est une règle de sélection dans le générateur.
- **Risque.** Trop régulier, donc prévisible : la position du pic peut varier de 7 à 9.

### 7.5 Le tutoriel muet en sept gestes

Univers des hérissons. Une **main fantôme** montre le geste une fois, puis le joueur le refait. Aucun texte.

| Leçon | Grille | Ce que le joueur fait | Ce qu'il apprend |
|---|---|---|---|
| 1 | 5×5, quatre hérissons déjà posés, une seule case libre qui brille | toucher deux fois la case | toucher = croix, toucher encore = pièce ; le but : une pièce partout |
| 2 | une ligne a déjà son hérisson ; la main fantôme essaie d'en poser un second dans la ligne | voir le refus : la pièce tremble, un **fil rouge** la relie à l'autre ; puis glisser pour barrer la ligne | une par ligne ; glisser pose des croix |
| 3 | même chose en colonne | idem | une par colonne |
| 4 | une seule région n'a pas de hérisson ; elle clignote doucement | trouver sa case | une par région |
| 5 | deux hérissons voisins : la main fantôme essaie | les piquants se hérissent, les deux sursautent | ne se touchent pas, même en coin |
| 6 | une 5×5 complète, qui se résout par la seule « dernière place » | résoudre seul | la première vraie déduction |
| 7 | une 6×6 qui demande un « couloir » ; si le joueur cale 30 s, la région concernée pulse | résoudre | les croix servent à raisonner |

- **Pourquoi c'est bon.**
  - Chaque grille est un puzzle « à un geste » : la règle se découvre en jouant, comme dans *The Witness*
    ([Engadget](https://www.engadget.com/2014/06/12/the-witness-and-the-joy-of-intuition/), [résumé]).
  - Gage rappelle que les joueurs ne lisent pas les tutoriels ([hey.gg](https://hey.gg/blog/zachgage), [lu]).
- **Insertion.** Respecte le « début doux, guidé, sans texte » ; grilles de 5×5 et 6×6 conformes au brief.
- **Coût.** M : la main fantôme et le scénario des leçons.
- **Risque.** Les deux touchers pour poser une pièce peuvent surprendre. La leçon 1 n'avance qu'une fois le
  geste réussi, et elle peut se rejouer depuis les réglages.

### 7.6 L'erreur qui explique

- **Quoi.**
  - Quand une pose fausse **viole une règle visible** (deux dans une ligne, une colonne, une région, ou
    contact), la pièce refusée tremble et un **fil rouge** la relie à la pièce, à la ligne ou à la région
    en conflit.
  - Quand la pose est permise par les règles mais fausse par rapport à la solution, la pièce tremble seule,
    avec un petit « ? ». En Facile, l'indice s'offre alors de lui-même.
- **Pourquoi c'est bon.**
  - Le refus enseigne au lieu de punir : le joueur voit **pourquoi**.
  - La demande « voir où je me suis trompé » revient dans les avis ([Star Battle Go](https://game-solver.com/star-battle-go-logic-puzzles/), [lu]).
- **Insertion.** Précise la décision « elle tremble, la case se barre ».
- **Coût.** S.
- **Risque.** Le fil rouge en Lucifer en dirait trop ? Il ne montre qu'un conflit de règle déjà visible :
  on le garde partout.

### 7.7 L'indice en trois temps, et la réparation des croix

- **Quoi.**
  - Un indice se déroule en trois temps, et ne coûte **qu'une fois** :
    1. il surligne la **zone** ;
    2. il montre le **pictogramme** de la technique et sa phrase (« Cette région tient dans une seule
       ligne : le reste de la ligne est vide ») ;
    3. il **montre l'effet** (les croix qui en découlent).
  - Il est calculé sur **l'état actuel du joueur**, ses croix comprises, comme dans *Good Sudoku*.
  - Si le joueur a barré une case de la solution, l'indice commence par **réparer** : « cette croix cache
    une pièce ». Une impasse non signalée bloque sinon le joueur pour toujours.
  - Chaque indice ouvre la carte correspondante du Carnet (§3.6).
- **Pourquoi c'est bon.**
  - L'indice qui part de l'état du joueur et nomme la stratégie enseigne ([Medium](https://medium.com/from-the-aether/good-sudoku-is-a-roguelike-11dcc2e92baa), [lu]).
  - L'alerte d'impasse vient aussi de *Good Sudoku* ([MacStories](https://www.macstories.net/reviews/game-day-good-sudoku/), [lu]).
  - Les joueurs réclament le « pourquoi » des indices ([avis Queens](https://justuseapp.com/en/app/6737204850/queens-logic-board-puzzle/reviews), [lu]).
- **Insertion.**
  - Illimité en Facile ; ailleurs, l'indice entier compte comme **une** erreur ; aucun en Chrono ni en
    Lucifer. C'est déjà décidé.
  - Le joueur peut s'arrêter au premier temps.
- **Coût.** M : une phrase modèle par technique, environ 12 phrases × 6 langues.
- **Risque.** Une phrase trop technique : la relire avec le développeur débutant.

---

## 8. Finitions : juice, confort, lisibilité, moments de joie

### 8.1 La mélodie de la solution

- **Quoi.**
  - Chaque **ligne** a une note d'une gamme pentatonique (de la plus grave en bas à la plus aiguë en haut).
  - Poser une pièce joue la note de sa ligne, dans le timbre de l'univers.
  - À la victoire, la grille **se joue** colonne par colonne.
  - Toute grille a donc son air, et la famille entend le même « air du jour ».
- **Pourquoi c'est bon.**
  - C'est la sonification de *Mini Metro* : le son traduit l'état du jeu ([Designing Sound](https://designingsound.org/2016/02/18/the-programmed-music-of-mini-metro-interview-with-rich-vreeland-disasterpeace), [lu]).
  - La gamme pentatonique écarte les notes qui frottent.
- **Insertion.** Ce sont les sons synthétisés déjà prévus, sur la banque de notes du §2.0.
- **Coût.** S.
- **Risque.** La répétition. Le volume de la mélodie se règle à part (8.8).

### 8.2 La gamme des croix

- **Quoi.**
  - Glisser pour poser des croix joue des « tics » qui **montent** d'un cran à chaque case.
  - Ils redescendent au geste suivant.
- **Pourquoi c'est bon.** Monter la hauteur du même son au fil d'une série crée de l'élan sans asset
  nouveau ([Audiogang](https://www.audiogang.org/realtime-synthesis-for-sound-creation-in-peggle-blast/), [lu]).
- **Insertion.** Le glisser est déjà décidé.
- **Coût.** S.
- **Risque.** Fatigue sur les longs glissers : plafonner la montée et adoucir le volume.

### 8.3 La pose qui rebondit, et l'aperçu du halo

- **Quoi.**
  - La pièce tombe avec un léger écrasement-étirement (environ 0,12 s) et une petite bouffée de particules
    propre à l'univers.
  - Si les croix automatiques sont **coupées**, les cases exclues se voilent un court instant, sans être
    marquées.
- **Pourquoi c'est bon.**
  - Un retour immédiat et abondant fait sentir l'action ([Juice it or lose it](https://gdcvault.com/play/1016487/), [résumé]).
  - Le voile montre la conséquence de la règle sans faire le travail à la place du joueur.
- **Insertion.** Respecte les croix automatiques désactivées par défaut. Le voile est coupé en Lucifer,
  comme les croix automatiques.
- **Coût.** S.
- **Risque.** Le voile peut être pris pour des croix : il ne dure qu'une demi-seconde.

### 8.4 Les lignes bouclées

- **Quoi.** Quand une ligne, une colonne ou une région reçoit sa pièce, un reflet la parcourt et une note
  douce s'ajoute à un accord qui se construit au fil de la partie.
- **Pourquoi c'est bon.** De petites récompenses fréquentes et **informatives** : on voit ce qui est fini.
- **Insertion.** Aucune règle ne change.
- **Coût.** S.
- **Risque.** Trop de reflets sur 11×11 : seulement les régions, pas les lignes, au-delà de 9×9.

### 8.5 Le rejeu accéléré

- **Quoi.**
  - À la victoire, un bouton rejoue **toute la partie en trois secondes** : croix, pièces, erreurs en rouge
    bref.
  - On voit son propre chemin.
- **Pourquoi c'est bon.**
  - Pour Wardle, la grille partagée raconte l'histoire de la partie ([Game Developer](https://www.gamedeveloper.com/marketing/josh-wardle-reflects-on-the-the-unconventional-road-to-wordle-s-success), [lu]).
  - Ici, l'histoire est montrée au joueur lui-même.
  - Coût quasi nul : l'historique existe déjà pour l'annulation illimitée.
- **Insertion.** S'appuie sur l'historique d'annulation.
- **Coût.** S.
- **Risque.** Aucun : le rejeu est optionnel.

### 8.6 Le glisser intelligent et la loupe

- **Quoi.**
  - Le geste de glisser prend son mode **de la première case touchée** : sur une case vide, il pose des
    croix ; sur une croix, il en efface. Il ne pose jamais de pièce.
  - En 10×10 et 11×11, un appui maintenu fait apparaître une **loupe** au-dessus du doigt.
- **Pourquoi c'est bon.**
  - Une 11×11 en portrait donne des cases d'environ 30 dp, sous les 48 dp conseillés par Google ([aide Android](https://support.google.com/accessibility/android/answer/7101858), [résumé]).
  - La loupe compense sans rétrécir la grille.
- **Insertion.** Respecte « glisser pose des croix en série ».
- **Coût.** M.
- **Risque.** La loupe gêne les joueurs rapides : seuil d'apparition réglable, ou désactivable.

### 8.7 Bords, motifs et contraste

- **Quoi.**
  - Bords de région épais et sombres, lignes de grille fines et claires.
  - Motif de région dans chaque univers, et mode « motifs forts ».
  - Mode contraste élevé.
  - Vérifier chaque palette avec une simulation des trois daltonismes courants pendant le développement.
- **Pourquoi c'est bon.**
  - Deux plaintes directes : des lignes trop semblables ([Star Battle Go](https://game-solver.com/star-battle-go-logic-puzzles/), [lu]), et un joueur daltonien parti chez une appli à motifs ([avis](https://mwm.ai/apps/pawdoku-logic-puzzle/6782894084), [lu]).
- **Insertion.** Les motifs sont déjà décidés ; on précise leur intégration.
- **Coût.** S à M.
- **Risque.** Des motifs trop chargés : ils doivent rester sous le contraste des pièces.

### 8.8 Boutons et sons bien placés

- **Quoi.**
  - Annuler et Refaire **loin** de la grille, gros et en bas.
  - Une option gaucher inverse la barre.
  - Trois volumes séparés : effets, ambiance, mélodie de victoire.
  - Un interrupteur pour les vibrations.
- **Pourquoi c'est bon.** Deux plaintes directes : Annuler trop près de la grille ([Star Battle Go](https://game-solver.com/star-battle-go-logic-puzzles/), [lu]), musique impossible à couper seule ([Queen Rules](https://game-solver.com/queen-rules/), [lu]).
- **Insertion.** L'annulation illimitée est déjà décidée.
- **Coût.** S.
- **Risque.** Aucun.

### 8.9 Sauvegarde blindée et code de secours

- **Quoi.**
  - L'état est enregistré **après chaque geste**, avec une écriture atomique (fichier temporaire puis
    renommage), et un numéro de version du format.
  - Un **code de secours** (un texte) exporte toute la progression pour la recopier sur un autre téléphone
    ou après une réinstallation.
- **Pourquoi c'est bon.**
  - La perte de progression après une mise à jour est l'une des plaintes les plus graves des avis ([avis Queens](https://justuseapp.com/en/app/6737204850/queens-logic-board-puzzle/reviews), [lu]).
  - Sans serveur, le code de secours est la seule sauvegarde possible.
- **Insertion.** « La progression est gardée sur l'appareil », sans compte.
- **Coût.** M. En WebAssembly, le stockage local passe par le navigateur ; sur Android, par un fichier de
  l'appli. Deux chemins à écrire.
- **Risque.** Un code trop long : le compresser.

### 8.10 Vibrations légères

- **Quoi.** 10 à 15 ms à la pose d'une pièce, deux petites à l'erreur. Jamais pour les croix.
- **Pourquoi c'est bon.** Le toucher confirme sans regarder, ce qui aide le jeu rapide.
- **Insertion.** S'ajoute aux retours visuels et sonores.
- **Coût.** M : macroquad n'a pas d'API de vibration. Il faut l'API Vibration du navigateur pour le web et un
  appel Android par JNI pour l'APK.
- **Risque.** Une dépendance de plateforme : fonction optionnelle.

### 8.11 Ambiance générative

- **Quoi.**
  - Par univers, un séquenceur lent déclenche de temps en temps des notes de la banque sur une nappe douce.
  - L'harmonie s'enrichit avec le nombre de pièces posées.
  - Coupée en Chrono, ou très discrète.
- **Pourquoi c'est bon.**
  - C'est le principe du séquenceur de *Mini Metro*, avec des plafonds de densité pour ne jamais saturer
    ([Designing Sound](https://designingsound.org/2016/02/18/the-programmed-music-of-mini-metro-interview-with-rich-vreeland-disasterpeace), [lu]).
  - C'est « l'ambiance générée simple » que le brief autorise.
- **Insertion.** Directe.
- **Coût.** M.
- **Risque.** La lassitude : désactivable, et réglée bas par défaut.

### 8.12 Les moments rares

- **Quoi.**
  - Environ une victoire sur quarante déclenche un petit événement de l'univers, jamais annoncé et sans
    récompense attachée.
  - Exemples : un bébé hérisson qui traverse, une comète, une baleine au loin dans les abysses.
- **Pourquoi c'est bon.**
  - Une surprise **inattendue** et **non conditionnelle** fait plaisir sans créer d'attente ni de calcul.
  - C'est l'inverse d'une boîte à butin : rien à gagner, juste à voir.
- **Insertion.** S'ajoute aux animations de victoire.
- **Coût.** S par univers.
- **Risque.** Aucun, si l'événement reste court.

### 8.13 Animations réduites

- **Quoi.** Un réglage qui coupe les pulsations, les secousses et les particules en gardant les retours
  essentiels (couleur, son). Sur le web, il suit la préférence du système quand elle existe.
- **Pourquoi c'est bon.** C'est de l'accessibilité de base, et un confort pour les longues sessions.
- **Insertion.** Directe.
- **Coût.** S.
- **Risque.** Aucun.

### 8.14 Zéro fuite

- **Quoi.**
  - On vérifie qu'**aucun élément d'interface ne trahit la solution** :
    - pas de barre qui progresse région par région dans l'ordre de la solution ;
    - pas de couleur de fond qui change avec les régions trouvées ;
    - pas d'animation qui « attend » une case.
  - Un compteur « pièces restantes », oui.
- **Pourquoi c'est bon.** Un joueur a signalé ce défaut chez un concurrent ([avis](https://mwm.ai/apps/pawdoku-logic-puzzle/6782894084), [lu]). Pour une
  joueuse très forte, une fuite gâche tout.
- **Insertion.** S'applique à tout, y compris au message partagé (§5.1).
- **Coût.** S, c'est une liste de vérification.
- **Risque.** Aucun.

### 8.15 Une victoire sobre et rapide

- **Quoi.**
  - L'animation de l'univers, puis les trois étoiles une à une, chacune avec son son (finie, sans erreur,
    sous le temps).
  - Puis deux gros boutons : « suivante » et « rejouer ».
  - Jamais d'enchaînement de fenêtres.
  - Un toucher saute l'animation.
- **Pourquoi c'est bon.** Le joueur rapide veut enchaîner, le débutant veut savourer : les deux sont servis.
- **Insertion.** Les trois étoiles sont décidées.
- **Coût.** S.
- **Risque.** Aucun.

---

## 9. Si je ne devais garder que dix idées

1. **Deux clés par serrure** et l'**Épreuve d'entrée** (§3.2, §3.3) : le débutant arrive à tout par la
   régularité, l'experte saute les marches. C'est la réponse directe au public double du brief.
2. **L'indice en trois temps** qui part de l'état du joueur et **répare les croix fausses** (§7.7) : enseigner
   sans donner, et ne jamais laisser une impasse invisible.
3. **Le tutoriel muet en sept gestes** avec le **fil rouge** de l'erreur qui explique (§7.5, §7.6).
4. **L'échelle T1–T7** et la mesure par rang, goulots et étapes (§7.1, §7.2) : une difficulté qui monte
   vraiment, sans trou entre Facile et Moyen.
5. **Le message partagé « parcours sans solution »** et le **Rideau** (§5.1, §5.2) : récit, équité, zéro
   fuite.
6. **Les variantes Phares, Girouettes, Monde rond, Miroir, Piquants longs, Diagonales** (§6) : de vraies
   déductions nouvelles. L'existence de placements est testée de 5×5 à 11×11, l'unicité en 8×8 et 9×9
   (et en 10×10 pour les diagonales) ; les grandes tailles du monde rond et des piquants longs restent à
   confirmer.
7. **Lucifer, l'étoile du matin**, les **Douze** et le **Livre des aurores** (§6.11, §6.12) : un nom imposé
   devenu une identité, et un mur mémorable.
8. **Le pion fantôme** (§6.14) : sans lui, trois erreurs en Lucifer sanctionnent la mémoire, pas la logique.
9. **La mélodie de la solution** et la **Boîte à musique** (§8.1, §2.8) : chaque grille a son air, avec des
   sons entièrement synthétisés.
10. **La Courtepointe** et la **patine** (§3.4, §3.5) : une collection authentique, faite des parties réelles.

**Ce que je déconseille.**

- Une monnaie à dépenser ou une boutique, même cosmétique : elle fait « free-to-play ».
- Des titres en mots (six traductions) : préférer les insignes.
- Les soleils et lunes (§6.9).
- Toute notification de série ou message culpabilisant.

---

## Sources

**Lues [lu].**

- Wordle, Josh Wardle à la GDC : <https://www.gamedeveloper.com/marketing/josh-wardle-reflects-on-the-the-unconventional-road-to-wordle-s-success>
- Zach Gage, *How Zach Gage is Revolutionizing Classic Games* : <https://hey.gg/blog/zachgage>
- Zach Gage sur Pile-Up Poker et les dark patterns : <https://sixcolors.com/post/2024/08/interview-game-developer-zach-gage-on-pile-up-poker-and-resisting-dark-patterns/>
- Zach Gage sur Puzzmo : <https://www.gamedeveloper.com/design/puzzmo-co-creator-zach-gage-on-building-newspaper-games-that-can-last-forever>
- Zach Gage sur les séries (Axios) : <https://www.axios.com/snapping-wordle-streak-e1eeb55d-e268-4e81-81a0-a8e36726276b.html>
- *Good Sudoku* (Vice) : <https://www.vice.com/en/article/good-sudoku-is-making-me-good-at-sudoku>
- *Good Sudoku is a Roguelike* : <https://medium.com/from-the-aether/good-sudoku-is-a-roguelike-11dcc2e92baa>
- *Good Sudoku* (MacStories) : <https://www.macstories.net/reviews/game-day-good-sudoku/>
- *Good Sudoku* (Pocket Gamer) : <https://www.pocketgamer.com/articles/083617/good-sudoku-aims-to-achieve-the-impossible-by-teaching-me-how-to-play-and-enjoy-sudoku/>
- Mini Metro, musique programmée : <https://designingsound.org/2016/02/18/the-programmed-music-of-mini-metro-interview-with-rich-vreeland-disasterpeace>
- Peggle Blast, synthèse en temps réel : <https://www.audiogang.org/realtime-synthesis-for-sound-creation-in-peggle-blast/>
- Lichess Puzzle Storm : <https://lichess.org/page/storm>
- Puzzledorf, rythme de la difficulté : <https://www.moddb.com/tutorials/reflections-on-difficulty-pacing-in-puzzledorf>
- Courbes de difficulté fractales : <https://www.gamedeveloper.com/design/doing-difficulty-right-fractal-curves>
- Solveur Queens sans retour arrière, règles : <https://mspiegel.github.io/queens-without-backtracking/QUEENS.html>
- Solveur Queens sans retour arrière, heuristiques : <https://mspiegel.github.io/queens-without-backtracking/HEURISTICS.html>
- Krazydad, techniques avancées : <https://krazydad.com/twonottouch/adv_tutorial>
- Krazydad, guide de base : <https://krazydad.com/how-to-solve-star-battle>
- GMPuzzles, règles et histoire du Star Battle : <https://www.gmpuzzles.com/blog/?p=350>
- Fil Hacker News sur Queens : <https://hn.svelte.dev/item/44275900>
- Avis Queens (20 avis) : <https://justuseapp.com/en/app/6737204850/queens-logic-board-puzzle/reviews>
- Avis *Queen Rules* : <https://game-solver.com/queen-rules/>
- Avis *Star Battle Go* : <https://game-solver.com/star-battle-go-logic-puzzles/>
- Avis de l'appli à loutres : <https://mwm.ai/apps/pawdoku-logic-puzzle/6782894084>
- Pourquoi collectionne-t-on des objets virtuels : <https://www.psychologyofgames.com/2019/12/why-do-people-collect-virtual-items/>
- Lumines Remastered (GamesBeat) : <https://gamesbeat.com/lumines-remastered-review-a-classic-puzzler-rough-around-the-edges/>
- macroquad, `PlaySoundParams` : <https://docs.rs/macroquad/latest/macroquad/audio/struct.PlaySoundParams.html>

**Vues en résumé de recherche seulement [résumé].**

- Koster, *Theory of Fun*, 10 ans après : <https://www.raphkoster.com/wp-content/uploads/2026/07/Theory-of-Fun-10-Years-Later.pdf>
- Effet de surjustification : <https://en.wikipedia.org/wiki/Overjustification_effect>
- Série de Duolingo : <https://blog.duolingo.com/how-duolingo-streak-builds-habit>
- *Designing Monument Valley*, GDC : <https://gdcvault.com/play/1020878/Designing-Monument-Valley-Less-Game>
- *Juice it or lose it*, GDC : <https://gdcvault.com/play/1016487/>
- *The Witness* (Engadget) : <https://www.engadget.com/2014/06/12/the-witness-and-the-joy-of-intuition/>
- Puzzle Rush, Chess.com : <https://www.chess.com/news/view/puzzle-rush-chess-coms-new-addictive-feature>
- Médailles et temps limites d'un picross indépendant : <https://altego.itch.io/hono/devlog/452494/important-update-informations-adding-medals-and-change-time-limits>
- Mots croisés du New York Times : <https://wikiwand.com/en/New_York_Times_crossword_puzzle>
- Nikoli, grilles faites main : <https://www.nikoli.co.jp/en/?p=24258>
- *Tint* et les motifs pour daltoniens : <https://assistivetechnologyblog.com/puzzle-game-tint-combines-colors-and-patterns-for-color-blind-players>
- Cibles tactiles Android : <https://support.google.com/accessibility/android/answer/7101858>
- Karplus-Strong : <https://ccrma.stanford.edu/~jos/pasp/Karplus_Strong_Algorithm.html>
- Star Battle avancé, variante torique (UK Puzzles) : <https://www.ukpuzzles.org/ukpl/library/Advanced%20Star%20Battle%20IB%202023.pdf>
