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
}
