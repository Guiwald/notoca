# Verdict du juge : rythme des déblocages et musiques d'ambiance

Ce document tranche entre les propositions A et B sur `progression_musiques/brief.md`. Les décisions de la v1
(`docs/idees/verdict.md`, cité « v1 §… »), du Calendrier vivant (`oeufs_de_paques.md`) et des modes secrets
(`modes_secrets/verdict.md`) ne se rediscutent pas.

Conventions : **[vérifié]** lu à la source ou dans le code ; **[mesuré]** compté par moi, avec un programme hors
du dépôt ; **[calcul]** déduit du code ; **[supposé]** jugement sans essai ; **[mien]** idée que j'ajoute. Code lu
à `cd73e29`, puis relu à `c5028e4` (v1.2, modes secrets lot 1), commité pendant ma lecture.

---

## 1. La réponse courte

**La courbe.** Je suis A : on ne touche à aucun seuil existant, on en ajoute. Le Sentier passe de 12 à 27
bornes et va jusqu'à 1 500 étoiles ; au-delà de 600, seul le défi du jour le nourrit. La patine passe de 5 à
14 paliers par univers et va jusqu'à 1 000 grilles. Les natures alternent. Dans mon modèle, un débutant passe de
24 à 40 surprises sur 300 grilles, de 32 à 59 sur 1 000. Son plus long désert avant 300 grilles tombe de 41 à
27. Sans les musiques, il en garde 48 sur 1 000. B décale Flotte, Jardin et la patine : c'est relever des
seuils annoncés, je l'écarte.

**Les musiques.** Une ambiance par univers, éteinte par défaut. Elle s'ouvre à 10 grilles gagnées dans
l'univers, puis gagne une 2e voix à 40, une 3e à 120, une version du soir à 320. À 700 étoiles, une Boîte à
airs joue les airs des grilles déjà gagnées. Pas de piste : une petite banque de notes synthétisées comme
`sfx.rs`, et un séquenceur pur appelé à chaque image. Gamme des poses, longs silences, jamais de battue,
jamais l'air de la grille à l'écran. Le premier pas : faire écouter au propriétaire une ambiance du Pré
rendue en WAV, hors du jeu. Rien de musical n'entre dans la courbe avant ce test.

---

## 2. Vérification

### 2.1 Les sources

Vingt liens, d'abord ceux qui portent une décision. Une page morte n'est pas fausse : elle est « non lue ».

| Source | Prop. | Ce qu'on lui prête | Verdict |
|---|---|---|---|
| Designing Sound, *Mini Metro* | A, B | la boucle du jeu sert de séquenceur ; une note par ligne ; plafonds de densité | Exact |
| In Motion Magazine, conférence de 1996 | A, B | boucles de 23½, 25⅞, 29 15/16 s ; l'oreille ne garde que les différences | Exact ; la phrase « aussi facile à ignorer qu'intéressante » (B) n'y est pas |
| Wikipédia, *Music for Airports* | B | cette phrase | Exact (pochette de 1978) |
| teropa.info | A | sept boucles, une note chacune | Exact |
| Reverb Machine | B | sept boucles de « ~16 à 33 s » | Partiel : seules 20,1 et 19,6 s chiffrées |
| GameSpy 2008, *Spore* | A | gammes comme filtre ; composer « en probabilités » ; ni distraire ni répéter | Exact |
| GDC Vault, *Spore* | B | musique « non fredonnable », chaînes probabilistes, graines | Page sans résumé : **non vérifiable** |
| Minecraft Wiki, *Music* | A | 10 à 20 min entre deux morceaux | Exact, marqué « à vérifier », comme A le dit |
| PCGamesN, *Minecraft* | B | silences « jusqu'à ~15 min » | **Mort** (404) |
| Lostgarden, *Loops and arcs* | A | arcs consommés, boucles exercées ; « tapis roulant » | Exact |
| Wikipédia, modèle des attentes | A | l'attractif devient attendu puis exigé | Exact |
| Nielsen Norman Group, *Theory of User Delight* | B | ce même modèle ; le ravissement s'érode | **Faux** : ni l'un ni l'autre. L'idée tient par la source de A |
| Méta-analyse de 1999 | A | 128 expériences ; récompense inattendue sans effet | Partiel : 128 et l'effet nul confirmés ; « d = 0,01 sur 9 » non lu |
| Game Developer, 2001 | B | ratio fixe : pause après la récompense | Exact (pause, puis rafale) |
| Game Developer, rétrospective | A | butins aléatoires = ratio variable ; le concepteur en répond | Exact |
| *Journal of Marketing Research*, 2006 | B | l'effort croît près du but | Exact |
| App Unwrapper, *Alto's Adventure* | A | 180 objectifs, un personnage tous les dix niveaux | Exact |
| The Next Web, *Alto's Odyssey* | A | la musique ne réagit pas vraiment | Exact |
| iMore (*Alto*), entretien sur *Proteus*, wiki *Dorfromantik* | B | mode Zen ; algorithme et jeu ; biomes | **Morts** (404) ou **inaccessible** (402) |
| Courriels de *Threes!* | B | des tuiles à visage et à nom | Exact ; les noms y sont provisoires |

