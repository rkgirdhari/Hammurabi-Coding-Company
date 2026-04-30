use std::path::{Path, PathBuf};

use axum::{
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use chrono::Utc;
use serde::Serialize;
use serde_yaml::Value;

use crate::schema::{parser, types::AutarchSchema};

#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
}

#[derive(Debug, Serialize)]
pub struct WorkspaceResponse {
    pub namespace: String,
    pub version: String,
    pub sovereignty: String,
    pub workspace: String,
    pub build_target: String,
    pub zero_trace: bool,
    pub project_count: usize,
    pub entity_count: usize,
    pub feature_count: usize,
    pub compliance: Vec<String>,
    pub projects: Vec<ProjectSummary>,
    pub pipeline: Vec<PipelineStageResponse>,
    pub agents: Vec<AgentStatus>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectSummary {
    pub id: String,
    pub name: String,
    pub namespace: String,
    pub version: String,
    pub path: String,
    pub role: String,
    pub status: String,
    pub entity_count: usize,
    pub sovereignty_score: f64,
    pub zero_trace: bool,
    pub last_opened: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PipelineStageResponse {
    pub level: String,
    pub label: String,
    pub module: String,
    pub detail: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AgentStatus {
    pub name: String,
    pub division: String,
    pub action: String,
    pub status: String,
    pub sovereignty_score: f64,
    pub zero_trace: bool,
}

#[derive(Debug)]
struct WorkspaceSnapshot {
    root_dir: PathBuf,
    schema: AutarchSchema,
    raw_yaml: Value,
}

pub fn router() -> Router {
    Router::new()
        .route("/api/v1/origami/workspace", get(workspace_handler))
        .route("/api/v1/origami/projects", get(projects_handler))
        .route("/api/v1/origami/pipeline", get(pipeline_handler))
        .route("/api/v1/origami/agents", get(agents_handler))
}

async fn workspace_handler() -> Result<Json<WorkspaceResponse>, OrigamiApiError> {
    let snapshot = load_workspace_snapshot()?;
    Ok(Json(build_workspace_response(&snapshot)))
}

async fn projects_handler() -> Result<Json<Vec<ProjectSummary>>, OrigamiApiError> {
    let snapshot = load_workspace_snapshot()?;
    Ok(Json(build_projects(&snapshot)))
}

async fn pipeline_handler() -> Result<Json<Vec<PipelineStageResponse>>, OrigamiApiError> {
    let snapshot = load_workspace_snapshot()?;
    Ok(Json(build_pipeline(&snapshot)))
}

async fn agents_handler() -> Result<Json<Vec<AgentStatus>>, OrigamiApiError> {
    let snapshot = load_workspace_snapshot()?;
    Ok(Json(build_agents(&snapshot)))
}

fn build_workspace_response(snapshot: &WorkspaceSnapshot) -> WorkspaceResponse {
    let projects = build_projects(snapshot);
    let pipeline = build_pipeline(snapshot);
    let agents = build_agents(snapshot);

    WorkspaceResponse {
        namespace: snapshot.schema.namespace.clone(),
        version: snapshot.schema.version.clone(),
        sovereignty: snapshot.schema.sovereignty.clone(),
        workspace: snapshot.schema.build.workspace.clone(),
        build_target: snapshot.schema.build.target.clone(),
        zero_trace: snapshot.schema.zero_trace.enabled,
        project_count: projects.len(),
        entity_count: snapshot.schema.entities.len(),
        feature_count: snapshot.schema.features.len(),
        compliance: snapshot.schema.compliance.clone(),
        projects,
        pipeline,
        agents,
    }
}

fn build_projects(snapshot: &WorkspaceSnapshot) -> Vec<ProjectSummary> {
    let now = Utc::now().to_rfc3339();

    snapshot
        .schema
        .build
        .members
        .iter()
        .map(|member| {
            let project_path = snapshot.root_dir.join(member);
            let present = project_path.exists();
            let role = classify_member(member);
            let sovereignty_score = project_score(member, present, snapshot.schema.zero_trace.enabled);

            ProjectSummary {
                id: member.clone(),
                name: member.clone(),
                namespace: snapshot.schema.namespace.clone(),
                version: snapshot.schema.version.clone(),
                path: project_path.display().to_string(),
                role: role.to_string(),
                status: if present { "ready" } else { "missing" }.to_string(),
                entity_count: if role == "backend" || role == "frontend" {
                    snapshot.schema.entities.len()
                } else {
                    0
                },
                sovereignty_score,
                zero_trace: snapshot.schema.zero_trace.enabled,
                last_opened: now.clone(),
            }
        })
        .collect()
}

fn build_pipeline(snapshot: &WorkspaceSnapshot) -> Vec<PipelineStageResponse> {
    let pipeline_mapping = snapshot
        .raw_yaml
        .get("bsm_c")
        .and_then(|value| value.get("pipeline"))
        .and_then(Value::as_mapping);

    ["L0", "L1", "L2", "L3", "L4"]
        .into_iter()
        .map(|level| {
            let detail = pipeline_mapping
                .and_then(|mapping| mapping.get(&Value::String(level.to_string())))
                .and_then(Value::as_str)
                .unwrap_or("unconfigured")
                .to_string();

            let (label, module, status) = match level {
                "L0" => ("Intent", "ramgenie", "ready"),
                "L1" => ("Schema", "bsm_c", "ready"),
                "L2" => ("Markers", "forge", "ready"),
                "L3" => ("Workspace", "crucible", "ready"),
                "L4" => ("Artifact", "genesis", "pending"),
                _ => ("Unknown", "unknown", "pending"),
            };

            PipelineStageResponse {
                level: level.to_string(),
                label: label.to_string(),
                module: module.to_string(),
                detail,
                status: status.to_string(),
            }
        })
        .collect()
}

fn build_agents(snapshot: &WorkspaceSnapshot) -> Vec<AgentStatus> {
    let always_active = snapshot
        .raw_yaml
        .get("bsm_c")
        .and_then(|value| value.get("always_active"))
        .and_then(Value::as_sequence)
        .cloned()
        .unwrap_or_default();

    let mut agents = vec![
        agent_status("forge_agent", "Forge", "compile(workspace=accordion-be)", "ready", 100.0, snapshot),
        agent_status("origami_ui", "Frontend", "render(workbench=wasm)", "ready", 100.0, snapshot),
        agent_status("crucible_agent", "Validation", "validate(gates=9)", "ready", 100.0, snapshot),
        agent_status("ramgenie_agent", "Intent", "parse_and_synthesize()", "ready", 98.0, snapshot),
    ];

    for item in always_active {
        if let Some(action) = item.as_str() {
            agents.push(agent_status(
                action,
                "Always Active",
                action,
                "active",
                100.0,
                snapshot,
            ));
        }
    }

    agents
}

fn agent_status(
    name: &str,
    division: &str,
    action: &str,
    status: &str,
    sovereignty_score: f64,
    snapshot: &WorkspaceSnapshot,
) -> AgentStatus {
    AgentStatus {
        name: name.to_string(),
        division: division.to_string(),
        action: action.to_string(),
        status: status.to_string(),
        sovereignty_score,
        zero_trace: snapshot.schema.zero_trace.enabled,
    }
}

fn classify_member(member: &str) -> &'static str {
    match member {
        "accordion-be" => "backend",
        "origami-fe" => "frontend",
        "krypt-db" | "ramgenie" | "genesis" | "crucible" | "highway" | "vanguard" => "service",
        "autarch-ide" | "s-shell" | "scos-kernel" => "runtime",
        _ => "workspace",
    }
}

fn project_score(member: &str, present: bool, zero_trace: bool) -> f64 {
    let mut score = 70.0;
    if present {
        score += 20.0;
    }
    if zero_trace {
        score += 5.0;
    }
    if matches!(member, "accordion-be" | "origami-fe") {
        score += 5.0;
    }
    score
}

fn load_workspace_snapshot() -> Result<WorkspaceSnapshot, OrigamiApiError> {
    let schema_path = locate_schema_path(Path::new("."))
        .ok_or_else(|| OrigamiApiError::new(StatusCode::NOT_FOUND, ".autarch.yaml not found"))?;

    let raw = std::fs::read_to_string(&schema_path).map_err(|err| {
        OrigamiApiError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("failed to read '{}': {err}", schema_path.display()),
        )
    })?;

    let raw_yaml = serde_yaml::from_str::<Value>(&raw).map_err(|err| {
        OrigamiApiError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("failed to parse '{}': {err}", schema_path.display()),
        )
    })?;

