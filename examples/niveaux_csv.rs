//! La table des 200 niveaux à boîtes, telle que l'appli les embarque : une ligne par niveau, à relire dans un tableur.
//! `cargo run --release --example niveaux_csv > niveaux.csv`

use regions::campaign::{self, Skill};
use regions::human::{self, Tech};
use regions::versions;

fn technique(t: u8) -> &'static str {
    ["Voisines", "Complète", "Dernière place", "Confinement", "Étouffement", "Paire", "Triplet", "Quadruplet", "Impasse"][t as usize]
}

fn main() {
    println!(
        "campagne;niveau;taille;pièces par ligne;cavalier;normale score;normale technique;corsée score;corsée technique;ardue score;ardue technique;corsée / normale;ardue / normale;impasses normale;impasses corsée;impasses ardue;temps doré (s)"
    );
    let versions = versions::load();
    for (sk, nom) in [(Skill::Easy, "Facile"), (Skill::Medium, "Moyen"), (Skill::Hard, "Difficile"), (Skill::Expert, "Expert")] {
        for (i, (n, [c, a])) in campaign::load(sk).iter().zip(&versions[sk.index()]).enumerate() {
            let impasses = [n, c, a].map(|l| human::grade(&l.p.geom(), Tech::Contradiction).uses_of(Tech::Contradiction));
            let fois = |s: u32| format!("{:.2}", s as f32 / n.score as f32).replace('.', ",");
            println!(
                "{nom};{};{}×{};{};{};{};{};{};{};{};{};{};{};{};{};{};{}",
                i + 1,
                n.p.n,
                n.p.n,
                n.p.k,
                if n.p.knight { "oui" } else { "non" },
                n.score,
                technique(n.hardest),
                c.score,
                technique(c.hardest),
                a.score,
                technique(a.hardest),
                fois(c.score),
                fois(a.score),
                impasses[0],
                impasses[1],
                impasses[2],
                versions::temps_vise(sk, 2, a),
            );
        }
    }
}
