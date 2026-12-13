//! Pixel-derived ruled-document topology. This is deliberately not OCR: a
//! closed rule graph can establish cells and ink occupancy, not the meaning of
//! their contents. No supplied words, accessibility labels, fonts or learned
//! image models participate. Unsupported or incomplete topology abstains.

use super::{id, integer, raster, Source};
use raster::{Geometry, Region};
use serde_json::{json, Value};
use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::AtomicBool;

const MIN_RUN: usize = 10;
const MIN_INTERIOR: u32 = 6;
const MAX_RULE_THICKNESS: u32 = 6;
const MAX_AXES: usize = 17;
const MAX_TABLES: usize = 8;
const MAX_CELLS: usize = 256;

struct Mask(Vec<bool>);
impl Drop for Mask {
    fn drop(&mut self) {
        self.0.fill(false);
    }
}

#[derive(Debug)]
struct Cell {
    row: usize,
    column: usize,
    row_span: usize,
    column_span: usize,
    interior: [u32; 4],
    ink: usize,
}
#[derive(Debug)]
struct Table {
    region: usize,
    bounds: [u32; 4],
    xs: Vec<[u32; 2]>,
    ys: Vec<[u32; 2]>,
    cells: Vec<Cell>,
}
pub(super) struct Document {
    tables: Vec<Table>,
    rejections: Vec<(usize, &'static str)>,
    reason: &'static str,
}

fn bands(values: &[bool], offset: u32) -> Vec<[u32; 2]> {
    let mut result = Vec::new();
    let mut begin = None;
    for (i, present) in values.iter().copied().chain([false]).enumerate() {
        if present {
            begin.get_or_insert(i as u32 + offset);
        } else if let Some(first) = begin.take() {
            result.push([first, i as u32 + offset]);
        }
    }
    result
}

fn long_run(values: impl Iterator<Item = bool>) -> bool {
    let mut length = 0;
    for present in values {
        if present {
            length += 1;
            if length >= MIN_RUN {
                return true;
            }
        } else {
            length = 0;
        }
    }
    false
}

/// A separator is either supported at every longitudinal position or absent at
/// every position. A partly erased line is neither a merge nor a closed rule.
fn separator(values: impl Iterator<Item = bool>) -> Result<bool, &'static str> {
    let (mut any, mut every) = (false, true);
    for present in values {
        any |= present;
        every &= present;
    }
    if every {
        Ok(true)
    } else if !any {
        Ok(false)
    } else {
        Err("broken_or_ambiguous_grid_rule")
    }
}

fn root(parents: &[usize], mut at: usize) -> usize {
    while parents[at] != at {
        at = parents[at];
    }
    at
}
fn join(parents: &mut [usize], a: usize, b: usize) {
    let a = root(parents, a);
    let b = root(parents, b);
    parents[b] = a;
}

/// Separate the enclosing rule component from disconnected cell ink. Long
/// strokes in a word must not create fabricated row/column separators. The
/// repeated component calculation is bounded and checked against the actual
/// geometry region; failure to identify it abstains rather than substitutes.
fn component_mask(
    region: &Region,
    width: usize,
    mask: &[bool],
    cancel: &AtomicBool,
) -> Result<Option<Mask>, String> {
    let b = region.bounds;
    let seed = (b[0]..b[2])
        .map(|x| b[1] as usize * width + x as usize)
        .find(|&at| mask[at]);
    let Some(seed) = seed else {
        return Ok(None);
    };
    let mut result = Mask(vec![false; mask.len()]);
    let mut queue = VecDeque::from([seed]);
    result.0[seed] = true;
    let mut count = 0;
    let mut observed = [u32::MAX, u32::MAX, 0, 0];
    while let Some(at) = queue.pop_front() {
        if count % 256 == 0 {
            raster::checkpoint(cancel)?;
        }
        count += 1;
        let x = (at % width) as u32;
        let y = (at / width) as u32;
        observed[0] = observed[0].min(x);
        observed[1] = observed[1].min(y);
        observed[2] = observed[2].max(x + 1);
        observed[3] = observed[3].max(y + 1);
        for next in [
            if x > b[0] { Some(at - 1) } else { None },
            if x + 1 < b[2] { Some(at + 1) } else { None },
            if y > b[1] { Some(at - width) } else { None },
            if y + 1 < b[3] { Some(at + width) } else { None },
        ]
        .into_iter()
        .flatten()
        {
            if mask[next] && !result.0[next] {
                result.0[next] = true;
                queue.push_back(next);
            }
        }
    }
    if count != region.area || observed != b {
        return Ok(None);
    }
    Ok(Some(result))
}

