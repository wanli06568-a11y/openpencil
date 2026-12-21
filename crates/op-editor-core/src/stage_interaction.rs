//! Per-editor transient stage interaction. No state is serialized.
use super::{NodeId, StageTool};

/// An editor-only contact in world space. The stage animates a copy of the
/// rendered mesh so the document, export and undo history stay at rest.
#[derive(Debug, Clone)]
pub struct StagePat {
    pub root: NodeId,
    pub part: String,
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub radius: f32,
    pub start: f32,
    pub side: f32,
}
#[derive(Debug, Clone, Default)]
pub struct StageState {
    pub tool: StageTool,
    pub pats: Vec<StagePat>,
    pub layout_for: NodeId,
    pub wheel_zoom: f32,
    pub expanded_shapes: bool,
    pub material_open: bool,
    pub composer_open: bool,
}
