# Une musique qui monte, du silence au bouquet : proposition

Conventions du verdict précédent. **[vérifié]** : lu à la source ou dans le code. **[mesuré]** : compté par un petit
programme hors du dépôt, qui utilise `regions::ambiance` tel quel. **[calcul]** : déduit du code ou des chiffres.
**[supposé]** : jugement sans essai. **[mien]** : idée que j'ajoute. Je n'ai pas pu regarder de vidéos de parties ;
les pages web ont été lues par un outil qui les résume, d'où viennent les courtes citations.

---

## 0. En bref

*Tetris Effect* part d'une note tenue ; les gestes jouent des sons accordés ; une pulsation vient vers 50 s ; les
grands changements tombent au tiers et aux deux tiers des lignes. Même forme pour Notoca, sans chronomètre qui
presse.

- **Ce qui fait monter** : les pièces posées. Ni la solution, ni le solveur, ni les croix, ni la justesse.
- **Cinq étages** : rien avant le premier geste ; le bourdon à mi-voix ; l'ambiance déjà aimée ; au tiers des
  pièces, un « pouls » par bouffées ; aux deux tiers, tout à plein.
- **La montée tient surtout au gain**, gratuit en mémoire : 12 dB en trois marches sur une 9×9 simulée, une
  seule grande marche sur une 5×5. Plus une figure rythmique pré-rendue de 3,3 s.
- **Les notes de pose restent libres et immédiates** : c'est la musique qui se cale sur le joueur.
- **À la victoire, un bouquet** : un accord de l'ambiance sous la mélodie de la grille, éteint avant la première
  étoile.

---

## 1. Comment fait *Tetris Effect*

### 1.1 Ce qui est établi

**L'équipe** : Enhance, Monstars et Resonair ; Tetsuya Mizuguchi produit, Takashi Ishihara dirige, Hydelic
compose (2018) [vérifié, Wikipédia].

**Un niveau.** Le Voyage compte 27 niveaux. Un niveau dure 30 lignes en Débutant, 36 en Normal, 48 en Expert. Il a
trois vitesses : la deuxième au tiers des lignes, la troisième aux deux tiers. La vitesse ne fait pas que monter :
*Sunset Breeze* va 4, 1, 4 ; *Deserted* va 11, 8, 6 [vérifié, wiki Hard Drop].

**Une montée écoutée seconde par seconde** : le premier niveau, *The Deep*, analysé par Nicoletta Nomicou
[vérifié, Game Developer, 2019].

- Au départ, une seule note grave tenue, la tonique.
- Chaque déplacement ou rotation ajoute un fragment de voix accordé : chaque joueur entend une mélodie différente.
- Vers 30 s, des notes longues ; vers 50 s, un hochet sur les temps, « la première fois qu'il y a un sens du
  rythme » ; vers 1 min 10, des croches.
- À 12 lignes (le tiers) : une batterie, puis un couplet chanté ; plus tard, le refrain.
- Une pièce posée donne un son percussif ; une ligne complétée, un motif qui change à chaque fois.
- Dans la Zone, un filtre coupe les aigus, les voix se taisent, chaque ligne joue un accord.
- À 36 lignes, un dernier motif ferme le morceau.

Donc : **les premières couches viennent avec le temps** (30 s, 50 s), **les grands changements avec les lignes**.

**Les auteurs.** Pour Hydelic, les images changent à certains nombres de lignes, et le tempo avec elles
[vérifié, Splice, 2019]. Mizuguchi : ils ont voulu « créer la musique à partir des sons du jeu lui-même » ; ils
découpent les sons et les attachent à chaque action [vérifié, Wccftech, 2019] ; on doit pouvoir se détendre
[vérifié, GameDaily, 2018].

**Le GDC 2019** [vérifié, compte rendu de Famitsu]. Le studio vise un équilibre « 1 pour 1 pour 1 » entre jeu,
image et son, pensés ensemble dès le début. La première maquette sous-marine était si calme que des testeurs se
sont endormis. L'équipe a concentré les effets sur les moments forts (la pièce qui tombe, la ligne qui part), au
centre de l'écran. La vitesse peut ralentir puis repartir. Le Voyage a reçu des « aires de repos ». Côté image,
les graphistes ajustent les couleurs à la musique [vérifié, Splice].

**La Zone** se remplit par quarts (8 lignes par quart en Normal) ; les pièces s'arrêtent, les lignes s'empilent
en bas [vérifié, guide officiel].

