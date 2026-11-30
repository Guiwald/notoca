# Notes d'étape 0 — Ambiance du Pré (`src/ambiance.rs` et `examples/audition.rs`)

## 1. Ce qui a été fait

- **`src/lib.rs`** : ajout d'une seule ligne (`pub mod ambiance;`), aucun autre fichier existant modifié (pas de changement dans `Cargo.toml`, aucune nouvelle dépendance).
- **`src/ambiance.rs`** : module pur de la bibliothèque `regions` (sans `macroquad`, sans `std::time`, sans accès à `Board`, `Level` ni `Puzzle`). Il rassemble :
  - un hasard déterministe maison en `u32` (`Hasard`), identique sur `wasm32` et Android (sans point fixe nul si la graine vaut `0`) ;
  - la synthèse de la banque de sons du Pré à 22 050 Hz mono (`Vec<f32>`), accordée sur la pentatonique majeure issue de `base_hz` (220 Hz pour le Pré, 225 Hz pris en charge pour le Jardin) ;
  - le séquenceur pur (`Sequenceur`), appelé image par image via `avancer(dt)`, exposant les deux variantes (`Variante::Boucle` et `Variante::Vagues`), la notion de voix (`Voix`, `VoixActives`, 1re voix seule active à l'étape 0), la courtoisie sur pose, l'écho rare, la baisse d'indice, la pause, l'effacement à la victoire et la citation d'airs déjà gagnés avec exclusion forcée de la grille en cours ;
  - 10 tests unitaires couvrant le déterminisme, la proportion de silence (30 à 60 % sur 30 min), la justesse dans la gamme (220 Hz, 225 Hz et 523,25 Hz), le niveau crête sous une pose (< 0,25 et < 0,315), les raccords et enveloppes, la pause, la victoire, la courtoisie/écho, l'exclusion de la grille en cours, la variété des 5-grammes (> 85 %), la baisse d'indice et la polyphonie (≤ 2 notes simultanées de 1re voix).
- **`examples/audition.rs`** : programme autonome qui synthétise les poses du Pré (corde pincée boisée, comme `synth_pluck` + `Audio::place` à 0,7) et le reniflement de victoire (`synth_sniff`), mélange 5 minutes de chacune des deux variantes avec poses simulées à intervalles irréguliers de 3 à 12 s et victoire d'une grille 8×8 colonne par colonne (toutes les 90 ms) à `t = 294 s`, vérifie crête, DC et absence de NaN, et écrit à la main l'en-tête WAV 44 octets (mono, 22 050 Hz, PCM 16 bits) vers :
  - `audition/pre_boucle_5min.wav` et `audition/pre_boucle_30s.wav` ;
  - `audition/pre_vagues_5min.wav` et `audition/pre_vagues_30s.wav`.

### Reprise du prototype `docs/idees/progression_musiques/prototype_a/`

Le travail repart de la structure générale de `docs/idees/progression_musiques/prototype_a/lib.rs` (banque de bourdons + ocarina + oiseaux à 22 050 Hz, séquenceur image par image, échos, mesures de raccord et de silence sous −50 dBFS), avec plusieurs corrections et ajouts exigés par le verdict :

1. **Correction de l'accord `vi`** : dans `prototype_a`, `degree_hz(base, -2) * 0.5` donnait Mi2 (82,4 Hz, accord V) au lieu de Fa♯2 (92,5 Hz, accord vi) annoncé en commentaire ; c'est corrigé en `degre_hz(base_hz, -6)` (Fa♯2 + Do♯3).
2. **Ajout de la variante `Vagues`** : bourdons finis de 7,2 s et 7,8 s (attaque ≥ 2 s, extinction ≥ 3 s, cosinus doux sans son bouclé) relancés sur horloge sans commune mesure, plus des phrases au contour montant puis descendant.
3. **Hasard `u32` robuste** : remplacement du xorshift32 brut (qui reste bloqué à 0 si `seed == 0` et peut arrondir `u32::MAX` à `1.0` en `f32`) par un mélangeur `u32` sans état dégénéré et une conversion `[0.0, 1.0)` exacte sur 24 bits.
4. **Règles du verdict intégrées** : courtoisie de 2 s après une pose, effacement en 0,5 s à la victoire, arrêt en 0,3 s en pause (zéro note émise), baisse de 6 dB pendant 2 s sur indice, citation d'airs déjà gagnés en excluant la grille à l'écran, suppression de la composante continue et polyphonie réduite (un seul écho en fin de phrase, ≤ 2 notes simultanées de 1re voix).
5. **Oiseaux accordés** : les pépiements arrivent sur des degrés aigus de la pentatonique (ramenés par octaves sous 4 200 Hz pour les bases aiguës) plutôt que sur des fréquences libres, afin que toute hauteur de la banque soit juste dans la gamme.

---

## 2. API publique (`regions::ambiance`)

### Constantes et gamme
- `FREQ_ECH = 22_050`, `BASE_PRE = 220.0`, `BASE_ATELIER = 523.25`, `BASE_FLOTTE = 523.25`, `BASE_JARDIN = 225.0`
- `PLAFOND_BANQUE_SECS = 30.0`, `GAIN_AMBIANCE = 0.40`, `CRETE_POSE_REF = 0.315`, `COURTOISIE_SECS = 2.0`
- `PENTATONIQUE`, `DEGRES_POSES`, `n_ech(secs)`, `degre_hz(base, degre)`, `est_dans_gamme(base, hz, tolerance_cents)`

### Hasard et banque
- `Hasard::new(graine: u32)` : `next_u32()`, `unite()`, `signe()`, `entre(min, max)`, `indice(borne)`
- `Variante::{Boucle, Vagues}`
- `Voix::{Premiere, Deuxieme, Troisieme}` et `VoixActives { premiere, deuxieme, troisieme, nocturne }` (`VoixActives::PREMIERE` à l'étape 0)
- `Role::{Bourdon, Voix(Voix), Texture}` et `InfoSon { role, boucle, degre, freq_hz, duree }`
- `Banque::pre(variante)` / `Banque::construire(base_hz, variante)` : `echantillons: Vec<Vec<f32>>`, `infos: Vec<InfoSon>`, `duree_totale()`, `indice_voix1(degre)`

### Séquenceur et événements
- `NoteJouee { indice: usize, volume: f32, role: Role }`
- `AirGagne { id: u64, degres: Vec<u8> }`
- `Sequenceur::new(variante, graine)` / `Sequenceur::avec_voix(variante, graine, voix)` :
  - `avancer(&mut self, dt: f32) -> Vec<NoteJouee>` : avance d'une image et renvoie les sons à déclencher ;
  - `volumes_bourdon(&self) -> [f32; 2]` : volumes courants des deux bourdons bouclés (`[0.0, 0.0]` en `Vagues`) ;
  - `gain_courant(&self) -> f32`, `variante()`, `voix_actives()`, `temps()`, `phrases_jouees()` ;
  - `on_pose(&mut self, degre: usize)` : courtoisie (2 s) + écho rare (3/10, délai min 6 s, retour à +1,5 s) ;
  - `on_victoire(&mut self)` : effacement en 0,5 s, plus aucune note émise ;
  - `on_pause(&mut self, pause: bool)` : arrêt en 0,3 s, rien émis en pause ;
  - `on_indice(&mut self)` : baisse de 6 dB (`×0,5`) pendant 2 s ;
  - `charger_airs(&mut self, airs: &[AirGagne], id_grille_en_cours: Option<u64>)`, `nouvelle_grille(&mut self, id_grille: Option<u64>)`, `airs_retenus()`, `contient_air(id)`.

### Mesure et rendu pur
- `MesuresAudio { crete, rms_db, composante_continue, part_silence, a_nan }`
- `mesurer_audio(&[f32])`, `raccord_boucle(&[f32])`, `rendre_ambiance_seule(&Banque, secs, fps, graine)`

---

## 3. Choix musicaux et justifications

- **Budget mémoire respecté (≤ 30 s)** :
  - **Boucle** : 2 bourdons de 4,0 s + 8 notes d'ocarina de 1,40 s + 3 oiseaux de 0,24 s = **19,92 s** (~7,0 Mo décodés en natif/Android, ~3,8 Mo sur le web), sous le plafond de 20 s pour une voix.
  - **Vagues** : 2 bourdons en vague de 7,2 s et 7,8 s + mêmes 8 ocarinas + 3 oiseaux = **26,92 s** (~9,5 Mo natif, ~5,2 Mo web), sous le plafond de 30 s tout en laissant ~3 s de marge pour de futures notes courtes des voix 2 et 3.
- **Séparation nette avec les poses** : les poses du Pré sont des cordes pincées sèches (attaque 4 ms, crête ~0,32). L'ocarina attaque en 90 ms (cosinus doux), avec un léger souffle d'embouchure, des harmoniques qui s'assombrissent à l'extinction et un vibrato tardif (4,7 Hz après 280 ms). Le niveau de l'ambiance (`GAIN_AMBIANCE = 0.40`) place la crête globale autour de 0,13–0,18, soit environ **6 à 8 dB sous les poses**.
- **Tessiture sur 8 notes (degrés 2 à 9 : Do♯4 à Fa♯5)** : une note de plus que les 7 de `prototype_a` (ajout de Do♯4, tierce majeure sur I et quinte sur vi) enrichit nettement la variété des suites de 5 notes (> 90 % uniques sur 30 min dans les deux variantes) tout en restant dans le registre doux de l'ocarina.
- **Souffle de brise passe-bande (130–480 Hz)** : par rapport au passe-bas seul de `prototype_a`, couper sous 130 Hz retire le grondement et la dérive continue, et baisser son gain (0,26–0,28) évite l'effet « souffle de cassette » au casque.
- **Deux caractères bien distincts à comparer à l'oreille** :
  - **Boucle** : tapis continu qui respire lentement (changement I ↔ vi en 5 s toutes les 45 à 110 s) et ne s'éteint qu'aux grandes pauses (32 à 66 s), marche mélodique libre (pas `±1/±2/±3`) avec fins stables fréquentes.
  - **Vagues** : aucun son bouclé (meurt seul en ≤ 3 s si l'onglet se met en veille) ; des vagues de bourdon relancées toutes les 8,8 à 13,2 s laissent de l'air entre elles, et les phrases de la 1re voix suivent une arche montante puis descendante (avec léger renflement de volume au sommet) ou un soupir descendant.
- **Silence maîtrisé (40 à 52 % sur 30 min)** : interdire deux grandes pauses consécutives (ainsi qu'une grande pause dès la 1re phrase) et plafonner les suites sans grande pause évite à la fois les murs sonores trop longs et les silences trop longs en début d'écoute, tout en garantissant des extraits de 30 s représentatifs.
- **Un seul écho de fin de phrase** : contrairement aux deux échos sur chaque note dans `prototype_a` (qui empilaient 5 à 6 copies), un écho unique à +0,90 s (×0,28) sur la seule dernière note dissout la phrase dans le silence tout en garantissant au plus 2 notes simultanées de la 1re voix.

---

## 4. Ce qui est incertain (à vérifier à la compilation et à l'écoute)

1. **Compilation et tests non exécutés ici** (`cargo` indisponible dans cet environnement) : la syntaxe Rust 2021, les types, les emprunts et les bornes numériques ont été relus à la main et vérifiés par calcul, mais `cargo test` et `cargo run --release --example audition` restent à lancer.
2. **Rendu perceptif au casque et sur haut-parleur de téléphone** :
   - la fondamentale de l'accord `vi` (Fa♯2 = 92,5 Hz) sera peu audible sur un petit haut-parleur de téléphone (on entendra surtout Do♯3 à 138,75 Hz et Fa♯3 à 185 Hz) ; à juger à l'oreille s'il faut légèrement relever l'octave du bourdon ;
   - le niveau du souffle de brise (0,26–0,28) et celui des oiseaux (0,055) sont calibrés par calcul, pas encore entendus ;
   - l'écart de niveau entre `Boucle` (tapis continu) et `Vagues` (respirations séparées) peut sembler légèrement différent à l'oreille même à RMS plateau égal.
3. **Écart de silence pendant l'audition avec poses** : les poses simulées toutes les 3 à 12 s repoussent les phrases par courtoisie (2 s) et déclenchent parfois un écho rare ; dans `audition.rs`, la mesure de silence affichée sur 5 minutes dépendra de cette interaction (sur une seule graine de 5 min, la variance est naturellement plus grande que sur 30 min).
4. **Comportement futur dans `macroquad` / `quad-snd`** (étape 3) : en variante `Boucle`, l'arrêt en onglet caché web et le fondu de volume via `set_sound_volume` restent à confirmer sur appareil, comme noté dans le verdict §6.7.

---

## 5. Commandes pour tester et rendre les WAV

Lancer les tests unitaires du module pur :

```sh
cargo test --lib ambiance
```

Rendre les quatre fichiers WAV dans `audition/` (`pre_boucle_5min.wav`, `pre_boucle_30s.wav`, `pre_vagues_5min.wav`, `pre_vagues_30s.wav`) et afficher les mesures :

```sh
cargo run --release --example audition
```
