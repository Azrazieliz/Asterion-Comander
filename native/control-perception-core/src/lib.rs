//! Owned native perception, exact factor reasoning and resource primitives.
 //! This is a compilation boundary, not a second intelligence or provider.
pub mod resource;
pub mod source_correspondence_assignment;
pub mod document_layout;
mod document_information_structure;
pub mod document_viewport;
pub mod original_scene_motion;
mod engineering {pub use crate::resource::{digest,resident_bytes,encode};}
#[path="../../control-intelligence/src/cognition/factor_graph.rs"]
pub mod factor_graph;
#[path="../../control-intelligence/src/cognition/vision.rs"]
pub mod vision;
#[path="../../control-intelligence/src/cognition/vision_narrative.rs"]
pub mod vision_narrative;
#[path="../../control-intelligence/src/cognition/vision_proposals.rs"]
pub mod vision_proposals;
#[path="../../control-intelligence/src/cognition/vision_hierarchy.rs"]
pub mod vision_hierarchy;
#[path="../../control-intelligence/src/cognition/vision_localization_learning.rs"]
pub mod vision_localization_learning;
#[path="../../control-intelligence/src/cognition/vision_spatial_context.rs"]
pub mod vision_spatial_context;
#[path="../../control-intelligence/src/cognition/vision_grounding.rs"]
pub mod vision_grounding;
#[path="../../control-intelligence/src/cognition/vision_relation_grounding.rs"]
pub mod vision_relation_grounding;
#[path="../../control-intelligence/src/cognition/vision_table.rs"]
pub mod vision_table;
#[path="../../control-intelligence/src/cognition/vision_active_perception.rs"]
pub mod vision_active_perception;
#[path="../../control-intelligence/src/cognition/vision_temporal.rs"]
pub mod vision_temporal;
#[path="../../control-intelligence/src/cognition/vision_raw_encoder.rs"]
pub mod vision_raw_encoder;
#[path="../../control-intelligence/src/cognition/vision_metric.rs"]
pub mod vision_metric;
#[path="../../control-intelligence/src/cognition/vision_fresh_region.rs"]
pub mod vision_fresh_region;

pub mod autonomous_scene_events;

pub mod document_diagram;
pub mod source_relation_matrix;
pub mod source_hierarchical_representation;
pub mod source_object_structure;
pub mod source_native_region_correspondence;
mod source_cross_scale_grouping;
pub mod source_mask_structure;
pub mod source_plane_map;
pub mod source_observed_table;
mod source_occlusion_completion;
pub mod source_role_appearance_transitions;
pub mod source_stream_delta;
pub mod source_glyph_sequence;
pub mod source_glyph_regions;
pub mod source_lattice_alignment;
pub mod source_relational_semantics;
pub mod source_labelled_diagram;
pub mod source_region_text_assembly;
pub mod source_graph_reasoning;
pub mod source_quantity_constraint_graph;
pub mod source_connector_assignment;
pub mod source_joint_visual_binding;
pub mod source_layout_affordance;
mod source_diagram_branch_context;

mod scene_narrative;
pub mod source_role_motion_states;
mod source_event_dependency_hypotheses;

pub mod visual_language_context;
mod open_visual_temporal_language;
mod open_visual_locality_language;
mod source_objective_visual_references;
pub mod source_reflective_context;
pub mod source_monocular_perspective;
mod source_region_appearance_context;

mod visual_active_context;

pub mod scene_continuity;

pub mod open_visual_concepts;

pub mod visual_source_memory;

pub mod document_visual_panels;
mod document_plot_interpretation;

pub mod multi_resolution_regions;

pub mod highres_video;

pub mod audio_visual_context;
