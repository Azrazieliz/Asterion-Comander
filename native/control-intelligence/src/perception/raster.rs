//! Original, bounded pixel geometry. No labels, OCR, supplied region masks,
//! image models, or semantic object identities are used by this algorithm.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};

pub const MAX_PIXELS: usize = 65_536;
pub const MAX_REGIONS: usize = 128;

#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    /// Half-open coordinates in the actual sampled raster.
    pub bounds: [u32; 4],
    pub area: u32,
    pub mean_rgb: [u8; 3],
    pub minimum_contrast: u8,
    pub maximum_contrast: u8,
}
impl Region {
    pub fn density(&self) -> f64 {
        self.area as f64
            / ((self.bounds[2] - self.bounds[0]) as f64 * (self.bounds[3] - self.bounds[1]) as f64)
    }
}

#[derive(Debug)]
pub struct Geometry {
    pub reason: &'static str,
    pub background: [u8; 3],
    pub border_support: f64,
    pub foreground_pixels: usize,
    pub discarded_pixels: usize,
    pub regions: Vec<Region>,
    pub occupied_row_bands: Vec<[u32; 2]>,
    pub occupied_column_bands: Vec<[u32; 2]>,
}

pub fn checkpoint(cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::Acquire) {
        Err("E_CANCELLED: native perception stopped".into())
    } else {
        Ok(())
    }
}

fn contrast(a: [u8; 3], b: [u8; 3]) -> u8 {
    (0..3).map(|c| a[c].abs_diff(b[c])).max().unwrap()
}

fn pixel(rgb: &[u8], index: usize) -> [u8; 3] {
    [rgb[index * 3], rgb[index * 3 + 1], rgb[index * 3 + 2]]
}

fn bands(values: &[bool]) -> Vec<[u32; 2]> {
    let mut result = Vec::new();
    let mut begin = None;
    for (i, occupied) in values
        .iter()
        .copied()
        .chain(std::iter::once(false))
        .enumerate()
    {
        if occupied && begin.is_none() {
            begin = Some(i as u32);
        } else if !occupied {
            if let Some(start) = begin.take() {
                result.push([start, i as u32]);
            }
        }
    }
    result
}

/// Extracts exact 4-connected components of a contrast mask. The required
/// dominant border assumption is measured and reported, never silently applied
/// to a photograph or a full-bleed surface. At most 128 regions are returned;
/// fragmentation causes abstention, never a partial confident scene.
pub fn analyze(
    width: u32,
    height: u32,
    rgb: &[u8],
    cancel: &AtomicBool,
) -> Result<Geometry, String> {
    checkpoint(cancel)?;
    let (w, h) = (width as usize, height as usize);
    let count = w.checked_mul(h).ok_or("E_RESOURCE: raster extent")?;
    if w < 4 || h < 4 || w > 4096 || h > 4096 || count > MAX_PIXELS || rgb.len() != count * 3 {
        return Err("E_RESOURCE: 4..4096 raster axes, at most 65536 RGB8 pixels required".into());
    }
    // Per-channel medians tolerate small codec noise without a palette lookup
    // or a hardcoded white/black page assumption.
    let mut hist = [[0usize; 256]; 3];
    let mut border = Vec::with_capacity(2 * w + 2 * h - 4);
    for y in 0..h {
        checkpoint(cancel)?;
        for x in 0..w {
            if x == 0 || y == 0 || x + 1 == w || y + 1 == h {
                let p = pixel(rgb, y * w + x);
                for c in 0..3 {
                    hist[c][p[c] as usize] += 1;
                }
                border.push(p);
            }
        }
    }
    let mut background = [0u8; 3];
    for c in 0..3 {
        let mut sum = 0;
        for (value, n) in hist[c].iter().enumerate() {
            sum += n;
            if sum > border.len() / 2 {
                background[c] = value as u8;
                break;
            }
        }
    }
    let border_support = border
        .iter()
        .filter(|&&p| contrast(p, background) <= 24)
        .count() as f64
        / border.len() as f64;
    border.fill([0; 3]);
    drop(border);
    let mut result = Geometry {
        reason: "ok",
        background,
        border_support,
        foreground_pixels: 0,
        discarded_pixels: 0,
        regions: Vec::new(),
        occupied_row_bands: Vec::new(),
        occupied_column_bands: Vec::new(),
    };
    if border_support < 0.90 {
        result.reason = "ambiguous_border_background";
        return Ok(result);
    }
    let mut mask = vec![0u8; count];
    let mut maximum_contrast = 0;
    for (i, marker) in mask.iter_mut().enumerate() {
        if i % 1024 == 0 {
            checkpoint(cancel)?;
        }
        let difference = contrast(pixel(rgb, i), background);
        maximum_contrast = maximum_contrast.max(difference);
        if difference > 32 {
            *marker = 1;
            result.foreground_pixels += 1;
        }
    }
    if result.foreground_pixels == 0 {
        result.reason = "no_contrasting_regions";
        return Ok(result);
    }
    if maximum_contrast < 48 {
        result.reason = "insufficient_foreground_contrast";
        return Ok(result);
    }
    if result.foreground_pixels as f64 / count as f64 > 0.70 {
        result.reason = "ambiguous_foreground_coverage";
        return Ok(result);
    }

    let minimum_area = 3usize;
    let mut queue = VecDeque::new();
    let mut rows = vec![false; h];
    let mut columns = vec![false; w];
    let mut discarded_components = 0;
    for first in 0..count {
        if first % 1024 == 0 {
            checkpoint(cancel)?;
        }
        if mask[first] != 1 {
            continue;
        }
        mask[first] = 2;
        queue.push_back(first);
        let mut bounds = [width, height, 0, 0];
        let mut area = 0usize;
        let mut sum = [0u64; 3];
        let mut minimum = 255u8;
        let mut maximum = 0u8;
        while let Some(index) = queue.pop_front() {
            if area % 256 == 0 {
                checkpoint(cancel)?;
            }
            let (x, y) = (index % w, index / w);
            bounds[0] = bounds[0].min(x as u32);
            bounds[1] = bounds[1].min(y as u32);
            bounds[2] = bounds[2].max(x as u32 + 1);
            bounds[3] = bounds[3].max(y as u32 + 1);
            let p = pixel(rgb, index);
            for c in 0..3 {
                sum[c] += p[c] as u64;
            }
            let difference = contrast(p, background);
            minimum = minimum.min(difference);
            maximum = maximum.max(difference);
            area += 1;
            for neighbor in [
                if x > 0 { Some(index - 1) } else { None },
                if x + 1 < w { Some(index + 1) } else { None },
                if y > 0 { Some(index - w) } else { None },
                if y + 1 < h { Some(index + w) } else { None },
            ]
            .into_iter()
            .flatten()
            {
                if mask[neighbor] == 1 {
                    mask[neighbor] = 2;
                    queue.push_back(neighbor);
                }
            }
        }
        if area < minimum_area {
            discarded_components += 1;
            result.discarded_pixels += area;
            continue;
        }
        if result.regions.len() == MAX_REGIONS {
            result.reason = "too_many_regions";
            result.regions.clear();
            return Ok(result);
        }
        for row in &mut rows[bounds[1] as usize..bounds[3] as usize] {
            *row = true;
        }
        for column in &mut columns[bounds[0] as usize..bounds[2] as usize] {
            *column = true;
        }
        result.regions.push(Region {
            bounds,
            area: area as u32,
            mean_rgb: std::array::from_fn(|c| ((sum[c] + area as u64 / 2) / area as u64) as u8),
            minimum_contrast: minimum,
            maximum_contrast: maximum,
        });
    }
    if result.regions.is_empty() {
        result.reason = "no_supported_regions";
        return Ok(result);
    }
    if discarded_components > 8 && result.discarded_pixels * 4 > result.foreground_pixels {
        result.reason = "ambiguous_fragmentation";
        result.regions.clear();
        return Ok(result);
    }
    // Components are indexed in spatial order, not named as words, buttons,
    // persons, tables, or arbitrary semantic classes.
    result
        .regions
        .sort_by_key(|r| (r.bounds[1], r.bounds[0], r.bounds[3], r.bounds[2]));
    result.occupied_row_bands = bands(&rows);
    result.occupied_column_bands = bands(&columns);
    checkpoint(cancel)?;
    Ok(result)
}