**Conséquences.** Aucune décision retenue ne repose sur une source fausse. Les trois idées qui comptent
(séquenceur plutôt que pistes, boucles sans commune mesure, gamme comme garde-fou) sont vérifiées chez les
deux. B marque tout « [vérifié] » : un lien faux, trois morts, un inaccessible, deux partiels. A signale ce
qu'il n'a pas lu et la valeur douteuse du wiki.

### 2.2 Les affirmations sur le code

| Affirmation | Prop. | Ce que j'ai lu ou mesuré | Verdict |
|---|---|---|---|
| Seuils : Sentier 20 à 600 ★ (12 bornes), patine 5/15/30/50/80 | A, B | `progress.rs` | Exact |
| `give` ne fait qu'ajouter ; un palier ajouté sous le score est donné au lancement suivant | A, B | `save.rs` ; `grant` appelé au démarrage (`main.rs`) | Exact |
| `grant` remplit `owned` par ordre alphabétique : cadres avant univers | A | `earned` trie | Exact |
| Le défi nourrit le Sentier, rattrapages compris, 0 étoile avec 🪄 ; la patine compte tout, 🪄 compris | A, B | `sentier_stars`, `finish`, `on_grid_won` | Exact |
| Sons synthétisés au démarrage, dans une coroutine, en WAV 22 050 Hz mono 16 bits | A, B | `Audio::load` | Exact |
| Banque : 78 sons, 19,6 s | A, B | exact à `cd73e29` ; à `c5028e4`, 81 sons, 22,8 s | Exact à leur date [mesuré] |
| En natif, quad-snd décode en 44,1 kHz stéréo f32 (352,8 Ko/s), Android compris | A | `mixer.rs` | Exact ; banque actuelle 8,0 Mo [calcul] |
| « Pire cas : le web » ; une ambiance de 33,6 s = 6,4 Mo | B | le natif est le pire cas | **Faux** : 11,9 Mo sur Android |
| Sur le web, mono à la fréquence du contexte (≈ 192 Ko/s) | A | `audio.js` : `decodeAudioData` | Plausible [supposé] |
| Synthèse d'une ambiance : 10 à 12 ms en natif (A) ; 80 à 250 ms en wasm (B) | A, B | la banque actuelle se synthétise en 7,0 ms en natif | A cohérent [mesuré] ; wasm non mesuré |
| `Sound` se libère en tombant | A ; B : « à vérifier » | `Drop` appelle `delete` | Exact ; doute levé |
| `stop_sound`, `set_sound_volume` : toutes les copies d'un son ; pause en arrière-plan sur Android seulement | A | `StopAll`, `SetVolumeAll`, `cfg(android)` | Exact ; à voir sur appareil |
| Jardin à 225 Hz, +39 cents ; l'indice (880, 1 320 Hz) y sonne faux | A, B | `univers.rs`, `synth_hint` | Exact [calcul] |
| Ondes 0, 2 et 3 libres ; pose attaquée en 4 ms ; victoire : une note par colonne, toutes les 90 ms | A | `sfx.rs`, `finish` | Exact ; l'onde 1 aussi est libre |
| La cérémonie n'a aucun mot ; l'Atelier est caché | B | 8 clés de catégorie et Atelier présenté à `cd73e29` | **Périmé** (vrai en v1.1) |
| Pas de volume « Ambiance » ; Sentier à pas fixe de 82 px | A, B | `save.rs`, `sentier` | Exact |
| Insignes repérés par leur position | — | `Badge::id` ; `parse` filtre `k < 12` | **[mien]** : un insigne nouveau s'ajoute en fin de liste |

### 2.3 Un point du code que les deux ont manqué

La fête du jour ou le moment rare passent pendant la victoire ; la cérémonie vient après, sur la carte
(`play.rs`). Plus de déblocages ne chassent donc jamais une fête : les deux couches s'additionnent.

---

## 3. Les notes

De 0 à 3 par critère ; « — » quand le critère ne s'applique pas. Risque inversé : 3 = peu de risque. S/M/L :
coût. Sur 21, ou moins si un critère manque.

