//! Development fixtures authored for the ruled-document contract. Independent
//! qualification layouts live separately and are not an acquisition set.
use control_intelligence::perception;
use serde_json::{json, Value};
use std::sync::atomic::AtomicBool;

struct Page {
    w: u32,
    h: u32,
    rgb: Vec<u8>,
}
impl Page {
    fn new(w: u32, h: u32) -> Self {
        Self {
            w,
            h,
            rgb: vec![248; (w * h * 3) as usize],
        }
    }
    fn rect(&mut self, b: [u32; 4], color: [u8; 3]) {
        for y in b[1]..b[3] {
            for x in b[0]..b[2] {
                self.rgb[((y * self.w + x) * 3) as usize..((y * self.w + x) * 3 + 3) as usize]
                    .copy_from_slice(&color);
            }
        }
    }
    fn grid(&mut self, xs: &[u32], ys: &[u32], thickness: u32) {
        for &x in xs {
            self.rect(
                [x, ys[0], x + thickness, ys[ys.len() - 1] + thickness],
                [20, 35, 60],
            );
        }
        for &y in ys {
            self.rect(
                [xs[0], y, xs[xs.len() - 1] + thickness, y + thickness],
                [20, 35, 60],
            );
        }
    }
    fn request(&self, query: Value) -> Value {
        json!({"operation":"perception.layout","source":{"sourceId":"authored-table-page",
            "generation":4,"capturedElapsedMs":5000,"nowElapsedMs":5010,
            "width":self.w,"height":self.h,"nativeWidth":self.w*3,"nativeHeight":self.h*2},
            "rgb":self.rgb,"query":query})
    }
}
fn regular() -> Page {
    let mut p = Page::new(120, 100);
    p.grid(&[9, 35, 66, 106], &[10, 36, 61, 88], 2);
    p.rect([15, 17, 20, 26], [80, 25, 30]);
    p.rect([73, 67, 81, 77], [50, 70, 20]);
    p
}
fn run(p: &Page, query: Value) -> Value {
    perception::invoke_host(&p.request(query)).unwrap()
}

#[test]
fn summary_reconstructs_ordered_cells_and_pixel_occupancy() {
    let r = run(&regular(), json!({"kind":"table_summary"}));
    assert_eq!(r["document"]["available"], true);
    let t = &r["document"]["tables"][0];
    assert_eq!(t["rowCount"], 3);
    assert_eq!(t["columnCount"], 3);
    assert_eq!(t["cells"].as_array().unwrap().len(), 9);
    assert_eq!(t["occupiedCellCount"], 2);
    assert_eq!(t["emptyCellCount"], 7);
    assert_eq!(t["cells"][0]["inkPixels"], 45);
    assert_eq!(r["query"]["available"], true);
    assert_eq!(r["ocrAvailable"], false);
    assert_eq!(r["document"]["textContentRead"], false);
    assert_eq!(r["actionsAuthorized"], false);
}

#[test]
fn cell_annotation_uses_source_linked_half_open_native_bounds() {
    let r = run(&regular(), json!({"kind":"cell","row":3,"column":3}));
    let c = &r["query"]["cell"];
    assert_eq!(c["row"], 3);
    assert_eq!(c["column"], 3);
    assert_eq!(c["interiorBounds"], json!([68, 63, 106, 88]));
    assert_eq!(c["nativeInteriorBounds"], json!([204, 126, 318, 176]));
    let digest = r["source"]["pixelSha256"].as_str().unwrap();
    assert!(c["id"]
        .as_str()
        .unwrap()
        .starts_with(&format!("p{}:", &digest[..12])));
    assert_eq!(
        r["query"]["annotation"]["bounds"],
        c["nativeInteriorBounds"]
    );
    assert_eq!(r["query"]["annotation"]["sourceId"], "authored-table-page");
    assert_eq!(r["query"]["annotation"]["generation"], 4);
}

