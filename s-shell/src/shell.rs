// AUTARCH HammurabiSCOS — SovereignShell Runtime State
// BSM-C Marker: shell.state
//
// SovereignShell holds the complete runtime state for the S-Shell session:
//   - SovereignSession (FM-1 proof — from sovereignty::init())
//   - SovereignKernel  (FM-2 state machine)
//   - KernelReady      (FM-2 proof token — Some after kernel boot)
//   - SovereignScheduler, IpcBus, HeartbeatMonitor (scos-kernel subsystems)
//   - IdePipeline (L0→L4 build pipeline)
//   - OutputFormat (text | json)
//
// Article II: SovereignSession wipes on drop — all RAM secrets are zeroed.
// Article X:  No subsystem may be used until the corresponding axiom is met.

use autarch_core::SovereignSession;
use autarch_ide::IdePipeline;
use krypt_db::SovereignIdentity;
use scos_kernel::{
    HeartbeatMonitor, IpcBus, KernelReady, SovereignKernel, SovereignScheduler,
    TerminusReason,
};
use std::collections::HashMap;
use std::path::PathBuf;

// ── OutputFormat ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Text,
    Json,
}

impl OutputFormat {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().trim() {
            "json" => Self::Json,
            _      => Self::Text,
        }
    }
}

// ── SovereignShell ────────────────────────────────────────────────────────────

/// The complete runtime state for one S-Shell session.
///
/// Instantiated once after FM-1 + FM-2 succeed. All subsystems are live.
/// Dropping this struct wipes the session (Article II).
pub struct SovereignShell {
    /// FM-1 proof — SovereignSession from sovereignty::init().
    /// Wipes all RAM secrets on drop (Article II).
    session:     SovereignSession,

    /// FM-2 state machine — tracks kernel lifecycle.
    kernel:      SovereignKernel,

    /// FM-2 proof token — Some after successful kernel::init().
    kernel_ready: Option<KernelReady>,

    /// Sovereignty-fair FIFO process scheduler (X.1, X.9).
    scheduler:   SovereignScheduler,

    /// In-process IPC mailbox bus (X.3, X.8).
    ipc:         IpcBus,

    /// Heartbeat monitor — detects stale processes (X.9).
    heartbeat:   HeartbeatMonitor,

    /// L0→L4 build pipeline.
    pipeline:    IdePipeline,

    /// Path to the Merkle audit log.
    pub audit_log: PathBuf,

    /// Output format for command results.
    pub output_format: OutputFormat,

    /// Command history — RAM-only, never written to disk (Article II).
    pub history: Vec<String>,

    /// Alias table: short-name → full command expansion.
    pub aliases: HashMap<String, String>,

    /// Sovereign shell environment variables (process-scoped, Article II).
    pub env_vars: HashMap<String, String>,
}

impl SovereignShell {
    /// Build the shell from an already-booted FM-1 session and FM-2 kernel.
    ///
    /// `kernel_ready` must be `Some` if `kernel.is_ready()` is `true`.
    pub fn new(
        session:      SovereignSession,
        kernel:       SovereignKernel,
        kernel_ready: Option<KernelReady>,
        audit_log:    PathBuf,
        output_dir:   &str,
        format:       OutputFormat,
    ) -> Self {
        let session_active = session.is_active();
        Self {
            session,
            kernel,
            kernel_ready,
            scheduler:  SovereignScheduler::default_capacity(),
            ipc:        IpcBus::new(),
            heartbeat:  HeartbeatMonitor::new(),
            pipeline:   IdePipeline::new(output_dir, session_active)
                            .with_validation()
                            .with_signing(),
            audit_log,
            output_format: format,
            history:  Vec::new(),
            aliases:  HashMap::new(),
            env_vars: HashMap::new(),
        }
    }

    // ── FM-1 accessors ────────────────────────────────────────────────────────

    /// Returns `true` if the FM-1 SovereignSession is active.
    pub fn session_active(&self) -> bool {
        self.session.is_active()
    }

    /// Borrow the FM-1 session (read-only).
    pub fn session(&self) -> &SovereignSession {
        &self.session
    }

    /// Borrow the ML-DSA-65 signing identity from the FM-1 session.
    /// Used by IPC token issuance and other modules that need to sign.
    pub fn session_identity(&self) -> &SovereignIdentity {
        &self.session.identity
    }

    /// Wipe the FM-1 session (Article II). Irreversible.
    pub fn wipe_session(&mut self) {
        self.session.wipe();
    }

    // ── FM-2 accessors ────────────────────────────────────────────────────────

