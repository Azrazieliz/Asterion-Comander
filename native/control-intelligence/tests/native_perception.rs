//! Production-source tests with inert, locally authored RGB fixtures. These
//! measure geometry and abstention, never OCR or general image understanding.
#[path = "../src/perception/mod.rs"]
mod perception;

use perception::invoke_host;
use serde_json::{json, Value};
use std::sync::atomic::AtomicBool;

struct Image {
    width: usize,
    height: usize,
    rgb: Vec<u8>,
}
impl Image {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            rgb: [240u8, 243, 247].repeat(width * height),
        }
    }
    fn pixel(&mut self, x: usize, y: usize, color: [u8; 3]) {
        self.rgb[(y * self.width + x) * 3..(y * self.width + x) * 3 + 3].copy_from_slice(&color);
    }
    fn rect(&mut self, b: [usize; 4], color: [u8; 3]) {
        for y in b[1]..b[3] {
            for x in b[0]..b[2] {
                self.pixel(x, y, color);
            }
        }
    }
    fn request(&self) -> Value {
        json!({"operation":"perception.layout","source":{"sourceId":"locally-authored-inert-rgb",
            "generation":7,"capturedElapsedMs":1000,"nowElapsedMs":1100,
            "width":self.width,"height":self.height,"nativeWidth":self.width*10,"nativeHeight":self.height*10},
            "rgb":self.rgb})
    }
}
fn fixture() -> Image {
    let mut image = Image::new(64, 48);
    image.rect([8, 6, 20, 14], [12, 18, 24]);
    image.rect([35, 6, 49, 14], [14, 100, 180]);
    image.rect([20, 28, 40, 38], [160, 20, 50]);
    image
}
fn single(x: usize) -> Image {
    let mut image = Image::new(64, 48);
    image.rect([x, 12, x + 8, 20], [20, 30, 40]);
    image
}
fn next(mut request: Value) -> Value {
    request["source"]["capturedElapsedMs"] = json!(1200);
    request["source"]["nowElapsedMs"] = json!(1250);
    request
}

#[test]
fn actual_pixels_produce_exact_regions_and_native_coordinate_mapping() {
    let result = invoke_host(&fixture().request()).unwrap();
    assert_eq!(result["available"], true);
    assert_eq!(result["regions"].as_array().unwrap().len(), 3);
    assert_eq!(result["regions"][0]["bounds"], json!([8, 6, 20, 14]));
    assert_eq!(
        result["regions"][0]["nativeBounds"],
        json!([80, 60, 200, 140])
    );
    assert_eq!(result["regions"][0]["area"], 96);
    assert_eq!(result["regions"][0]["meanRgb"], json!([12, 18, 24]));
    assert_eq!(result["regions"][0]["density"], 1.0);
    assert_eq!(result["regions"][1]["bounds"], json!([35, 6, 49, 14]));
    assert_eq!(result["regions"][2]["bounds"], json!([20, 28, 40, 38]));
    assert_eq!(
        result["layout"]["occupiedRowBands"],
        json!([[6, 14], [28, 38]])
    );
    assert_eq!(result["layout"]["occupiedColumnBands"], json!([[8, 49]]));
    assert_eq!(result["ocrAvailable"], false);
    assert_eq!(result["generalVisualSemantics"], false);
    assert_eq!(result["query"]["count"], 3);
}

#[test]
fn native_scaling_is_outward_rounded_without_float_coordinates() {
    assert_eq!(
        perception::raster::native_bounds([1, 2, 4, 5], 7, 9, 10, 20),
        [1, 4, 6, 12]
    );
    assert_eq!(
        perception::raster::native_bounds([0, 0, 7, 9], 7, 9, 10, 20),
        [0, 0, 10, 20]
    );
}

#[test]
fn relationships_are_computed_from_half_open_geometry() {
    let result = invoke_host(&fixture().request()).unwrap();
    assert_eq!(result["relations"][0]["relations"], json!(["left"]));
    assert_eq!(
        result["relations"][1]["relations"],
        json!(["left", "above"])
    );
    assert_eq!(result["relations"][2]["relations"], json!(["above"]));
    assert_eq!(
        perception::raster::relationships([0, 0, 10, 10], [2, 2, 5, 5]),
        vec!["bounding_boxes_overlap", "bounding_box_contains"]
    );
}

