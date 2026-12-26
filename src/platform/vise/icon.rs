use std::sync::OnceLock;

/// Antialiased 64x64 VN Stocks icon: crimson circular badge with a golden five-point star
/// and ascending market trend line — distinct from Pump & Dump's green-and-white capsule.
pub fn pixels() -> &'static [u8] {
    static DATA: OnceLock<Vec<u8>> = OnceLock::new();
    DATA.get_or_init(|| {
        let mut out = Vec::with_capacity(64 * 64 * 4);
        // Five-point star centered at (32.0, 26.5), outer radius 15.0, inner radius 5.8
        let star_cx = 32.0f32;
        let star_cy = 26.5f32;
        let mut star_pts = [(0.0f32, 0.0f32); 10];
        for i in 0..10 {
            let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
            let r = if i % 2 == 0 { 15.0 } else { 5.8 };
            star_pts[i] = (star_cx + r * angle.cos(), star_cy + r * angle.sin());
        }

        // Ascending market trend polyline in the lower band
        let trend = [
            (13.0f32, 50.0f32),
            (24.0, 44.0),
            (32.0, 47.0),
            (48.0, 36.0),
        ];

        for y in 0..64 {
            for x in 0..64 {
                let mut rgba = [0u32; 4];
                for sy in 0..4 {
                    for sx in 0..4 {
                        let u = x as f32 + (sx as f32 + 0.5) / 4.0;
                        let v = y as f32 + (sy as f32 + 0.5) / 4.0;
                        let dx = u - 32.0;
                        let dy = v - 32.0;
                        let r2 = dx * dx + dy * dy;
                        if r2 > 31.6 * 31.6 {
                            continue;
                        }

                        // Subtle radial crimson background (#DA251D top -> #9E1410 bottom)
                        let t = (v / 64.0).clamp(0.0, 1.0);
                        let mut color = [
                            (222.0 - 52.0 * t) as u32, // R
                            (38.0 - 16.0 * t) as u32,  // G
                            (30.0 - 12.0 * t) as u32,  // B
                        ];

                        // Subtle gold rim
                        if r2 > 29.2 * 29.2 {
                            color = [245, 200, 32];
                        }

                        // Five-point star in bright gold (#FFCD00)
                        if point_in_polygon(u, v, &star_pts) {
                            color = [255, 212, 24];
                        }

                        // Ascending white/gold trend line along bottom
                        if dist_to_polyline(u, v, &trend) <= 1.75 {
                            color = [255, 248, 220];
                        }

                        // Small dot at the peak of the trend line
                        let peak_dx = u - 48.0;
                        let peak_dy = v - 36.0;
                        if peak_dx * peak_dx + peak_dy * peak_dy <= 2.6 * 2.6 {
                            color = [255, 220, 64];
                        }

                        // Stored as BGRA premultiplied for GDI+ PARGB32 canvas::View::image
                        rgba[0] += color[2];
                        rgba[1] += color[1];
                        rgba[2] += color[0];
                        rgba[3] += 255;
                    }
                }
                out.extend(rgba.map(|a| (a / 16) as u8));
            }
        }
        out
    })
}

/// Unpremultiplied RGBA bytes for VISE GameUI image upload.
pub fn rgba() -> Vec<u8> {
    pixels()
        .chunks_exact(4)
        .flat_map(|p| {
            let a = p[3];
            let c = |i: usize| (p[i] as u32 * 255 / a.max(1) as u32).min(255) as u8;
            [c(2), c(1), c(0), a]
        })
        .collect()
}

fn point_in_polygon(px: f32, py: f32, pts: &[(f32, f32)]) -> bool {
    let mut inside = false;
    let mut j = pts.len() - 1;
    for i in 0..pts.len() {
        let (xi, yi) = pts[i];
        let (xj, yj) = pts[j];
        let intersects = ((yi > py) != (yj > py))
            && (px < (xj - xi) * (py - yi) / (yj - yi + 1e-6) + xi);
        if intersects {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn dist_to_polyline(px: f32, py: f32, pts: &[(f32, f32)]) -> f32 {
    let mut best = f32::INFINITY;
    for w in pts.windows(2) {
        let (ax, ay) = w[0];
        let (bx, by) = w[1];
        let abx = bx - ax;
        let aby = by - ay;
        let len2 = abx * abx + aby * aby;
        let t = if len2 > 0.0 {
            (((px - ax) * abx + (py - ay) * aby) / len2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let cx = ax + t * abx;
        let cy = ay + t * aby;
        let d = ((px - cx).powi(2) + (py - cy).powi(2)).sqrt();
        if d < best {
            best = d;
        }
    }
    best
}