fn interpret(
    region: &Region,
    index: usize,
    width: usize,
    mask: &[bool],
    cancel: &AtomicBool,
) -> Result<Result<Option<Table>, &'static str>, String> {
    let b = region.bounds;
    if b[2] - b[0] < 2 * MIN_INTERIOR + 3 || b[3] - b[1] < 2 * MIN_INTERIOR + 3 {
        return Ok(Ok(None));
    }
    let Some(component) = component_mask(region, width, mask, cancel)? else {
        return Ok(Err("ambiguous_enclosing_rule_component"));
    };
    let rules = &component.0;
    let mut horizontal = Vec::with_capacity((b[3] - b[1]) as usize);
    for y in b[1]..b[3] {
        raster::checkpoint(cancel)?;
        horizontal.push(long_run(
            (b[0]..b[2]).map(|x| rules[y as usize * width + x as usize]),
        ));
    }
    let mut vertical = Vec::with_capacity((b[2] - b[0]) as usize);
    for x in b[0]..b[2] {
        raster::checkpoint(cancel)?;
        vertical.push(long_run(
            (b[1]..b[3]).map(|y| rules[y as usize * width + x as usize]),
        ));
    }
    let xs = bands(&vertical, b[0]);
    let ys = bands(&horizontal, b[1]);
    // At least two ordered rows and columns are required for this bounded
    // interpretation. A plain box, paragraph or filled rectangle is not a table.
    if xs.len() < 3 || ys.len() < 3 {
        return Ok(Ok(None));
    }
    if xs.len() > MAX_AXES || ys.len() > MAX_AXES {
        return Ok(Err("grid_axis_budget_exceeded"));
    }
    if xs[0][0] != b[0]
        || xs.last().unwrap()[1] != b[2]
        || ys[0][0] != b[1]
        || ys.last().unwrap()[1] != b[3]
    {
        return Ok(Err("open_or_unresolved_outer_grid"));
    }
    for axis in [&xs, &ys] {
        if axis.iter().any(|r| r[1] - r[0] > MAX_RULE_THICKNESS) {
            return Ok(Err("thick_or_ambiguous_grid_rule"));
        }
        if axis.windows(2).any(|p| p[1][0] - p[0][1] < MIN_INTERIOR) {
            return Ok(Err("insufficient_cell_resolution"));
        }
    }
    let rows = ys.len() - 1;
    let cols = xs.len() - 1;
    if rows * cols > MAX_CELLS {
        return Ok(Err("grid_cell_budget_exceeded"));
    }
    let mut v = vec![false; rows * (cols + 1)];
    let mut h = vec![false; (rows + 1) * cols];
    for row in 0..rows {
        raster::checkpoint(cancel)?;
        for col in 0..=cols {
            v[row * (cols + 1) + col] =
                match separator((ys[row][1]..ys[row + 1][0]).map(|y| {
                    (xs[col][0]..xs[col][1]).any(|x| rules[y as usize * width + x as usize])
                })) {
                    Ok(state) => state,
                    Err(reason) => return Ok(Err(reason)),
                };
            if (col == 0 || col == cols) && !v[row * (cols + 1) + col] {
                return Ok(Err("open_or_unresolved_outer_grid"));
            }
        }
    }
    for row in 0..=rows {
        raster::checkpoint(cancel)?;
        for col in 0..cols {
            h[row * cols + col] =
                match separator((xs[col][1]..xs[col + 1][0]).map(|x| {
                    (ys[row][0]..ys[row][1]).any(|y| rules[y as usize * width + x as usize])
                })) {
                    Ok(state) => state,
                    Err(reason) => return Ok(Err(reason)),
                };
            if (row == 0 || row == rows) && !h[row * cols + col] {
                return Ok(Err("open_or_unresolved_outer_grid"));
            }
        }
    }
    // Segment interiors alone cannot prove that their crossings meet. A hole
    // at a junction breaks a rule graph even when every adjacent line survives.
    // Crossings wholly inside a merged cell need no rule support.
    for row in 0..=rows {
        raster::checkpoint(cancel)?;
        for col in 0..=cols {
            let incident = (col > 0 && h[row * cols + col - 1])
                || (col < cols && h[row * cols + col])
                || (row > 0 && v[(row - 1) * (cols + 1) + col])
                || (row < rows && v[row * (cols + 1) + col]);
            if incident
                && !(ys[row][0]..ys[row][1]).all(|y| {
                    (xs[col][0]..xs[col][1]).all(|x| rules[y as usize * width + x as usize])
                })
            {
                return Ok(Err("broken_grid_intersection"));
            }
        }
    }
    let mut parents: Vec<usize> = (0..rows * cols).collect();
    for row in 0..rows {
        for col in 0..cols {
            let at = row * cols + col;
            if col + 1 < cols && !v[row * (cols + 1) + col + 1] {
                join(&mut parents, at, at + 1);
            }
            if row + 1 < rows && !h[(row + 1) * cols + col] {
                join(&mut parents, at, at + cols);
            }
        }
    }
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for at in 0..parents.len() {
        groups.entry(root(&parents, at)).or_default().push(at);
    }
    let mut cells = Vec::with_capacity(groups.len());
    for slots in groups.values() {
        raster::checkpoint(cancel)?;
        let r0 = slots.iter().map(|s| s / cols).min().unwrap();
        let r1 = slots.iter().map(|s| s / cols).max().unwrap() + 1;
        let c0 = slots.iter().map(|s| s % cols).min().unwrap();
        let c1 = slots.iter().map(|s| s % cols).max().unwrap() + 1;
        if slots.len() != (r1 - r0) * (c1 - c0) {
            return Ok(Err("nonrectangular_merged_cell"));
        }
        for row in r0..r1 {
            for col in c0 + 1..c1 {
                if v[row * (cols + 1) + col] {
                    return Ok(Err("inconsistent_merged_cell_rules"));
                }
            }
        }
        for row in r0 + 1..r1 {
            for col in c0..c1 {
                if h[row * cols + col] {
                    return Ok(Err("inconsistent_merged_cell_rules"));
                }
            }
        }
        let interior = [xs[c0][1], ys[r0][1], xs[c1][0], ys[r1][0]];
        let mut ink = 0;
        for y in interior[1]..interior[3] {
            raster::checkpoint(cancel)?;
            for x in interior[0]..interior[2] {
                ink += usize::from(mask[y as usize * width + x as usize]);
            }
        }
        cells.push(Cell {
            row: r0 + 1,
            column: c0 + 1,
            row_span: r1 - r0,
            column_span: c1 - c0,
            interior,
            ink,
        });
    }
    cells.sort_by_key(|c| (c.row, c.column));
    Ok(Ok(Some(Table {
        region: index,
        bounds: b,
        xs,
        ys,
        cells,
    })))
}

