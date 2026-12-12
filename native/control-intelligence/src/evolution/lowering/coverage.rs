//! Mandatory runtime witnesses for each reachable region of a lowered
//! arithmetic expression. A guard may be below a product or quotient; varying
//! just one coordinate at a time misses intersections of short active ranges.
//! These are compilation checks, not observations or evolution challenges.
use super::{comparison::pending_cut, Domain, Expr, Meter};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

type Result<T> = std::result::Result<T, String>;

#[derive(Default)]
pub(super) struct Coverage {
    anchors: BTreeMap<Vec<i64>, Domain>,
    replayed: BTreeMap<Domain, i64>,
    splits: usize,
}

fn anchor(region: &Domain) -> Value {
    let mut point = json!({});
    for (name, &[lo, hi]) in region {
        point[name] = json!(0i64.clamp(lo, hi));
    }
    point
}

// A caller may order an explicit input's keys differently from the generated
// rows. Use the typed signature rather than the JSON serialization as its ID.
pub(super) fn key(point: &Value, domain: &Domain) -> Result<Vec<i64>> {
    domain
        .keys()
        .map(|name| {
            point[name]
                .as_i64()
                .ok_or_else(|| "E_VERIFY: missing cell coordinate".into())
        })
        .collect()
}

pub(super) fn plan(
    expr: &Expr,
    domain: &Domain,
    room: &mut u64,
    row_bytes: u128,
    meter: &mut Meter<'_>,
) -> Result<(Vec<Value>, Coverage)> {
    let mut coverage = Coverage::default();
    let mut points = Vec::new();
    if pending_cut(expr, domain, meter)?.is_none() {
        return Ok((points, coverage));
    }
    // Reserve conservatively before allocating the next frontier, input
    // records, output labels or receipt maps. Never publish partial coverage.
    let mut reserve = |rows: u128| -> Result<()> {
        *room = row_bytes
            .checked_mul(rows)
            .and_then(|n| u64::try_from(n).ok())
            .and_then(|n| room.checked_sub(n))
            .filter(|&n| n >= 16 << 20)
            .ok_or("E_RESOURCE: guard-cell replay exceeds the memory grant")?;
        Ok(())
    };
    reserve(1)?;
    let mut stack = vec![domain.clone()];
    while let Some(mut region) = stack.pop() {
        meter.charge(1 + 4 * domain.len() as u64)?;
        if let Some((axis, &cut)) = pending_cut(expr, &region, meter)? {
            reserve(4)?;
            let [lo, hi] = region[axis];
            if !(lo < cut && cut <= hi) {
                return Err("E_VERIFY: guard cut outside its cell".into());
            }
            coverage.splits += 1;
            // Keep each side of the actual cut, with all ancestor restrictions.
            for x in [cut - 1, cut] {
                let mut point = anchor(&region);
                point[axis] = json!(x);
                points.push(point);
            }
            let mut right = region.clone();
            right.insert(axis.clone(), [cut, hi]);
            region.insert(axis.clone(), [lo, cut - 1]);
            stack.push(right);
            stack.push(region);
        } else {
            reserve(2)?;
            let point = anchor(&region);
            if coverage
                .anchors
                .insert(key(&point, domain)?, region)
                .is_some()
            {
                return Err("E_VERIFY: overlapping guard-cell anchors".into());
            }
            points.push(point);
        }
    }
    Ok((points, coverage))
}

impl Coverage {
    pub(super) fn label(
        &mut self,
        coordinates: &[i64],
        agreed: i64,
        row: &mut Value,
    ) -> Result<()> {
        if let Some(region) = self.anchors.remove(coordinates) {
            row["guardCell"] = json!(region);
            if self.replayed.insert(region, agreed).is_some() {
                return Err("E_VERIFY: repeated guard cell".into());
            }
        }
        Ok(())
    }

    pub(super) fn receipt(self, domain: &Domain, meter: &mut Meter<'_>) -> Result<Option<Value>> {
        if self.splits == 0 {
            return Ok(None);
        }
        if !self.anchors.is_empty() || self.replayed.len() != self.splits + 1 {
            return Err("E_VERIFY: incomplete guard-cell replay".into());
        }
        // Sort by the full region bounds, independent of visit order, explicit
        // point order, entropy, or an arithmetic rewrite such as a*b -> b*a.
        let mut digest = Sha256::new();
        let mut exhausted = true;
        for (region, result) in &self.replayed {
            meter.charge(1 + region.len() as u64)?;
            for &[lo, hi] in region.values() {
                exhausted &= lo == hi;
                digest.update(lo.to_be_bytes());
                digest.update(hi.to_be_bytes());
                digest.update(0i64.clamp(lo, hi).to_be_bytes());
            }
            digest.update(result.to_be_bytes());
        }
        Ok(Some(
            json!({"checkedCells":self.replayed.len(),"boundaryRequests":self.splits*2,
            "inputOrder":domain.keys().collect::<Vec<_>>(),"domainExhausted":exhausted,
            "rowsSha256":format!("{:x}",digest.finalize()),
            "encoding":"Cells sorted by bounds; signed big-endian i64 lower, upper and anchor per axis then agreed output.",
            "scope":"WP09 and host integer replay at one anchor per reachable guard cell, plus adjacent checks per split. Not an equivalence or held-out assessment."}),
        ))
    }
}