### 1.2 Ce qui reste supposé

- **Les sons d'action sont-ils calés sur la mesure ?** Probable : Mizuguchi le dit de *Child of Eden*, un article
  le dit de *Rez* (§2), un critique écrit que chaque mouvement « tombe avec la musique » [vérifié, Vice, 2024].
  Mais aucune source de l'équipe ne le dit de *Tetris Effect*. **[supposé]**
- Non lus : la conférence du GDC (seulement son compte rendu), l'article de PC Gamer (page vide).
- Piège évité : un résumé automatique prêtait à *Tetris Effect* un séquenceur « en temps musical » ; l'article
  parlait de *Hexagroove* [vérifié].

### 1.3 Ce que Notoca en garde

Partir d'une seule chose et ajouter des couches qui s'entendent ; faire du geste un instrument (la ligne de la
pièce donne déjà sa note) ; changer sur les moments forts, ici la pose ; prévoir des repos ; ne pas laisser le
calme sans réponse.

---

## 2. Les précédents, et ce qu'on en retient

| Jeu | Ce qu'il fait | À retenir |
|---|---|---|
| *Rez* | Tirs et explosions calés « en temps et en tonalité » ; le morceau démonté pour être superposé au fil du niveau [vérifié, blog PlayStation] | Le jeu joue les couches ; le joueur orne |
| *Child of Eden* | Jeu découpé en 16 et 32 temps ; les sons du joueur jouent « dans ce rythme » [vérifié, Game Developer] | Caler les sons, une règle chez Mizuguchi |
| *Lumines* | Une ligne de temps balaie l'écran en deux mesures [vérifié, Wikipédia] | L'horloge musicale devient une règle |
| *Mini Metro* | La boucle du jeu sert de séquenceur ; au plus 7 lignes ; les actions groupées « s'égrènent en rythme » [vérifié, Designing Sound] | Plafonner la densité |
| *Hexcells* | Chaque clic « tinte » et se fond dans la musique [vérifié, Kotaku] | Le plus proche : une déduction où le clic est une note |
| *Proteus* | La musique change avec le lieu, la saison, l'heure [vérifié, Game Developer] | Le soir a des précédents |
| *Journey* | « Un seul thème, qui évolue tout au long du jeu » [vérifié, The Sixth Axis] | Une matière qui grandit |
| *Ape Out* | Le tempo monte au fil de l'album ; le batteur traîne ou devance selon l'intensité [vérifié, NY Game Critics] | Une intensité au service de la violence |
| *Hi-Fi Rush* | « Penser à l'envers » : l'animation tombe sur le temps quoi que fasse le joueur [vérifié, UnGeek] | La musique se plie au joueur |
| *Thumper* | Musique et effets confondus ; des bourdons qui donnent « un sentiment intense d'effroi » [vérifié, Game Developer] | Ce qu'on ne veut pas : la tension comme moteur |
| *Tetris* (NES) | La musique accélère quand la pile atteint la 15e ligne [vérifié, forum TetrisConcept] | Le contre-modèle : la musique alarme |
| *Electroplankton* | Jouer de la musique, ou écouter [vérifié, Wikipédia] | Un jouet, pas une course |

Non étudiés : *Sayonara Wild Hearts*, *Sound Shapes*.

**La théorie.**

- **Couches verticales** : des sons joués ensemble, que le jeu ajoute ou retire. Dans *Spyder*, elles « donnent un
  sentiment d'accomplissement et de progression » [vérifié, W. Phillips, 2021].
- **Montée et chute.** Dans la musique électronique, sur 24 auditeurs, la « chute » qui suit la montée donne une
  réponse de la peau nettement plus forte que le reste [vérifié, Solberg et Dibben, 2019]. Notre chute, c'est la
  victoire.
- **Pas trop.** La préférence suit le plus souvent un U renversé (50 études sur 57) : on aime une complexité
  moyenne [vérifié, Chmiel et Schubert, 2017]. Le sommet doit rester modéré.
- **L'oreille et le temps.** Dans une suite régulière, on entend un décalage de 6 ms sous 240 ms d'intervalle, de
  2,5 % au-delà [Friberg et Sundberg, 1995 : résumé lu, article non lu].