pub(super) fn analyze(
    width: u32,
    rgb: &[u8],
    geometry: &Geometry,
    cancel: &AtomicBool,
) -> Result<Document, String> {
    raster::checkpoint(cancel)?;
    let mut result = Document {
        tables: Vec::new(),
        rejections: Vec::new(),
        reason: "no_supported_ruled_table",
    };
    if geometry.reason != "ok" {
        result.reason = "pixel_geometry_unavailable";
        return Ok(result);
    }
    let mut mask = Mask(Vec::with_capacity(rgb.len() / 3));
    for (i, p) in rgb.chunks_exact(3).enumerate() {
        if i % 1024 == 0 {
            raster::checkpoint(cancel)?;
        }
        mask.0
            .push((0..3).any(|c| p[c].abs_diff(geometry.background[c]) > 32));
    }
    let mut cell_budget = 0;
    for (i, region) in geometry.regions.iter().enumerate() {
        match interpret(region, i, width as usize, &mask.0, cancel)? {
            Ok(Some(table)) => {
                cell_budget += table.cells.len();
                if result.tables.len() == MAX_TABLES || cell_budget > MAX_CELLS {
                    result.tables.clear();
                    result.rejections.clear();
                    result.reason = "document_table_budget_exceeded";
                    return Ok(result);
                }
                result.tables.push(table);
            }
            Ok(None) => (),
            Err(reason) => result.rejections.push((i, reason)),
        }
    }
    result.reason = if !result.tables.is_empty() {
        "supported_ruled_cells"
    } else if !result.rejections.is_empty() {
        "ambiguous_or_unsupported_grid"
    } else {
        "no_supported_ruled_table"
    };
    raster::checkpoint(cancel)?;
    Ok(result)
}

