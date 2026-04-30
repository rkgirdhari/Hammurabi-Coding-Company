// AUTARCH Origami-FE — Event Listeners (Zero Tauri)
// BSM-C v7.0.0: events are RAM-resident channel messages, never persisted.
use serde::{Deserialize, Serialize};

/// Events emitted by Accordion-BE or the build pipeline.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "type")]
pub enum AccordionEvent {
    PipelineStage { stage: String, level: String, success: bool, output: Option<String> },
    SovereigntyScore { score: f64, zero_trace: bool },
    CrdtSync { entity: String, peer_id: String, op_count: usize },
    Health { connected: bool, latency_ms: u32 },
    NlpResult { intent_level: String, domain: String, markers: Vec<String> },
}
