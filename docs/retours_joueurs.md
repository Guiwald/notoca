# Retours de joueurs, à étudier

Des retours de joueurs, transmis par le propriétaire. Ce sont des pistes à étudier et à travailler. Ils ne
changent pas le plan des versions à eux seuls. Aucun prénom : le dépôt est public.

## 1. Une débutante (29/11/2026, avant la v1.0.0)

Testé sans explication, ou presque. Le tutoriel ne disait pas vraiment quoi faire. Les croix automatiques,
montrées ensuite, sont un « mode triche ».

Ce qui a suivi, en v1.0.0 :

- le tutoriel refait : neuf écrans, une règle par écran, une phrase par écran (`docs/plan_v1.md`, v1.0.0) ;
- les scores avec croix automatiques à part (🪄).

## 2. Une joueuse habituée du genre (30/11/2026, après cinq minutes de jeu, en v1.2)

Ses retours, résumés :

- **Le tutoriel** : pas clair. Si elle n'avait pas déjà su jouer, elle dit qu'elle n'aurait pas compris.
  Pour elle, on n'a pas besoin de tant détailler l'apprentissage.
- **Les cases** : pas assez séparées. Une région d'une même couleur fait un tas, on ne voit pas la
  différence entre ses cases. Il faudrait que le trait entre les cases soit plus marqué.
- **Les univers** : elle a joué au Pré (les hérissons), puis elle est arrivée à la Flotte (les fusées). Elle
  a préféré la Flotte, qu'elle a trouvée plus jolie.

### À étudier

1. **La tension sur le tutoriel.** Il a été allongé à neuf écrans après le test de la débutante. Cette
   joueuse connaît déjà le genre, et elle le trouve à la fois trop détaillé et pas clair. **Le « pas clair »
   est le signal le plus fort.** À chercher :
   - ce qui n'est pas clair, écran par écran ;
   - une version plus courte pour qui connaît le genre (passer, ou condenser) ;
   - garder ce qui a aidé la débutante.
2. **Le trait entre les cases d'une même région.** C'est le chantier que le propriétaire cite lui-même en
   exemple. Dans le genre, l'usage est un trait fin entre les cases et un trait épais entre les régions. À
   regarder :
   - le dessin de la grille (`draw_board` dans `src/play.rs`) ;
   - le contraste sur chaque univers et chaque saison ;
   - les motifs des régions (le réglage des repères) ;
   - les daltoniens ;
   - les grandes grilles (14×14) sur un petit téléphone.
3. **La Flotte préférée au Pré.** C'est un indice sur l'attrait des univers. Le Pré est l'univers de départ ;
   la Flotte s'ouvre à 20 étoiles.

### Trois minutes de plus

- **Les vies** : elle préfère jouer avec des vies. Sans vies, dit-elle, elle clique n'importe où et n'est pas
  motivée à réussir.

À étudier :

- « Erreurs comptées, sans vies » est une décision du propriétaire, prise au départ (le brief). C'est à lui
  de la rouvrir ou non.
- Ce qu'elle décrit vient sans doute du refus expliqué : une pièce fausse est refusée, coûte une erreur,
  mais renseigne. Deviner ne coûte donc presque rien, et seule la 2e étoile y perd.
- Les vies sont une réponse parmi d'autres :
  - des vies en option dans les réglages ;
  - un mode à part (Lucifer a déjà trois flammes) ;
  - des erreurs plus visibles ;
  - une récompense plus forte pour une grille sans faute.
- **Décidé le 30/11/2026** (le propriétaire rouvre la décision) : un réglage « Vies », éteint au départ, avec
  trois cœurs par grille et des ampoules gagnées qui paient les indices. Voir `docs/idees/vies.md`.
  **Publié en v1.3.0** (01/12/2026).

## 3. Le propriétaire (30/11/2026)

- **Recommencer une grille** : « Quand je commence une grille, il faut qu'on puisse l'annuler (recommencer
  du début) car si on s'est trompé quelque part, même si on revient au menu, quand on revient la partie est
  déjà en cours avec l'erreur. » « Recommencer » existait déjà, dans la pause, mais il ne l'a pas trouvé :
  c'est un problème de découverte.
  - **Publié en v1.3.0** (01/12/2026) : une grille déjà entamée s'ouvre sur la pause, avec « Reprendre »,
    « Recommencer » et « Quitter » (`restore` dans `src/play.rs`).
  - Au défi du jour, « Recommencer » vide la grille mais garde les erreurs et les indices déjà comptés : le
    message partagé ne ment pas.
- **Le record dans la liste des niveaux** : « ça serait peut-être bien de montrer le highscore. »
  - **Publié en v1.3.0** : une grille finie montre son meilleur temps à la main (une petite horloge et le
    temps), à la place de sa taille.
- **La Vitrine** : « On peut acheter des choses ? Mais on n'a aucune indication. Ni dans univers, à quoi
  correspondent les hérissons /30, ou /80 ? À quoi correspond l'horloge ? » Rien ne s'achète, mais l'écran
  le laissait croire, et les pictogrammes n'étaient pas expliqués (le hérisson : la patine ; l'horloge : le
  palier du Chrono ; l'étoile : le Sentier).
  - **Publié en v1.3.0** :
    - sous le titre de la Vitrine, « Tout se gagne en jouant. Rien ne s'achète. » ;
    - toucher un objet verrouillé dit en mots comment il se gagne (« Gagne 30 grilles dans cet univers »,
      « Atteins le palier 6 du Chrono », « 40 étoiles sur le Sentier », sinon « Se gagne en jouant »).