fn table_id(s: &Source, index: usize) -> String {
    format!("p{}:t{:03}", &s.pixel_sha256[..12], index + 1)
}
fn cell_id(s: &Source, index: usize, c: &Cell) -> String {
    format!("{}:r{}c{}", table_id(s, index), c.row, c.column)
}
fn native(s: &Source, b: [u32; 4]) -> [u32; 4] {
    raster::native_bounds(b, s.width, s.height, s.native_width, s.native_height)
}
fn cell_json(s: &Source, index: usize, c: &Cell) -> Value {
    let area = (c.interior[2] - c.interior[0]) as usize * (c.interior[3] - c.interior[1]) as usize;
    json!({"id":cell_id(s,index,c),"tableId":table_id(s,index),"row":c.row,"column":c.column,
        "rowSpan":c.row_span,"columnSpan":c.column_span,"interiorBounds":c.interior,
        "nativeInteriorBounds":native(s,c.interior),"inkPixels":c.ink,"interiorPixels":area,
        "inkFraction":c.ink as f64/area as f64,"inkPresent":c.ink>0,
        "evidence":"closed_rule_topology_and_actual_cell_pixels","textContentRead":false,
        "contentMeaning":Value::Null})
}
fn table_json(s: &Source, index: usize, t: &Table) -> Value {
    let occupied = t.cells.iter().filter(|c| c.ink > 0).count();
    json!({"id":table_id(s,index),"supportRegionId":id(s,t.region),"bounds":t.bounds,
        "nativeBounds":native(s,t.bounds),"rowCount":t.ys.len()-1,"columnCount":t.xs.len()-1,
        "horizontalRuleBands":t.ys,"verticalRuleBands":t.xs,
        "cells":t.cells.iter().map(|c|cell_json(s,index,c)).collect::<Vec<_>>(),
        "occupiedCellCount":occupied,"emptyCellCount":t.cells.len()-occupied,
        "structure":"axis_aligned_ruled_cells","rowAndColumnIndexBase":1,
        "headerInferred":false,"textContentRead":false,"cellMeaningInferred":false})
}
pub(super) fn describe(s: &Source, d: &Document) -> Value {
    json!({"schema":"asterion.control.ruled-document/1","available":!d.tables.is_empty(),"reason":d.reason,
        "scope":"pixel_ruled_cell_structure","tables":d.tables.iter().enumerate().map(|(i,t)|table_json(s,i,t)).collect::<Vec<_>>(),
        "rejections":d.rejections.iter().map(|(i,reason)|json!({"supportRegionId":id(s,*i),"reason":reason})).collect::<Vec<_>>(),
        "allPageContentUnderstood":false,"textContentRead":false,"accessibilityTextUsed":false,
        "sourcePixelSha256":s.pixel_sha256,"rawPixelsRetained":false,
        "limits":{"minimumRows":2,"minimumColumns":2,"minimumRuleRunPixels":MIN_RUN,
            "minimumCellInteriorPixelsPerAxis":MIN_INTERIOR,"maximumRuleThicknessPixels":MAX_RULE_THICKNESS,
            "maximumTables":MAX_TABLES,"maximumCells":MAX_CELLS},
        "uncertainties":["Cell structure is inferred from complete axis-aligned contrast rules.",
            "Ink is a pixel measurement, not text, a value, a checkmark or a semantic label.",
            "Unruled, rotated, unresolved, broken and ambiguous grids are unsupported.",
            "Detected cell structure does not establish headers, reading language or control identity."]})
}

pub(super) fn is_query(kind: &str) -> bool {
    ["table_summary", "cell", "cell_at"].contains(&kind)
}