| Idée | Origine | Surpr. | Acquis | Silence | Musique | Faisab. | Texte | Risque | Total | Décision |
|---|---|---|---|---|---|---|---|---|---|---|
| Garder les seuils, ajouter des bornes jusqu'à 1 500 ★ nourries par le défi | A ; Sentier lointain aussi chez B | 3 | 3 | 3 | — | 2 (M) | 3 | 2 | 16/18 | **retenu** |
| Décaler Flotte (45), Jardin (125), la patine (10…) | B | 2 | 0 | 3 | — | 2 (M) | 3 | 1 | 11/18 | écarté |
| Patine prolongée, finitions « un seul code » | A | 3 | 3 | 3 | — | 2 (M) | 3 | 3 | 17/18 | retenu, espacé autrement |
| Patine : quatre nouveaux personnages dessinés | B | 3 | 3 | 3 | — | 1 (L) | 2 | 3 | 15/18 | non : dessin × 4 |
| Récompenses aux Colliers 1, 2, 6, 9, 12 | B | 2 | 3 | 3 | — | 3 (S) | 3 | 0 | 14/18 | écarté (risque) |
| Sons de pose sur le Sentier | A ; timbres aussi chez B | 2 | 3 | 2 | 2 | 3 (S) | 3 | 2 | 17/21 | retenu, sans « Cloche » |
| Étagère unique après une mise à jour, ordre des cérémonies | A | 2 | 3 | — | — | 3 (S) | 3 | 3 | 14/15 | **retenu** |
| Nommer par catégorie seule (2 clés de plus) | A | — | — | — | — | 3 (S) | 3 | 3 | 9/9 | retenu |
| Nommer par catégorie et nom (~70 noms) | B | — | — | — | — | 2 (M) | 0 | 2 | 4/9 | écarté |
| Une ambiance par univers, voix gagnées par la patine | A | 3 | 3 | 3 | 2 | 2 (M) | 3 | 2 | 18/21 | **retenu** |
| Neuf ambiances séparées (Chrono, Lucifer, Collier, secret…) | B | 2 | 3 | 3 | 2 | 1 (L) | 1 | 1 | 13/21 | écarté, sauf la Boîte |
| Petite banque et séquenceur pur | A, B | — | — | 3 | 3 | 3 (M) | 3 | 3 | 15/15 | **retenu** |
| Bourdons en vagues (B) ou bouclés (A) | A, B | — | — | 3 | 3 | 2 | 3 | 3 | 14/15 | à l'écoute |
| Citer les airs déjà gagnés, jamais celui de l'écran | A | 3 | 3 | 3 | 3 | 2 | 3 | 2 | 19/21 | **retenu** |
| Boîte à airs à 700 ★ | A ; même idée en secret chez B | 3 | 3 | 3 | 2 | 3 (S) | 3 | 2 | 19/21 | retenu |
| Boîte à musique secrète par 5 cartes postales | B | 2 | 3 | 3 | 2 | 2 | 2 | 0 | 14/21 | écarté |
| Réponse à une pose (écho rare) | A | 2 | — | 3 | 3 | 3 | 3 | 2 | 16/18 | retenu |
| Courtoisie : une pose repousse la note suivante ; ≤ 2 voix | B | — | — | 3 | 3 | 3 | 3 | 3 | 15/15 | retenu |
| Musique au Chrono, en Lucifer | B ; question chez A | 2 | 3 | 1 | 1 | 2 | 2 | 0 | 11/21 | écarté |
| Volume « Ambiance » caché jusqu'à la 1re musique | B | — | — | 3 | — | 3 | 3 | 3 | 12/12 | retenu |

**Ce que vaut l'accord.** Le brief suggérait séquenceur, gamme et silence : leur reprise pèse peu. Le vrai
signal : seuls, les deux prolongent le Sentier par le défi au-delà de 600, font de la patine le second
compteur long, dérivent toute note de `timbre.base` (Jardin compris) et imaginent une boîte qui rejoue les
airs gagnés. **Quand ils s'opposent, je suis A.** B relève des seuils, ajoute ~70 noms, met de la musique au
Chrono et en Lucifer, sous-estime de moitié la mémoire sur Android et lit une cérémonie périmée. B apporte
les vagues, la courtoisie et le volume caché.

---

## 4. La courbe retenue

### 4.1 Principes

1. **Rien ne bouge, tout s'ajoute.** Chaque seuil et chaque identifiant existants restent. Un palier ajouté
   sous le score d'un joueur lui est donné au lancement suivant, sur une étagère unique (§5).