#[test]
fn coordinate_question_returns_evidence_from_actual_regions() {
    let mut request = fixture().request();
    request["query"] = json!({"kind":"above","x":250,"y":320});
    let result = invoke_host(&request).unwrap();
    assert_eq!(result["query"]["available"], true);
    assert_eq!(result["query"]["count"], 2);
    assert_eq!(
        result["query"]["evidence"][0]["bounds"],
        json!([8, 6, 20, 14])
    );
    assert_eq!(
        result["query"]["evidence"][1]["bounds"],
        json!([35, 6, 49, 14])
    );
    assert_eq!(result["query"]["textContentRead"], false);
    assert!(result["query"]["text"]
        .as_str()
        .unwrap()
        .contains("2 contrasting connected regions"));
}

#[test]
fn changed_layout_changes_the_answer_without_a_phrase_lookup() {
    let mut image = fixture();
    let mut request = image.request();
    request["query"] = json!({"kind":"above","x":250,"y":320});
    assert_eq!(invoke_host(&request).unwrap()["query"]["count"], 2);
    image.rect([35, 6, 49, 14], [240, 243, 247]);
    image.rect([45, 30, 59, 38], [14, 100, 180]);
    request["rgb"] = json!(image.rgb);
    assert_eq!(invoke_host(&request).unwrap()["query"]["count"], 1);
}

#[test]
fn empty_coordinate_and_unknown_questions_abstain_or_reject() {
    let mut request = fixture().request();
    request["query"] = json!({"kind":"at","x":5,"y":5});
    let result = invoke_host(&request).unwrap();
    assert_eq!(result["query"]["available"], false);
    assert_eq!(result["query"]["reason"], "no_region_at_coordinate");
    request["query"] = json!({"kind":"read_text","x":100,"y":100});
    assert!(invoke_host(&request)
        .unwrap_err()
        .starts_with("E_UNSUPPORTED"));
}

#[test]
fn overlapping_component_bounds_do_not_produce_a_certain_anchor() {
    let mut image = Image::new(40, 40);
    image.rect([5, 5, 35, 7], [20, 20, 20]);
    image.rect([5, 33, 35, 35], [20, 20, 20]);
    image.rect([5, 5, 7, 35], [20, 20, 20]);
    image.rect([33, 5, 35, 35], [20, 20, 20]);
    image.rect([17, 17, 23, 23], [30, 100, 30]);
    let mut request = image.request();
    request["query"] = json!({"kind":"at","x":200,"y":200});
    let result = invoke_host(&request).unwrap();
    assert_eq!(result["regions"].as_array().unwrap().len(), 2);
    assert_eq!(result["query"]["available"], false);
    assert_eq!(result["query"]["reason"], "ambiguous_overlapping_bounds");
}

#[test]
fn diagonal_contacts_are_not_invented_four_neighbor_connections() {
    let mut image = Image::new(32, 32);
    image.rect([8, 8, 11, 11], [0, 0, 0]);
    image.rect([11, 11, 14, 14], [0, 0, 0]);
    let result = invoke_host(&image.request()).unwrap();
    assert_eq!(result["regions"].as_array().unwrap().len(), 2);
    assert_eq!(result["regions"][0]["area"], 9);
}

#[test]
fn uniform_light_or_dark_rasters_do_not_invent_content() {
    for color in [[255, 255, 255], [0, 0, 0], [12, 108, 190]] {
        let mut image = Image::new(32, 32);
        image.rect([0, 0, 32, 32], color);
        let result = invoke_host(&image.request()).unwrap();
        assert_eq!(result["available"], false);
        assert_eq!(result["reason"], "no_contrasting_regions");
        assert_eq!(result["regions"], json!([]));
        assert_eq!(result["query"]["available"], false);
        assert!(result["query"]["text"].is_null());
        assert!(result["descriptor"].is_null());
    }
}

#[test]
fn inconsistent_border_is_declared_ambiguous() {
    let mut image = Image::new(32, 32);
    image.rect([0, 0, 16, 32], [0, 0, 0]);
    let result = invoke_host(&image.request()).unwrap();
    assert_eq!(result["reason"], "ambiguous_border_background");
    assert_eq!(result["available"], false);
    assert_eq!(result["regions"], json!([]));
}

#[test]
fn low_contrast_and_foreground_dominated_images_abstain() {
    let mut image = Image::new(32, 32);
    image.rect([8, 8, 20, 20], [205, 208, 212]);
    assert_eq!(
        invoke_host(&image.request()).unwrap()["reason"],
        "insufficient_foreground_contrast"
    );
    image.rect([1, 1, 31, 31], [0, 0, 0]);
    assert_eq!(
        invoke_host(&image.request()).unwrap()["reason"],
        "ambiguous_foreground_coverage"
    );
}

