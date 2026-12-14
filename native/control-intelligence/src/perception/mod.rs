//! Transient native pixel geometry for the permission-aware Control host.
//!
//! The caller establishes the capture grant outside JSON and rechecks it after
//! this computation. A digest establishes byte identity, never permission. The
//! public conversational dispatcher must not route frames to this host entry.
//! Native OCR, general visual semantics, speaker identity, and actions are not
//! claimed. No raw image or descriptor is retained in process-global state.

mod document;
mod scene;
pub(crate) mod geometry;
pub mod raster;

use raster::{Geometry, Region, MAX_PIXELS, MAX_REGIONS};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::sync::atomic::AtomicBool;

const FRESH_MS: u64 = 2_500;
const DESCRIPTOR_SCHEMA: &str = "asterion.control.pixel-layout-descriptor/1";

#[derive(Clone, Debug)]
struct Source {
    id: String,
    generation: u64,
    captured: u64,
    now: u64,
    width: u32,
    height: u32,
    native_width: u32,
    native_height: u32,
    pixel_sha256: String,
}

struct TransientRgb(Vec<u8>);
impl Drop for TransientRgb {
    fn drop(&mut self) {
        self.0.fill(0);
    }
}

fn integer(value: &Value, key: &str) -> Result<u64, String> {
    value[key]
        .as_u64()
        .filter(|n| *n <= i64::MAX as u64)
        .ok_or_else(|| format!("E_TYPE: exact nonnegative host integer {key} required"))
}

fn bounded_axis(value: &Value, key: &str, minimum: u64, maximum: u64) -> Result<u32, String> {
    let n = integer(value, key)?;
    if n < minimum || n > maximum {
        return Err(format!("E_RESOURCE: {key} outside {minimum}..{maximum}"));
    }
    Ok(n as u32)
}

fn source(value: &Value, require_fresh: bool) -> Result<Source, String> {
    if !value.is_object() {
        return Err("E_TYPE: native perception source object required".into());
    }
    let id = value["sourceId"]
        .as_str()
        .filter(|s| !s.is_empty() && s.len() <= 256 && !s.chars().any(char::is_control))
        .ok_or("E_TYPE: bounded sourceId required")?
        .to_owned();
    let generation = integer(value, "generation")?;
    if generation == 0 {
        return Err("E_PERMISSION: active host capture generation required".into());
    }
    let captured = integer(value, "capturedElapsedMs")?;
    let now = integer(value, "nowElapsedMs")?;
    let width = bounded_axis(value, "width", 4, 4096)?;
    let height = bounded_axis(value, "height", 4, 4096)?;
    if width as usize * height as usize > MAX_PIXELS {
        return Err("E_RESOURCE: at most 65536 sampled pixels".into());
    }
    let native_width = bounded_axis(value, "nativeWidth", 1, 1_000_000)?;
    let native_height = bounded_axis(value, "nativeHeight", 1, 1_000_000)?;
    if now < captured || (require_fresh && now - captured >= FRESH_MS) {
        return Err("E_STALE: current nonfuture capture younger than 2500 ms required".into());
    }
    Ok(Source {
        id,
        generation,
        captured,
        now,
        width,
        height,
        native_width,
        native_height,
        pixel_sha256: String::new(),
    })
}

fn source_json(s: &Source) -> Value {
    json!({"sourceId":s.id,"generation":s.generation,"capturedElapsedMs":s.captured,"nowElapsedMs":s.now,
        "ageMs":s.now.saturating_sub(s.captured),"width":s.width,"height":s.height,
        "nativeWidth":s.native_width,"nativeHeight":s.native_height,"pixelSha256":s.pixel_sha256,
        "pixelDigestEncoding":"sha256(le32(width)||le32(height)||row_major_rgb8)",
        "coordinateSpace":"sampled_pixels","rawPixelsRetained":false})
}

fn id(s: &Source, index: usize) -> String {
    format!("p{}:r{:03}", &s.pixel_sha256[..12], index + 1)
}