    let schema = parser::parse_str(&raw).map_err(|err| {
        OrigamiApiError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("failed to parse AUTARCH schema: {err}"),
        )
    })?;

    let root_dir = schema_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));

    Ok(WorkspaceSnapshot {
        root_dir,
        schema,
        raw_yaml,
    })
}

fn locate_schema_path(start_dir: &Path) -> Option<PathBuf> {
    let candidates = [
        start_dir.join(".autarch.yaml"),
        start_dir.join("..").join(".autarch.yaml"),
        start_dir.join("../..").join(".autarch.yaml"),
    ];

    candidates.into_iter().find(|path| path.exists())
}

struct OrigamiApiError {
    status: StatusCode,
    message: String,
}

impl OrigamiApiError {
    fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }
}

impl IntoResponse for OrigamiApiError {
    fn into_response(self) -> axum::response::Response {
        (self.status, Json(ErrorResponse { error: self.message })).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_core_members() {
        assert_eq!(classify_member("accordion-be"), "backend");
        assert_eq!(classify_member("origami-fe"), "frontend");
        assert_eq!(classify_member("autarch-ide"), "runtime");
    }

    #[test]
    fn project_score_prefers_present_zero_trace_projects() {
        assert!(project_score("origami-fe", true, true) > project_score("origami-fe", false, true));
        assert!(project_score("accordion-be", true, true) >= 100.0);
    }
}