**Ce qui enchante** : le geste qui devient musique ; des couches qu'on entend arriver ; une détente après la
montée ; des repos. **Ce qui fatigue** : un sommet tenu ; la musique qui sonne l'alarme ; trop de notes ; un calme
sans réponse.

---

## 3. La proposition pour Notoca

### 3.1 Le principe

La montée appartient à l'ambiance. **Sans ambiance, rien ne change** : silence par défaut, poses, mélodie de
victoire. L'interrupteur existe (`ambient_level` : 0 éteint, 1 à 3 volume) [vérifié]. On ne retouche ni les cinq
banques ni leur phrasé : la montée les enveloppe.

### 3.2 Le paramètre : l'étage

**Ce qui entre** : les pièces sur la grille, *c* (toutes, même une pièce fausse du futur Papier) ; le total
*T* = N × k (k = 2 en « Deux par ligne ») ; le premier geste ; le temps de jeu, pour une seule porte.

**Ce qui n'entre jamais** : la solution, le solveur, la justesse, les erreurs, les indices, les croix (les croix
automatiques en posent des dizaines d'un coup). Les autres pistes du brief :

- **les déductions** demandent le solveur, donc la solution : exclues ;
- **les lignes et régions closes** : à une pièce par ligne, chaque pièce en ferme trois ; c'est le même compte ;
- **l'élan** (poses rapprochées) enrichirait la musique de la joueuse rapide et presserait le débutant : écarté ;
- **la taille et la difficulté** n'entrent que par *T* : les seuils sont des fractions.

| Étage | S'ouvre quand… |
|---|---|
| É0 Seuil | au début (au défi : jusqu'au lever du rideau) |
| É1 Sol | au premier geste |
| É2 Voix | à la première pièce, ou après 90 s de jeu |
| É3 Pouls | c ≥ T/3 |
| É4 Ciel | c ≥ 2T/3 |
| Bouquet | à la victoire |

**Le tiers et les deux tiers** sont les seuils de *Tetris Effect* [vérifié]. Dans ce genre, les dernières pièces
viennent souvent en cascade [supposé] : le sommet tombe avec la fin. **Les 90 s** : sur une grande grille, la
première pièce peut tarder ; le temps ouvre la porte de la voix, jamais plus haut [supposé : la porte n'a pas
servi dans mes deux essais].

**Monter vite, descendre lentement.** Un étage s'ouvre à la pose qui franchit le seuil. Après « Annuler », on ne
descend que d'un étage à la fois, et au moins 20 s après le dernier changement. Dans mon essai, la pièce qui
ouvre É4, annulée puis reposée 4 s plus tard, n'a fait aucune descente [mesuré].

**Réfléchir ne fait rien baisser.** Cinq minutes sans pièce sur une 9×9 : l'étage tient, la musique aussi
(−38 dB RMS, 42 % de silence, 22 déclenchements par minute) [mesuré].

**Selon la taille** [calcul] (MAX_N vaut 11 dans le code ; la formule vaut aussi pour 14×14) :

| Grille | Pièces | É3 à | É4 à | Temps cible typique |
|---|---|---|---|---|
| 5×5 | 5 | 2 | 4 | ≈ 35 s |
| 8×8 | 8 | 3 | 6 | ≈ 2 min |
| 11×11 | 11 | 4 | 8 | ≈ 4 à 6 min |
| 10×10, deux par ligne | 20 | 7 | 14 | ≈ 4 à 9 min |

### 3.3 Les couches, dans l'ordre

Le gain d'étage multiplie tout ce que joue le séquenceur : 0,35 en É1, 0,55 en É2, 0,8 en É3, 1,2 en É4. É3 est
à peu près le niveau des écoutes déjà faites ; É4 le dépasse de 1,6 dB, sous le plafond de crête.

| Étage | Ce qu'on entend | Source | Mémoire en plus |
|---|---|---|---|
| É0 | les poses et les croix seules | `sfx.rs` | 0 |
| É1 | une vague de bourdon tout de suite, puis vagues et textures rares, bas | banque existante | 0 |
| É2 | l'ambiance telle qu'aimée (1re voix, courtoisie, écho rare) | séquenceur existant | 0 |
| É3 | en plus, des bouffées de pouls sous les poses | une figure | ≈ 3 s, 1,2 Mo |
| É4 | tout à plein ; la texture de l'univers répond parfois à une pose ; séries plus serrées | banque existante | 0 |
| Bouquet | trois notes de la 1re voix en accord sous la mélodie | banque existante | 0 |

**Le pouls du Pré**, dans l'essai : une mesure à 80 BPM, huit croches pincées et feutrées de La2 à Mi3, surtout
sur La et Do♯ (communs aux deux accords du bourdon), et une graine secouée très douce sur les temps 2 et 4, clin
d'œil au hochet de *The Deep*. Durée 3,3 s, 1,16 Mo en natif, synthèse en 0,9 ms, crête 9,2 dB sous une pose
[mesuré].

**Les séries.** Une bouffée = une mesure = un seul son. Séries de 3 à 5 bouffées, à 2 à 4 mesures d'écart (1 en
É4), puis une respiration de 45 à 90 s (20 à 40 s en É4), réglée par l'horloge de la musique, jamais par le
joueur : les aires de repos [mien].

