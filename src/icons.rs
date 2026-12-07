//! The orb icon: flat colors, ring + dark gap + core + one highlight. Flat shapes stay
//! sharp at 16-32 px (gradients and glow blur at that size). Rasterized at runtime so the
//! tray, window and in-app orbs share one definition.

pub type Rgb = [u8; 3];

#[derive(Clone, Copy)]
pub struct Palette {
    pub ring: Rgb,
    pub core: Rgb,
    pub spot: Rgb,
}

pub const CANVAS: Rgb = [5, 6, 15];

/// Frost-blue orb when protecting, dim blue-gray when paused.
pub fn palette(active: bool) -> Palette {
    if active {
        Palette { ring: [194, 204, 255], core: [152, 192, 239], spot: [216, 236, 248] }
    } else {
        Palette { ring: [129, 137, 155], core: [110, 118, 136], spot: [150, 158, 176] }
    }
}

// Geometry in a unit square (the Python/PIL original used a 512 grid).
pub const R_OUT: f32 = 0.4766; // (256 - 12) / 512
pub const R_RING_IN: f32 = 0.375; // minus a 52/512 ring
pub const R_CORE: f32 = 0.325;
pub const R_SPOT: f32 = 0.105;

/// RGBA pixels (straight alpha), `size` x `size`, 4x4 supersampled.
pub fn render(active: bool, size: u32) -> Vec<u8> {
    let pal = palette(active);
    let spot_c = (0.5 - R_CORE * 0.38, 0.5 - R_CORE * 0.42);
    let n = 4u32;
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    for py in 0..size {
        for px in 0..size {
            let (mut r, mut g, mut b, mut a) = (0f32, 0f32, 0f32, 0f32);
            for sy in 0..n {
                for sx in 0..n {
                    let x = (px as f32 + (sx as f32 + 0.5) / n as f32) / size as f32;
                    let y = (py as f32 + (sy as f32 + 0.5) / n as f32) / size as f32;
                    let d = ((x - 0.5).powi(2) + (y - 0.5).powi(2)).sqrt();
                    let ds = ((x - spot_c.0).powi(2) + (y - spot_c.1).powi(2)).sqrt();
                    let col = if d > R_OUT {
                        continue;
                    } else if ds <= R_SPOT && d <= R_CORE {
                        pal.spot
                    } else if d <= R_CORE {
                        pal.core
                    } else if d >= R_RING_IN {
                        pal.ring
                    } else {
                        CANVAS
                    };
                    r += col[0] as f32;
                    g += col[1] as f32;
                    b += col[2] as f32;
                    a += 1.0;
                }
            }
            if a == 0.0 {
                out.extend_from_slice(&[0, 0, 0, 0]);
            } else {
                let total = (n * n) as f32;
                out.extend_from_slice(&[(r / a) as u8, (g / a) as u8, (b / a) as u8, (a / total * 255.0) as u8]);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_has_the_requested_size_and_transparent_corners() {
        let px = render(true, 32);
        assert_eq!(px.len(), 32 * 32 * 4);
        assert_eq!(px[3], 0, "top-left corner must be transparent");
        let center = (16 * 32 + 16) * 4;
        assert_eq!(px[center + 3], 255, "center must be opaque");
    }

    #[test]
    fn active_and_paused_look_different() {
        assert_ne!(palette(true).core, palette(false).core);
        assert_ne!(render(true, 16), render(false, 16));
    }
}
