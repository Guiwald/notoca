# Notes — Ambiances par univers et soir du Pré (`src/ambiance.rs` et `examples/audition.rs`)

## 1. Ce qui a été fait

Seuls deux fichiers du dépôt ont été modifiés, sans aucune nouvelle dépendance ni modification d'autres modules :

- **`src/ambiance.rs`** :
  - passage à la variante **`Vagues`** comme base pour toutes les ambiances d'univers (zéro son bouclé : aucun son ne reste coincé dans un onglet caché), tout en conservant `Variante::Boucle` et les constructeurs existants dans l'API pour compatibilité ;
  - ajout de l'énumération `Univers::{Pre, Atelier, Flotte, Jardin}` et des constructeurs `Banque::pour(univers, soir)` et `Sequenceur::pour(univers, soir, graine)` ;
  - synthèse dédiée et profils de phrasé distincts pour les quatre univers de jour (**Le Pré**, **Atelier**, **Flotte**, **Jardin**) ainsi que pour la version du soir du Pré (**« la nuit dans le pré »**, 21 h à 9 h) ; les versions du soir des autres univers renvoient pour l'instant leur version de jour ;
  - extension complète des tests unitaires : déterminisme (banques + séquenceur + repli jour + plage horaire 21 h–9 h), proportion de silence (30 à 50 % sur les quatre univers de jour ; nettement plus élevée le soir du Pré), justesse dans la gamme pentatonique de chaque univers (220 Hz, 523,25 Hz et 225 Hz), budget mémoire ≤ 30 s, crête au moins 6 dB sous la pose de référence (`≤ 0,1575`), enveloppes propres sans clic ni dérive continue, pause, victoire, courtoisie/écho, exclusion de l'air de la grille en cours, variété des 5-grammes (> 85 %), polyphonie ≤ 2, et test spectral/timbral vérifiant que les quatre ambiances de jour (ainsi que le soir du Pré) diffèrent franchement entre elles.