fn no_answer(kind: &str, reason: &str) -> Value {
    json!({"available":false,"kind":kind,"reason":reason,"text":Value::Null,"evidenceIds":[],
        "scope":"pixel_ruled_cell_structure","textContentRead":false})
}
pub(super) fn query(s: &Source, d: &Document, request: &Value) -> Result<Value, String> {
    let kind = request["kind"]
        .as_str()
        .ok_or("E_TYPE: document query kind")?;
    let indices = if kind == "cell" {
        let row = integer(request, "row")?;
        let col = integer(request, "column")?;
        if row == 0 || col == 0 {
            return Err("E_TYPE: document row and column are one-based".into());
        }
        let table = if request.get("tableIndex").is_some() {
            integer(request, "tableIndex")?
        } else {
            0
        };
        Some((row, col, table))
    } else {
        None
    };
    let point = if kind == "cell_at" {
        let x = integer(request, "x")?;
        let y = integer(request, "y")?;
        if x >= s.native_width as u64 || y >= s.native_height as u64 {
            return Err("E_TYPE: query coordinate outside native source".into());
        }
        Some((
            (x * s.width as u64 / s.native_width as u64) as u32,
            (y * s.height as u64 / s.native_height as u64) as u32,
        ))
    } else {
        None
    };
    if d.tables.is_empty() {
        return Ok(no_answer(kind, d.reason));
    }
    if kind == "table_summary" {
        return Ok(
            json!({"available":true,"kind":kind,"tableCount":d.tables.len(),
            "tables":d.tables.iter().enumerate().map(|(i,t)|json!({"tableId":table_id(s,i),
                "rowCount":t.ys.len()-1,"columnCount":t.xs.len()-1,"cellCount":t.cells.len(),
                "occupiedCellCount":t.cells.iter().filter(|c|c.ink>0).count()})).collect::<Vec<_>>(),
            "text":format!("{} supported ruled table(s) are visible; cell contents have not been read.",d.tables.len()),
            "evidenceIds":d.tables.iter().enumerate().map(|(i,_)|table_id(s,i)).collect::<Vec<_>>(),
            "scope":"pixel_ruled_cell_structure","textContentRead":false,"wholePageCoverageClaimed":false}),
        );
    }
    let selected = if let Some((row, col, index)) = indices {
        let Ok(index) = usize::try_from(index) else {
            return Ok(no_answer(kind, "table_index_unavailable"));
        };
        let Some(t) = d.tables.get(index) else {
            return Ok(no_answer(kind, "table_index_unavailable"));
        };
        let c = t.cells.iter().find(|c| {
            row >= c.row as u64
                && row < (c.row + c.row_span) as u64
                && col >= c.column as u64
                && col < (c.column + c.column_span) as u64
        });
        match c {
            Some(c) => (index, t, c),
            None => return Ok(no_answer(kind, "cell_outside_table")),
        }
    } else if let Some((x, y)) = point {
        let contains = |b: [u32; 4]| x >= b[0] && x < b[2] && y >= b[1] && y < b[3];
        let tables: Vec<_> = d
            .tables
            .iter()
            .enumerate()
            .filter(|(_, t)| contains(t.bounds))
            .collect();
        if tables.len() != 1 {
            return Ok(no_answer(
                kind,
                if tables.is_empty() {
                    "no_table_at_coordinate"
                } else {
                    "ambiguous_overlapping_tables"
                },
            ));
        }
        let (i, t) = tables[0];
        let cells: Vec<_> = t.cells.iter().filter(|c| contains(c.interior)).collect();
        if cells.len() != 1 {
            return Ok(no_answer(
                kind,
                if cells.is_empty() {
                    "point_on_grid_rule"
                } else {
                    "ambiguous_cell_interiors"
                },
            ));
        }
        (i, t, cells[0])
    } else {
        return Err("E_UNSUPPORTED: document query".into());
    };
    let (i, t, c) = selected;
    Ok(json!({"available":true,"kind":kind,"cell":cell_json(s,i,c),
        "text":format!("The cell starts at row {}, column {}, spans {} row(s) and {} column(s), and {} contrasting ink. Its contents have not been read.",
            c.row,c.column,c.row_span,c.column_span,if c.ink>0{"contains"}else{"contains no"}),
        "annotation":{"kind":"cell_outline","coordinateSpace":"native","bounds":native(s,c.interior),
            "sourceId":s.id,"generation":s.generation,"capturedElapsedMs":s.captured,"pixelSha256":s.pixel_sha256,
            "tableId":table_id(s,i),"cellId":cell_id(s,i,c),"actionAuthorized":false},
        "evidenceIds":[id(s,t.region),table_id(s,i),cell_id(s,i,c)],
        "scope":"pixel_ruled_cell_structure","textContentRead":false,"actionsAuthorized":false}))
}
