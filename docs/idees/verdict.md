# Verdict du juge

Ce document tranche entre les propositions A et B. Il s'appuie sur le brief, sur `etat_moteur.md` et sur la
vérification d'un échantillon de sources. Les décisions du brief ne sont pas rediscutées. Tous les nombres
sont des valeurs de départ : on les recalibre avec les temps réels de la famille (le jeu les enregistre en
local).

Vocabulaire : les techniques sont celles du solveur humain du moteur, numérotées de 1 à 9 :
1 Voisines, 2 Complète, 3 Dernières cases, 4 Confinement, 5 Étouffement, 6 Paire, 7 Triplet, 8 Quadruplet,
9 Impasse. Le **score** est celui du moteur (poids 0, 0, 1, 2, 3, 6, 10, 15, 25). Le **temps cible** est
celui du moteur : `T = 10 s + 0,6 s × cases + 1,4 s × score`. « c » désigne le côté d'une case.

Ce que disent les deux propositions en même temps, et que je retiens comme signal fort :

- deux univers de départ (hérissons et géométrique) ;
- l'indice qui montre d'abord la zone, puis la phrase ;
- le Carnet des techniques ;
- le fil rouge qui explique une erreur ;
- le Chrono à paliers et son fantôme ;
- la semaine en pente du défi du jour ;
- les séries souples ;
- les grilles Lucifer curées et numérotées ;
- le tore et l'anti-cavalier comme variantes ;
- la gamme qui monte pendant le glisser ;
- le rejeu accéléré ;
- la loupe sur grandes grilles.

---

## 1. Sources vérifiées

J'ai contrôlé 27 liens : 8 cités par A seul, 17 par B seul, 2 par les deux. J'ai aussi recompté moi-même les
comptages par force brute de B.

Bilan : les sources de B sont précises et presque toutes exactes. Celles de A sont souvent des racines de
site (gdcvault.com, nikoli.co.jp, gmpuzzles.com).

- Une attribution est **fausse**, établie à la lecture : l'entretien sur *Mini Metro* ne parle d'aucune gamme
  pentatonique.
- Une est **non confirmée** après recherche : Logic Masters pour l'anti-cavalier.
- Trois n'ont **pas pu être lues**, donc ne sont pas vérifiées : Puzzmo, stfj.net, la conférence d'Elyot
  Grant.

Les idées concernées perdent ce soutien, sans être rejetées pour autant.

| Lien | Cité par | Verdict | Remarque |
|---|---|---|---|
| https://www.gmpuzzles.com/blog/?p=350 | A, B | **Confirmée** | Créé par Hans Eendebak pour le championnat du monde 2003. Solution unique « par la seule logique ». En 2★, le 8×8 est jugé trivial et le 10×10 préféré. |
| https://designingsound.org/2016/02/18/the-programmed-music-of-mini-metro-interview-with-rich-vreeland-disasterpeace | A, B | **Partielle** | Confirmés : la boucle de jeu sert de séquenceur, et des plafonds limitent la densité. **Aucune mention d'une gamme pentatonique** (A la lui attribue). « Le son traduit l'état du réseau » (B) n'y est pas explicite. |
| https://docs.rs/macroquad/latest/macroquad/audio/struct.PlaySoundParams.html | B | **Confirmée** | Seuls `looped` et `volume` existent, sans hauteur ni vitesse. D'où la banque de notes pré-synthétisées (§9). |
| https://lichess.org/page/storm | B | **Confirmée** | 3 min. La barre de combo rend +3, +5, +7 puis +10 s. Une erreur vide la barre et coûte 10 s. Les puzzles durcissent. |
| https://www.axios.com/snapping-wordle-streak-e1eeb55d-e268-4e81-81a0-a8e36726276b.html | B | **Confirmée** | Gage : le plaisir d'une belle série sans « l'insatisfaction suprême » de briser quelque chose de parfait. Soutient seule la série souple (§5). |
| https://game-solver.com/star-battle-go-logic-puzzles/ | B | **Partielle** | Confirmés : trou entre Facile et Difficile, lignes et bords trop semblables, Annuler trop près, chrono masquable. « Indices qui expliquent » est exagéré : les joueurs demandent des indices et de voir leurs erreurs. |
| https://mwm.ai/apps/pawdoku-logic-puzzle/6782894084 | B | **Confirmée** | Un joueur daltonien est parti pour une appli à motifs. Une barre « trouvées » révèle l'ordre des couleurs de la solution. Les indices expliquent. |
| https://justuseapp.com/en/app/6737204850/queens-logic-board-puzzle/reviews | B | **Confirmée** | La perte de progression après une mise à jour est la plainte la plus fréquente. Aussi : indice sans « pourquoi », devinette, « roue de hamster ». |
| https://game-solver.com/queen-rules/ | B | **Confirmée** | Le monde 2 est aussi facile que le monde 1. Musique impossible à couper sans couper les effets. |
| https://hn.svelte.dev/item/44275900 | B | **Confirmée** | Queens décrit comme une version « en moins de deux minutes ». Le 10×10 à 2★ est cité en favori. Les grilles dures ont un « point d'étranglement ». |
| https://krazydad.com/twonottouch/adv_tutorial | B | **Confirmée** | Règles 2★ décrites : carrés de quatre, grappes, colocataires, cabales. |
| https://mspiegel.github.io/queens-without-backtracking/HEURISTICS.html | B | **Confirmée** | Trois niveaux de règles : formes de régions, tiroirs N dans N, contradiction courte en dernier recours. Proche des 9 techniques du moteur. |
| https://medium.com/from-the-aether/good-sudoku-is-a-roguelike-11dcc2e92baa | B | **Confirmée** | L'indice part de ce que le joueur a rempli, montre l'étape suivante et nomme la stratégie. |
| https://hey.gg/blog/zachgage | B | **Confirmée** | « Personne ne lit » les tutoriels. Un indice ne doit pas donner la réponse. Tout ce qu'on enlève de l'assiette aide à penser. |
| https://www.playgoodsudoku.com/ | A | **Partielle** | La page montre la prochaine étape logique et les techniques par difficulté. Elle ne nomme pas les auteurs. |
| https://www.gamedeveloper.com/marketing/josh-wardle-reflects-on-the-the-unconventional-road-to-wordle-s-success | B | **Confirmée** | La grille raconte « l'histoire » de la partie. Pas de lien dans le message. « Trois minutes par jour ». |
| https://www.moddb.com/tutorials/reflections-on-difficulty-pacing-in-puzzledorf | B | **Confirmée** | Avec une courbe qui monte sans cesse, le joueur sent rarement qu'il progresse. Une grille plus facile après une dure le lui fait sentir. |
| https://www.psychologyofgames.com/2019/12/why-do-people-collect-virtual-items/ | B | **Confirmée** | Deux ressorts : la difficulté d'obtention (temps, talent, social) et l'authenticité (patine, métadonnées). |
| https://www.puzzmo.com/manifesto | A | **Non vérifiable** | Page inaccessible à l'outil ; le manifeste existe (extraits cités ailleurs). Non lu : la citation « une grande respiration » n'est pas vérifiée. A s'en sert aussi comme lien pour la théorie de l'autodétermination de Deci et Ryan, dont ce manifeste n'est pas la source. |
| http://www.stfj.net/ | A | **Non vérifiable** | Certificat HTTPS expiré : non lu. La « lisibilité dans le métro » attribuée à Gage n'est pas vérifiée ; l'argument de A pour le nom perd ce soutien. |
| https://jfly.uni-koeln.de/color/ | A | **Confirmée, insuffisante** | Page d'Okabe et Ito (archive de 2008). Sa palette compte environ 8 couleurs : elle ne peut pas fournir 11 régions. |
| https://sronpersonalpages.nl/~pault/ | A | **Confirmée, à nuancer** | Les palettes qualitatives comptent de 3 à 9 couleurs, sauf la palette « dark », qui compte 11 couleurs sombres. A ne dit pas laquelle il prend. Pour des aplats sous des croix et des pièces sombres, je préfère les palettes calculées du §3. |
| https://logic-masters.de/ | A | **Non confirmée** | L'anti-cavalier y est surtout une contrainte de sudoku. Je n'ai trouvé aucune « variante Star Battle adorée ». La variante reste retenue pour d'autres raisons (§7). |
| https://gdcvault.com/play/1034267/System-Centric-Puzzle-Design-in | A | **Partielle** | La conférence existe (GDC 2024), mais A ne donne que la racine gdcvault.com. |
| https://gdcvault.com/play/1027306/30-Puzzle-Design-Lessons-From | A | **Non vérifiable** | A cite la conférence sans lien. Elle existe (Elyot Grant, GDC 2021), mais je ne l'ai pas lue : l'affirmation « le joueur part après trois grilles dures » n'est pas vérifiée. |
| https://www.raphkoster.com/wp-content/uploads/2026/07/Theory-of-Fun-10-Years-Later.pdf | B | **Non vérifiable** | Fichier présent mais de plus de 10 Mo : non lu. B l'avait marqué [résumé]. L'idée est conforme au livre. |
| https://www.ukpuzzles.org/ukpl/library/Advanced%20Star%20Battle%20IB%202023.pdf | B | **Non vérifiable** | Le PDF existe, mais son texte est illisible par mes outils. B l'avait marqué [résumé]. |
| Tableau de force brute de B (§6.0) | B | **Confirmée** | Recompté : 14, 90, 646, 5 242, 47 622, 479 306 et 5 296 790 placements de 5×5 à 11×11. En anti-cavalier : 0, 0, 2, 20, 158, 1 960 et 26 302. Identiques. |