- **`examples/audition.rs`** :
  - rendu des **cinq ambiances** (`pre_jour`, `pre_soir`, `atelier`, `flotte`, `jardin`), chacune en extrait de **30 s** (`audition/<nom>_30s.wav`) et en version complète de **3 min** (`audition/<nom>_3min.wav`) avec victoire d'une grille 8×8 à `t = 174 s` ;
  - poses simulées dans le timbre exact de chaque univers (identiques à `Audio::place` dans `src/sfx.rs` : corde pincée boisée pour le Pré, marimba pour l'Atelier, bip FM pour Flotte, bloc de bois pour le Jardin), espacées irrégulièrement de 7 à 15,5 s ;
  - vérification automatique et affichage détaillé + tableau de synthèse des mesures (durée et mémoire estimée de la banque en natif et web, crête de l'ambiance et écart en dB sous la pose de l'univers, RMS, composante continue, part de silence).

---

## 2. Choix musicaux par univers

Toutes les banques suivent la même organisation fixe de **13 sons** (2 vagues de bourdon I / vi, 8 notes pentatoniques de 1re voix, 3 textures ponctuelles), sans aucun son bouclé, accordées strictement sur la gamme pentatonique majeure issue de `Timbre.base`, avec des attaques de voix tenues ≥ 68 ms (vs 4 ms pour une pose) et un gain calibré pour rester au moins 6 dB sous les poses (crête attendue ~0,09 à 0,14).

| Ambiance | Gamme (`base`) | Durée banque (RAM natif / web) | Bourdons en vagues | 1re voix (8 notes) | Textures (3 sons) | Phrasé & silence visé |
|---|---|---|---|---|---|---|
| **Le Pré — jour** | La 220 Hz | 26,92 s (9,50 Mo / ~5,17 Mo) | Quinte grave (110 / 92,5 Hz) + brise 130–480 Hz (7,2 et 7,8 s) | Ocarina doux, Do♯4 à Fa♯5, attaque 90 ms, vibrato tardif | 3 petits oiseaux accordés | Quasi inchangé : arches organiques, ~41 % de silence |
| **Le Pré — soir** | La 220 Hz | 28,15 s (9,93 Mo / ~5,40 Mo) | Quinte nocturne plus sombre + brise grave 85–290 Hz (7,2 et 7,6 s), démarre sur `vi` | Flûte basse veloutée, Mi3 à La4 (une quinte/sixte plus grave), attaque 130 ms | 2 grillons doux (La7 3 520 Hz et Si7 3 951 Hz, se répondent) + 1 chouette lointaine (La4 → Fa♯4) | Plus lent (1,45 à 2,45 s entre notes), vagues plus espacées, ~54 % de silence |
| **Atelier** | Do 523,25 Hz | 27,08 s (9,55 Mo / ~5,20 Mo) | Orgue de bois et de verre sur Do3 et La2, sans vent, miroitement vitreux (7,0 et 7,4 s) | Orgue doux boisé-cristallin, Mi3 à La4 (**100 % sous les poses marimba ≥ 523 Hz**), sans vibrato, attaque 68 ms | 2 halos cristallins de verre (attaque 80 ms) + 1 discret trait de crayon filtré sur Sol5 | **Motifs qui s'emboîtent** : deux cellules géométriques de 2 ou 3 notes (translation, miroir ou inversion) séparées par une courte respiration, ~41 % de silence |
| **Flotte** | Do 523,25 Hz (= La mineur pentatonique) | 28,26 s (9,97 Mo / ~5,43 Mo) | Nappes synthétiques FM lentes : **La mineur cosmique** (La2 + Mi3 + Do4) ↔ **Sol suspendu** (Sol2 + Ré3 + La3), indice FM évolutif, dédoublement cosmique (7,6 et 8,0 s) | Onde FM spatiale planante, Mi3 à La4 (sous les bips de pose ≥ 523 Hz), attaque 115 ms, léger glissé, sous-octave chaude et **2 échos spatiaux intégrés** | 3 bips et balises FM lointains (télémétrie ascendante, triple écho pulsar, signal orbital descendant), attaque douce 20 ms | Dérive lente à grands intervalles, couleur mineure, écho spatial en fin de phrase, ~40 % de silence |
| **Jardin** | 225 Hz (+39 cents) | 28,24 s (9,96 Mo / ~5,42 Mo) | Ruisseau calme (520–2 100 Hz à remous lents) + bourdon grave de bol (112,5 et 94,6 Hz) (7,4 et 7,8 s) | **Bols chantants** résonants (168,75 à 450 Hz), attaque lente 95 ms et battement lent caractéristique (~1 Hz) | 2 gouttes d'eau (900 et 1 134 Hz) + 2 souffles aériens de flûte de bambou (674 et 450 Hz) | **Très aéré** : gestes courts de 2 à 4 bols espacés de 1,65 à 2,65 s, ~42 % de silence |

Notes complémentaires :
- Sur **Atelier** et **Flotte**, la base des poses étant aiguë (`523,25 Hz`), la 1re voix est placée intégralement en dessous (`Mi3` 165 Hz à `La4` 440 Hz) afin d'éviter toute confusion avec une pose.
- Sur **Le Pré — jour**, la banque et le phrasé de la variante `Vagues` d'étape 0 sont conservés quasi tels quels (seule la borne de grande pause est très légèrement ajustée de `20–40 s` à `17–33 s` afin de garantir que la part de silence reste solidement dans `30–50 %` sur toutes les graines).
- Sur **Jardin**, toutes les fréquences sans exception (bourdons, bols, gouttes, bambou) dérivent de `BASE_JARDIN = 225.0 Hz`.

---

## 3. API publique (`regions::ambiance`)

### Ajouts principaux
- **Constantes** : `SEUIL_CRETE_AMBIANCE` (`CRETE_POSE_REF * 0.5`), `HEURE_SOIR_DEBUT = 21`, `HEURE_SOIR_FIN = 9`.
- **`Univers`** : `Pre`, `Atelier`, `Flotte`, `Jardin`
  - `Univers::TOUS`
  - `id()` (`"pre"`, `"geo"`, `"flotte"`, `"jardin"`), `nom()`, `slug()`, `depuis_id(&str)`
  - `base_hz()`, `a_version_soir()`, `Univers::est_heure_soir(heure: u8)`
- **`VoixActives`** : ajout de `VoixActives::PREMIERE_SOIR`.
- **`Banque`** :
  - nouveaux champs publics : `univers: Univers`, `soir: bool`, `degre_voix1_min: i32` ;
  - `Banque::pour(univers: Univers, soir: bool) -> Self` (toujours en `Variante::Vagues`) ;
  - `memoire_natif_octets()`, `memoire_web_octets()`, `degre_voix1_max()` ;
  - `indice_voix1(degre)` s'adapte automatiquement à la tessiture de chaque univers.
- **`Sequenceur`** :
  - `Sequenceur::pour(univers: Univers, soir: bool, graine: u32) -> Self` ;
  - `Sequenceur::pour_avec_voix(univers: Univers, soir: bool, graine: u32, voix: VoixActives) -> Self` ;
  - `univers(&self) -> Univers`, `est_soir(&self) -> bool`.

### Compatibilité conservée
- `Variante::{Boucle, Vagues}`, `Banque::pre(variante)`, `Banque::construire(base_hz, variante)`, `Sequenceur::new(variante, graine)`, `Sequenceur::avec_voix(variante, graine, voix)` et `rendre_ambiance_seule(banque, secs, fps, graine)` fonctionnent toujours. `rendre_ambiance_seule` sélectionne automatiquement le séquenceur de `banque.univers` et `banque.soir`.

---

## 4. Ce qui est incertain (à vérifier à la compilation et à l'écoute)

1. **Compilation et exécution des tests non lancées ici** (`cargo` indisponible dans cet environnement) : la syntaxe Rust 2021, les types, les emprunts, la mesure spectrale et les bornes numériques ont été vérifiés à la main, mais restent à valider via :
   ```sh
   cargo test --lib ambiance
   cargo run --release --example audition
   ```
2. **Calibrage perceptif à l'oreille (casque et haut-parleur de téléphone)** :
   - **Grillons du Pré soir** (`3 520 Hz` et `3 951 Hz`, gain `0,028` / `0,024`) : volontairement très discrets pour éviter toute fatigue au casque ; à écouter pour juger s'ils sont assez audibles sur téléphone ou s'il faut les monter légèrement (~`0,035–0,040`).
   - **Chouette lointaine** (`440 → 370 Hz`, gain `0,068`) : le léger trémolo à `5,8 Hz` et la rondeur du hululement sont calibrés par calcul ; à vérifier à l'oreille.
   - **Eau du Jardin** (`520–2 100 Hz`, gain `0,19`) : à écouter pour s'assurer qu'elle évoque bien un petit ruisseau doux et non un souffle blanc au casque.
   - **Trait de crayon de l'Atelier** (`784 Hz`, Q 6) : très fin par construction ; à écouter pour voir s'il s'intègre bien aux halos de verre ou s'il gagne à être un peu plus présent.
   - **Nappes FM et bips de Flotte** : indice FM volontairement sage (`≤ 0,68` sur les nappes, `≤ 0,45` sur les balises) pour rester « rien d'agressif » ; si le propriétaire veut encore plus de couleur synthétique science-fiction, ces indices se montent facilement sans toucher à l'architecture.
3. **Mesure de silence sur 3 min avec poses (`audition.rs`) vs 30 min seules (`cargo test`)** : les tests unitaires mesurent le silence sur 30 min sans poses (cible 35–46 % pour les quatre jours, ~54 % pour le soir du Pré) ; sur 3 min dans `audition.rs`, la variance naturelle d'une seule graine plus les décalages de courtoisie (2 s) après chaque pose simulée peuvent déplacer la mesure affichée de quelques points.
4. **Intégration future dans le jeu** : les autres versions du soir (`Atelier`, `Flotte`, `Jardin`) sont prêtes dans l'API (`Banque::pour(u, true)`), mais renvoient pour l'instant la version de jour tant que leur couleur nocturne n'est pas composée.
