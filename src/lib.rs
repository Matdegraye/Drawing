use rand::Rng;

pub const WIDTH: usize = 800;
pub const HEIGHT: usize = 600;
pub const BACKGROUND: u32 = 0x1E_1E_28;
pub const PIXEL_COLOR: u32 = 0xFF_CC_00;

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

pub fn random_step<R: Rng>(rng: &mut R) -> (isize, isize) {
    match rng.gen_range(0..4) {
        0 => (1, 0),
        1 => (-1, 0),
        2 => (0, 1),
        _ => (0, -1),
    }
}

pub fn stepped(position: Position, step: (isize, isize), width: usize, height: usize) -> Position {
    Position {
        x: (position.x as isize + step.0).rem_euclid(width as isize) as usize,
        y: (position.y as isize + step.1).rem_euclid(height as isize) as usize,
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
    fn step_moves_exactly_one_cell_in_one_cardinal_direction() {
        let mut rng = rand::rngs::SmallRng::seed_from_u64(3);
        let mut directions = Vec::new();
        for _ in 0..1_000 {
            let (dx, dy) = random_step(&mut rng);
            assert!(dx.abs() + dy.abs() == 1, "pas invalide ({dx}, {dy})");
            directions.push((dx, dy));
        }
        for direction in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            assert!(directions.contains(&direction), "direction jamais tirée : {direction:?}");
        }
    }

    #[test]
    fn walk_stays_in_bounds_and_wraps_around_edges() {
        let mut rng = rand::rngs::SmallRng::seed_from_u64(11);
        let mut pos = random_position(&mut rng, 8, 8);
        for _ in 0..10_000 {
            pos = stepped(pos, random_step(&mut rng), 8, 8);
            assert!(pos.x < 8 && pos.y < 8, "position hors fenêtre : {pos:?}");
        }
        assert_eq!(
            stepped(Position { x: 0, y: 0 }, (-1, -1), 8, 8),
            Position { x: 7, y: 7 }
        );
        assert_eq!(
            stepped(Position { x: 7, y: 7 }, (1, 1), 8, 8),
            Position { x: 0, y: 0 }
        );
    }
}
