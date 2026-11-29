# Brainstorming : un puzzle de régions original (nom à trouver)

Ce brief est donné tel quel à chaque chercheur. Il décrit le jeu à créer, ce qui est déjà décidé, les
contraintes, et ce qu'on attend.

## Le jeu

Un jeu de logique **original** du genre « une pièce par ligne, colonne et région » (le genre du *Star
Battle* à une étoile, aussi connu par *Queens* sur LinkedIn ou par des applis mobiles récentes, dont une
avec des chats). On ne recrée aucun de ces jeux : ni leur nom, ni leurs personnages, ni leurs visuels, ni
leurs niveaux. On s'inspire des principes et des mécaniques génériques du genre.

Règles de base :

- Une grille N×N (de 5×5 à 11×11) découpée en N régions de couleur.
- Il faut poser N pièces : **une par ligne, une par colonne, une par région**.
- **Deux pièces ne se touchent jamais**, ni par un côté ni par un coin.
- Chaque grille a **une solution unique**, trouvable par la seule logique.
- Gestes : toucher une case y met une croix (« pas de pièce ici »), la toucher à nouveau y pose une pièce ;
  glisser le doigt pose des croix en série. Annuler est illimité.

## Pour qui

- Trois adultes d'une même famille qui **adorent le genre** et y jouent beaucoup sur une appli concurrente,
  dont une joueuse **très forte et très rapide** : il faut un plafond de difficulté très élevé.
- Le développeur du jeu, qui **découvre le genre** : il faut un début doux, guidé, sans texte.
- Tous sur Android. Le jeu existe aussi en version web installable (hors ligne).
- Jeu personnel : **ni monétisation, ni publicité, ni compte, ni serveur, ni vies limitées dans le temps,
  ni attente forcée**. La progression est gardée sur l'appareil.

## Ce qui est déjà décidé

**Modes**

- **Campagne** : trois difficultés au choix dès le début (Facile, Moyen, Difficile), chacune avec sa
  progression. Puis **Expert**, à débloquer (grandes grilles, longues déductions, et des **variantes de
  règles**, par exemple deux pièces par ligne, colonne et région sur grandes grilles). Puis la difficulté
  ultime, nommée **Lucifer** (ce nom est imposé).
