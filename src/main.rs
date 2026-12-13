use minifb::{Key, Window, WindowOptions};
use rand::rngs::SmallRng;
use rand::SeedableRng;

use random_pixel::{paint, random_position, random_step, stepped, Position, HEIGHT, WIDTH};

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
    let mut position: Position = random_position(&mut rng, WIDTH, HEIGHT);

    while window.is_open() && !window.is_key_down(Key::Escape) {
        position = stepped(position, random_step(&mut rng), WIDTH, HEIGHT);
        paint(&mut buffer, position, WIDTH);

        let _ = window.update_with_buffer(&buffer, WIDTH, HEIGHT);
    }
}