fn region_json(s: &Source, region: &Region, index: usize) -> Value {
    json!({"id":id(s,index),"bounds":region.bounds,
        "nativeBounds":raster::native_bounds(region.bounds,s.width,s.height,s.native_width,s.native_height),
        "area":region.area,"density":region.density(),"meanRgb":region.mean_rgb,
        "minimumContrast":region.minimum_contrast,"maximumContrast":region.maximum_contrast,
        "evidence":"four_connected_rgb_contrast","semanticClass":Value::Null})
}

fn region_from_json(s: &Source, value: &Value, index: usize) -> Result<Region, String> {
    if value["id"].as_str() != Some(id(s, index).as_str()) {
        return Err("E_INTEGRITY: previous region identity".into());
    }
    let bounds = value["bounds"]
        .as_array()
        .filter(|a| a.len() == 4)
        .ok_or("E_TYPE: previous region bounds")?;
    let mut b = [0; 4];
    for (i, n) in bounds.iter().enumerate() {
        b[i] = n
            .as_u64()
            .filter(|n| *n <= u32::MAX as u64)
            .ok_or("E_TYPE: previous exact region bounds")? as u32;
    }
    if b[0] >= b[2] || b[1] >= b[3] || b[2] > s.width || b[3] > s.height {
        return Err("E_INTEGRITY: previous region outside source".into());
    }
    let area = integer(value, "area")?;
    if area == 0 || area > (b[2] - b[0]) as u64 * (b[3] - b[1]) as u64 {
        return Err("E_INTEGRITY: previous region area".into());
    }
    let rgb = value["meanRgb"]
        .as_array()
        .filter(|a| a.len() == 3)
        .ok_or("E_TYPE: previous region color")?;
    let mut color = [0; 3];
    for (i, n) in rgb.iter().enumerate() {
        color[i] = n
            .as_u64()
            .filter(|n| *n <= 255)
            .ok_or("E_TYPE: previous region RGB8")? as u8;
    }
    let minimum = integer(value, "minimumContrast")?;
    let maximum = integer(value, "maximumContrast")?;
    if minimum <= 32 || minimum > maximum || maximum > 255 {
        return Err("E_INTEGRITY: previous region contrast".into());
    }
    let expected_native = json!(raster::native_bounds(
        b,
        s.width,
        s.height,
        s.native_width,
        s.native_height
    ));
    if value["nativeBounds"] != expected_native {
        return Err("E_INTEGRITY: previous native region mapping".into());
    }
    Ok(Region {
        bounds: b,
        area: area as u32,
        mean_rgb: color,
        minimum_contrast: minimum as u8,
        maximum_contrast: maximum as u8,
    })
}

fn previous(value: &Value) -> Result<(Source, Vec<Region>), String> {
    if value["schema"].as_str() != Some(DESCRIPTOR_SCHEMA) {
        return Err("E_UNSUPPORTED: previous native pixel descriptor schema".into());
    }
    let mut s = source(&value["source"], false)?;
    let digest = value["source"]["pixelSha256"]
        .as_str()
        .filter(|s| {
            s.len() == 64
                && s.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        })
        .ok_or("E_INTEGRITY: previous native pixel digest")?;
    s.pixel_sha256 = digest.into();
    let rows = value["regions"]
        .as_array()
        .filter(|a| !a.is_empty() && a.len() <= MAX_REGIONS)
        .ok_or("E_RESOURCE: previous native regions")?;
    let mut regions = Vec::with_capacity(rows.len());
    for (i, row) in rows.iter().enumerate() {
        regions.push(region_from_json(&s, row, i)?);
    }
    Ok((s, regions))
}

