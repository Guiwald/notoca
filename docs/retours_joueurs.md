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
