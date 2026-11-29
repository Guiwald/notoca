# Dossier de Game Design & Brainstorming — Puzzle de Régions Original

---

## Synthèse de la recherche préalable

Avant de proposer des pistes concrètes, une recherche approfondie sur le genre, les retours joueurs, le design de puzzles logiques, la progression non monétisée et les grands classiques de l'habillage mobile fait ressortir quatre leçons structurantes.

### 1. Le genre *Star Battle* / *Queens* : ce que les joueurs aiment et ce qui les fait partir
Créé par le Néerlandais Hans Eendebak pour le *World Puzzle Championship* 2003 ([GMPuzzles](https://www.gmpuzzles.com/)), popularisé auprès du grand public par *Queens* sur LinkedIn et décliné en applis mobiles (dont plusieurs thématisées autour des chats comme *Catdoku Queens*, *Meowjesty* ou *Chat Queens*), le genre suscite des réactions très constantes dans les avis joueurs :
* **Ce qui attache durablement** : la pureté logique (zéro hasard, solution unique), la brièveté satisfaisante du rituel quotidien, les moments « Eurêka ! » lorsqu'une contrainte cachée débloque la grille, et la rivalité amicale via le partage de temps.
* **Ce qui lasse** : le « ménage » répétitif des croix autour des pièces (surtout si le geste tactile accroche), la monotonie visuelle d'une grille à l'autre, et le sentiment de refaire sans cesse les mêmes déductions élémentaires.
* **Ce qui fait abandonner** : le **« mur de difficulté »** (analogue au *Sudoku Wall* décrit par Zach Gage) — quand les grilles exigent des déductions d'ensembles que le jeu n'a jamais enseignées, donnant l'impression de devoir deviner —, ainsi que l'anxiété des séries punitives qui transforment un jeu relaxant en corvée (sans parler de la publicité, absente ici).

### 2. Design de puzzles logiques : enseigner plutôt que bloquer
* ***Good Sudoku* (Zach Gage & Jack Schlesinger, [playgoodsudoku.com](https://www.playgoodsudoku.com/), [stfj.net](http://www.stfj.net/))** : plutôt que des niveaux arbitraires, un solveur humain en arrière-plan classe les grilles par **techniques logiques** et transforme l'indice en outil pédagogique qui nomme et montre le motif au lieu de donner la réponse.
* **Nikoli & Maki Kaji ([nikoli.co.jp](https://www.nikoli.co.jp/))** : radicalité de règles explicables en 30 secondes, **loi sacrée de la solution unique**, et idée que chaque grille est une *conversation ludique* avec le joueur (incluant une esthétique visuelle soignée et parfois symétrique des régions).
* **Pédagogie sans texte** : *The Witness* (Jonathan Blow), *Patrick's Parabox* (Patrick Traynor, GDC 2024, [GDC Vault](https://www.gdcvault.com/)) et la structure en 4 temps *Kishōtenketsu* (Introduction, Développement, Renversement, Résolution — popularisée par Koichi Hayashida chez Nintendo) montrent qu'on enseigne une règle bien mieux par une micro-grille isolée où l'erreur explique la règle que par une boîte de texte.

### 3. Progression et cosmétiques durables sans monétisation
D'après la **Théorie de l'autodétermination** (*Self-Determination Theory*, Deci & Ryan) et la célèbre expérience du cube Soma d'Edward Deci (effet de surjustification), attacher une pression extrinsèque (séries punitives, grind forcé) à un puzzle intrinsèquement plaisant détruit le plaisir de jouer. Sans monétisation, la méta-progression devient durable lorsqu'elle nourrit trois besoins :
* **Compétence** : les cosmétiques rares reflètent une maîtrise intellectuelle acquise, pas du temps brûlé.
* **Autonomie** : le joueur choisit ses récompenses et compose son propre habillage.
* **Lien social** : le partage crée une conversation bienveillante sans écraser les moins rapides (philosophie du [*Puzzmo Manifesto*](https://www.puzzmo.com/manifesto) : *« le jeu comme une grande respiration »*).

Sur la durée, les meilleurs puzzles combinent la **collection visuelle affective** (*Two Dots* et ses cartes postales), la **variété horizontale** (*Flow Free* et ses variantes structurelles) et une **profondeur systémique sur plusieurs mois** (*Threes!* d'Asher Vollmer).

### 4. Habillage, *game feel* et lisibilité
* **Esthétique & identité** : *Monument Valley* (Ken Wong, GDC *« Designing Monument Valley: Less Game, More Experience »*, [GDC Vault](https://www.gdcvault.com/)) vise que chaque écran mérite d'être encadré ; *Alto* fait vivre des palettes atmosphériques.
* **Audio génératif** : *Mini Metro* (Rich Vreeland / Disasterpeace, [Designing Sound](https://designingsound.org/2016/02/18/the-programmed-music-of-mini-metro-interview-with-rich-vreeland-disasterpeace/)) montre que des sons synthétisés sur une gamme pentatonique liée aux actions apaisent la tension et rendent chaque geste musical sans jamais lasser.
* **Tactilité et accessibilité** : le *juice* subtil (Martin Jonasson & Petri Purho, *Juice It or Lose It*, GDC Europe 2012 ; Steve Swink, *Game Feel*) donne du poids aux gestes sans ralentir les experts. Enfin, l'accessibilité daltonienne impose des palettes calibrées en luminance (**[Okabe-Ito](https://jfly.uni-koeln.de/color/)** et **[Paul Tol](https://sronpersonalpages.nl/~pault/)**) couplées au **double encodage** (couleur + motif + épaisseur de bordure).

---

## 1. Nom du jeu (5 propositions)

Toutes les propositions ci-dessous ont été vérifiées pour éviter toute collision avec des jeux existants du genre (*Queens*, *Crowns*, *Star Battle*, *Two Not Touch*, *Parks*, *Solva*, *Kadra*, *Isola*), n'utilisent **que des lettres natives aux 6 alphabets** (français, italien, anglais, valencien, castillan, irlandais/gaeilge — aucun `k`, `w`, `y`, `h`, `j`, ni `c/g` doux ambigu, ni `u` divergent entre français et anglais) et restent totalement indépendantes d'un univers unique.

### 1.1 **Notoca**
* **Description** : Mot-valise rythmé de 3 syllabes inspiré de « ne touche pas » (*no toca* en castillan et valencien, *non tocca* en italien), évoquant directement la règle signature du jeu sans l'enfermer dans un thème.
* **Sens & sonorité** : `no-to-ca` se prononce à l'identique dans les 6 langues (`c` dur `/k/` devant `a`, y compris en gaeilge). Son rythme en syllabes ouvertes évoque naturellement les grands noms abstraits du puzzle (*Nikoli*, *Sudoku*, *Kami*) avec une touche espiègle et chaleureuse.
* **Pourquoi c'est du bon game design** : Zach Gage parle de *« lisibilité dans le métro »* ([stfj.net](http://www.stfj.net/)) : un titre qui condense la règle centrale en un mot mémorable agit déjà comme premier indice mental avant même d'ouvrir le jeu.
* **Intégration** : Convient aussi bien à l'humour des Hérissons qu'à la sobriété de l'univers Géométrique et au partage WhatsApp (`Notoca #142`).
* **Coût** : `S`.
* **Risque** : Peut sembler un peu littéral ou familier à l'oreille d'un locuteur castillan/valencien ; existence mineure d'un petit créateur indépendant nommé *Notoka Pixel* (orthographe différente, autre genre).

### 1.2 **Intacta**
* **Description** : Issu du latin *intactus* (« non touché », « intact »), le nom joue sur un double sens élégant : aucune pièce ne se touche jamais, et la grille résolue sans erreur reste « intacte ».
* **Sens & sonorité** : `in-tac-ta` est limpide et transparent dans les 6 langues (FR *intacte*, IT *intatta*, EN *intact*, VA/ES *intacta*, phonétique régulière en gaeilge). Registre sobre, raffiné, intemporel.
* **Pourquoi c'est du bon game design** : Double ancrage sémantique entre la mécanique centrale (zéro contact) et l'objectif de maîtrise (la 2e étoile « sans erreur »), dans la lignée de titres évocateurs et épurés comme *Monument Valley* ou *Threes!*.
* **Intégration** : S'accorde particulièrement bien avec l'esthétique vectorielle soignée, les modes Expert et Lucifer, et la signature des cartes de profil.
* **Coût** : `S`.
* **Risque** : Ton légèrement sérieux/architectural qui contraste un peu avec le côté mignon des Hérissons ; homonymie hors genre (marque agricole *Intacta* et un shoot'em up Steam nommé *Lux Intacta*).

### 1.3 **Aparta**
* **Description** : Ancré dans la famille romane et anglaise de la séparation (*à part* en français, *a parte* en italien, *apart* en anglais, et l'impératif *aparta* = « tiens à distance / écarte » en valencien et castillan).
* **Sens & sonorité** : `a-par-ta`, 3 syllabes claires avec accent tonique naturel sur la deuxième, prononciation quasi identique de Dublin à Valence et de Paris à Rome. Aucune collision détectée avec un jeu de logique existant.
* **Pourquoi c'est du bon game design** : Nom court, verbal et dynamique qui traduit l'action cognitive du joueur (mettre chaque pièce à part sur son territoire) sans dépendre d'aucun décor.
* **Intégration** : Très lisible sur icône Android et dans un en-tête WhatsApp compact (`Aparta #142`).
* **Coût** : `S`.
* **Risque** : En espagnol, *aparta* est parfois employé pour décrire des puzzles de blocs coulissants (« écarter des blocs ») ; un logo montrant une grille colorée lève aussitôt l'ambiguïté.

### 1.4 **Enclava**
* **Description** : Dérivé d'*enclave* — mot partagé par le français, l'anglais, l'italien, le castillan et le valencien — qui désigne à la fois une région isolée dans une carte et le refuge individuel de chaque pièce.
* **Sens & sonorité** : `en-cla-va`, noble, équilibré, facilement prononçable dans les 6 langues (seule légère nuance : le `en` nasal en français face au `/en/` oral ailleurs, sans gêne aucune).
* **Pourquoi c'est du bon game design** : Met en avant le second pilier identitaire du genre — les **régions colorées** —, différenciant immédiatement le jeu d'un simple puzzle de dames ou d'étoiles.
* **Intégration** : Donne une unité poétique à tous les univers (chaque univers devient un type d'enclaves : clairières, secteurs orbitaux, îlots maritimes, bassins zen).
* **Coût** : `S`.
* **Risque** : Proximité lexicale avec un ancien jeu d'action-RPG (*Enclave*, 2002) et une micronation anecdotique ; tonalité un peu plus grave/stratégique.

### 1.5 **Separo**
* **Description** : De la racine latine *separare* (« je sépare » en italien, valencien et castillan ; transparent en français et en anglais), résumant d'un mot l'acte de cloisonner et d'isoler chaque pièce.
* **Sens & sonorité** : `se-pa-ro`, finale en `-o` vive et chaleureuse, articulation fluide et identique dans les 6 langues (zéro groupe consonantique difficile en gaeilge). Aucune appli de puzzle homonyme recensée.
* **Pourquoi c'est du bon game design** : Clarté immédiate et mémorisation instantanée ; un verbe à la première personne crée un lien direct d'agentivité avec le joueur (principe d'Autonomie de la SDT).
* **Intégration** : Passe-partout, facile à habiller typographiquement selon l'univers actif (traits arrondis pour les Hérissons, géométrie Bauhaus pour l'univers Géométrique).
* **Coût** : `S`.
* **Risque** : Peut paraître un peu utilitaire ou clinique si l'identité typographique et les couleurs d'accueil ne sont pas chaleureuses.

---

## 2. Univers (7 univers interchangeables)

Chaque univers est pensé **nativement pour Rust + macroquad** (primitives vectorielles, arcs, dégradés, ombres douces, particules, shaders simples) et pour la **synthèse sonore par le code** (aucune image ni piste audio enregistrée). Tous garantissent le double encodage daltonien (palette calibrée + motifs discrets par région).

### 2.1 **Clairière aux Hérissons** *(idée du propriétaire — Univers de départ #1)*
* **Description** : Les pièces sont de petits hérissons vectoriels en demi-lune (museau pointu, éventail d'épines rayonnantes, deux yeux expressifs) posés sur des parcelles de sous-bois (mousse, feuilles mortes, fougères, trèfle, terre de sentier) ornées de micro-motifs végétaux. **Pourquoi ils ne se touchent pas** : leurs piquants ! Deux hérissons voisins se piqueraient immédiatement.
  * *Palette* : forêt d'automne douce à contrastes de luminance calibrés (vert mousse, ocre miel, terre cuite, sauge pâle, bleu ardoise, brun noisette, crème bouleau).
  * *Sons synthétisés* : pizzicati boisés doux (Karplus-Strong / triangle filtré) pour la pose, léger bruissement de feuilles sèches (bruit rose filtré court) pour les croix, petit « couic » ascendant (glide sinusoïdal rapide) lors d'une erreur où le hérisson se met en boule.
  * *Animation de victoire* : les hérissons se déroulent, agitent leurs petites pattes en cadence et des feuilles vectorielles tourbillonnent sur la grille.
  * *Variantes de pièces* : hérisson à chapeau-gland, hérisson neige (albinos), hérisson portant une pomme ou un champignon sur les piquants, hérisson à lunettes d'aviateur (Chrono).
* **Pourquoi c'est du bon game design** : C'est de la **cosmétique sémantique** (principe issu des travaux sur la pédagogie implicite et la SDT) : les épines expliquent visuellement et intuitivement la règle d'exclusion des 8 voisins sans un seul mot, idéal pour le développeur débutant.
* **Intégration** : Univers par défaut du tutoriel sans texte ; rend la première impression chaleureuse et personnelle pour la famille.
* **Coût / faisabilité vectorielle** : `M` (cercles, ellipses, triangles radiaux d'épines et micro-animations simples).
* **Risque** : *Lisibilité* sur les grilles 10×10 et 11×11 — si les épines sont trop nombreuses et fines, la silhouette devient bruitée. Mitigation : passer automatiquement à un dessin simplifié à 7–9 épines épaisses au-delà de 9×9.

### 2.2 **Atelier Géométrique** *(idée du propriétaire — Univers de départ #2)*
* **Description** : Un univers purement graphique inspiré du Bauhaus, d'origami et de *Monument Valley* : les pièces sont des gemmes/polyèdres plats à facettes nettes et ombre portée douce, posées sur des régions d'aplats architecturaux doublés de trames fines (diagonales, pois, grilles, chevrons). **Pourquoi elles ne se touchent pas** : tension de composition et répulsion magnétique — chaque pièce irradie un fin cadre d'équilibre qui exige son espace blanc.
  * *Palette* : directement dérivée des palettes [Paul Tol](https://sronpersonalpages.nl/~pault/) et [Okabe-Ito](https://jfly.uni-koeln.de/color/) sur fond papier ivoire mat (avec variante nuit ardoise déblocable).
  * *Sons synthétisés* : marimba pur (sinusoïde + harmonique courte) sur gamme pentatonique majeure à la *Mini Metro* ([Designing Sound](https://designingsound.org/2016/02/18/the-programmed-music-of-mini-metro-interview-with-rich-vreeland-disasterpeace/)), clic sec d'horlogerie pour les croix.
  * *Animation de victoire* : onde concentrique depuis la dernière pièce, rotation synchrone de 90° en cascade sur un arpège pentatonique ascendant.
  * *Variantes de pièces* : losange facetté, anneau concentrique, prisme triangulaire, étoile concave à 4 pointes, polyèdre doré.
* **Pourquoi c'est du bon game design** : Applique le principe *« Inner Complexity, Outer Simplicity »* (*Mini Metro*, *Threes!*) et offre dès le premier lancement un outil de lecture ultra-rapide pour la joueuse experte qui privilégie le contraste maximal au figuratif.
* **Intégration** : Disponible immédiatement au démarrage aux côtés des Hérissons ; sert de référence de contraste pour tester toutes les tailles jusqu'à 11×11.
* **Coût / faisabilité vectorielle** : `S` (100 % primitives géométriques macroquad, coût minimal).
* **Risque** : *Lassitude / froideur* si cet univers était seul — parfaitement compensé par la coexistence avec les univers vivants.

### 2.3 **Serre aux Cactus** *(1er univers à débloquer — très tôt !)*
* **Description** : Les pièces sont de petits cactus en pot de terre cuite (saguaro miniature, cactus boule, figuier de Barbarie) composés de capsules arrondies et de petits traits d'épines, répartis dans des bacs de sable et d'azulejos aux motifs gravés (vagues de dunes, galets, losanges d'argile). **Pourquoi ils ne se touchent pas** : leurs épines s'accrocheraient et leurs racines se disputeraient l'eau rare du désert.
  * *Palette* : solaire méditerranéenne et désertique inspirée d'*Alto's Odyssey* (terre cuite, sable chaud, turquoise oasis, vert agave, rose figue, ocre doré, lavande crépuscule).
  * *Sons synthétisés* : percussion en terre cuite creuse (filtre passe-bande court), note de goutte d'eau cristalline (balayage sinusoïdal ascendant bref) à la pose, léger grain de sable filtré pour les croix.
  * *Animation de victoire* : une fleur rose ou jaune éclot en vague rythmée au sommet de chaque cactus, projetant quelques pétales vectoriels.
  * *Variantes de pièces* : saguaro fleuri, cactus boule doré, rosette succulente, pot azulejo bleu (clin d'œil à Valence).
* **Pourquoi c'est du bon game design** : Offrir un déblocage rapide et joyeux dans la première demi-heure crée un premier pic de découverte qui révèle le potentiel de la collection (principe d'accroche bienveillante de *Two Dots*).
* **Intégration** : Premier univers débloqué (12 étoiles, soit 4–6 grilles Faciles) ; facile à rendre en vectoriel, crée un contraste chromatique chaud immédiat avec la forêt et le Bauhaus.
* **Coût / faisabilité vectorielle** : `S` (rectangles arrondis, cercles, segments courts d'épines et pétales triangulaires).
* **Risque** : *Redondance thématique* avec les piquants des Hérissons — évitée en misant sur l'ambiance solaire/minérale et l'éclosion florale à la victoire.

### 2.4 **Flotte Orbitale** *(idée du propriétaire — Univers #4)*
* **Description** : Les pièces sont des vaisseaux spatiaux vectoriels épurés (navette delta, sonde, croiseur minimaliste) cerclés d'un discret anneau de bouclier, déployés sur une carte tactique de secteurs nébuleux aux frontières lumineuses et motifs de coordonnées orbitales. **Pourquoi ils ne se touchent pas** : périmètre de sécurité gravitationnel — deux vaisseaux adjacents déclenchent une alerte de proximité orbitale (arc rouge bref en cas d'erreur).
  * *Palette* : mode nuit tactique très lisible (bleu spatial profond, cyan, ambre, corail doux, menthe, lilas nébuleuse, or stellaire).
  * *Sons synthétisés* : pings sonar harmoniques (sinusoïde + court écho synthétique), impulsion radar FM feutrée pour les croix, basse douce et feutrée en cas d'alerte de collision.
  * *Animation de victoire* : tous les réacteurs s'allument (particules vectorielles) et la flotte passe en hyperespace d'un seul élan synchronisé.
  * *Variantes de pièces* : chasseur delta, sonde à panneaux solaires, soucoupe rétro, vaisseau amiral bi-réacteur, intercepteur supersonique (Chrono).
* **Pourquoi c'est du bon game design** : Un mode sombre natif intégré comme univers narratif (et pas seulement comme interrupteur technique) augmente le confort de jeu nocturne tout en renouvelant radicalement la perception visuelle des grilles (*semantic skinning*).
* **Intégration** : Déblocable vers ~45 étoiles (ou fin du chapitre 3 de n'importe quelle difficulté), répondant à l'envie d'un thème science-fiction propre dès le milieu de parcours.
* **Coût / faisabilité vectorielle** : `M` (polygones nets + halo radial/shader léger pour les boucliers et traînées).
* **Risque** : *Lisibilité / fatigue oculaire* si les nébuleuses sont trop saturées sur fond noir. Mitigation : fond bleu-nuit désaturé (jamais noir pur `#000`) et régions pastel à contraste doux.

### 2.5 **Archipel des Phares** *(Univers #5)*
* **Description** : Inspiré des cartes marines anciennes, les pièces sont de petits phares stylisés vus en légère plongée, dotés d'un fin faisceau lumineux conique, posés sur des zones maritimes aux motifs cartographiques (courbes bathymétriques, vaguelettes, points de sonde, courants). **Pourquoi ils ne se touchent pas** : deux phares voisins s'éblouiraient et tromperaient les navires ; chacun doit éclairer son propre secteur côtier.
  * *Palette* : carte nautique vintage (parchemin doux, bleu Prusse, turquoise lagon, rouge balise adouci, sable, gris brume, vert écume).
  * *Sons synthétisés* : tintement de cloche marine (synthèse additive légèrement inharmonique), clapotis filtré bref pour les croix, corne de brume grave et très douce sur erreur.
  * *Animation de victoire* : tous les faisceaux pivotent ensemble pour balayer la carte et illuminer les bordures des régions d'un trait doré.
  * *Variantes de pièces* : phare rayé classique, tour de pierre celte (clin d'œil discret à l'Irlande), bouée-cloche, lanterne de port.
* **Pourquoi c'est du bon game design** : Renforce l'imaginaire cartographique des régions (à la manière des cartes de *Mini Metro*) et crée une métaphore lumineuse limpide pour la couverture ligne/colonne/région.
* **Intégration** : Déblocage à double voie — **Palier 3 du Mode Chrono** *ou* **90 étoiles** — pour récompenser le Chrono sans jamais priver le joueur contemplatif.
* **Coût / faisabilité vectorielle** : `M` (cylindres/cercles, cônes semi-transparents, motifs sinusoïdaux de vagues).
* **Risque** : *Lisibilité* si les faisceaux animés bougent pendant la réflexion. Mitigation : faisceaux fixes et très discrets pendant le jeu, animation de rotation réservée à la pose et à la victoire.

### 2.6 **Lanterne & Lucioles** *(Univers #6)*
* **Description** : Un jardin nocturne japonais où les pièces sont des lanternes de papier *tōrō* et des lucioles au halo doré, posées sur des bassins et dalles de pierre aux motifs de gravier ratissé et d'ondes *seigaiha*. **Pourquoi elles ne se touchent pas** : principe japonais du *ma* (l'intervalle de vide qui laisse respirer chaque élément) et crainte d'effaroucher les lucioles voisines.
  * *Palette* : nocturne feutrée et apaisante (indigo encre, céladon, prune, vermillon sourd, gris galet, papier washi chaud, ambre).
  * *Sons synthétisés* : koto / carillon de bambou sur gamme pentatonique japonaise *Hirajōshi* douce, coup sec de bambou creux (*shishi-odoshi*) quand une région est complétée.
  * *Animation de victoire* : des lucioles vectorielles s'élèvent doucement de chaque lanterne en dérivant vers le haut de l'écran sur un accord suspendu.
  * *Variantes de pièces* : lanterne papier ronde, lanterne pierre *tōrō*, luciole dorée, fleur de lotus lumineuse.
* **Pourquoi c'est du bon game design** : Rend hommage à la tradition *Nikoli* ([nikoli.co.jp](https://www.nikoli.co.jp/)) et offre un habillage méditatif idéal pour décompresser sur les longues grilles de fin de journée, nourrissant le plaisir durable sans stimulation excessive.
* **Intégration** : Débloqué en ouvrant la difficulté **Expert** *ou* en cumulant **14 Défis du jour** — récompense aussi bien l'assiduité quotidienne que la montée en difficulté.
* **Coût / faisabilité vectorielle** : `M` (dégradés radiaux doux pour les halos, motifs *seigaiha* en arcs répétitifs).
* **Risque** : *Lisibilité* des croix sur fond sombre — utiliser des croix fines couleur papier ivoire à faible opacité, bien distinctes du halo chaud des lanternes.

### 2.7 **Forge d'Obsidienne** *(Univers #7 — Prestige Lucifer)*
* **Description** : Un atelier d'alchimie minérale et de vitrail sobre (jamais gore ni kitsch) : les pièces sont des cristaux de braise incandescents posés sur des dalles volcaniques et vitraux géométriques gravés de glyphes fins. **Pourquoi ils ne se touchent pas** : instabilité réactive — deux cristaux adjacents déclenchent une réaction en chaîne (étincelles vives et fissure momentanée en cas d'erreur).
  * *Palette* : contrastes nobles de vitrail sombre (obsidienne, ardoise bleutée, ambre fondu, grenat, cuivre oxydé, turquoise profond, or mat), strictement validée pour rester lisible en 11×11.
  * *Sons synthétisés* : tintement de cristal et enclume feutrée (synthèse FM claire), léger crépitement de braise pour les croix, grondement grave bref sur erreur.
  * *Animation de victoire* : effet *kintsugi* — une vague d'or lumineux coule le long de toutes les bordures de régions pendant que les cristaux s'alignent en constellation.
  * *Variantes de pièces* : cristal d'obsidienne, flamme géométrique, astrolabe doré, **Sceau de Lucifer** (trophée ultime).
* **Pourquoi c'est du bon game design** : Selon la SDT, un cosmétique non monétisé devient un symbole durable de **Compétence** lorsqu'il incarne un exploit mémorable (*« j'ai vaincu Lucifer »*).
* **Intégration** : Débloqué dès la **première victoire en mode Lucifer** (ses variantes de pièces suivantes s'obtiennent en avançant dans le Panthéon de Lucifer).
* **Coût / faisabilité vectorielle** : `M` à `L` (polygones cristallins, particules d'étincelles et animation d'or le long des segments de bordure).
* **Risque** : *Frustration / injustice* pour le joueur débutant qui craindrait de ne jamais le voir — mitigé en le rendant visible en aperçu dans la vitrine et en gardant 6 autres univers pleinement accessibles sans Lucifer.

### Synthèse de l'ordre d'accès aux univers

| Rang | Univers | Accès / Condition de déblocage | Rôle dans le rythme |
| :---: | :--- | :--- | :--- |
| **1** | **Clairière aux Hérissons** | **Débloqué dès le début** | Accueil chaleureux, règle « piquants » intuitive |
| **2** | **Atelier Géométrique** | **Débloqué dès le début** | Clarté maximale immédiate pour l'experte rapide |
| **3** | **Serre aux Cactus** | **12 étoiles** (~4–6 grilles) | Premier cadeau rapide, révèle la richesse du jeu |
| **4** | **Flotte Orbitale** | **45 étoiles** (ou 1 chapitre fini) | Premier univers sombre / sci-fi |
| **5** | **Archipel des Phares** | **Palier Chrono 3** *ou* **90 étoiles** | Valorise le Mode Chrono sans forcer |
| **6** | **Lanterne & Lucioles** | **Accès Expert** *ou* **14 Défis du jour** | Valorise la fidélité sereine ou la maîtrise |
| **7** | **Forge d'Obsidienne** | **1re victoire en Lucifer** | Trophée prestigieux et mémorable |

---

## 3. Progression et déblocages

L'enjeu central est de **récompenser aussi bien le développeur débutant** (qui progresse doucement en Facile/Moyen) **que la joueuse experte et rapide** (qui vise l'or, le Chrono et Lucifer), sans jamais créer de frustration ni de *grind*.

### 3.1 Double Piste : Étoiles d'Exploration & Trophées d'Éclat
* **Description** : Les **étoiles** (1 : finie, 2 : sans erreur, 3 : sous le temps cible) débloquent tout le contenu majeur — univers 3 à 6, variantes de pièces standards, palettes alternatives et accès à Expert. Les **médailles d'or**, **paliers Chrono** et **victoires Lucifer** débloquent en parallèle des **cosmétiques de prestige** (variantes dorées/cinétiques, effets de victoire rares, bordures de profil, univers Forge d'Obsidienne).
* **Pourquoi c'est du bon game design** : La [Théorie de l'autodétermination (Deci & Ryan)](https://www.puzzmo.com/manifesto) montre que les récompenses doivent soutenir la **Compétence** sans créer d'impasse : finir une grille rapporte toujours au moins 1 étoile (progrès garanti pour le débutant), tandis que le plafond de prestige reste très haut pour l'experte.
* **Intégration** : S'appuie directement sur les 3 étoiles et les médailles de temps déjà décidées dans le brief, sans ajouter de monnaie artificielle.
* **Coût** : `S`.
* **Risque** : *Injustice* si les seuils d'étoiles exigeaient d'avoir 3 étoiles partout. Mitigation : calibrer les déblocages majeurs sur ~55–65 % des étoiles disponibles (donc atteignables à 1–2 étoiles par grille).

### 3.2 L'Atelier au Choix (« Éclats d'Atelier »)
* **Description** : Plutôt qu'une file linéaire subie, tous les paliers d'étoiles (au début toutes les 6 étoiles, puis toutes les 12–15 étoiles) octroient un **Éclat d'Atelier** que le joueur dépense librement pour choisir la prochaine variante de pièce, palette alternative (ex. mode nuit de l'univers Géométrique, automne/printemps des Hérissons) ou effet de victoire qui lui fait envie.
* **Pourquoi c'est du bon game design** : Renforce massivement l'**Autonomie** (pilier SDT) et transforme la progression en personnalisation créative plutôt qu'en liste de corvées imposées.
* **Intégration** : Zéro boutique, zéro achat, uniquement des jetons gagnés par les étoiles de campagne et les défis du jour.
* **Coût** : `S`.
* **Risque** : *Lassitude* si le joueur accumule des éclats sans savoir quoi en faire en fin de partie. Mitigation : prévoir ~30–40 éléments légers à coder (palettes + variantes vectorielles + effets de particules) bien étalés.

### 3.3 Vitrine en « Album de Cartes Postales » (Comment montrer la collection)
* **Description** : La collection s'affiche comme un **carnet illustré** (inspiré des cartes postales de *Two Dots*) : chaque univers est une grande carte vectorielle animée (un hérisson dans sa clairière, un phare dans la brume…) ; toucher la carte la retourne pour montrer ses variantes de pièces, palettes et effets. Les éléments verrouillés apparaissent en **silhouette grisée élégante** avec leur condition claire inscrite dessous (ex. *« 5 grilles Difficiles sans erreur »*).
* **Pourquoi c'est du bon game design** : L'effet Zeigarnik sain (voir des silhouettes désirables et savoir exactement comment les obtenir) nourrit la curiosité intrinsèque sans aucune pression temporelle ni hasard de *lootbox*.
* **Intégration** : Tout est rendu par les mêmes fonctions vectorielles macroquad que le jeu (aucun asset supplémentaire à dessiner).
* **Coût** : `M`.
* **Risque** : *Encombrement de l'interface* sur petit écran portrait — limiter à une grande carte par vue avec balayage horizontal fluide.

### 3.4 Carnet des Techniques & Carte de Profil Familiale
* **Description** : Le jeu maintient un **Carnet de Maîtrise** inspiré de [*Good Sudoku*](https://www.playgoodsudoku.com/) : chaque technique logique (du voisinage simple jusqu'aux chaînes alternées) s'allume et se tamponne dès que le joueur résout sans indice une grille qui l'exigeait. Le joueur assemble aussi une **Carte de Profil** locale (pièce préférée + fond d'univers + titre gagné, ex. *Apprenti des Bois*, *Compas d'Or*, *Dompteur de Piquants*, *Vainqueur de Lucifer*).
* **Pourquoi c'est du bon game design** : Rend visible la progression intellectuelle réelle — pas seulement un compteur de niveaux —, ce qui gratifie énormément le débutant qui voit ses compétences s'étoffer et valide la virtuosité de l'experte.
* **Intégration** : Alimenté directement par le solveur humain déjà prévu pour classer les grilles ; la pièce/titre choisi personnalise aussi l'en-tête du message WhatsApp du Défi du jour.
* **Coût** : `M`.
* **Risque** : *Frustration* si le carnet paraît trop théorique — utiliser des noms de techniques courts et imagés accompagnés d'un mini-schéma vectoriel (3×3 ou 4×4) plutôt que du jargon mathématique.

### 3.5 Mode « Atelier Libre » (Mix & Match d'Univers)
* **Description** : Dès que le joueur a débloqué au moins 3 univers et complété un chapitre avec deux d'entre eux, il débloque la possibilité de **croiser les couches** : par exemple, jouer avec les *pièces Hérissons*, sur la *palette nocturne Lanterne*, avec les *sons marimba* et l'*animation kintsugi*.
* **Pourquoi c'est du bon game design** : Explosion combinatoire de l'expression personnelle (Autonomie SDT) à coût de développement quasi nul, prolongeant la fraîcheur du jeu sur des mois.
* **Intégration** : L'architecture des univers en Rust est naturellement modulaire (`PieceRenderer`, `RegionPalette`, `AudioTheme`, `VictoryEffect`), ce qui rend le mixage immédiat.
* **Coût** : `S`.
* **Risque** : *Lisibilité* si une pièce sombre se retrouve sur une palette sombre. Mitigation : chaque pièce possède un discret contour contrasté adaptatif (clair sur fond sombre, sombre sur fond clair).

---

## 4. Mode Chrono

Le Mode Chrono doit offrir l'adrénaline recherchée par la joueuse très rapide tout en restant encourageant pour le reste de la famille grâce aux **paliers acquis**.

### 4.1 Ascension en « Relais à Paliers Acquis »
* **Description** : Une session démarre avec un capital de temps (ex. **90 s**). Chaque grille résolue crédite un **bonus de temps** (+18 s à +35 s selon la taille) et chaque erreur retranche des secondes (**−5 s** sur 5×5–7×7, **−8 s** sur 8×8–11×11). Tous les **5 grilles**, le joueur valide un **Palier permanent** (6 paliers au total, du Palier I « Échauffement 5×5–6×6 » au Palier VI « Vertige 9×9–11×11 ») d'où il pourra toujours repartir lors des sessions suivantes.
* **Pourquoi c'est du bon game design** : La théorie du **Flow** (Mihaly Csikszentmihalyi) et les paliers acquis évitent le découragement des modes arcade punitifs où tout recommence à zéro ; la perte de temps (au lieu de la mort subite) absorbe les faux taps sur mobile sans briser l'élan.
* **Intégration** : Respecte exactement la décision du brief (erreur = secondes perdues, paliers conservés) et pioche dans un pool dédié de grilles pré-vérifiées au tempo nerveux.
* **Coût** : `M`.
* **Risque** : *Injustice* si une grille lente (demandant une longue chaîne abstraite) tombe en plein sprint. Mitigation : le solveur filtre les grilles du Mode Chrono pour privilégier les déductions vives et visuelles (confinements, paires, comptages clairs) plutôt que les impasses lentes.

### 4.2 Courbe « Sprint & Souffle » au sein de chaque Palier
* **Description** : Au lieu d'une montée sèche sur 5 grilles, chaque palier suit une respiration en 5 temps : **Grilles 1–2** fluides pour prendre le rythme et bâtir un matelas de secondes ; **Grille 3** plus vaste ; **Grille 4** courte mais malicieuse (« respiration tactique ») ; **Grille 5** « Grille-Porte » légèrement plus ambitieuse qui valide le palier. Sous 15 secondes restantes, le cadre de la grille pulse doucement en ambre avec un discret pouls grave (jamais de sirène stridente).
* **Pourquoi c'est du bon game design** : Applique le rythme de tension-relâchement (*Kishōtenketsu*) au jeu contre la montre, maintenant la clarté mentale plutôt que la panique.
* **Intégration** : Calibrage direct dans la table de sélection des grilles de chaque palier ; le chrono reste ici visible et lisible en haut d'écran.
* **Coût** : `S`.
* **Risque** : *Frustration* si le temps s'arrête à 1 pièce de la fin de la grille 5. Mitigation : un léger « sursis de 3 secondes » silencieux uniquement sur la dernière pièce de la Grille-Porte ? Non — mieux vaut rester transparent et honnête sur le chrono, mais offrir un bouton « Recommencer ce palier » en un seul toucher.

### 4.3 Récompenses Propres au Mode Chrono & « Fil Fantôme »
* **Description** : Chaque palier acquis débloque des récompenses **exclusives au Chrono mais utilisables partout** : une gamme de **variantes de pièces « Vélocité »** (hérisson à lunettes d'aviateur, vaisseau supersonique, cristal comète, phare à double faisceau), des **effets de victoire cinétiques** (onde supersonique, éclairs géométriques), et une **barre de rythme fantôme** ultra-discrète en haut de l'écran comparant la session en cours au propre record du joueur sur ce palier.
* **Pourquoi c'est du bon game design** : Le fantôme personnel (classique du contre-la-montre comme *Mario Kart* ou *Trackmania*) transforme le chrono en défi contre soi-même, source quasi inépuisable de rejouabilité pour la joueuse la plus rapide sans jamais nuire aux autres.
* **Intégration** : Données locales minuscules (un tableau de temps par grille pour le meilleur run du palier) ; zéro serveur requis.
* **Coût** : `M`.
* **Risque** : *Pression / stress* pour un joueur occasionnel — le Fil Fantôme est discret et désactivable dans les options.

---

## 5. Défi du jour et partage

Le Défi du jour est le **ciment familial sans serveur** : même grille déterministe embarquée pour toute la famille, partage WhatsApp en un toucher.

### 5.1 Partage WhatsApp « Frise de Résolution » (Anti-Spoiler & Conversational)
* **Description** : Le message copié en un toucher n'affiche **jamais** la position des pièces (zéro spoiler !), mais une **frise de cases colorées dans l'ordre exact où le joueur a posé ses N pièces** (chaque carré = la couleur de la région trouvée à cette étape), complétée par le numéro du jour, la taille, le temps, la médaille, les étoiles, le nombre d'erreurs et l'icône `⚙️` si les croix auto étaient activées :
  ```text
  Notoca #142 · 8×8 🦔
  ⏱️ 01:14 🥇 · ⭐⭐⭐ · ✖️0
  🟪🟩🟦🟨🟧🟥🟫⬜
  ```
  *(Avec croix auto : `⏱️ 01:14 🥇 ⚙️ · ⭐⭐⭐` ; avec 1 erreur ou 1 indice : `✖️1` / `💡1`.)*
* **Pourquoi c'est du bon game design** : Reprend exactement les ressorts psychologiques du succès de **Wordle** — bouclier anti-spoiler, empreinte visuelle compacte et identique pour tous, et déclencheur de conversation : en voyant `🟪🟩…` vs `🟦🟨…`, la famille découvre instantanément qui a attaqué la grille par quelle région !
* **Intégration** : Format court, 3 lignes fixes, sans alignement fragile (évite les grilles multi-lignes d'émojis qui se décalent parfois sur certaines polices Android/WhatsApp) ; inclut l'icône de l'univers actif et l'indicateur de croix auto exigé par le brief.
* **Coût** : `S`.
* **Risque** : *Lisibilité* si la grille fait 10×10 ou 11×11 (palette d'émojis carrés limitée à ~8 couleurs distinctes en Unicode). Mitigation : couper proprement sur 2 lignes de 5 ou utiliser des paires couleur/symbole simples, et conserver une correspondance fixe des 8–9 teintes principales.

### 5.2 Cycle Hebdomadaire de Journal (« Rythme du Kiosque »)
* **Description** : Les grilles pré-calculées du Défi du jour suivent un cycle hebdomadaire lisible à la manière des mots croisés du *New York Times* et de [*Puzzmo*](https://www.puzzmo.com/) : **Lundi** doux (6×6 Facile, parfait pour le débutant), **Mardi–Mercredi** (7×7 Moyen), **Jeudi** (8×8 Difficile), **Vendredi** (9×9 Difficile+), **Samedi « Grand Défi »** (9×9–10×10 Expert ou variante annoncée), **Dimanche « Grille d'Artiste »** (8×8 Moyen aux régions symétriques élégantes façon Nikoli).
* **Pourquoi c'est du bon game design** : Crée un rendez-vous familier avec une variété prévisible ; chacun dans la famille a des jours où il brille et des jours où il se dépasse, évitant l'usure d'une difficulté uniforme.
* **Intégration** : 100 % hors ligne via un calendrier déterministe intégré dans le binaire (ex. 2 à 3 ans de grilles compactes embarquées en quelques dizaines de kilo-octets).
* **Coût** : `S`.
* **Risque** : *Frustration* du débutant le samedi s'il bloque sur une grille trop dure. Mitigation : le samedi affiche clairement son blason « Grand Défi » et offre des indices pédagogiques utilisables.

### 5.3 Séries Bienveillantes : « Calendrier Mensuel » + « Jour de Grâce »
* **Description** : Plutôt qu'un compteur de série impitoyable qui retombe à zéro au moindre oubli, l'écran du Défi du jour valorise un **Calendrier Mensuel illustré** (chaque jour résolu pose une petite étoile colorée ; atteindre **15 jours dans le mois** tamponne un sceau mensuel de collection) et autorise le rattrapage des **7 derniers jours** (signalé par un badge « archive »). Une statistique discrète de série consécutive reste visible mais inclut **1 « Jour de Grâce » automatique par semaine** pour absorber un week-end sans téléphone.
* **Pourquoi c'est du bon game design** : Les retours joueurs sur *Queens* montrent que l'angoisse de casser une longue série provoque le *burnout* et la désinstallation. Le [*Puzzmo Manifesto*](https://www.puzzmo.com/manifesto) recommande de privilégier l'habitude sereine sur la contrainte anxieuse.
* **Intégration** : Zéro serveur, simple stockage local par date ; chaque sceau mensuel débloque un Éclat d'Atelier ou un titre saisonnier.
* **Coût** : `S`.
* **Risque** : *Démotivation* des amateurs de records stricts — le « meilleur streak pur (sans jour de grâce) » reste consultable dans l'écran Statistiques pour ceux qui aiment ce chiffre.

### 5.4 Partage de Défi sur Mesure (« Code de Grille Familial »)
* **Description** : Sur n'importe quelle grille de Campagne, d'Expert ou de Lucifer, un bouton discret copie un court identifiant (ex. `Notoca · Lucifer #04 · 03:42 ✖️1`) permettant à un autre membre de la famille de sauter directement sur la même grille (si le mode est débloqué, ou via un champ « Ouvrir un code ») pour comparer sa performance.
* **Pourquoi c'est du bon game design** : Nourrit le besoin d'**Affiliation** (SDT) sans créer d'infrastructure serveur ni de classement global anonyme : le jeu devient un sujet de partage spontané autour du café ou sur le groupe WhatsApp familial.
* **Intégration** : Simple indexation déterministe des grilles embarquées (`C-M-014`, `E-022`, `L-004`).
* **Coût** : `S`.
* **Risque** : *Spoiler de progression* si quelqu'un ouvre une grille Expert avant de l'avoir débloquée. Mitigation : autoriser l'ouverture d'un code « défi reçu » en partie unique hors progression, sans débloquer le reste du chapitre.

---

## 6. Expert et Lucifer

Pour offrir un plafond de difficulté mémorable à la joueuse experte tout en garantissant **une solution unique trouvable par logique pure**, les variantes doivent être visuellement limpides, créer de *vraies nouvelles déductions* et s'intégrer proprement dans le solveur Rust.

### Variantes de règles pour le mode **Expert**

#### 6.1 Double Présence (2 pièces par ligne, colonne et région — *Star Battle 2★*)
* **Description** : Sur grandes grilles (9×9 à 11×11), chaque ligne, chaque colonne et chaque région doit accueillir **exactement 2 pièces** ne se touchant jamais. Déjà évoquée dans le brief, c'est le pilier historique du *Star Battle* de compétition.
* **Pourquoi c'est du bon game design** : Fait émerger des déductions inédites absentes en 1★, en particulier la **règle des blocs 2×2** (aucun carré 2×2 ne peut contenir plus d'une pièce) et le **confinement de petites régions** (une région de 3 ou 4 cases impose immédiatement des motifs de placement quasi forcés) ([GMPuzzles](https://www.gmpuzzles.com/)).
* **Intégration** : Premier grand palier d'Expert, précédé de 2 grilles d'initiation en 8×8 à régions généreuses. Un badge « ×2 » discret apparaît en en-tête et le compteur d'unités indique 0/2 → 2/2.
* **Coût** : `M` (généralisation du solveur et des règles d'indices de `k=1` à `k=2`).
* **Risque** : *Encombrement / perte de fil* sur 11×11 — afficher un petit point discret sur les bords des lignes/colonnes indiquant combien de pièces il reste à y placer (option activable).

#### 6.2 Saut Interdit (*Anti-Cavalier*)
* **Description** : En plus des 8 cases adjacentes, deux pièces ne peuvent pas non plus se trouver à distance d'un **saut de cavalier d'échecs** (±1, ±2). Utilisée sur grilles 7×7 à 9×9 (1 pièce), cette variante ne rajoute **aucun symbole** sur la grille (seul un discret pictogramme de cavalier barré figure en en-tête).
* **Pourquoi c'est du bon game design** : Variante adorée sur [Logic Masters Deutschland](https://logic-masters.de/) : une seule règle mentale familière crée des interactions longue distance entre régions éloignées et renouvelle totalement le balayage visuel.
* **Intégration** : Coût quasi nul dans le solveur (le masque d'exclusion passe simplement de 8 voisins à 16 cases) ; le bouton d'aide visuelle au toucher peut surligner les 8 cases de cavalier si le joueur maintient son doigt sur une pièce.
* **Coût** : `S`.
* **Risque** : *Frustration par oubli visuel* du saut de cavalier. Mitigation : sur maintien d'une pièce déjà posée, un fin halo pointillé montre sa zone d'influence (8 voisins + 8 sauts), et en cas d'erreur de cavalier, un bref arc en « L » relie les deux pièces.

#### 6.3 Bords Enroulés (*Grille Torique*)
* **Description** : Le bord gauche touche le bord droit et le bord haut touche le bord bas — la grille est un tore ! De discrètes encoches lumineuses assorties sur les bords extérieurs rappellent visuellement que les extrémités communiquent.
* **Pourquoi c'est du bon game design** : Renverse un réflexe profondément ancré chez les experts (*Ten* du *Kishōtenketsu*) : les coins ne sont plus des zones « protégées » à 3 voisins, puisqu'une pièce en coin exclut les 3 autres coins opposés !
* **Intégration** : Trivial dans le solveur (voisins calculés modulo $N$), compatible 1★ sur 7×7–10×10 et redoutable en Lucifer.
* **Coût** : `S`.
* **Risque** : *Injustice / oubli* des rebouclages de bords. Mitigation : afficher un très léger « fantôme de bordure » (une bande fine de 15 % de largeur répétant la première/dernière rangée sur le pourtour) pour rendre le contact évident au premier coup d'œil.

#### 6.4 Diagonales Sacrées (*Contrainte en X*)
* **Description** : Les deux grandes diagonales de la grille (tracées par un très fin filigrane discret sous les cases) doivent elles aussi contenir exactement **1 pièce** (ou 2 en 2★).
* **Pourquoi c'est du bon game design** : Principe *Nikoli* de la règle d'une ligne qui multiplie la profondeur : les diagonales coupent orthogonalement toutes les lignes et colonnes, introduisant des intersections croisées très élégantes sans alourdir la lecture.
* **Intégration** : Ajoute simplement 2 unités supplémentaires dans le solveur (traitées exactement comme une ligne ou une colonne !).
* **Coût** : `S`.
* **Risque** : *Oubli de la règle* en cours de partie — résolu par un filigrane discret sur les cases diagonales qui s'éclaire brièvement en vert/or dès que la diagonale est satisfaite.

#### 6.5 Récifs / Cases Scellées (*Obstacles Fixes*)
* **Description** : Quelques cases (3 à 8 selon la taille) sont verrouillées dès le départ en rochers, astéroïdes ou dalles scellées selon l'univers : aucune pièce ne peut y être posée. Elles fracturent les lignes droites et découpent certaines régions en poches asymétriques.
* **Pourquoi c'est du bon game design** : Variante classique de *GMPuzzles* (cases ombrées) qui brise l'homogénéité de la grille, crée des déductions de parité et de bandes scindées, et s'habille magnifiquement dans chaque univers (souches dans la clairière, astéroïdes en orbite, récifs dans l'archipel).
* **Intégration** : Trivial dans le solveur (cases pré-exclues avant résolution) ; parfait pour varier le rythme des chapitres Expert sans imposer une règle abstraite supplémentaire.
* **Coût** : `S`.
* **Risque** : *Confusion visuelle* entre une case scellée et une croix posée par le joueur. Mitigation : texture pleine et bordure en relief nettement distincte d'une simple croix fine.

---

### Ce qui rend **LUCIFER** mémorable

#### 6.6 Mise en Scène « Les Trois Sceaux »
* **Description** : En entrant dans Lucifer, l'ambiance visuelle bascule vers une solennité sobre : fond plus profond, silence musical minimal, et **trois sceaux incandescents** au-dessus de la grille qui représentent les trois vies. À chaque erreur, un sceau se fissure et s'éteint dans un craquement cristallin synthétisé ; à la dernière chance, un léger halo braise respire sur le cadre de l'écran.
* **Pourquoi c'est du bon game design** : Transforme une règle mécanique stricte (3 erreurs = défaite, pas d'auto-X, pas d'indice) en **tension dramatique mémorable** (*Monument Valley* / jeu de boss), où chaque pose de pièce pèse vraiment.
* **Intégration** : Enrobe directement les règles Lucifer déjà fixées dans le brief, sans ralentir les interactions.
* **Coût** : `M`.
* **Risque** : *Frustration d'un faux tap* sur 10×10–11×11 qui ferait perdre un sceau injustement. Mitigation : activer par défaut en Lucifer une option de **confirmation visuelle douce au relâchement** (on voit la case visée avant de lever le doigt, et glisser dehors annule) + bouton d'option « toucher strict » pour les puristes.

#### 6.7 La « Résurrection Analytique » après Défaite
* **Description** : Si la 3e erreur survient, l'écran ne se contente pas d'un sec « Perdu ». En plus du bouton **Rejouer aussitôt** (zéro attente !), un bouton **« Voir le nœud »** montre l'unique étape logique que le joueur avait manquée juste avant sa faute, sans dévoiler la fin de la grille.
* **Pourquoi c'est du bon game design** : Combine le respect de l'intelligence du joueur (*Good Sudoku*) avec la rigueur de Lucifer : une défaite devient une révélation tactique qui donne immédiatement envie de prendre sa revanche.
* **Intégration** : Réutilise exactement le moteur d'indices pédagogiques du solveur, appelé uniquement *après* la défaite.
* **Coût** : `S`.
* **Risque** : *Lassitude* si le joueur doit refaire toute la grille à chaque essai — c'est précisément l'enjeu héroïque de Lucifer, mais garder des grilles Lucifer de 9×9 à 11×11 très *denses en déductions* plutôt que longues en remplissage mécanique rend chaque tentative intense et rapide à relancer.

#### 6.8 Le Panthéon de Lucifer (Épreuves Nommées & Monolithe Gravé)
* **Description** : Plutôt qu'un générateur anonyme, Lucifer se présente comme un **Panthéon d'Épreuves numérotées en chiffres romains** (ex. 18 à 24 épreuves triées sur le volet par le solveur pour leur élégance et leur moment « Eurêka ! » central, mêlant classiques 1★/2★ redoutables et croisements de variantes Expert comme *Tore + 1★* ou *Diagonales + 2★*). Chaque victoire grave la date, le temps et le nombre de sceaux restants sur un **Monolithe de Victoire** et débloque la *Forge d'Obsidienne* puis le *Sceau de Lucifer*.
* **Pourquoi c'est du bon game design** : La philosophie *Nikoli* rappelle que des épreuves nommées et mémorables créent un récit partagé (*« Tu as réussi Lucifer VII ?! »*) bien plus fort que « le niveau 418 ».
* **Intégration** : S'imbrique parfaitement dans la rivalité familiale via le partage WhatsApp (`Lucifer IV 🔥 · 04:12 · 2/3 sceaux`).
* **Coût** : `M` (sélection/curation assistée par le solveur + écran Monolithe).
* **Risque** : *Injustice* si une épreuve exigeait un essai-erreur masqué. Mitigation : filtre absolu du solveur interdisant tout *backtracking* pur — chaque étape doit correspondre à une règle logique humaine explicable.

---

## 7. Courbe de difficulté de la campagne & Tutoriel sans texte

### 7.1 Tutoriel sans Texte « L'Éveil Silencieux » (4 Micro-Grilles)
* **Description** : Au tout premier lancement (avec un discret bouton « Passer » pour les trois adultes déjà aguerris), le débutant traverse **4 micro-grilles sans un seul mot** (zéro traduction requise dans les 6 langues) :
  1. **Grille 3×3 (15 s)** : une pièce déjà posée ; seule une case pulse doucement. Si le joueur tente une case sur la même ligne/colonne/région, un fil rouge doux relie les deux pièces en conflit.
  2. **Grille 4×4 (25 s)** : enseigne le double geste — un halo anime un tap (croix), un second tap (pièce), puis une traînée pointillée montre qu'on peut **glisser le doigt** pour poser des croix en série.
  3. **Grille 5×5 « Petite Région » (35 s)** : une région d'une seule case s'illumine brièvement pour ancrer le premier réflexe tactique.
  4. **Grille 5×5 « Les Piquants » (40 s)** : situation construite pour que le joueur soit tenté par une case en diagonale d'un hérisson — s'il essaie, les deux hérissons hérissent leurs piquants l'un vers l'autre -> la règle diagonale est comprise viscéralement en 2 secondes.
* **Pourquoi c'est du bon game design** : Directement inspiré de *The Witness* (Jonathan Blow) et de *Patrick's Parabox* (Patrick Traynor, GDC 2024, [GDC Vault](https://www.gdcvault.com/)) : isoler chaque règle dans une micro-grille où l'erreur explique le système sans punir.
* **Intégration** : Démarre dans l'univers Hérissons ; se rejoue à tout moment depuis les réglages ; fonctionne à l'identique dans les 6 langues.
* **Coût** : `M`.
* **Risque** : *Frustration* si le joueur expert ne voit pas le bouton « Passer » — le rendre visible dès la première seconde en coin supérieur.

### 7.2 Progression par Techniques Humaines (Architecture du Solveur)
* **Description** : Conformément au brief et à [*Good Sudoku*](https://www.playgoodsudoku.com/), la difficulté de campagne n'est pas indexée uniquement sur $N$, mais sur la **hiérarchie des techniques humaines** validées par le solveur, avec chevauchement progressif des tailles :

| Difficulté | Tailles | Techniques humaines introduites par le solveur |
| :--- | :---: | :--- |
| **Facile** | 5×5 → 7×7 | Régions de 1 case ; dernière case libre d'une unité ; exclusion des 8 voisins ; confinement simple (région de 2–3 cases sur une seule ligne/colonne). |
| **Moyen** | 6×6 → 8×8 | Confinement réciproque ligne ↔ région ; **exclusion par voisinage commun** (si tous les candidats d'une petite région touchent une case externe $X$, $X$ est barrée) ; premières **paires** (2 régions tenant dans 2 lignes/colonnes). |
| **Difficile** | 8×8 → 10×10 | **Comptage d'ensembles** ($K$ régions contenues dans $K$ lignes/colonnes et inversement, $K = 2, 3$) ; analyse de poches étroites (*Squeeze* sur régions en L/T) ; motifs *Fish* (X-Wing entre lignes et régions). |
| **Expert** | 9×9 → 11×11 (+ 6×6–8×8 d'intro aux variantes) | Comptage asymétrique sur larges bandes ($K \ge 4$) ; règle des blocs 2×2 en **2★** ; courtes chaînes d'implication (AIC profondeur 2–3) ; maîtrise des 5 variantes Expert. |
| **Lucifer** | 9×9 → 11×11 | Chaînes alternées longues, interactions globales multi-bandes et combinaisons de variantes, 100 % logiques sans pari, 3 erreurs max, sans filet. |

* **Pourquoi c'est du bon game design** : Élimine le *« Sudoku Wall »* documenté dans les avis de *Queens* et *Star Battle* — chaque saut de difficulté correspond à un nouvel outil mental que le joueur peut nommer, repérer et maîtriser.
* **Intégration** : Pilote à la fois la génération/vérification des grilles de campagne, le Carnet des Techniques et les phrases des indices pédagogiques.
* **Coût** : `L` (cœur algorithmique du solveur humain en Rust — mais déjà au centre de la vision technique du brief).
* **Risque** : *Monotonie* si toutes les grilles d'un niveau ont exactement la même taille. Mitigation : faire varier les tailles au sein de chaque difficulté (ex. une 7×7 très futée en Difficile vaut bien une 9×9 basique).

### 7.3 Chapitres en Rythme *Kishōtenketsu* & Grilles de Respiration
* **Description** : Chaque difficulté est organisée en **chapitres de 10 grilles** plutôt qu'en liste plate interminable : grilles 1–3 (*Introduction* d'une technique ou taille), grilles 4–6 (*Développement*), **grille 7 « Respiration »** (légèrement plus petite ou au découpage symétrique esthétique façon Nikoli, rapide et jubilatoire), grilles 8–9 (*Renversement* malin), grille 10 (*Grille Phare* du chapitre).
* **Pourquoi c'est du bon game design** : Applique la structure en 4 temps de Nintendo (*Kishōtenketsu*) et les leçons d'Elyot Grant (*30 Puzzle Design Lessons*) : sans grilles de respiration, le joueur fatigue et quitte après 3 grilles dures d'affilée ; la respiration relance l'envie de « juste une de plus ».
* **Intégration** : Chaque chapitre complété (même à 1 étoile par grille) offre un petit moment de célébration et un Éclat d'Atelier.
* **Coût** : `S` (organisation éditoriale des grilles générées).
* **Risque** : *Injustice* perçue si la grille 7 paraît « trop facile » à l'experte — la signaler discrètement par un motif de symétrie (petit losange) pour qu'elle soit perçue comme un intermède artistique voulu, et calibrer son temps Or de manière exigeante !

### 7.4 Indices Pédagogiques en 2 Temps (« Regarder → Comprendre »)
* **Description** : Un 1er appui sur Indice **surligne uniquement la zone logique concernée** (ex. les 2 colonnes et les 2 régions en jeu) et affiche le nom de la technique — laissant au joueur le plaisir de trouver lui-même la conclusion ! S'il appuie une 2e fois sur la même étape, le jeu affiche **la phrase d'explication** (ex. *« Ces 2 régions tiennent dans ces 2 colonnes : le reste de ces colonnes est vide »*) et fait pulser les cases cibles. Coût : une seule erreur pour l'ensemble de l'indice (illimité et gratuit en Facile, coupé en Chrono et Lucifer).
* **Pourquoi c'est du bon game design** : Exactement l'innovation qui a fait la renommée de [*Good Sudoku*](https://www.playgoodsudoku.com/) : le joueur a souvent juste besoin qu'on lui dise *où regarder* pour vivre son propre moment « Eurêka ! ».
* **Intégration** : Modèles de phrases courts, faciles à localiser proprement dans les 6 langues (10 à 15 templates de techniques suffisent à couvrir tout le jeu).
* **Coût** : `M`.
* **Risque** : *Lourdeur de traduction* dans 6 langues (notamment en irlandais et valencien) si les phrases sont trop longues. Mitigation : phrases ultra-concises (12–18 mots max) appuyées par un code couleur clair entre les zones surlignées et le texte.

---

## 8. Finitions (*Juice*, Ergonomie, Lisibilité, Moments de Joie)

Conçues pour tirer le meilleur de **Rust + macroquad** (60 fps fluides en WASM et sur Android, dessin vectoriel net sur écrans haute densité, audio synthétisé léger).

### 8.1 Audio Procédural Pentatonique & « Cadence du Glissé »
* **Description** : Chaque univers possède sa **gamme pentatonique synthétisée** (majeure boisée, marimba cristal, *Hirajōshi*, sonar doux…). Au fur et à mesure que le joueur pose ses pièces vers $N$, la hauteur monte doucement le long de la gamme — on *entend* la grille se résoudre. Le glissé de croix déclenche de très doux micro-clics dont la hauteur monte subtilement d'un demi-ton doux à chaque case balayée.
* **Pourquoi c'est du bon game design** : Une gamme pentatonique est harmoniquement sûre (impossible de créer une dissonance agaçante même en cliquant très vite), exactement comme le système génératif de *Mini Metro* ([Designing Sound](https://designingsound.org/2016/02/18/the-programmed-music-of-mini-metro-interview-with-rich-vreeland-disasterpeace/)) et *Two Dots*. Cela transforme le « ménage » des croix — point noir n°1 dans les avis *Queens* — en geste tactile apaisant.
* **Intégration** : Synthèse PCM temps réel légère en Rust (oscillateurs sinusoïdaux/triangles, bruit filtré, Karplus-Strong), zéro fichier audio lourd dans l'APK ou le bundle WASM.
* **Coût** : `M`.
* **Risque** : *Lassitude* sonore sur de longues sessions. Mitigation : variations aléatoires infimes de timbre/vélocité (±3 %) et bouton muet en un toucher toujours accessible.

### 8.2 Ergonomie Portrait « Anti-Gros Doigts » & Mode Vitesse Experte
* **Description** : Pour éviter les faux taps rageants sur grilles 10×10 et 11×11 sur téléphone :
  * **Glissé intelligent** : démarrer un glissé sur une case vide pose des croix en série ; le démarrer sur une croix efface des croix en série — sans jamais effacer ni poser une pièce par accident.
  * **Prévisualisation au maintien** : laisser le doigt >140 ms affiche un léger anneau de visée décalé au-dessus du doigt (annulable en glissant hors de la case), sécurisant les poses cruciales en Lucifer.
  * **Mode « Vélocité »** (option dédiée à la joueuse rapide) : ramène toutes les transitions et animations à 50 ms et accepte les taps enchaînés sans aucun verrouillage d'animation.
* **Pourquoi c'est du bon game design** : Steve Swink (*Game Feel*) rappelle que la qualité perçue d'un jeu tient avant tout à la fidélité entre l'intention du joueur et la réponse à l'écran ; séparer la sécurité tactile (débutant / 11×11) de la réactivité instantanée (experte) contente les deux publics sans compromis.
* **Intégration** : Directement branché sur les gestes déjà décidés (tap → croix → pièce, glissé → croix, annuler illimité).
* **Coût** : `M`.
* **Risque** : *Latence perçue* si la prévisualisation retarde les taps rapides. Mitigation : un tap bref (<140 ms) agit immédiatement au relâchement sans délai ; la visée décalée n'apparaît que si le doigt s'attarde.

### 8.3 Lisibilité & Accessibilité Daltonienne Native (Double Encodage + Aide de Lecture)
* **Description** : Chaque univers respecte trois règles de lisibilité strictes : (1) palettes testées en niveaux de gris et simulation deutéranopie/protanopie/tritanopie (dérivées d'[Okabe-Ito](https://jfly.uni-koeln.de/color/) et [Paul Tol](https://sronpersonalpages.nl/~pault/)), (2) **motifs vectoriels discrets** distincts entre régions adjacentes + bordures de régions 3× plus épaisses que le quadrillage interne, et (3) **surlignage d'unité à la demande** (maintenir le doigt sur un bord de ligne ou colonne met doucement en relief toute la rangée pour soulager l'œil en 11×11).
* **Pourquoi c'est du bon game design** : Le double encodage (couleur + texture + épaisseur) ne sert pas seulement aux 8 % d'hommes daltoniens : il améliore la vitesse de segmentation visuelle de *tous* les joueurs en plein soleil sur écran mobile.
* **Intégration** : Répond directement à l'exigence daltonienne du brief ; l'intensité des motifs est réglable sur 3 crans (*Discret / Standard / Fort*).
* **Coût** : `S` à `M` (motifs générés procéduralement par shader ou primitives vectorielles répétées).
* **Risque** : *Surcharge visuelle* si les motifs concurrencent les croix ou les pièces. Mitigation : motifs à contraste très faible (~8–12 % d'opacité par défaut, renforçable en mode Fort) et zone centrale de la case légèrement dégagée autour des pièces.

### 8.4 *Juice* Mesuré : Poids Tactile, Unité Satisfaite & Micro-Clins d'Œil Vivants
* **Description** : Poser une pièce produit un micro-rebond élastique (~110 ms, *squash-and-stretch* subtil) + une légère impulsion haptique sur Android ; dès qu'une région atteint son quota, son contour intérieur s'illumine d'un très bref reflet soyeux (retour discret que l'unité est bouclée). Lors d'une erreur, la pièce tremble horizontalement ~180 ms puis se barre d'une croix (et si c'est un conflit direct visible, un fil bref relie les pièces en conflit). Enfin, après 20 secondes de réflexion immobile, un hérisson cligne des yeux ou une luciole frémit doucement — vivant sans jamais déranger.
* **Pourquoi c'est du bon game design** : Principe de *Juice It or Lose It* (Martin Jonasson & Petri Purho, GDC Europe 2012) adapté au puzzle posé : donner une sensation physique de « bois ou de céramique qui clique en place » (*Threes!*, *Monument Valley*) tout en préservant le calme mental.
* **Intégration** : 100 % interpolations mathématiques simples en Rust/macroquad (courbes *spring* / *ease-out-back*).
* **Coût** : `M`.
* **Risque** : *Distraction* pendant une réflexion intense. Mitigation : animations périphériques ultra-brèves et subtiles, totalement coupées si le joueur active le mode Sobriété/Vélocité.

### 8.5 « Le Film de ta Logique » (Replay Express de 2 Secondes)
* **Description** : À la fin de chaque grille, après un silence suspendu de 80 ms et l'animation de victoire de l'univers, un petit bouton discret sur l'écran de fin permet de **revoir sa résolution en accéléré (2 à 3 secondes)** : les pièces apparaissent en cascade dans l'ordre exact où le joueur les a trouvées, synchronisées avec l'arpège pentatonique de l'univers.
* **Pourquoi c'est du bon game design** : Clôt chaque partie sur une émotion esthétique mémorable (principe du *Peak-End Rule* de Kahneman : on se souvient surtout du pic et de la fin d'une expérience) et crée un petit objet de fierté à montrer à la famille après une grille Difficile ou Lucifer.
* **Intégration** : Utilise directement l'historique d'annulation illimité déjà présent en mémoire (zéro stockage lourd supplémentaire) et fait écho à la « Frise de Résolution » partagée sur WhatsApp.
* **Coût** : `S`.
* **Risque** : *Lenteur entre deux grilles* si le replay se lançait de force. Mitigation : strictement optionnel sur un bouton discret ; le bouton « Grille suivante » reste instantanément accessible en un toucher.

---

## Récapitulatif des priorités d'implémentation (Feuille de route réaliste)

Pour bâtir un socle irréprochable en **Rust + macroquad** avant d'enrichir progressivement :
1. **Cœur solide (MVP familial jouable)** : Solveur humain + générateur vérifié (5×5–11×11), ergonomie mobile + glissé intelligent + double encodage daltonien, 2 univers de départ (**Hérissons** + **Atelier Géométrique**), tutoriel sans texte en 4 micro-grilles, audio pentatonique simple, Défi du jour déterministe + partage WhatsApp « Frise de Résolution ».
2. **Profondeur & fidélisation saine** : Campagne en chapitres *Kishōtenketsu*, indices pédagogiques en 2 temps, univers **Cactus** / **Flotte Orbitale** / **Archipel des Phares** / **Lanterne & Lucioles**, Album de Cartes Postales + Éclats d'Atelier + Carnet des Techniques, Mode Chrono en Relais à Paliers Acquis.
3. **Plafond de maîtrise** : Les 5 variantes **Expert** (2★, Anti-Cavalier, Tore, Diagonales, Récifs), le **Panthéon de Lucifer** (Trois Sceaux, Résurrection Analytique, Monolithe) + univers **Forge d'Obsidienne**, Mix & Match d'Atelier Libre et Replay Express.