    /// Returns `true` if the FM-2 kernel is ready.
    pub fn kernel_ready(&self) -> bool {
        self.kernel.is_ready()
    }

    /// Borrow the FM-2 KernelReady proof token.
    pub fn ready_token(&self) -> Option<&KernelReady> {
        self.kernel_ready.as_ref()
    }

    /// Borrow the kernel state machine (read-only).
    pub fn kernel(&self) -> &SovereignKernel {
        &self.kernel
    }

    /// Boot the kernel (FM-2). Called by `kernel boot` command.
    ///
    /// Returns `Ok(&KernelReady)` on success or an error string on failure.
    pub fn boot_kernel(&mut self, passphrase: &str) -> Result<&KernelReady, String> {
        match self.kernel.init(passphrase) {
            Ok(r) => {
                self.kernel_ready = Some(r.clone());
                Ok(self.kernel_ready.as_ref().expect("kernel_ready: assigned on the line above"))
            }
            Err(e) => Err(e.to_string()),
        }
    }

    /// Terminate the kernel.
    pub fn halt_kernel(&mut self, reason: TerminusReason) {
        self.kernel.terminate(reason);
        self.kernel_ready = None;
    }

    // ── Subsystem accessors ───────────────────────────────────────────────────

    pub fn scheduler(&self) -> &SovereignScheduler { &self.scheduler }
    pub fn scheduler_mut(&mut self) -> &mut SovereignScheduler { &mut self.scheduler }

    pub fn ipc_mut(&mut self) -> &mut IpcBus { &mut self.ipc }

    pub fn heartbeat(&self) -> &HeartbeatMonitor { &self.heartbeat }
    pub fn heartbeat_mut(&mut self) -> &mut HeartbeatMonitor { &mut self.heartbeat }

    pub fn pipeline_mut(&mut self) -> &mut IdePipeline { &mut self.pipeline }
}

// Shell has session secrets — explicitly not Clone or Send.
// Drop triggers Article II wipe via SovereignSession's Drop impl.

#[cfg(test)]
mod tests {
    use super::*;
    use autarch_ide::boot::dev_boot;
    use scos_kernel::TerminusReason;
    use std::future::Future;
    use std::path::PathBuf;

    // ── OutputFormat parsing ───────────────────────────────────────────────────

    #[test]
    fn output_format_defaults_to_text_for_unknown_input() {
        assert_eq!(OutputFormat::from_str("text"),    OutputFormat::Text);
        assert_eq!(OutputFormat::from_str("TEXT"),    OutputFormat::Text);
        assert_eq!(OutputFormat::from_str("unknown"), OutputFormat::Text);
        assert_eq!(OutputFormat::from_str(""),        OutputFormat::Text);
        assert_eq!(OutputFormat::from_str(" text "),  OutputFormat::Text);
    }

    #[test]
    fn output_format_json_case_insensitive() {
        assert_eq!(OutputFormat::from_str("json"), OutputFormat::Json);
        assert_eq!(OutputFormat::from_str("JSON"), OutputFormat::Json);
        assert_eq!(OutputFormat::from_str("Json"), OutputFormat::Json);
    }

    // ── FM-1: sovereignty::init() ──────────────────────────────────────────────

    fn run_async_test<F>(future: F)
    where
        F: Future<Output = ()> + Send + 'static,
    {
        std::thread::Builder::new()
            .name("s-shell-test".into())
            .stack_size(64 * 1024 * 1024)
            .spawn(move || {
                tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .expect("tokio runtime init failed")
                    .block_on(future);
            })
            .expect("failed to spawn s-shell test thread")
            .join()
            .expect("s-shell test thread panicked");
    }

    #[test]
    fn fm1_dev_boot_succeeds_with_valid_passphrase() {
        run_async_test(async {
            let session = dev_boot("sovereign", "SCOS-NODE-TEST").await
                .expect("FM-1 dev_boot must succeed with a valid passphrase");
            assert!(session.is_active(), "SovereignSession must be active after FM-1");
        });
    }

    #[test]
    fn fm1_empty_passphrase_is_refused() {
        run_async_test(async {
            let result = dev_boot("", "SCOS-NODE-TEST").await;
            assert!(result.is_err(), "FM-1 must refuse an empty passphrase (Article I.3)");
        });
    }

    // ── FM-2: scos.kernel.init() ───────────────────────────────────────────────