---

## 2. Nom du jeu

**Choix : Notoca** (proposé par A). Ça se prononce « no-TO-ca », avec un c toujours dur.

- **Sens.** *No toca* veut dire « ne touche pas » en castillan et en valencien, et *non tocca* en italien :
  le nom dit la règle signature. Il n'est lié à aucun univers.
- **Langues.** Trois syllabes ouvertes que les six langues lisent pareil. L'irlandais lit toujours le c « k ».
- **Partage.** Il tient bien en tête du message : `Notoca #128`.
- **Risque.** Une association légère avec la marque d'applis pour enfants *Toca Boca*. Ce n'est pas un jeu
  du genre et le nom est différent.

**Remplaçants, dans l'ordre :**

1. **Intacta** (A) : « non touché », et grille finie sans erreur. Trouvé seulement *Tacta*, un jeu de
   cartes, et *Lux Intacta*, un jeu de tir. Aucun puzzle.
2. **Enclava** (A) : l'enclave, la région isolée. Trouvé seulement *Enclave*, un jeu d'action de 2002, et un
   jeu de plateau. Aucun puzzle.

**Écartés à la vérification :**

- *Orla* : le jeu de puzzle iOS *Orlu* en est à une lettre.
- *Aparta* : *Hex Apart* est un puzzle iPad où les tuiles ne doivent pas se toucher.
- *Separo* : *Separation* est un puzzle itch.io avec la même règle.
- *Noli* : il fait écho à *Nikoli*, l'éditeur du genre.
- *Una* : mot trop courant, proche d'*UNO*.

**Vérification.** Recherche web standard sur Notoca et ses graphies proches (Notoka, « No Toca »), dans
l'App Store, Google Play, itch.io, Steam et sur le web : aucun jeu ni appli de puzzle de ce nom. Ce n'est pas
une recherche de marque.

---

## 3. Univers

### 3.0 Règles communes

**Accès.** Deux univers de départ : **Le Pré** et **Atelier**. Les deux propositions sont d'accord.
Le Pré explique la règle et sert au tutoriel ; Atelier donne la lisibilité maximale à la joueuse rapide.

**Six univers retenus, dans l'ordre d'accès.** Chaque déblocage a deux clés : il suffit de l'une ou de
l'autre (idée de B).

| # | Univers | Clé « régularité » | Clé « maîtrise » | Arrive |
|---|---|---|---|---|
| 1 | **Le Pré** (hérissons) | dès le début | — | v0.1 |
| 2 | **Atelier** (géométrique) | dès le début | — | v1 |
| 3 | **Flotte** (vaisseaux) | 20 ★ | réussir l'Épreuve d'entrée (§4.2) | v1 |
| 4 | **Jardin** (galets) | 60 ★ | 10 médailles d'or | v1 |
| 5 | **Faïence** (azulejos) | 7 défis du jour finis, pas forcément d'affilée | 150 ★ | plus tard |
| 6 | **Lanternes** (lac de nuit) | 270 ★ | finir le chapitre E1 d'Expert | plus tard |

**Rythme pour le débutant.** À 1,5 à 2 étoiles par grille, il obtient Flotte en 10 à 13 grilles (première
soirée). Jardin vient vers 30 à 40 grilles. Lanternes arrive vers la fin de Difficile : 270 ★, c'est 60 % des
450 étoiles de Facile, Moyen et Difficile.

**Couleurs des régions.** Chaque univers a 11 couleurs. Je les ai calculées puis contrôlées par script :

- écart CIEDE2000 d'au moins 14,9 entre deux couleurs en vision normale ;
- écart d'au moins 7,1 en simulation deutéranope et protanope, et d'au moins 8,8 en tritanope (matrices de
  Machado 2009, sévérité maximale) ;
- contraste d'au moins 3:1 entre chaque couleur et le trait de frontière.

Ce contrôle devient un test unitaire.

Pour une grille de N < 11 régions :

1. prendre les N premières couleurs dans l'**ordre** donné pour l'univers ;
2. les attribuer par coloriage glouton : la région qui a le plus de voisines d'abord, et pour chacune, la
   couleur la plus éloignée (en simulation deutéranope) de ses voisines déjà colorées ;
3. graine = identifiant de la grille, pour que le résultat soit déterministe.

**Motifs (double codage).** Le motif n° i accompagne toujours la couleur n° i. Chaque univers les dessine
dans son style (mousse, ratissage, joints…), mais avec la même géométrie :

| N° | Motif |
|---|---|
| 1 | uni |
| 2 | points |
| 3 | rayures obliques / |
| 4 | rayures horizontales |
| 5 | quadrillage |
| 6 | chevrons |
| 7 | vagues |
| 8 | petits cercles |
| 9 | rayures obliques \ |
| 10 | damier fin |
| 11 | tirets verticaux |

Opacité : 12 % par défaut, 22 % en « Standard », 35 % en « Fort ».

**Traits.**

- Frontière de région : 0,055c, au moins 3 px, couleur « trait ».
- Quadrillage interne : 0,015c, au moins 1 px, trait à 18 %.
- Toute pièce est cernée du trait (2 à 2,5 px). C'est ce contour qui la détache : il fait au moins 3:1 avec
  chacune des 11 couleurs (vérifié).
- Le corps d'une pièce, lui, peut être proche d'une teinte : le hérisson #8A6248 sur Sapin #558279 fait 1,2:1,
  et une pièce claire sur une région claire aussi. Les pièces à corps sombre (hérisson, galet) ajoutent donc
  un liseré clair extérieur #FFF8EC à 60 %, de 1,5 px. Les pièces claires gardent leur ombre portée.
- Le test unitaire vérifie aussi le contraste du contour contre chaque couleur.

**Saisons.** Une saison change le décor, le fond et l'accent. Elle ne change **jamais** les 11 couleurs : pas
de revalidation à faire.

**Refus.** Chaque univers montre pourquoi deux pièces ne se touchent pas, au refus et dans le tutoriel.

### 3.1 Le Pré : hérissons (départ, v0.1)

- **Pièce.** Le hérisson de profil existant.
  - Corps : demi-ellipse 0,70c × 0,46c, #8A6248.
  - Piquants : éventail de 9 triangles #5A3E2B de 0,16c. Au-delà de 9×9, 7 triangles plus épais.
  - Tête : ellipse #E9D2B0 de 0,26c × 0,20c à droite, museau pointu.
  - Truffe : disque #2A1E18 de rayon 0,035c. Œil : disque de rayon 0,03c avec un reflet blanc.
  - Deux pattes ovales ; tout le corps tient dans 70 % de la case.
  - Animation : il respire (échelle verticale ±2 %, période 4 s) et cligne toutes les 4 à 7 s.
- **Croix.** Deux brindilles croisées : rectangles arrondis couleur trait à 75 %, longueur 0,5c.
- **Régions.** Parcelles d'un pré : points de mousse, vagues d'herbe, cercles de trèfle… Décor existant :
  collines, nuages, fleurs.
