// BSM-CODE: accordion.deploy.docker()
// Dockerfile generation from schema.
// Produces a multi-stage Rust build with a minimal Debian slim runtime image.

use crate::schema::types::AutarchSchema;
use handlebars::Handlebars;
use serde_json::json;

const DOCKERFILE_TEMPLATE: &str = r#"# AUTARCH Sovereign — Generated Dockerfile
# BSM-CODE: accordion.deploy.docker()
# Project: {{project_name}}  |  Version: {{version}}
# Zero-Trace: No telemetry, no external calls at runtime.

FROM rust:slim-bookworm AS builder
WORKDIR /app

# Cache dependencies layer
COPY Cargo.toml Cargo.lock ./
COPY accordion-be/Cargo.toml accordion-be/
RUN mkdir -p accordion-be/src && echo "fn main(){}" > accordion-be/src/main.rs
RUN cargo build --release -p accordion-be --bin accordion-be || true

# Build application
COPY . .
RUN touch accordion-be/src/main.rs
RUN cargo build --release --bin accordion-be

# ── Runtime stage ──────────────────────────────────────────────────────────
FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates libssl3 \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/accordion-be /usr/local/bin/accordion-be
COPY --from=builder /app/.autarch.yaml /app/.autarch.yaml

WORKDIR /app
EXPOSE {{port}}

ENV ACCORDION_BIND="0.0.0.0:{{port}}"
ENV ACCORDION_DB_PATH="/data/autarch.db"

VOLUME ["/data"]

# Zero-Trace: run as non-root user
RUN useradd -r -u 1001 -g root accordion
USER accordion

CMD ["accordion-be"]
"#;

/// BSM-CODE: accordion.deploy.docker()
/// Generate a Dockerfile for the given schema.
pub fn generate(schema: &AutarchSchema, port: u16) -> anyhow::Result<String> {
    let mut hbs = Handlebars::new();
    hbs.set_strict_mode(false);
    hbs.register_template_string("dockerfile", DOCKERFILE_TEMPLATE)?;

    let data = json!({
        "project_name": schema.namespace,
        "version": schema.version,
        "port": port,
    });

    hbs.render("dockerfile", &data).map_err(Into::into)
}