#[test]
fn merged_cells_follow_absent_separator_topology() {
    let mut p = regular();
    p.rect([35, 12, 37, 36], [248; 3]);
    let r = run(&p, json!({"kind":"cell","row":1,"column":2}));
    let t = &r["document"]["tables"][0];
    assert_eq!(t["cells"].as_array().unwrap().len(), 8);
    assert_eq!(r["query"]["cell"]["row"], 1);
    assert_eq!(r["query"]["cell"]["column"], 1);
    assert_eq!(r["query"]["cell"]["columnSpan"], 2);
    assert_eq!(r["query"]["cell"]["rowSpan"], 1);
    assert_eq!(
        r["query"]["cell"]["interiorBounds"],
        json!([11, 12, 66, 36])
    );
}

#[test]
fn vertical_merge_and_empty_merged_cell_are_measured() {
    let mut p = regular();
    p.rect([37, 36, 66, 38], [248; 3]);
    let r = run(&p, json!({"kind":"cell","row":2,"column":2}));
    assert_eq!(r["query"]["cell"]["row"], 1);
    assert_eq!(r["query"]["cell"]["rowSpan"], 2);
    assert_eq!(r["query"]["cell"]["inkPresent"], false);
}

#[test]
fn missing_partial_rule_refuses_instead_of_inventing_a_merge() {
    let mut p = regular();
    p.rect([35, 20, 37, 27], [248; 3]);
    let r = run(&p, json!({"kind":"table_summary"}));
    assert_eq!(r["document"]["available"], false);
    assert_eq!(r["query"]["available"], false);
    assert!(r["query"]["text"].is_null());
    assert!(r["document"]["rejections"]
        .as_array()
        .unwrap()
        .iter()
        .any(|x| x["reason"] == "broken_or_ambiguous_grid_rule"));
}

#[test]
fn l_shaped_openings_refuse_nonrectangular_cell_interpretation() {
    let mut p = regular();
    p.rect([35, 12, 37, 36], [248; 3]);
    p.rect([11, 36, 35, 38], [248; 3]);
    let r = run(&p, json!({"kind":"table_summary"}));
    assert_eq!(r["document"]["available"], false);
    assert!(r["document"]["rejections"]
        .as_array()
        .unwrap()
        .iter()
        .any(|x| x["reason"] == "nonrectangular_merged_cell"));
}

#[test]
fn a_dangling_interior_rule_is_not_hidden_by_graph_connectivity() {
    let mut p = regular();
    // Three openings join a 2x2 area while the fourth separator remains.
    p.rect([35, 12, 37, 36], [248; 3]);
    p.rect([35, 38, 37, 61], [248; 3]);
    p.rect([11, 36, 35, 38], [248; 3]);
    let r = run(&p, json!({"kind":"table_summary"}));
    assert_eq!(r["document"]["available"], false);
    assert!(r["document"]["rejections"]
        .as_array()
        .unwrap()
        .iter()
        .any(|x| x["reason"] == "inconsistent_merged_cell_rules"));
}

#[test]
fn open_outer_border_is_not_a_complete_table() {
    let mut p = regular();
    p.rect([52, 10, 57, 12], [248; 3]);
    let r = run(&p, json!({"kind":"table_summary"}));
    assert_eq!(r["query"]["available"], false);
}

#[test]
fn missing_intersection_never_becomes_a_closed_rule_graph() {
    let mut p = regular();
    p.rect([35, 36, 37, 38], [248; 3]);
    let r = run(&p, json!({"kind":"table_summary"}));
    assert_eq!(r["document"]["available"], false);
    assert!(r["document"]["rejections"]
        .as_array()
        .unwrap()
        .iter()
        .any(|x| x["reason"] == "broken_grid_intersection"));
}

#[test]
fn cell_at_resolves_interior_and_abstains_on_rules_or_background() {
    let p = regular();
    let r = run(&p, json!({"kind":"cell_at","x":150,"y":90}));
    assert_eq!(r["query"]["cell"]["row"], 2);
    assert_eq!(r["query"]["cell"]["column"], 2);
    let r = run(&p, json!({"kind":"cell_at","x":105,"y":90}));
    assert_eq!(r["query"]["available"], false);
    assert_eq!(r["query"]["reason"], "point_on_grid_rule");
    let r = run(&p, json!({"kind":"cell_at","x":0,"y":0}));
    assert_eq!(r["query"]["available"], false);
    assert_eq!(r["query"]["reason"], "no_table_at_coordinate");
}

