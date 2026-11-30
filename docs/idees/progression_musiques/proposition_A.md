# Le rythme des déblocages, et des musiques d'ambiance à gagner

*Chaque chiffre porte sa nature : [mesuré] par un essai, [lu] dans le code ou le dépôt, [calcul], [source]
lue, [supposé].*

## En bref

- **Le rythme.** La v1.1 s'épuise : en simulation, le débutant a 42 cérémonies dans l'année, puis des
  déserts de 130 grilles ; l'experte n'a plus rien après sa 1 000ᵉ grille. Je garde tous les seuils et
  j'en ajoute 48, sur les deux compteurs qui ne s'arrêtent pas : les étoiles (le défi les nourrit
  au-delà de 600) et la patine. Le débutant passe à 68 cérémonies ; son pire désert avant 300 grilles
  tombe de 40 à 26. Plus loin, la surprise vient de boucles : musique générative, fêtes, moments rares.
- **Les musiques.** Une ambiance par univers, éteinte tant qu'on ne l'allume pas, ouverte à 10 grilles
  gagnées dans l'univers, enrichie à 40 et à 120. Des notes synthétisées comme `sfx.rs`, un séquenceur à
  chaque image : phrases courtes, longs silences, gamme des poses, airs déjà gagnés.
- **Mesuré sur une maquette du Pré** : 6,8 Mo sur Android, 12 ms de synthèse en natif, 25 à 36 ms en
  WebAssembly. Une minute pré-rendue pèserait 21 Mo.

---

## 1. Précédents

### 1.1 Des déblocages dans des jeux aimés

- **Alto's Adventure** : 180 objectifs sur 60 niveaux, un personnage tous les dix niveaux ; le critique
  aurait préféré cocher les objectifs dans le désordre [source : App Unwrapper], ce que les deux clés de
  Notoca permettent déjà.
- **Dorfromantik** : des tâches posées dans le paysage débloquent tuiles, biomes et tâches [source : Steam].
- **Threes!** : chaque carte a un visage, les grandes un nom et une biographie [source : TidBITS] ; leur
  présentation à confettis, non vérifiée. C'est le « nouveau personnage » que demande le propriétaire.
- **Mini Metro** : des villes à gagner, un exploit par carte pour le mode Extrême [source : Wikipédia] ;
  seuils des villes non trouvés.

### 1.2 La théorie

- **La récompense inattendue ne nuit pas.** Dans la méta-analyse de Deci, Koestner et Ryan (1999, 128
  expériences), les récompenses tangibles attendues réduisent la motivation intrinsèque ; les inattendues
  ne la touchent pas (d = 0,01 sur 9 études). Mais on finit par attendre « l'inattendu » s'il revient trop
  souvent [source]. D'où peu de buts annoncés et beaucoup de surprises.
- **Le ravissement s'use.** Chez Kano, l'« attractif » devient attendu, puis exigé [source : Wikipédia] :
  il faut varier la **nature** des surprises.
- **Arcs et boucles.** Pour Daniel Cook, l'arc se vit une fois, la boucle s'exerce sans fin ; enchaîner des
  arcs mène au « tapis roulant de contenu » [source : Lostgarden]. Un déblocage est un arc.
- **Pas de hasard.** Les butins aléatoires sont des programmes à ratio variable, dont le concepteur répond
  [source : Hopson, rétrospective]. Le brief les exclut.

### 1.3 Musiques génératives