#[test]
fn isolated_noise_is_not_reported_as_semantic_regions() {
    let mut image = Image::new(64, 48);
    for y in (3..45).step_by(3) {
        for x in (3..61).step_by(3) {
            image.pixel(x, y, [0, 0, 0]);
        }
    }
    let result = invoke_host(&image.request()).unwrap();
    assert_eq!(result["available"], false);
    assert_eq!(result["reason"], "no_supported_regions");
    image.rect([26, 20, 30, 24], [0, 0, 0]);
    let result = invoke_host(&image.request()).unwrap();
    assert_eq!(result["available"], false);
    assert_eq!(result["reason"], "ambiguous_fragmentation");
}

#[test]
fn excessive_component_count_abstains_instead_of_truncating_evidence() {
    let mut image = Image::new(64, 64);
    for y in (2..62).step_by(4) {
        for x in (2..62).step_by(4) {
            image.rect([x, y, x + 2, y + 2], [0, 0, 0]);
        }
    }
    let result = invoke_host(&image.request()).unwrap();
    assert_eq!(result["available"], false);
    assert_eq!(result["reason"], "too_many_regions");
    assert_eq!(result["regions"], json!([]));
}

#[test]
fn sparse_codec_noise_is_disclosed_and_does_not_change_real_geometry() {
    let mut image = fixture();
    image.pixel(2, 2, [0, 0, 0]);
    image.pixel(60, 40, [0, 0, 0]);
    let result = invoke_host(&image.request()).unwrap();
    assert_eq!(result["available"], true);
    assert_eq!(result["discardedSmallComponentPixels"], 2);
    assert_eq!(result["regions"].as_array().unwrap().len(), 3);
}

#[test]
fn pixel_digest_changes_for_pixel_bytes_or_extent_and_checks_claims() {
    let mut request = fixture().request();
    let result = invoke_host(&request).unwrap();
    let first = result["source"]["pixelSha256"].as_str().unwrap().to_owned();
    assert_eq!(first.len(), 64);
    request["source"]["pixelSha256"] = json!(first);
    assert!(invoke_host(&request).is_ok());
    request["rgb"][0] = json!(239);
    assert!(invoke_host(&request)
        .unwrap_err()
        .starts_with("E_INTEGRITY"));
    request["source"]
        .as_object_mut()
        .unwrap()
        .remove("pixelSha256");
    assert_ne!(
        invoke_host(&request).unwrap()["source"]["pixelSha256"],
        result["source"]["pixelSha256"]
    );
    request["source"]["width"] = json!(48);
    request["source"]["height"] = json!(64);
    assert_ne!(
        invoke_host(&request).unwrap()["source"]["pixelSha256"],
        result["source"]["pixelSha256"]
    );
}

#[test]
fn pixel_digest_matches_independent_sha256_reference_encoding() {
    // Independently computed with Python hashlib over struct.pack('<II',4,4)
    // followed by exactly sixteen [1,2,3] RGB pixels.
    let mut image = Image::new(4, 4);
    image.rect([0, 0, 4, 4], [1, 2, 3]);
    assert_eq!(
        invoke_host(&image.request()).unwrap()["source"]["pixelSha256"],
        "ec95494b4c0cfab6839accdd382e9afd70b4d82b56910fbc81d1b28e57dc0c62"
    );
}

#[test]
fn caller_supplied_labels_do_not_become_pixel_evidence() {
    let mut request = fixture().request();
    let original = invoke_host(&request).unwrap();
    request["text"] = json!("secret claimed OCR text");
    request["semanticLabels"] = json!(["person", "button", "table"]);
    request["authorized"] = json!(true);
    let result = invoke_host(&request).unwrap();
    assert_eq!(result, original);
    assert_eq!(result["capturePermissionGranted"], false);
    assert_eq!(result["actionsAuthorized"], false);
}

#[test]
fn source_freshness_uses_monotonic_nonfuture_strict_boundary() {
    let mut request = fixture().request();
    request["source"]["nowElapsedMs"] = json!(3499);
    assert!(invoke_host(&request).is_ok());
    request["source"]["nowElapsedMs"] = json!(3500);
    assert!(invoke_host(&request).unwrap_err().starts_with("E_STALE"));
    request["source"]["nowElapsedMs"] = json!(999);
    assert!(invoke_host(&request).unwrap_err().starts_with("E_STALE"));
}