pub fn native_bounds(
    bounds: [u32; 4],
    width: u32,
    height: u32,
    native_width: u32,
    native_height: u32,
) -> [u32; 4] {
    let floor = |x: u32, n: u32, d: u32| (x as u64 * n as u64 / d as u64) as u32;
    let ceil = |x: u32, n: u32, d: u32| (x as u64 * n as u64).div_ceil(d as u64) as u32;
    [
        floor(bounds[0], native_width, width),
        floor(bounds[1], native_height, height),
        ceil(bounds[2], native_width, width),
        ceil(bounds[3], native_height, height),
    ]
}

pub fn relationships(a: [u32; 4], b: [u32; 4]) -> Vec<&'static str> {
    let mut result = Vec::new();
    if a[2] <= b[0] {
        result.push("left");
    }
    if a[0] >= b[2] {
        result.push("right");
    }
    if a[3] <= b[1] {
        result.push("above");
    }
    if a[1] >= b[3] {
        result.push("below");
    }
    if a[0] < b[2] && a[2] > b[0] && a[1] < b[3] && a[3] > b[1] {
        result.push("bounding_boxes_overlap");
        if a[0] <= b[0] && a[1] <= b[1] && a[2] >= b[2] && a[3] >= b[3] {
            result.push("bounding_box_contains");
        } else if b[0] <= a[0] && b[1] <= a[1] && b[2] >= a[2] && b[3] >= a[3] {
            result.push("bounding_box_inside");
        }
    }
    result
}

/// A possible geometric correspondence only, never persistent object identity.
/// Ambiguous candidates are exposed by the caller instead of choosing one.
pub fn candidate(a: &Region, b: &Region, width: u32, height: u32) -> bool {
    if contrast(a.mean_rgb, b.mean_rgb) > 24 {
        return false;
    }
    let aw = a.bounds[2] - a.bounds[0];
    let ah = a.bounds[3] - a.bounds[1];
    let bw = b.bounds[2] - b.bounds[0];
    let bh = b.bounds[3] - b.bounds[1];
    let similar = |a: u32, b: u32| a.abs_diff(b) as u64 * 5 <= a.max(b) as u64;
    if !similar(a.area, b.area) || !similar(aw, bw) || !similar(ah, bh) {
        return false;
    }
    let dx = (a.bounds[0] as i64 + a.bounds[2] as i64) - (b.bounds[0] as i64 + b.bounds[2] as i64);
    let dy = (a.bounds[1] as i64 + a.bounds[3] as i64) - (b.bounds[1] as i64 + b.bounds[3] as i64);
    // Centers move at most one quarter of the raster diagonal; doubled center
    // coordinates avoid rounding and use a strict declared geometric bound.
    (dx * dx + dy * dy) as u64 * 4 <= width as u64 * width as u64 + height as u64 * height as u64
}
