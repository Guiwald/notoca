# quad-snd 0.2.8, copié et corrigé pour Notoca

`quad-snd` est la bibliothèque audio de macroquad (auteur : Fedor Logachev, licence MIT/Apache-2.0, dépôt
<https://github.com/not-fl3/quad-snd>). Ce dossier en est une copie : la version 0.2.8 publiée sur crates.io,
commit `5043a949ce02bc2119cfb7fb804ebec75ff71447`. Seuls les exemples sont omis. `Cargo.toml` est celui du dépôt
d'origine (`Cargo.toml.orig` du paquet publié).

Le correctif vient de Bouchon !, qui a rencontré le même plantage (dépôt `Guiwald/bouchon`, commit `d47d96d`,
version 0.3.2). Il est repris tel quel, sans les changements de mixeur que Bouchon ! a faits ensuite pour sa
musique.

Le `Cargo.toml` de Notoca substitue cette copie à la version de crates.io par `[patch.crates-io]`. macroquad
continue de déclarer `quad-snd = "0.2"` : la version reste donc 0.2.8. Pour revenir à la version publiée, il
suffit de retirer la section `[patch.crates-io]` et ce dossier.

## Le plantage (Notoca 1.3.0)

Sous Android, juste après le démarrage du téléphone (ou de l'émulateur), le service audio n'est pas toujours
prêt : AudioFlinger refuse la piste (`createTrack_l(0): AudioFlinger could not create track, status: -22`), et
le `Realize` du lecteur OpenSL ES échoue. La 0.2.8 ne vérifie aucun résultat : la file de tampons reste nulle,
et le thread audio la déréférence (`opensles_snd.rs:309`, `RegisterCallback`). Le jeu s'arrête au lancement
(`SIGSEGV`, `null pointer dereference`, dans le thread de `quad_snd::snd::AudioContext::new`). Vu et reproduit
sur l'émulateur Android 17 le 02/12/2026.

## Ce qui change

Seuls `src/opensles_snd.rs` (le backend Android) et `src/mixer.rs` (une méthode ajoutée) diffèrent de la 0.2.8.

Défauts de la 0.2.8 :
- **Aucun résultat OpenSL ES n'est vérifié.** Si la sortie audio ne s'ouvre pas, le lecteur ou sa file de
  tampons reste un pointeur nul, et le thread audio le déréférence aussitôt.
- **Le thread audio panique quand l'`AudioContext` disparaît** (`rx1.recv().unwrap()` → `RecvError`). Avec
  `panic = "abort"`, tout le jeu s'arrête.
- `AudioContext::pause` et `resume` paniquent si le thread audio est mort.

Ce que fait le correctif :
- chaque appel est vérifié ; en cas d'échec, ce qui a été créé est détruit, un avertissement part dans le
  journal Android (étiquette `quad-snd`) et le thread continue **sans son** ;
- sans son, le thread vide la file du mixeur toutes les 500 ms (les sons chargés sont gardés, les lectures
  demandées sont oubliées) et retente d'ouvrir la sortie à chaque reprise de l'application ;
- quand l'`AudioContext` disparaît, le thread arrête et détruit le lecteur puis le moteur, et se termine ;
- `pause` et `resume` ignorent un thread audio arrêté.

Les autres plateformes (web, macOS, Linux, Windows) ne changent pas.