- **Défi du jour** : la même grille pour tous les joueurs (grilles fixées à l'avance dans le jeu), avec un
  résultat partageable en un toucher (petit texte à cases colorées façon Wordle, envoyé par WhatsApp) :
  un classement familial sans serveur.
- **Mode Chrono** : un mode à part, des grilles à résoudre en temps limité, avec des **paliers** (chaque
  palier atteint reste acquis) et des **récompenses propres** à ce mode.

**Règles de jeu**

- **Chrono** discret, masquable ; record personnel par grille ; **médailles de temps** (bronze, argent, or).
- **Erreurs** : le jeu connaît la solution. Une pièce posée au mauvais endroit est refusée (elle tremble,
  la case se barre) et compte une erreur, sans fin de partie. Exceptions : en **Chrono**, une erreur coûte
  des secondes ; en **Lucifer**, trois erreurs font perdre la grille.
- **Trois étoiles par grille** : finie ; sans erreur ; sous le temps cible. Elles nourrissent les déblocages.
- **Croix automatiques** (le jeu barre tout seul ce qu'exclut une pièce posée) : désactivées par défaut,
  activables ; coupées en Lucifer ; signalées par une icône dans le résultat partagé du défi du jour.
- **Indices** qui enseignent : le jeu surligne une zone et explique la prochaine déduction en une phrase.
  Illimités en Facile ; ailleurs, chaque indice compte comme une erreur ; aucun en Chrono ni en Lucifer.
- La difficulté se mesure au **type de raisonnement** exigé (un solveur rejoue chaque grille avec des
  techniques humaines classées), pas seulement à la taille.

**Cosmétique : des univers interchangeables**

- Le joueur peut **changer d'univers**. Un univers change tout l'habillage : les pièces, le décor des
  régions, la palette, les sons, l'animation de victoire. Les règles ne changent pas.
- On commence avec un ou deux univers ; les autres **se débloquent en jouant**.
- Idées du propriétaire : des **hérissons** (il aime bien : les piquants expliquent qu'ils ne se touchent
  pas), des **vaisseaux spatiaux**, un univers **seulement géométrique**. D'autres sont bienvenues.
- Les couleurs des régions sont doublées de **motifs** pour les daltoniens.

**Langues** : français, italien, anglais, valencien, castillan, irlandais (gaeilge).

## Contraintes techniques

- Rust + macroquad, portrait, compilé en WebAssembly (web) et en APK Android.
- **Tout est dessiné par le code** (formes vectorielles, dégradés, ombres douces, particules, shaders
  simples possibles) : aucune image externe, aucun visuel repris. Les sons sont **synthétisés** par le code
  (pas de musique enregistrée ; une ambiance générée simple reste possible).
- Les grilles de la campagne sont **générées puis vérifiées** par un solveur (solution unique, difficulté
  mesurée). Toute variante de règle doit garder une solution unique trouvable par logique.

## Ce qu'on attend de toi

Fais d'abord une **recherche approfondie en ligne** : analyses du genre (Star Battle, Queens et ses
dérivés, avis de joueurs sur les applis du genre : ce qu'ils aiment, ce qui les lasse, ce qui les fait
abandonner), design de puzzles logiques (Good Sudoku de Zach Gage, Nikoli, conférences GDC, blogs de
designers), **design de la progression et des cosmétiques sans monétisation** (collections, déblocages,
méta-progression, ce qui donne envie de revenir sans manipulation), et jeux de puzzle réputés pour leur
habillage (Monument Valley, Alto, Mini Metro, Two Dots, Threes, Flow, etc.). Cherche ce qui rend ces jeux
**durables**, pas seulement addictifs.

Puis propose des idées concrètes, intégrables à *ce* jeu, dans ces familles :

1. **Nom du jeu** : 5 propositions, prononçables dans les six langues, sans lien avec un seul univers, sans
   ressemblance avec un jeu existant du genre. Pour chacune : sens, sonorité, risque.
2. **Univers** : 6 à 8 univers (dont hérissons, vaisseaux, géométrique). Pour chacun : ce que sont les
   pièces et les régions, pourquoi « ne se touchent pas » y a du sens, palette, sons, animation de victoire,
   variantes de pièces à débloquer, et faisabilité **en dessin vectoriel par le code** (S, M, L). Dis
   lesquels seraient les 3 premiers et dans quel ordre se débloquent les suivants.
3. **Progression et déblocages** : quoi débloquer (univers, variantes de pièces, accessoires, palettes,
   effets de victoire, titres, cartes de profil…), avec quoi (étoiles, médailles, paliers du Chrono, défis
   du jour, séries), à quel rythme, et comment **montrer** la collection pour qu'elle donne envie. Comment
   récompenser autant le débutant que l'experte rapide.
4. **Mode Chrono** : paliers, temps, courbe, récompenses propres.
5. **Défi du jour et partage** : format du message partagé, séries (jours d'affilée), ce qui fait revenir.
6. **Expert et Lucifer** : variantes de règles originales (au-delà de « deux pièces par ligne ») qui créent
   de vraies nouvelles déductions et restent vérifiables par un solveur ; ce qui rend Lucifer mémorable.
7. **Courbe de difficulté** de la campagne : tailles, techniques introduites, rythme, respirations, et
   **tutoriel sans texte** pour le débutant.
8. **Finitions** : juice, retours visuels et sonores, confort, lisibilité, moments de joie.

Pour chaque idée, donne :

- un nom court et une description en 2 à 4 phrases ;
- **pourquoi c'est du bon game design**, avec la source ou le principe qui le soutient (lien si possible) ;
- comment elle s'insère dans les décisions ci-dessus ;
- un coût d'implémentation estimé (S, M, L) ;
- un risque (lisibilité, frustration, lassitude, injustice).

Règles :

- **Originalité** : pas de recréation d'un jeu existant. S'inspirer de principes génériques, oui.
- Pas d'idées qui reposent sur la monétisation, la publicité, les vies limitées ou l'attente forcée.
- Privilégie la profondeur et le plaisir durable à la complication et à la manipulation.
- Écris en français, en Markdown.
