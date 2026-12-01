# Verdict du juge : une musique qui monte, du presque-silence au bouquet

Ce document tranche entre les propositions A et B sur `musique_evolutive/brief.md`. Le verdict des musiques
(`progression_musiques/verdict.md`, cité « verdict musiques ») et les réponses du propriétaire (son §10) ne se
rediscutent pas : la montée s'y ajoute. Quand une idée retenue touche une de ses règles, je le dis, et le
propriétaire tranche (§9).

Conventions : **[vérifié]** lu à la source ou dans le code ; **[mesuré]** compté par moi, avec un petit
programme hors du dépôt qui appelle `regions::ambiance` tel quel ; **[calcul]** déduit du code ou des
chiffres ; **[supposé]** jugement sans essai ; **[mien]** idée que j'ajoute. Code lu à `b6a73aa`. Les pages
web ont été lues par un outil qui les résume. Je n'ai pas pu écouter. Les chiffres d'écoute de B (RMS,
crêtes, silence par étage) sont **mesurés par B, non refaits**.

---

## 1. La réponse courte

**Je retiens la montée de B, avec trois apports de A et deux de moi.** Seules les pièces posées la font
monter : ni la solution, ni le solveur, ni la justesse, ni les croix, ni la vitesse. La grille s'ouvre en
silence. Au premier geste, le bourdon arrive, bas. À la première pièce, l'ambiance déjà aimée. Au tiers des
pièces, un « pouls » doux, par bouffées d'une mesure, chacune pré-rendue dans un seul son. Aux deux tiers,
tout à plein, avec des échos plus fréquents, puis les voix 2 et 3 quand elles sont gagnées. La montée tient
surtout au volume et à une figure rythmique par univers. Réfléchir ne fait jamais rien baisser. Les notes de
pose restent libres et immédiates. À la victoire, un bouquet : trois notes en accord sous la mélodie de la
grille, éteint avant la première étoile, et les pièces qui sautent avec leur note. C'est une houle qui finit
en bouquet : sans filtre, sous 30 s de sons et sans battue, on ne peut pas plus sans risque. **Le premier
pas** : la montée du Pré, écrite dans le module pur et rendue en WAV, à écouter à côté de l'ambiance
d'aujourd'hui, avant toute ligne dans `play.rs`.

---

## 2. Ce que fait *Tetris Effect*, en bref

**Vérifié** (sources au §3) :

- **Le Voyage** : 27 niveaux en 7 zones ; 30 lignes en Débutant, 36 en Normal, 48 en Expert. La vitesse
  change au tiers et aux deux tiers des lignes, et ne monte pas toujours : 4, 1, 4 pour *Sunset Breeze* en
  Débutant ; 7, 4, 10 pour *Metamorphosis*.
- **Hydelic**, les compositeurs : les images changent à certains nombres de lignes, et le tempo avec elles.
  Le 4/4 vers 135 BPM pour l'élan, le 6/4 vers 100 à 120 BPM pour le calme. Plus de dix morceaux écrits pour
  le premier niveau.
- **Tetsuya Mizuguchi**, le producteur : faire la musique « à partir des sons du jeu », découper les sons et
  les attacher à chaque action. Son brief : un « Tetris zen », une musique qui ne vieillit pas.
- **Le GDC 2019** : jeu, image et son à parts égales ; une maquette sous-marine si terne que des testeurs se
  sont assoupis ; une vitesse qui ralentit puis repart ; des « aires de repos ».
- **Le premier niveau, *The Deep***, écouté pas à pas : une note grave tenue ; chaque déplacement ajoute un
  fragment de voix accordé ; vers 50 s, un hochet, « la première fois qu'il y a un sens du rythme » ; au
  tiers des lignes, une batterie, puis le chant. Dans la Zone, un filtre coupe les aigus.

**Non vérifié :**

