use rand::Rng;

pub const WIDTH: usize = 800;
pub const HEIGHT: usize = 600;
pub const BACKGROUND: u32 = 0x1E_1E_28;
pub const PIXEL_COLOR: u32 = 0xFF_CC_00;

pub const JITTER_MAGNITUDE: f64 = 1.0;
pub const MAX_SPEED: f64 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub x: usize,
    pub y: usize,
}

pub fn random_position<R: Rng>(rng: &mut R, width: usize, height: usize) -> Position {
    Position {
        x: rng.gen_range(0..width),
        y: rng.gen_range(0..height),
    }
}

pub fn random_jitter<R: Rng>(rng: &mut R, magnitude: f64) -> f64 {
    rng.gen_range(-magnitude..=magnitude)
}

pub fn next_velocity(velocity: (f64, f64), jitter: (f64, f64)) -> (f64, f64) {
    (
        (velocity.0 + jitter.0).clamp(-MAX_SPEED, MAX_SPEED),
        (velocity.1 + jitter.1).clamp(-MAX_SPEED, MAX_SPEED),
    )
}

pub fn advanced(
    position: (f64, f64),
    velocity: (f64, f64),
    width: usize,
    height: usize,
) -> (f64, f64) {
    (
        (position.0 + velocity.0).rem_euclid(width as f64),
        (position.1 + velocity.1).rem_euclid(height as f64),
    )
}

pub fn pixel_position(position: (f64, f64)) -> Position {
    Position {
        x: position.0.floor() as usize,
        y: position.1.floor() as usize,
    }
}

pub fn paint(buffer: &mut [u32], position: Position, width: usize) {
    for pixel in buffer.iter_mut() {
        *pixel = BACKGROUND;
    }
    buffer[position.y * width + position.x] = PIXEL_COLOR;
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    #[test]
    fn position_is_always_inside_the_window() {
        let mut rng = rand::rngs::SmallRng::seed_from_u64(42);
        for _ in 0..10_000 {
            let pos = random_position(&mut rng, WIDTH, HEIGHT);
            assert!(pos.x < WIDTH, "x {} hors fenêtre", pos.x);
            assert!(pos.y < HEIGHT, "y {} hors fenêtre", pos.y);
        }
    }

    #[test]
    fn two_windows_sides_produce_the_whole_coordinate_range() {
        let mut rng = rand::rngs::SmallRng::seed_from_u64(7);
        let mut seen_x = [false; 8];
        for _ in 0..10_000 {
            let pos = random_position(&mut rng, 8, 8);
            seen_x[pos.x] = true;
        }
        assert!(seen_x.iter().all(|&seen| seen));
    }

    #[test]
    fn paint_clears_background_and_sets_the_pixel() {
        let mut buffer = vec![0u32; WIDTH * HEIGHT];
        let pos = Position { x: 123, y: 45 };
        paint(&mut buffer, pos, WIDTH);
        assert!(buffer.iter().filter(|&&p| p == BACKGROUND).count() == WIDTH * HEIGHT - 1);
        assert_eq!(buffer[pos.y * WIDTH + pos.x], PIXEL_COLOR);
    }

    #[test]
    fn jitter_stays_within_bounds_and_takes_both_signs() {
        let mut rng = rand::rngs::SmallRng::seed_from_u64(3);
        let mut positive = false;
        let mut negative = false;
        for _ in 0..1_000 {
            let value = random_jitter(&mut rng, JITTER_MAGNITUDE);
            assert!(
                (-JITTER_MAGNITUDE..=JITTER_MAGNITUDE).contains(&value),
                "bruit hors bornes : {value}"
            );
            positive |= value > 0.0;
            negative |= value < 0.0;
        }
        assert!(positive && negative, "le bruit doit tirer des deux signes");
    }

    #[test]
    fn velocity_is_capped_at_max_speed_in_both_directions() {
        assert_eq!(next_velocity((10.0, -10.0), (1.0, -1.0)), (MAX_SPEED, -MAX_SPEED));
        assert_eq!(next_velocity((1.0, -0.5), (0.5, 0.5)), (1.5, 0.0));
    }

    #[test]
    fn walk_stays_in_bounds_and_wraps_around_edges() {
        let mut rng = rand::rngs::SmallRng::seed_from_u64(11);
        let start = random_position(&mut rng, WIDTH, HEIGHT);
        let mut position = (start.x as f64, start.y as f64);
        let mut velocity = (0.0, 0.0);
        for _ in 0..100_000 {
            velocity = next_velocity(
                velocity,
                (
                    random_jitter(&mut rng, JITTER_MAGNITUDE),
                    random_jitter(&mut rng, JITTER_MAGNITUDE),
                ),
            );
            position = advanced(position, velocity, WIDTH, HEIGHT);
            let pos = pixel_position(position);
            assert!(pos.x < WIDTH && pos.y < HEIGHT, "position hors fenêtre : {pos:?}");
        }
        assert_eq!(advanced((0.0, 0.0), (-1.0, -1.0), 8, 8), (7.0, 7.0));
        assert_eq!(advanced((7.0, 7.0), (1.0, 1.0), 8, 8), (0.0, 0.0));
    }
}