- **L'Atelier présenté comme nouveau** (v1.2, à la fin du défi n° 1 joué dans l'Atelier) : « Je l'avais déjà
  l'atelier, et ça me met ça. L'atelier y était par défaut en fait, quand on ouvre le jeu. Ça serait bien
  effectivement de le mettre comme quelque chose qu'on gagne. »
  - **Publié en v1.3.0** : l'Atelier se gagne à 10 étoiles sur le Sentier, avant la Flotte (20). Aucun
    seuil annoncé ne bouge. Qui l'avait déjà (toute sauvegarde d'avant la v1.3) le garde, sans cérémonie :
    `SaveData.geo_earned`, test `old_saves_keep_the_atelier`. Un nouveau joueur le reçoit avec sa cérémonie,
    « Nouvel univers · Atelier ».

## 4. Une joueuse rapide (30/11/2026, en v1.2.0 sur Android)

Ses retours, par messages au propriétaire, après ses premières parties. Vérifiés dans le code du tag `v1.2.0`.

1. **Recommencer au bout de trois erreurs** : « au bout de 3 erreurs par exemple on doit recommencer le
   niveau ».
   - Existe en Lucifer (trois flammes).
   - **Publié en v1.3.0** (01/12/2026) : le réglage « Vies », éteint au départ. Trois cœurs par grille ; au troisième, la
     grille est perdue et se rejoue (« Réessayer »).
2. **Croix et pièces pas assez visibles** : « les croix et diamants pas assez visibles ». Les « diamants »
   sont « les gemmes », et la gemme, c'est le hérisson (« La gemme c'est le hérisson ? » « Oue ») : elle joue
   au Pré.
   - C'est le deuxième retour sur la lisibilité de la grille, après « les cases pas assez séparées » (§2).
   - Dans le code (`PRE`, `src/univers.rs` et `src/palette.rs`) : au Pré, la croix est faite de deux
     brindilles fines (6,5 % de la case), brun foncé `382C23` à 75 % d'opacité, sur des régions de couleur
     moyenne (ocre, mousse, terre cuite, sapin…). Le hérisson n'est pas reconnu comme tel.
3. **Sauter des niveaux** : elle a vu qu'on peut jouer jusqu'à deux grilles après la première non finie, et
   que la suite attend qu'elles soient faites (`level_open`, `src/save.rs`). Elle n'en demande pas plus :
   sauter un niveau, « je pense pas ». Rien à faire.
4. **Effacer une croix posée sans le vouloir** : « si on met une croix sans faire exprès on peut pas
   l'enlever ». Le propriétaire : « c'est vrai je m'étais fait la remarque ».
   - **Existe, mais caché** : glisser le doigt depuis la croix vers une case voisine vide l'efface
     (`Board::paint`, `erase` ; le glissé efface aussi les croix des cases qu'il traverse). « Annuler »
     défait le dernier geste.
   - Le jeu ne le dit que dans l'indice d'une croix mal placée. La phrase prévue pour les premières grilles
     (« Glisse le doigt pour poser des croix, ou pour les effacer », `TutoDrag`) n'est jamais affichée :
     `draw_tuto` dépend du champ `tuto`, toujours faux (en v1.2.0 comme dans `main`).
   - Le piège : toucher la croix une deuxième fois tente une pièce. Sur une case hors de la solution, c'est
     une erreur (en v1.3 avec les Vies, un cœur perdu), et la case reste marquée fausse : ni toucher ni
     glisser ne l'efface.
   - **Transmis à `notoca-v1`** (remarque du propriétaire) : rendre l'effacement facile à trouver.
   - **Publié en v1.3.0** (01/12/2026) : un appui long sur une croix l'efface, au bout de 0,5 s (son de
     gomme). Sur les grandes grilles, la loupe s'ouvre d'abord, et l'effacement attend 0,9 s. Pas au
     tutoriel, pas en Brouillon, pas sur une case marquée fausse. La première fois qu'un toucher sur une croix
     tente une pièce refusée, le jeu dit une fois : « Un appui long sur une croix l'efface. » (pas quand ce
     refus fait perdre la grille). Le glissé et « Annuler » marchent toujours. Vérifié dans le code du tag
     `v1.3.0` (`src/play.rs`).