#[test]
fn multiple_tables_are_spatially_ordered_without_content_claims() {
    let mut p = Page::new(160, 160);
    p.grid(&[11, 34, 65], &[7, 30, 58], 1);
    p.grid(&[80, 109, 149], &[90, 111, 145], 3);
    let r = run(&p, json!({"kind":"cell","tableIndex":1,"row":2,"column":1}));
    assert_eq!(r["document"]["tables"].as_array().unwrap().len(), 2);
    assert_eq!(
        r["query"]["cell"]["interiorBounds"],
        json!([83, 114, 109, 145])
    );
}

#[test]
fn filled_rectangles_and_plain_boxes_do_not_claim_tables() {
    let mut p = Page::new(90, 90);
    p.rect([12, 12, 75, 30], [20; 3]);
    p.grid(&[14, 70], &[44, 78], 2);
    let r = run(&p, json!({"kind":"table_summary"}));
    assert_eq!(r["document"]["available"], false);
    assert_eq!(r["document"]["tables"], json!([]));
}

#[test]
fn pixel_ink_changes_occupancy_without_reading_caller_text() {
    let mut p = regular();
    let first = run(&p, json!({"kind":"cell","row":2,"column":2}));
    assert_eq!(first["query"]["cell"]["inkPresent"], false);
    p.rect([45, 45, 49, 51], [90, 30, 50]);
    let mut req = p.request(json!({"kind":"cell","row":2,"column":2}));
    req["text"] = json!("approved paid invoice");
    req["accessibilityText"] = json!("must never become pixels");
    let second = perception::invoke_host(&req).unwrap();
    assert_eq!(second["query"]["cell"]["inkPixels"], 24);
    assert_eq!(second["query"]["cell"]["inkPresent"], true);
    assert_ne!(first["query"]["cell"]["id"], second["query"]["cell"]["id"]);
    assert!(!second.to_string().contains("approved paid"));
}

#[test]
fn invalid_indices_and_stale_cancelled_inputs_never_publish_annotations() {
    let p = regular();
    for q in [
        json!({"kind":"cell","row":0,"column":1}),
        json!({"kind":"cell","row":1.5,"column":1}),
        json!({"kind":"cell","row":1,"column":-1}),
        json!({"kind":"cell","row":1,"column":1,"tableIndex":"0"}),
    ] {
        assert!(perception::invoke_host(&p.request(q)).is_err());
    }
    let r = run(&p, json!({"kind":"cell","row":20,"column":1}));
    assert_eq!(r["query"]["available"], false);
    let mut req = p.request(json!({"kind":"cell","row":1,"column":1}));
    req["source"]["nowElapsedMs"] = json!(7500);
    assert!(perception::invoke_host(&req)
        .unwrap_err()
        .starts_with("E_STALE"));
    req["source"]["nowElapsedMs"] = json!(5010);
    req["source"]["generation"] = json!(0);
    assert!(perception::invoke_host(&req)
        .unwrap_err()
        .starts_with("E_PERMISSION"));
    assert!(perception::invoke_host_cancelable(
        &p.request(json!({"kind":"table_summary"})),
        &AtomicBool::new(true)
    )
    .unwrap_err()
    .starts_with("E_CANCELLED"));
}

#[test]
fn ordinary_layout_retains_its_contract_and_adds_document_evidence() {
    let r = run(&regular(), json!({"kind":"summary"}));
    assert_eq!(r["schema"], "asterion.control.pixel-layout/1");
    assert_eq!(r["query"]["scope"], "pixel_geometry_only");
    assert_eq!(r["document"]["schema"], "asterion.control.ruled-document/1");
    assert!(r["descriptor"].get("rgb").is_none());
    assert_eq!(r["rawPixelsRetained"], false);
}