2. **Deux compteurs longs.** Les étoiles à la main (le défi en donne jusqu'à trois par jour au-delà de 600)
   et la patine. Pas de troisième compteur.
3. **Des écarts qui s'allongent doucement**, et des natures qui tournent : son, effet, cadre, univers,
   saison, finition, musique, insigne.
4. **Une borne n'entre dans `progress.rs` qu'avec son objet.** La courbe se remplit sur plusieurs versions.
5. **Pas de tapis roulant.** Passé 800 grilles environ, les boucles prennent le relais : fêtes, moments rares,
   airs cités, secrets.

### 4.2 Le Sentier (étoiles à la main)

✚ : nouveau. ♪ : dépend du test d'écoute (§8, étape 0). La colonne « Affiché » donne le libellé de la
cérémonie.

| ★ | Identifiant | Nature | Affiché |
|---|---|---|---|
| 20 | `uni:flotte` | Univers | Nouvel univers · Flotte |
| ✚ 30 | `son:flute` | Son de pose (onde 0, sinus) | Nouveau son |
| 40 | `fx:kintsugi` | Effet de victoire | Nouvel effet de victoire |
| 60 | `uni:jardin` | Univers | Nouvel univers · Jardin |
| ✚ 75 | `pose:pollen` | Effet de pose | Nouvel effet de pose |
| 90 | `cadre:bois` | Cadre | Nouveau cadre |
| ✚ 105 | `son:sifflet` | Son de pose (onde 1, triangle) | Nouveau son |
| 120 | `fx:feu` | Effet de victoire | Nouvel effet de victoire |
| 150 | `fx:constellation` | Effet de victoire (et Faïence à sa sortie) | Nouvel effet de victoire |
| ✚ 175 | `cadre:liege` | Cadre | Nouveau cadre |
| 200 | `fx:etincelles` | Effet de pose | Nouvel effet de pose |
| ✚ 235 | `son:puce` | Son de pose (onde 2, carré feutré) | Nouveau son |
| 270 | `cadre:ardoise` | Cadre (et Lanternes à sa sortie) | Nouveau cadre |
| ✚ 305 | `pose:ondes` | Effet de pose | Nouvel effet de pose |
| 340 | `cadre:laiton` | Cadre | Nouveau cadre |
| ✚ 380 | `cadre:ceramique` | Cadre | Nouveau cadre |
| 420 | `fx:pluie` | Effet de victoire | Nouvel effet de victoire |
| ✚ 465 | `son:verre` | Son de pose | Nouveau son |
| 510 | `cadre:neon` | Cadre | Nouveau cadre |
| ✚ 555 | `fx:envol` | Effet de victoire | Nouvel effet de victoire |
| 600 | `insigne:0` | Insigne « Ciel plein » | Nouvel insigne |
| ✚ 700 ♪ | `mus:boite` | Musique : Boîte à airs | Nouvelle musique |
| ✚ 820 | `cadre:or` | Cadre | Nouveau cadre |
| ✚ 960 | `pose:encre` | Effet de pose | Nouvel effet de pose |
| ✚ 1 120 | `son:kalimba` | Son de pose | Nouveau son |
| ✚ 1 300 | `fx:aurore` | Effet de victoire | Nouvel effet de victoire |
| ✚ 1 500 | `insigne:13` | Insigne « Ciel double » | Nouvel insigne |

**Un changement à A.** Sa « Cloche » de 105 ★ doublerait le Carillon que la Gamme ouvre (modes secrets
§4.1) : un carillon est un jeu de cloches [supposé : ce timbre n'est pas encore écrit]. Je mets à la place
l'onde 1 (triangle), libre elle aussi.

**Les sons de pose.** Un son équipé vaut pour tous les univers. Il garde la gamme et la note de base de
l'univers en cours : la mélodie de chaque ligne ne change pas, seul le timbre change. On ne synthétise que le
son équipé (15 notes, environ 5 s, moins de 2 Mo en natif), à l'équipement ou au changement d'univers. Si le
propriétaire n'en veut pas (question 2), ces cinq bornes tombent : le débutant perd environ quatre surprises
avant 1 000 grilles.

### 4.3 La patine (grilles gagnées dans chaque univers)

`<u>` : `pre`, `geo`, `flotte`, `jardin`. Les libellés portent le nom de l'univers.

| Grilles | Identifiant | Nature | Affiché |
|---|---|---|---|
| 5 | `piece:<u>:1` | Variante de pièce 1 | Nouveau personnage · Le Pré |
| ✚ 10 ♪ | `mus:<u>:1` | Musique : bourdon et 1re voix | Nouvelle musique · Le Pré ●○○ |
| 15 | `saison:<u>:1` | Saison 1 | Nouvelle saison · Le Pré |
| 30 | `piece:<u>:2` | Variante 2 | Nouveau personnage |
| ✚ 40 ♪ | `mus:<u>:2` | Musique : 2e voix | Nouvelle musique ●●○ |
| 50 | `saison:<u>:2` | Saison 2 | Nouvelle saison |
| 80 | `piece:<u>:3` | Variante 3 | Nouveau personnage |
| ✚ 120 ♪ | `mus:<u>:3` | Musique : 3e voix | Nouvelle musique ●●● |
| ✚ 160 | `saison:<u>:3` | Saison 3 (une palette de plus) | Nouvelle saison |
| ✚ 220 | `fini:<u>:or` | Finition : patine d'or, un seul code pour tous | Nouveau personnage |
| ✚ 320 ♪ | `mus:<u>:nuit` | Musique : la 1re voix, version du soir | Nouvelle musique |
| ✚ 500 | `fini:<u>:verre` | Finition : pièce de verre, un seul code | Nouveau personnage |
| ✚ 750 | `saison:<u>:4` | Saison 4 (plus tard) | Nouvelle saison |
| ✚ 1 000 | `insigne:14` à `17` | Insigne « 1 000 » de l'univers | Nouvel insigne |

**Un changement à A.** Avec sa patine d'or à 250, sa nocturne à 400 et son verre à 600, mon modèle laisse
au débutant un trou de 40 grilles avant la 300e ; à 220, 320 et 500, il tombe à 27. La saison 4 est à moi :
elle coupe un désert de 153 grilles vers la 900e, pour quatre palettes ; elle attend.

### 4.4 Ce qui ne change pas

| Source | Seuils et identifiants, tels quels |
|---|---|
| Chrono | 2 `chrono:sablier`, 4 `chrono:fantome`, 5 `piece:pre:aviateur`, 6 `chrono:comete`, 8 `piece:flotte:intercepteur`, 10 `fx:photo`, 12 `chrono:dore` |
| Expert, modes | E1 `cle:lanternes`, E4 `piece:pre:porcepic`, 30 ors `piece:geo:doree`, 11 tampons `piece:jardin:lanterne`, 30 défis d'or `piece:faience:lustre`, 1re victoire Lucifer `fx:aube`, 1re aube dorée `piece:lanternes:aube` |
| Univers, 2e clé | Épreuve `uni:flotte` ; 10 ors `uni:jardin` ; `uni:pre` et `uni:geo` dès le début |
| Insignes | les douze de v1 §4.6 (`insigne:0` à `11`) ; ✚ `insigne:12`, « Hérisson 500 », pour 500 grilles gagnées (A et B), le premier livré. Les numéros suivent l'ordre de livraison, jamais l'ordre du tableau |
| Secrets, fêtes, cartes postales | selon leurs verdicts ; hors courbe, jamais comptés |

### 4.5 Combien de surprises

Mon modèle compte les cérémonies, une par écran de fin au plus. **Débutant** : 8 grilles le premier jour,
3 par jour un mois, puis 1 à 2 ; le défi 8 jours sur 10 ; 2,4 / 2,1 / 1,8 étoiles en Facile, Moyen,
Difficile, 25 Expert à 1,4, le défi à 2,2 ; 80 % au Pré ; puis la réserve, sans étoiles. **Défi seul** : six
jours sur sept, au Pré. Le modèle ignore Chrono, Carnet, récompenses de mode et la plupart des insignes : ses
chiffres de la v1.1 sont plus bas que ceux de A (18/32/42), par un périmètre plus étroit [mesuré sur le
modèle ; profils supposés].

| Profil et courbe | ≤ 100 | ≤ 300 | ≤ 1 000 | Un an | Désert max avant 300 | Après 300 |
|---|---|---|---|---|---|---|
| Débutant, v1.1 | 15 | 24 | 32 | 31 (891 grilles) | 41 grilles | 247 |
| Débutant, sans musique | 19 | 34 | 48 | 46 | 27 | 123 |
| Débutant, courbe complète | 21 | 40 | 59 | 57 | 27 | 89 |
| Défi seul, v1.1 | 13 | 19 | — | 19 (313 grilles) | 41 | — |
| Défi seul, sans musique | 17 | 30 | — | 30 | 27 | — |
| Défi seul, courbe complète | 19 | 33 | — | 33 | 27 | — |
| Défi seul, réparti sur 4 univers | 25 | 48 | — | 48 | 21 | — |

« ≤ 1 000 » prolonge le débutant au même rythme jusqu'au 420e jour. **L'experte** : je n'ai pas refait son
profil ; A annonce 79 surprises à 1 000 grilles (54 en v1.1), sur un modèle que je n'ai pas relu [non
vérifié].

**Ce qui s'y ajoute, sans compter** : environ 25 fêtes par an dans l'Almanach ; 2 à 3 moments rares pour 100
victoires ; 13 cartes postales ; les secrets. Pour le défi seul, cela fait environ deux fêtes par mois à côté
de ses 2,8 déblocages.

**Le plus long désert.** Avant 300 grilles : 27 grilles, vers la 280e, soit une douzaine de jours à ce
moment-là. Pour le défi seul : 27 défis, un mois. Au-delà : 89 grilles chez le débutant vers la 850e, avec la
saison 4 ; 153 sans elle. C'est voulu : le combler par du contenu serait le tapis roulant.

---

## 5. La présentation

**Ce qui existe déjà** [vérifié, `cd73e29`] : la cérémonie dit « Nouvel univers · Flotte », « Nouveau
personnage · Le Pré » (huit clés), et l'Atelier se présente à la première victoire.

**Les règles** (A) : une catégorie, jamais un nom d'objet ; le nom de l'univers quand l'objet lui appartient ;
pour les voix d'une musique, le même libellé et des points (●●○). Les finitions de pièce disent « Nouveau
personnage », les saisons « Nouvelle saison ». Aucune nouvelle phrase.

**À ajouter** : trois clés, à faire relire en va et en ga.

| Clé | fr | en | it | es | va | ga |
|---|---|---|---|---|---|---|
| `NewMusic` | Nouvelle musique | New music | Nuova musica | Nueva música | Nova música | Ceol nua |
| `NewSound` | Nouveau son | New sound | Nuovo suono | Nuevo sonido | Nou so | Fuaim nua |
| `VolAmbient` | Ambiance | Ambience | Atmosfera | Ambiente | Ambient | Atmaisféar |

**Le Sentier et la Vitrine.** La prochaine borne reste visible en silhouette (v1 §4.3). Dans le tiroir d'un
univers, les paliers fermés gardent leur silhouette et leur condition en chiffres (v1 §4.8), musiques
comprises (♪ et « 10 »).

**Les cadeaux d'une mise à jour** (A). Aujourd'hui, une joueuse à 400 étoiles recevrait les nouvelles bornes
une par grille, dans l'ordre alphabétique : cadres avant univers. Je retiens deux règles. D'abord, au premier
écran de fin après la mise à jour, **une étagère unique** montre jusqu'à huit vignettes. Un toucher la ferme
et marque tout vu ; le reste attend la fin suivante. Ensuite, un **ordre fixe** des cérémonies : un secret
trouvé d'abord [mien : il rejoue le geste qu'on vient de faire], puis univers, musique, personnage, saison,
son, effet, cadre, insigne.

