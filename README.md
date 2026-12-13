# Drawing — random_pixel

Affiche une fenêtre 800×600 dans laquelle un pixel orange se déplace avec **inertie** :
son vecteur de déplacement à l'instant T2 est le vecteur qu'il avait entre T0 et T1,
perturbé par un bruit aléatoire symétrique `random(e)` et `random(f)` (avec `e` et
`f` dans [0, 2], valant ici 1.0), la vitesse étant plafonnée à 2 pixels par image.
Le pixel reboucle sur les bords de la fenêtre. `Échap` ferme la fenêtre.

## Lancer

```bash
cargo run
```

## Tester

```bash
cargo test
```

## Structure

- `src/lib.rs` — logique testable : position initiale (`random_position`), bruit
  symétrique (`random_jitter`), vecteur d'inertie plafonné (`next_velocity`),
  déplacement avec rebouclage (`advanced`, `pixel_position`) et peinture du
  buffer (`paint`), plus 6 tests unitaires.
- `src/main.rs` — fenêtre (`minifb`) et boucle d'affichage à 60 fps.