| Œuvre | Vérifié [source] | Leçon |
|---|---|---|
| Eno, *Music for Airports* | Des boucles « incommensurables » de 23½, 25⅞ et 29 15/16 s ; l'oreille habituée ne remarque que les différences ; Eno veut un peu de surprise, pas de grosse (conférence de 1996). Sept boucles, une note chacune (teropa.info) | Des horloges sans commune mesure : peu de matière, des combinaisons qui ne reviennent pas |
| Eno et Chilvers, *Bloom* | Un bourdon ; chaque toucher ajoute une note qui revient ; sans toucher, l'appli joue seule (Wikipédia) | Le geste nourrit la musique |
| *Mini Metro* | Pas de pistes en boucle : une boucle de mise à jour sert de séquenceur, à des subdivisions rythmiques, avec un greffon audio qui planifie les sons ; une note et un rythme par ligne (Designing Sound) | Un séquenceur plutôt que des pistes ; mais sans horloge audio, Notoca doit renoncer à la battue |
| *Proteus* | Chaque élément a son motif ; la musique suit saison et heure (Game Developer) | Une ambiance par univers, colorée par la saison |
| *Spore* | Avec Eno, l'équipe a appris au système à filtrer les notes dans des gammes ; on compose « en probabilités » une musique qui ne distrait ni ne se répète, surtout là où le processeur est libre (GameSpy 2008) | La gamme est le garde-fou |
| *Monument Valley* | Sons d'objets et fond sonore devenus très musicaux et harmonieux (MCV) ; rien trouvé sur une tonalité commune | Action et ambiance s'accordent |
| *Alto's Odyssey* | La musique ne réagit pas au jeu, c'est une impression ; une mesure inhabituelle la rend imprévisible (The Next Web) | Sembler vivant sans rien lire du jeu |
| *Minecraft* | Un morceau revient au hasard 10 à 20 min après le précédent, valeur « à vérifier » du wiki | Le silence fait partie du plaisir |

**Pas lu** : Hopson (2001), l'original ; « Serialism & Sonification » de Disasterpeace ; l'article de
Jolly sur Pd ; les seuils de *Mini Metro* ; Friberg et Sundberg (1995), PDF illisible.

---

## 2. Une nouvelle courbe

### 2.1 Ce que donne la v1.1

J'ai simulé un an des règles de `progress.rs`, une cérémonie au plus par écran de fin comme dans le jeu
[mesuré sur un modèle ; profils supposés, Carnet approché] :
- **Débutant** (verdict §4.10) : Facile, Moyen, Difficile puis 25 Expert (2,4 / 2,1 / 1,8 / 1,4 étoiles) ;
  8 grilles le premier jour, 3 par jour un mois, puis 1 à 2 ; le défi 8 jours sur 10 ; 80 % au Pré.
- **Experte** : Épreuve au premier jour, 10 grilles par jour, puis 2 à 4 ; l'or deux fois sur trois ;
  Chrono, Lucifer, défi quotidien ; surtout l'Atelier.
- **Défi seul** : le défi, six jours sur sept.

| Joueur | Grilles en un an | à 25 | à 100 | à 300 | Un an | Plus long désert |
|---|---|---|---|---|---|---|
| Débutant | 931 | 6 | 18 | 32 | 42 | 40 grilles avant la 300ᵉ, 130 après ; les 178 dernières, rien |
| Experte | 2 516 | 10 | 23 | 36 | 54 | rien après la 1 000ᵉ (jour 113) |
| Défi seul | 313 | 6 | 17 | 29 | 29 | 38 grilles |

Le propriétaire a vu juste : le début va, la suite se vide.

### 2.2 Principes

1. **Rien ne se retire** : `give` ajoute à `owned`, rien n'en retire [lu]. Un palier ajouté sous le score
   d'un joueur lui est donné au lancement suivant (§3.2).
