use rand::Rng;
use std::io::Cursor;

pub const WIDTH: usize = 800;
pub const HEIGHT: usize = 600;
pub const BACKGROUND: u32 = 0xFF_1E_1E_28;

pub const ICON_PNG: &[u8] = include_bytes!("../assets/clownfish-14x14.png");
pub const ICON_SCALE: usize = 3;

pub const JITTER_MAGNITUDE: f64 = 1.0;
pub const MAX_SPEED: f64 = 2.0;
pub const TRAIL_FADE: u32 = 8;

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

pub fn decode_icon(png_bytes: &[u8]) -> Result<(Vec<u32>, usize, usize), String> {
    let decoder = png::Decoder::new(Cursor::new(png_bytes));
    let mut reader = decoder.read_info().map_err(|err| err.to_string())?;
    let mut raw = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut raw).map_err(|err| err.to_string())?;
    if info.color_type != png::ColorType::Rgba {
        return Err(format!("type de couleur non géré : {:?}", info.color_type));
    }
    let pixels = raw[..info.buffer_size()]
        .chunks_exact(4)
        .map(|rgba| {
            ((rgba[3] as u32) << 24)
                | ((rgba[0] as u32) << 16)
                | ((rgba[1] as u32) << 8)
                | (rgba[2] as u32)
        })
        .collect();
    Ok((pixels, info.width as usize, info.height as usize))
}

pub fn scale_sprite(
    sprite: &[u32],
    sprite_width: usize,
    sprite_height: usize,
    factor: usize,
) -> (Vec<u32>, usize, usize) {
    let scaled = (0..sprite_height * factor)
        .flat_map(|y| {
            let sy = y / factor;
            (0..sprite_width * factor)
                .map(move |x| sprite[sy * sprite_width + x / factor])
                .collect::<Vec<u32>>()
        })
        .collect();
    (
        scaled,
        sprite_width * factor,
        sprite_height * factor,
    )
}

pub fn fade(buffer: &mut [u32], step: u32) {
    for pixel in buffer.iter_mut() {
        let current = *pixel;
        if current == BACKGROUND {
            continue;
        }
        let blend = |fg: i32, bg: i32| {
            let delta = fg - bg;
            (bg + (delta * (256 - step as i32)) / 256) as u32
        };
        let bg_r = ((BACKGROUND >> 16) & 0xFF) as i32;
        let bg_g = ((BACKGROUND >> 8) & 0xFF) as i32;
        let bg_b = (BACKGROUND & 0xFF) as i32;
        *pixel = 0xFF_00_00_00
            | (blend(((current >> 16) & 0xFF) as i32, bg_r) << 16)
            | (blend(((current >> 8) & 0xFF) as i32, bg_g) << 8)
            | blend((current & 0xFF) as i32, bg_b);
    }
}

pub fn blit(
    buffer: &mut [u32],
    sprite: &[u32],
    sprite_width: usize,
    sprite_height: usize,
    position: Position,
) {
    for sy in 0..sprite_height {
        for sx in 0..sprite_width {
            let color = sprite[sy * sprite_width + sx];
            let alpha = (color >> 24) as u32;
            if alpha == 0 {
                continue;
            }
            let dx = position.x + sx;
            let dy = position.y + sy;
            if dx >= WIDTH || dy >= HEIGHT {
                continue;
            }
            let target = &mut buffer[dy * WIDTH + dx];
            if alpha == 255 {
                *target = color | 0xFF_00_00_00;
            } else {
                let bg = *target;
                let blend = |fg: u32, bg: u32| (fg * alpha + bg * (255 - alpha)) / 255;
                let r = blend((color >> 16) & 0xFF, (bg >> 16) & 0xFF);
                let g = blend((color >> 8) & 0xFF, (bg >> 8) & 0xFF);
                let b = blend(color & 0xFF, bg & 0xFF);
                *target = 0xFF_00_00_00 | (r << 16) | (g << 8) | b;
            }
        }
    }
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
    fn icon_decodes_to_expected_dimensions_with_opaque_pixels() {
        let (sprite, width, height) = decode_icon(ICON_PNG).expect("décodage de l'icône");
        assert_eq!((width, height), (14, 14));
        assert_eq!(sprite.len(), 14 * 14);
        assert!(
            sprite.iter().any(|&pixel| pixel >> 24 == 255),
            "l'icône doit contenir des pixels opaques"
        );
    }

    #[test]
    fn blit_draws_every_visible_sprite_pixel_without_touching_the_rest() {
        let (sprite, icon_width, icon_height) = decode_icon(ICON_PNG).expect("décodage de l'icône");
        let mut buffer = vec![BACKGROUND; WIDTH * HEIGHT];
        buffer[0] = 0x12_34_56_78;
        blit(&mut buffer, &sprite, icon_width, icon_height, Position { x: 100, y: 50 });
        let expected = sprite.iter().filter(|&&pixel| pixel >> 24 > 0).count();
        let drawn = (1..buffer.len()).filter(|&i| buffer[i] != BACKGROUND).count();
        assert_eq!(drawn, expected);
        assert_eq!(buffer[0], 0x12_34_56_78);
        let first_opaque = sprite.iter().position(|&pixel| pixel >> 24 == 255).expect("pixel opaque");
        let sx = first_opaque % icon_width;
        let sy = first_opaque / icon_width;
        assert_eq!(
            buffer[(50 + sy) * WIDTH + 100 + sx],
            sprite[first_opaque] | 0xFF_00_00_00
        );
    }

    #[test]
    fn fade_pulls_pixels_toward_background_and_converges() {
        let mut buffer = vec![0xFF_00_00_FF; WIDTH * HEIGHT];
        fade(&mut buffer, TRAIL_FADE);
        let after_one = buffer[0];
        assert_ne!(after_one, 0xFF_00_00_FF);
        assert_ne!(after_one, BACKGROUND);
        for _ in 0..300 {
            fade(&mut buffer, TRAIL_FADE);
        }
        assert!(buffer.iter().all(|&pixel| pixel == BACKGROUND));
    }

    #[test]
    fn scale_sprite_duplicates_pixels_by_the_factor() {
        let sprite = vec![0xAA_BB_CC_DD, 0x11_22_33_44];
        let (scaled, width, height) = scale_sprite(&sprite, 1, 2, 2);
        assert_eq!((width, height), (2, 4));
        assert_eq!(scaled.len(), 8);
        assert_eq!(scaled[0], 0xAA_BB_CC_DD);
        assert_eq!(scaled[3], 0xAA_BB_CC_DD);
        assert_eq!(scaled[4], 0x11_22_33_44);
        assert_eq!(scaled[7], 0x11_22_33_44);
        let (icon, width, height) = {
            let (sprite, w, h) = decode_icon(ICON_PNG).expect("décodage de l'icône");
            scale_sprite(&sprite, w, h, ICON_SCALE)
        };
        assert_eq!((width, height), (14 * ICON_SCALE, 14 * ICON_SCALE));
        assert_eq!(icon.len(), width * height);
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
