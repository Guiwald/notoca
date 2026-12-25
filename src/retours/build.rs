// Retours — le commit du code, figé à la compilation, pour les versions construites à la main (module Retours).
//
// Ce fichier n'est pas compilé avec la création : le `build.rs` de l'hôte l'inclut (voir LISEZMOI.md). C'est
// facultatif : sans lui, seules les versions construites par GitHub Actions portent leur commit (`GITHUB_SHA`).
// Un hôte sans `build.rs` en crée un de deux lignes, chacune marquée en commentaire :
//
//   include!("src/retours/build.rs");
//   fn main() { retours_commit(); }
//
// Un hôte qui a déjà son `build.rs` y ajoute la ligne `include!` à la fin, et l'appel `retours_commit();` dans son
// `main`. Pas de `//!` ici : un fichier inclus par `include!` n'en accepte pas.

/// Pose `RETOURS_COMMIT` pour la compilation de la création : la valeur posée par la CI s'il y en a une, sinon le
/// commit de git, suivi de « -dirty » si des fichiers suivis ont changé.
fn retours_commit() {
    println!("cargo:rerun-if-env-changed=RETOURS_COMMIT");
    println!("cargo:rerun-if-env-changed=GITHUB_SHA");
    // Posé par la CI : il passe avant git (la CI réécrit souvent Cargo.toml, ce qui ferait croire à du code modifié).
    for var in ["RETOURS_COMMIT", "GITHUB_SHA"] {
        if let Ok(c) = std::env::var(var) {
            let c = c.trim();
            if !c.is_empty() {
                let c = if var == "GITHUB_SHA" { &c[..c.len().min(12)] } else { c };
                println!("cargo:rustc-env=RETOURS_COMMIT={c}");
                return;
            }
        }
    }
    let git = |args: &[&str]| -> Option<String> {
        let o = std::process::Command::new("git").args(args).output().ok().filter(|o| o.status.success())?;
        Some(String::from_utf8_lossy(&o.stdout).trim().to_string())
    };
    let commit = git(&["rev-parse", "--short=12", "HEAD"]).unwrap_or_default();
    // `--no-optional-locks` : sans lui, `git status` réécrit l'index pendant que ce script tourne, et l'index plus
    // récent que le script le ferait relancer à la compilation suivante.
    let sale = git(&["--no-optional-locks", "status", "--porcelain", "--untracked-files=no"]).is_some_and(|s| !s.is_empty());
    println!("cargo:rustc-env=RETOURS_COMMIT={commit}{}", if sale && !commit.is_empty() { "-dirty" } else { "" });
    // Ce qui change le commit ou l'état du code. Les chemins de git sont demandés à git : dans un worktree, `.git`
    // est un fichier, et HEAD, l'index et les branches sont ailleurs. Seuls les chemins qui existent sont donnés :
    // un chemin absent ferait relancer ce script à chaque compilation.
    let mut suivis = vec!["src".to_string(), "Cargo.toml".to_string()];
    for chemin in ["HEAD", "index", "refs/heads", "packed-refs"] {
        suivis.extend(git(&["rev-parse", "--git-path", chemin]));
    }
    for f in suivis {
        if std::path::Path::new(&f).exists() {
            println!("cargo:rerun-if-changed={f}");
        }
    }
}