2. **Deux compteurs longs, pas de troisième** : les **étoiles à la main** (après les 600 de la campagne, le
   défi en rapporte jusqu'à trois par jour, rattrapages compris [lu]) et les **grilles gagnées dans un
   univers** (la patine, croix automatiques et réserve comprises [lu]). La maîtrise ne change pas.
3. **Des écarts qui s'allongent doucement** : une surprise toutes les 4 grilles au début, 8 vers 100, 20
   vers 300, puis 40 à 60.
4. **Varier la nature** (Kano) : univers, musique, son, personnage, saison, effet, cadre, à tour de rôle.
5. **Annoncer peu** : en silhouette, la prochaine borne et la première musique ; les voix suivantes, non.
6. **Pas de tapis roulant** : vers 500 grilles, les boucles prennent le relais.

### 2.3 Le tableau complet

**Le Sentier** (étoiles à la main) : 12 bornes existantes, 15 nouvelles (✚).

| ★ | Nature : nom |
|---|---|
| 20 | Univers : Flotte |
| ✚ 30 | Son de pose : Flûte |
| 40 | Effet de victoire : Kintsugi |
| 60 | Univers : Jardin |
| ✚ 75 | Effet de pose : Pollen |
| 90 | Cadre : Bois |
| ✚ 105 | Son de pose : Cloche |
| 120 | Effet de victoire : Feu d'artifice |
| 150 | Effet de victoire : Constellation (et Faïence à sa sortie) |
| ✚ 175 | Cadre : Liège |
| 200 | Effet de pose : Étincelles |
| ✚ 235 | Son de pose : Puce |
| 270 | Cadre : Ardoise (et Lanternes à sa sortie) |
| ✚ 305 | Effet de pose : Ondes |
| 340 | Cadre : Laiton |
| ✚ 380 | Cadre : Céramique |
| 420 | Effet de victoire : Pluie d'étoiles |
| ✚ 465 | Son de pose : Verre |
| 510 | Cadre : Néon |
| ✚ 555 | Effet de victoire : Envol |
| 600 | Insigne : Ciel plein |
| ✚ 700 | Musique : Boîte à airs, dans tous les univers (§4.6) |
| ✚ 820 | Cadre : Or |
| ✚ 960 | Effet de pose : Encre |
| ✚ 1 120 | Son de pose : Kalimba |
| ✚ 1 300 | Effet de victoire : Aurore |
| ✚ 1 500 | Insigne : Ciel double |

En simulation [mesuré], le débutant atteint 30 étoiles vers sa 14ᵉ grille, 305 vers la 150ᵉ, 600 vers la
420ᵉ, 700 vers la 535ᵉ ; l'experte, nourrie par le défi, 700 au 43ᵉ jour et 1 500 au 313ᵉ.

Les **sons de pose** (un équipé pour tous les univers, même gamme) coûtent peu : Flûte, Puce et Cloche
existent dans `synth_note` (ondes 0, 2 et 3, inutilisées [lu]), et le Carillon des modes secrets ouvre déjà
cette catégorie.

**La patine** (grilles gagnées dans chaque univers) : 5 paliers existants, 8 nouveaux par univers.

| Grilles | Nature : nom |
|---|---|
| 5 | Personnage : variante 1 |
| ✚ 10 | **Musique : l'ambiance (bourdon et 1re voix)** |
| 15 | Saison : saison 1 |
| 30 | Personnage : variante 2 |
| ✚ 40 | Musique : 2e voix |
| 50 | Saison : saison 2 |
| 80 | Personnage : variante 3 |
| ✚ 120 | Musique : 3e voix |
| ✚ 160 | Saison : saison 3 (une palette `Look` de plus) |
| ✚ 250 | Personnage : patine d'or (reflet doré, un seul code pour tous) |
| ✚ 400 | Musique : nocturne (la 1re voix, version du soir) |
| ✚ 600 | Personnage : pièce de verre (un seul code) |
| ✚ 1 000 | Insigne : « 1 000 » dans cet univers |

Au Pré du débutant, la musique arrive vers la 25ᵉ grille, la 3e voix vers la 175ᵉ et la nocturne vers la
515ᵉ [mesuré].

**Le reste.** La maîtrise ne change pas ; un treizième insigne, « Hérisson 500 » ; les secrets suivent leur
verdict (la Gamme ouvre le Carillon). Et **le récurrent**, qui ne se débloque ni ne se compte : les moments
rares (une victoire sur 40 environ [lu]), une trentaine de jours de fête par an (lots 1 à 3 de l'Almanach
[calcul]), les 13 cartes postales, le Collier, les airs gagnés que l'ambiance cite (§4.4).

### 2.4 Combien de surprises

La même simulation, avec la courbe proposée. La v1.1 est entre parenthèses [mesuré sur le modèle].

| Joueur | à 100 | à 300 | à 1 000 ou un an | Désert max. avant 300 | Avec Faïence et Lanternes |
|---|---|---|---|---|---|
| Débutant | 27 (18) | 47 (32) | 68 en 931 grilles (42) | 26 grilles (40) | 77 dans l'année |
| Experte | 31 (23) | 51 (36) | 79 à 1 000 (54) | 24 grilles (47) | 92 à 1 000 |
| Défi seul | 23 (17) | 46 (29) | 47 en un an (29) | 26 grilles (38) | 51 dans l'année |

S'y ajoutent 2 à 3 moments rares pour 100 grilles, environ 25 pour 1 000 [calcul], et les fêtes. Il reste
des trous : passé 750 grilles, le débutant attend jusqu'à 117 grilles ; l'experte, après sa 1 779ᵉ, 402.
Les combler par du contenu serait le tapis roulant de Cook : je l'assume.

---

## 3. La présentation

### 3.1 Nommer

La v1.2 en cours nomme déjà chaque cérémonie (« Nouvel univers · Flotte », « Nouveau personnage · Le Pré »)
et présente l'Atelier à la première victoire, jamais dans le tutoriel [lu] : c'est la bonne réponse à
« offert sans que rien ne le dise ».

Mes règles pour la suite : **une catégorie, jamais un nom d'objet** (« Liège » coûterait six traductions
pour ce que la vignette montre), sauf les univers ; le **nom de l'univers** quand l'objet lui appartient ;
un **pictogramme de catégorie** au coin de la carte (♪), lisible sans langue ; pour les voix d'une musique,
le même libellé et des **points** (●●○).