**L'essai** [mesuré], sons calés sur le tampon Android : une 9×9 de 8 min 30 (trois pièces en 140 s, cinq minutes
sans pièce, la cascade) et une 5×5 d'une minute.

| Étage | RMS 9×9 | Crête 9×9 | Silence 9×9 | Déclench. / min 9×9 | RMS 5×5 |
|---|---|---|---|---|---|
| É1 | −46,4 dB | 0,024 | 47 % | 10 | −46,2 dB |
| É2 | −42,1 dB | 0,056 | 45 % | 23 | −46,6 dB |
| É3 | −37,9 dB | 0,104 | 38 % | 23 | −36,5 dB |
| É4 | −34,2 dB | 0,131 | 31 % | 23 | −37,4 dB |

Ce que cela dit, franchement :

- **C'est le gain qui fait la montée** : sans lui, 2,5 dB d'écart seulement.
- **Sur la 9×9, trois marches d'environ 4 dB.** La densité, elle, ne monte plus après É2.
- **Sur la 5×5, une seule vraie marche**, en É3 : É2 ne dure que 10 s (la courtoisie y tait la voix), É4 7 s.
- **Ce n'est pas encore une explosion**, plutôt une houle. Trop sage ? On serre les bouffées d'É4, ou on y double
  la figure à l'octave (≈ 1 Mo de plus).
- **Les crêtes restent sous le plafond** de l'ambiance (0,158) et sous une pose (0,298).

Le rendu reste **à écouter** : je ne peux pas entendre ces fichiers.

### 3.4 Le tempo ; les poses calées ou libres

**Le moteur** [vérifié dans le code de `quad-snd`, non mesuré sur appareil]. En natif, le mélangeur lit les ordres
« jouer » une fois par tampon : un son part au tampon suivant (1 024 trames sur Android, 23,2 ms ; 4 096 sur
ordinateur, 92,9 ms). Sur le web, il part à l'image près. Deux sons demandés ensemble partent ensemble.

**Un rythme joué note par note** [calcul] : croches à 80 BPM (375 ms), seuil d'environ 9,4 ms. Web : 8,3 ms
d'écart. Android : 9,9 ms en moyenne, 26,7 ms au plus, 35 % des intervalles au-dessus du seuil. Ordinateur :
jusqu'à 96 ms. **Un rythme n'est exact qu'à l'intérieur d'un même son** : d'où des bouffées d'une mesure, un seul
son chacune, séparées par des silences.

**Les poses restent libres et immédiates.** La note de pose est le retour du geste ; calée sur la croche, elle
attendrait jusqu'à 375 ms [supposé : le toucher paraîtrait mou]. Et une partie n'a pas de battue continue. Comme
dans *Hi-Fi Rush*, **la musique se cale sur le joueur** [mien] : chaque série part un temps après la dernière
pose.

**Un tempo par univers, qui n'accélère jamais** (le contre-modèle de *Tetris* NES) : 80 BPM au Pré, 92 à
l'Atelier, 72 à Flotte, 66 au Jardin [supposé, à régler à l'écoute].

### 3.5 La victoire : le bouquet

Aujourd'hui, l'ambiance s'efface en 0,5 s et la grille joue sa mélodie seule, une note par colonne toutes les
90 ms [vérifié, `finish`]. Je propose : sur la première note, l'ambiance joue l'accord de tonique avec trois notes
de sa 1re voix (Mi4, La4, Do♯5 au Pré). Rien d'autre : un oiseau final tomberait sur le reniflement du hérisson
(+0,15 s). Le pouls s'efface en 0,3 s, le reste en 0,5 s.