- **Couleurs** (n° : nom #hex).
  1. Miel #F6CD97
  2. Ciel #CFE5F4
  3. Bouleau #E9E3D6
  4. Pousse #C7CA62
  5. Églantine #E2A4B5
  6. Lavande #B4BAEE
  7. Ocre #C5913A
  8. Mousse #86B67A
  9. Terre cuite #BE6B4E
  10. Sapin #558279
  11. Bruyère #8F70B0
- **Ordre pour N < 11** : 1, 11, 10, 2, 9, 8, 7, 6, 3, 5, 4.
- **Ambiance.**
  - Fond #F4EEDC, en dégradé vers #DCEAF2 en haut.
  - Trait #382C23.
  - Accent #E0663E.
- **Refus.** Les deux hérissons hérissent leurs piquants (+30 % en 150 ms) et sursautent de 0,06c.
- **Timbre.**
  - Pose : pincement boisé en Karplus-Strong (bruit de 8 ms dans une ligne à retard filtrée, extinction en
    0,4 s).
  - Croix : froissement (bruit rose en passe-bande de 2 à 4 kHz, 40 ms).
  - Erreur : petit glissando de 900 à 600 Hz en 120 ms.
- **Victoire.**
  - Les hérissons sautent de 0,15c, en vague de gauche à droite, à 60 ms d'écart.
  - Chacun renifle deux fois (bruit en passe-bande à 3 kHz, 50 ms).
  - Puis 12 feuilles vectorielles tourbillonnent pendant 1,2 s.
- **Variantes de pièces.**
  - Hérisson albinos : corps #EDE3D6, piquants #CBBBA8, œil #C86B7A.
  - Hérisson à pomme : disque #D2483C avec une feuille, piqué sur le dos.
  - Bonnet d'hiver : triangle arrondi rayé, avec un pompon.
  - Prestige : **porc-épic** (corps allongé, 7 piquants de 0,30c). Il est utilisé d'office dans les grilles
    « Piquants longs ».
  - Prestige : hérisson à lunettes d'aviateur.
- **Saisons.** Hiver (neige, ciel gris-bleu) et Printemps (fleurs, ciel clair).

### 3.2 Atelier : géométrique (départ, v1)

- **Pièce.** La gemme existante.
  - Hexagone régulier pointe en haut, de rayon 0,36c.
  - Six triangles du centre vers les sommets : trois clairs (blanc à 92, 78 et 64 %) et trois sombres (trait
    à 18, 30 et 42 % sur blanc).
  - Contour de 2,5 px couleur trait.
  - Ombre portée décalée de 0,05c vers le bas, noir à 22 %.
  - Petit losange blanc de reflet en haut à gauche.
- **Régions.** Aplats francs, avec les motifs à pleine netteté. Décor : formes pâles (existant).
- **Couleurs.**
  1. Jaune #FAE672
  2. Bleu pâle #D7E7FA
  3. Rose #F6B8C4
  4. Orange #F79341
  5. Vert tendre #98DB9A
  6. Azur #45ACE8
  7. Vermillon #D85445
  8. Émeraude #379185
  9. Cobalt #5869C3
  10. Mauve #B077AE
  11. Grège #ADA695
- **Ordre pour N < 11** : 1, 9, 7, 2, 11, 6, 4, 10, 3, 5, 8.
- **Ambiance.**
  - Fond #F5F1E8 (ivoire).
  - Trait #23262E (encre).
  - Accent #E4572E.
- **Refus.** Les deux gemmes se repoussent : recul de 0,08c, retour en ressort en 200 ms. Cinq lignes de champ
  se tordent entre elles.
- **Timbre.**
  - Pose : marimba (sinus fondamental + partiel × 4 à −12 dB, extinction en 300 ms).
  - Croix : clic de 5 ms (bruit en passe-haut).
- **Victoire.**
  - Une onde concentrique part de la dernière pièce.
  - Chaque gemme touchée par l'onde pivote de 60° et joue sa note.
  - Les aplats glissent de 0,1c et reviennent.
- **Variantes.** Disque, losange, anneau. Prestige : gemme dorée (faces #F2C84B, #C99A2E, #8F6A1C).
- **Saisons.** Nuit (fond #1C1F27) et Kraft (fond #D9C6A5).

C'est l'univers conseillé par défaut en Chrono et en Lucifer.

### 3.3 Flotte : vaisseaux (à débloquer, v1)

- **Pièce.** La fusée existante.
  - Corps : ellipse verticale 0,30c × 0,56c, #E8ECF5, avec un nez triangulaire arrondi.
  - Hublot : disque de rayon 0,07c, #6FC3FF, cerclé de trait.
  - Deux ailerons triangulaires #FF6B5B.
  - Flamme : deux triangles #FFB347 et #FFE08A, hauteur qui scintille de ±15 % à 8 Hz.
  - Flotte de ±0,03c à 0,5 Hz.
  - À la pose, un **bouclier** ovale (contour #29B1FB à 40 %) apparaît puis s'efface en 300 ms.
- **Régions.** Secteurs d'une nébuleuse : poussière d'étoiles (points), filaments (vagues), grille de
  coordonnées (quadrillage). Décor existant : ciel étoilé, planète annelée, étoile filante.
- **Couleurs.**
  1. Or stellaire #EFD67C
  2. Givre #C9D9E9
  3. Nébuleuse #EEA6C2
  4. Réacteur #F2804D
  5. Menthe #88BE7E
  6. Cyan #29B1FB
  7. Grenat #CB4D63
  8. Sarcelle #289789
  9. Indigo #5157AD
  10. Magenta #B660C6
  11. Lune #8D92AF
- **Ordre pour N < 11** : 1, 9, 6, 7, 11, 2, 4, 8, 10, 5, 3.
- **Ambiance.**
  - Fond #121A33, en dégradé vers #1E2748. Jamais de noir pur.
  - Trait #0A0F22.
  - Accent #FFB347.
- **Refus.** Les deux boucliers apparaissent et crépitent (trois arcs brisés blancs, 120 ms). Les fusées
  reculent.
- **Timbre.**
  - Pose : bip en synthèse FM (porteuse sinus, rapport 2:1, indice qui tombe de 1,5 à 0 en 150 ms).
  - Croix : ping radar (sinus à 1,8 kHz pendant 30 ms, écho à −12 dB après 80 ms).
  - Erreur : basse feutrée à 110 Hz, 150 ms.
- **Victoire.** Les réacteurs doublent de taille. Les fusées partent vers le haut, une par une à 50 ms
  d'écart, et leurs traînées dessinent la solution.
- **Variantes.** Soucoupe, sonde, cargo. Prestige : intercepteur.
- **Saisons.** Aurore (fond #2A1E3F, rubans d'aurore) et Éclipse (soleil noir cerclé d'or).

### 3.4 Jardin : galets sur sable ratissé (à débloquer, v1)

- **Pièce.** Un galet.
  - Ellipse 0,60c × 0,44c, #3E3B38, contour #2A2725.
  - Reflet : ellipse #8A857F à 35 %, en haut à gauche.
  - Autour : deux cercles de sable ratissé #F7F2E8 à 55 %, de rayons 0,40c et 0,48c, coupés au bord de la
    case.
- **Régions.** Sable ratissé : chaque motif est un ratissage (droit, vagues, damier, cercles…). Décor :
  bordure de mousse et une feuille d'érable rouge.
- **Couleurs.**
  1. Sable #F1E4C6
  2. Brume #D6E8EE
  3. Grès rose #E0C0BB
  4. Paille #D6A267
  5. Lichen #ACCB9A
  6. Ardoise #8FACC3
  7. Argile #B87862
  8. Mousse #719486
  9. Glycine #7D7FA3
  10. Prune #B389A0
  11. Pierre #ABA795
- **Ordre pour N < 11** : 5, 10, 1, 4, 9, 11, 7, 6, 2, 8, 3.
- **Ambiance.**
  - Fond #EDE7DA.
  - Trait #3A3632.
  - Accent #C7473A (l'érable).
- **Refus.** Les cercles des deux galets se mêlent et se brouillent pendant 200 ms.
- **Timbre.**
  - Pose : bloc de bois (bruit en passe-bande à 900 Hz, Q de 8, 60 ms, plus un sinus à 450 Hz).
  - Croix : grattement de râteau (bruit rose en passe-bas à 1,2 kHz, 70 ms).
  - Victoire : cloche en synthèse FM (rapport 1,4, extinction en 2 s).
- **Victoire.** Les cercles s'élargissent jusqu'à se rejoindre, et le sable se ratisse en grands cercles
  autour du centre. Une feuille d'érable tombe en zigzag.
- **Variantes.** Galet moussu (taches #7E9A5A), pierre fendue, galet blanc #E9E4DA. Prestige : lanterne de
  pierre.
- **Saisons.** Automne et Neige (fond #F4F6F8).

### 3.5 Faïence : azulejos (plus tard)

- **Pièce.** Un médaillon.
  - Disque de rayon 0,36c, blanc d'étain #FBF8F0, contour de 2,5 px couleur trait.
  - Rosace : 8 pétales, des ellipses de 0,14c × 0,05c en #23468F.
  - Cœur : disque #E9B53B de rayon 0,06c.
  - Anneau #23468F de 1,5 px à 0,30c du centre.
- **Régions.** Panneaux de carreaux : un fin quadrillage de joints s'ajoute au motif de la région.
- **Couleurs.**
  1. Jaune #F4E885
  2. Blanc bleuté #DAE6F8
  3. Rose #E7B8C4
  4. Orange #FD9F53
  5. Vert d'eau #A0E7B3
  6. Bleu ciel #59ABDD
  7. Sienne #BC533F
  8. Vert cuivre #439070
  9. Cobalt #5568C2
  10. Manganèse #9C7298
  11. Étain #B1AC97
- **Ordre pour N < 11** : 1, 9, 7, 2, 6, 11, 10, 5, 4, 8, 3.
- **Ambiance.**
  - Fond #F7F3EA.
  - Trait #162447.
  - Accent #E0A21C.
- **Refus.** Une fêlure (ligne brisée) traverse les deux médaillons pendant 300 ms.
- **Timbre.**
  - Pose : tintement de céramique (FM, porteuse à 1 760 Hz, rapport 3,5, 200 ms).
  - Croix : « tac » d'argile (bruit en passe-bande à 600 Hz, 30 ms).
- **Victoire.**
  - Les carreaux se retournent en vague diagonale, à 40 ms d'écart.
  - Ils révèlent une **rosace tirée de la solution** : une branche par pièce, l'angle selon la colonne, la
    longueur selon la ligne.
  - Chaque grille a ainsi la sienne (idée de B).
- **Variantes.** Rosaces à 4 et à 6 branches, étoile à 12 branches. Prestige : médaillon lustré d'or.
- **Saisons.** Valence (décor bleu et jaune) et Majolique (décor ocre).

### 3.6 Lanternes : lac de nuit (plus tard)

- **Pièce.** Une lanterne de papier ronde.
  - Disque de rayon 0,32c, #F6E2B8, en dégradé radial vers #F2A541 au centre.
  - Trois côtes verticales : arcs #C8783A de 1,5 px.
  - Chapeau et base : rectangles arrondis #3A2A1E de 0,20c × 0,05c.
  - Halo : dégradé radial additif #FFC86B à 25 %, de rayon 0,55c, **sans flou**.
  - La lumière vacille de ±8 % à 3 Hz.
- **Régions.** Bassins séparés par des roseaux : reflets (rayures horizontales), nénuphars (cercles), rides
  (vagues).
- **Couleurs.**
  1. Paille dorée #DDD483
  2. Clair de lune #BFD4E6
  3. Lotus #F9BBC4
  4. Ambre #D18D4E
  5. Roseau #84C291
  6. Lagon #539CD4
  7. Vermillon #C25F50
  8. Céladon #598A7E
  9. Indigo #4D5FB8
  10. Prune #A966A0
  11. Galet #9694A5
- **Ordre pour N < 11** : 1, 9, 7, 2, 8, 11, 5, 4, 3, 10, 6.
- **Ambiance.**
  - Fond #151833, en dégradé vers #0E1026.
  - Trait #080A18.
  - Accent #FFC86B.
- **Refus.** Les deux flammes vacillent fort et le bord du papier roussit (#C2502F, 200 ms).
- **Timbre.**
  - Pose : petite cloche (partiels inharmoniques 1 ; 2,76 ; 5,4, extinction en 1,2 s).
  - Croix : clapotis (bruit en passe-bas qui glisse de 1 à 0,4 kHz, 60 ms).
  - Victoire : gong lointain (98 Hz, 3 s, −10 dB).
- **Victoire.** Les lanternes s'envolent lentement, à 80 ms d'écart, et le ciel pâlit de #151833 à #3A3F6B.
- **Variantes.** Lanterne cubique, lotus lumineux, luciole. Prestige : lanterne de l'aube.
- **Saisons.** Fête (guirlandes) et Brume.

---

## 4. Progression et déblocages

**Principe.** Pas de monnaie, pas de boutique : on débloque en **franchissant des seuils**. B a raison : un
seuil informe (« tu as 60 étoiles »), alors qu'une monnaie crée des comptes et l'air d'un jeu gratuit à
achats.

**Quatre sources de déblocage :**

- le **Sentier**, nourri par le total d'étoiles ;
- la **patine**, nourrie par les grilles gagnées dans chaque univers ;
- les **récompenses de mode** (Chrono, Expert, Lucifer, défi du jour) ;
- les **insignes**.

Le tableau des univers (§3.0) reste la référence pour les deux clés de chaque univers.

### 4.1 Étoiles et médailles

- **Étoiles** : ★1 grille finie, ★2 sans erreur, ★3 sous le temps cible T.
- **Ce qui compte pour le Sentier** :
  - les étoiles de la campagne (Facile, Moyen, Difficile, Expert : 200 grilles, donc 600 ★ au plus) ;
  - les étoiles du défi du jour (3 par jour au plus) ;
  - depuis la v1.5, une boîte vaut une étoile, et une partie d'avant garde en acquis les étoiles qu'elle avait en plus.
- **Ce qui ne compte pas** : la réserve libre (§8) et Lucifer, qui a ses propres récompenses.
- **Médailles de temps**, avec le temps cible T de chaque grille :

| Médaille | Temps |
|---|---|
| Bronze | ≤ 1,5 × T |
| Argent | ≤ T (comme la 3e étoile) |
| Or | ≤ 0,55 × T |

Exemple : une 9×9 de score 80 a T = 2:50 ; l'or est sous 1:34.

Les seuils « 10 médailles d'or » et « 30 médailles d'or » comptent les grilles de campagne et les défis du
jour. Les médailles des manches du Chrono n'y comptent pas : elles ont leurs récompenses (§6.4).

### 4.2 Accès aux modes

- **Facile, Moyen, Difficile** : ouverts dès le début (décidé).
- **Chrono** : ouvert dès le début, au palier 1.
- **Défi du jour** : ouvert dès le début.
- **Expert** : finir les 3 premiers chapitres de Difficile (30 grilles) **ou** réussir l'**Épreuve
  d'entrée**.
  - L'Épreuve est une 9×9 Difficile (score de 100 à 120, Triplet exigé), à finir sans erreur ni indice et
    sans limite de temps.
  - On y accède par un bouton discret sur le cadenas d'Expert (pictogramme d'une flèche qui saute des
    marches).
  - La réserve compte 60 grilles (5 jusqu'à la v1.4.2) ; chaque essai prend la suivante. La réussite ouvre aussi Flotte.
- **Lucifer** : finir le chapitre E2 d'Expert **ou** franchir la **Porte**.
  - La Porte est une 11×11 Expert (Impasse exigée), à finir sans erreur, sans indice et sans croix
    automatiques.
  - Elle a aussi une réserve de 60 grilles (5 jusqu'à la v1.4.2).

### 4.3 Le Sentier

Un écran unique : un chemin jalonné de bornes. La prochaine borne est toujours visible, en silhouette, avec
le nombre d'étoiles qui manquent. Les écarts entre bornes vont de 20 à 30 étoiles au début, puis de 70 à
90.

| ★ | Borne |
|---|---|
| 20 | Univers **Flotte** |
| 40 | Effet de victoire « Kintsugi » : l'or coule le long des frontières (idée de A) |
| 60 | Univers **Jardin** |
| 90 | Cadre de grille « Bois » |
| 120 | Effet de victoire « Feu d'artifice » |
| 150 | Effet de victoire « Constellation », et univers **Faïence** dès sa sortie |
| 200 | Effet de pose « Étincelles » |
| 270 | Cadre « Ardoise », et univers **Lanternes** dès sa sortie |
| 340 | Cadre « Laiton » |
| 420 | Effet de victoire « Pluie d'étoiles » |
| 510 | Cadre « Néon » |
| 600 | Insigne « Ciel plein » |

Quand Faïence et Lanternes sortent, elles s'ajoutent à leur borne. Un joueur qui a déjà le nombre d'étoiles
les reçoit aussitôt.

### 4.4 La patine (par univers)

Chaque univers compte les **grilles gagnées** dans cet univers, tous modes confondus, réserve libre
comprise.

| Grilles gagnées | Déblocage |
|---|---|
| 5 | variante de pièce 1 |
| 15 | saison 1 |
| 30 | variante 2 |
| 50 | saison 2 |
| 80 | variante 3 |

Une fiche par univers affiche son histoire en chiffres et en pictogrammes, par exemple
« 🦔 47 · 03/2027 » : 47 grilles, depuis mars 2027. Idée de B (patine, authenticité).

### 4.5 Récompenses de mode

| Source | Récompense |
|---|---|
| Chrono | voir §6.4 |
| Expert, chapitre E1 | clé « maîtrise » de Lanternes |
| Expert, chapitre E2 | accès à Lucifer |
| Expert, chapitre E4 (Piquants longs) | **porc-épic** (Le Pré) |
| 30 médailles d'or | gemme dorée (Atelier) |
| 11 tampons « maîtrisée » au Carnet | lanterne de pierre (Jardin) |
| Or sur 30 défis du jour | médaillon lustré d'or (Faïence) |
| 1re victoire en Lucifer | effet de victoire « Aube », utilisable partout |
| 1re aube dorée en Lucifer | lanterne de l'aube (Lanternes) |
| Défi du jour | le Collier du mois (§5.4) |

Une récompense d'un univers pas encore débloqué attend dans la Vitrine, marquée d'un cadenas, jusqu'à ce que
l'univers s'ouvre.

### 4.6 Insignes

Douze insignes, dessinés et chiffrés, sans mots (idée de B : ni traduction ni titre qui vieillit) :

| Insigne | Condition |
|---|---|
| Ciel plein | 600 ★ |
| Hérisson de bronze « 100 » | 100 grilles gagnées, tous modes |
| Hérisson d'argent « 300 » | 300 grilles gagnées |
| Hérisson d'or « 1000 » | 1 000 grilles gagnées |
| Éclair | palier 12 du Chrono |
| Éclair d'or | or sur les 12 paliers du Chrono |
| Aube « n/30 » | grilles Lucifer vaincues ; bronze à 1, argent à 12, or à 30 |
| Aube dorée | 10 grilles Lucifer gagnées au premier essai |
| Carnet | 11 tampons « maîtrisée » |
| Collier | 3 colliers mensuels complets |
| Série « 30 » | meilleure série d'au moins 30 jours |
| Sans faute « 50 » | 50 grilles Difficile ou Expert sans erreur ni indice |

### 4.7 Le Carnet de déductions

Les deux propositions le veulent. Il compte 11 cartes :

- les **9 techniques** du moteur, aux noms du moteur ;
- les **2 variantes** : « Deux par ligne » et « Piquants longs ».

Chaque carte montre :

- une mini-animation muette sur une grille 5×5 (une 8×8 pour la carte « Deux par ligne », une 9×9 pour
  « Piquants longs ») ;
- la phrase de l'indice ;
- un pictogramme.

Une carte **s'ouvre** la première fois qu'un indice l'emploie, ou que le joueur résout une grille où le
solveur s'en est servi. Elle reçoit le tampon **« maîtrisée »** après 3 grilles qui l'exigent, résolues sans
indice. Les indices renvoient à leur carte.

### 4.8 L'écran de collection : la Vitrine

- **Un univers par écran**, en balayage horizontal. A craignait l'encombrement sur petit écran.
- **Diorama vivant** au centre : une grille 4×4 où les pièces jouent leur animation au repos (idée de B).
- **Univers verrouillé** :
  - il apparaît en silhouette dans l'ombre ;
  - dessous, les pictogrammes de ses **deux clés**, chacune avec sa barre de progression (par exemple
    « ★ 14/20 » et « ⏭ épreuve ») ;
  - le pictogramme ⏭ est celui du bouton de l'Épreuve.
- **Tiroir** (on le tire vers le haut) : les variantes (3 + prestige), les 2 saisons, la fiche de patine.
  Les éléments verrouillés y sont en silhouette, avec leur condition en chiffres et en pictogramme.
- **Onglets** : Univers, Effets et cadres, Insignes, Carnet, Colliers.
- **Changer d'univers** : on touche le diorama. Le changement s'applique à la grille suivante.

### 4.9 Comment chaque déblocage est présenté

- **Jamais pendant une grille.** Toujours sur l'écran de fin, après les étoiles.
- **La cérémonie** :
  - la silhouette s'éclaire et la pièce saute sur l'étagère, sur un accord de 3 notes ;
  - elle dure au plus 1,5 s, et un toucher l'écourte ;
  - deux boutons suivent : « Essayer » (l'univers ou la variante devient actif) et « ✓ » (plus tard).
- **Une seule cérémonie par écran de fin.** Les autres attendent les fins de grilles suivantes.
- **Le prochain but est toujours visible** : sur l'accueil, une fine barre du Sentier montre la silhouette de
  la prochaine borne et « 14/20 ★ ».
- **Nouveauté pas encore vue** : un point sur l'icône de la Vitrine, jusqu'à ce que le joueur l'ouvre.
- **Pas de notification**, jamais de message culpabilisant.

### 4.10 Équilibre entre débutant et experte

| Moment | Débutant | Experte rapide |
|---|---|---|
| Première séance | tutoriel, chapitre F1 (≈ 20 ★), Flotte, 3 cartes du Carnet | tutoriel passé, Épreuve d'entrée réussie (Expert et Flotte), Chrono jusqu'au palier 5, premières médailles d'or |
| Première semaine | ≈ 60 ★ : Jardin et Kintsugi ; 7 défis du jour | 10 médailles d'or : Jardin ; chapitre E1 ; Chrono au palier 8 (intercepteur) |
| Premier mois | Moyen bien entamé, ≈ 120 ★ (Feu d'artifice), patine de 30 grilles dans Le Pré | chapitre E2 ou la Porte : Lucifer, les premières grilles I à XII |
| Long terme | fin de Difficile, Expert « pour voir », Lanternes par les étoiles | Lucifer XXX, Éclair d'or, tampons « maîtrisée », aubes dorées |

- Le débutant est récompensé par la **régularité** et l'**apprentissage** : étoiles, patine, Carnet.
- L'experte, par la **maîtrise** : or, paliers, Lucifer, Épreuve.
- Les **jours joués** donnent la même clé à tous : ils égalisent.

---

## 5. Défi du jour

### 5.1 Choix de la grille

**Calendrier.**

- Le jour dépend de la **date locale** de l'appareil.
- Numéro du jour : nombre de jours depuis `EPOCH` + 1. `EPOCH` est le lundi de la semaine de sortie de la
  v1, fixé dans le code.
- Jour de la semaine : `(n − 1) mod 7`, où 0 est le lundi. Semaine : `w = (n − 1) div 7`.
- On embarque **1 470 grilles** (210 semaines, environ 4 ans), générées à la compilation avec une graine
  fixe : environ 90 Ko. 1 470 est un multiple de 14 : la pente de la semaine et l'alternance du dimanche
  survivent au retour au début.
- Au-delà, on reprend la liste au début avec l'une des 8 symétries de la grille : rotations et miroirs.
  Le numéro de la symétrie est `((n − 1) div 1 470) mod 8`.

**La semaine en pente.** Les deux propositions la veulent.

| Jour | Taille | Technique la plus haute permise | Score |
|---|---|---|---|
| Lundi | 6×6 | 5 Étouffement | 10–30 |
| Mardi | 7×7 | 5 Étouffement | 25–50 |
| Mercredi | 7×7 | 6 Paire | 35–60 |
| Jeudi | 8×8 | 6 Paire | 45–90 |
| Vendredi | 9×9 | 7 Triplet | 70–120 |
| Samedi | 10×10 | 7 Triplet | 100–150 |
| Dimanche, semaine w paire | 8×8 **Deux par ligne** | 6 Paire | ≤ 60 |
| Dimanche, semaine w impaire | 9×9 **Piquants longs** | 6 Paire | ≤ 70 |

Le dimanche fait découvrir à toute la famille une variante d'Expert en version douce (idée de B). La première
fois qu'un joueur la rencontre, une leçon muette de 5 s la présente (§7). Aucune Impasse dans le défi du
jour.

**Le Rideau** (idée de B).

- La grille s'ouvre cachée par un rideau dessiné dans le style de l'univers.
- Le chrono démarre quand on touche le rideau.
- La pause referme le rideau, et passer l'appli en arrière-plan met en pause.
- Ainsi personne ne peut étudier la grille avant le départ.

Les indices restent permis ; chacun compte comme une erreur (décidé).

### 5.2 Format exact du message partagé

Je retiens le format de B, pas celui de A. La frise de A donne la **couleur de région** de chaque pièce, dans
l'ordre de pose. Sur la grille du jour, c'est la même pour tous : elle révèle par quelle région commencer.
De plus, il n'existe que 9 émojis carrés de couleur, alors qu'une grille compte jusqu'à 11 régions.

**Le message.**

```
Notoca #<n> · <N>×<N>[ ×2| 🦔][ ⏳]
⏱ <m:ss>[ 🥇|🥈|🥉] · ❌ <erreurs> · 💡 <indices>[ · 🪄]
<une case par pièce, dans l'ordre de pose, 10 par ligne au plus>
[🔥 <série>]
```

**Ligne 1.**

- `×2` : variante Deux par ligne.
- `🦔` : variante Piquants longs.
- `⏳` : défi rattrapé un autre jour.

**Ligne 2.**

- Le temps est toujours donné, même si le chrono était masqué.
- Au-delà d'une heure, il s'écrit `h:mm:ss`.
- La médaille suit la règle du §4.1.
- `❌` ne compte que les poses refusées ; `💡` compte les indices à part. Pour les étoiles, un indice compte
  quand même comme une erreur (décidé).
- `🪄` signale les croix automatiques (décidé).

**Lignes de cases.** On prend chaque pièce dans l'ordre de sa pose finale :

- 🟦 si au moins un indice a servi depuis la pièce précédente ;
- sinon 🟧 si au moins une erreur a eu lieu depuis la pièce précédente ;
- sinon 🟩.

Le nombre de cases dit donc la taille de la grille, ou le double pour Deux par ligne.

**Dernière ligne.** La série, seulement si elle vaut au moins 2 et que le défi n'est pas rattrapé.

**Ce que le message ne contient jamais** : aucune position, aucune couleur de région, aucun lien. Pas de
lien, comme pour Wordle.

**Envoi.** En un toucher, par la feuille de partage du système :

- sur le web : API Web Share, avec la copie dans le presse-papiers en repli ;
- sur Android : appel JNI à `Intent.ACTION_SEND`.

**Exemples.**

Un vendredi (jour 131), puis le dimanche suivant (jour 133, semaine 18, paire) :

```
Notoca #131 · 9×9
⏱ 2:47 🥈 · ❌ 1 · 💡 0
🟩🟩🟩🟧🟩🟩🟩🟩🟩
🔥 12
```

```
Notoca #133 · 8×8 ×2
⏱ 6:05 · ❌ 0 · 💡 2 · 🪄
🟩🟩🟦🟩🟩🟩🟩🟦🟩🟩
🟩🟩🟩🟩🟩🟩
🔥 14
```

### 5.3 Règles de série

- **Jour compté** : un jour compte si le défi de ce jour est fini avant minuit, à la date locale.
- **Série** : le nombre de jours comptés consécutifs.
- **Jours de repos** :
  - on en gagne un chaque fois que la série atteint un multiple de 7 ;
  - la réserve est de 2 au plus ;
  - au lancement, le jeu les consomme d'office pour couvrir les jours manqués.
  - Un jour couvert ne casse pas la série et ne l'augmente pas.
  - Ils se **gagnent** et ne s'achètent pas (idée de B, préférée au repos gratuit et automatique de A).
- **Jour manqué sans repos** : la série retombe à 0. La **meilleure série** reste affichée pour toujours.
- **Archive** :
  - tous les défis depuis `EPOCH` restent jouables ;
  - un défi rattrapé porte ⏳ dans le message ;
  - il ne compte ni ne casse la série ;
  - il rapporte ses étoiles une seule fois.
- **Aucune notification.**

### 5.4 Le Collier du mois

- Un collier par mois civil.
- Une perle par défi fini, à la couleur de sa médaille : or #E7B83A, argent #C0C6CF, bronze #C98A4B, sans
  médaille #F2EFE8.
- Un défi rattrapé donne une perle mate ; un jour manqué fait un nœud.
- À 20 perles, le collier entre dans la Vitrine (onglet Colliers). Il récompense le **cumul**, pas la
  perfection.

---

## 6. Mode Chrono

Je retiens l'**Échelle** de B, liée au temps cible du moteur. Le « relais » de A, une course unique avec un
capital de temps, revient plus tard sous la forme de la Course de B.

### 6.1 Paliers et temps

**Le principe.**

- 12 paliers. Chaque palier est une **manche** de 3 grilles (5 au palier 12), à enchaîner dans un temps
  total.
- Réussir la manche acquiert le palier **pour toujours** et ouvre le suivant.
- On peut rejouer tout palier acquis pour améliorer sa médaille.

**Budget de la manche** = k × Σ T des grilles de la manche, arrondi à 5 s.

**Réserves.**

- 40 grilles par palier, générées avec une technique plafonnée, un score plafonné et **sans Impasse**.
- Le Chrono mesure la fluidité, pas la découverte (idée de B).
- On tire sans remise jusqu'à épuisement de la réserve.

| Palier | Grilles | Technique max | Score max | k | Budget typique* |
|---|---|---|---|---|---|
| 1 | 3 × 5×5 | 3 Dernières cases | 12 | 1,30 | ≈ 2:25 |
| 2 | 3 × 6×6 | 4 Confinement | 20 | 1,20 | ≈ 3:10 |
| 3 | 3 × 7×7 | 4 Confinement | 30 | 1,10 | ≈ 3:50 |
| 4 | 7×7, 7×7, 8×8 | 5 Étouffement | 40 | 1,00 | ≈ 4:15 |
| 5 | 3 × 8×8 | 5 Étouffement | 50 | 0,95 | ≈ 4:50 |
| 6 | 3 × 8×8 | 6 Paire | 60 | 0,90 | ≈ 5:00 |
| 7 | 3 × 9×9 | 6 Paire | 70 | 0,85 | ≈ 5:35 |
| 8 | 3 × 9×9 | 6 Paire | 80 | 0,80 | ≈ 5:40 |
| 9 | 3 × 10×10 | 6 Paire | 90 | 0,75 | ≈ 6:10 |
| 10 | 3 × 10×10 | 7 Triplet | 110 | 0,70 | ≈ 6:30 |
| 11 | 3 × 11×11 | 7 Triplet | 130 | 0,65 | ≈ 7:10 |
| 12 | **Sprint** : 5 × 8×8 | 6 Paire | 60 | 0,55 | ≈ 5:05 |

\* Calculé pour des grilles de score égal à 0,75 fois le plafond.

La pente vient de k : on passe de 1,3 fois le temps cible à 0,55 fois. Le budget de B (3 × 11×11 en 6:00)
était sous le rythme de la 3e étoile pour presque toutes les grilles : je le remplace par cette formule.

**Médailles de la manche**, selon le temps restant à la fin :

| Médaille | Temps restant |
|---|---|
| Bronze | manche réussie |
| Argent | au moins 25 % du budget |
| Or | au moins 45 % du budget |

Exemple : au palier 11, l'or demande trois 11×11 en 78 s chacune en moyenne. C'est le plafond de l'experte.

### 6.2 Pénalités et déroulé

- **Pénalité croissante** (B) : dans une même grille, la 1re erreur coûte 5 s, la 2e 10 s, et chacune des
  suivantes 15 s. On revient à 5 s à la grille suivante.
  - Comme le jeu refuse les poses fausses, une pénalité fixe et faible rendrait la devinette rentable.
- **Aucun indice** (décidé).
- **Croix automatiques** : permises, mais les records sont **séparés** (avec et sans). L'écran montre celui du
  réglage actuel.
- **Chrono visible** : une fine barre en haut, plus les chiffres.
  - Sous 15 s restantes, le cadre pulse doucement en ambre et un pouls grave discret se fait entendre (A).
    Jamais de sirène.
- **Entre deux grilles** : 1,5 s de transition, chrono arrêté.
- **Temps écoulé** : écran sobre, avec le bouton « Rejouer » tout de suite. Rien n'est perdu.

### 6.3 Courbe

La manche dure de 2 min 30 à 7 min, assez pour une vraie course et assez peu pour recommencer.

- **Paliers 1 à 6** : ils apprennent la vitesse sur des techniques connues.
- **Paliers 7 à 11** : ils serrent le budget plus vite que la taille ne monte.
- **Palier 12** : un sprint de 5 grilles moyennes à budget très serré, pour finir sur la vitesse pure.

### 6.4 Récompenses propres au Chrono

| Palier | Récompense |
|---|---|
| 2 | Cadran « sablier » pour le chrono |
| 4 | **Le Fantôme** : une fine ligne sur la barre montre le rythme de ton record du palier (pièces posées au fil du temps). Masquable. Idée commune à A et B. |
| 5 | Hérisson à lunettes d'aviateur (Le Pré) |
| 6 | Traînée « comète » quand on glisse pour poser des croix |
| 8 | Intercepteur (Flotte) |
| 10 | Effet de victoire « Photo-finish » (arrêt sur image et flash), utilisable partout |
| 12 | Insigne « Éclair » et chrono doré |
| Or sur les 12 paliers | Insigne « Éclair d'or » |

---

## 7. Expert et Lucifer

### 7.1 Les deux variantes retenues

**Le critère.** Une variante passe si le solveur exact et le solveur à techniques du moteur la traitent sans
nouvelle technique. Deux candidates passent : « Deux par ligne », déjà générée et résolue, et une variante qui
ne change que le **masque d'exclusion**.

**Le choix de la seconde.** Les deux propositions avancent l'anti-cavalier et le tore : signal fort.

- Je prends l'**anti-cavalier**, sous le nom de **Piquants longs**, que lui donne B.
- Il ne dessine rien sur la grille.
- Son personnage l'explique : le porc-épic, grand cousin du hérisson.
- Le tore demande des « fantômes » de bord (coût M) et se lit mal en 11×11 : il vient plus tard.

**Variante 1 : Deux par ligne.**

- **Règle.** Exactement **2 pièces** par ligne, par colonne et par région. Deux pièces ne se touchent jamais,
  ni par un côté ni par un coin.
- **Tailles.**
  - 10×10 en Expert : GMPuzzles juge le 8×8 trivial en 2★ et préfère le 10×10.
  - 8×8 seulement pour la leçon et le dimanche.
  - Le générateur actuel va de 8×8 à 10×10 ; le 11×11 viendra plus tard, avec un générateur étendu.
- **Affichage.**
  - Un badge « ×2 » gravé sur le cadre de la grille.
  - En réglage (coupé par défaut) : deux petits points au bout de chaque ligne et de chaque colonne, qui
    s'éteignent à mesure qu'on pose.
- **Solveurs.**
  - Solveur exact : les comptes passent à k = 2 (déjà prévu).
  - Solveur humain : les 9 techniques, déjà appliquées à k = 2.
  - Les phrases d'indice prennent le nombre en paramètre (« … a ses 2 pièces »).

**Variante 2 : Piquants longs.**

- **Règle.** Une pièce par ligne, par colonne et par région. En plus des 8 voisines, deux pièces ne peuvent
  pas être à un **saut de cavalier** l'une de l'autre : (±1, ±2) ou (±2, ±1).
- **Tailles.** De **9×9 à 11×11 seulement**. Comptage recompté : aucun placement valide en 5×5 et 6×6, 2 en
  7×7, 20 en 8×8, 158 en 9×9. Les tailles 7×7 et 8×8 proposées par A sont donc exclues.
- **Affichage.**
  - Dans Le Pré, la pièce devient le porc-épic.
  - Une icône de cavalier piquant est gravée sur le cadre.
  - À chaque pose, les 8 cases du cavalier s'allument pendant 1 s en pointillé (sauf en Lucifer).
  - Une erreur de cavalier tend le fil rouge en « L » entre les deux pièces.
- **Solveurs.**
  - Le masque d'exclusion de chaque case est précalculé sur 128 bits : les 8 voisines plus jusqu'à 8 cases
    de cavalier.
  - Toutes les techniques, dans les deux solveurs, lisent ce qu'exclut une pièce par **une seule fonction de
    masque**. C'est elle qui change, et elle seule. Voisines, Étouffement et Impasse en dépendent ; leur
    logique ne change pas.
  - Une seule phrase d'indice nouvelle, pour Voisines, dans les 6 langues.

**Pas de cumul des deux variantes en v1.** Il faudra d'abord vérifier au générateur que le cumul donne
assez de grilles.

**Leçon muette des variantes.** Elle ouvre la première grille de leur chapitre et passe à la première
rencontre du dimanche. Elle dure 5 s.

- **Deux par ligne** : une ligne s'allume ; deux pièces s'y posent, puis une troisième est refusée.
- **Piquants longs** : un porc-épic est posé ; ses 16 cases interdites s'allument ; une pièce posée à un saut
  de cavalier est refusée et le fil rouge en « L » apparaît.

### 7.2 Structure d'Expert

Expert compte 50 grilles, en 5 chapitres de 10, sur le modèle du §8.

| Chapitre | Contenu | Tailles | Exigences |
|---|---|---|---|
| E1 | Une pièce, grandes grilles | 10×10, 11×11 | Triplet exigé, Quadruplet possible, au plus 1 Impasse |
| E2 | **Deux par ligne** | grille 1 en 8×8 (leçon), puis 10×10 | grilles très guidées au début |
| E3 | Une pièce | 11×11 | 1 Impasse exigée |
| E4 | **Piquants longs** | de 9×9 à 11×11 | de Paire à Triplet |
| E5 | Mélange : une pièce 11×11 à 2 Impasses ; Deux par ligne 10×10 ; Piquants longs 11×11 | 10×10, 11×11 | antichambre de Lucifer |

### 7.3 Lucifer

**Les 30 grilles.**

- Les **grilles I à XII** sont les « Douze ». Elles sont choisies dans un grand lot généré, d'après les
  mesures du solveur, puis éprouvées par la joueuse experte.
  - 4 grilles à une pièce en 11×11, avec au moins 2 Impasses.
  - 4 grilles Deux par ligne en 10×10, avec au moins 1 Impasse.
  - 4 grilles Piquants longs en 11×11, avec au moins 2 Impasses.
- Les **grilles XIII à XXX** alternent les trois types. Les Impasses exigées passent de 2 à 5.
- **Filtre** : on rejette les grilles dont le nombre total de pas dépasse le 80e centile de leur lot. Elles
  seraient dures par lassitude, non par profondeur.
- Après la XXX, une **réserve libre** générée reste ouverte pour toujours.

**Les noms.** Chiffres romains, plus un **sceau** procédural tiré de la solution : les pièces, rangées par
ligne et reliées sur un cercle. Rien à traduire, et le récit tient : « Tu as fait le VII ? ».

**Règles (décidées).** Trois erreurs font perdre la grille. Aucun indice, pas de croix automatiques. Le
**Brouillon** (§9) est permis.

**Mise en scène : l'étoile du matin.** C'est l'idée de B, préférée aux « Trois Sceaux » de A. *Lucifer*
signifie « porteur de lumière » en latin : on joue sur ce sens, pas sur le diable.

- **Avant la grille** : la nuit tombe en 0,8 s.
  - Tout ce qui n'est pas la grille passe sous un voile #0B1030 à 75 %.
  - La grille garde les couleurs de son univers à 100 % : le contraste ne baisse jamais.
- **Les vies** : trois petites flammes vectorielles (#FFC86B) au-dessus de la grille.
  - À chaque erreur, une flamme rétrécit et s'éteint, avec un « pff » de bruit filtré (150 ms) et un léger
    craquement.
  - À la dernière flamme, le cadre de l'écran respire lentement, d'un halo braise.
- **Pendant la partie** : chaque pièce juste allume une étoile dans le ciel autour.
  - Pas d'ambiance sonore ; seuls les sons de pose.
- **Victoire : l'aube.**
  - Le voile passe de #0B1030 à #F6B98A, puis à la couleur de l'univers, en 2,5 s.
  - L'étoile du matin, à 4 branches et blanche, se lève.
  - Puis s'ouvre la page du **Livre des aurores** : sceau, date en chiffres, nombre de tentatives, temps.
  - **Aube dorée** si la grille est gagnée au premier essai.
- **Défaite.**
  - Les flammes éteintes, la grille s'estompe.
  - Deux boutons : « Rejouer » (tout de suite, même grille, sans attente) et « Livre ».
  - Le Livre compte la tentative. **Aucune déduction n'est montrée** : la grille suivante est la même.

---

## 8. Courbe de la campagne et tutoriel

### 8.1 Ajustements à la courbe existante

La courbe du moteur garde l'essentiel : des tailles qui se chevauchent, et un score qui monte en dents de
scie. Elle évite déjà le « trou » entre Facile et Moyen dont se plaignent les joueurs de *Star Battle Go* :

- Moyen commence au score 20, sous la fin de Facile (50) ;
- Difficile commence à 45, sous la fin de Moyen (90).

J'en fais une règle : **la première grille d'une difficulté a un score d'au plus 60 % de la dernière grille
de la difficulté précédente**. Expert commence donc à 84 au plus.

**Les ajustements.**

1. **Chapitres de 10 grilles** à la place du pic tous les 5 niveaux. Les deux propositions le veulent. Dans
   chaque chapitre :

   | N° | Rôle |
   |---|---|
   | 1 | **Leçon** : la technique nouvelle, seule, sur une grille plus petite |
   | 2–3 | Pratique |
   | 4 | **Respiration** : une grille facile |
   | 5 | Petit pic |
   | 6–7 | Montée : la technique mêlée aux anciennes |
   | 8 | **Pic** du chapitre |
   | 9 | Respiration |
   | 10 | **Carte postale** : la grille au meilleur score de symétrie des régions parmi les candidates, univers mis en valeur |

   La position du pic peut varier de 7 à 9.

2. **Une technique nouvelle par chapitre au plus**, dans l'ordre du moteur :

| Chapitre | Taille | Technique introduite | Score |
|---|---|---|---|
| F1 | 5×5 | 1 Voisines, 2 Complète, 3 Dernières cases | 5–12 |
| F2 | 5×5, 6×6 | 4 Confinement | 10–22 |
| F3 | 6×6 | (Confinement consolidé) | 15–30 |
| F4 | 6×6, 7×7 | 5 Étouffement | 22–40 |
| F5 | 7×7 | (mélange) | 30–50 |
| M1 | 7×7 | (révision de l'Étouffement) | 20–40 |
| M2 | 7×7, 8×8 | 6 Paire | 30–55 |
| M3 | 8×8 | (Paire consolidée) | 40–65 |
| M4 | 8×8, 9×9 | (mélange) | 50–80 |
| M5 | 9×9 | (mélange) | 60–90 |
| D1 | 8×8 | 7 Triplet | 45–75 |
| D2 | 9×9 | (Triplet consolidé) | 60–95 |
| D3 | 9×9, 10×10 | (mélange) | 75–110 |
| D4 | 10×10 | 8 Quadruplet, rare | 90–125 |
| D5 | 10×10 | (mélange), sans Impasse | 100–140 |

3. **La grille-leçon** (n° 1) est choisie pour que la technique nouvelle y soit exigée au moins deux fois,
   et qu'aucune autre technique avancée n'y paraisse.

4. **La réserve libre.** Après la 50e grille de chaque difficulté, une réserve générée sans fin, au profil du
   dernier chapitre. Elle ne donne pas d'étoiles, mais nourrit la patine et les insignes.

5. **Le temps cible** reste la formule du moteur. Le jeu enregistre les temps en local. Un réglage de
   développeur, caché, applique un facteur par difficulté après deux semaines de tests en famille.

6. **L'indice en trois temps**, idée commune, précisée par B :
   - 1er appui : il surligne la zone et affiche le pictogramme de la technique ;
   - 2e appui : il ajoute la phrase ;
   - 3e appui : il montre les croix qui en découlent.

   Il est calculé sur l'état du joueur, croix comprises. Si une croix cache une pièce de la solution,
   l'indice commence par la retirer (le moteur sait déjà le faire). L'indice entier ne compte qu'une erreur.

### 8.2 Tutoriel sans texte, écran par écran

Il se joue dans l'univers Le Pré.

- Une **main fantôme** montre chaque geste une fois, puis le joueur le refait.
- Un bouton « ⏭ » est visible dès la première seconde, en haut à droite : les joueurs aguerris passent.
- Pas d'erreur comptée.
- Le tutoriel se rejoue depuis les réglages.
- Toutes les grilles font 5×5 ou 6×6 : le moteur commence au 5×5.

1. **Toucher deux fois.** Une 5×5 : quatre hérissons posés, toutes les autres cases barrées sauf une, qui
   pulse.
   - La main touche une fois (une croix apparaît), puis une seconde fois (un hérisson apparaît), puis tout
     revient en arrière.
   - Le joueur refait les deux touchers.
   - Réussite : un accord de trois notes.
2. **Une par ligne, et glisser.** Une 5×5 avec deux hérissons, en lignes 2 et 4.
   - La main essaie un second hérisson en ligne 2 : il est refusé, tremble, et un fil rouge le relie au
     premier ; la ligne s'éclaire.
   - Puis la main glisse le long de la ligne 2 : des croix se posent.
   - Le joueur doit barrer la ligne 4 en glissant. Réussite : les 4 cases vides de la ligne 4 sont barrées.
3. **Une par colonne.** Même chose avec une colonne, en glissant verticalement.
4. **Une par région.** Une 5×5 : quatre hérissons posés. La seule région sans hérisson clignote doucement.
   - Elle a 3 cases libres ; deux sont sur une ligne ou une colonne déjà occupée.
   - Une pose fausse est refusée, avec un fil rouge vers le hérisson en conflit.
   - Réussite : le hérisson est posé sur la bonne case.
5. **Ne se touchent pas.** Une 5×5 : trois hérissons posés. Il reste deux lignes et deux colonnes libres,
   donc deux façons de finir ; dans l'une, un hérisson en toucherait un autre par le coin.
   - La main essaie la mauvaise façon : les deux hérissons se hérissent et sursautent, le fil rouge les relie,
     puis tout revient en arrière.
   - Le joueur pose les deux derniers hérissons.
6. **Dernière place.** Une 5×5 vide, résoluble par les techniques 1 à 3 seulement (score d'au plus 6).
   - Après 30 s sans geste, la région qui a le moins de cases libres pulse.
7. **Les croix servent à penser.** Une 6×6 qui exige un Confinement.
   - Après 30 s sans geste, la région concernée pulse.
   - Après 60 s, la ligne qu'elle confine s'éclaire.
   - Réussite : la victoire complète du Pré. On arrive sur l'accueil, où la première grille de Facile pulse.

Les grilles du tutoriel sont générées comme les autres, avec un plafond de technique par écran, puis figées.

---

## 9. Finitions

Les dix plus importantes, dans l'ordre :

1. **Lisibilité de la grille.**
   - Frontières épaisses et sombres (0,055c), quadrillage fin et clair.
   - 11 couleurs validées par test, et 11 motifs en trois intensités.
   - Pièces toujours cernées du trait.
   - Ce sont deux plaintes directes : lignes et bords trop semblables, joueur daltonien parti chez une appli
     à motifs.
2. **Aucune entrée bloquée.**
   - Aucune animation ne retarde un toucher.
   - Le glisser prend son mode de la première case touchée : croix sur une case vide, effacement sur une
     croix. Il ne pose jamais de pièce (existant).
   - Annuler et Refaire sont gros, en bas, **loin** de la grille, avec une option gaucher.
   - Le « Mode vitesse » ramène toutes les transitions à 50 ms (A).
3. **L'erreur qui explique.** Idée commune.
   - Si la pose viole une règle visible, la pièce tremble et un fil rouge la relie à la pièce, la ligne, la
     colonne ou la région en conflit.
   - Si la pose respecte les règles mais n'est pas la solution, elle tremble avec un petit « ? ». En Facile,
     l'indice se propose alors de lui-même.
4. **Sauvegarde blindée.**
   - Écriture atomique après chaque geste (fichier temporaire, puis renommage), avec un numéro de version
     du format.
   - Le stockage du navigateur sur le web, un fichier de l'appli sur Android.
   - Un **code de secours** (texte compressé) exporte toute la progression.
   - La perte de progression est la plainte la plus fréquente des avis.
5. **L'indice en trois temps**, qui répare d'abord les croix fausses (§8.1).
6. **Le son comme information.**
   - macroquad ne change pas la hauteur d'un son (vérifié). On pré-synthétise donc au chargement une
     **banque de notes** : 15 notes pentatoniques (3 octaves) par timbre, en WAV en mémoire, passées à
     `load_sound_from_bytes`.
   - Chaque **ligne** a sa note : poser une pièce la joue, et à la victoire la grille joue sa **mélodie**,
     colonne par colonne. La famille entend le même air du jour.
   - Glisser pour barrer joue des tics qui **montent** d'un cran par case, sur 7 crans au plus.
   - Trois volumes séparés : effets, mélodie, ambiance.
7. **La pose qui rebondit.**
   - Écrasement-étirement de 110 à 120 ms, plus une bouffée de particules de l'univers.
   - Un reflet parcourt une région quand elle reçoit sa pièce (aussi les lignes et colonnes jusqu'en 9×9).
   - Si les croix automatiques sont coupées, les cases exclues se voilent 0,5 s, sans être marquées. Pas en
     Lucifer.
8. **La loupe sur 10×10 et 11×11.** Idée commune.
   - Un toucher bref agit tout de suite.
   - Un appui de plus de 150 ms fait apparaître une loupe au-dessus du doigt : relâcher agit, glisser hors de
     la case annule.
   - Le **Brouillon** est un bouton à bascule à côté d'Annuler, pas un appui long : B donnait l'appui long à
     la fois à la loupe et au pion fantôme.
     - Activé, chaque toucher pose un pion fantôme : à 50 %, **jamais vérifié**, qui montre son halo.
     - Le désactiver efface les pions.
     - Il est permis partout, Lucifer compris.
9. **Une victoire sobre.**
   - L'animation de l'univers dure au plus 1,5 s, puis les étoiles s'affichent une à une, chacune avec son
     son.
   - Deux gros boutons : « Suivante » et « Rejouer ». Un toucher saute tout.
   - Le **rejeu accéléré** (3 s) est en option (idée commune).
10. **Zéro fuite.** Une liste de vérification avant chaque version :
    - pas de barre de progression par région ;
    - pas de couleur qui change selon les régions trouvées ;
    - le message partagé sans couleur ni position ;
    - le Brouillon jamais vérifié ;
    - les croix automatiques jamais déclenchées par un pion fantôme ;
    - pas d'animation qui « attend » une case.

    Avec cela, un réglage « Animations réduites », qui suit la préférence du système sur le web.

---

## 10. Découpage

### v0.1 : pour le propriétaire seul

**D'abord, un essai technique** : un WAV en mémoire lu par `load_sound_from_bytes`, sur Android et en
WebAssembly. Toute la banque de notes en dépend.

**Contenu.**

- Campagne **Facile, Moyen, Difficile** : 150 grilles réorganisées en chapitres de 10, avec la règle des
  60 % (§8.1).
- Univers **Le Pré** seul, complet : couleurs, motifs, sons, refus, victoire. Ses variantes et saisons
  attendent la v1.
- **Tutoriel muet** en 7 écrans.
- Étoiles, temps cible, médailles, records, chrono masquable, croix automatiques en réglage.
- Indice en trois temps, erreur qui explique.
- Finitions 1, 2, 3, 5, 6, 7, 8 (sans le Brouillon) et 9 (sans le rejeu).
- Sauvegarde atomique, sans code de secours.
- **Six langues** : interface minimale en pictogrammes, plus 9 phrases d'indice et une poignée de libellés.

### v1 : pour la famille

**D'abord, un essai au générateur.** Vérifier qu'il produit assez de grilles uniques aux profils demandés,
non testés à ce jour :

- Piquants longs en 9×9 plafonné à Paire (dimanche) et en 9×9 à 11×11 (chapitre E4) ;
- Lucifer en 11×11 avec au moins 2 Impasses ;
- Deux par ligne en 10×10 avec au moins 1 Impasse.

Si un profil donne trop peu de grilles, on relâche son plafond de score avant de toucher aux règles.

**Contenu.**

- **Expert** : 50 grilles, 5 chapitres, avec Deux par ligne et Piquants longs. L'**Épreuve d'entrée**.
- **Lucifer** : 30 grilles et la réserve libre, l'étoile du matin, le Livre des aurores, la Porte.
- **Le Brouillon.**
- **Défi du jour** : la semaine en pente, le Rideau, le message partagé, la série et ses repos, l'archive, le
  Collier.
- **Chrono** : l'Échelle de 12 paliers, ses récompenses, le Fantôme.
- **Quatre univers** : Le Pré et **Atelier** au départ, **Flotte** et **Jardin** à débloquer.
- **Cosmétiques** :
  - le Sentier (Faïence et Lanternes s'y ajouteront à leur sortie) ;
  - la patine, la Vitrine, le Carnet, les 12 insignes ;
  - les effets Kintsugi, Feu d'artifice, Constellation, Étincelles, Pluie d'étoiles, Photo-finish et Aube ;
  - les cadres Bois, Laiton, Néon et Ardoise.
- **Finitions** : le code de secours, le Mode vitesse, le rejeu accéléré, la liste « zéro fuite ».
- **La réserve libre** de chaque difficulté.

### Plus tard

- Univers **Faïence** et **Lanternes** : ils reprennent leurs bornes du Sentier.
- Variantes **Monde rond** (le tore, proposé par les deux), **Phares** (B) et **Miroir** (B).
- **Deux par ligne en 11×11**, une fois le générateur étendu. Le cumul des variantes en Lucifer, s'il est
  vérifié.
- Chrono « **Course** », sans fin (B, et le relais de A).
- **Code de grille** pour défier un proche sur une grille de campagne (proposé par les deux) ; plus tard, lien
  profond vers la version web.
- **Tableau familial** par collage des messages : la lecture du presse-papiers est à vérifier sur Android.
- **Carte de profil** partageable.
- **Courtepointe** des grilles résolues.
- **Ambiance générative.**
- **Vibrations** (JNI et API web).
- **Moments rares** : environ 1 victoire sur 40 déclenche un petit événement de l'univers.
- **Mesure des goulots** pour affiner Lucifer et le Chrono.

---

## 11. Idées rejetées

| Idée | Origine | Raison |
|---|---|---|
| Éclats d'Atelier (jetons à dépenser) | A | Une monnaie crée des comptes et l'air d'un jeu à achats. Le Sentier fait le même travail sans dépense. |
| Mix & match des couches d'univers | A | Il casse les paires couleur/pièce validées et fait exploser les tests de lisibilité. |
| Frise des couleurs de régions dans le message | A | Elle révèle par quelle région attaquer la grille du jour, et 9 émojis de couleur ne couvrent pas 11 régions. |
| Titres en mots (« Dompteur de Piquants »…) | A | Six traductions pour un titre qui vieillit. Remplacés par des insignes sans mots. |
| Univers Serre aux Cactus | A | Doublon des piquants du hérisson. |
| Univers Archipel des Phares | A | Doublon de la lumière de Lanternes. Le faisceau animé distrait pendant la réflexion. |
| Univers Forge d'Obsidienne (prestige de Lucifer) | A | Lucifer a sa mise en scène et l'effet « Aube ». Un sixième univers suffit. |
| Univers Lanterne & Lucioles | A | Fondu dans Lanternes de B ; la luciole devient une variante. |
| Univers Abysses | B | Doublon des fonds sombres de Flotte et de Lanternes. Le Chrono a ses propres récompenses. |
| Univers Boîte à musique | B | Son idée, la mélodie de la solution, est reprise pour tous les univers. Le décor en partition se lit mal. |
| Diagonales sacrées (une pièce sur chacune des 2 grandes diagonales) | A | Seulement deux unités de plus : déductions marginales, filigrane encombrant. |
| Diagonales « vraies dames » (au plus une par diagonale) | B | Demande des unités « au plus une » et de nouvelles techniques dans le solveur, et rapproche le jeu du nom *Queens*. |
| Récifs, cases scellées | A | Ce sont des croix posées d'avance : rien de neuf à déduire, et on les confond avec les croix. |
| Haies | B | Elles autorisent le contact et contredisent l'histoire des piquants. Une haie peut n'être que décorative. |
| Girouettes | B | Une flèche par case encombre ; avec trop d'indices, la grille devient triviale. Phares et Miroir passent avant. |
| Soleils et lunes | B (déjà écarté) | Deux solutions disjointes d'une même grille : de la comptabilité doublée, sans raisonnement neuf. |
| « Voir le nœud » après une défaite en Lucifer | A | La tentative suivante porte sur la même grille : c'est un indice, contraire à « aucun indice en Lucifer ». |
| Relais à capital de temps comme forme principale du Chrono | A | Remplacé par l'Échelle, où chaque palier est une manche nette. L'idée revient plus tard sous la forme de la Course. |
| Jour de grâce automatique chaque semaine | A | Remplacé par des repos gagnés tous les 7 jours, deux en réserve au plus : même souplesse, et ils récompensent la régularité. |
| Dimanche « grille d'artiste » symétrique | A | Le dimanche sert aux variantes. La belle grille symétrique devient la 10e de chaque chapitre. |
| Pion fantôme à l'appui long | B | En conflit avec la loupe sur le même geste. Remplacé par le bouton Brouillon. |
| Noms en mots pour les Douze de Lucifer (« la Herse »…) | B | Six traductions. Chiffres romains et sceau procédural à la place. |
| Palettes tirées d'Okabe-Ito ou de Paul Tol | A | Okabe-Ito s'arrête à 8 couleurs, les palettes claires de Tol à 9 ; seule sa palette sombre en a 11, trop sombre sous des croix sombres. Remplacées par 11 couleurs calculées et testées (§3). |
| Noms Orla, Aparta, Separo, Noli, Una | B, A | Collisions ou ressemblances trouvées à la vérification (§2). |