- **Les sons d'action calés sur la mesure.** Aucune source de l'équipe ne le dit pour *Tetris Effect*.
  Mizuguchi le dit de *Rez*. A l'écrit **[vérifié]**, B **[supposé]** : B a raison.
- **Les trois actes de *The Deep* selon A** (raies manta, baleine, la Terre vue de l'espace) : la page ne
  s'ouvre pas. Non vérifiable, pas faux.
- **Le hochet à 50 s** vient d'une seule partie. « Les premières couches viennent avec le temps » est une
  lecture raisonnable, pas un fait.

**Ce que Notoca en garde** : partir d'une seule chose ; monter du grave vers l'aigu ; changer au tiers et
aux deux tiers ; faire du geste un instrument ; prévoir des repos ; ne pas laisser le calme sans réponse.

---

## 3. La vérification

### 3.1 Les sources (16 liens)

| Lien (cité par) | Ce qu'on lui prête | Verdict |
|---|---|---|
| Hard Drop (A, B) | 27 niveaux ; 30/36/48 lignes ; vitesses au tiers et aux deux tiers | **Juste** |
| Hard Drop (A) | *Metamorphosis* 4→2→10, 6→3→13, 11→8→20 | **Faux** : la page dit 7→4→10, 10→7→13, 16→13→20. Le creux existe, pas ces chiffres |
| Hard Drop (B) | *Sunset Breeze* 4, 1, 4 ; *Deserted* 11, 8, 6 | **Juste**, mais deux difficultés mêlées sans le dire |
| Game Developer 2019, analyse de *The Deep* (B) | note tenue, voix par geste, 30 s, 50 s, tiers, Zone | **Juste**, point par point |
| Wiki fandom, *The Deep* (A) | trois actes et leurs images | **Non vérifiable** (accès refusé) |
| Splice, adresse de A | dix prototypes, 4/4 et 6/4 | **Lien mort** (404) ; le contenu est à l'adresse de B |
| Splice `?p=5870` (B) | images et tempo selon les lignes ; 4/4 à 135, 6/4 à 100-120 | **Juste**. Rien sur la quantification |
| Famitsu, GDC 2019 (B) | « 1 pour 1 pour 1 », maquette qui endort, aires de repos | **Juste**. La maquette endormait parce qu'elle était terne |
| Blog PlayStation 2020 (A) | « Tetris zen », musique sans mode | **Juste** |
| Game Developer, histoire orale de *Rez* (A) | « la magie, c'est la quantification » | **Lien faux** (index de rubrique) ; la citation existe à une autre adresse |
| Unreal Engine (A) | le rêve d'un *Tetris* synesthésique | **Non vérifiable** (demande une connexion) |
| Wccftech 2019 (B) | sons du jeu attachés à chaque action | **Juste** |
| Guide officiel (B) | Zone par quarts, 8 lignes par quart en Normal | **Juste** |
| Vice 2024 (B) | chaque mouvement « tombe avec la musique » | **À peu près** ; rien de précis sur le temps |
| Designing Sound, *Mini Metro* (A, B) | boucle du jeu comme séquenceur ; 7 lignes au plus ; actions égrenées en rythme | **Juste** |
| UnGeek 2023, *Hi-Fi Rush* (B) | « penser à l'envers » : l'animation tombe sur le temps | **Juste** |
| *Music Perception* 2019 (B) | 24 auditeurs ; la chute après la montée émeut le plus | **Juste** |
| *Psychology of Music* 2017 (B) | U renversé dans 50 études sur 57 | **Juste** |

**Bilan.** B : aucune source fausse parmi celles contrôlées. A : un chiffre faux, deux liens morts ou faux, deux pages non
vérifiables, une quantification dite vérifiée sans source. Ses réponses calées sur le temps perdent ce
soutien. Les seuils au tiers et aux deux tiers tiennent : trois sources les portent.

### 3.2 Les affirmations sur le code

| Affirmation (de) | Ce que j'ai lu ou mesuré | Verdict |
|---|---|---|
| Banques de 26,92 à 28,26 s (A, B) | **[mesuré]** Pré 26,92 s, soir 28,15, Atelier 27,08, Flotte 28,26, Jardin 28,24 ; 9,50 à 9,97 Mo en natif. Bourdons 14,4 à 15,6 s ; notes de 1re voix 1,35 à 1,42 s | **Juste**. Marge : 1,7 à 3,1 s |
| Tout tient sous 30 s (A) | Il faut des bourdons de 5,3 et 5,6 s (aujourd'hui 7,0 à 8,0) et des notes de 1,0 s | **Vrai seulement en refaisant les sons aimés** |
| Un son part au tampon suivant (B) | `quad-snd` 0.2.8 lit les ordres « jouer » à chaque remplissage : 1 024 trames sur Android (23,2 ms), 4 096 sur ordinateur (92,9 ms) | **Juste** |
| Sur le web, à l'image près (B) | `audio.js` : `source.start(0)` à l'appel | **Juste** |
| La gigue vaut une image, 16,7 ms (A) | Sur Android, jusqu'à 23,2 ms s'y ajoutent | **Incomplet** |
| Le compte : `stars.count_ones()` (B) | Une pose fausse est refusée (`Tap::Wrong`) et n'entre pas dans `stars` ; `play.rs` ne sait rien d'autre de la progression | **Juste** |
| La reprise recalcule depuis la grille (A, B) | `restore` ne garde que les pièces justes | **Juste** ; à revoir pour le Papier |
| Mélodie à 0,09 s par colonne, vague à 0,06 s (A) | lignes 716 et 1742 | **Juste** |
| Étoile à +1,7 s, Do6 et Sol6 (A, B) | `stars_start`, `synth_star` | **Juste** ; le Do frotte contre le Do♯ du Pré |
| L'ambiance s'efface en 0,5 s ; l'interrupteur va de 0 à 3 (A, B) | `FONDU_VICTOIRE_SECS`, `ambient_level` | **Juste** |

**Un point que les deux ont manqué.** En Facile, une pose fausse sans conflit visible ouvre un indice. La
baisse de 6 dB suit l'indice affiché, jamais la pose fausse.

---

## 4. Les notes

De 0 à 3. **Risque** se lit à l'envers : 3 = risque faible. Coût : S, M ou L.

| Idée (origine) | Montée | Grilles, modes | Zéro fuite | Sans pression | Faisable | Cohérence | Risque | Total | Coût |
|---|---|---|---|---|---|---|---|---|---|
| Étages au tiers et aux deux tiers ; monter vite, descendre lentement ; montée par le volume (B) | 2 | 2 | 3 | 3 | 3 | 3 | 2 | **18** | S |
| Intensité Socle + Élan (A) | 2 | 2 | 3 | 1 | 2 | 2 | 1 | **13** | S |
| Respirations sur l'horloge de la musique (B) | 2 | 3 | 3 | 3 | 3 | 3 | 3 | **20** | S |
| Pouls en bouffées séparées par du silence (B) | 3 | 2 | 3 | 2 | 2 | 1 | 2 | **15** | M |
| Vagues pulsées enchaînées (A) | 3 | 2 | 3 | 2 | 1 | 1 | 1 | **13** | M |
| Poses libres et immédiates (A, B) | 1 | 3 | 3 | 3 | 3 | 3 | 3 | **19** | S |
| Réponses calées, courtoisie à 0,4 s (A) | 3 | 2 | 3 | 2 | 2 | 1 | 1 | **14** | S |
| Échos plus fréquents en haut (mien, d'après A et B) | 2 | 2 | 3 | 3 | 3 | 2 | 2 | **17** | S |
| Voix 2 et 3 au sommet (A, B) | 3 | 2 | 3 | 3 | 1 | 3 | 2 | **17** | L |
| Raccourcir les sons aimés (A) | 2 | 2 | 3 | 3 | 2 | 0 | 1 | **13** | M |
| Bouquet en accord sur la 1re note (B) | 2 | 3 | 3 | 3 | 3 | 2 | 2 | **18** | S |
| Halo colonne par colonne (A) | 3 | 1 | 3 | 3 | 2 | 2 | 1 | **15** | S |
| Vague des pièces à 0,09 s (A) | 2 | 2 | 3 | 3 | 3 | 3 | 3 | **19** | S |
| Défi : silence au rideau, graine du jour (A, B) | 1 | 3 | 3 | 3 | 3 | 3 | 3 | **19** | S |
| Soir plus bas, sans pouls (A) | 1 | 2 | 3 | 3 | 3 | 3 | 3 | **18** | S |
| Soir : grillons en mesure (B) | 2 | 2 | 3 | 2 | 2 | 2 | 1 | **14** | S |
| Musique au Chrono ou en Lucifer (A, B) | 2 | 1 | 3 | 1 | 2 | 0 | 1 | **10** | M |
| Chaque grille repart du calme (mien) | 1 | 3 | 3 | 3 | 3 | 3 | 3 | **19** | S |

**Lecture.** Les deux s'accordent sur la pièce posée comme seul moteur, la justesse jamais lue, les poses
libres, un tempo fixe, un rythme pré-rendu, un accord sous la mélodie : un signal fort. Ils s'opposent sur
l'élan, le jeu du pouls et la mémoire. Sur les trois, je suis B.

---

## 5. La montée retenue

### 5.1 Ce qui la fait monter

- **c** : les pièces sur la grille (`stars.count_ones()`). Dans le futur Papier, toutes les pièces visibles,
  fausses comprises. L'API ne reçoit pas la justesse.
- **T** : les pièces de la grille, N × k (k = 2 en « Deux par ligne »).
- **Le premier geste** : une croix ou une pièce.
- **Le temps**, pour une seule porte : après 90 s, il ouvre l'étage 2, jamais plus haut [supposé, à régler].

**N'entrent jamais** : la solution, le solveur, les déductions, les erreurs, les croix (les croix
automatiques en posent beaucoup d'un coup ; « Sans croix » n'en pose aucune), la vitesse des poses.

**Pourquoi pas l'élan de A.** L'élan monte quand on pose vite et retombe quand on réfléchit : l'inverse de
« réfléchir ne doit pas être puni ». Sans élan, le socle de A plafonne à 0,66 [calcul]. Sa 3e voix s'ouvre
à 0,68 : un joueur lent ne l'entend jamais. Son pouls s'ouvre à 0,55 : le joueur lent ne l'a qu'après 83 à
88 % des pièces, la joueuse rapide dès 30 à 45 %. Le but de A est juste (ne pas tenir un sommet dix minutes),
mais B l'atteint sans punir.

### 5.2 Les étages et leur ordre

Du grave vers l'aigu, comme *The Deep* : une note tenue, une voix, un rythme, le ciel.

| Étage | S'ouvre quand | Ce qu'on entend | Gain de départ | Mémoire en plus |
|---|---|---|---|---|
| É0 Seuil | à l'ouverture ; au défi, jusqu'au lever du rideau | les poses et les croix seules | 0 | 0 |
| É1 Sol | au premier geste | une vague de bourdon tout de suite, puis vagues et textures rares | 0,35 | 0 |
| É2 Voix | à la première pièce, ou après 90 s | l'ambiance telle qu'aimée : 1re voix, courtoisie, écho rare | 0,55 | 0 |
| É3 Pouls | c ≥ T/3 | en plus, des bouffées de pouls ; la 2e voix si gagnée | 0,8 | une figure |
| É4 Ciel | c ≥ 2T/3 | séries de pouls plus serrées, échos plus fréquents, la 3e voix si gagnée | 1,0 à 1,2 | 0 |
| Bouquet | à la victoire | trois notes en accord sous la mélodie | — | 0 |

Les gains sont ceux de B, **à régler à l'oreille**, sous une borne : crête sous 0,1575 à tous les étages,
sur les cinq banques (B ne l'a mesuré qu'au Pré). Selon B, É3 est à peu près le niveau déjà entendu ; É2
sonne donc plus bas que l'ambiance approuvée. L'écoute doit le comparer à l'ambiance plate.

**Monter vite, descendre lentement** (B). Un étage s'ouvre à la pose qui franchit le seuil. Après
« Annuler », on descend d'un étage à la fois, au plus tôt 20 s après le dernier changement.

**Réfléchir ne fait rien baisser** (B). Cinq minutes sans pièce : l'étage tient.

**Les respirations** (B). Le pouls joue par séries de 3 à 5 bouffées, puis se tait 45 à 90 s (20 à 40 s en
É4), sur l'horloge de la musique. Ce sont nos « aires de repos ».

**Le silence** : au moins 30 % à tous les étages, comme décidé. B accepte 10 % en haut ; pas moi. Ses
mesures donnent 31 % en É4, au Pré seulement, avant mes échos en plus : c'est juste. Si le test échoue, les
échos en plus cèdent d'abord, puis les séries de pouls s'espacent. La densité ne monte donc plus après É2.

**Les échos** [mien, d'après A et B]. Aujourd'hui, 3 poses sur 10 reçoivent un écho, jamais deux en 6 s. En
É4 : 5 sur 10, jamais deux en 4 s. La musique répond au geste, comme dans *The Deep*. C'est une retouche
d'une règle décidée : question 1.

### 5.3 Le tempo et les poses

- **Les poses restent libres et immédiates** (A, B). Calée sur la croche, une pose attendrait jusqu'à 375 ms
  à 80 BPM [calcul].
- **Un tempo par univers, qui n'accélère jamais** (B) : 80 BPM au Pré, 92 à l'Atelier, 72 à Flotte, 66 au
  Jardin [supposé]. Le contre-modèle, selon B (non contrôlé) : *Tetris* sur NES, qui accélère quand la pile
  monte.
- **Un rythme n'est exact qu'à l'intérieur d'un même son.** Deux sons séparés peuvent glisser de 23 ms sur
  Android. Donc une bouffée = une mesure = un seul son. Entre deux bouffées, au moins une mesure de silence :
  après un silence, l'oreille n'attend pas de temps exact. D'où le rejet des vagues enchaînées de A.
- **La musique se cale sur le joueur** (B, comme *Hi-Fi Rush*) : une série part un temps après la dernière
  pose.
- **La courtoisie reste à 2 s.** A la baissait à 0,4 s en haut : c'est retoucher le phrasé aimé.

**Le pouls de chaque univers** (B), sous les poses : au Pré, une basse pincée et feutrée, et une graine
secouée sur les temps 2 et 4 (le hochet de *The Deep*) ; à l'Atelier, deux cellules de verre ; à Flotte, un
réacteur en FM ; au Jardin, des gouttes sur un bol grave. Risque : au Pré, la basse pincée ressemble à la
pose ; l'oreille tranchera.

### 5.4 La victoire

Aujourd'hui, l'ambiance s'efface en 0,5 s et la grille joue sa mélodie, une colonne toutes les 0,09 s.

1. **Le bouquet de B.** Sur la première note, trois notes de la 1re voix en accord de tonique (Mi4, La4, Do♯5
   au Pré). Le pouls s'efface en 0,3 s, le bourdon en 0,5 s. Les notes de voix finissent seules (1,35 à
   1,42 s) : dans macroquad, un volume vaut pour toutes les copies d'un son, et effacer une note de voix
   effacerait celle du bouquet [vérifié]. Fini vers 1,4 s, quelle que soit la taille. Rien en réglage
   « vitesse », où les étoiles viennent à +0,1 s.
2. **La vague des pièces à 0,09 s** (A). Aujourd'hui à 0,06 s, elle finit 0,27 s avant la mélodie sur une
   10×10 [calcul]. Recalée, chaque pièce saute avec sa note. Coupée en Animations réduites.
3. **Le halo de A** (une note une colonne sur deux) reste une **variante d'écoute**. Il finit à
   n × 0,09 + 0,8 s : 1,79 s sur une 11×11, 2,06 s sur une 14×14 [calcul]. Il déborde sur l'étoile, sauf à le
   couper à 1,5 s.

**Écart avec le verdict musiques**, qui écartait l'accord de résolution : le bouquet est sous la mélodie,
fini avant les étoiles, mais c'est un changement (question 2). L'explosion, c'est la mélodie : la chute
après la montée, celle qui émeut le plus (*Music Perception*, 2019).

### 5.5 Erreurs, indices, Annuler, Brouillon, reprise

- **Erreur** : rien ; le jeu la montre déjà. Dans le Papier, rien à trahir : l'API ignore la justesse.
- **Indice** : −6 dB pendant 2 s, sur l'indice affiché ; pas de changement d'étage.
- **Annuler, Refaire** : c suit la grille ; on descend lentement.
- **Brouillon** : les pions fantômes ne comptent pas. Rien ne change : le Brouillon, c'est réfléchir.
- **Pause** : fondu de 0,3 s ; l'étage est gardé.
- **Reprise** : l'étage se recalcule depuis c ; on remonte d'un étage toutes les 2 s, depuis É1 (B).

### 5.6 Les grilles et les modes

| Grille | Pièces | É3 à | É4 à | Durée typique [supposé] |
|---|---|---|---|---|
| 5×5 | 5 | 2 | 4 | une minute |
| 8×8 | 8 | 3 | 6 | 2 min |
| 11×11 | 11 | 4 | 8 | 4 à 6 min |
| 10×10, deux par ligne | 20 | 7 | 14 | 4 à 9 min |
| 14×14 (plus tard) | 14 | 5 | 10 | jusqu'à une heure |

- **Une 5×5** n'a qu'une marche audible (mesuré par B). Je l'accepte : le bouquet la finit.
- **Une grille d'une heure** : celle du brief est un Lucifer, qui reste muet. Pour les longues grilles à
  venir hors Lucifer, É3 devient un long plateau, tenu par les respirations.
- **Où** : campagne, réserve, défi, cartes postales. **Jamais** au tutoriel, au Chrono, en Lucifer, à
  l'Épreuve ni à la Porte : c'est décidé, je ne le rouvre pas.
- **Le défi du jour** (A, B) : silence tant que le rideau est baissé ; la graine vient du numéro du jour :
  toute la famille entend la même matière.
- **D'une grille à l'autre** [mien]. Chaque grille repart du calme, comme *The Deep* (les autres niveaux,
  je ne les ai pas vérifiés). Le lien
  existe déjà : la première phrase de la grille suivante cite l'air qu'on vient de gagner. Pas d'arc sur la
  séance : la musique grossirait à mesure qu'on joue.

### 5.7 Les voix 2 et 3, le soir

- **Les voix 2 et 3** (40 et 120 grilles) n'alourdissent jamais le début : la 2e entre en É3, la 3e en É4.
  Avant elles, la montée existe déjà par le volume, le pouls et les échos.
- **Le soir** (21 h à 9 h) : même forme, 3 dB plus bas, sans pouls (A). Les grillons en mesure de B
  attendent l'écoute du soir.
- **Animations réduites** : aucun effet visuel au rythme.

---

## 6. Ce qu'elle demande au code, et comment la tester

### 6.1 `ambiance.rs` (reste pur)

- Un petit type d'étage. Entrées : `on_geste()`, `pieces(c, total)`, `reprendre(c, total)`, et les existantes
  `on_pose(degre)`, `on_indice()`, `on_victoire()` (qui reçoit le bouquet). Aucune ne parle de justesse.
- Le gain d'étage s'applique au volume de chaque note émise. Piège : `set_sound_volume` règle toutes les
  copies d'un son ; après une pause, le fondu de retour doit viser le gain de l'étage.
- Une figure de pouls par univers, absente le soir.
- **Trois règles qui changent** (question 1) : « jamais de battue » devient « jamais de battue continue ni
  jouée note à note » ; « deux voix au plus » devient « deux voix mélodiques, plus le pouls » ; l'écho rare
  devient plus fréquent en É4.

### 6.2 `play.rs`

Des appels aux endroits existants : `handle_tap` (`Crossed`, `Placed`, `Won`), le glissé de croix, Annuler et
Refaire, l'indice affiché, le rideau, la pause, `restore`, `finish`. **Jamais `solution`, jamais
`Tap::Wrong`.** Un seul rédacteur. La v1.3 doit déjà y brancher les ambiances : si la montée est décidée
avant, ces appels s'écrivent une seule fois.

### 6.3 Mémoire, calcul, latence

| Banque [mesuré] | Aujourd'hui | Marge sous 30 s | Figure de pouls |
|---|---|---|---|
| Pré, jour | 26,92 s | 3,08 s | 3,0 s (une mesure à 80 BPM) |
| Atelier | 27,08 s | 2,92 s | 2,9 s |
| Flotte | 28,26 s | 1,74 s | 1,7 s (une demi-mesure) |
| Jardin | 28,24 s | 1,76 s | 1,7 s (une demi-mesure) |
| Pré, soir | 28,15 s | 1,85 s | aucune |

- **Mémoire** : en natif, `quad-snd` convertit tout en 44 100 Hz stéréo, soit 352,8 Ko par seconde
  [vérifié] ; 30 s font 10,6 Mo, une ambiance à la fois. B voulait 3,3 s au Pré (30,2 s) ; je dis 3,0 s.
- **Une franchise, reprise de B** : les voix 2 et 3 ne tiennent pas sous 30 s. A les y fait tenir en
  raccourcissant les sons aimés. Pas sans l'accord du propriétaire : question 3.
- **Calcul** : 23 à 43 ms par banque sur un portable [mesuré], 3 à 10 fois plus sur téléphone [supposé] ;
  coroutine, un son par image.
- **Latence** [vérifié dans le code, non mesuré sur appareil] : jusqu'à 16,7 ms (l'image), plus 23,2 ms sur
  Android (le tampon). D'où les règles du §5.3.

### 6.4 Les tests

- **Tests du module pur** : poses justes ou fausses, même sortie bit à bit ; cinq minutes sans geste ne
  changent rien ; Annuler ne descend jamais de deux étages ; même jour, même musique ; crête sous 0,1575 et
  30 % de silence à chaque étage, sur les cinq banques ; bouquet muet à +1,7 s ; banque sous 30 s.
- **Écoute hors jeu** (`examples/audition.rs`, comme l'étape 0), au Pré : une 5×5 d'une minute ; une 9×9 de
  8 min 30 (trois pièces en 140 s, cinq minutes sans pièce, une pièce annulée, la cascade). Trois versions :
  ambiance plate, montée avec bouquet sobre, montée avec halo. Sons calés sur le tampon d'Android.
- **À l'oreille, par le propriétaire**, au casque puis sur le téléphone : la montée s'entend-elle ? le
  pouls presse-t-il ? une note prise pour une pose ?
- **Sur appareil** : mémoire, temps d'image, onglet caché.

---

## 7. Ce qui est écarté, et pourquoi

| Idée | Origine | Raison |
|---|---|---|
| L'élan ; exposant et plafond par taille | A | Punit la réflexion (§5.1) ; les fractions suffisent |
| Vagues pulsées enchaînées | A | 23 ms de glissement entre deux sons sur Android |
| Réponses calées, courtoisie à 0,4 s | A | Retouche le phrasé aimé ; trop près des poses |
| Raccourcir bourdons et 1re voix | A | Sons aimés : question 3 |
| Halo par défaut ; étoile accordée | A | Déborde dès la 11×11 ; inutile si le bouquet finit avant |
| Décor qui s'éclaire | A | Autre chantier ; attend |
| Chrono, Lucifer | A, B | Décidé : jamais |
| Silence à 10 % ; grillons en mesure | B | La règle des 30 % tient ; les grillons attendent l'écoute du soir |
| Arc sur la séance | mien | La musique grossirait à mesure qu'on joue |

---

## 8. Le plan

| Étape | Contenu | Coût | Ce qu'elle vérifie | Continuer si… / s'arrêter si… |
|---|---|---|---|---|
| **0. Montée pure et écoute** | `ambiance.rs` : étages, gains, échos, figure du Pré, bouquet, tests. `examples/audition.rs` : les WAV du §6.4. Rien dans `play.rs` | S | Le goût du propriétaire ; zéro fuite ; crête et silence | Il la garderait : on continue. Le pouls presse : volume seul. Trop sage : É4 jusqu'à la crête permise, séries serrées ; doubler la figure à l'octave (B) coûte 1 Mo et casse le budget : question 3. Rien ne s'entend : ambiance plate |
| **1. Branchement** | Les appels de `play.rs`, dans la même passe que le branchement prévu des ambiances ; Pré seul | M | Mémoire et temps d'image sur le plus vieux téléphone et le web ; reprise ; rideau | Puis deux semaines en famille ; on s'arrête si personne ne la laisse allumée |
| **2. Bouquet et vague** | Le bouquet choisi ; la vague à 0,09 s | S | Bouquet muet à +1,7 s ; vague coupée en Animations réduites | La victoire ne paraît pas plus longue |
| **3. Autres univers** | Figures de l'Atelier, de Flotte, du Jardin, dans le budget | M | Écoute par univers ; aucune note prise pour une pose | Sinon, cet univers monte par le volume seul |
| **4. Voix 2 et 3, soir** | Selon les questions 3 et 4 | M à L | Variété sur 30 min ; mémoire | Seulement si l'étape 1 a tenu |

**Dans la v1.3** : les étapes 0, 1 et 2 pour le Pré, et la 3 si l'écoute a plu ; l'étape 0 avant le
branchement des ambiances. **Plus tard** : l'étape 4, avec les paliers de 40, 120 et 320 grilles.

**À ne pas faire** : accélérer le tempo ; caler les poses ; enchaîner des mesures ; baisser la musique
quand on réfléchit.

---

## 9. Questions au propriétaire

1. **Le pouls et les échos** : dès le tiers des pièces, un rythme doux par bouffées, avec de longs silences ;
   en haut, des échos plus fréquents. Ce sont des entorses à « jamais de battue », à « deux voix au plus » et
   à l'écho rare. Les gardes-tu après l'écoute, ou une montée par le volume seul ?
2. **Le bouquet** : à la victoire, un accord sous la mélodie au lieu de l'effacement, muet avant la première
   étoile. Sobre, avec halo, ou rien ?
3. **La mémoire des voix 2 et 3** : 33 à 35 s par ambiance (environ 12 Mo sur Android, une seule à la fois),
   ou 30 s en raccourcissant un peu les bourdons et les notes que tu as aimés ?
4. **Quand** : la montée dès la 1re musique (10 grilles), ou seulement avec la 2e voix (40 grilles) ?
5. **La vague des pièces** recalée sur la mélodie change la victoire pour tout le monde, même sans ambiance.
   D'accord ?

**Réponse du propriétaire (1/12/2026, après l'écoute dans l'appli d'essai)** : question 1, « Je la garde » :
le pouls et les échos restent, pas de montée par le volume seul. Les questions 2 à 5 attendent ; la v1.3 part
avec ce qui est branché : le bouquet sobre, muet avant la première étoile ; une seule voix par univers (30 s) ;
la montée dès la 1re musique (10 grilles) ; la vague des pièces inchangée (0,06 s).
