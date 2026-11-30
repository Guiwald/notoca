# La Traversée : essai au générateur (étape 0 du plan)

Mesuré le 30/11/2026 sur un ordinateur, 10 fils, 40 s par profil : `cargo run --release --example traversee_trial 40`. Programme écrit par Gemini (`examples/traversee_trial.rs`), compilé et lancé ici.

**Conclusion** : tous les profils passent le critère du verdict (§6, étape 0 : au moins 60 grilles par heure). Les plus rares sont la Porte 11×11 (environ 15 grilles par minute) et l'Ardue « Quadruplet exigé » (environ 35 par minute) : à générer d'avance, comme Lucifer. Les réserves pèsent de 230 à 345 Ko. Le Papier reste lisible : une pièce fausse se voit toujours avant le Quadruplet, sans Impasse. Les micro-études 5×5 et 6×6 ne servent qu'au Confinement et à l'Étouffement (le verdict l'avait vu). Rien n'empêche l'étape 1, le prototype.

# Essai au générateur — La Traversée (étape 0)

- Paramètres : **40 s par profil**, **10 fils**, objectif **60 grilles / profil** (< 1 h).

## 1. Profils de la Traversée (Repos, Grille, Pacte, Ardue, Gardien)

| Profil | Crans | Case | Règles | Essais | Bons | Bons/min (10 fils) | Score essais (p10/p50/p90) | Score bons (p10/p50/p90) | Octets/grille | 60 grilles |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| `repos-c1` | 1 | Repos | 5×5–6×6, ≤ Confinement, score 5–22 | 403920 | 403920 | 603754 | 5/8/12 | 5/8/12 | 127 | < 1 s |
| `repos-c2-c4` | 2–4 | Repos | 6×6–7×7, ≤ Étouffement, score 15–35 | 134041 | 102190 | 153107 | 16/26/40 | 16/24/34 | 144 | < 1 s |
| `repos-c5` | 5 | Repos | 7×7, ≤ Étouffement, score 20–45 | 57374 | 46992 | 70412 | 21/31/46 | 21/30/42 | 152 | < 1 s |
| `repos-c6-c10` | 6–10 | Repos | 8×8, ≤ Paire, score 35–65 | 8294 | 5908 | 8817 | 32/49/67 | 37/48/63 | 170 | < 1 s |
| `grille-c1` | 1 | Grille | 6×6–7×7, ≤ Étouffement, score 15–45 | 36590 | 32918 | 49228 | 16/26/44 | 17/26/39 | 143 | < 1 s |
| `grille-c2-c3` | 2–3 | Grille | 7×7–8×8, ≤ Paire, score 30–65 | 12139 | 9492 | 14152 | 29/43/66 | 32/43/60 | 161 | < 1 s |
| `grille-c4-c5` | 4–5 | Grille | 8×8–9×9, ≤ Paire, score 50–90 | 8214 | 5579 | 8311 | 33/58/82 | 52/64/82 | 181 | < 1 s |
| `grille-c6-c10` | 6–10 | Grille (« ? ») | 10×10, ≤ Triplet, score 75–125 | 1158 | 594 | 865 | 44/75/101 | 77/88/108 | 213 | 4 s |
| `pacte-c1` | 1 | Pacte | 7×7, Confinement..Étouffement, score 20–45 | 36171 | 29621 | 44348 | 21/31/46 | 21/30/42 | 152 | < 1 s |
| `pacte-c2-c4` | 2–4 | Pacte | 8×8, Étouffement..Paire, score 40–75 | 20834 | 15068 | 22548 | 31/51/75 | 42/54/71 | 170 | < 1 s |
| `pacte-c5` | 5 | Pacte | 9×9, Étouffement..Paire, score 55–95 | 2253 | 1453 | 2161 | 37/62/86 | 57/68/86 | 190 | 2 s |
| `pacte-c6-c10` | 6–10 | Pacte | 10×10, Paire..Triplet, score 80–130 | 402 | 184 | 259 | 46/78/103 | 82/92/110 | 213 | 14 s |
| `ardue-c1` | 1 | Ardue | 6×6–7×7, Étouffement exigé, score 22–50 | 31757 | 26927 | 40322 | 22/32/49 | 23/32/46 | 143 | < 1 s |
| `ardue-c2-c4` | 2–4 | Ardue | 8×8, Paire exigée, score 40–75 | 8071 | 3891 | 5825 | 32/52/75 | 43/57/72 | 170 | < 1 s |
| `ardue-c5` | 5 | Ardue | 9×9, Triplet exigé, score 60–110 | 2374 | 483 | 719 | 38/66/90 | 64/77/96 | 190 | 5 s |
| `ardue-c6-c7` | 6–7 | Ardue | 10×10, Triplet..Quadruplet, score 85–135 | 527 | 103 | 152 | 45/77/101 | 86/95/113 | 213 | 24 s |
| `ardue-c8-c10` ⚗ | 8–10 | Ardue | 10×10, Quadruplet exigé, score 90–150 | 570 | 24 | 35.1 | 43/74/104 | 94/99/121 | 214 | 1.7 min |
| `gardien-c1-conf-x2-6` ⚗ | 1 (G.I) | Gardien | 6×6, Confinement ×2 exigé, score 12–35 | 32720 | 21811 | 32690 | 8/12/14 | 12/14/16 | 135 | < 1 s |
| `gardien-c1-etouf-x2-7` ⚗ | 1–3 (G.II/III) | Gardien | 7×7, Étouffement ×2 exigé, score 22–55 | 13847 | 12212 | 18284 | 22/32/50 | 24/33/48 | 152 | < 1 s |
| `gardien-c2-paire-x2-8` ⚗ | 2–4 (G.III) | Gardien | 8×8, Paire ×2 exigée, score 40–85 | 6979 | 1671 | 2499 | 31/51/76 | 48/65/81 | 170 | 1 s |
| `gardien-c5-triplet-x2-9` ⚗ | 5 (var. ⚗) | Gardien | 9×9, Triplet ×2 exigé, score 80–140 | 1595 | 37 | 55.0 | 38/68/94 | 82/90/103 | 190 | 1.1 min |
| `gardien-c3-x2-8` | 3–10 (G.I) | Gardien | 8×8 ×2, ≤ Paire, score ≤ 60 | 47209 | 6367 | 9534 | 57/81/101 | 41/53/59 | 193 | < 1 s |
| `gardien-c4-cavalier-9` | 4–10 (G.II) | Gardien | 9×9 🦔, ≤ Paire, score ≤ 70 | 16809 | 3100 | 4632 | 55/108/143 | 27/53/68 | 189 | < 1 s |
| `gardien-c5-epreuve-9` | 5–6 (G.III) | Gardien | 9×9, Triplet exigé, score 100–120 | 2278 | 50 | 74.7 | 37/69/93 | 100/104/116 | 191 | 48 s |
| `gardien-c7-tour-11` | 7 (G.III) | Gardien | 11×11, ≤ Triplet, score ≤ 130 | 118 | 118 | 110 | 19/44/72 | 19/44/72 | 239 | 33 s |
| `gardien-c8-porte-11` | 8–10 (G.III) | Gardien | 11×11, Impasse exigée | 124 | 12 | 14.5 | 23/46/83 | 71/132/181 | 240 | 4.1 min |

## 2. Profils Étude et rendement des études (arrêt à la pièce suivante, technique ≤ cible)

| Profil | Crans | Technique | Taille | Essais | T présente | Études valides | Bons/min (10 fils) | Rendement (valides/prés.) | Pas pondérés (p50/p90) | Pièces rest. (p50) | Score bons (p10/p50/p90) | Octets/grille | 60 grilles |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `etude-c1-conf-5` ⚗ | 1+ | Confinement | 5×5 | 1156377 | 984538 (85.1 %) | 347144 | 520252 | 35.3 % | 3/4 | 5 | 7/9/17 | 120 | < 1 s |
| `etude-c1-conf-6` ⚗ | 1+ | Confinement | 6×6 | 357011 | 324903 (91.0 %) | 133489 | 200087 | 41.1 % | 3/5 | 5 | 8/14/24 | 135 | < 1 s |
| `etude-c1-etouf-6` ⚗ | 1+ | Étouffement | 6×6 | 351181 | 257865 (73.4 %) | 215012 | 322287 | 83.4 % | 4/10 | 5 | 14/23/37 | 135 | < 1 s |
| `etude-c2-paire-8` | 2+ | Paire | 8×8 | 35412 | 11047 (31.2 %) | 9423 | 14106 | 85.3 % | 3/8 | 7 | 32/47/69 | 170 | < 1 s |
| `etude-c5-triplet-9` | 5+ | Triplet | 9×9 | 6808 | 719 (10.6 %) | 570 | 854 | 79.3 % | 2/8 | 9 | 39/57/85 | 190 | 4 s |
| `etude-c6-quad-10` ⚗ | 6+ | Quadruplet | 10×10 | 1502 | 55 (3.7 %) | 45 | 66.3 | 81.8 % | 2/8 | 10 | 48/62/108 | 213 | 54 s |
| `etude-c8-impasse-11` | 8+ | Impasse | 11×11 | 154 | 15 (9.7 %) | 15 | 18.5 | 100.0 % | 2/6 | 8 | 88/124/189 | 240 | 3.2 min |

## 3. Référence : rendement des études sur les 530 grilles embarquées (verdict §2.2)

| Technique | Présente | Études valides | Rendement (valides/prés.) | Pas pondérés (p50/p90) | Pièces rest. (p50) | Octets/grille |
|---|---:|---:|---:|---:|---:|---:|
| Confinement | 504 (95.1 %) | 76 | 15.1 % | 3/6 | 7 | 180 |
| Étouffement | 498 (94.0 %) | 183 | 36.7 % | 9/16 | 7 | 183 |
| Paire | 325 (61.3 %) | 204 | 62.8 % | 4/17 | 9 | 207 |
| Triplet | 146 (27.5 %) | 89 | 61.0 % | 6/14 | 10 | 221 |
| Quadruplet | 92 (17.4 %) | 47 | 51.1 % | 5/13 | 10 | 231 |
| Impasse | 161 (30.4 %) | 161 | 100.0 % | 7/17 | 11 | 241 |

## 4. Poids estimé des réserves (60 grilles par profil, format JSON `Level`)

| Ensemble | Profils | Grilles | Poids moyen / grille | Taille totale estimée |
|---|---:|---:|---:|---:|
| Tous les profils mesurés | 33 | 1980 | 177 o | 344.6 Ko |
| Sans profils Pacte séparés (Pacte tiré de Grille) | 29 | 1740 | 177 o | 301.9 Ko |
| Hors Études (Études tirées des réserves) | 26 | 1560 | 179 o | 273.6 Ko |
| Hors Pacte séparés et hors Études (noyau minimal) | 22 | 1320 | 178 o | 230.9 Ko |

Critère étape 0 (≥ 60 grilles/h, soit ≥ 1,0 grille/min sur 10 fils) : **tous les profils mesurés passent**.

## 5. Queue du Papier (sondage sur les gardiens, 3 poses fausses légales / grille)

| Profil gardien | Grilles | Sondages | Casse ≤ Dern. cases | Casse ≤ Quad | Invisible sans Impasse | Pas pondérés (p50/p90) |
|---|---:|---:|---:|---:|---:|---:|
| `gardien-c1-conf-x2-6` ⚗ | 40 | 120 | 95.8 % | 100.0 % | 0.0 % | 0/2 |
| `gardien-c1-etouf-x2-7` ⚗ | 40 | 120 | 82.5 % | 100.0 % | 0.0 % | 1/5 |
| `gardien-c2-paire-x2-8` ⚗ | 40 | 120 | 62.5 % | 100.0 % | 0.0 % | 2/7 |
| `gardien-c5-triplet-x2-9` ⚗ | 32 | 96 | 53.1 % | 100.0 % | 0.0 % | 4/10 |
| `gardien-c3-x2-8` | 40 | 120 | 56.7 % | 100.0 % | 0.0 % | 1/10 |
| `gardien-c4-cavalier-9` | 40 | 120 | 80.0 % | 100.0 % | 0.0 % | 1/7 |
| `gardien-c5-epreuve-9` | 40 | 120 | 51.7 % | 100.0 % | 0.0 % | 3/11 |
| `gardien-c7-tour-11` | 40 | 120 | 66.7 % | 100.0 % | 0.0 % | 2/8 |
| `gardien-c8-porte-11` | 12 | 36 | 44.4 % | 100.0 % | 0.0 % | 4/13 |