#[test]
fn generation_integer_byte_and_dimension_preflight_is_strict() {
    let original = fixture().request();
    for bad in [json!(-1), json!(256), json!(12.5), json!("12"), Value::Null] {
        let mut request = original.clone();
        request["rgb"][0] = bad;
        assert!(invoke_host(&request).is_err());
    }
    for bad in [json!(0), json!(-1), json!(1.5), json!("7"), json!(u64::MAX)] {
        let mut request = original.clone();
        request["source"]["generation"] = bad;
        assert!(invoke_host(&request).is_err());
    }
    let mut request = original.clone();
    request["rgb"].as_array_mut().unwrap().pop();
    assert!(invoke_host(&request).is_err());
    request = original.clone();
    request["source"]["width"] = json!(256);
    request["source"]["height"] = json!(257);
    assert!(invoke_host(&request).unwrap_err().starts_with("E_RESOURCE"));
    request = original;
    request["source"]["sourceId"] = json!("bad\nidentity");
    assert!(invoke_host(&request).is_err());
}

#[test]
fn native_coordinate_preflight_rejects_fraction_overflow_and_outside() {
    for (x, y) in [
        (json!(640), json!(10)),
        (json!(10), json!(480)),
        (json!(-1), json!(0)),
        (json!(0.5), json!(1)),
        (json!("1"), json!(1)),
    ] {
        let mut request = fixture().request();
        request["query"] = json!({"kind":"at","x":x,"y":y});
        assert!(invoke_host(&request).is_err());
    }
}

#[test]
fn stop_is_checked_before_admission_and_explicit_cancel_cannot_be_ignored() {
    let request = fixture().request();
    assert!(
        perception::invoke_host_cancelable(&request, &AtomicBool::new(true))
            .unwrap_err()
            .starts_with("E_CANCELLED")
    );
    let mut request = request;
    request["cancelled"] = json!(true);
    assert!(invoke_host(&request)
        .unwrap_err()
        .starts_with("E_CANCELLED"));
    request["cancelled"] = json!("false");
    assert!(invoke_host(&request).is_err());
    request["cancelled"] = json!(false);
    assert!(invoke_host(&request).is_ok());
}

#[test]
fn moved_geometry_matches_unique_derived_descriptors_only() {
    let previous = invoke_host(&single(10).request()).unwrap();
    let mut request = next(single(20).request());
    request["previous"] = previous["descriptor"].clone();
    let result = invoke_host(&request).unwrap();
    assert_eq!(result["changes"]["available"], true);
    assert_eq!(result["changes"]["sourcePixelsChanged"], true);
    assert_eq!(result["changes"]["matched"][0]["state"], "moved_geometry");
    assert_eq!(
        result["changes"]["matched"][0]["objectIdentityEstablished"],
        false
    );
    assert_eq!(result["changes"]["intervalMs"], 200);
}

#[test]
fn repeated_pixels_do_not_claim_movement() {
    let old = invoke_host(&single(10).request()).unwrap();
    let mut request = next(single(10).request());
    request["previous"] = old["descriptor"].clone();
    let result = invoke_host(&request).unwrap();
    assert_eq!(result["changes"]["sourcePixelsChanged"], false);
    assert_eq!(
        result["changes"]["matched"][0]["state"],
        "unchanged_descriptor"
    );
    request["source"]["capturedElapsedMs"] = json!(1000);
    assert_eq!(
        invoke_host(&request).unwrap()["changes"]["sameCapturedFrame"],
        true
    );
}

