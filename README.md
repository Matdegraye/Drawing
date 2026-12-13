# Drawing — random_pixel

Affiche une fenêtre 800×600 dans laquelle un pixel orange **marche aléatoirement** :
à chaque image (60 fps), il avance d'une case vers le haut, le bas, la gauche ou la
droite, et reboucle sur les bords de la fenêtre. `Échap` ferme la fenêtre.

## Lancer

```bash
cargo run
```

## Tester

```bash
cargo test
```

## Structure

- `src/lib.rs` — logique testable : position initiale (`random_position`), pas de
  marche aléatoire (`random_step`), déplacement avec rebouclage (`stepped`) et
  peinture du buffer (`paint`), plus 5 tests unitaires.
- `src/main.rs` — fenêtre (`minifb`) et boucle d'affichage à 60 fps.