5. **Plus difficile, moins répétitif** : « il faudrait juste un peu augmenter la difficulté, la ça reste un
   peu répétitif », et « mettre de temps en temps des niveaux plus durs avec moins de vie ou autre ». Puis :
   « le niveau monte un peu quand même ».
   - Existe :
     - dans chaque chapitre de dix grilles, la 8e est un pic, la 4e et la 9e des respirations (`spec`,
       `src/campaign.rs`) ;
     - Expert (jusqu'à 11×11, deux variantes de règles) s'ouvre après 30 grilles Difficiles, ou tout de
       suite par l'Épreuve : le petit bouton rond sur le cadenas d'Expert ;
     - Lucifer et ses trois flammes, qui s'ouvre après 20 grilles Expert, ou par la Porte (le bouton rond
       sur le cadenas de Lucifer) ;
     - le Chrono, ouvert dès le début (bouton de l'accueil).
   - Elle jouait en Facile : « j'avais pas vu j'étais resté du côté facile en fait ». Cela explique sans
     doute le « répétitif ».
6. **Une monnaie pour choisir ses habillages** : « ça serait peut être bien un système d'argent pour
   débloquer les skin plutôt que de les débloquer sans choisir non? »
   - Le verdict a écarté la monnaie (§11, « Éclats d'Atelier ») : elle crée des comptes et l'air d'un jeu à
     achats. La v1.3 écrit « Rien ne s'achète ».
   - Le besoin derrière : **choisir** ce qu'on débloque. On lui demande ce qu'elle voudrait débloquer en
     premier.
7. **Des grilles plus ou moins grandes** : « faire des grilles plus ou moins grandes si possible? » Le
   propriétaire : « Les grilles grandissent non? »
   - Existe : la taille monte avec la difficulté. Facile va de 5×5 à 7×7, Moyen de 7×7 à 9×9, Difficile de
     8×8 à 10×10, Expert jusqu'à 11×11.
   - Elle était restée en Facile (5×5 à 7×7) : « Je sais pas, je vais regarder les autres niveaux ».
8. **Les gestes** : « Juste je pense que les boutons pour annuler servent à rien, il faudrait juste faire en
   sorte que pour mettre la gemme il faut double click, et sinon juste taper une fois pour mettre une croix
   et l'enlever non? »
   - Aujourd'hui, toucher une case y met une croix, la toucher encore tente une pièce (le geste du brief).
     Sa proposition change ce geste de base.
   - La v1.3 a choisi l'appui long pour effacer une croix (point 4).
   - **Devenue une demande du propriétaire le 06/12/2026** : le même geste, voir §5.
   - **Publié en v1.4.0** (11/12/2026) : un toucher met ou enlève une croix, deux touchers rapides (0,5 s)
     posent la pièce. L'appui long et le glissé effacent toujours.
9. **La Porte** (elle l'a essayée pour aller tout de suite à Lucifer) : « elle est super dure donc c'est
   bien, mais le problème c'est que c'est répétitif, et je suis même pas sûre qu'il soit possible sans déjà
   connaître des réponses, ou en tout cas visuellement j'ai du mal à voir où j'ai mis une croix ou pas ».
   - Dans le code : une grille Expert 11×11, sans erreur, sans indice et sans croix automatiques. Une erreur,
     et l'essai est raté ; le suivant prend une autre des cinq grilles (`gate_tries`, `assets/porte.json`). Le
     « répétitif » vient peut-être de là : tout recommencer à chaque erreur.
   - Ses grilles demandent une ou deux Impasses (`docs/plan_v1.md`) : supposer une pièce et voir que cela
     mène à une impossibilité. Tester la pièce pour de vrai est une erreur, donc un essai raté.
   - **Existe, mais caché** : le Brouillon (bouton sous la grille) pose des pions d'essai, jamais vérifiés.
     On peut tester une hypothèse sans risque. Aucun texte ne l'explique.
   - Le piège du point 4 joue ici aussi : toucher une croix pour l'enlever tente une pièce, donc rate
     l'essai.
     - Depuis la v1.4.0 (11/12/2026), un seul toucher enlève la croix. Le piège devient le double toucher :
       deux touchers rapides sur une croix tentent la pièce, et une pièce fausse rate l'essai.
   - « j'ai du mal à voir où j'ai mis une croix » : la lisibilité revient une troisième fois, sur une grille
     11×11.

### À étudier

- **La lisibilité des pièces et des croix** (points 2 et 9), avec le trait entre les cases (§2) : deux
  joueuses, trois remarques. Le contraste de la pièce et de la croix sur chaque couleur de région, univers par
  univers, et sur les grilles 11×11.
  - **Devenue une demande du propriétaire le 30/11/2026** (« Oui, transmets ») : transmise à `notoca-v1`.
  - **Publié en partie en v1.3.0** (01/12/2026, `ad214e3`) :
    - les traits fins entre les cases d'une même région sont plus marqués (opacité 0,18 → 0,40, épaisseur
      1,5 % → 2,2 % de la case) ; les frontières des régions restent nettement plus épaisses ;
    - les croix sont plus opaques (0,75 → 0,92), plus épaisses (environ 9 % de la case), un peu plus
      longues, avec un halo clair dessous ; les croix automatiques restent pâles.
    - Vérifié sur l'émulateur, au Pré et dans la Flotte.
  - **Reste à étudier** : le hérisson pris pour une « gemme » (le dessin de la pièce), et le test de contraste
    et de daltonisme par univers (verdict §3.0).
- **La Porte** (point 9) : une erreur fait tout recommencer sur une autre grille ; le Brouillon, qui aiderait,
  n'est pas expliqué.
- **Les gestes** (point 8) : taper pour mettre et enlever une croix, double toucher pour la pièce. Devenu
  une demande du propriétaire le 06/12/2026 (§5) : il n'est plus à étudier. **Publié en v1.4.0**
  (11/12/2026).
- **Choisir ses récompenses sans monnaie** (point 6).
- **Des grilles plus dures de temps en temps, avec moins de vies** (point 5).
- **Les tailles** (point 7), selon sa réponse.

### La réponse

- La réponse rédigée pour la v1.3.0 ne lui a jamais été envoyée (le propriétaire, le 11/12/2026 : « Non,
  jamais »). Une seule réponse, rédigée le 11/12/2026, part avec l'APK de la v1.4.0. Elle couvre les vies, la
  grille plus lisible, les gestes et la musique. C'est le propriétaire qui l'envoie.
- Depuis le 12/12/2026, le propriétaire peut joindre l'APK de la v1.4.1 au lieu de celui de la v1.4.0. Le
  message ne change pas : il ne cite pas de numéro de version.

## 5. Le propriétaire (06/12/2026, en essayant le jeu)

- **Le double toucher pour la pièce** : « Pour enlever une croix, il faut faire autrement. Je pense que le
  mieux, pour ajouter un herisson est de double cliquer (appuyer 2 fois par exemple en moins de 0.5 ou 0.7
  secondes, à tester/régler au mieux), mais si je reclique sur une croix après ce temps donné, cela
  l'enlève. »
  - C'est le geste proposé par la joueuse rapide (§4, point 8). Le propriétaire rouvre ici le geste de base
    du brief (« toucher une case y met une croix, la toucher à nouveau y pose une pièce »).
  - Vérifié dans le code (`src/` identique au tag `v1.3.0`) :
    - `Board::tap` (`src/game.rs`) : une case vide reçoit une croix ; une croix touchée tente une pièce,
      sans condition de temps. Une pièce fausse compte une erreur et la case reste marquée fausse. Le test
      `tap_cycle_and_errors` suit ce cycle ;
    - `handle_tap` et le relâché du doigt (`src/play.rs`) : en Brouillon, un toucher pose ou retire un pion ;
      l'appui long efface une croix (0,5 s ; 0,9 s sur les grilles de 10×10 et plus, après la loupe à 0,3 s) ;
    - le tutoriel apprend « Touche-la encore : un hérisson » (`TutoFirst`, six langues), et la main fantôme
      montre deux touchers à 0,6 s d'écart (`src/tuto.rs`), plus lent que la fenêtre voulue ;
    - le message « Un appui long sur une croix l'efface » (`LongPressErase`) et l'indice d'une croix mal
      placée (`HintBadCross`, « Glisse depuis la croix pour l'effacer ») décrivent l'effacement actuel.
  - **Transmis à `notoca-v1`** le 06/12/2026, avec le délai à régler entre 0,5 et 0,7 s.
  - **Publié en v1.4.0** (11/12/2026), avec le délai de 0,5 s choisi par le propriétaire (voir plus bas).
  - **Fait le 06/12/2026 sur la branche `double-toucher`** (`40f349d`, `2f7de46`), pas encore dans une
    version : le propriétaire choisit entre une v1.4.0 après un essai sur son téléphone, et la prochaine
    version avec le correctif du plantage.
    - Un toucher met ou enlève une croix ; deux touchers rapides sur la même case tentent la pièce.
    - Délai : 0,5 s au plus entre le lever du premier toucher et l'appui du second (`DOUBLE_TAP`,
      `src/play.rs`), soit environ 0,6 s d'appui à appui. Pas encore réglé au doigt.
    - Une croix ancienne touchée deux fois vite donne aussi la pièce. Retoucher vite une croix pour
      l'enlever tente une pièce : au premier refus, le jeu dit une fois « Un seul toucher enlève une
      croix. » (pas quand ce refus fait perdre la grille).
    - L'appui long et le glissé effacent toujours. Le Brouillon ne change pas.
    - Textes : « Touche-la deux fois, vite : un hérisson » au tutoriel, dont la main montre un toucher puis
      un double toucher ; « Pour poser une pièce, touche deux fois, vite. » une fois, quand une croix
      enlevée n'est suivie d'aucun second toucher ; l'indice d'une croix mal placée dit « Touche-la pour
      l'effacer ».
    - Vérifié par `notoca-v1` : tests, compilation web et Android, gestes un par un sur le web. Pas
      vérifié : un vrai téléphone, une grande grille avec la loupe, les sons à l'oreille.
  - **Version : deux réponses du propriétaire le 06/12/2026**, « D'abord un essai, v1.4 » (au guichet) et
    « Tout en v1.4 » (à `notoca-v1`, par le manager des sessions). Elles s'accordent : un APK d'essai sur
    son téléphone pour régler le délai, puis le double toucher en v1.4.0. Elles divergent sur le correctif
    du plantage au démarrage : seul en v1.3.1 d'abord, ou dans la v1.4.0. **La v1.3.1 est à confirmer** :
    la question lui est reposée.
    - Dans les faits, le correctif du plantage est parti dans la v1.4.0, publiée le 11/12/2026. Il n'y a
      pas eu de v1.3.1.
  - **Le délai, choisi le 09/12/2026 vers 18 h**, après avoir réessayé les trois applis d'essai. Ses mots
    exacts : « 0.5 est bien ». C'était déjà la valeur de la branche (`DOUBLE_TAP = 0.5`, `src/play.rs`).
  - **La v1.4.0 préparée le 09/12/2026 vers 20 h, en local** par `notoca-v1` : fusion de `double-toucher`
    (`e03e2cc`) et de `plantage-demarrage` (`a515eff`), une retouche du double toucher après relecture
    (`460b42b`), puis la version (`f2ff745`, `Cargo.toml` en 1.4.0). Elle contient aussi la musique de
    base, l'aperçu et les banques fabriquées un son par image. Le correctif du plantage y est donc, sans
    v1.3.1 à part. Rien n'est poussé ni tagué : la publication attend le feu vert du propriétaire.
  - **La v1.4.0 publiée le 11/12/2026**, sur le feu vert du propriétaire, mot pour mot : « Publie ».
    - Vérifié au guichet : `origin/main` est à `5d8f0f1`, le tag `v1.4.0` pointe sur `5d8f0f1`, et la
      release « Notoca v1.4.0 » contient `notoca-v1.4.0.apk`.
    - D'après la session qui coordonne Notoca : le site est redéployé, l'APK porte le versionCode 35
      (arm64 et armv7), et il est signé avec la même clé que la v1.3.0, donc il s'installe par-dessus.
    - Elle contient la musique de base (la harpe épique), l'aperçu des musiques gagnées, le double
      toucher (0,5 s) et le correctif du plantage au démarrage.
    - Pas vérifié : la musique à l'oreille, et un vrai téléphone.
    - **La montée depuis la v1.3.0 essayée le 11/12/2026** par `notoca-v1`, sur l'émulateur (Android 17),
      avec les deux APK des releases, sans rien reconstruire. La v1.4.0 est installée par-dessus une
      v1.3.0 jouée, sans désinstaller. Toute la progression est gardée : étoiles et médailles, grille en
      cours, réglages, défi du jour et série, Vitrine. « Ambiance », absente en v1.3.0, s'allume au 2e
      cran. Une musique régulière joue dans une grille (mesurée sur la sortie son, pas écoutée).
      - L'historique d'annulation de la grille en cours n'est pas gardé, mais la sauvegarde ne l'a jamais
        gardé : ce n'est pas dû à la montée.
      - Pas essayé : un vrai téléphone, armv7, une v1.3.0 qui avait déjà gagné une musique, une montée
        depuis une version plus ancienne.
      - Une piste pour un joueur qui dirait « le jeu se ferme tout de suite » : sur l'émulateur, avec le
        rendu logiciel, le jeu s'arrête au lancement avant la première image (aucune configuration
        graphique ne répond à sa demande d'anticrénelage). Le même code est dans la v1.3.0 et la v1.4.0.
        Rare sur un vrai téléphone ; cause probable, pas prouvée.
  - **La v1.4.1 publiée le 12/12/2026**, sur le feu vert du propriétaire, mot pour mot : « ok vasy ».
    - **Ce qu'elle change dans le jeu** : seulement l'à-coup à l'entrée de la première grille, corrigé
      (`e00a177`). Le propriétaire avait accepté de la prendre dans la version suivante le 11/12/2026 : « Oui,
      prends-la ». La police n'est plus renvoyée 9 fois à la carte graphique. Sur l'émulateur, l'entrée dans
      la grille passe de 0,2–0,45 s à moins de 0,02 s.
    - **Vérifié au guichet** :
      - `origin/main` et le tag `v1.4.1` sont à `13a38f1` ;
      - la release « Notoca v1.4.1 » contient `notoca-v1.4.1.apk` ;
      - entre `v1.4.0` et `v1.4.1`, en dehors de `docs/`, seuls `src/gfx.rs`, `src/main.rs` et le numéro de
        version changent.
    - **D'après la session qui coordonne Notoca** : le site est redéployé, l'APK porte le versionCode 37
      (arm64 et armv7), et il a la même clé que la v1.4.0, donc il s'installe par-dessus.
    - **Pas vérifié** : un vrai téléphone, et le gain sur le web.

- **Quatre demandes du 06/12/2026**, ses mots tels quels : « Au niveau de la musique dans le jeu, je pense
  qu'il faut en mettre une, simple, par défault. Puis gagner les suivantes. OK, je pense que il va falloir
  faire en sorte que tout soit plus clair : Il y a plein de truc que je ne comprend pas à quoi ça sert, et
  comment obtenir aussi dans les rewards. D'autre part, pour accéder aux reward, le menu s'appelle
  "world", mais world est aussi un sous menu la dedans. je pense qu'il faut changer ça (le nom du menu)
  Lorsque je joue une partie, j'aimerais pouvoir accéder à certaines options. en fait possibilité
  d'accéder à "settings". »
  - **Réparties le même jour par la session qui coordonne Notoca** : la musique à « Notoca — essais de
    musique (nuit) » ; les récompenses, le nom du menu et les réglages en partie à `notoca-v1`. Le nom du menu
    est tranché depuis le 26/12 (point 3). Reste à trancher par le propriétaire : ce que montrent les réglages
    en partie.
  - Vérifié dans le code (`src/` identique au tag `v1.3.0` et à `origin/main`) :
    1. **Une musique simple par défaut, puis gagner les suivantes.** Aujourd'hui, aucune musique d'ambiance
       au départ. La première musique d'un univers se gagne à 10 grilles gagnées dans cet univers
       (`PATINA`, `src/progress.rs`). L'interrupteur « Ambiance » n'apparaît dans les réglages qu'une fois
       une musique gagnée, éteint par défaut (`src/main.rs`) ; « Essayer », à la cérémonie, l'allume
       (`try_on`, `src/collection.rs`). C'était un choix du brief de la musique : « pas de musique par
       défaut ; les ambiances sont des cadeaux qu'on allume » (`docs/idees/musique_evolutive/brief.md`).
       La demande le change.
       - **Publié en v1.4.0** (11/12/2026 ; sur le web depuis le 09/12) : la musique de base, une harpe,
         joue dès le départ là où la musique de l'univers n'est pas gagnée. Ni à Lucifer, ni au tutoriel,
         ni au Chrono, ni à l'Épreuve ou à la Porte. « Ambiance » est toujours dans les réglages ; une
         sauvegarde sans musique gagnée l'allume, une sauvegarde qui en avait une garde son réglage.
    2. **Des récompenses plus claires** (à quoi elles servent, comment les obtenir). La Vitrine a six
       onglets : Univers, Effets, Insignes, Carnet, Colliers, Almanach. Toucher un objet verrouillé dit
       comment il se gagne (`condition_text`, `src/collection.rs`) : un nombre d'étoiles sur le Sentier, un
       nombre de grilles dans l'univers ou un palier du Chrono ; pour tout le reste, seulement « Se gagne en
       jouant ». Rien ne dit à quoi sert un objet.
    3. **Le nom du menu.** À l'accueil, le bouton « Univers » (« Worlds » en anglais, `T::Universes`,
       `src/main.rs`) ouvre la Vitrine, dont le premier onglet porte le même mot (`src/collection.rs`).
       - **Tranché le 26/12/2026**, ses mots : « Oui, « Récompenses » me va ». Fait dans `main`, pour la prochaine
         version ; la v1.5.0 publiée dit encore « Univers ». Le bouton dit « Récompenses » (« Rewards » en
         anglais, `T::Rewards`). La Vitrine garde son titre et son onglet « Univers ».
    4. **Les réglages pendant une partie.** La pause n'offre que Reprendre, Recommencer et Quitter
       (`src/play.rs`) ; les réglages ne s'ouvrent que depuis l'accueil.

- **La musique de base, le 08/12/2026 à 1 h 10**, ses mots tels quels : « Ok, écoute des bonnes musiques,
  deep dive dans ça. Avec chacun des instruments que tu proses. Et sois tous les effets, échos, etc qui
  feront de ces sons des sons épiques et repropose les moi. Slender quand ils sont parfaits. Utilise des
  sous sessions au besoin »
  - Suite du point 1 des demandes du 06/12 (une musique simple par défaut).
  - D'après la session qui coordonne Notoca : il ne choisit pas encore entre le piano feutré, la harpe et
    le piano électrique. Il veut d'abord, pour chacun, des versions « épiques » (réverbération, échos et
    autres effets), inspirées de musiques de jeu réputées.
  - Confié à « Notoca — essais de musique », sur la branche `musique-essai`. Rien n'est publié.
  - « Slender » se lisait mal ; le propriétaire a précisé : « Send, pas slender » (envoie-les quand ils sont
    parfaits).
  - **Choisi le 08/12/2026**, après avoir écouté les trois candidates habillées (avant, retenue, épique) :
    « Harpe épique ». Fait sur la branche `musique-essai` (`07823f2`, `4900184`), pas encore fusionné dans
    `main`, rien n'est publié.
  - **Le figé au chargement, en deux temps.**
    - **Le 08/12/2026 vers 2 h**, pour la musique de base, le propriétaire a donné son accord : « Oui on
      supprime le figé ». C'est fait ensuite sur `musique-essai` : la musique de base ne fige plus le jeu à
      son chargement, sa banque se fabrique un son par image (`31a96f6`).
    - **Le 08/12/2026 vers 22 h**, pour les musiques gagnées (les banques d'univers), à la question
      « Faut-il aussi supprimer le figé des musiques gagnées : oui ou non ? », il a répondu : « Oui,
      aussi ». Confié à « Notoca — musique de base épique », sur la même branche. Rien n'est publié.
  - **L'essai des musiques sous licence, le 08/12/2026 vers 22 h.** À la question « On garde l'essai des
    musiques sous licence à part, ou tu essaies d'abord l'appli d'essai ? », le propriétaire a répondu :
    « Garder à part ». Seule la musique de base (la harpe épique) a vocation à entrer dans `main` ; l'essai
    sous licence reste hors de `main`. La session de la musique prépare une branche propre, partie de
    `main`, en local, sans fusion ni push.
  - **Trois questions, dans la nuit du 08 au 09/12/2026, vers 0 h 30.** Le manager des sessions a demandé :
    l'aperçu d'une musique gagnée entre-t-il aussi ? coupe-t-on les bourdons de la Flotte et de
    l'Atelier ? installe-t-on clippy ? Réponse du propriétaire, mot pour mot : « 3: oui, je ne suis pas
    sûr pour les bourdons, ok. »
    - L'aperçu entre : toucher la croche de la cérémonie, ou l'allumer dans la Vitrine (`d63806d`).
    - Les bourdons de la Flotte et de l'Atelier restent tels quels, puisqu'il n'est pas sûr. À revoir
      après l'essai sur téléphone. D'après la session qui coordonne Notoca, ces deux univers dépassent
      encore une image à 60 i/s sur le web (47 et 30 ms).
    - clippy est installé.
  - **Fusionné dans `main` la même nuit, en local seulement** (de `0002d48` à `b13679e`, par avance
    rapide) : la musique de base (la harpe épique), qui joue dès le départ là où la musique de l'univers
    n'est pas gagnée ; les banques qui se fabriquent un son par image, pour la musique de base et pour
    les musiques gagnées (`9d18351`) ; l'aperçu ; un commit qui corrige les cinq avertissements de
    clippy apparus avec la musique (`b13679e`). D'après la session qui coordonne Notoca, les tests et le
    build web passent, et clippy est revenu à la liste d'avant. L'essai sous licence reste hors de
    `main`. Rien n'est poussé : le push, la version, le CHANGELOG et la release attendent le go du
    propriétaire.
  - **Poussé le 09/12/2026 vers 17 h**, sur le feu vert du propriétaire, mot pour mot : « ok, push! ».
    `main` est en ligne à `195e35b` (vérifié : `origin/main` = `195e35b`). Sont en ligne la musique de
    base (la harpe épique), l'aperçu des musiques gagnées et les banques fabriquées un son par image.
    D'après la session qui coordonne Notoca, le web est redéployé et vérifié, et l'APK Android de
    développement est construit, sans release.
    - Pas de nouvelle version ni de tag : `Cargo.toml` reste en 1.3.0, le dernier tag est `v1.3.0`. Le
      plan met le correctif du plantage au démarrage et le double toucher dans la v1.4.0 ; la question
      est posée au propriétaire.
    - Tout nouveau push attend un nouveau feu vert du propriétaire.

- **Quatre remarques du 12/12/2026, en v1.4.1**, ses mots tels quels : « Le bruit quand on met une croix
  n'est vraiment pas satisfaisant en fait. La musique par défaut n'est pas assez forte aussi par rapport au
  bruit des croix. OK, je peux besser effets sonores, mais au max, mélodie, on l'entend pas vraiment. Il
  faut mettre le système de vies par défault. Il faudra rajouter d'autres univers aussi. »
  - **Réparties le même jour par la session qui coordonne Notoca** : le son (points 1 et 2) et les vies
    (point 3) sont transmis à `notoca-v1`. Les univers (point 4) sont à étudier.
  - Vérifié dans le code du tag `v1.4.1` :
    1. **Le bruit de la croix.** C'est un froissement de 40 ms : du bruit entre 2 et 4 kHz, gain 1,6
       (`Sfx::Cross`, `synth_rustle`, `src/sfx.rs`).
       - Depuis la v1.4.0, on l'entend aussi avant chaque pièce posée sur une case vide. Le premier
         toucher y met une croix, avec ce son (`handle_tap`, `src/play.rs`), puis le second l'annule et pose
         la pièce (`double_tap`, `src/game.rs`).
       - Sur une case qui avait déjà une croix, le premier toucher l'enlève : on entend alors le son
         d'effacement (`Sfx::Erase`), pas le froissement.
    2. **La musique trop faible.** Les réglages ont trois volumes :
       - « Effets sonores » : la croix et les autres bruitages ;
       - « Mélodie » : la note jouée à chaque pièce posée (`place`, `src/sfx.rs`) ;
       - « Ambiance » : la musique, c'est-à-dire la harpe.

       Au départ, « Effets sonores » et « Mélodie » sont au maximum, et « Ambiance » à 2 crans sur 3
       (`src/save.rs`).
       - La musique est aussi plafonnée par un gain de 0,40 (`GAIN_AMBIANCE`, `src/ambiance.rs`). Le
         commentaire du code dit : « au moins 6 dB sous les poses ».
       - Au 2e cran, elle joue à 2/3 × 0,40 ; au 3e cran, à 0,40 (`src/main.rs`). Monter « Ambiance » au
         maximum ne la rend donc qu'une fois et demie plus forte.
       - Pas encore tranché : a-t-il monté « Mélodie » en croyant monter la musique ? La session qui
         coordonne Notoca lui pose la question.
    3. **Les vies par défaut.** Le réglage « Vies » existe depuis la v1.3.0, éteint au départ
       (`lives: false`, `src/save.rs`).
       - C'était un choix de la conception des vies, décidée avec le propriétaire le 30/11/2026
         (`docs/idees/vies.md`) : les vies seulement pour qui allume le réglage. Sa demande rouvre ce choix.
       - Deux joueuses avaient demandé des vies : une joueuse habituée du genre (§2) et la joueuse rapide
         (§4, point 1). C'est maintenant aussi une demande du propriétaire.
       - Reste à trancher : les vies allumées seulement pour les nouvelles sauvegardes, ou aussi pour les
         joueurs qui jouent déjà sans.
    4. **D'autres univers.** Il y en a quatre aujourd'hui : Le Pré, Atelier, Flotte et Jardin (`src/i18n.rs`).
       - Le verdict de game design en prévoit déjà deux de plus, marqués « plus tard »
         (`docs/idees/verdict.md`, §3.0) :
         - **Faïence** (azulejos) : 7 défis du jour finis, ou 150 ★ ;
         - **Lanternes** (lac de nuit) : 270 ★, ou finir le chapitre E1 d'Expert.
       - Les deux ont déjà leur borne sur le Sentier, à 150 ★ et 270 ★, « dès sa sortie ».
       - À étudier : savoir s'il pense à ces deux-là ou à d'autres, avant tout nouveau circuit de game design.
         « Il faudra » : c'est un vœu pour plus tard, rien n'est lancé.

- **Trois retours du 22/12/2026, en v1.4.2**, du propriétaire, après avoir joué sur son téléphone, transmis par
  la session qui coordonne Notoca :
  1. **Le bruit de la croix.** Ses mots : « Le bruit lorsqu'on met juste une croix est toujours horrible. Il
     faut que ça soit doux. »
     - Vérifié dans le code du tag `v1.4.2` : c'est toujours le froissement du 12/12 (`Sfx::Cross`,
       `synth_rustle`, `src/sfx.rs`). Les six essais du 12/12 n'ont pas reçu de choix.
     - En cours, sur une branche locale (`croix-douce`) : trois sons neufs et un APK d'essai pour les comparer
       en jouant. Rien ne change dans le jeu avant son choix.
  2. **Les vibrations.** Ses mots : « Pour l'haptique, ça marchait à peu prêt bien. » C'est le premier retour
     sur un vrai téléphone (avant, seulement l'émulateur). Il n'a pas détaillé moment par moment : la pose, le
     refus et la victoire ne sont donc pas confirmés un par un.
  3. **Des boîtes à gagner, et plus de difficulté sur un même niveau.** L'idée, résumée : trois boîtes par
     niveau, deux pastel et une dorée, gagnées selon le temps et la difficulté ; et un même niveau qu'on puisse
     rejouer plus difficile, de façon reproductible. À l'étude dans la session qui coordonne Notoca, rien à
     coder.

- **Retours du 22 au 24/12/2026, sur l'essai des boîtes**, du propriétaire, transmis par la session qui
  coordonne Notoca. L'essai des boîtes est une appli à part (branche locale `essai-boites`), pas publiée.
  L'essai n° 4 est à `3a54091`. Les points 2 à 4 sont en cours chez `notoca-v1`, dans l'essai n° 5.
  1. **Le son de la croix, choisi le 22/12.** Ses mots : « Mon son de croix préféré est goute. » C'est
     « Goutte », l'un des trois sons de l'essai (point 1 du 22/12).
     - Fait sur `main`, en local (`b92287c`), pas publié : une goutte douce quand on met une croix, la même à
       l'envers quand on l'enlève. L'ancien froissement a disparu.
  2. **La musique ne s'entend pas, les effets sont trop forts** (24/12, essai n° 4, sur son téléphone). Ses
     mots : « quand on lance une partie c'est comme s'il n'y a pas de musique », « la musique commence à
     s'entendre après 30 secondes de jeu environ, juste un peu puis silence à nouveau », « effets sonore à 1
     est déjà trop fort ».
     - C'est la suite du point 2 du 12/12. Il a mis « Mélodie » à fond pour entendre la musique, ce qui répond
       à la question restée ouverte : il confond bien les deux. « Mélodie » règle les notes des pièces ; la
       musique, c'est « Ambiance ».
     - Vérifié dans le code de l'essai n° 4 (`ambient_tick`, `src/play.rs`) : rien ne joue avant le premier
       geste, et au premier étage seul le bourdon passe, les autres notes sont jetées. La musique arrive donc
       tard.
     - D'après les mesures de la session qui coordonne Notoca : la musique est 10 à 25 dB sous le clic des
       effets réglés à 1, et le bourdon ne passe presque pas dans un haut-parleur de téléphone.
  3. **Le volume entendu en réglant est l'ancien** (24/12). Ses mots : « Il faut que ça soit le nouveau volume
     que j'entende lorsque je change. » C'est un **bogue**.
     - Vérifié : la ligne de volume joue son clic avant que le réglage change (`volume_row`, `src/main.rs`).
       Et c'est toujours un clic au volume des effets, même pour « Mélodie » et « Ambiance ». Le même code est
       dans la v1.4.2, publiée.
  4. **Régler les volumes pendant une partie** (24/12). Ses mots : « il faudrait un moyen de pouvoir régler les
     volumes directement en cours d'une partie ».
     - Rejoint sa demande du 06/12 (point 4, les réglages pendant une partie). Vérifié : en v1.4.2, la pause
       n'offre toujours que Reprendre, Recommencer et Quitter.
  5. **Le tableau du Sous-bois ne saccade pas** sur son téléphone (24/12, essai n° 4). C'était l'un des deux
     tableaux les plus lourds, à essayer en premier. L'autre, L'Hiver au chalet, n'a pas encore de retour.
  6. **Idée pour plus tard, à ne pas commencer : des mondes** (24/12). Ses mots : « Finalement, il faudra penser
     à aussi ajouter des mondes (worlds), garde le en tête ».
     - Pas précisé : regrouper les niveaux en mondes, ou ajouter des univers, comme il l'avait demandé le 12/12
       (point 4). À lui demander quand on ouvrira le sujet.
     - Un indice, pas une réponse : en anglais, le bouton « Univers » s'appelle « Worlds » (`T::Universes`,
       `src/i18n.rs`), et c'est le mot qu'il employait le 06/12 pour ce menu.