Au Pré [mesuré], le bouquet ajoute 0,8 à 1,7 dB aux 1,5 s de victoire : un accent, pas une explosion ;
l'explosion, c'est la mélodie. La crête de l'ambiance y monte à 0,13 et 0,15, sous le plafond de 0,158 (de justesse
sur la 5×5) ; celle du mélange ne bouge pas. À +1,7 s, il s'est tu, et c'est voulu : la première étoile joue Do6 et
Sol6 [vérifié, `synth_star`], à un demi-ton du Do♯ du Pré [calcul]. Ailleurs, les notes de voix durent 1,35 à
1,42 s : elles se taisent aussi avant l'étoile [calcul].

**Écart avec le verdict**, qui écartait un accord *après* la victoire, mêlé aux étoiles : le bouquet est *sous* la
mélodie, fini avant elles. Avec le réglage « vitesse » (étoiles à +0,1 s), pas de bouquet.

### 3.6 Erreurs, indices, Brouillon, reprise

- **Erreur** : rien, comme au verdict ; le jeu la montre déjà. Dans le Papier, une pièce fausse compte comme une
  pièce : l'API ne reçoit même pas la justesse.
- **Indice** : −6 dB pendant 2 s, comme prévu ; pas de changement d'étage.
- **Brouillon** : les pions fantômes ne comptent pas, et rien d'autre ne change. On pourrait réduire la musique au
  bourdon, comme la Zone suspend le temps. Mais le Brouillon, c'est réfléchir : la baisser serait trahir la
  règle d'au-dessus.
- **Reprise** : l'étage se recalcule depuis la grille ; on remonte d'un étage toutes les 2 s environ, depuis É1.
  Une grille reprise aux trois quarts ne s'ouvre pas sur le sommet.

### 3.7 Les modes, les univers, le soir

**Où.** Campagne (Facile à Expert), réserve, défi, cartes postales. Jamais au tutoriel, au Chrono, en Lucifer, à
l'Épreuve ni à la Porte, comme décidé. Le Chrono ressemble le plus à *Tetris Effect* (une manche, un but), mais une
course n'a pas besoin qu'on la presse (question 5).

**Le défi du jour** [mien] : la graine de la musique est le numéro du jour ; toute la famille entend la même
matière, chacun la joue à sa façon. Elle part au lever du rideau. **Sur une grille d'une heure**, É3 est un long
plateau, tenu par les respirations et les grandes pauses du séquenceur.

**Le pouls de chaque univers**, dans la gamme des poses (Jardin à 225 Hz compris) [supposé] : basse pincée et
graine au Pré ; deux cellules de verre qui s'emboîtent à l'Atelier ; un réacteur en FM, sans attaque, à Flotte ;
des gouttes sur un bol grave au Jardin.

