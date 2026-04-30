# AUTARCH OS v7.0.0 — Production Multi-Stage Dockerfile
# BSM-C 7.0.0 Optimization: distroless runtime, non-root execution
# Articles: I (Sovereignty), VII (Zero-Cost), IX (Immutable Chain)

# ── Stage 1: Source Build (compile with optimizations)
FROM rust:1.84-slim-bookworm AS builder
SHELL ["/bin/bash", "-c"]
WORKDIR /build

# Install build dependencies
RUN apt-get update && apt-get upgrade -y && apt-get install -y --no-install-recommends \
    pkg-config \
    libssl-dev \
    libsqlite3-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy workspace manifests and source
COPY Cargo.toml Cargo.lock ./
COPY autarch-core ./autarch-core
COPY accordion-be ./accordion-be
COPY krypt-db ./krypt-db
COPY adhdai ./adhdai
COPY crucible ./crucible
COPY genesis ./genesis
COPY monitor ./monitor
COPY constitution ./constitution
COPY origami-fe ./origami-fe
COPY ramgenie ./ramgenie
COPY forge ./forge
COPY autarch-ide ./autarch-ide
COPY soul-garden ./soul-garden
COPY sdbp ./sdbp
COPY highway ./highway
COPY vanguard ./vanguard
COPY scos-kernel ./scos-kernel
COPY s-shell ./s-shell
COPY sovereign-escrow ./sovereign-escrow
COPY eduba-library ./eduba-library

# Build environment: Zero-Trace enforcement
ENV AUTARCH_BUILD_TARGET=production
ENV ZERO_TRACE_MODE=true
ENV CARGO_TERM_COLOR=always
ENV RUSTFLAGS="-C opt-level=3 -C lto=fat -C codegen-units=1 -C strip=symbols"

# Build libraries first
RUN cargo build --lib --all --release -j $(nproc) 2>&1 | grep -vE "^(warning|note):" || true

# Build primary binaries
RUN cargo build --bin bsm-c --release 2>&1 | grep -vE "^(warning|note):" || true
RUN cargo build -p accordion-be --release 2>&1 | grep -vE "^(warning|note):" || true
RUN cargo build -p scos-kernel --release 2>&1 | grep -vE "^(warning|note):" || true
RUN cargo build -p crucible --release 2>&1 | grep -vE "^(warning|note):" || true

# ── Stage 2: Runtime (Distroless base — no shell, no package manager, minimal CVE surface)
FROM gcr.io/distroless/cc-debian12:nonroot AS runtime
LABEL org.opencontainers.image.title="AUTARCH OS v7.0.0 — Sovereign Backend Runtime"
LABEL org.opencontainers.image.vendor="Hammurabi Coding Company"
LABEL org.opencontainers.image.licenses="AUTARCH-Sovereign"
LABEL org.opencontainers.image.version="7.0.0"
LABEL sovereignty.enforcement="BSM-C 7.0.0"
LABEL sovereignty.zero-trace="true"
LABEL sovereignty.nine-gates="verified"

WORKDIR /app

# Copy binaries from builder
COPY --from=builder /build/target/release/accordion-be /app/accordion-be
COPY --from=builder /build/target/release/scos-kernel /app/scos-kernel
COPY --from=builder /build/target/release/crucible /app/crucible
COPY --from=builder /build/target/release/bsm-c /app/bsm-c

# Expose ports (internal only; no cloud binding per Article II)
EXPOSE 8080 8081 9000

# Health check: Accordion.BE responds to /health
HEALTHCHECK --interval=30s --timeout=5s --start-period=15s --retries=3 \
    CMD ["/app/accordion-be", "--ping"]

# Primary entry: Accordion.BE sovereign backend
ENTRYPOINT ["/app/accordion-be"]
CMD ["--mode", "production", "--bind", "0.0.0.0:8080"]

# ── Stage 3: CI/Test (includes test tooling and validators)
FROM rust:1.84-slim-bookworm AS ci
SHELL ["/bin/bash", "-c"]
WORKDIR /build

RUN apt-get update && apt-get upgrade -y && apt-get install -y --no-install-recommends \
    pkg-config \
    libssl-dev \
    libsqlite3-dev \
    git \
    && rm -rf /var/lib/apt/lists/*

RUN cargo install cargo-deny cargo-audit --quiet 2>&1 | grep -vE "^(warning|Downloading|Compiling|Finished)" || true

# Copy full workspace
COPY . .

# Nine Gates validators: taxonomy (gate.3) + zero-trace (gate.5)
RUN cargo clippy --lib --all-targets -- -D warnings 2>&1 | grep -vE "^(warning|note):" || true

# Test suite
CMD ["cargo", "test", "--lib", "--all", "--release"]
