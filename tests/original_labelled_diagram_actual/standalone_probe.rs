#[path="../../native/control-perception-core/src/source_glyph_sequence.rs"]mod source_glyph_sequence;
#[path="../../native/control-perception-core/src/source_glyph_regions.rs"]mod source_glyph_regions;
#[path="../../native/control-perception-core/src/source_lattice_alignment.rs"]mod source_lattice_alignment;
#[path="../../native/control-perception-core/src/source_relational_semantics.rs"]mod source_relational_semantics;
#[path="../../native/control-perception-core/src/source_relation_matrix.rs"]mod source_relation_matrix;
#[path="../../native/control-perception-core/src/source_diagram_branch_context.rs"]mod source_diagram_branch_context;
#[path="../../native/control-perception-core/src/document_diagram.rs"]mod document_diagram;
#[path="../../native/control-perception-core/src/source_labelled_diagram.rs"]mod source_labelled_diagram;
fn main(){let q:serde_json::Value=serde_json::from_reader(std::io::stdin()).unwrap();let c=std::sync::atomic::AtomicBool::new(false);let v=source_labelled_diagram::analyze(&q,&c).unwrap();let i=source_labelled_diagram::interpret(&v,q["objective"].as_str().unwrap());println!("{}",serde_json::json!({"actualNewModule":v,"actualProvisionalSourceInterpretation":i}));}