---

## 6. Les musiques

### 6.1 Ce que le moteur permet

- Ni flux ni hauteur variable ; un volume vaut pour toutes les copies d'un son [vérifié]. Un fondu se fait
  son par son, image par image.
- Une note part à l'image suivante, jusqu'à 17 ms de retard : audible sur une battue [supposé]. Donc pas de
  battue.
- Sur le web, un son bouclé continue dans un onglet caché ; le séquenceur, lui, s'arrête [vérifié dans le
  code ; à voir sur appareil].

### 6.2 La conception

**Une banque et un séquenceur** (A et B). Par ambiance, une petite banque synthétisée comme `sfx.rs`
(même `wav()`, même fréquence) : un bourdon, une texture, et une note par degré utile pour chaque voix. Un
module pur, `src/ambiance.rs`, tire les phrases. Il ne reçoit ni `Board` ni `Level` : seulement une graine,
les poses (le degré joué), la victoire, la pause, et une liste d'airs déjà gagnés.

**Les règles communes** :
- les cinq notes de la pentatonique des poses, depuis `timbre.base`, Jardin à 225 Hz compris ;
- une voix tenue attaque en 60 ms au moins (une pose : 4 ms) ; une voix pincée joue plus bas que les poses ;
- 5 à 10 dB sous les poses ; rien qui rappelle un tic ;
- phrases de 3 à 7 notes, finies le plus souvent sur la tonique ou la quinte ; 6 à 20 s de silence entre
  elles, parfois une longue pause : 30 à 60 % de silence ;