fn changes(
    current: &Source,
    geometry: &Geometry,
    prior: Option<&Value>,
    cancel: &AtomicBool,
) -> Result<Value, String> {
    if geometry.reason != "ok" {
        return Ok(json!({"available":false,"reason":"current_layout_unavailable"}));
    }
    let Some(value) = prior.filter(|v| !v.is_null()) else {
        return Ok(json!({"available":false,"reason":"no_previous_descriptor"}));
    };
    let (old, regions) = previous(value)?;
    let incompatible = if old.generation != current.generation {
        Some("capture_generation_changed")
    } else if (old.width, old.height, old.native_width, old.native_height)
        != (
            current.width,
            current.height,
            current.native_width,
            current.native_height,
        )
    {
        Some("raster_extent_changed")
    } else if old.captured > current.captured || old.captured > current.now {
        Some("capture_clock_regressed")
    } else if old.now > current.now {
        Some("observation_clock_regressed")
    } else if current.now - old.captured >= FRESH_MS {
        Some("previous_descriptor_stale")
    } else if old.captured == current.captured && old.pixel_sha256 != current.pixel_sha256 {
        Some("same_timestamp_conflicting_pixels")
    } else {
        None
    };
    if let Some(reason) = incompatible {
        return Ok(json!({"available":false,"reason":reason}));
    }
    let mut old_candidates = vec![Vec::new(); regions.len()];
    let mut new_candidates = vec![Vec::new(); geometry.regions.len()];
    for (i, a) in regions.iter().enumerate() {
        raster::checkpoint(cancel)?;
        for (j, b) in geometry.regions.iter().enumerate() {
            if raster::candidate(a, b, current.width, current.height) {
                old_candidates[i].push(j);
                new_candidates[j].push(i);
            }
        }
    }
    let mut matched = Vec::new();
    let mut ambiguous = Vec::new();
    let mut unmatched_current = Vec::new();
    let mut unmatched_previous = Vec::new();
    let mut localized = false;
    for (j, candidates) in new_candidates.iter().enumerate() {
        if candidates.is_empty() {
            unmatched_current.push(id(current, j));
            localized = true;
            continue;
        }
        if candidates.len() == 1 && old_candidates[candidates[0]].len() == 1 {
            let i = candidates[0];
            let (a, b) = (&regions[i], &geometry.regions[j]);
            let state = if a.bounds == b.bounds && a.area == b.area && a.mean_rgb == b.mean_rgb {
                "unchanged_descriptor"
            } else if (
                a.bounds[2] - a.bounds[0],
                a.bounds[3] - a.bounds[1],
                a.area,
                a.mean_rgb,
            ) == (
                b.bounds[2] - b.bounds[0],
                b.bounds[3] - b.bounds[1],
                b.area,
                b.mean_rgb,
            ) {
                "moved_geometry"
            } else {
                "changed_descriptor"
            };
            localized |= state != "unchanged_descriptor";
            matched.push(json!({"previousId":id(&old,i),"currentId":id(current,j),"state":state,
                "previousBounds":a.bounds,"currentBounds":b.bounds,"objectIdentityEstablished":false}));
        } else {
            ambiguous.push(json!({"currentId":id(current,j),"candidatePreviousIds":candidates.iter().map(|&i|id(&old,i)).collect::<Vec<_>>(),
                "reason":"multiple_geometric_correspondences","objectIdentityEstablished":false}));
        }
    }
    for (i, candidates) in old_candidates.iter().enumerate() {
        if candidates.is_empty() {
            unmatched_previous.push(id(&old, i));
            localized = true;
        }
    }
    let pixels_changed = old.pixel_sha256 != current.pixel_sha256;
    Ok(
        json!({"available":true,"reason":"compared_derived_geometry","previousSource":source_json(&old),
        "intervalMs":current.captured-old.captured,"sameCapturedFrame":current.captured==old.captured,
        "sourcePixelsChanged":pixels_changed,"matched":matched,"ambiguous":ambiguous,
        "unmatchedCurrent":unmatched_current,"unmatchedPrevious":unmatched_previous,
        "unlocalizedPixelChange":pixels_changed&&!localized,
        "objectIdentityEstablished":false,"allPixelChangesLocalized":false,
        "limitations":["Derived geometry does not describe every pixel change.","Correspondence is geometric, not object identity."]}),
    )
}