- **Retours du 25/12/2026, sur l'essai des boîtes n° 6** (`760a3ad`, pas publié), transmis par le propriétaire.
  1. **L'équilibre du son est validé** par le propriétaire : « Oui, c'est bon ». La croix prend ce niveau aussi hors de
     l'essai (`1130ed5`, en local).
  2. **La version ardue est trop facile en Difficile**, pour une joueuse qui va vite. Les mots du propriétaire : « La
     version ardue (souvent de 3 minutes) est un peu trop facile, elle le fait en moins d'une minute souvent. »
     - Ses temps à Difficile 4 (capture) : normale 0:34, corsée 0:47, ardue 0:45, pour 3:03 affichées.
     - Le temps affiché est donc quatre fois trop long pour elle. Il vient de la formule de la troisième étoile
       (`target_secs`), qui sert aussi au jeu publié et au Chrono : l'ardue doit avoir la sienne, sans toucher à
       l'autre.
     - La grille non plus ne la ralentit pas : l'ardue lui prend autant de temps que la corsée, alors que son score est
       plus haut de moitié (96 contre 65). Le score additionne les pas ; ces grilles en ont plus, à peine plus durs.
     - Un seul niveau mesuré, une seule joueuse. En Facile, le propriétaire trouvait l'ardue « au bon niveau » (22/12).
     - À décider par le propriétaire : le temps, la grille, ou les deux.
     - **Décidé par le propriétaire le 25/12** : le temps. En Difficile et en Expert, la dorée se gagne en 40 % du temps de
       la troisième étoile (Difficile 4 : 1:13). Et partout, elle se gagne **sans erreur ni indice**.
  3. **La Porte se répète**, pour la même joueuse. Les mots transmis : « dans "la porte", c'est souvent les mêmes niveaux qui
     reviennent donc elle connait déjà les solutions ». C'est la suite de la remarque de la joueuse rapide (§4, point 9 :
     « c'est répétitif »).
     - Vérifié : cinq grilles à tour de rôle (`gate_tries`), donc la première revient au sixième essai. L'Épreuve
       d'entrée avait le même défaut.
     - Fait en local pour la v1.5.0 : 60 grilles pour chacune. Les cinq d'avant restent les premières, et un sixième essai
       continue à la sixième. Pour l'Épreuve, c'est une proposition de la session qui coordonne Notoca.
  4. **Les tableaux derrière un rideau**, demande du propriétaire (25/12) : les « dévoiler » petit à petit, « par exemple derrière
     un rideau, par exemple comme dans une expo/musé, qu'on dévoile lorsqu'on arrive au premier niveau qui peut les utiliser ».
     - Fait en local pour la v1.5.0 : un tableau reste caché, nom compris, tant que son premier niveau est fermé ; puis le
       joueur lève lui-même le rideau.