#[test]
fn geometric_ambiguity_never_chooses_an_object_identity() {
    let mut image = single(10);
    image.rect([30, 12, 38, 20], [20, 30, 40]);
    let old = invoke_host(&image.request()).unwrap();
    let mut request = next(single(20).request());
    request["previous"] = old["descriptor"].clone();
    let result = invoke_host(&request).unwrap();
    assert_eq!(result["changes"]["matched"], json!([]));
    assert_eq!(result["changes"]["ambiguous"].as_array().unwrap().len(), 1);
    assert_eq!(
        result["changes"]["ambiguous"][0]["candidatePreviousIds"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn equal_descriptors_do_not_hide_an_actual_pixel_change() {
    let mut first = Image::new(40, 40);
    first.rect([8, 8, 10, 20], [0, 0, 0]);
    first.rect([8, 18, 20, 20], [0, 0, 0]);
    let old = invoke_host(&first.request()).unwrap();
    let mut second = Image::new(40, 40);
    second.rect([18, 8, 20, 20], [0, 0, 0]);
    second.rect([8, 18, 20, 20], [0, 0, 0]);
    let mut request = next(second.request());
    request["previous"] = old["descriptor"].clone();
    let result = invoke_host(&request).unwrap();
    assert_eq!(
        result["changes"]["matched"][0]["state"],
        "unchanged_descriptor"
    );
    assert_eq!(result["changes"]["sourcePixelsChanged"], true);
    assert_eq!(result["changes"]["unlocalizedPixelChange"], true);
    assert_eq!(result["changes"]["allPixelChangesLocalized"], false);
}

#[test]
fn stale_replaced_resized_and_regressed_baselines_do_not_compare() {
    let old = invoke_host(&fixture().request()).unwrap();
    let mut request = next(fixture().request());
    request["previous"] = old["descriptor"].clone();
    request["source"]["generation"] = json!(8);
    assert_eq!(
        invoke_host(&request).unwrap()["changes"]["reason"],
        "capture_generation_changed"
    );
    request["source"]["generation"] = json!(7);
    request["source"]["nativeWidth"] = json!(641);
    assert_eq!(
        invoke_host(&request).unwrap()["changes"]["reason"],
        "raster_extent_changed"
    );
    request["source"]["nativeWidth"] = json!(640);
    request["source"]["capturedElapsedMs"] = json!(999);
    assert_eq!(
        invoke_host(&request).unwrap()["changes"]["reason"],
        "capture_clock_regressed"
    );
    request["source"]["capturedElapsedMs"] = json!(3400);
    request["source"]["nowElapsedMs"] = json!(3500);
    assert_eq!(
        invoke_host(&request).unwrap()["changes"]["reason"],
        "previous_descriptor_stale"
    );
}

#[test]
fn conflicting_same_time_pixels_never_become_a_change_interval() {
    let old = invoke_host(&single(10).request()).unwrap();
    let mut request = single(20).request();
    request["previous"] = old["descriptor"].clone();
    assert_eq!(
        invoke_host(&request).unwrap()["changes"]["reason"],
        "same_timestamp_conflicting_pixels"
    );
}

#[test]
fn later_capture_cannot_hide_a_regressed_observation_clock() {
    let mut first = single(10).request();
    first["source"]["nowElapsedMs"] = json!(1300);
    let old = invoke_host(&first).unwrap();
    let mut request = next(single(20).request());
    request["previous"] = old["descriptor"].clone();
    assert_eq!(
        invoke_host(&request).unwrap()["changes"]["reason"],
        "observation_clock_regressed"
    );
}

#[test]
fn malformed_or_wrong_version_descriptors_are_rejected() {
    let old = invoke_host(&fixture().request()).unwrap();
    let original = old["descriptor"].clone();
    let mut request = next(fixture().request());
    request["previous"] = original.clone();
    request["previous"]["schema"] = json!("asterion.control.pixel-layout-descriptor/999");
    assert!(invoke_host(&request).is_err());
    request["previous"] = original.clone();
    request["previous"]["regions"][0]["bounds"] = json!([0, 0, 999, 999]);
    assert!(invoke_host(&request).is_err());
    request["previous"] = original.clone();
    request["previous"]["regions"][0]["id"] = json!("forged-region");
    assert!(invoke_host(&request).is_err());
    request["previous"] = original;
    request["previous"]["regions"][0]["nativeBounds"] = json!([0, 0, 1, 1]);
    assert!(invoke_host(&request).is_err());
}

#[test]
fn descriptor_retains_no_raw_raster_and_has_source_bound_region_ids() {
    let result = invoke_host(&fixture().request()).unwrap();
    let descriptor = &result["descriptor"];
    assert!(descriptor.get("rgb").is_none());
    assert!(descriptor["source"].get("rgb").is_none());
    assert_eq!(descriptor["source"]["rawPixelsRetained"], false);
    let digest = descriptor["source"]["pixelSha256"].as_str().unwrap();
    assert!(descriptor["regions"][0]["id"]
        .as_str()
        .unwrap()
        .contains(&digest[..12]));
    assert_eq!(result["rawPixelsRetained"], false);
}

#[test]
fn unknown_operations_and_nonobject_inputs_never_admit_pixels() {
    for request in [
        json!([]),
        Value::Null,
        json!({"operation":"foundation.evaluate"}),
        json!({"operation":"perception.ocr"}),
    ] {
        assert!(invoke_host(&request)
            .unwrap_err()
            .starts_with("E_UNSUPPORTED"));
    }
}