- un accord nouveau toutes les 45 à 110 s ; des textures sur des horloges sans commune mesure ;
- **courtoisie** (B) : une pose repousse la note suivante de 2 s ; deux voix d'ambiance au plus.

**Le bourdon : bouclé ou en vagues ?** A boucle des bourdons de 4 s, aux partiels arrondis pour que la
boucle ne claque pas. B lance des « vagues » de 7 à 11 s (attaque de 2 s, extinction de 3 s), relancées à
des périodes sans commune mesure. Les vagues meurent seules quand le séquenceur s'arrête : rien ne reste
coincé dans un onglet caché. Elles coûtent environ deux fois plus de mémoire. L'étape 0 rend les deux : on
choisit à l'oreille et à la mesure.

**L'écho rare** (A). Trois poses sur dix, jamais deux fois en 6 s, la même note revient 1,5 s plus tard,
dans la voix de l'ambiance. Cela ne dépend que du geste, jamais de la justesse : dans le Papier, une pièce
fausse reçoit le même écho.

### 6.3 Une ambiance par univers

Je reprends le tableau de A. B donnait le marimba à l'Atelier : c'est le timbre de ses poses, à éviter.

| Univers (poses) | Bourdon et texture | 1re voix (10) | 2e voix (40) | 3e voix (120) |
|---|---|---|---|---|
| Le Pré (La, 220 à 1 480 Hz) | quinte grave, souffle ; oiseaux rares | ocarina | basse pincée, sous les poses | clochettes rares, au-dessus |
| Atelier (Do, 523 à 3 520 Hz) | orgue de verre ; crayon, rare | orgue doux, Do3 à Do4 | deux motifs de vibraphone grave, cycles différents | nappe de verre tenue |
| Flotte (Do, 523 à 3 520 Hz) | nappe FM lente, couleur mineure (basse sur La) | sinus grave « thérémine » | bourdon de réacteur à 55 Hz, sans pulsation | nappe d'étoiles |
| Jardin (225 à 1 514 Hz) | très grave (112,5 et 168,75 Hz), eau ; gouttes | cloche de temple grave, toutes les 20 à 40 s | koto sous les poses | souffle de flûte de bambou |

La **nocturne** (320) remplace la 1re voix par une version plus sombre et plus lente, de 21 h à 7 h. La
**saison** colore la texture. Faïence et Lanternes auront la leur à leur sortie.

**La Boîte à airs** (700 ★, A ; même idée chez B). Une boîte à musique, cloche FM courte, qui ne joue que des
airs de grilles déjà gagnées, dans tout univers. Elle remplace l'ambiance de l'univers quand on la choisit.
C'est un son, pas l'univers écarté en v1 §11. **[mien]** Ses airs ne demandent rien à la sauvegarde : ce
sont les solutions des niveaux gagnés (`Puzzle.solution`).

### 6.4 Le lien avec la mélodie de victoire

1. **À la victoire**, l'ambiance s'efface en 0,5 s. La grille joue sa mélodie seule. L'écran de fin reste
   aux étoiles et à la cérémonie : pas d'accord de résolution (B), qui s'y mêlerait.
2. **Elle cite des airs déjà gagnés** (A). Une phrase sur trois en reprend 4 à 6 notes, ralenties, ramenées
   dans sa tessiture. La première phrase de la grille suivante cite l'air qu'on vient d'entendre.
3. **Jamais l'air de la grille à l'écran.** À « Rejouer », à « Refaire » un défi ou dans la réserve, cet
   air est la solution. L'appelant retire la grille en cours de la liste ; un test l'épingle. La Boîte à
   musique de B oubliait ce cas.
4. **L'indice** baisse l'ambiance de 6 dB pendant 2 s ; une erreur ne change rien.
5. **[mien] Accorder l'indice.** Le son de l'indice (La, Mi) sonne 39 cents faux sous le Jardin. Plutôt que
   de déplacer la note du Jardin (A, question 2), je synthétise l'indice dans la note de base de chaque
   univers : 4 sons de 0,27 s, 0,4 Mo. Le Jardin ne change pas.

### 6.5 Où, quand, comment on l'allume

