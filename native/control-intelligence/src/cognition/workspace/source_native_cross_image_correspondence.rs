//! Learn an independent source-role correspondence metric rather than infer
//! physical identity from image similarity. Only exact attributed original
//! role examples and actual crop features from the sibling learner supervise.
//! Cross-image evaluation withholds complete original source groups, even
//! from reference examples; observed same-role comparisons are not instance
//! identity, and different attributed roles are not physical negatives.
use super::*;
const VERSION: &str = "asterion.control.native-source-cross-image-correspondence/1";
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Metric {
    id: String,
    encoder: String,
    weights: [f64; 5],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fine_weights: Option<Vec<f64>>,
    context: bool,
    maximum_distance: f64,
    minimum_margin: f64,
    fit: BTreeSet<String>,
    selection: BTreeSet<String>,
    qualification: Quality,
}
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct Quality {
    compared: usize,
    correct_accepted: usize,
    incorrect_accepted: usize,
    per_role: BTreeMap<String, (usize, usize)>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    per_source_group: BTreeMap<String, (usize, usize)>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Retained {
    active: Metric,
    predecessor: Option<Metric>,
}
fn encoder(x: &Crop) -> &str {
    x.descriptor["actualNativeSourceEncoderSha256"]
        .as_str()
        .unwrap_or("")
}
fn separate(a: &Crop, b: &Crop) -> bool {
    a.group != b.group
        && a.pin != b.pin
        && a.crop_pin != b.crop_pin
        && a.source_root != b.source_root
        && encoder(a) == encoder(b)
}
fn feature(x: &Crop, k: &str) -> Option<Vec<f64>> {
    serde_json::from_value(x.descriptor[k].clone()).ok()
}
fn cosine(a: &[f64], b: &[f64]) -> Option<f64> {
    if a.len() != b.len() || a.is_empty() {
        return None;
    }
    let dot = a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
    let n =
        a.iter().map(|x| x * x).sum::<f64>().sqrt() * b.iter().map(|x| x * x).sum::<f64>().sqrt();
    if n <= 1e-12 || !dot.is_finite() {
        return None;
    }
    Some((1. - (dot / n).clamp(-1., 1.)) * 0.5)
}
fn area(b: [f64; 4]) -> f64 {
    (b[2] - b[0]) * (b[3] - b[1])
}
fn relative(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    let w = (a[2] - a[0] + b[2] - b[0]) * 0.5;
    let h = (a[3] - a[1] + b[3] - b[1]) * 0.5;
    [
        ((b[0] + b[2] - a[0] - a[2]) * 0.5 / w).tanh(),
        ((b[1] + b[3] - a[1] - a[3]) * 0.5 / h).tanh(),
        (area(b) / area(a)).ln().tanh(),
        overlap(a, b),
    ]
}
type Context<'a> = BTreeMap<String, &'a Experience>;
fn context<'a>(x: &Crop, rows: &[&'a Experience]) -> Context<'a> {
    let mut choices = BTreeMap::<String, Vec<&Experience>>::new();
    for e in rows {
        if e.crop.scope == x.scope
            && e.crop.group == x.group
            && e.crop.crop_pin != x.crop_pin
            && overlap(e.crop.bounds, x.bounds) < 0.4
        {
            choices.entry(e.label.clone()).or_default().push(*e);
        }
    }
    choices
        .into_iter()
        .filter_map(|(name, v)| {
            if v.len() == 1 {
                Some((name, v[0]))
            } else {
                None
            }
        })
        .collect()
}
fn context_distance(
    a: &Crop,
    b: &Crop,
    ca: &Context<'_>,
    cb: &Context<'_>,
    witness: bool,
) -> (Option<f64>, Vec<SourceRef>, Vec<Value>) {
    let mut distances = vec![];
    let mut refs = vec![];
    let mut roles = vec![];
    for (k, x) in ca {
        let Some(y) = cb.get(k) else { continue };
        if !separate(&x.crop, &y.crop) {
            continue;
        }
        let u = relative(a.bounds, x.crop.bounds);
        let v = relative(b.bounds, y.crop.bounds);
        distances.push(u.iter().zip(v).map(|(a, b)| (a - b).abs()).sum::<f64>() / 7.);
        if witness {
            refs.extend(x.source_refs.clone());
            refs.extend(y.source_refs.clone());
            roles.push(json!({"actualIndependentlyAttributedAnchorRole":k,"actualFirstSourceAnchorProofDigest":x.proof_digest,"actualSecondSourceAnchorProofDigest":y.proof_digest,"actualFirstSourceRelativeAnchorGeometry":u,"actualSecondSourceRelativeAnchorGeometry":v,"actualRelativeGeometryComponents":["normalized-horizontal-displacement","normalized-vertical-displacement","relative-area-log-ratio","bounding-box-intersection-over-union"],"actualFirstAndSecondExactSourceBounds":[[a.bounds,x.crop.bounds],[b.bounds,y.crop.bounds]],"roleConditionedGeometryNotPhysicalIdentity":true}));
        }
    }
    if distances.is_empty() {
        (None, vec![], vec![])
    } else {
        (
            Some(distances.iter().sum::<f64>() / distances.len() as f64),
            proof(refs),
            roles,
        )
    }
}
#[derive(Clone)]
struct Features {
    v: [f64; 5],
    context: bool,
    refs: Vec<SourceRef>,
    roles: Vec<Value>,
}
struct NativeChannels {
    base: Vec<f64>,
    spatial: Vec<f64>,
}
fn channels(a: &Crop) -> Option<NativeChannels> {
    let base = feature(a, "actualNativeOpenConceptBaseFeature")?;
    let spatial = feature(a, "actualNativeOpenConceptSpatialFeature")?;
    (base.len() == 420 && spatial.len() == 512).then_some(NativeChannels { base, spatial })
}
fn features(
    a: &Crop,
    b: &Crop,
    x: &NativeChannels,
    y: &NativeChannels,
    ca: &Context<'_>,
    cb: &Context<'_>,
    witness: bool,
) -> Option<Features> {
    if !separate(a, b) {
        return None;
    }
    let (d, refs, roles) = context_distance(a, b, ca, cb, witness);
    Some(Features {
        v: [
            cosine(&x.base[..96], &y.base[..96])?,
            cosine(&x.base[96..384], &y.base[96..384])?,
            cosine(&x.base[384..], &y.base[384..])?,
            cosine(&x.spatial, &y.spatial)?,
            d.unwrap_or(0.),
        ],
        context: d.is_some(),
        refs,
        roles,
    })
}
// Each original native encoder channel retains its own scale, but experience
// can learn which individual coordinates distinguish corresponding roles.
// Positive shrinkage preserves every coordinate, including rare observations.
// Old retained metrics omit fineWeights and execute their original distance.
const CHANNEL_LENGTHS: [usize; 4] = [96, 288, 36, 512];
const FEATURE_COUNT: usize = 932;
fn blocks(x: &NativeChannels) -> [&[f64]; 4] {
    [&x.base[..96], &x.base[96..384], &x.base[384..], &x.spatial]
}
fn weighted_cosine(a: &[f64], b: &[f64], w: &[f64]) -> Option<f64> {
    if a.len() != b.len() || a.len() != w.len() {
        return None;
    }
    let (mut dot, mut na, mut nb) = (0., 0., 0.);
    for ((x, y), z) in a.iter().zip(b).zip(w) {
        dot += x * y * z;
        na += x * x * z;
        nb += y * y * z;
    }
    let n = na.sqrt() * nb.sqrt();
    if n <= 1e-12 || !dot.is_finite() || !n.is_finite() {
        return None;
    }
    Some((1. - (dot / n).clamp(-1., 1.)) * 0.5)
}
fn coordinate_distances(
    x: &Features,
    weights: Option<&[f64]>,
    channels: Option<(&NativeChannels, &NativeChannels)>,
) -> Option<[f64; 5]> {
    let mut v = x.v;
    if let Some(w) = weights {
        let (a, b) = channels?;
        let mut offset = 0;
        for (i, (u, z)) in blocks(a).into_iter().zip(blocks(b)).enumerate() {
            let end = offset + u.len();
            v[i] = weighted_cosine(u, z, w.get(offset..end)?)?;
            offset = end;
        }
    }
    Some(v)
}
fn distance(
    x: &Features,
    m: &Metric,
    channels: Option<(&NativeChannels, &NativeChannels)>,
) -> Option<(f64, [f64; 5])> {
    if m.context && !x.context {
        return None;
    }
    let v = coordinate_distances(x, m.fine_weights.as_deref(), channels)?;
    let d = v.iter().zip(&m.weights).map(|(x, y)| x * y).sum::<f64>();
    d.is_finite().then_some((d, v))
}
struct Pair {
    a: usize,
    b: usize,
    f: Features,
}
struct PairSet {
    pairs: Vec<Pair>,
    encoded: Vec<Option<NativeChannels>>,
}
fn pairs(rows: &[&Experience], work: &mut u64, c: &AtomicBool) -> Result<Option<PairSet>, String> {
    let n = rows.len();
    let cost = (n as u64).saturating_mul(n as u64);
    if cost > *work {
        return Ok(None);
    }
    *work -= cost;
    let ctx = rows
        .iter()
        .map(|e| context(&e.crop, rows))
        .collect::<Vec<_>>();
    let encoded = rows.iter().map(|e| channels(&e.crop)).collect::<Vec<_>>();
    let mut out = vec![];
    for i in 0..n {
        stop(c)?;
        for j in i + 1..n {
            let (Some(x), Some(y)) = (&encoded[i], &encoded[j]) else {
                continue;
            };
            if let Some(f) = features(&rows[i].crop, &rows[j].crop, x, y, &ctx[i], &ctx[j], false) {
                out.push(Pair { a: i, b: j, f });
            }
        }
    }
    Ok(Some(PairSet {
        pairs: out,
        encoded,
    }))
}
fn learn(
    rows: &[&Experience],
    p: &PairSet,
    context: bool,
    baseline: bool,
    fine: Option<&[f64]>,
) -> Option<[f64; 5]> {
    let dim = if context { 5 } else { 4 };
    if baseline {
        let mut w = [0.; 5];
        for x in &mut w[..dim] {
            *x = 1. / dim as f64;
        }
        return Some(w);
    }
    let mut sums = [[0.; 5]; 2];
    let mut counts = [0usize; 2];
    for x in &p.pairs {
        if context && !x.f.context {
            continue;
        }
        let y = usize::from(rows[x.a].label != rows[x.b].label);
        let v = coordinate_distances(
            &x.f,
            fine,
            p.encoded[x.a].as_ref().zip(p.encoded[x.b].as_ref()),
        )?;
        counts[y] += 1;
        for i in 0..dim {
            sums[y][i] += v[i];
        }
    }
    if counts.iter().any(|x| *x == 0) {
        return None;
    }
    let mut w = [0.; 5];
    for i in 0..dim {
        w[i] = (sums[1][i] / counts[1] as f64 - sums[0][i] / counts[0] as f64).max(0.);
    }
    let n = w.iter().sum::<f64>();
    if n <= 1e-8 {
        return None;
    }
    for x in &mut w {
        *x /= n;
    }
    Some(w)
}
fn learn_fine(
    rows: &[&Experience],
    p: &PairSet,
    c: &AtomicBool,
) -> Result<Option<Vec<f64>>, String> {
    // Aggregate exactly once per source-separated pair; do not retain an
    // O(pairs * features) matrix or include selection examples.
    let mut sums = vec![vec![0.; FEATURE_COUNT]; 2];
    let mut squares = vec![vec![0.; FEATURE_COUNT]; 2];
    let group_pair = |x: &Pair| {
        let a = rows[x.a].crop.group.as_str();
        let b = rows[x.b].crop.group.as_str();
        (
            usize::from(rows[x.a].label != rows[x.b].label),
            a.min(b),
            a.max(b),
        )
    };
    let mut group_counts = BTreeMap::new();
    for x in &p.pairs {
        stop(c)?;
        *group_counts.entry(group_pair(x)).or_insert(0usize) += 1;
    }
    let mut counts = [0usize; 2];
    for key in group_counts.keys() {
        counts[key.0] += 1;
    }
    if counts.contains(&0) {
        return Ok(None);
    }
    for x in &p.pairs {
        stop(c)?;
        let (Some(a), Some(b)) = (&p.encoded[x.a], &p.encoded[x.b]) else {
            continue;
        };
        let key = group_pair(x);
        let class = key.0;
        // A densely segmented original image pair has exactly the same
        // total learning mass as a sparse pair, not hundreds of votes.
        let mass = 1. / group_counts[&key] as f64;
        let mut offset = 0;
        for (u, v) in blocks(a).into_iter().zip(blocks(b)) {
            let nu = u.iter().map(|x| x * x).sum::<f64>().sqrt();
            let nv = v.iter().map(|x| x * x).sum::<f64>().sqrt();
            if nu <= 1e-12 || nv <= 1e-12 || !nu.is_finite() || !nv.is_finite() {
                return Ok(None);
            }
            for (i, (a, b)) in u.iter().zip(v).enumerate() {
                let d = (a / nu - b / nv).powi(2);
                sums[class][offset + i] += d * mass;
                squares[class][offset + i] += d * d * mass;
            }
            offset += u.len();
        }
    }
    if counts.contains(&0) {
        return Ok(None);
    }
    // The sample size is independent source-pair diversity, not the
    // combinatorial number of crops cut from the same few images.
    let effective = counts.into_iter().min().unwrap_or(0) as f64;
    let shrink = effective / (effective + 8.);
    let mut out = Vec::with_capacity(FEATURE_COUNT);
    let mut offset = 0;
    for n in CHANNEL_LENGTHS {
        let mut scores = Vec::with_capacity(n);
        for i in offset..offset + n {
            let a = sums[0][i] / counts[0] as f64;
            let b = sums[1][i] / counts[1] as f64;
            let var = (squares[0][i] / counts[0] as f64 - a * a).max(0.)
                + (squares[1][i] / counts[1] as f64 - b * b).max(0.);
            let score = ((b - a) / (var.sqrt() + (a + b) * 0.1 + 1e-12)).max(0.);
            scores.push(score);
        }
        let total = scores.iter().sum::<f64>();
        for x in scores {
            out.push(if total > 1e-12 {
                (1. - shrink) + shrink * x * n as f64 / total
            } else {
                1.
            });
        }
        offset += n;
    }
    Ok(out.iter().all(|x| x.is_finite() && *x > 0.).then_some(out))
}
struct Ranking {
    role: String,
    lead: f64,
    margin: f64,
}
fn rankings(rows: &[&Experience], p: &PairSet, m: &Metric) -> Vec<(usize, Ranking)> {
    let mut ranks = vec![BTreeMap::<String, f64>::new(); rows.len()];
    for x in &p.pairs {
        let encoded = p.encoded[x.a].as_ref().zip(p.encoded[x.b].as_ref());
        let Some((d, _)) = distance(&x.f, m, encoded) else {
            continue;
        };
        for (a, b) in [(x.a, x.b), (x.b, x.a)] {
            if let Some(e) = ranks[a].get_mut(&rows[b].label) {
                *e = e.min(d);
            } else {
                ranks[a].insert(rows[b].label.clone(), d);
            }
        }
    }
    ranks
        .into_iter()
        .enumerate()
        .filter_map(|(i, r)| {
            if !r.contains_key(&rows[i].label) || r.len() < 2 {
                return None;
            }
            let mut r = r.into_iter().collect::<Vec<_>>();
            r.sort_by(|x, y| x.1.total_cmp(&y.1));
            Some((
                i,
                Ranking {
                    role: r[0].0.clone(),
                    lead: r[0].1,
                    margin: r[1].1 - r[0].1,
                },
            ))
        })
        .collect()
}
fn calibration(rows: &[&Experience], p: &PairSet, m: &Metric) -> Option<(f64, f64)> {
    let r = rankings(rows, p, m);
    let mut good = r
        .iter()
        .filter(|(i, v)| v.role == rows[*i].label && v.margin > 1e-6)
        .collect::<Vec<_>>();
    if good.len() < 2 {
        return None;
    }
    good.sort_by(|a, b| a.1.lead.total_cmp(&b.1.lead));
    let maximum = good[good.len() / 2].1.lead;
    let minimum = good
        .iter()
        .map(|x| x.1.margin)
        .fold(f64::INFINITY, f64::min)
        * 0.5;
    Some((maximum, minimum))
}
fn quality(rows: &[&Experience], p: &PairSet, m: &Metric) -> Quality {
    let mut q = Quality::default();
    for (i, r) in rankings(rows, p, m) {
        q.compared += 1;
        let role = q.per_role.entry(rows[i].label.clone()).or_default();
        let source_group = q
            .per_source_group
            .entry(rows[i].crop.group.clone())
            .or_default();
        if r.lead <= m.maximum_distance && r.margin >= m.minimum_margin {
            if r.role == rows[i].label {
                q.correct_accepted += 1;
                role.0 += 1;
                source_group.0 += 1;
            } else {
                q.incorrect_accepted += 1;
                role.1 += 1;
                source_group.1 += 1;
            }
        }
    }
    q
}
fn nonregression(a: &Quality, b: &Quality) -> bool {
    a.compared == b.compared
        && b.incorrect_accepted <= a.incorrect_accepted
        && a.per_role
            .iter()
            .all(|(k, (ok, bad))| b.per_role.get(k).is_some_and(|(x, y)| x >= ok && y <= bad))
        && a.per_source_group.iter().all(|(k, (ok, bad))| {
            b.per_source_group
                .get(k)
                .is_some_and(|(x, y)| x >= ok && y <= bad)
        })
}
fn id(m: &Metric) -> String {
    if let Some(w) = &m.fine_weights {
        fingerprint(&(
            "source-coordinate-metric-v1",
            &m.encoder,
            m.weights,
            w,
            m.context,
            m.maximum_distance,
            m.minimum_margin,
            &m.fit,
            &m.selection,
            &m.qualification,
        ))
    } else {
        fingerprint(&(
            &m.encoder,
            m.weights,
            m.context,
            m.maximum_distance,
            m.minimum_margin,
            &m.fit,
            &m.selection,
            &m.qualification,
        ))
    }
}
fn valid(m: &Metric, known: &BTreeSet<String>, rows: &[Experience]) -> bool {
    let fit = rows
        .iter()
        .filter(|r| m.fit.contains(&r.proof_digest))
        .collect::<Vec<_>>();
    let held = rows
        .iter()
        .filter(|r| m.selection.contains(&r.proof_digest))
        .collect::<Vec<_>>();
    groups(&fit).is_disjoint(&groups(&held))
        && fit.iter().all(|a| {
            held.iter().all(|b| {
                a.crop.pin != b.crop.pin
                    && a.crop.crop_pin != b.crop.crop_pin
                    && a.crop.source_root != b.crop.source_root
            })
        })
        && fit
            .iter()
            .chain(&held)
            .all(|r| encoder(&r.crop) == m.encoder)
        && m.id == id(m)
        && m.fit.is_disjoint(&m.selection)
        && m.fit.is_subset(known)
        && m.selection.is_subset(known)
        && m.qualification.correct_accepted > 0
        && m.qualification.incorrect_accepted == 0
        && m.weights.iter().all(|x| x.is_finite() && *x >= 0.)
        && m.fine_weights
            .as_ref()
            .is_none_or(|w| w.len() == FEATURE_COUNT && w.iter().all(|x| x.is_finite() && *x > 0.))
        && m.maximum_distance.is_finite()
        && m.minimum_margin > 0.
}
fn pool<'a>(rows: &[&'a Experience], groups: &BTreeSet<String>) -> Vec<&'a Experience> {
    rows.iter()
        .copied()
        .filter(|r| groups.contains(&r.crop.group))
        .collect()
}
fn groups(rows: &[&Experience]) -> BTreeSet<String> {
    rows.iter().map(|r| r.crop.group.clone()).collect()
}
fn refs(rows: &[&Experience]) -> BTreeSet<String> {
    rows.iter().map(|r| r.proof_digest.clone()).collect()
}
fn partition(
    rows: &[&Experience],
    old: Option<&Metric>,
) -> Option<(BTreeSet<String>, BTreeSet<String>)> {
    let all = groups(rows);
    let prior = rows
        .iter()
        .filter(|r| {
            old.is_some_and(|m| {
                m.fit.contains(&r.proof_digest) || m.selection.contains(&r.proof_digest)
            })
        })
        .copied()
        .collect::<Vec<_>>();
    let prior_groups = groups(&prior);
    let available = all.difference(&prior_groups).cloned().collect::<Vec<_>>();
    if available.len() < if old.is_some() { 3 } else { 4 } {
        return None;
    }
    let mut held = BTreeSet::new();
    for (i, g) in available.iter().enumerate() {
        if i % 3 == 0 {
            held.insert(g.clone());
        }
    }
    if held.len() < 2 {
        held.insert(available.last()?.clone());
    }
    let prior_held = rows
        .iter()
        .filter(|r| old.is_some_and(|m| m.selection.contains(&r.proof_digest)))
        .copied()
        .collect::<Vec<_>>();
    let previous_selection = groups(&prior_held);
    let fit = all
        .difference(&held)
        .filter(|g| !previous_selection.contains(*g))
        .cloned()
        .collect::<BTreeSet<_>>();
    if fit.len() < 2 || held.len() < 2 {
        return None;
    }
    Some((fit, held))
}
fn candidate(
    rows: &[&Experience],
    old: Option<&Metric>,
    fine_allowed: bool,
    work: &mut u64,
    c: &AtomicBool,
) -> Result<Option<(Metric, Value)>, String> {
    let Some((fit_groups, held_groups)) = partition(rows, old) else {
        return Ok(None);
    };
    let fit = pool(rows, &fit_groups);
    let held = pool(rows, &held_groups);
    if fit.iter().any(|a| {
        held.iter().any(|b| {
            a.crop.pin == b.crop.pin
                || a.crop.crop_pin == b.crop.crop_pin
                || a.crop.source_root == b.crop.source_root
        })
    }) {
        return Ok(None);
    }
    let Some(fp) = pairs(&fit, work, c)? else {
        return Ok(None);
    };
    let Some(hp) = pairs(&held, work, c)? else {
        return Ok(None);
    };
    let prior_held = rows
        .iter()
        .filter(|r| old.is_some_and(|m| m.selection.contains(&r.proof_digest)))
        .copied()
        .collect::<Vec<_>>();
    let Some(pp) = pairs(&prior_held, work, c)? else {
        return Ok(None);
    };
    let mut variants = vec![];
    // Charge the additional coordinate pass and three ranking passes. A
    // resource-deferred fine candidate must not consume the cohort's chance
    // to improve or displace an existing viable channel model.
    let fine_cost = (fp.pairs.len() as u64)
        .saturating_mul(8)
        .saturating_add((hp.pairs.len() as u64).saturating_mul(2))
        .saturating_add((pp.pairs.len() as u64).saturating_mul(2));
    let fine = if fine_allowed && fine_cost <= *work {
        *work -= fine_cost;
        learn_fine(&fit, &fp, c)?
    } else {
        None
    };
    for context in [false, true] {
        for baseline in [false, true] {
            stop(c)?;
            for fine_weights in [None, if baseline { None } else { fine.clone() }]
                .into_iter()
                .enumerate()
                .filter_map(|(i, w)| if i == 0 || w.is_some() { Some(w) } else { None })
            {
                let Some(w) = learn(&fit, &fp, context, baseline, fine_weights.as_deref()) else {
                    continue;
                };
                let mut m = Metric {
                    id: String::new(),
                    encoder: encoder(&fit[0].crop).into(),
                    weights: w,
                    fine_weights,
                    context,
                    maximum_distance: 0.,
                    minimum_margin: 0.,
                    fit: refs(&fit),
                    selection: refs(&held),
                    qualification: Quality::default(),
                };
                let Some((max, min)) = calibration(&fit, &fp, &m) else {
                    continue;
                };
                m.maximum_distance = max;
                m.minimum_margin = min;
                let q = quality(&fit, &fp, &m);
                variants.push((q, baseline, m));
            }
        }
    }
    // Representation choice only sees fit groups; held comparisons may reject,
    // never select another channel. Compare an equivalently calibrated baseline.
    variants.sort_by(|a, b| {
        a.0.incorrect_accepted
            .cmp(&b.0.incorrect_accepted)
            .then(b.0.correct_accepted.cmp(&a.0.correct_accepted))
            .then(a.1.cmp(&b.1))
            .then(a.2.fine_weights.is_some().cmp(&b.2.fine_weights.is_some()))
    });
    let Some((_, false, mut m)) = variants.first().cloned() else {
        return Ok(None);
    };
    let strongest_coarse = variants
        .iter()
        .find(|(_, b, x)| !*b && x.fine_weights.is_none())
        .map(|(_, _, x)| x.clone());
    let Some((_, _, baseline)) = variants
        .into_iter()
        .find(|(_, b, x)| *b && x.context == m.context)
    else {
        return Ok(None);
    };
    let b = quality(&held, &hp, &baseline);
    let q = quality(&held, &hp, &m);
    if q.correct_accepted <= b.correct_accepted
        || q.incorrect_accepted != 0
        || !nonregression(&b, &q)
    {
        return Ok(None);
    }
    let mut coarse_comparison = Value::Null;
    if m.fine_weights.is_some() {
        if let Some(coarse) = strongest_coarse {
            let coarse_quality = quality(&held, &hp, &coarse);
            if q.correct_accepted <= coarse_quality.correct_accepted
                || !nonregression(&coarse_quality, &q)
            {
                return Ok(None);
            }
            coarse_comparison = json!(coarse_quality);
        }
    }
    let mut prior_comparison = Value::Null;
    if let Some(old) = old {
        let old_new = quality(&held, &hp, old);
        let old_prior = quality(&prior_held, &pp, old);
        let new_prior = quality(&prior_held, &pp, &m);
        if q.correct_accepted <= old_new.correct_accepted
            || !nonregression(&old_new, &q)
            || !nonregression(&old_prior, &new_prior)
        {
            return Ok(None);
        }
        prior_comparison = json!({"actualPriorOnEntirelyNewSelection":old_new,"actualPriorOnOriginalSelection":old_prior,"actualCandidateOnOriginalSelection":new_prior});
    }
    m.qualification = q.clone();
    m.id = id(&m);
    let receipt = json!({"actualNativeLearnedCrossSourceMetricId":m.id,"actualLearnedCoordinateCount":m.fine_weights.as_ref().map(Vec::len).unwrap_or(0),"actualFitGroups":fit_groups,"actualEntirelyExcludedSelectionGroups":held_groups,"actualEqualChannelBaseline":b,"actualStrongestCoarseFitCandidateOnSelection":coarse_comparison,"actualLearnedCorrespondenceSelection":q,"actualPriorComparison":prior_comparison,"actualSelectionIsSourceSeparatedInternalNotExternalHeld":true});
    Ok(Some((m, receipt)))
}
pub(super) fn analyze(
    scene: &mut Scene,
    s: &Interaction,
    rows: &[Experience],
    crops: &BTreeMap<String, Crop>,
    memory: u64,
    mut work: u64,
    c: &AtomicBool,
) -> Result<Value, String> {
    let prior = &s.discourse[KEY]["actualCrossImageCorrespondence"];
    let known = rows
        .iter()
        .map(|r| r.proof_digest.clone())
        .collect::<BTreeSet<_>>();
    let mut active = serde_json::from_value::<Retained>(prior["actualRetainedMetric"].clone())
        .ok()
        .and_then(|mut r| {
            if !valid(&r.active, &known, rows) {
                r.active = r.predecessor.take().filter(|m| valid(m, &known, rows))?;
            }
            if r.predecessor
                .as_ref()
                .is_some_and(|m| !valid(m, &known, rows))
            {
                r.predecessor = None;
            }
            Some(r)
        });
    let mut cohorts = BTreeMap::<String, Vec<&Experience>>::new();
    for e in rows {
        cohorts.entry(encoder(&e.crop).into()).or_default().push(e);
    }
    let mut attempted = prior["actualLastComparedCohort"]
        .as_str()
        .unwrap_or("")
        .to_owned();
    let mut selection = Value::Null;
    for (enc, cohort) in &cohorts {
        if active.as_ref().is_some_and(|r| r.active.encoder != *enc) {
            continue;
        }
        let old = active.as_ref().map(|r| &r.active);
        let Some((fit_groups, held_groups)) = partition(cohort, old) else {
            continue;
        };
        let fit_count = cohort
            .iter()
            .filter(|r| fit_groups.contains(&r.crop.group))
            .count() as u64;
        let held_count = cohort
            .iter()
            .filter(|r| held_groups.contains(&r.crop.group))
            .count() as u64;
        let old_count = cohort
            .iter()
            .filter(|r| old.is_some_and(|m| m.selection.contains(&r.proof_digest)))
            .count() as u64;
        let square = |n: u64| n.saturating_mul(n);
        let pair_bound = |n: u64| n.saturating_mul(n.saturating_sub(1)) / 2;
        let cost = square(fit_count)
            .saturating_add(square(held_count))
            .saturating_add(square(old_count));
        let extra = pair_bound(fit_count)
            .saturating_mul(8)
            .saturating_add(pair_bound(held_count).saturating_mul(2))
            .saturating_add(pair_bound(old_count).saturating_mul(2));
        let fine_allowed = cost.saturating_add(extra) <= work;
        // A newly affordable comparison gets its own attempt identity, so a
        // small foreground grant cannot permanently exhaust learned growth.
        let stamp = fingerprint(&(
            "source-coordinate-metric-v1",
            refs(cohort),
            fine_allowed,
            old.map(|m| &m.id),
        ));
        if attempted == stamp || cost > work || memory < 16 << 20 {
            continue;
        }
        let encoded_bytes = fit_count
            .saturating_add(held_count)
            .saturating_add(old_count)
            .saturating_mul(FEATURE_COUNT as u64 * 8);
        let pair_bytes = pair_bound(fit_count)
            .saturating_add(pair_bound(held_count))
            .saturating_add(pair_bound(old_count))
            .saturating_mul(std::mem::size_of::<Pair>() as u64);
        if encoded_bytes.saturating_add(pair_bytes) > memory / 4 {
            continue;
        }
        if old.is_some_and(|m| m.fine_weights.is_some()) && !fine_allowed {
            continue;
        }
        let result = candidate(cohort, old, fine_allowed, &mut work, c)?;
        attempted = stamp.clone();
        if let Some((m, r)) = result {
            selection = r;
            active = Some(Retained {
                active: m,
                predecessor: active.map(|r| r.active),
            });
        } else {
            selection = json!({"actualCohortCompared":stamp,"actualCompetitiveCorrespondenceAdmitted":false});
        }
        break;
    }
    let mut transfer = vec![];
    let mut proposals = vec![];
    let mut used = 0u64;
    let mut deferred = 0usize;
    let mut reciprocal = BTreeMap::<(String, Scope), Vec<(String, f64)>>::new();
    let mut incomplete = BTreeSet::<Scope>::new();
    let mut reciprocal_margin = 0.;
    let mut reciprocal_bytes = 0u64;
    if let Some(r) = &active {
        let m = &r.active;
        reciprocal_margin = m.minimum_margin;
        let source = cohorts.get(&m.encoder).cloned().unwrap_or_default();
        let fit = source
            .iter()
            .copied()
            .filter(|x| m.fit.contains(&x.proof_digest))
            .collect::<Vec<_>>();
        let training_groups = groups(
            &source
                .iter()
                .copied()
                .filter(|x| {
                    m.fit.contains(&x.proof_digest) || m.selection.contains(&x.proof_digest)
                })
                .collect::<Vec<_>>(),
        );
        let model_refs = proof(
            source
                .iter()
                .filter(|x| {
                    m.fit.contains(&x.proof_digest) || m.selection.contains(&x.proof_digest)
                })
                .flat_map(|x| x.source_refs.clone())
                .collect(),
        );
        let fit_context = fit
            .iter()
            .map(|r| context(&r.crop, &fit))
            .collect::<Vec<_>>();
        let fit_encoded = fit.iter().map(|r| channels(&r.crop)).collect::<Vec<_>>();
        for crop in crops
            .values()
            .filter(|x| encoder(x) == m.encoder && !training_groups.contains(&x.group))
        {
            stop(c)?;
            let comparison_cost =
                (fit.len() as u64).saturating_mul(if m.fine_weights.is_some() { 2 } else { 1 });
            if comparison_cost > work {
                deferred += 1;
                incomplete.insert(crop.scope.clone());
                continue;
            }
            work -= comparison_cost;
            let target_context = context(crop, &source);
            let Some(target_encoded) = channels(crop) else {
                incomplete.insert(crop.scope.clone());
                continue;
            };
            let mut best = BTreeMap::<String, (f64, &Experience, Features)>::new();
            for (i, e) in fit.iter().enumerate() {
                let present = scene.occurrences.contains_key(&e.crop.occurrence);
                let Some(encoded) = &fit_encoded[i] else {
                    if present && separate(crop, &e.crop) {
                        incomplete.insert(crop.scope.clone());
                        incomplete.insert(e.crop.scope.clone());
                    }
                    continue;
                };
                let Some(mut f) = features(
                    crop,
                    &e.crop,
                    &target_encoded,
                    encoded,
                    &target_context,
                    &fit_context[i],
                    true,
                ) else {
                    if present && separate(crop, &e.crop) {
                        incomplete.insert(crop.scope.clone());
                        incomplete.insert(e.crop.scope.clone());
                    }
                    continue;
                };
                let Some((d, metric_distances)) = distance(&f, m, Some((&target_encoded, encoded)))
                else {
                    if present {
                        incomplete.insert(crop.scope.clone());
                        incomplete.insert(e.crop.scope.clone());
                    }
                    continue;
                };
                f.v = metric_distances;
                if present && reciprocal_bytes.saturating_add(1024) <= memory / 24 {
                    reciprocal_bytes += 1024;
                    let keys = [
                        (
                            (crop.occurrence.clone(), e.crop.scope.clone()),
                            e.crop.occurrence.clone(),
                        ),
                        (
                            (e.crop.occurrence.clone(), crop.scope.clone()),
                            crop.occurrence.clone(),
                        ),
                    ];
                    for (key, other) in keys {
                        reciprocal.entry(key).or_default().push((other, d));
                    }
                } else if present {
                    incomplete.insert(crop.scope.clone());
                    incomplete.insert(e.crop.scope.clone());
                }
                if best.get(&e.label).is_none_or(|(x, _, _)| d < *x) {
                    best.insert(e.label.clone(), (d, e, f));
                }
            }
            let mut ranked = best.into_iter().collect::<Vec<_>>();
            ranked.sort_by(|x, y| x.1 .0.total_cmp(&y.1 .0));
            let Some((label, (d, e, f))) = ranked.first() else {
                continue;
            };
            let Some((_, (next, _, _))) = ranked.get(1) else {
                continue;
            };
            if *d > m.maximum_distance || next - d < m.minimum_margin {
                continue;
            }
            if source
                .iter()
                .any(|x| x.crop.crop_pin == crop.crop_pin && x.label != *label)
            {
                continue;
            }
            let mut evidence = crop.refs.clone();
            evidence.extend(e.source_refs.clone());
            evidence.extend(f.refs.clone());
            evidence.extend(model_refs.clone());
            let evidence = proof(evidence);
            let receipt = json!({"actualCurrentOriginalCrop":crop.crop_pin,"actualCurrentOccurrence":crop.occurrence,"actualIndependentReferenceOriginalCrop":e.crop.crop_pin,"actualIndependentReferenceSourceGroup":e.crop.group,"actualIndependentReferenceAttributedLabel":e.original_label_text,"actualIndependentReferenceProofDigest":e.proof_digest,"conditionalCorrespondingOriginalRole":label,"actualNativeCorrespondenceMetricId":m.id,"actualLearnedCoordinateCount":m.fine_weights.as_ref().map(Vec::len).unwrap_or(0),"actualSourceMetricUsesIndependentSpatialRoles":m.context,"actualCompetingRoleDistances":ranked.iter().map(|(l,(d,_,_))|(l,d)).collect::<Vec<_>>(),"actualCorrespondenceFeatureDistances":f.v,"actualSharedIndependentSpatialAnchorRoles":f.roles,"actualCurrentRoleCorrespondenceDistance":d,"actualCurrentRoleCorrespondenceMargin":next-d,"actualOriginalSourceFactReferences":evidence,"sameAttributedRoleNotPhysicalIdentity":true});
            let cost = crate::cognition::engineering::resident_bytes(&receipt)?.saturating_mul(2);
            if used.saturating_add(cost) > memory / 20 {
                deferred += 1;
                continue;
            }
            used += cost;
            proposals.push((
                crop.occurrence.clone(),
                label.clone(),
                e.crop.occurrence.clone(),
                evidence,
                m.id.clone(),
                receipt.clone(),
            ));
            transfer.push(receipt);
        }
    }
    for v in reciprocal.values_mut() {
        v.sort_by(|x, y| x.1.total_cmp(&y.1));
    }
    let transfer_by_id = transfer
        .iter()
        .enumerate()
        .filter_map(|(i, r)| Some((r["actualCurrentOccurrence"].as_str()?.to_owned(), i)))
        .collect::<BTreeMap<_, _>>();
    for (a, l, b, refs, m, mut receipt) in proposals {
        scene.concept(
            &a,
            &l,
            "conditional-native-cross-image-source-learned-corresponding-role",
            refs.clone(),
            Some(m),
        );
        let (Some(x), Some(y)) = (scene.occurrences.get(&a), scene.occurrences.get(&b)) else {
            continue;
        };
        let first = reciprocal.get(&(a.clone(), y.scope.clone()));
        let second = reciprocal.get(&(b.clone(), x.scope.clone()));
        let unique = |rank: Option<&Vec<(String, f64)>>, expected: &str| {
            rank.is_some_and(|r| {
                r.first().is_some_and(|z| z.0 == expected)
                    && r.get(1).is_some_and(|z| z.1 - r[0].1 >= reciprocal_margin)
            })
        };
        let complete = !incomplete.contains(&x.scope)
            && !incomplete.contains(&y.scope)
            && first.is_some()
            && second.is_some();
        let structural = receipt["actualSourceMetricUsesIndependentSpatialRoles"] == true
            && receipt["actualSharedIndependentSpatialAnchorRoles"]
                .as_array()
                .is_some_and(|v| !v.is_empty());
        let qualified = complete && structural && unique(first, &b) && unique(second, &a);
        receipt["actualOriginalFirstSourceNativeReciprocalCandidateDistances"] = json!(first);
        receipt["actualOriginalSecondSourceNativeReciprocalCandidateDistances"] = json!(second);
        receipt["actualCompleteCurrentCropAndRetainedFitReferenceComparison"] = json!(complete);
        receipt["conditionalMutuallyLeadingNativeLearnedStructuralRoleReference"] =
            json!(qualified);
        receipt["actualNativeLearnedRoleReferenceIsReversibleConditionalNotInstanceIdentity"] =
            json!(true);
        if let Some(i) = transfer_by_id.get(&a) {
            transfer[*i] = receipt.clone();
        }
        let kind = if qualified {
            "source-conditional-cross-media-learned-relational-role-reference"
        } else {
            "source-conditional-native-learned-cross-image-role-analogy"
        };
        if let Some(id) = scene.relation(
            &a,
            &b,
            RelationKind::RoleRecurrence,
            kind,
            Status::Conditional,
            refs,
            vec![],
        ) {
            if let Some(r) = scene.relations.get_mut(&id) {
                r.source_attributes.push(receipt);
            }
        }
    }
    Ok(
        json!({"schema":VERSION,"actualRetainedMetric":active,"actualLastComparedCohort":attempted,"actualSourceSeparatedCompetitiveMetricSelection":selection,"actualCurrentConditionalSourceRoleCorrespondence":transfer,"actualResourceDeferredCurrentCorrespondenceCount":deferred,"actualLearnedReferenceComparisonIncompleteScopes":incomplete,"actualCurrentSourcePhysicalIdentityEstablished":false,"actualNoFurtherSourceAcquisitionAuthorized":true}),
    )
}
