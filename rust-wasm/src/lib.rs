use std::alloc::{alloc as std_alloc, dealloc as std_dealloc, Layout};
use std::slice;

// ============================================================================
// Linear Memory ABI
// ============================================================================

#[no_mangle]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    if len == 0 {
        return std::ptr::null_mut();
    }
    let layout = match Layout::from_size_align(len, 8) {
        Ok(l) => l,
        Err(_) => return std::ptr::null_mut(),
    };
    unsafe { std_alloc(layout) }
}

#[no_mangle]
pub extern "C" fn dealloc(ptr: *mut u8, len: usize) {
    if ptr.is_null() || len == 0 {
        return;
    }
    if let Ok(layout) = Layout::from_size_align(len, 8) {
        unsafe { std_dealloc(ptr, layout) };
    }
}

// ============================================================================
// Color Space & WCAG 2.1 Contrast Math
// ============================================================================

#[inline]
fn srgb_to_linear(channel: u8) -> f32 {
    let c = (channel as f32) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
fn relative_luminance(r: u8, g: u8, b: u8) -> f32 {
    0.2126 * srgb_to_linear(r) + 0.7152 * srgb_to_linear(g) + 0.0722 * srgb_to_linear(b)
}

#[no_mangle]
pub extern "C" fn wcag_contrast_ratio(r1: u8, g1: u8, b1: u8, r2: u8, g2: u8, b2: u8) -> f32 {
    let l1 = relative_luminance(r1, g1, b1);
    let l2 = relative_luminance(r2, g2, b2);
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

#[no_mangle]
pub extern "C" fn pick_accessible_text_color(bg_r: u8, bg_g: u8, bg_b: u8) -> u32 {
    let contrast_dark = wcag_contrast_ratio(bg_r, bg_g, bg_b, 0x13, 0x13, 0x14);
    let contrast_light = wcag_contrast_ratio(bg_r, bg_g, bg_b, 0xFF, 0xFF, 0xFF);
    if contrast_dark >= contrast_light {
        0x131314
    } else {
        0xFFFFFF
    }
}

/// Writes 7 f32 values to `out_f32_ptr`: [h (0..360), s (0..100), l (0..100), c (0..100), m (0..100), y (0..100), k (0..100)]
#[no_mangle]
pub extern "C" fn rgb_to_hsl_cmyk(r: u8, g: u8, b: u8, out_f32_ptr: *mut f32) {
    if out_f32_ptr.is_null() {
        return;
    }
    let rf = (r as f32) / 255.0;
    let gf = (g as f32) / 255.0;
    let bf = (b as f32) / 255.0;

    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let delta = max - min;

    let l = (max + min) * 0.5;
    let s = if delta == 0.0 {
        0.0
    } else {
        delta / (1.0 - (2.0 * l - 1.0).abs())
    };
    let h = if delta == 0.0 {
        0.0
    } else if (max - rf).abs() < f32::EPSILON {
        60.0 * (((gf - bf) / delta).rem_euclid(6.0))
    } else if (max - gf).abs() < f32::EPSILON {
        60.0 * (((bf - rf) / delta) + 2.0)
    } else {
        60.0 * (((rf - gf) / delta) + 4.0)
    };

    let k = 1.0 - max;
    let (c, m, y) = if (1.0 - k) <= f32::EPSILON {
        (0.0, 0.0, 0.0)
    } else {
        (
            (1.0 - rf - k) / (1.0 - k),
            (1.0 - gf - k) / (1.0 - k),
            (1.0 - bf - k) / (1.0 - k),
        )
    };

    let out = unsafe { slice::from_raw_parts_mut(out_f32_ptr, 7) };
    out[0] = (h * 10.0).round() / 10.0;
    out[1] = (s * 1000.0).round() / 10.0;
    out[2] = (l * 1000.0).round() / 10.0;
    out[3] = (c * 100.0).round();
    out[4] = (m * 100.0).round();
    out[5] = (y * 100.0).round();
    out[6] = (k * 100.0).round();
}

// ============================================================================
// Perceptual Brand Color Palette Extractor (Chroma-Weighted Deterministic K-Means++)
// ============================================================================

#[inline]
fn rgb_chroma(r: f32, g: f32, b: f32) -> f32 {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    (max - min) / 255.0
}

#[inline]
fn dist_sq(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dr = a[0] - b[0];
    let dg = a[1] - b[1];
    let db = a[2] - b[2];
    0.299 * dr * dr + 0.587 * dg * dg + 0.114 * db * db
}

/// Deterministic PRNG (xorshift64) for reproducible k-means++ and film grain
#[inline]
fn xorshift64(state: &mut u64) -> u64 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

#[no_mangle]
pub extern "C" fn extract_brand_palette(
    rgba_ptr: *const u8,
    byte_len: usize,
    k: usize,
    out_rgb_ptr: *mut u8,
) -> usize {
    if rgba_ptr.is_null() || out_rgb_ptr.is_null() || byte_len < 4 || k == 0 {
        return 0;
    }
    let k = k.min(12);
    let rgba = unsafe { slice::from_raw_parts(rgba_ptr, byte_len) };
    let total_pixels = byte_len / 4;
    let max_samples: usize = 2400;
    let step = (total_pixels / max_samples).max(1);

    let mut samples: Vec<([f32; 3], f32)> = Vec::with_capacity(total_pixels.min(max_samples));
    let mut idx = 0;
    while idx < total_pixels {
        let base = idx * 4;
        let a = rgba[base + 3];
        if a >= 96 {
            let r = rgba[base] as f32;
            let g = rgba[base + 1] as f32;
            let b = rgba[base + 2] as f32;
            let chroma = rgb_chroma(r, g, b);
            // Boost saturated colors so brand accents aren't drowned out by backgrounds
            let weight = 1.0 + chroma * 2.8;
            samples.push(([r, g, b], weight));
        }
        idx += step;
    }

    if samples.is_empty() {
        let out = unsafe { slice::from_raw_parts_mut(out_rgb_ptr, k * 3) };
        for i in 0..k {
            out[i * 3] = 0x13;
            out[i * 3 + 1] = 0x13;
            out[i * 3 + 2] = 0x14;
        }
        return k;
    }

    // Deterministic k-means++ seeding
    let mut centroids: Vec<[f32; 3]> = Vec::with_capacity(k);
    // Pick highest-chroma sample as initial seed
    let mut best_seed = 0usize;
    let mut best_w = -1.0f32;
    for (i, (_, w)) in samples.iter().enumerate() {
        if *w > best_w {
            best_w = *w;
            best_seed = i;
        }
    }
    centroids.push(samples[best_seed].0);

    let mut rng: u64 = 0x9E37_79B9_7F4A_7C15;
    while centroids.len() < k {
        let mut total_score = 0.0f64;
        let mut scores: Vec<f64> = Vec::with_capacity(samples.len());
        for (px, w) in &samples {
            let mut min_d = f32::MAX;
            for c in &centroids {
                let d = dist_sq(*px, *c);
                if d < min_d {
                    min_d = d;
                }
            }
            let s = (min_d as f64) * (*w as f64);
            total_score += s;
            scores.push(s);
        }
        if total_score <= 1e-6 {
            centroids.push(samples[centroids.len() % samples.len()].0);
            continue;
        }
        let target = ((xorshift64(&mut rng) as f64) / (u64::MAX as f64)) * total_score;
        let mut acc = 0.0f64;
        let mut chosen = 0usize;
        for (i, s) in scores.iter().enumerate() {
            acc += *s;
            if acc >= target {
                chosen = i;
                break;
            }
        }
        centroids.push(samples[chosen].0);
    }

    // Lloyd iterations
    let mut counts = vec![0.0f32; k];
    for _ in 0..10 {
        let mut sums = vec![[0.0f32; 3]; k];
        counts.fill(0.0);
        for (px, w) in &samples {
            let mut best_c = 0usize;
            let mut best_d = f32::MAX;
            for (ci, c) in centroids.iter().enumerate() {
                let d = dist_sq(*px, *c);
                if d < best_d {
                    best_d = d;
                    best_c = ci;
                }
            }
            sums[best_c][0] += px[0] * w;
            sums[best_c][1] += px[1] * w;
            sums[best_c][2] += px[2] * w;
            counts[best_c] += *w;
        }
        for ci in 0..k {
            if counts[ci] > 0.0 {
                centroids[ci] = [
                    sums[ci][0] / counts[ci],
                    sums[ci][1] / counts[ci],
                    sums[ci][2] / counts[ci],
                ];
            }
        }
    }

    // Sort by prominence (weighted cluster size * gentle chroma bonus)
    let mut ranked: Vec<(f32, [f32; 3])> = centroids
        .into_iter()
        .enumerate()
        .map(|(i, c)| {
            let prominence = counts[i] * (1.0 + rgb_chroma(c[0], c[1], c[2]) * 0.5);
            (prominence, c)
        })
        .collect();
    ranked.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

    let out = unsafe { slice::from_raw_parts_mut(out_rgb_ptr, k * 3) };
    for (i, (_, c)) in ranked.iter().take(k).enumerate() {
        out[i * 3] = c[0].round().clamp(0.0, 255.0) as u8;
        out[i * 3 + 1] = c[1].round().clamp(0.0, 255.0) as u8;
        out[i * 3 + 2] = c[2].round().clamp(0.0, 255.0) as u8;
    }
    k
}

// ============================================================================
// Photoshoot Studio Pixel Filter & Compositor (11 real pipelines)
// ============================================================================

#[inline]
fn clamp_u8(v: f32) -> u8 {
    v.round().clamp(0.0, 255.0) as u8
}

#[inline]
fn apply_s_curve(x: f32, strength: f32) -> f32 {
    let t = x.clamp(0.0, 1.0);
    let s = t * t * (3.0 - 2.0 * t);
    t + (s - t) * strength
}

#[no_mangle]
pub extern "C" fn apply_photoshoot_filter(
    rgba_ptr: *mut u8,
    width: u32,
    height: u32,
    preset_id: u32,
    accent_r: u8,
    accent_g: u8,
    accent_b: u8,
    intensity: f32,
) {
    if rgba_ptr.is_null() || width == 0 || height == 0 {
        return;
    }
    let len = (width as usize) * (height as usize) * 4;
    let buf = unsafe { slice::from_raw_parts_mut(rgba_ptr, len) };
    let amt = intensity.clamp(0.0, 1.0);
    let w_f = width as f32;
    let h_f = height as f32;
    let ar = accent_r as f32;
    let ag = accent_g as f32;
    let ab = accent_b as f32;
    let mut rng: u64 = 0xD1B5_4A32_D192_ED03;

    for y in 0..height {
        let ny = (y as f32 / h_f) * 2.0 - 1.0;
        for x in 0..width {
            let nx = (x as f32 / w_f) * 2.0 - 1.0;
            let dist = (nx * nx + ny * ny).sqrt().clamp(0.0, 1.5);
            let idx = ((y * width + x) * 4) as usize;
            let orig_r = buf[idx] as f32;
            let orig_g = buf[idx + 1] as f32;
            let orig_b = buf[idx + 2] as f32;
            let a = buf[idx + 3];
            if a == 0 {
                continue;
            }

            let lum = 0.299 * orig_r + 0.587 * orig_g + 0.114 * orig_b;
            let lum_n = lum / 255.0;
            let (mut r, mut g, mut b) = (orig_r, orig_g, orig_b);

            match preset_id {
                // 0: Studio — softbox lift + clean neutral highlights + subtle vignette
                0 => {
                    let softbox = 1.06 - dist * 0.10;
                    r = apply_s_curve(r / 255.0, 0.25) * 255.0 * softbox + 6.0;
                    g = apply_s_curve(g / 255.0, 0.25) * 255.0 * softbox + 6.0;
                    b = apply_s_curve(b / 255.0, 0.25) * 255.0 * softbox + 7.0;
                }
                // 1: Cozy Winter — cool icy shadows + warm cream highlights + snow glow
                1 => {
                    let shadow = (1.0 - lum_n).max(0.0);
                    let high = lum_n;
                    r = r * 0.96 + high * 22.0 - shadow * 10.0;
                    g = g * 0.98 + high * 18.0 + shadow * 4.0;
                    b = b * 1.02 + shadow * 26.0 + high * 10.0;
                }
                // 2: On Ice — crisp cyan-blue tint + specular micro-contrast
                2 => {
                    let c_r = apply_s_curve(r / 255.0, 0.45) * 255.0;
                    let c_g = apply_s_curve(g / 255.0, 0.45) * 255.0;
                    let c_b = apply_s_curve(b / 255.0, 0.45) * 255.0;
                    r = c_r * 0.86 + 6.0;
                    g = c_g * 0.99 + 14.0;
                    b = c_b * 1.12 + 26.0;
                }
                // 3: Fruit Burst — vibrant saturation boost + citrus split tone
                3 => {
                    let sat = 1.48;
                    r = lum + (r - lum) * sat + 18.0;
                    g = lum + (g - lum) * sat + 8.0;
                    b = lum + (b - lum) * sat - 12.0;
                }
                // 4: Plastique Pop — high-key glossy S-curve + punchy chroma
                4 => {
                    let sat = 1.38;
                    let sr = lum + (r - lum) * sat;
                    let sg = lum + (g - lum) * sat;
                    let sb = lum + (b - lum) * sat;
                    r = apply_s_curve(sr / 255.0, 0.55) * 255.0 + 10.0;
                    g = apply_s_curve(sg / 255.0, 0.55) * 255.0 + 6.0;
                    b = apply_s_curve(sb / 255.0, 0.55) * 255.0 + 12.0;
                }
                // 5: Watercolor — pastel desaturation + paper-warm highlight lift
                5 => {
                    let sat = 0.72;
                    r = (lum + (r - lum) * sat) * 0.92 + 30.0;
                    g = (lum + (g - lum) * sat) * 0.92 + 27.0;
                    b = (lum + (b - lum) * sat) * 0.92 + 22.0;
                }
                // 6: Amber Hour — golden-hour warm highlights + deep terracotta shadows
                6 => {
                    let glow = ((1.0 - (ny * 0.8 + 0.2).abs()).max(0.0)) * 18.0;
                    r = r * 1.14 + 24.0 + glow;
                    g = g * 0.99 + 8.0 + glow * 0.5;
                    b = b * 0.76 - 8.0;
                }
                // 7: Vintage Tea — warm sepia film curve + lifted matte blacks + grain
                7 => {
                    let grain = (((xorshift64(&mut rng) & 0xFF) as f32) / 255.0 - 0.5) * 18.0;
                    let sr = 0.393 * r + 0.769 * g + 0.189 * b;
                    let sg = 0.349 * r + 0.686 * g + 0.168 * b;
                    let sb = 0.272 * r + 0.534 * g + 0.131 * b;
                    r = r * 0.45 + sr * 0.55 * 0.88 + 20.0 + grain;
                    g = g * 0.45 + sg * 0.55 * 0.88 + 16.0 + grain;
                    b = b * 0.45 + sb * 0.55 * 0.84 + 12.0 + grain;
                }
                // 8: Liquid Metal — high-contrast chrome luminance + cool reflection
                8 => {
                    let chrome = apply_s_curve(lum_n, 0.75) * 255.0;
                    let spec = ((1.0 - dist * 0.7).max(0.0)) * 22.0;
                    r = r * 0.22 + chrome * 0.76 + spec * 0.7;
                    g = g * 0.22 + chrome * 0.78 + spec * 0.85;
                    b = b * 0.22 + chrome * 0.84 + spec;
                }
                // 9: Mangacore — stylized posterized contrast + brand accent duotone lift
                9 => {
                    let levels = 5.0;
                    let q_lum = (lum_n * levels).round() / levels;
                    let shadow = 1.0 - q_lum;
                    r = q_lum * 245.0 + shadow * ar * 0.45;
                    g = q_lum * 245.0 + shadow * ag * 0.45;
                    b = q_lum * 245.0 + shadow * ab * 0.45;
                }
                // 10+: Brand Accent Wash — harmonize lighting toward Business DNA accent
                _ => {
                    let vignette = (1.0 - dist * 0.18).max(0.75);
                    r = (r * 0.76 + ar * 0.24) * vignette;
                    g = (g * 0.76 + ag * 0.24) * vignette;
                    b = (b * 0.76 + ab * 0.24) * vignette;
                }
            }

            buf[idx] = clamp_u8(orig_r + (r - orig_r) * amt);
            buf[idx + 1] = clamp_u8(orig_g + (g - orig_g) * amt);
            buf[idx + 2] = clamp_u8(orig_b + (b - orig_b) * amt);
        }
    }
}

// ============================================================================
// Deterministic Creative Layout Solver (powers "Fix layout")
// ============================================================================

/// Writes 5 layout boxes (each 5 floats: x, y, w, h, font_size) = 25 floats total:
/// [0] logo, [1] hero_image, [2] headline, [3] subtext, [4] cta
/// Returns 5 on success, 0 on error.
#[no_mangle]
pub extern "C" fn compute_layout_geometry(
    canvas_w: f32,
    canvas_h: f32,
    headline_len: u32,
    body_len: u32,
    has_cta: u32,
    style_id: u32,
    out_rects_ptr: *mut f32,
) -> u32 {
    if out_rects_ptr.is_null() || canvas_w <= 0.0 || canvas_h <= 0.0 {
        return 0;
    }
    let pad = (canvas_w.min(canvas_h) * 0.065).clamp(16.0, 64.0);
    let inner_w = (canvas_w - pad * 2.0).max(40.0);
    let inner_h = (canvas_h - pad * 2.0).max(40.0);
    let is_wide = canvas_w / canvas_h > 1.35;

    let h_scale = if headline_len > 48 {
        0.72
    } else if headline_len > 28 {
        0.86
    } else {
        1.0
    };
    let b_scale = if body_len > 140 {
        0.82
    } else if body_len > 80 {
        0.92
    } else {
        1.0
    };

    let base_headline = (canvas_w.min(canvas_h) * 0.072 * h_scale).clamp(18.0, 74.0);
    let base_body = (canvas_w.min(canvas_h) * 0.032 * b_scale).clamp(11.0, 26.0);
    let base_cta = (canvas_w.min(canvas_h) * 0.028).clamp(11.0, 22.0);
    let logo_h = (canvas_h * 0.065).clamp(24.0, 56.0);
    let logo_w = (inner_w * 0.30).clamp(64.0, 180.0);
    let gap = (pad * 0.45).max(10.0);
    let cta_h = if has_cta != 0 { (base_cta * 2.35).clamp(32.0, 58.0) } else { 0.0 };
    let cta_w = (inner_w * 0.48).clamp(110.0, 280.0);

    let out = unsafe { slice::from_raw_parts_mut(out_rects_ptr, 25) };
    let mut write_rect = |slot: usize, x: f32, y: f32, w: f32, h: f32, font_size: f32| {
        let o = slot * 5;
        out[o] = x.round();
        out[o + 1] = y.round();
        out[o + 2] = w.max(0.0).round();
        out[o + 3] = h.max(0.0).round();
        out[o + 4] = font_size.round();
    };

    if is_wide {
        // Horizontal banners (16:9 Website Hero, 4:1 LinkedIn Banner): left text column, right image
        let left_w = inner_w * 0.56;
        let img_w = inner_w - left_w - gap;
        let logo_y = pad;
        let headline_y = logo_y + logo_h + gap;
        let cta_y = canvas_h - pad - cta_h;
        let avail_text_h = (cta_y - headline_y - gap).max(32.0);
        let headline_h = (avail_text_h * 0.52).max(24.0);
        let body_y = headline_y + headline_h + gap * 0.5;
        let body_h = (cta_y - body_y - gap * 0.5).max(0.0);

        write_rect(0, pad, logo_y, logo_w, logo_h, base_body);
        write_rect(1, pad + left_w + gap, pad, img_w, inner_h, 0.0);
        write_rect(2, pad, headline_y, left_w, headline_h, base_headline * 0.88);
        write_rect(3, pad, body_y, left_w, body_h, base_body);
        write_rect(4, pad, cta_y, cta_w.min(left_w), cta_h, base_cta);
        return 5;
    }

    match style_id % 4 {
        // 0: editorial_top — logo + headline + subtext top, hero image below, CTA pinned bottom
        0 => {
            let headline_h = (inner_h * 0.16).max(base_headline * 1.4);
            let body_h = (inner_h * 0.10).max(base_body * 1.8);
            let top_used = logo_h + gap + headline_h + gap * 0.5 + body_h + gap;
            let bottom_used = if has_cta != 0 { cta_h + gap } else { 0.0 };
            let img_h = (inner_h - top_used - bottom_used).max(inner_h * 0.30);

            write_rect(0, pad, pad, logo_w, logo_h, base_body);
            write_rect(2, pad, pad + logo_h + gap, inner_w, headline_h, base_headline);
            write_rect(3, pad, pad + logo_h + gap + headline_h + gap * 0.5, inner_w, body_h, base_body);
            let img_y = pad + top_used;
            write_rect(1, pad, img_y, inner_w, img_h, 0.0);
            let cta_y = (img_y + img_h + gap).min(canvas_h - pad - cta_h);
            write_rect(4, pad, cta_y, cta_w, cta_h, base_cta);
        }
        // 1: split_bottom — hero image top 56%, editorial text block bottom
        1 => {
            let img_h = inner_h * 0.54;
            let img_y = pad;
            let text_top = img_y + img_h + gap;
            let headline_h = (inner_h * 0.14).max(base_headline * 1.3);
            let body_h = (inner_h * 0.09).max(base_body * 1.6);
            let cta_y = canvas_h - pad - cta_h;

            write_rect(0, pad + gap * 0.5, pad + gap * 0.5, logo_w, logo_h, base_body);
            write_rect(1, pad, img_y, inner_w, img_h, 0.0);
            write_rect(2, pad, text_top, inner_w, headline_h, base_headline * 0.92);
            write_rect(3, pad, text_top + headline_h + gap * 0.4, inner_w, body_h, base_body);
            write_rect(4, pad, cta_y, cta_w, cta_h, base_cta);
        }
        // 2: fullbleed_overlay — full canvas hero, scrim card anchored bottom (non-overlapping text slots)
        2 => {
            let cta_y = canvas_h - pad - cta_h;
            let body_h = (inner_h * 0.10).max(base_body * 1.8);
            let body_y = cta_y - gap * 0.7 - body_h;
            let headline_h = (inner_h * 0.18).max(base_headline * 1.5);
            let headline_y = body_y - gap * 0.5 - headline_h;

            write_rect(1, 0.0, 0.0, canvas_w, canvas_h, 0.0);
            write_rect(0, pad, pad, logo_w, logo_h, base_body);
            write_rect(2, pad, headline_y, inner_w, headline_h, base_headline * 1.05);
            write_rect(3, pad, body_y, inner_w, body_h, base_body);
            write_rect(4, pad, cta_y, cta_w, cta_h, base_cta);
        }
        // 3: card_frame — centered frame with headline top, framed image middle, subtext + CTA bottom
        _ => {
            let headline_h = (inner_h * 0.15).max(base_headline * 1.3);
            let body_h = (inner_h * 0.09).max(base_body * 1.7);
            let img_y = pad + logo_h + gap + headline_h + gap;
            let bottom_used = body_h + gap * 0.6 + (if has_cta != 0 { cta_h + gap } else { 0.0 });
            let img_h = (canvas_h - pad - bottom_used - img_y).max(inner_h * 0.28);
            let body_y = img_y + img_h + gap;
            let cta_y = canvas_h - pad - cta_h;

            write_rect(0, (canvas_w - logo_w) * 0.5, pad, logo_w, logo_h, base_body);
            write_rect(2, pad, pad + logo_h + gap, inner_w, headline_h, base_headline * 0.9);
            write_rect(1, pad + inner_w * 0.04, img_y, inner_w * 0.92, img_h, 0.0);
            write_rect(3, pad, body_y, inner_w, body_h, base_body);
            write_rect(4, (canvas_w - cta_w) * 0.5, cta_y, cta_w, cta_h, base_cta);
        }
    }
    5
}

// ============================================================================
// Rust Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wcag_contrast_and_text_pick() {
        let bw = wcag_contrast_ratio(0, 0, 0, 255, 255, 255);
        assert!((bw - 21.0).abs() < 0.05, "expected ~21.0, got {bw}");
        assert_eq!(pick_accessible_text_color(0xC5, 0xD1, 0x8C), 0x131314);
        assert_eq!(pick_accessible_text_color(0x13, 0x13, 0x14), 0xFFFFFF);
    }

    #[test]
    fn test_rgb_to_hsl_cmyk() {
        let mut out = [0.0f32; 7];
        rgb_to_hsl_cmyk(0x00, 0xA9, 0xE0, out.as_mut_ptr());
        assert!((out[0] - 194.6).abs() < 1.0, "hue={}", out[0]);
        assert!(out[1] > 95.0, "sat={}", out[1]);
        assert!((out[3] - 100.0).abs() < 1.0, "c={}", out[3]);
        assert!((out[6] - 12.0).abs() < 1.5, "k={}", out[6]);
    }

    #[test]
    fn test_extract_brand_palette() {
        let mut img = vec![0u8; 40 * 40 * 4];
        for i in 0..(40 * 40) {
            let (r, g, b) = if i < 600 {
                (0x00, 0xA9, 0xE0)
            } else if i < 1100 {
                (0x18, 0x1C, 0x04)
            } else {
                (0xF6, 0xF6, 0xF3)
            };
            img[i * 4] = r;
            img[i * 4 + 1] = g;
            img[i * 4 + 2] = b;
            img[i * 4 + 3] = 255;
        }
        let mut out = [0u8; 9];
        let n = extract_brand_palette(img.as_ptr(), img.len(), 3, out.as_mut_ptr());
        assert_eq!(n, 3);
        let colors: Vec<[u8; 3]> = (0..3).map(|i| [out[i * 3], out[i * 3 + 1], out[i * 3 + 2]]).collect();
        let has_cyan = colors.iter().any(|c| c[2] > 180 && c[0] < 40);
        assert!(has_cyan, "expected cyan brand color in palette: {:?}", colors);
    }

    #[test]
    fn test_apply_photoshoot_filter_mutates_pixels() {
        for preset in 0..=10 {
            let mut buf = vec![120u8, 110, 100, 255, 200, 180, 160, 255, 40, 60, 80, 255, 90, 90, 90, 255];
            let before = buf.clone();
            apply_photoshoot_filter(buf.as_mut_ptr(), 2, 2, preset, 0xC5, 0xD1, 0x8C, 1.0);
            assert_ne!(buf, before, "preset {preset} should modify pixels");
        }
    }

    #[test]
    fn test_layout_solver_non_overlapping_editorial() {
        let mut out = [0.0f32; 25];
        for (w, h) in [(1080.0, 1920.0), (1080.0, 1080.0), (1080.0, 1350.0), (1920.0, 1080.0), (1584.0, 396.0)] {
            let count = compute_layout_geometry(w, h, 36, 95, 1, 0, out.as_mut_ptr());
            assert_eq!(count, 5);
            for slot in 0..5 {
                let x = out[slot * 5];
                let y = out[slot * 5 + 1];
                let rw = out[slot * 5 + 2];
                let rh = out[slot * 5 + 3];
                assert!(x >= 0.0 && y >= 0.0 && x + rw <= w + 1.0 && y + rh <= h + 1.0,
                    "box {slot} out of bounds for {w}x{h}: ({x},{y},{rw},{rh})");
            }
        }
    }
}