**Les voix 2 et 3** (40 et 120 grilles dans l'univers) deviennent la matière des étages hauts : la 2e apporte le
pouls, la 3e un vrai ciel (les clochettes prévues au Pré). Avant, É3 et É4 existent par le gain et les réponses :
la montée est là dès la 1re musique, le cadeau l'enrichit (question 4).

**Le soir** (21 h à 9 h) : même forme, en plus petit : gains 3 dB plus bas, tempo 15 % plus lent ; au Pré, le
pouls de nuit, ce sont les grillons en mesure [supposé]. **Animations réduites** : aucun effet visuel au rythme.

---

## 4. Ce que cela demande au code

### 4.1 `ambiance.rs` (pur)

- **L'étage et ses gains**, dans le séquenceur ou un petit type à côté. Entrées : `on_geste()`, `on_pose(degre)`
  (existe), `pieces(c, total)`, `reprendre(c, total)`, `on_victoire()` (existe, reçoit le bouquet). Aucune ne
  parle de justesse.
- **Une figure par univers** dans la banque, rôle `Pouls`.
- **Règles et tests qui changent** : « jamais de battue » devient « jamais de battue continue, ni jouée note à
  note » ; « polyphonie ≤ 2 » devient « deux voix mélodiques, plus le pouls » ; « 30 à 50 % de silence » vaut pour
  É1 et É2, et j'accepte jusqu'à 10 % en É3 et É4 [supposé].
- **Tests nouveaux** : mêmes poses, même musique, justes ou non ; cinq minutes sans geste ne changent rien ;
  « Annuler » ne descend jamais de deux étages ; bouquet muet à +1,7 s.

### 4.2 `sfx.rs`

Rien : les poses restent libres. Accorder l'étoile sur l'univers (S) serait inutile tant que le bouquet finit avant.

### 4.3 `play.rs`

Des appels aux endroits existants : `handle_tap` (Placed, Won), Annuler et Refaire, le rideau, la pause,
`restore`, `finish`. Le compte, c'est `stars.count_ones()` (plus tard, avec les pièces du Papier) ;
**jamais `solution`**. Fondus par `set_sound_volume`, image par image. Un lot à lui seul (un rédacteur par fichier).

### 4.4 Mémoire, calcul, chargement

| Mesuré | Durée | Natif | Web |
|---|---|---|---|
| Pré, jour | 26,92 s | 9,50 Mo | 5,17 Mo |
| Pré, soir | 28,15 s | 9,93 Mo | 5,40 Mo |
| Atelier | 27,08 s | 9,55 Mo | 5,20 Mo |
| Flotte | 28,26 s | 9,97 Mo | 5,43 Mo |
| Jardin | 28,24 s | 9,96 Mo | 5,42 Mo |
| Figure de pouls (Pré) | 3,30 s | 1,16 Mo | 0,63 Mo |

Le bourdon prend 14,4 à 15,6 s par banque, la 1re voix 10,8 à 11,4 s : il reste **1,7 à 3,1 s** sous 30 s. Avec
la figure, le Pré arrive à 30,2 s [mesuré]. Il faudra regagner environ 1,5 s à Flotte, au Jardin et au soir du
Pré : une figure de 2,4 s, ou des notes de voix de 1,25 s au lieu de 1,4 s.

**Une franchise.** Les voix 2 et 3, faites comme la 1re (huit notes longues), ne tiennent pas sous 30 s. Il faut
choisir (question 3) : des voix en sons courts (2 à 3 s chacune, 33 à 35 s en tout, environ 12 Mo sur Android),
ou 30 s et un bourdon allégé.

**Le calcul.** Une banque se synthétise en 22 à 41 ms sur un portable [mesuré], 3 à 10 fois plus sur téléphone ou
en wasm [supposé] : on garde la coroutine. Une seule ambiance en mémoire à la fois.

### 4.5 Comment le tester

- **Audition hors jeu**, comme l'étape 0 : par univers, une 5×5 et une 9×9 (pause de cinq minutes, une pièce
  annulée), avec et sans bouquet, sons calés sur le tampon Android. Mon essai le fait pour le Pré (quatre WAV).
- **Mesures** : RMS par étage, crêtes, silence à +1,7 s.
- **Sur appareil** : mémoire, temps d'image, fondus, onglet caché, haut-parleur du téléphone.
- **À l'oreille** : la montée s'entend-elle ? Le pouls presse-t-il ? Le bouquet couvre-t-il la mélodie ?

---

## 5. Le plan

| Étape | Contenu | Coût | Continuer si… |
|---|---|---|---|
| 0. Écoute | WAV de la montée du Pré (5×5, 9×9, avec et sans bouquet) | S | il la garderait allumée ; le pouls ne presse pas |
| 1. Étage et gains | `ambiance.rs` pur ; tests d'étage, de Papier, d'Annuler | S | tests verts |
| 2. Branchement | `play.rs` : compte, reprise, rideau, fondus ; Pré seul | M | mémoire et temps d'image tenus sur le plus vieux téléphone |
| 3. Bouquet | accord, fondus, réglage « vitesse », rejeu | S | muet à +1,7 s |
| 4. Autres univers, soir | trois figures, grillons en mesure, budget regagné | M | écoute univers par univers |
| 5. Voix 2 et 3 | selon la question 3 | M à L | si l'étape 2 a plu deux semaines |

**Ce qu'il ne faut pas faire** : accélérer le tempo ; caler les poses ; jouer un rythme note par note ; laisser
entrer la solution, la justesse ou les croix ; baisser la musique quand on réfléchit ; tenir le sommet sans
respiration ; ajouter un effet visuel ou un mot ; retoucher les banques aimées avant l'écoute.

---

## 6. Questions au propriétaire

1. **Le bouquet** : à la victoire, un accord sous la mélodie au lieu d'un effacement, muet avant la première
   étoile. D'accord ?
