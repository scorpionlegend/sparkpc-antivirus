//! Procedural drawing of the app icon as RGBA pixels.
//!
//! Kept free of UI dependencies so both the app (window icon) and the build
//! script (executable icon) can use it.

/// How much the shield-and-check emblem is enlarged inside the icon tile.
/// The window icon is shown at taskbar sizes, where a larger emblem reads
/// better; the vector mark used in the window keeps its own proportions.
const EMBLEM_SCALE: f32 = 1.6;

/// RGBA pixels of the emblem: a green outlined shield with a check mark on a
/// dark navy rounded tile. Drawn procedurally so the app ships no image assets.
pub fn icon_rgba(size: usize) -> Vec<u8> {
    let mut out = vec![0u8; size * size * 4];
    let n = size as f32;
    for y in 0..size {
        for x in 0..size {
            // Coordinates in [-1, 1], y pointing down.
            let px = (x as f32 + 0.5) / n * 2.0 - 1.0;
            let py = (y as f32 + 0.5) / n * 2.0 - 1.0;
            let aa = 2.0 / n;

            // Rounded square tile, like the attached app icon.
            let sd = rounded_square_sd(px, py, 0.42);
            let coverage = smoothstep(0.0, -aa, sd);
            if coverage <= 0.0 {
                continue;
            }

            // Navy body, lighter at the top left, deep at the bottom right.
            let t = ((py + 1.0) / 2.0).clamp(0.0, 1.0);
            let light = ((1.0 - t) * 0.6 + (1.0 - (px + 1.0) / 2.0) * 0.4).clamp(0.0, 1.0);
            let mut col = [
                lerp_f(13.0, 38.0, light),
                lerp_f(20.0, 53.0, light),
                lerp_f(35.0, 84.0, light),
            ];
            // Bright rim along the top edge, dark contact edge at the bottom.
            let edge = -sd;
            let rim = smoothstep(0.04, 0.0, edge) * (1.0 - t).powf(1.5);
            for (c, target) in col.iter_mut().zip([96.0, 122.0, 168.0]) {
                *c += (target - *c) * rim * 0.3;
            }

            // Shield outline with a check, the emblem of the icon. It is drawn
            // at its unit size and then scaled up as a group, so it still reads
            // on the tiny taskbar icon.
            let ex = px / EMBLEM_SCALE;
            let ey = py / EMBLEM_SCALE;
            let eaa = aa / EMBLEM_SCALE;
            let edge = shield_edge(ex, ey);
            let ring = smoothstep(0.0, eaa, edge) * smoothstep(0.06 + eaa, 0.06, edge);
            let check = segment_dist(ex, ey, -0.095, 0.01, -0.02, 0.075)
                .min(segment_dist(ex, ey, -0.02, 0.075, 0.12, -0.075));
            let check_cov = smoothstep(0.05, 0.032, check);
            let glyph = ring.max(check_cov);
            if glyph > 0.0 {
                let st = ((ey + 0.33) / 0.68).clamp(0.0, 1.0);
                let gc = [
                    lerp_f(94.0, 18.0, st),
                    lerp_f(228.0, 158.0, st),
                    lerp_f(150.0, 84.0, st),
                ];
                for (c, s) in col.iter_mut().zip(gc) {
                    *c = lerp_f(*c, s, glyph);
                }
            }

            let i = (y * size + x) * 4;
            out[i] = col[0].clamp(0.0, 255.0) as u8;
            out[i + 1] = col[1].clamp(0.0, 255.0) as u8;
            out[i + 2] = col[2].clamp(0.0, 255.0) as u8;
            out[i + 3] = (coverage * 255.0) as u8;
        }
    }
    out
}

fn lerp_f(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    if edge0 == edge1 {
        return if x < edge0 { 0.0 } else { 1.0 };
    }
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Signed distance to a rounded square of half-size 1 (negative inside).
fn rounded_square_sd(x: f32, y: f32, radius: f32) -> f32 {
    let qx = x.abs() - (1.0 - radius);
    let qy = y.abs() - (1.0 - radius);
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    outside + qx.max(qy).min(0.0) - radius
}

/// Distance from (x, y) to the shield edge, positive inside the shield.
fn shield_edge(x: f32, y: f32) -> f32 {
    let top = -0.33;
    let bottom = 0.35;
    let half = 0.29;
    if y < top || y > bottom {
        return -1.0;
    }
    let t = (y - top) / (bottom - top);
    let shoulder = 0.42;
    let width = if t <= shoulder {
        half
    } else {
        let u = (t - shoulder) / (1.0 - shoulder);
        half * (1.0 - u * u).max(0.0).sqrt()
    };
    (width - x.abs()).min(y - top).min(bottom - y)
}

fn segment_dist(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let (abx, aby) = (bx - ax, by - ay);
    let (apx, apy) = (px - ax, py - ay);
    let len2 = abx * abx + aby * aby;
    let t = if len2 > 0.0 {
        ((apx * abx + apy * aby) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (dx, dy) = (apx - abx * t, apy - aby * t);
    (dx * dx + dy * dy).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_raster_is_a_shield_on_a_navy_tile() {
        let rgba = icon_rgba(64);
        assert_eq!(rgba.len(), 64 * 64 * 4);
        let px = |x: usize, y: usize| {
            let i = (y * 64 + x) * 4;
            [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
        };
        // Corners are transparent, the middle is opaque.
        assert_eq!(px(0, 0)[3], 0);
        assert_eq!(px(63, 0)[3], 0);
        assert_eq!(px(32, 32)[3], 255);
        // The tile is navy: blue is the strongest channel.
        let tile = px(10, 10);
        assert!(
            tile[2] > tile[1] && tile[1] > tile[0],
            "tile should be navy, got {tile:?}"
        );
        // The shield is an outline: green at its top stroke...
        let shield = px(32, 16);
        assert!(
            shield[1] > shield[0] && shield[1] > shield[2],
            "shield outline should be green, got {shield:?}"
        );
        // ...the check inside is green too...
        let check = px(31, 36);
        assert!(
            check[1] > check[0] && check[1] > check[2],
            "check mark should be green, got {check:?}"
        );
        // ...and the rest of the shield interior stays navy.
        let inner = px(32, 40);
        assert!(
            inner[2] > inner[1],
            "shield interior should stay navy, got {inner:?}"
        );
        // The tile is lit from the top: the upper edge is lighter than the lower one.
        assert!(px(32, 5)[2] > px(32, 58)[2]);
    }
}
