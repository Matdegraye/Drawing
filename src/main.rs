use minifb::{Key, Window, WindowOptions};
use rand::rngs::SmallRng;
use rand::SeedableRng;

use random_pixel::{
    advanced, next_velocity, paint, pixel_position, random_jitter, random_position, HEIGHT,
    JITTER_MAGNITUDE, WIDTH,
};

fn main() {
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

    let mut rng = SmallRng::seed_from_u64(rand::random());
    let mut buffer = vec![0u32; WIDTH * HEIGHT];
    let start = random_position(&mut rng, WIDTH, HEIGHT);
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
        position = advanced(position, velocity, WIDTH, HEIGHT);
        paint(&mut buffer, pixel_position(position), WIDTH);

        let _ = window.update_with_buffer(&buffer, WIDTH, HEIGHT);
    }
}