Il manque deux libellés, à faire relire en valencien et en irlandais :

| Clé | fr | en | it | es | va | ga |
|---|---|---|---|---|---|---|
| NewMusic | Nouvelle musique | New music | Nuova musica | Nueva música | Nova música | Ceol nua |
| NewSound | Nouveau son | New sound | Nuovo suono | Nuevo sonido | Nou so | Fuaim nua |

### 3.2 Les cadeaux d'une mise à jour

`next_ceremony` prend le premier objet non vu de `owned`, où `grant` range les nouveautés par ordre
alphabétique d'identifiant [lu]. Une joueuse à 400 étoiles recevrait donc sept bornes et ses musiques, une
par grille pendant dix grilles, les cadres avant les univers. Je propose une **étagère unique** sur le
premier écran de fin après la mise à jour (8 vignettes au plus, un toucher), et un **ordre** pour les
cérémonies : univers, musique, personnage, saison, son, effet, cadre, insigne.

### 3.3 Une musique gagnée

Après la cérémonie (1,5 s), 4 s d'ambiance. « Essayer » l'allume pour cet univers, « ✓ » la laisse
éteinte ; ensuite, une note ♪ dans le tiroir de l'univers. Le volume « Ambiance », prévu par le verdict
§9.6 mais absent de `sfx.rs` [lu], rejoint les réglages.

---

## 4. Les musiques

### 4.1 Les contraintes du moteur

Lues dans macroquad 0.4 et quad-snd 0.2 [lu] :
- **Ni flux ni hauteur variable** : on joue des sons entiers ; sur un son lancé, seuls `stop_sound` et
  `set_sound_volume`, pour toutes ses copies à la fois.