fn query(source: &Source, geometry: &Geometry, request: Option<&Value>) -> Result<Value, String> {
    let default = json!({"kind":"summary"});
    let request = request.unwrap_or(&default);
    if !request.is_object() {
        return Err("E_TYPE: native perception query object required".into());
    }
    let kind = request["kind"]
        .as_str()
        .ok_or("E_TYPE: native perception query kind required")?;
    if !["summary", "at", "above", "below", "left", "right"].contains(&kind) {
        return Err(
            "E_UNSUPPORTED: geometric summary/at/above/below/left/right queries only".into(),
        );
    }
    let point = if kind == "summary" {
        None
    } else {
        let x = integer(request, "x")?;
        let y = integer(request, "y")?;
        if x >= source.native_width as u64 || y >= source.native_height as u64 {
            return Err("E_TYPE: query coordinate outside native source".into());
        }
        Some([x as u32, y as u32])
    };
    if geometry.reason != "ok" {
        return Ok(
            json!({"available":false,"kind":kind,"reason":geometry.reason,"text":Value::Null,"evidenceIds":[]}),
        );
    }
    let mut anchor = None;
    let indices = if let Some([x, y]) = point {
        // Test in sampled coordinates. Outward-rounded native boxes may touch;
        // their display rounding must not create spurious overlapping anchors.
        let sx = (x as u64 * source.width as u64 / source.native_width as u64) as u32;
        let sy = (y as u64 * source.height as u64 / source.native_height as u64) as u32;
        let candidates: Vec<usize> = geometry
            .regions
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                sx >= r.bounds[0] && sx < r.bounds[2] && sy >= r.bounds[1] && sy < r.bounds[3]
            })
            .map(|(i, _)| i)
            .collect();
        if candidates.len() != 1 {
            return Ok(
                json!({"available":false,"kind":kind,"coordinateSpace":"native","point":[x,y],
                "reason":if candidates.is_empty(){"no_region_at_coordinate"}else{"ambiguous_overlapping_bounds"},
                "text":Value::Null,"evidenceIds":candidates.iter().map(|&i|id(source,i)).collect::<Vec<_>>()}),
            );
        }
        let selected = candidates[0];
        anchor = Some(selected);
        if kind == "at" {
            vec![selected]
        } else {
            geometry
                .regions
                .iter()
                .enumerate()
                .filter(|(i, r)| {
                    *i != selected
                        && raster::relationships(r.bounds, geometry.regions[selected].bounds)
                            .contains(&kind)
                })
                .map(|(i, _)| i)
                .collect()
        }
    } else {
        (0..geometry.regions.len()).collect()
    };
    let text = if kind == "summary" {
        format!(
            "{} contrasting connected regions are visible in the sampled pixels.",
            indices.len()
        )
    } else if kind == "at" {
        "One contrasting region has bounds containing the selected coordinate.".to_owned()
    } else {
        format!(
            "{} contrasting connected regions lie entirely {} the selected region.",
            indices.len(),
            if kind == "left" {
                "to the left of"
            } else if kind == "right" {
                "to the right of"
            } else {
                kind
            }
        )
    };
    Ok(
        json!({"available":true,"kind":kind,"coordinateSpace":"native","point":point,
        "anchorId":anchor.map(|i|id(source,i)),"count":indices.len(),"text":text,
        "pointContainment":"component_bounding_box_not_pixel_membership",
        "evidenceIds":indices.iter().map(|&i|id(source,i)).collect::<Vec<_>>(),
        "evidence":indices.iter().map(|&i|region_json(source,&geometry.regions[i],i)).collect::<Vec<_>>(),
        "scope":"pixel_geometry_only","textContentRead":false}),
    )
}

/// Production entry for a separately authorized, fresh transient host raster.
/// The function neither starts capture nor treats any JSON permission as a grant.
pub fn invoke_host(request: &Value) -> Result<Value, String> {
    invoke_host_cancelable(request, &AtomicBool::new(false))
}