- **Retour du 26/12/2026, sur l'essai n° 8 (v1.5.0)**, du propriétaire, après l'avoir essayé sur son téléphone,
  transmis par la session qui coordonne Notoca. **Pour une version future**, c'est lui qui le dit : pas dans la
  1.5, rien à coder.
  1. **La mélodie de la musique est irritante.** Ses mots : « j'ai testé la 8, ça va. Dans le futur, il faudra
     changer des choses de la musique, la "mélodie". Le fond va bien, mais la mélodie avec juste des notes toutes
     les 2 ou 3 secondes environs, c"est irritant. L'arpaggio derrière ça va »
     - À garder : le fond et l'arpège. À changer : la mélodie, des notes isolées.
     - Vérifié dans le code du tag `v1.5.0` (`src/ambiance.rs`) : cette mélodie est la 1re voix (`voix1`). Elle joue
       de courtes phrases séparées par des silences, au hasard, sans rythme fixe. L'écart entre deux notes :

       | Musique | Dans une phrase | Entre deux phrases |
       |---|---|---|
       | Flotte | 3 à 5 notes, une toutes les 1,35 à 2,25 s | 1,8 à 3,6 s |
       | Musique de base (harpe) | 4 à 7 notes, une toutes les 0,6 à 1 s | 1,6 à 3,4 s |

     - L'arpège est sans doute le pouls (`figure_pouls`) : huit notes pincées régulières par mesure, le même motif
       pour tous les univers, à partir du tiers des pièces posées. À confirmer avec lui.
     - Attention en la changeant : depuis son retour du 24/12 (« c'est comme s'il n'y a pas de musique »), la voix
       joue dès l'ouverture et toujours aussi fort, alors que le fond monte avec les pièces. Au début d'une grille,
       c'est donc surtout elle qu'on entend. La baisser sans rien mettre à la place ramènerait ce problème.
     - À éclaircir le jour où on s'en occupera : sa remarque vise-t-elle seulement la Flotte, ou aussi la musique de
       base ? Ses essais partaient de la Flotte, et « toutes les 2 ou 3 secondes » lui correspond mieux qu'à la
       harpe. C'est un indice, pas une réponse.
