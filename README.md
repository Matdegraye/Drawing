# Drawing — random_pixel

Affiche une fenêtre 800×600 dans laquelle une **icône de poisson-clown** (14×14,
agrandie ×3, soit 42×42, embarquée dans le binaire) se déplace avec **inertie** :
son vecteur de déplacement à l'instant T2 est le vecteur qu'il avait entre T0 et T1,
perturbé par un bruit aléatoire symétrique `random(e)` et `random(f)` (avec `e` et
`f` dans [0, 2], valant ici 1.0), la vitesse étant plafonnée à 2 pixels par image.
L'écran n'est plus effacé à chaque image : les positions précédentes **s'estompent
progressivement** vers le fond (`TRAIL_FADE` = 1/32 du chemin par image), ce qui
laisse une traînée derrière l'icône. L'icône reste entièrement visible et reboucle
sur les bords. `Échap` ferme la fenêtre.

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
  (`decode_icon`), agrandissement nearest-neighbor (`scale_sprite`), fondu de
  traînée (`fade`) et affichage avec blending alpha (`blit`), plus 9 tests unitaires.
- `src/main.rs` — fenêtre (`minifb`) et boucle d'affichage à 60 fps (fondu + blit).
