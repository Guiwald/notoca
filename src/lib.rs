//! Moteur du jeu, sans rendu : grilles, règles, solveurs, générateur.

pub mod ambiance;
pub mod backup;
pub mod calendrier;
pub mod campaign;
pub mod cartes;
pub mod chrono;
#[cfg(feature = "croix-essai")]
pub mod croix_essai;
pub mod daily;
pub mod exact;
pub mod game;
pub mod gen;
pub mod human;
pub mod palette;
pub mod progress;
pub mod puzzle;
pub mod rng;
pub mod secrets;
pub mod versions;
