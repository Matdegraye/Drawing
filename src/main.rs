use minifb::{Key, Window, WindowOptions};
use rand::rngs::SmallRng;
use rand::SeedableRng;

use random_pixel::{
    advanced, blit, decode_icon, fade, next_velocity, pixel_position, random_jitter,
    random_position, scale_sprite, BACKGROUND, HEIGHT, ICON_PNG, ICON_SCALE, JITTER_MAGNITUDE,
    TRAIL_FADE, WIDTH,
};

fn main() {
    let (sprite, icon_width, icon_height) = match decode_icon(ICON_PNG) {
        Ok(icon) => icon,
        Err(err) => {
            eprintln!("Impossible de décoder l'icône : {err}");
            std::process::exit(1);
        }
    };
    let (sprite, icon_width, icon_height) =
        scale_sprite(&sprite, icon_width, icon_height, ICON_SCALE);

    let mut window = match Window::new(
        "Pixel aléatoire — Échap pour quitter",
        WIDTH,
        HEIGHT,
        WindowOptions::default(),
    ) {
        Ok(window) => window,
        Err(err) => {
            eprintln!("Impossible d'ouvrir la fenêtre : {err}");
            eprintln!("Cet environnement n'a pas d'écran ; lance le programme sur ta machine avec `cargo run`.");
            std::process::exit(1);
        }
    };
    #[allow(deprecated)]
    window.limit_update_rate(Some(std::time::Duration::from_micros(16_600)));

    let effective_width = WIDTH - icon_width + 1;
    let effective_height = HEIGHT - icon_height + 1;

    let mut rng = SmallRng::seed_from_u64(rand::random());
    let mut buffer = vec![BACKGROUND; WIDTH * HEIGHT];
    let start = random_position(&mut rng, effective_width, effective_height);
    let mut position: (f64, f64) = (start.x as f64, start.y as f64);
    let mut velocity: (f64, f64) = (0.0, 0.0);

    while window.is_open() && !window.is_key_down(Key::Escape) {
        velocity = next_velocity(
            velocity,
            (
                random_jitter(&mut rng, JITTER_MAGNITUDE),
                random_jitter(&mut rng, JITTER_MAGNITUDE),
            ),
        );
        position = advanced(position, velocity, effective_width, effective_height);
        fade(&mut buffer, TRAIL_FADE);
        blit(&mut buffer, &sprite, icon_width, icon_height, pixel_position(position));

        let _ = window.update_with_buffer(&buffer, WIDTH, HEIGHT);
    }
}
