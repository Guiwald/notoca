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

## 3. Le propriétaire (30/11/2026)

- **Recommencer une grille** : « Quand je commence une grille, il faut qu'on puisse l'annuler (recommencer
  du début) car si on s'est trompé quelque part, même si on revient au menu, quand on revient la partie est
  déjà en cours avec l'erreur. » « Recommencer » existait déjà, dans la pause, mais il ne l'a pas trouvé :
  c'est un problème de découverte.
  - **Retenu pour la v1.3** : une grille déjà entamée s'ouvre sur la pause, avec « Reprendre »,
    « Recommencer » et « Quitter » (`restore` dans `src/play.rs`).
  - Au défi du jour, « Recommencer » vide la grille mais garde les erreurs et les indices déjà comptés : le
    message partagé ne ment pas.
- **Le record dans la liste des niveaux** : « ça serait peut-être bien de montrer le highscore. »
  - **Retenu pour la v1.3** : une grille finie montre son meilleur temps à la main (une petite horloge et le
    temps), à la place de sa taille.
- **La Vitrine** : « On peut acheter des choses ? Mais on n'a aucune indication. Ni dans univers, à quoi
  correspondent les hérissons /30, ou /80 ? À quoi correspond l'horloge ? » Rien ne s'achète, mais l'écran
  le laissait croire, et les pictogrammes n'étaient pas expliqués (le hérisson : la patine ; l'horloge : le
  palier du Chrono ; l'étoile : le Sentier).
  - **Retenu pour la v1.3** :
    - sous le titre de la Vitrine, « Tout se gagne en jouant. Rien ne s'achète. » ;
    - toucher un objet verrouillé dit en mots comment il se gagne (« Gagne 30 grilles dans cet univers »,
      « Atteins le palier 6 du Chrono », « 40 étoiles sur le Sentier », sinon « Se gagne en jouant »).
- **L'Atelier présenté comme nouveau** (v1.2, à la fin du défi n° 1 joué dans l'Atelier) : « Je l'avais déjà
  l'atelier, et ça me met ça. L'atelier y était par défaut en fait, quand on ouvre le jeu. Ça serait bien
  effectivement de le mettre comme quelque chose qu'on gagne. »
  - **Retenu pour la v1.3** : l'Atelier se gagne à 10 étoiles sur le Sentier, avant la Flotte (20). Aucun
    seuil annoncé ne bouge. Qui l'avait déjà (toute sauvegarde d'avant la v1.3) le garde, sans cérémonie :
    `SaveData.geo_earned`, test `old_saves_keep_the_atelier`. Un nouveau joueur le reçoit avec sa cérémonie,
    « Nouvel univers · Atelier ».