    #[test]
    fn fm2_kernel_init_succeeds_after_fm1() {
        run_async_test(async {
            let _session = dev_boot("sovereign", "SCOS-NODE-TEST").await
                .expect("FM-1 must succeed first");
            let audit = PathBuf::from("./test-fm2-init.log");
            let mut kernel = SovereignKernel::new(&audit, "7.0.0");
            let ready = kernel.init("sovereign")
                .expect("FM-2 kernel.init must succeed with a valid passphrase");
            assert!(!ready.session_id.is_empty(), "KernelReady must carry a non-empty session_id");
            assert!(kernel.is_ready(), "kernel must report ready after successful init");
        });
    }

    #[test]
    fn fm2_double_init_is_refused() {
        run_async_test(async {
            let _session = dev_boot("sovereign", "SCOS-NODE-TEST").await.expect("FM-1");
            let audit = PathBuf::from("./test-fm2-double.log");
            let mut kernel = SovereignKernel::new(&audit, "7.0.0");
            kernel.init("sovereign").expect("first init must succeed");
            let result = kernel.init("sovereign");
            assert!(result.is_err(), "FM-2 must refuse a second init on the same kernel");
        });
    }

    // ── SovereignShell construction & state accessors ──────────────────────────

    #[test]
    fn shell_full_boot_reflects_fm1_and_fm2_state() {
        run_async_test(async {
            let session = dev_boot("sovereign", "SCOS-NODE-TEST").await.expect("FM-1");
            let audit   = PathBuf::from("./test-shell-full.log");
            let mut kernel = SovereignKernel::new(&audit, "7.0.0");
            let ready = kernel.init("sovereign").expect("FM-2").clone();

            let shell = SovereignShell::new(
                session, kernel, Some(ready), audit, "./build", OutputFormat::Text,
            );

            assert!(shell.session_active(),       "FM-1: session must be active");
            assert!(shell.kernel_ready(),         "FM-2: kernel must be ready");
            assert!(shell.ready_token().is_some(), "FM-2: KernelReady proof token must be present");
            assert!(shell.history.is_empty(),     "command history must start empty");
            assert!(shell.aliases.is_empty(),     "alias table must start empty");
            assert!(shell.env_vars.is_empty(),    "env_vars must start empty");
            assert_eq!(shell.output_format, OutputFormat::Text);
        });
    }

    #[test]
    fn shell_degraded_mode_has_no_kernel_token() {
        run_async_test(async {
            let session = dev_boot("sovereign", "SCOS-NODE-TEST").await.expect("FM-1");
            let audit   = PathBuf::from("./test-shell-degraded.log");
            let kernel  = SovereignKernel::new(&audit, "7.0.0");

            let shell = SovereignShell::new(
                session, kernel, None, audit, "./build", OutputFormat::Text,
            );

            assert!(shell.session_active(),        "FM-1 session active even in degraded mode");
            assert!(!shell.kernel_ready(),         "degraded mode: kernel must NOT be ready");
            assert!(shell.ready_token().is_none(), "degraded mode: KernelReady token must be None");
        });
    }

    // ── boot_kernel: REPL-driven FM-2 ─────────────────────────────────────────

    #[test]
    fn shell_boot_kernel_transitions_degraded_to_ready() {
        run_async_test(async {
            let session = dev_boot("sovereign", "SCOS-NODE-TEST").await.expect("FM-1");
            let audit   = PathBuf::from("./test-boot-kernel.log");
            let kernel  = SovereignKernel::new(&audit, "7.0.0");

            let mut shell = SovereignShell::new(
                session, kernel, None, audit, "./build", OutputFormat::Json,
            );

            assert!(!shell.kernel_ready(), "must start in degraded mode");

            shell.boot_kernel("sovereign").expect("boot_kernel must succeed");

            assert!(shell.kernel_ready(),          "kernel must be ready after boot_kernel");
            assert!(shell.ready_token().is_some(), "KernelReady token must be set after boot_kernel");
        });
    }

    // ── halt_kernel: Article II wipe of FM-2 ──────────────────────────────────

    #[test]
    fn shell_halt_kernel_clears_ready_token() {
        run_async_test(async {
            let session = dev_boot("sovereign", "SCOS-NODE-TEST").await.expect("FM-1");
            let audit   = PathBuf::from("./test-halt-kernel.log");
            let mut kernel = SovereignKernel::new(&audit, "7.0.0");
            let ready = kernel.init("sovereign").expect("FM-2").clone();

            let mut shell = SovereignShell::new(
                session, kernel, Some(ready), audit, "./build", OutputFormat::Text,
            );

            assert!(shell.kernel_ready(), "must be ready before halt");

            shell.halt_kernel(TerminusReason::ExplicitHalt);

            assert!(!shell.kernel_ready(),         "kernel must NOT be ready after halt");
            assert!(shell.ready_token().is_none(), "KernelReady token must be cleared on halt");
        });
    }
}