pub fn invoke_host_cancelable(request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    raster::checkpoint(cancel)?;
    if request["operation"].as_str()==Some("perception.scene.tile"){return scene::invoke(request,cancel);}
    if !request.is_object() || request["operation"].as_str() != Some("perception.layout") {
        return Err("E_UNSUPPORTED: transient perception.layout operation required".into());
    }
    if let Some(value) = request.get("cancelled") {
        match value.as_bool() {
            Some(false) => (),
            Some(true) => return Err("E_CANCELLED: native perception stopped".into()),
            None => return Err("E_TYPE: cancelled must be boolean".into()),
        }
    }
    let mut s = source(&request["source"], true)?;
    let expected = s.width as usize * s.height as usize * 3;
    let pixels = request["rgb"]
        .as_array()
        .filter(|a| a.len() == expected)
        .ok_or("E_TYPE: exact interleaved RGB8 raster extent required")?;
    let mut rgb = TransientRgb(Vec::with_capacity(expected));
    for (i, byte) in pixels.iter().enumerate() {
        if i % 4096 == 0 {
            raster::checkpoint(cancel)?;
        }
        rgb.0.push(
            byte.as_u64()
                .filter(|n| *n <= 255)
                .ok_or("E_TYPE: exact RGB8 byte required")? as u8,
        );
    }
    let mut digest = Sha256::new();
    digest.update(s.width.to_le_bytes());
    digest.update(s.height.to_le_bytes());
    for block in rgb.0.chunks(16_384) {
        raster::checkpoint(cancel)?;
        digest.update(block);
    }
    s.pixel_sha256 = format!("{:x}", digest.finalize());
    if let Some(expected) = request["source"].get("pixelSha256") {
        if expected.as_str() != Some(s.pixel_sha256.as_str()) {
            return Err("E_INTEGRITY: supplied pixel digest differs from actual raster".into());
        }
    }
    let geometry = raster::analyze(s.width, s.height, &rgb.0, cancel)?;
    let document = document::analyze(s.width, &rgb.0, &geometry, cancel)?;
    drop(rgb);
    let answer = if request["query"]["kind"]
        .as_str()
        .is_some_and(document::is_query)
    {
        document::query(&s, &document, &request["query"])?
    } else {
        query(&s, &geometry, request.get("query"))?
    };
    let comparison = changes(&s, &geometry, request.get("previous"), cancel)?;
    let regions: Vec<Value> = geometry
        .regions
        .iter()
        .enumerate()
        .map(|(i, r)| region_json(&s, r, i))
        .collect();
    let mut relations = Vec::new();
    for (i, a) in geometry.regions.iter().enumerate() {
        raster::checkpoint(cancel)?;
        for (j, b) in geometry.regions.iter().enumerate().skip(i + 1) {
            relations.push(json!({"from":id(&s,i),"to":id(&s,j),"relations":raster::relationships(a.bounds,b.bounds),
                "scope":"sampled_bounding_boxes"}));
        }
    }
    let available = geometry.reason == "ok";
    let descriptor = if available {
        json!({"schema":DESCRIPTOR_SCHEMA,"source":source_json(&s),"regions":regions})
    } else {
        Value::Null
    };
    raster::checkpoint(cancel)?;
    Ok(
        json!({"schema":"asterion.control.pixel-layout/1","available":available,"reason":geometry.reason,
        "source":source_json(&s),"scope":"pixel_geometry_only","ocrAvailable":false,"generalVisualSemantics":false,
        "backgroundRgb":geometry.background,"borderSupportFraction":geometry.border_support,
        "foregroundPixels":geometry.foreground_pixels,"discardedSmallComponentPixels":geometry.discarded_pixels,
        "regions":regions,"relations":relations,
        "layout":{"occupiedRowBands":geometry.occupied_row_bands,"occupiedColumnBands":geometry.occupied_column_bands,
            "bandMeaning":"projection_of_component_bounds_not_semantic_text_rows_or_columns"},
        "query":answer,"changes":comparison,"descriptor":descriptor,"document":document::describe(&s,&document),
        "uncertainties":["Requires a predominantly uniform border background.",
            "Regions are contrast components; content and control identity are not inferred.",
            "Bounds and relationships refer to sampled pixels, not unobserved detail.",
            "Accessibility text, if available in the host, is separate evidence and is not pixel OCR."],
        "rawPixelsRetained":false,"actionsAuthorized":false,"capturePermissionGranted":false}),
    )
}