- **Silence par défaut.** Aucun déblocage n'allume la musique.
- **La cérémonie** joue 4 s d'extrait. « Essayer » l'allume pour cet univers ; « ✓ » la laisse éteinte.
- **La Vitrine** : une note ♪ dans le tiroir de l'univers ; un toucher allume ou éteint.
- **Le volume « Ambiance »** (v1 §9.6) n'apparaît dans les réglages qu'après la première musique (B). Trois
  crans, comme les deux autres.
- **Où elle joue** : les grilles de campagne (Facile à Expert), de la réserve, du défi et des cartes
  postales. **Jamais** au tutoriel, au Chrono (le temps presse), en Lucifer (v1 §7.3 : « pas d'ambiance
  sonore »), à l'Épreuve ni à la Porte [mien : des examens].
- **Arrêt** en 0,3 s au Rideau, en pause, en arrière-plan.

### 6.6 Ce qu'elles coûtent

| Charge | Durée | Natif, Android compris | Web |
|---|---|---|---|
| Banque actuelle (`c5028e4`, 81 sons) | 22,8 s | 8,0 Mo [calcul] | ~4,4 Mo [supposé] |
| Une ambiance complète, plafond | 30 s | 10,6 Mo [calcul] | ~5,8 Mo [supposé] |
| Maquette de A (Pré) | 19,25 s | 6,8 Mo [calcul de A] | ~3,7 Mo |
| Silence (défaut) | 0 | 0 | 0 |

- **Plafond** : 20 s de sons pour une voix, 30 s pour une ambiance complète, vagues comprises.
- **Une seule ambiance en mémoire**, celle de l'univers en cours ; on la lâche en changeant d'univers.
- **Synthèse** : la banque actuelle prend 7 ms en natif [mesuré] ; une ambiance, environ 10 ms, 3 à 10 fois
  plus sur téléphone ou en wasm [supposé]. Dans une coroutine, un son par image. Le séquenceur est
  négligeable.
- **Tout compris**, le son pèse de 8 à 20 Mo sur Android : à mesurer sur le plus vieux téléphone de la
  famille.

### 6.7 Comment les tester

- **Tests unitaires** du module pur : hauteurs dans la gamme, y compris à 225 Hz ; 2 voix au plus ; 30 à 60 %
  de silence sur 30 minutes simulées ; plus de 85 % de suites de 5 notes uniques ; même graine, même
  musique ; rien en pause ; l'écho ne dépend que de la pose ; l'air de la grille à l'écran jamais cité.
- **Un exemple hors jeu**, `examples/audition.rs` : 5 minutes par univers en WAV, avec des poses simulées et
  une victoire à 60 s. Il vérifie la crête (< 0,25), la composante continue (< 10⁻³), les raccords et
  l'absence de NaN.
- **Sur appareil** : mémoire avant et après (`dumpsys meminfo`, outils du navigateur) ; temps d'image ;
  onglet caché ; arrière-plan ; fondu par `set_sound_volume`.
- **À l'oreille, par le propriétaire** : d'abord les WAV, au casque puis sur le haut-parleur du téléphone.
  Trois questions : la laisserais-tu allumée une séance entière ? Une répétition entendue en 5 minutes ? Une
  note prise pour une pose ? Puis la famille, deux semaines : « trop ou pas assez ? », « reconnu l'air de la
  grille d'avant ? ».

---

## 7. Ce qui est écarté, et pourquoi

| Idée | Origine | Raison |
|---|---|---|
| Décaler Flotte (45 ★), Jardin (125), Kintsugi (95), la patine (10…) | B | On ajoute, on ne retire pas (brief, v1 §4). À 35 ★, Kintsugi passerait de 5 à 60 étoiles : la progression perd de la valeur. Le propriétaire acceptait le début rapide « s'il y a des dizaines de surprises » ensuite : on les ajoute. |
| Récompenses aux Colliers | B | 20 jours de défi par mois pour une récompense : le « jeu sur rendez-vous » que `oeufs_de_paques.md` refuse. Le défi nourrit déjà le Sentier. |
| ~70 noms d'objets ; carte de l'Atelier | B | 420 chaînes pour ce que la vignette montre ; l'Atelier se présente déjà (v1.2). |
| Musique au Chrono (« Horlogerie ») et en Lucifer | B | Des pas réguliers où le temps presse ; v1 §7.3 : pas d'ambiance en Lucifer. |
| Boîte à musique secrète, par 5 cartes postales | B | Les cartes s'ouvrent à leur date : il faudrait attendre. Le nom rappelle l'univers écarté (v1 §11). Le « Rejouer » fuyait. L'idée vit dans la Boîte à airs. |
| Accord de résolution après la victoire | B | L'écran de fin a déjà ses étoiles et sa cérémonie. |
| Neuf ambiances séparées ; quatre personnages dessinés | B | Plus de travail pour moins de surprises que les voix et les finitions. |
| « Cloche » comme son de pose ; Jardin à 220 Hz | A | Doublon du Carillon ; on accorde l'indice par univers. |
| Piste pré-rendue, battue, compteur « 3/12 » | A, B les refusent | 21 Mo par minute ; retard d'une image ; les surprises ne se comptent pas. |

---

## 8. Le plan