- **Mémoire en natif** : tout WAV devient du 44,1 kHz stéréo f32, échantillons dupliqués : 352,8 Ko par
  seconde de son. Sur le web, environ 192 Ko/s (mono, 48 kHz) [supposé, d'après la norme Web Audio].
- **Boucles** sans couture. Sur Android, macroquad met le son en pause quand la fenêtre se réduit ; sur le
  web, rien : une boucle continuerait dans un onglet caché, alors qu'un séquenceur s'arrête avec les images
  [à confirmer sur appareil].
- **L'existant** : la banque de `sfx.rs` dure 19,6 s, soit 6,9 Mo en natif et 3,8 Mo sur le web [calcul].
- **Justesse** : pentatonique majeure sur La 220 Hz (Pré), Do 523,25 Hz (Atelier, Flotte) et **225 Hz**
  (Jardin, 39 cents au-dessus du La) : l'indice (La, Mi) sonnera faux sous un bourdon du Jardin [calcul] ;
  l'étoile (Do, Sol) jure avec le Do♯ du Pré, mais à l'écran de fin seulement.

### 4.2 Une banque de notes et un séquenceur

Une minute pré-rendue pèserait 21,2 Mo en natif, 11,5 Mo sur le web [calcul], et l'oreille la
reconnaîtrait vite. Je retiens donc : **une petite banque** (bourdons bouclés, une
note par degré utile, quelques textures), **un séquenceur pur** appelé à chaque image comme les notes de
victoire de `play.rs`, et **des échos** par relance de la même note plus bas, sans mémoire de plus.

**Pas de battue.** Une note part à l'image suivante, jusqu'à 17 ms en retard (33 ms à 30 images par
seconde) : audible sur un tempo régulier [supposé], pas dans des phrases libres. Les poses ne sont
**jamais** calées sur la musique.

**L'essai** (une maquette en Rust, hors du dépôt), synthétisé comme `sfx.rs` (22 050 Hz, même `wav()`) :
- **banque du Pré** : deux bourdons bouclés de 4 s, La + Mi (I) et Fa♯ + Do♯ (vi), aux partiels arrondis
  à un nombre entier de périodes par boucle, avec un souffle bouclé en fondu enchaîné ; sept notes
  d'« ocarina » de 1,5 s, de Mi4 à Fa♯5 (attaque de 90 ms) ; trois pépiements ;
- **séquenceur** : phrases de 3 à 7 notes espacées de 0,7 à 1,6 s, en marche au hasard sur la gamme,
  finissant 7 fois sur 10 sur la tonique ou la quinte ; 6 à 20 s de silence entre deux phrases, et une fois
  sur quatre une pause de 30 à 80 s, bourdon éteint ; un accord nouveau toutes les 45 à 110 s ; des
  oiseaux sur leur propre horloge (23,9 s ± 30 %) ;
- **rendu** hors jeu, image par image, avec des poses simulées.

| Mesure [mesuré, sauf mention] | Résultat |
|---|---|
| Banque | 12 sons, 19,25 s ; 6,8 Mo en natif, 3,7 Mo sur le web [calcul] |
| Synthèse | 10 à 12 ms en natif, 25 à 36 ms en wasm sous node, sur un ordinateur portable récent ; 3 à 10 fois plus sur un téléphone [supposé] |
| Minute pré-rendue | 19 ms en natif, 47 à 59 ms en wasm, mais 21,2 Mo décodée |
| Séquenceur | 0,02 µs par image |
| Niveau (gain 0,4) | crête 0,17 à 0,19, 5 dB sous les poses (0,45 × 0,7 = 0,32) ; RMS −33 dBFS ; composante continue 3·10⁻⁵ |
| Silence (< −50 dBFS par seconde) | 28 à 52 % du temps sur 30 min, quatre graines |
| Variété | 56 à 76 phrases par demi-heure ; 92 à 94 % des suites de 5 notes uniques |
| Raccord des bourdons | saut de 0,002 et 0,015, sous le plus grand pas interne (0,03) : pas de clic attendu |
| À 30 images par seconde | même structure, même niveau |

Contrôles objectifs seulement : **je n'ai pas pu écouter** les deux rendus (20 s, 10 min), hors du dépôt.

**Le budget** : au plus **30 s de sons** par ambiance complète, soit 10,6 Mo en natif et 5,8 Mo sur le web
[calcul]. On ne charge que l'univers en cours et ses voix gagnées ; on lâche l'ancienne en changeant
d'univers (`Sound` se supprime en tombant [lu]) ; la nocturne remplace la 1re voix ; la synthèse se fait
dans une coroutine, un son par image, sans à-coup.

### 4.3 Une ambiance par univers

Règles communes, car le son est une information (verdict §9.6) et l'ambiance ne doit jamais passer pour une
pose :
- seulement les cinq notes de la pentatonique des poses, tirées de `Timbre.base` (juste par construction) ;
- une voix tenue (bourdon, nappe, ocarina) attaque en 60 ms au moins, quand une pose frappe en 4 ms [lu] ;
- une voix frappée (pincée, cloche) joue hors de la tessiture des poses, le plus souvent plus grave ;
- 5 à 10 dB sous les poses, à l'oreille ; rien qui rappelle un tic d'horloge.

| Univers (poses) | Bourdon et texture | 1re voix (10) | 2e voix (40) | 3e voix (120) |
|---|---|---|---|---|
| Le Pré (La, 220 à 1 480 Hz) | quinte grave, souffle ; oiseaux | ocarina | contrebasse pincée, sous les poses | clochettes rares, au-dessus |
| Atelier (Do, 523 à 3 520 Hz) | orgue de verre ; crayon, rare | orgue doux, Do3 à Do4 | deux motifs de vibraphone grave aux cycles de durées différentes, sans battue, comme chez Eno | nappe de verre tenue |
| Flotte (Do, 523 à 3 520 Hz) | nappe FM lente ; vent solaire | sinus « thérémine », grave | pulsation de réacteur à 55 Hz | nappe d'étoiles tenue |
| Jardin (225 à 1 514 Hz) | très grave, eau ; gouttes | cloche de temple grave toutes les 20 à 40 s (celle de sa victoire) | koto sous les poses | souffle de shakuhachi |

La nocturne assombrit la 1re voix ; la saison colore la texture (*Proteus*). Plus tard : Faïence (guitare
en arpèges lents), Lanternes (gong de 98 Hz, grillons).

### 4.4 Le lien avec la mélodie de victoire

En jeu, la « mélodie de victoire » est la grille elle-même : la note de la ligne de chaque pièce, colonne
par colonne, toutes les 90 ms [lu, `play.rs`]. `synth_win` ne sert qu'au Chrono.

1. **À la victoire**, l'ambiance s'efface en 0,5 s et laisse la grille jouer seule.
2. **Elle retient les airs des huit dernières grilles gagnées**, en mémoire seulement. Une phrase sur trois
   en cite 4 à 6 notes, ramenées dans sa tessiture et ralenties ; la première après une victoire cite l'air
   qu'on vient d'entendre. Au défi, toute la famille retrouve le même air du jour. Les œufs de Pâques
   écartaient une « mélodie cachée » composée d'avance ; ici on ne compose rien, on reprend l'air que la
   grille joue déjà. Qu'il se reconnaisse encore, replié et ralenti, est [supposé] : l'écoute le dira.
3. **Elle ne cite jamais la grille à l'écran** : à « Rejouer » ou à « Refaire » un défi, cet air est la
   solution. C'est la seule fuite possible ; un test l'interdit.
4. **Elle répond parfois à une pose** : trois fois sur dix, jamais deux fois en 6 s, la même note revient
   1,5 s plus tard dans sa voix. Cela ne dépend que du geste, jamais de la justesse : dans le Papier, où une
   pièce fausse reste posée, elle répond pareil.

L'indice la baisse de 6 dB pendant 2 s ; une erreur ne change rien ; Rideau, pause et arrière-plan
l'arrêtent en 0,3 s.

### 4.5 Où et quand

Son allumé, volume « Ambiance » au-dessus de zéro, musique de l'univers équipée : elle joue alors dans les
grilles de la campagne, de la réserve, du défi et des cartes postales ; jamais au Chrono, où le temps
presse, ni au tutoriel. Lucifer et l'accueil sont à trancher (questions 1 et 4).

### 4.6 La Boîte à airs

À 700 étoiles, une boîte à musique (cloche FM courte) qui ne joue que des airs gagnés, dans tout univers :
la musique des grilles du joueur. Rien à voir avec l'univers « Boîte à musique » rejeté (verdict §11) : un
son, pas un décor.

### 4.7 Comment tester

- **Tests unitaires** du module pur `ambiance.rs`, qui ne reçoit ni `Board` ni `Level` (une fuite ne
  compilerait pas) : hauteurs dans la gamme ; 7 voix au plus ; 25 à 60 % de silence sur 30 minutes
  simulées ; plus de 85 % de suites de 5 notes uniques ; même graine, même musique ; rien en pause ; l'air
  de la grille à l'écran jamais cité.
- **Un exemple hors jeu** écrit 5 minutes par univers en WAV et vérifie crête (< 0,25), composante continue
  (< 10⁻³), raccords et absence de NaN.
- **Sur appareil** : mémoire avant et après activation (`dumpsys meminfo`, outils du navigateur), temps
  d'image, onglet caché, arrière-plan.
- **À l'oreille** : la famille, deux semaines, trois questions : « trop ou pas assez ? », « une répétition
  entendue ? », « reconnu l'air de la grille d'avant ? ».

---

## 5. Plan

| Étape | Contenu | Coût |
|---|---|---|
| 0 | Étagère des cadeaux d'une mise à jour, ordre des cérémonies, libellés NewMusic et NewSound | S |
| 1 | Sentier qui défile (12 bornes aujourd'hui, à pas fixe de 82 px [lu]) ; sons de pose (ondes 0, 2 et 3, puis Verre et Kalimba) ; patine d'or, pièce de verre, saisons 3, insigne 500. Une borne n'entre dans `progress.rs` qu'avec son objet : les autres suivent aux étapes 2, 5 et 6 | M |
| 2 | Socle musical : `ambiance.rs` et ses tests, banque chargée à la demande, volume « Ambiance », branchements (un seul rédacteur pour `play.rs`, `main.rs`, `save.rs`) ; ambiance du Pré, 1re voix. **Puis deux semaines d'écoute en famille.** | M |
| 3 | 1re voix de l'Atelier, de Flotte et du Jardin | M |
| 4 | Voix 2 et 3, nocturnes, textures de saison | M à L |
| 5 | Effets de pose (Pollen, Ondes, Encre), cadres (Liège, Céramique, Or), effets de victoire (Envol, Aurore) | M |
| 6 | Boîte à airs | S à M |
| 7 | Faïence, puis Lanternes, déjà prévues par le verdict ; leurs bornes et leur patine suivent | L chacun |

**On s'arrête** si, après deux semaines, personne n'a gardé l'ambiance du Pré allumée.

**À ne pas faire** : une musique par défaut ou qui s'allume seule ; une boucle enregistrée, un fichier
audio ; une pulsation stricte, des poses calées sur la musique ; une ambiance qui lit la justesse,
l'avancement ou la solution, ou qui cite la grille à l'écran ; une voix qui sonne comme une pose ; des
récompenses tirées au hasard, un compteur « 3/12 musiques », une musique datée ; relever un seuil, retirer
quoi que ce soit ; quinze cérémonies de suite après une mise à jour ; de la musique au Chrono.

---

## 6. Questions pour le propriétaire

1. **L'accueil et la Vitrine** : l'ambiance y joue-t-elle aussi, plus bas, ou seulement dans les grilles ?
2. **Le Jardin** : passer sa note de base de 225 à 220 Hz, pour que l'indice s'accorde à son ambiance ? Le
   bloc de bois changerait à peine.
3. **Les voix suivantes d'une musique** : surprises jamais annoncées, ou silhouettes dans la Vitrine ?
4. **Lucifer** : une musique de nuit gagnée à la première aube, ou le silence ?
5. **Les sons de pose sur le Sentier** : bienvenus, ou chaque univers garde-t-il son seul timbre ?

---

### Sources

- App Unwrapper, *Alto's Adventure* : https://appunwrapper.com/2015/02/19/altos-adventure-review/
- *Dorfromantik*, Steam : https://store.steampowered.com/app/1455840/Dorfromantik/
- TidBITS, *Threes!* : https://tidbits.com/2014/02/21/funbits-threes-is-good-company-for-iphone-and-ipad/
- Wikipédia, *Mini Metro* : https://en.wikipedia.org/wiki/Mini_Metro_(video_game)
- Deci, Koestner, Ryan (1999) : https://depts.washington.edu/techdocs/papers/deciExtrinsicRewardsAndIntrinsicMotivation99.pdf
- Wikipédia, modèle de Kano : https://en.wikipedia.org/wiki/Kano_model
- D. Cook, *Loops and arcs* : https://lostgarden.com/2012/04/30/loops-and-arcs/
- J. Hopson, rétrospective : https://gamedeveloper.com/design/10-years-of-behavioral-game-design-with-bungie-s-research-boss
- B. Eno, *Generative Music* (1996) : https://inmotionmagazine.com/eno1.html
- T. Parviainen, *How Generative Music Works* : https://teropa.info/loop/
- Wikipédia, *Bloom* : https://en.wikipedia.org/wiki/Bloom_(software)
- Designing Sound, *Mini Metro* : https://designingsound.org/2016/02/18/the-programmed-music-of-mini-metro-interview-with-rich-vreeland-disasterpeace
- Game Developer, *Proteus* : https://www.gamedeveloper.com/audio/the-sound-and-music-of-proteus-an-academic-case-study
- GameSpy (2008), *Spore* : https://moredarkthanshark.org/eno_int_gspy-feb08.html ; BeyondSims : https://beyondsims.com/2008/02/the-beat-goes-on-dynamic-music-in-spore/
- MCV, *Monument Valley* : https://mcvuk.com/development-news/heard-about-the-sounds-of-monument-valley
- The Next Web, *Alto's Odyssey* : https://thenextweb.com/news/how-altos-odyssey-transports-players-to-a-whole-new-world
- Minecraft Wiki, *Music* : https://minecraft.wiki/w/Music
