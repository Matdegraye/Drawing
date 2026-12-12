# random_pixel

Affiche une fenêtre 800×600 dans laquelle un pixel orange apparaît à des coordonnées
aléatoires, re-tirées environ 4 fois par seconde. `Échap` ferme la fenêtre.

## Lancer

```bash
cargo run
```

## Tester

```bash
cargo test
```

## Structure

- `src/lib.rs` — logique testable : tirage de position (`random_position`) et
  peinture du buffer (`paint`), plus 3 tests unitaires.
- `src/main.rs` — fenêtre (`minifb`), boucle d'affichage et cadence de re-tirage.
