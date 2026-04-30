// BSM-CODE: accordion.deploy.caddy()
// Caddyfile generation — auto-HTTPS reverse proxy to Accordion.BE.
// Caddy handles TLS termination; Accordion.BE receives plain HTTP internally.

use crate::schema::types::AutarchSchema;
use handlebars::Handlebars;
use serde_json::json;

const CADDYFILE_TEMPLATE: &str = r#"# AUTARCH Sovereign — Generated Caddyfile
# BSM-CODE: accordion.deploy.caddy()
# Project: {{project_name}}  |  Auto-HTTPS via Caddy
# Zero-Trace: No logging of request bodies or client IPs.

{{domain}} {
    reverse_proxy localhost:{{port}}

    encode gzip

    header {
        # Security headers — Zero-Trace
        Strict-Transport-Security "max-age=63072000; includeSubDomains; preload"
        X-Frame-Options             "DENY"
        X-Content-Type-Options      "nosniff"
        Referrer-Policy             "no-referrer"
        Permissions-Policy          "geolocation=(), microphone=(), camera=()"
        # Strip server identification
        -Server
        -X-Powered-By
    }

    # Zero-Trace: disable access log (no IP tracking)
    log {
        output discard
    }
}
"#;

const DOCKER_COMPOSE_TEMPLATE: &str = r#"# AUTARCH Sovereign — Generated docker-compose.yml
# BSM-CODE: accordion.deploy.compose()
# Project: {{project_name}}
# Usage: docker compose up -d

version: "3.9"

services:
  accordion-be:
    build: .
    image: {{project_name}}-accordion-be:{{version}}
    restart: unless-stopped
    ports:
      - "127.0.0.1:{{port}}:{{port}}"
    volumes:
      - accordion_data:/data
      - ./.autarch.yaml:/app/.autarch.yaml:ro
    environment:
      - ACCORDION_BIND=0.0.0.0:{{port}}
      - ACCORDION_DB_PATH=/data/autarch.db
      - RUST_LOG=accordion_be=info
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:{{port}}/health"]
      interval: 30s
      timeout: 5s
      retries: 3

  caddy:
    image: caddy:2-alpine
    restart: unless-stopped
    ports:
      - "80:80"
      - "443:443"
    volumes:
      - ./Caddyfile:/etc/caddy/Caddyfile:ro
      - caddy_data:/data
      - caddy_config:/config
    depends_on:
      - accordion-be

volumes:
  accordion_data:
  caddy_data:
  caddy_config:
"#;

/// BSM-CODE: accordion.deploy.caddy()
/// Generate a Caddyfile for the given schema.
pub fn generate_caddyfile(schema: &AutarchSchema, domain: &str, port: u16) -> anyhow::Result<String> {
    let mut hbs = Handlebars::new();
    hbs.set_strict_mode(false);
    hbs.register_template_string("caddyfile", CADDYFILE_TEMPLATE)?;

    let data = json!({
        "project_name": schema.namespace,
        "domain": domain,
        "port": port,
    });

    hbs.render("caddyfile", &data).map_err(Into::into)
}

/// BSM-CODE: accordion.deploy.compose()
/// Generate a docker-compose.yml for the given schema.
pub fn generate_compose(schema: &AutarchSchema, port: u16) -> anyhow::Result<String> {
    let mut hbs = Handlebars::new();
    hbs.set_strict_mode(false);
    hbs.register_template_string("compose", DOCKER_COMPOSE_TEMPLATE)?;

    let data = json!({
        "project_name": schema.namespace,
        "version": schema.version,
        "port": port,
    });

    hbs.render("compose", &data).map_err(Into::into)
}