2. **Le pouls** : dès le tiers des pièces, un rythme doux par bouffées d'une mesure. Ou aucune pulsation ?
3. **La mémoire** : 33 à 35 s par ambiance (environ 12 Mo sur Android, une seule à la fois) pour les voix 2 et 3,
   ou 30 s et un bourdon allégé ?
4. **Quand** : la montée dès la 1re musique (10 grilles), enrichie ensuite par les voix 2 et 3 ? Ou seulement
   une fois la 2e voix gagnée ?
5. **Le Chrono** : toujours sans musique ? Ou, un jour, une montée sur toute la manche (une grille, un étage) ?

---

## Sources

Relues pour ce document, sauf mention.

- Wikipédia, *Tetris Effect* : https://en.wikipedia.org/wiki/Tetris_Effect
- Hard Drop, *Tetris Effect* : https://harddrop.com/wiki/Tetris_Effect
- N. Nomicou, Game Developer, 2019 : https://www.gamedeveloper.com/audio/game-audio-analysis---tetris-effect
- Hydelic, Splice, 2019 : https://splice.com/blog/?p=5870
- T. Mizuguchi, Wccftech, 2019 : https://wccftech.com/interview-tetsuya-mizuguchi-synesthesia-tetris-effect-rez-lumines/
- T. Mizuguchi, GameDaily, 2018 : https://gamedaily.biz/?p=2396
- Famitsu, GDC 2019 : https://www.famitsu.com/news/201903/21173589.html
- Guide officiel (Zone) : https://www.tetriseffect.game/beginners-community-guide/
- Vice, 2024 : https://www.vice.com/en/article/tetris-effect-music-and-movement
- Hexagroove (le piège) : https://filmstories.co.uk/features/latency-what-it-is-and-how-to-minimise-it/
- *Rez Infinite*, blog PlayStation, 2017 : https://blog.playstation.com/archive/2017/10/20/classic-levels-deconstructed-tetsuya-mizuguchi-musician-adam-freeland-dissect-rez-infinites-area-5
- *Child of Eden*, Game Developer, 2011 : https://gamedeveloper.com/design/-i-child-of-eden-i-mizuguchi-demos-his-orchestra-of-blips
- Wikipédia, *Lumines* : https://en.wikipedia.org/wiki/Lumines:_Puzzle_Fusion
- *Mini Metro*, Designing Sound, 2016 : https://designingsound.org/2016/02/18/the-programmed-music-of-mini-metro-interview-with-rich-vreeland-disasterpeace
- *Hexcells*, Kotaku, 2026 : https://kotaku.com/hexcells-logic-puzzle-game-matthew-brown-best-ever-steam-2000717605
- *Proteus*, Game Developer, 2014 : https://www.gamedeveloper.com/audio/the-sound-and-music-of-proteus-an-academic-case-study
- A. Wintory, The Sixth Axis, 2012 : https://www.thesixthaxis.com/2012/03/15/interview-journey-composer-austin-wintory/
- G. Cuzzillo, NY Game Critics, 2019 : https://nygamecritics.com/2019/04/16/the-circle-interview-creator-gabe-cuzzillo-on-how-ape-out-changed-during-5-years-of-development/
- J. Johanas, UnGeek, 2023 : https://ungeek.ph/2023/02/hi-fi-rushs-core-gameplay-mechanic-took-a-year-to-develop-explains-director
- *Thumper*, Game Developer, 2015 : https://gamedeveloper.com/audio/road-to-the-igf-drool-s-i-thumper-i-
- TetrisConcept (forum) : https://tetrisconcept.net/goto/post?id=59938
- Wikipédia, *Electroplankton* : https://en.wikipedia.org/wiki/Electroplankton
- W. Phillips, Game Developer, 2021 : https://www.gamedeveloper.com/blogs/pure-vertical-layering-for-game-music-composers-from-spyder-to-sackboy-gdc-2021-
- R. T. Solberg et N. Dibben, *Music Perception*, 2019 : https://eprints.whiterose.ac.uk/id/eprint/145911/
- A. Chmiel et E. Schubert, *Psychology of Music*, 2017 : https://researchers.westernsydney.edu.au/en/publications/back-to-the-inverted-u-for-music-preference-a-review-of-the-liter/
- A. Friberg et J. Sundberg, *JASA*, 1995 (résumé seulement) : https://doi.org/10.1121/1.413218
- Non lus : la conférence « Making Tetris Effect-ive » (GDC Vault) ; l'article de PC Gamer (page vide).
