# Drawing — random_pixel

Affiche une fenêtre 800×600 dans laquelle une **icône de poisson-clown** (14×14,
embarquée dans le binaire) se déplace avec **inertie** : son vecteur de déplacement
à l'instant T2 est le vecteur qu'il avait entre T0 et T1, perturbé par un bruit
aléatoire symétrique `random(e)` et `random(f)` (avec `e` et `f` dans [0, 2],
valant ici 1.0), la vitesse étant plafonnée à 2 pixels par image. L'icône reste
entièrement visible et reboucle sur les bords. `Échap` ferme la fenêtre.

## Lancer

```bash
cargo run
```

## Tester

```bash
cargo test
```

## Structure

- `assets/clownfish-14x14.png` — icône affichée (embarquée via `include_bytes!`).
- `src/lib.rs` — logique testable : position initiale (`random_position`), bruit
  symétrique (`random_jitter`), vecteur d'inertie plafonné (`next_velocity`),
  déplacement avec rebouclage (`advanced`, `pixel_position`), décodage de l'icône
  (`decode_icon`) et affichage avec blending alpha (`blit`), plus 7 tests unitaires.
- `src/main.rs` — fenêtre (`minifb`) et boucle d'affichage à 60 fps.