**Règle de travail** (`plan_v1.md`) : `main.rs`, `play.rs`, `save.rs` et `i18n.rs` n'ont qu'un rédacteur.
L'étape 0 n'y touche pas.

| Étape | Contenu | Coût | Ce qu'elle vérifie | Continuer si… / s'arrêter si… |
|---|---|---|---|---|
| **0. Écoute hors jeu** | `src/ambiance.rs` (pur) et ses tests ; `examples/audition.rs` : le Pré, bourdon et 1re voix, en deux versions (boucle, vagues), 5 min chacune, poses simulées, une victoire | S | Le goût du propriétaire, avant tout code de jeu ; le choix boucle ou vagues | Il la laisserait allumée une séance, n'entend ni répétition ni fausse pose : on continue. Sinon : pas de musique, on garde la courbe « sans musique » (§4.5) |
| **1. Cérémonies** | Ordre fixe, étagère unique après une mise à jour, clés `NewMusic` et `NewSound` | S | Une sauvegarde v1.1 à 400 ★ et 300 grilles | Une seule étagère, puis une cérémonie par fin ; rien de perdu |
| **2. Sentier et sons de pose** | Sentier qui défile ; `son:flute`, `son:sifflet`, `son:puce` (ondes 0 à 2), synthétisés à l'équipement ; bornes 30, 105, 235 ; `insigne:12` (Hérisson 500), ajouté en fin de liste | S-M | Mémoire inchangée sans son équipé ; la sauvegarde de la v0.1.1 se relit | Tests verts ; le propriétaire garde un son au moins une semaine, sinon on retire les bornes de sons avant de publier |
| **3. Socle musical en jeu** | Séquenceur branché, banque à la demande, volume « Ambiance » caché, pause et onglet caché, indice accordé par univers ; ambiance du Pré, palier 10 du Pré seulement | M | Mémoire et temps d'image sur le plus vieux téléphone et sur le web ; fondus ; arrière-plan | Puis deux semaines en famille. On s'arrête si personne n'a gardé l'ambiance allumée |
| **4. Les trois autres 1res voix** | Atelier, Flotte, Jardin ; palier 10 partout | M | Accord à 225 Hz ; aucune voix prise pour une pose | Écoute du propriétaire, univers par univers |
| **5. Contenu visuel** | `pose:pollen`, `pose:ondes`, `cadre:liege`, `cadre:ceramique`, `fx:envol` ; saisons 3 (test de contraste) ; patine d'or | M | Test de contraste et de daltonisme (v1 §3.0) ; Animations réduites | Tests verts |
| **6. Voix 2 et 3, nocturnes, Boîte à airs** | Paliers 40, 120, 320 ; borne 700 ; `son:verre` | M-L | Variété sur 30 min ; l'air de l'écran jamais cité | Seulement si l'étape 3 a tenu |
| **7. Le long cours** | Bornes 820 à 1 500 ; verre (500), saison 4 (750), insignes « 1 000 » ; Faïence et Lanternes | L | — | Selon ce que la famille joue après un an |

**v1.3** : étapes 0 à 3, et 4 si l'écoute a plu. Sinon 0 à 2, puis 5. **Plus tard** : 5 à 7. Les bornes
au-delà de 700 ne pressent pas : l'experte y arrive vers le 43e jour selon le modèle de A, le débutant vers
le 198e jour dans le mien.

---

## 9. Questions au propriétaire

1. **Où joue l'ambiance** : seulement dans les grilles, ou aussi, plus bas, sur l'accueil et dans la
   Vitrine ?
2. **Les sons de pose sur le Sentier** (cinq bornes) : bienvenus, un son pour tous les univers ? Ou chaque
   univers garde-t-il son seul timbre ?
3. **Un seul interrupteur** : allumer la musique d'un univers allume-t-il celle des autres univers gagnés,
   ou une par univers ?
4. **La version du soir** : à l'heure (de 21 h à 7 h), ou au choix dans le tiroir ?
5. **La saison 4 à 750 grilles** : quatre palettes de plus pour couper le dernier désert, ou laisser les
   fêtes et les moments rares le remplir ?

---

## 10. Réponses du propriétaire (30/11/2026)

- **L'écoute (étape 0)** : il aime l'ambiance du Pré. Les deux variantes lui semblent les mêmes : même graine,
  même ocarina, mêmes oiseaux, mêmes poses simulées ; seuls le bourdon (grave et discret) et la forme des
  phrases changent. Retenue : **« vagues »**, aucun son bouclé (rien ne continue dans un onglet caché).
- **Où** : seulement en partie (jamais au Chrono ni en Lucifer). **Ajout** : chaque ambiance doit
  correspondre à son univers. Celle du Pré va avec les hérissons ; pour Flotte (les fusées), quelque chose de
  plus science-fiction.
- **Un seul interrupteur** « Ambiance » : il joue l'ambiance de l'univers où l'on joue, si on l'a gagnée.
- **La version du soir** : à l'heure, **de 21 h à 9 h**. **Ajout** : avec un thème sombre, « la nuit dans
  le pré » (une palette de nuit pour l'univers, avec la version du soir).
- **Les sons de pose** sur le Sentier : oui, un son équipé vaut pour tous les univers.
- **La saison 4** : pas encore répondu (étape 7, rien ne presse).

