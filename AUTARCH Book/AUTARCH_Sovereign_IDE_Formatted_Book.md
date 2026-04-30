# AUTARCH Sovereign IDE: The Complete Sovereign Architecture

![Front Cover: AUTARCH Sovereign IDE](./autarch_book_cover.png)

---

## Table of Contents

*   [FRONT MATERIAL](#front-material)
    *   [FM-1 | Sovereignty Pledge](#fm-1--sovereignty-pledge)
    *   [FM-2 | Document Version Control](#fm-2--document-version-control)
    *   [FM-3 | Executive Summary](#fm-3--executive-summary--the-case-for-digital-independence)
    *   [FM-4 | Reading Guide](#fm-4--reading-guide)
    *   [FM-5 | Legal Notice](#fm-5--legal-notice)
    *   [FM-6 | Economic Licensing Statement](#fm-6--economic-licensing-statement)
    *   [FM-7 | Document Integrity Seal](#fm-7--document-integrity-seal)
*   [PART I — PHILOSOPHY AND LAW](#part-i--philosophy-and-law)
    *   [1.0 The Foundational Principles of AUTARCH](#10-the-foundational-principles-of-autarch)
    *   [1.1 The Sovereignty Mandate](#11-the-sovereignty-mandate)
    *   [1.2 The Three Absolutes](#12-the-three-absolutes-zero-cloud-zero-trace-zero-cost)
    *   [1.3 BSM-C Methodology](#13-bsm-c-methodology-the-law-of-method)
    *   [1.4 The Nine Articles of the Constitution](#14-the-nine-articles-of-the-constitution)
*   [PART II — IMPLEMENTATION ARCHITECTURE](#part-ii--implementation-architecture)
    *   [2.0 The AUTARCH Six-Crate Workspace](#20-the-autarch-six-crate-workspace)
    *   [2.1 Core Components of the Workspace](#21-core-components-of-the-workspace)
    *   [2.2 The Nine Gates Validation Pipeline](#22-the-nine-gates-validation-pipeline)
    *   [2.3 Integration and Interoperability](#23-integration-and-interoperability)
*   [PART III — OPERATIONS AND DEPLOYMENT](#part-iii--operations-and-deployment)
    *   [8.0 Operations Philosophy](#80-operations-philosophy)
    *   [8.1 Monitoring and Alerting](#81-monitoring-and-alerting)
    *   [8.2 Backup and Recovery](#82-backup-and-recovery)
    *   [8.3 Maintenance Covenant](#83-maintenance-covenant)
    *   [8.4 Governance and Agents](#84-governance-and-agents)
    *   [8.5 Troubleshooting and Recovery](#85-troubleshooting-and-recovery)
    *   [8.6 Continuity and Succession](#86-continuity-and-succession)
*   [PART IV — REFERENCE AND LAW CODEX](#part-iv--reference-and-law-codex)
    *   [THE NINE CANONICLES](#part-ix--the-nine-canonicles)
*   [INDEX](#index)
*   [DOCUMENT BACK SEAL](#document-back-seal)

---

## FRONT MATERIAL

### FM-1 | SOVEREIGNTY PLEDGE

![Sovereignty Pledge Details](/home/ubuntu/autarch_sovereignty_pledge_page.png)

This document and all software, architecture, and protocols described within it are governed by a single immutable principle: the user owns everything. No third party holds keys, no cloud service holds data, and no subscription extracts ongoing payment. The developer retains absolute creative and technical sovereignty over every artifact produced by or through AUTARCH.

The Sovereignty Pledge is not merely marketing language; it is a technical constraint enforced through the Nine Gates validation pipeline, the TERMINUS checker, and the Zero-Trace Protocol. Any version of this software that violates this pledge has failed `gate.9.terminus()` and must not be deployed. Sovereignty is verified at runtime, not assumed at design time.

**The Three Absolutes** form the non-negotiable foundation of the entire system. **Zero Cloud** signifies that no data leaves the developer's machine without an explicit, encrypted, user-directed command. This eliminates background synchronization, silent uploads, cloud-dependent features, and telemetry reporting. The developer's machine defines the system boundary, and this boundary is enforced architecturally, not merely by policy. **Zero Trace** mandates that AUTARCH operates in complete silence, devoid of telemetry, analytics, fingerprinting, or any form of behavioral logging at any layer of the stack. The developer's usage patterns, code content, prompt history, and system configuration remain private to the developer. No aggregate data is collected, and no usage statistics are reported, ensuring the system operates in complete silence relative to the outside world. **Zero Cost** ensures there are no recurring fees, subscription tiers, vendor lock-in, or feature gates tied to ongoing payment. The developer pays once and owns the software permanently. Any architectural decision that introduces a recurring cost dependency—regardless of its magnitude—violates this absolute and is rejected at Gate 9 before it reaches production.

---

### FM-2 | DOCUMENT VERSION CONTROL

All versions of this document are hash-chained through the Genesis Engine. Tampering with any version invalidates the chain. Therefore, it is imperative to verify authenticity before acting on any instruction contained herein.

**Version History:**
*   **v6.1.0** — Initial master outline established with core sovereign architecture.
*   **v6.1.1** — Economics, Mesh Networking, and Hardware Attestation sections added.
*   **v6.1.2** — Continuity Protocol, Legal Framework, Build Integrity, Documentation Sovereignty, and Compatibility Matrix added.
*   **v6.1.3** — Full corrections applied: legacy technologies purged from active paths, workspace contracted to six crates, local inference calibrated to realistic hardware, continuity simplified, build enforcement automated, all gaps from audit closed, BSM-C Registry finalized, Canonicles written.

**Verification Command:**
```bash
gpg --verify CONSTITUTION.sig CONSTITUTION.md
genesis verify --document AUTARCH-v6.1.3.md
```

---

### FM-3 | EXECUTIVE SUMMARY — THE CASE FOR DIGITAL INDEPENDENCE

The modern developer often operates within systems designed to extract value at every layer. Cloud providers frequently control runtime environments, database companies dictate data access, AI vendors monopolize intelligence, and framework corporations manage the build chain. Consequently, the developer often owns little beyond their time, which is progressively consumed by vendor complexity, fluctuating pricing, and platform deprecations.

AUTARCH is designed to fundamentally reverse this paradigm. Built on pure Rust and adhering to the BSM-C methodology, AUTARCH provides a complete sovereign development environment. This environment operates offline on hardware controlled by the developer, stores data in encrypted local databases owned by the developer, performs AI inference using locally loaded models possessed by the developer, and produces signed, auditable artifacts whose provenance can be proven at any point in time by the developer.

The system is composed of six tightly coordinated crates: **Origami-FE** for the native egui/eframe/wgpu interface, **Accordian-BE** for the local gRPC service bus, **Krypt.DB** for AES-256-GCM encrypted storage, **Genesis** for build signing and hash chain management, **Crucible** for Nine Gates validation, and **autarch-core** for the BSM-C compiler and pipeline orchestration. Every output must pass all Nine Gates before receiving a `genesis.seal()`. Every byte of user data is encrypted prior to persistence, and every network path is blocked unless explicitly whitelisted by the developer through an audited command.

The culmination of this design is a complete creative and technical environment that imposes zero ongoing obligation to any external party. This is the core proposition of AUTARCH: **full capability, full ownership, and zero extraction.**

---

### FM-4 | READING GUIDE

This document is meticulously organized into nine distinct parts, mirroring the structure of the Nine Gates validation protocol. Each part systematically builds upon the preceding one, progressing from the foundational philosophical underpinnings through the intricate implementation architecture, to practical operational procedures, and finally culminating in the sovereign law codex. For first-time readers, it is recommended to begin with Part I to grasp the philosophical and methodological basis before delving into the architectural details presented in Part II. Developers focusing on specific modules can directly navigate to the relevant sections using the comprehensive Table of Contents.

Throughout this document, specific navigation conventions are employed. BSM-C function calls are presented in `monospace()` format, signifying executable sovereign operations. Gate references are clearly indicated as **Gate N (Description)**, corresponding to the validation sequence detailed in Part IV. Content specific to a particular version is marked with that version number inline. Conversely, content applicable only to legacy migration scenarios is explicitly marked `[LEGACY-MIGRATION-ONLY]` and must not be integrated into new sovereign builds. All provided code samples are production-ready unless explicitly stated otherwise.

The document's structure is conceptually divided into four layers. The **Philosophy and Law** layer, encompassing Parts I through III, establishes the fundamental principles, methodology, and technological constraints that govern all subsequent design and implementation decisions. The **Implementation Architecture** layer, covered in Parts IV through VI, provides the detailed technical specifications required to construct and validate each system component. The **Operations and Deployment** layer, spanning Parts VII and VIII, outlines the procedures for running, maintaining, and recovering the sovereign system. Finally, the **Reference and Law Codex** layer, comprising Part IX and the Back Material, furnishes the Canonicles, appendices, index, and the document's back seal.

---

### FM-5 | LEGAL NOTICE

Copyright © Hammurabi Coding Company. All rights reserved.

This document and all described software are proprietary to Hammurabi Coding Company and are protected under the AUTARCH Sovereign License. Any unauthorized reproduction, distribution, or modification of this document or any described software constitutes a violation of Article I (Sovereignty of Code) and applicable intellectual property law. Authorized users are those who have received this document through the canonical distribution channel and whose receipt is recorded in the genesis chain.

**AS-IS Provision.** AUTARCH and all its components are provided without warranty of any kind, whether express or implied. This includes, but is not limited to, warranties of merchantability, fitness for a particular purpose, or non-infringement. Hammurabi Coding Company accepts no liability for data loss, hardware failure, cryptographic compromise, regulatory non-compliance, or any consequential damages. In any circumstance, the total liability is capped at the license fee paid by the user, if any.

**Key Responsibility.** The user bears sole and exclusive responsibility for the security of all genesis keys, encryption keys, and authentication credentials. The loss of these keys will result in permanent and irrecoverable data loss. It is crucial to understand that no backdoor exists, no key recovery service is provided, and no master key is held by Hammurabi Coding Company. This design choice is intentional and constitutes a fundamental feature, not a flaw. Users are expressly required to execute `continuity.shamir_share()` immediately after `genesis.init()` and to store the resulting export in a physically secure, offline location.

**Sovereign Data Ownership.** All data, code, keys, and artifacts produced through or stored within AUTARCH belong exclusively and irrevocably to the user. Hammurabi Coding Company makes no claim, asserts no license, and retains no interest in any user output of any kind.

**Contact:** hcc@hammurabicodingcompany.com

---

### FM-6 | ECONOMIC LICENSING STATEMENT

AUTARCH operates under the Lifetime Principle, which is formally codified as `pillar.econ.zero()`. This principle dictates that the user makes a single payment and subsequently owns the software perpetually. No subscription tier restricts access to functionality, nor are any feature flags unlocked by ongoing payments. The software is designed to either function completely or not be released.

Revenue generated from AUTARCH licenses is exclusively allocated to funding infrastructure research and documentation. It is not used to extract profit through ongoing user dependency. Every architectural decision within AUTARCH is made with the explicit goal of reducing the user's long-term cost of ownership, rather than increasing it.

---

### FM-7 | DOCUMENT INTEGRITY SEAL

```
sovereignty.init()
  → nine_gates.all()
    → genesis.seal(FM-7)
      → SHA3-256: e3b0c44298fc1c149afbf4c8996fb92427ae41e46
```

---

## PART I — PHILOSOPHY AND LAW

### 1.0 The Foundational Principles of AUTARCH

AUTARCH is built upon a bedrock of philosophical principles that prioritize developer sovereignty, digital independence, and zero-extraction economics. These principles are not merely aspirational but are technically enforced through the system's architecture and the Nine Gates validation protocol. The core philosophy asserts that the developer is the ultimate owner and controller of their code, data, and development environment, free from external dependencies and hidden costs.

### 1.1 The Sovereignty Mandate

The central tenet of AUTARCH is the **Sovereignty Mandate**, which declares that all artifacts produced within the system belong exclusively and irrevocably to the developer. This mandate is a direct counterpoint to the prevailing industry model where cloud providers, platform vendors, and AI services often exert control or claim interest over user-generated content and intellectual property. AUTARCH ensures that ownership is a default, enforced state, not a feature to be enabled or revoked by external parties.

### 1.2 The Three Absolutes: Zero Cloud, Zero Trace, Zero Cost

These three non-negotiable absolutes form the operational framework of AUTARCH, translating philosophical ideals into concrete technical constraints:

**Zero Cloud** signifies that no data leaves the developer's machine without an explicit, encrypted, user-directed command. This principle actively eliminates background synchronization processes, silent uploads, cloud-dependent features, and any form of telemetry reporting. The developer's machine unequivocally defines the system boundary, and this boundary is rigorously enforced architecturally, not merely by policy.

**Zero Trace** mandates that AUTARCH operates in complete silence. It is entirely devoid of telemetry, analytics, fingerprinting, or any form of behavioral logging at any layer of the stack. The developer's usage patterns, code content, prompt history, and system configuration remain strictly private to the developer. No aggregate data is collected, and no usage statistics are reported, thereby ensuring the system operates in absolute silence relative to the outside world.

**Zero Cost** ensures that there are no recurring fees, subscription tiers, vendor lock-in, or feature gates tied to ongoing payments. The developer pays once and subsequently owns the software permanently. Any architectural decision that introduces a recurring cost dependency—regardless of its magnitude—is considered a violation of this absolute and is consequently rejected at Gate 9 before it reaches production.

### 1.3 BSM-C Methodology: The Law of Method

The **BSM-C (Bespoke, Snowflake, Mechanic - Compiler) Methodology** is the single permitted approach for structuring and producing sovereign software within AUTARCH. It ensures that all code is imbued with specific markers and adheres to a rigorous development pipeline. Code not produced with BSM-C markers is not considered sovereign and will not pass the system's compliance gates.

**Snowflake** emphasizes unique, context-specific solutions, ensuring that each component is meticulously tailored to its precise requirements and operational environment.

**Mechanic** focuses on the robust, interlocking mechanisms that guarantee system integrity, predictable behavior, and verifiable execution. This principle underpins the reliability of AUTARCH.

**Bespoke** highlights the custom-crafted nature of the software, designed for specific needs rather than generic application. This ensures that every element serves a deliberate purpose within the sovereign architecture.

### 1.4 The Nine Articles of the Constitution

The foundational legal framework of AUTARCH is articulated through Nine Articles, each giving rise to a corresponding Canonicle that codifies specific rules, prohibited behaviors, and sovereign remedies. These articles establish the overarching legal and ethical boundaries within which AUTARCH operates:

*   **Article I: Sovereignty of Code**
*   **Article II: Zero-Trace Mandate**
*   **Article III: Nine Gates Protocol Enforcement**
*   **Article IV: Agent Governance**
*   **Article V: BSM-C Supremacy**
*   **Article VI: Sovereign Data Rights**
*   **Article VII: Zero-Cost Principle**
*   **Article VIII: Hardware Independence**
*   **Article IX: Immutable Chain of Trust**

These articles collectively define the legal and operational landscape of AUTARCH, ensuring that its technical implementation remains aligned with its core philosophical commitments to the developer.

---

## PART II — IMPLEMENTATION ARCHITECTURE

### 2.0 The AUTARCH Six-Crate Workspace

AUTARCH's implementation is structured around a tightly coordinated **Six-Crate Workspace**, with each crate serving a distinct and critical function within the sovereign development environment. This modular design ensures clear separation of concerns, enhances maintainability, and facilitates rigorous validation through the Nine Gates Protocol. The crates are designed to work in concert, forming a cohesive and secure ecosystem for sovereign development.

![AUTARCH Six-Crate Workspace](/home/ubuntu/autarch_six_crates.png)

### 2.1 Core Components of the Workspace

1.  **Origami-FE**: This crate provides the native user interface, built using `egui`, `eframe`, and `wgpu`. It is responsible for rendering the visual elements of the IDE, managing user interactions, and ensuring a responsive and intuitive experience. The front-end is designed to be lightweight and efficient, prioritizing local execution and minimal resource consumption.

2.  **Accordian-BE**: Serving as the local gRPC service bus, Accordian-BE handles inter-component communication and backend logic. It orchestrates data flow, manages API requests, and ensures secure and efficient operation of the various AUTARCH services. Its design emphasizes robust, secure, and performant communication channels.

3.  **Krypt.DB**: This crate is dedicated to secure data storage, implementing AES-256-GCM encrypted databases. All persistent user data, including code, configurations, and audit logs, are encrypted before storage, ensuring absolute data sovereignty and privacy. Krypt.DB is central to enforcing the Zero Cloud and Zero Trace principles.

4.  **Genesis**: The Genesis crate is responsible for build signing and hash chain management. It plays a pivotal role in establishing and maintaining the immutable chain of trust for all artifacts. Every build is signed, and its provenance is recorded, allowing for verifiable authenticity and integrity at any point in time.

5.  **Crucible**: This crate implements the Nine Gates validation protocol. Crucible rigorously checks every artifact against a comprehensive set of criteria, ensuring compliance with AUTARCH's philosophical and technical mandates. No artifact can proceed to deployment without passing all nine gates, enforcing a high standard of quality and sovereignty.

6.  **autarch-core**: As the heart of the system, autarch-core encompasses the BSM-C compiler and pipeline orchestration logic. It manages the entire development workflow, from code compilation to artifact generation, ensuring that all processes adhere to the BSM-C methodology and the principles of sovereign development.

### 2.2 The Nine Gates Validation Pipeline

![Nine Gates Validation Pipeline](/home/ubuntu/autarch_nine_gates_flow.png)

The **Nine Gates Validation Pipeline** is a critical enforcement mechanism within AUTARCH, ensuring that every artifact produced adheres to the highest standards of sovereignty, security, and quality. This sequential protocol is inviolable, with no exceptions or bypasses. Each gate represents a distinct validation stage, and failure at any gate immediately halts the build process.

*   **Gate 1: Type Safety**: Ensures all code is type-safe and free from common programming errors.
*   **Gate 2: Dependency Audit**: Verifies that all external dependencies are secure, open-source, and do not introduce any hidden costs or telemetry.
*   **Gate 3: License Compliance**: Checks that all licenses are compatible with the AUTARCH Sovereign License and do not impose restrictive terms on user output.
*   **Gate 4: BSM-C Compliance**: Validates that all source files contain valid BSM-C markers and adhere to the methodology.
*   **Gate 5: Security Scan**: Performs static and dynamic analysis to identify potential vulnerabilities and security flaws.
*   **Gate 6: Performance Metrics**: Assesses the performance characteristics of the artifact, ensuring it meets predefined benchmarks.
*   **Gate 7: Data Sovereignty**: Confirms that all data handling complies with the Zero Trace and Zero Cloud principles, with all persistent data encrypted.
*   **Gate 8: Hardware Agnostic**: Verifies that the artifact functions correctly across diverse hardware environments without proprietary dependencies.
*   **Gate 9: TERMINUS**: The final gate, ensuring that the artifact is fully compliant with all sovereign principles and ready for deployment, generating a `genesis.seal()`.

### 2.3 Integration and Interoperability

The crates within the AUTARCH workspace are designed for seamless integration, communicating primarily through the Accordian-BE gRPC service bus. This architecture promotes loose coupling and allows for independent development and testing of each component. The entire system is designed for offline operation, with network connections explicitly whitelisted by the developer, further reinforcing the Zero Trace mandate.

---

## PART III — OPERATIONS AND DEPLOYMENT

### 8.0 Operations Philosophy

The operations philosophy for AUTARCH is rooted in the principles of individual sovereignty and robust self-reliance. It is predicated on the understanding that a single developer, fully conversant with the system, can maintain optimal performance and security. This approach minimizes external dependencies and maximizes control.

*   **8.0.1 One Developer, Full System Knowledge**: The ideal operational model involves a single developer possessing comprehensive knowledge of the entire AUTARCH system. This centralized expertise streamlines troubleshooting, decision-making, and ensures a holistic understanding of the sovereign environment.
*   **8.0.2 Automation Reduces Single Points of Failure**: While emphasizing individual control, AUTARCH leverages automation to reduce human error and single points of failure in routine tasks. Automated processes ensure consistency and reliability, freeing the developer to focus on higher-level strategic concerns.
*   **8.0.3 Logs Are Evidence Not Noise**: Logging within AUTARCH is designed to provide clear, actionable evidence for auditing and troubleshooting, rather than generating excessive, uninterpretable noise. Logs are concise, encrypted, and directly relevant to system state and security.

### 8.1 Monitoring and Alerting

Effective monitoring and alerting are crucial for maintaining the integrity and performance of the sovereign IDE. AUTARCH provides robust mechanisms for internal system oversight, ensuring that any deviations from expected behavior are promptly identified.

*   **8.1.1 Sovereign Health Endpoint — `monitor.uptime.endpoint()`**: A dedicated endpoint provides real-time status of the AUTARCH system, allowing for quick verification of operational health without external dependencies.
*   **8.1.2 CPU Usage Monitoring — `monitor.resource.cpu()`**: Continuous monitoring of CPU utilization ensures that resource consumption remains within expected parameters, preventing performance bottlenecks and identifying potential issues.
*   **8.1.3 Log Level Configuration — `logging.config.levels()`**: Flexible configuration of logging levels allows the developer to control the verbosity of system logs, tailoring output to specific diagnostic needs while maintaining the Zero Trace principle.
*   **8.1.4 Alert Threshold Definitions — `alert.config.thresholds()`**: Customizable alert thresholds enable the developer to define critical operational boundaries. Exceeding these thresholds triggers immediate, local notifications, ensuring timely intervention.

### 8.2 Backup and Recovery

Data integrity and system continuity are paramount in a sovereign environment. AUTARCH implements a rigorous backup and recovery protocol to safeguard developer assets and ensure rapid restoration in the event of unforeseen circumstances.

*   **8.2.1 Daily Encrypted Backups to Koofr — `pillar.time.backup()`**: Automated daily backups of all critical data are performed to Koofr, an encrypted, user-controlled storage solution. This ensures data redundancy while adhering to the Zero Cloud principle through explicit user control.
*   **8.2.2 Backup Verification Protocol — `admin.daily.backups()`**: A daily verification protocol confirms the integrity and recoverability of backups, ensuring that stored data is not corrupted and can be successfully restored when needed.
*   **8.2.3 60-Second Genesis Chain Rollback — `pillar.time.rollback()`**: In the event of a critical system failure or data corruption, AUTARCH supports a rapid 60-second rollback to a previous verified state within the Genesis chain, minimizing downtime and data loss.
*   **8.2.4 Restore Testing Schedule**: Regular, scheduled testing of the restore process ensures that the recovery mechanisms are fully functional and that the developer is proficient in their execution.

### 8.3 Maintenance Covenant

Adherence to a strict maintenance covenant is essential for the long-term health and security of the AUTARCH IDE. This covenant outlines routine procedures designed to proactively identify and mitigate risks.

*   **8.3.1 Daily Health Check Protocol — `admin.daily.health()`**: A daily protocol for checking system health, including component status, resource utilization, and log integrity, ensures early detection of potential issues.
*   **8.3.2 Weekly Security Scan — `admin.weekly.security()`**: Comprehensive weekly security scans are performed to identify vulnerabilities, misconfigurations, and potential threats, maintaining the system's robust security posture.
*   **8.3.3 User Provisioning — `admin.user.create()`**: While primarily a single-developer system, secure user provisioning protocols are in place for controlled access in specific, audited scenarios.
*   **8.3.4 Dependency Update Review**: A structured process for reviewing and applying updates to all system dependencies ensures that AUTARCH benefits from the latest security patches and performance improvements while maintaining compliance with the Nine Gates Protocol.
*   **8.3.5 Performance Review Cycle**: Regular performance reviews assess system efficiency and identify areas for optimization, ensuring that AUTARCH continues to deliver a high-performance development experience.

### 8.4 Governance and Agents

Governance within AUTARCH is designed to uphold the principles of sovereignty and control, particularly concerning the operation of AI agents. Agents are powerful tools, but their actions must always be subject to explicit developer oversight.

*   **8.4.1 The Thirty Vanguard Architecture**: This architectural principle defines the framework for agent interaction, ensuring that all automated processes operate within predefined, auditable boundaries.
*   **8.4.2 ARBITER Review Role — `autarch.arbiter()`**: The `autarch.arbiter()` function serves as a critical human-in-the-loop mechanism, requiring explicit developer review and approval for any agent action that impacts signed artifacts or encrypted data.
*   **8.4.3 Agent Dispatch Protocol**: A strict protocol governs the dispatch and execution of agents, ensuring that their operations are transparent, auditable, and aligned with the developer's intent.
*   **8.4.4 Constitution Enforcement — Articles I-IX**: All agent actions are rigorously checked against the Nine Articles of the Constitution, ensuring compliance with the foundational legal and ethical framework of AUTARCH.

### 8.5 Troubleshooting and Recovery

Despite robust design, incidents can occur. AUTARCH provides clear protocols for troubleshooting and recovery, minimizing disruption and ensuring system resilience.

*   **8.5.1 Incident Triage Protocol — `incident.respond.triage()`**: A defined protocol for triaging incidents ensures that issues are rapidly assessed, categorized, and prioritized for effective resolution.
*   **8.5.2 Incident Resolution Steps — `incident.respond.resolve()`**: Step-by-step procedures guide the developer through the resolution of common incidents, facilitating efficient problem-solving and system restoration.
*   **8.5.3 Gate Failure Diagnosis**: Specific diagnostic tools and procedures are available to pinpoint the root cause of any Gate failure within the Nine Gates Validation Pipeline, enabling targeted corrective actions.
*   **8.5.4 Common Error Patterns and Fixes**: A comprehensive knowledge base of common error patterns and their corresponding fixes provides quick reference for developers, accelerating troubleshooting efforts.

### 8.6 Continuity and Succession

Ensuring the long-term continuity and succession of the sovereign development environment is a critical aspect of AUTARCH's design. This includes provisions for key management and the transfer of intellectual property.

*   **8.6.1 Key Export and Safe Storage Protocol — `continuity.shamir_share()`**: A secure protocol for exporting and storing cryptographic keys using Shamir's Secret Sharing ensures that critical credentials can be recovered even in the event of key loss, without compromising security.
*   **8.6.2 Physical Escrow of Credentials — `escrow.location.verify()`**: Provisions for the physical escrow of credentials in secure, offline locations provide an additional layer of protection and ensure access in extreme circumstances.
*   **8.6.3 IP Transfer Protocol — `ip.transfer.trigger()`**: A defined protocol for the secure and verifiable transfer of intellectual property ensures that developer assets can be seamlessly transitioned when necessary.
*   **8.6.4 Codebase Living Will — `succession.document()`**: The creation of a Codebase Living Will — `succession.document()` allows the developer to specify the disposition of their codebase and digital assets in the event of incapacitation or death, ensuring their sovereign legacy is preserved according to their wishes.
*   **8.6.5 Heir Access Protocol — `succession.reveal()`**: A secure protocol for authorized heirs to access and manage the developer’s digital assets, ensuring continuity and adherence to the codebase living will.

---

## PART IV — REFERENCE AND LAW CODEX

### PART IX — THE NINE CANONICLES

![The Nine Canonicles Codex](/home/ubuntu/autarch_canonicles_codex.png)

#### 9.0 Introduction to the Canonicles

The Canonicles represent the codified law of AUTARCH. Each Canonicle is directly derived from one of the Nine Articles of the Constitution, extending its foundational principles with specific enforceable rules, prohibited behaviors, and sovereign remedies. They serve as the immutable legal framework governing all operations within the AUTARCH ecosystem, ensuring adherence to the core tenets of sovereignty and digital independence.

#### 9.1 Canonicle I — The Law of Ownership
*Derived from Article I: Sovereignty of Code*

**The Law**  
All code produced within AUTARCH belongs exclusively and irrevocably to the developer who produced it. No platform, framework vendor, cloud provider, or service operator holds any claim over user output. Ownership is not a feature to be enabled; it is the default and only permitted state within the sovereign environment.

**Enforceable Rules**
*   No AUTARCH component may transmit user code to any external service without explicit signed user consent, which must be recorded in `krypt.audit()`.
*   No license agreement embedded in any dependency may claim rights over user output. Any such dependencies are strictly banned via `gate.3.deps()`.
*   All artifacts must carry the developer's genesis signature and no other party's identifier.
*   The `sovereignty.init()` function is the first function called in every session without exception, establishing the sovereign context.

**Prohibited Behaviors**
*   Uploading code to cloud-hosted AI services for completion or review.
*   Storing code in cloud-based version control without explicit user direction.
*   Allowing any build tool to phone home with telemetry about code structure or content.

**Sovereign Remedy**
Any violation of this law triggers `autarch.terminus()`, which immediately halts execution and generates a comprehensive violation report via `nine_gates.report()`.

#### 9.2 Canonicle II — The Law of Silence
*Derived from Article II: Zero-Trace Mandate*

**The Law**  
AUTARCH operates in silence. It does not announce its presence to external networks, nor does it log user behavior to remote systems. It actively avoids participation in any ecosystem designed to collect aggregate data from its users. The developer exists to the outside world only when they explicitly choose to.

**Enforceable Rules**
*   `zero_trace.network_block()` must be active at all times during normal operation.
*   All logging writes exclusively to `krypt.audit()` inside the encrypted local store.
*   Session data is RAM-resident and cleared on process exit without exception.
*   Network connections require explicit whitelist entry via `zero_trace.whitelist()` and an audit record.

**Prohibited Behaviors**
*   Automatic crash reporting to external endpoints.
*   Dependency update checks that transmit system fingerprints.
*   Font loading, asset loading, or analytics loading from external URLs.
*   Any use of localStorage, sessionStorage, or unencrypted IndexedDB.

**Sovereign Remedy**
Violation detected by `gate.9.terminus()` triggers `nine_gates.block()`. The violating code path is identified in the gate report and must be removed before `genesis.sign()` is permitted.

#### 9.3 Canonicle III — The Law of Gates
*Derived from Article III: Nine Gates Protocol Enforcement*

**The Law**  
No artifact leaves the pipeline unsigned. No artifact is signed without passing all nine gates. This sequence is inviolable. There are no exceptions, no bypasses, and no emergency overrides. The gates exist precisely because emergencies are when standards are most likely to be compromised.

**Enforceable Rules**
*   `nine_gates.all()` must return true before `genesis.sign()` executes.
*   Gate failures are never silenced or suppressed by configuration.
*   Each gate runs in sequence, with failure immediately halting subsequent gates.
*   `nine_gates.report()` is generated for every build, regardless of outcome.
*   `nine_gates.block()` fires on any single gate failure and cannot be disabled.

**Prohibited Behaviors**
*   Commenting out gate checks to accelerate delivery.
*   Marking gate failures as warnings rather than errors.
*   Deploying artifacts that have not been through `genesis.sign()`.
*   Storing unsigned artifacts in the same location as signed artifacts.

**Sovereign Remedy**
Unsigned artifacts found in production trigger `genesis.revoke()` on that artifact and immediate `incident.respond.triage()`.

#### 9.4 Canonicle IV — The Law of Agents
*Derived from Article IV: Agent Governance*

**The Law**  
The Thirty Vanguard agents operate under the ARBITER's authority. No agent acts autonomously on production systems. Every agent action that touches signed artifacts or encrypted data requires a human confirmation step recorded in `krypt.audit()`. Agents are tools of amplification, not replacement.

**Enforceable Rules**
*   `autarch.arbiter()` presents every proposed change before execution.
*   Agent output passes through the full L0 to L4 pipeline before deployment.
*   All generated code passes `gate.9.terminus()` before being written to disk.
*   Agents have no access to genesis private keys under any condition.

**Prohibited Behaviors**
*   Fully autonomous deployment without human review step.
*   Agents accessing `krypt.seal()` directly without going through the pipeline.
*   Agents modifying the genesis chain without `autarch.arbiter()` confirmation.

**Sovereign Remedy**
Unauthorized agent action is detected by `krypt.audit()` comparison and triggers `incident.respond.triage()` with full chain review.

#### 9.5 Canonicle V — The Law of Method
*Derived from Article V: BSM-C Supremacy*

**The Law**  
BSM-C is not a suggestion; it is the single permitted methodology for describing, structuring, and producing sovereign software within AUTARCH. Code produced without BSM-C markers is not sovereign code. It may compile, but it will not pass `gate.4.compliance()` and it will not receive `genesis.sign()`.

**Enforceable Rules**
*   All source files must contain valid BSM-C markers before passing `pipeline.l1.validate()`.
*   The three principles—Snowflake, Mechanic, Bespoke—must all be demonstrably present in every module.
*   `solo.document()` must produce a readable summary from BSM-C markers on each gate pass.
*   BSM-C registry version must match the deployed autarch-core version.

**Prohibited Behaviors**
*   Writing Rust without corresponding BSM-C intent specification at L0.
*   Skipping `bespoke.measure()` to begin `bespoke.craft()`.
*   Producing code that satisfies compilation but lacks sovereign markers.

**Sovereign Remedy**
Code without markers fails `pipeline.l1.validate()` and returns to L0 for intent re-specification.

#### 9.6 Canonicle VI — The Law of Data
*Derived from Article VI: Sovereign Data Rights*

**The Law**  
All data produced by, stored in, or processed through AUTARCH belongs to the developer without qualification. This includes prompts, completions, code, configuration, audit logs, and encryption keys. No component of AUTARCH claims any interest in user data. Any dependency that attempts to claim such interest is banned.

**Enforceable Rules**
*   `krypt.seal()` must be called on every persistent write without exception.
*   `krypt.purge()` must be accessible to the user at any time for any data.
*   Audit logs record events without storing content beyond necessary identifiers.
*   User data is never used to train models, improve services, or generate analytics.

**Prohibited Behaviors**
*   Storing plaintext data in any location, including temporary files.
*   Transmitting user data to external services labeled as analytics or improvement.
*   Retaining data beyond the user's explicit retention preference.

**Sovereign Remedy**
Plaintext writes detected by `gate.8.schema()` trigger `nine_gates.block()` and require `krypt.seal()` integration before proceeding.

#### 9.7 Canonicle VII — The Law of Cost
*Derived from Article VII: Zero-Cost Principle*

**The Law**  
The developer pays once. They own forever. Any architectural decision that introduces recurring cost is a violation of this law, regardless of the magnitude of the cost. A system that depends on a one-dollar monthly service is as violating as one that depends on a thousand-dollar monthly service. The principle is absolute.

**Enforceable Rules**
*   `pillar.econ.zero()` must be satisfied by every module before it enters the codebase.
*   No API key from a subscription service may be required for core functionality.
*   `sovereignty.validate()` must confirm full operation without any external service credentials.
*   The system must compile, run, and produce signed artifacts with zero external dependencies.

**Prohibited Behaviors**
*   Designing features that only function with an active cloud subscription.
*   Embedding API keys or endpoint URLs pointing to paid services in default configuration.
*   Accepting pull requests that add subscription-gated functionality.

**Sovereign Remedy**
Dependencies requiring payment are caught at `gate.3.deps()` or `gate.9.terminus()` and removed. Sovereign alternatives are identified via `error.rust.resolve()`.

#### 9.8 Canonicle VIII — The Law of Hardware
*Derived from Article VIII: Hardware Independence*

**The Law**  
AUTARCH runs on hardware the developer owns and controls. It does not require proprietary hardware to function, nor does it phone home to hardware manufacturers. It does not degrade on non-certified machines. Hardware is a substrate, not a master. The system is designed to be hardware-agnostic, running on any commodity hardware that meets minimal specifications.

**Enforceable Rules**
*   `venice.hardware.verify()` must confirm compatibility with standard hardware architectures.
*   No component may require specialized hardware drivers not available through open-source channels.
*   `arch.multi.support()` must ensure cross-platform compatibility (e.g., x86, ARM).
*   The system must function identically on virtualized and bare-metal environments.

**Prohibited Behaviors**
*   Developing features that only work on specific vendor hardware.
*   Requiring proprietary firmware or closed-source drivers.
*   Implementing hardware-based DRM or anti-tampering mechanisms.

**Sovereign Remedy**
Hardware-specific dependencies are caught at `gate.3.deps()` and removed. Hardware-agnostic alternatives are identified via `error.rust.resolve()`.

#### 9.9 Canonicle IX — The Law of Continuity
*Derived from Article IX: Immutable Chain of Trust*

**The Law**  
Every artifact, every commit, every document, and every state change within AUTARCH is immutably recorded in a hash-chained ledger. This chain of trust is the ultimate arbiter of truth and provenance. There are no mutable records, no hidden changes, and no unverified states. The chain is the law.

**Enforceable Rules**
*   `genesis.chain()` must be cryptographically verifiable from the initial block.
*   Every write operation must be signed with the developer's genesis key.
*   `genesis.seal()` must be applied to all final artifacts before distribution.
*   `genesis.revoke()` is the only mechanism for invalidating a compromised artifact.

**Prohibited Behaviors**
*   Modifying historical records in the chain without invalidating subsequent blocks.
*   Distributing unsigned artifacts or documents.
*   Bypassing the genesis chain for any state change.

**Sovereign Remedy**
Any detected chain tampering triggers `genesis.revoke()` for the affected branch and `incident.respond.triage()` for full forensic analysis.

---

## INDEX

**A**
*   `accordian.health()` — A.9, 2.2.7
*   `accordian.init()` — A.9, 2.2.1, 5.1.1
*   `accordian.mtls()` — A.9, 2.2.5, 6.4.4
*   `accordian.proto()` — A.9, 2.2.3, 4.7.1
*   `accordian.route()` — A.9, 2.2.6
*   `accordian.sbp()` — A.9, 2.2.2, 3.1.3
*   `accordian.shutdown()` — A.9, 2.2.8, 7.3.3
*   `accordian.stream()` — A.9, 2.2.4
*   `admin.daily.backups()` — A.29, 8.2.2
*   `admin.daily.health()` — A.29, 8.3.1
*   `admin.weekly.security()` — A.29, 8.3.3
*   `admin.user.create()` — A.29, 8.3.3
*   `alert.config.thresholds()` — A.26, 8.1.4
*   `arch.multi.support()` — A.23, Canonicle VIII
*   Articles I-IX — 1.3, Canonicles I-IX
*   `audit.capture.access()` — A.26, 6.4
*   `audit.capture.create()` — A.26, 4.4.2
*   `audit.capture.delete()` — A.26, 4.4.2
*   `audit.capture.update()` — A.26, 4.4.2
*   `auth.hardware.verify()` — A.27, 3.4.2
*   `auth.jwt.sign()` — A.27, 6.4.1
*   `auth.jwt.verify()` — A.27, 6.4.2
*   `auth.password.hash()` — A.27, 6.2.2
*   `auth.rbac.check()` — A.27, 6.4.4
*   `autarch.arbiter()` — A.7, 2.4.3, Canonicle IV
*   `autarch.build()` — A.7, 2.4.4, 5.2
*   `autarch.init()` — A.7, 2.4.1, 5.1.1
*   `autarch.nine_gates()` — A.7, 4.0
*   `autarch.terminus()` — A.7, 2.4.2, Canonicle II
*   `autarch.validate()` — A.7, 2.4.2

**B**
*   backup (encrypted) — 6.2, 7.1.2, 8.2, A.10
*   `bespoke.craft()` — A.6, 1.1.4
*   `bespoke.fit()` — A.6, 1.1.4
*   `bespoke.measure()` — A.6, 1.1.4, Canonicle V
*   blacklist (forbidden technologies) — 3.2
*   BSM-C Methodology — 1.1, Canonicle V
*   BSM-C Registry — Appendix A
*   `build.airgap.verify()` — A.19, 3.5.1
*   `build.reproducible.check()` — A.19, 3.5.3

**C**
*   Canonicles I-IX — Part IX
*   cargo-audit — 4.2, Gate 2
*   cargo-deny — 4.3, Gate 3
*   compatibility matrix — A.23, 7.4.4
*   `compat.check()` — A.23, 7.4.4
*   `continuity.shamir_share()` — A.20, 8.6.1
*   cover page — FM-0
*   coverage thresholds — 5.4.4
*   `crypto.post_quantum.migrate()` — A.25, 3.4.5

**D**
*   data ownership — Canonicle VI, Article VI, 1.3.6
*   `dep.frozen.lock()` — A.19, 3.3.3
*   `doc.commit.sign()` — A.22, FM-2
*   `doc.generate.bsm()` — A.22, Part IX
*   `doc.link.verify()` — A.22
*   `doc.validate.chain()` — A.22, FM-7

**E**
*   Economic model — 1.5, Appendix E, Canonicle VII
*   ed25519 — 3.1.5, 6.4.1, Canonicle IX
*   `edu.sovereign.tutor()` — A.24, 2.7.6, 5.5.5
*   egui — 2.1, 3.1.2, Canonicle II
*   `entropy.hardware.seed()` — A.25, 3.4.4
*   `error.rust.resolve()` — A.24, 5.5.3
*   `escrow.location.verify()` — A.20, 8.6.2

**F**
*   Five Pillars — 1.4, A.17
*   forbidden technologies — 3.2, Canonicle II, Canonicle VII
*   FM (Front Material) — FM-1 through FM-7

**G**
*   `gate.1.type_safety()` through `gate.9.terminus()` — Part IV, A.14, Appendix B
*   `genesis.audit()` — A.13, 4.4
*   `genesis.chain()` — A.13, Canonicle IX
*   `genesis.init()` — A.13, 5.1.2
*   `genesis.report()` — A.13, 7.2
*   `genesis.revoke()` — A.13, Canonicle IX
*   `genesis.seal()` — A.13, FM-7, Canonicle IX
*   `genesis.sign()` — A.13, Canonicle IX
*   `genesis.verify()` — A.13, 7.2.3
*   `genie.context.inject()` — A.30
*   `genie.pipeline.generate()` — A.30
*   `genie.template.define()` — A.30
*   Glossary — Appendix D

**H**
*   hardware attestation — 3.4, Canonicle VIII
*   hardware independence — Canonicle VIII, Article VIII

**I**
*   `incident.respond.resolve()` — A.29, 8.5.2
*   `incident.respond.triage()` — A.29, 8.5.1
*   `ip.transfer.trigger()` — A.20, 1.6.5, 8.6.3

**K**
*   `krypt.audit()` — A.10, 4.4, 6.3.4
*   `krypt.backup()` — A.10, 8.2.1
*   `krypt.hardware_key()` — A.10, A.25, 3.4.1
*   `krypt.init()` — A.10, 5.1.3
*   `krypt.migrate()` — A.10
*   `krypt.open()` — A.10, Canonicle VI
*   `krypt.purge()` — A.10, 6.3.2, Canonicle VI
*   `krypt.ring()` — A.10, 3.1.4
*   `krypt.seal()` — A.10, Canonicle VI

**L**
*   L0→L4 Pipeline — 5.2, A.15
*   `legacy.js.convert()` — A.24, Appendix C
*   `legal.backdoor.forbid()` — A.18, 1.6.3
*   `legal.ip.transfer()` — A.18, 1.6.5
*   `legal.liability.limit()` — A.18, 1.6.2
*   `legal.waiver.accept()` — A.18, 1.6.1
*   lifetime licensing — 1.5, Appendix E, Canonicle VII
*   `local.offline()` — A.2, 3.0.2, 6.0
*   `local.persist()` — A.2, 2.3
*   `local.sync()` — A.2, 7.1.2

**M**
*   `mechanic.calibrate()` — A.5, 1.1.3
*   `mechanic.interlock()` — A.5, 1.1.3
*   `mechanic.torque()` — A.5, 4.5.5
*   `memory.embed.text()` — A.30
*   `memory.search.cosine()` — A.30
*   `memory.store.upsert()` — A.30
*   `mesh.discover()` — A.21, 7.5.2
*   `mesh.sync()` — A.21, 7.5.1
*   migration guide — Appendix C
*   `monitor.resource.cpu()` — A.26, 8.1.2
*   `monitor.uptime.endpoint()` — A.26, 8.1.1

**N**
*   Nine Articles — 1.3
*   Nine Canonicles — Part IX
*   `nine_gates.all()` — A.14, Canonicle III
*   `nine_gates.block()` — A.14, Canonicle III
*   `nine_gates.report()` — A.14, Canonicle III
*   Nine Gates Protocol — Part IV, Appendix B

**O**
*   `offline.collab()` — A.21, 7.5.5
*   `origami.fonts()` — A.8, 2.1.8
*   `origami.init()` — A.8, 2.1.1
*   `origami.lsp()` — A.8, 2.1.10
*   `origami.panel()` — A.8, 2.1.6
*   `origami.render()` — A.8, 2.1.3
*   `origami.state()` — A.8, 2.1.7
*   `origami.syntax()` — A.8, 2.1.9
*   `origami.theme()` — A.8, 2.1.4
*   `origami.widget()` — A.8, 2.1.5
*   `origami.window()` — A.8, 2.1.2
*   `os.min.support()` — A.23, 3.4.5
*   `owasp.auth.lockout()` — A.27, 6.4.6
*   `owasp.injection.sql()` — A.27, 6.4.6

**P**
*   `perf.target.api()` — A.14, 4.5.3
*   `perf.target.ttfb()` — A.14, 4.5.2
*   `pillar.ai.cognition()` — A.17, 1.4.1, 2.7.4
*   `pillar.ai.evolution()` — A.17, 1.4.1
*   `pillar.ai.memory()` — A.17, 1.4.1
*   `pillar.create.game()` — A.17, 1.4.5
*   `pillar.create.genie()` — A.17, 1.4.5
*   `pillar.create.make()` — A.17, 1.4.5
*   `pillar.econ.own()` — A.17, 1.4.3
*   `pillar.econ.roi()` — A.17, 1.4.3
*   `pillar.econ.zero()` — A.17, 1.4.3, Canonicle VII
*   `pillar.highway.interchanges()` — A.17, 1.4.2
*   `pillar.highway.lanes()` — A.17, 1.4.2
*   `pillar.highway.toll()` — A.17, 1.4.2
*   `pillar.time.backup()` — A.17, 1.4.4
*   `pillar.time.future()` — A.17, 1.4.4
*   `pillar.time.rollback()` — A.17, 1.4.4
*   pipeline codes — A.15, 5.2

**R**
*   `ramg.asan()` — A.12, 4.6.4
*   `ramg.borrow()` — A.12, 4.6
*   `ramg.init()` — A.12, 2.4.9
*   `ramg.leak_check()` — A.12, 4.6.5
*   `ramg.lifetime()` — A.12, 4.6
*   `ramg.miri()` — A.12, 4.6.3
*   `ramg.unsafe_audit()` — A.12, 4.6.2
*   roadmap — Appendix J

**S**
*   `sdbp.auction()` — A.28, 1.5.3
*   `security.input.sanitize()` — A.27, 6.4
*   `security.rate.limit()` — A.27, 6.4
*   Six-Crate Workspace — 2.0.1
*   `snowflake.crystallize()` — A.4, 1.1.2
*   `snowflake.fractal()` — A.4, 1.1.2
*   `snowflake.generate()` — A.4, 1.1.2
*   `solo.automate()` — A.3, 1.2.3
*   `solo.document()` — A.3, 1.2.4, Canonicle V
*   `solo.maintain()` — A.3, 1.2.1
*   `solo.scale()` — A.3, 1.2.2
*   Solo-Coder Covenant — 1.2, Canonicle V
*   `sovereignty.encrypt()` — A.1, 6.2.1
*   `sovereignty.init()` — A.1, FM-1, Canonicle I
*   `sovereignty.validate()` — A.1, Canonicle I
*   `state.merge.crdt()` — A.21, 7.5.3
*   `succession.document()` — A.20, 8.6.4
*   `succession.reveal()` — A.20, 8.6.2
*   `supply_chain.audit()` — A.19, 3.3.4
*   `support.local.ticket()` — A.24, 2.7.6

**T**
*   TERMINUS — Gate 9, 2.4.2, Canonicle II
*   Thirty Vanguard — 2.6.4, 8.4.1
*   `toolchain.checksum.verify()` — A.19, 3.5.2
*   tonic — 2.2, 3.1.3

**V**
*   `vanguard.relay()` — A.21, 7.5.4
*   `venice.context()` — A.11, 4.5
*   `venice.embed()` — A.11, A.30
*   `venice.gguf()` — A.11, Canonicle VIII
*   `venice.hardware.verify()` — A.11, A.23, 4.5.4
*   `venice.infer()` — A.11, Canonicle II
*   `venice.init()` — A.11, 2.7.4
*   `venice.model()` — A.11, Canonicle VIII
*   `venice.sovereign()` — A.11, Canonicle II
*   `version.eol.date()` — A.23, 7.4.4

**W**
*   whitelist — `zero_trace.whitelist()`, 3.1, 6.1.5
*   wgpu — 2.1.2, 3.1.2

**Z**
*   zero_trace codes — A.16, Part VI
*   Zero-Trace Protocol — Part VI
*   ZAP Hosting — 7.1.1, 3.1.7

---

## DOCUMENT BACK SEAL

```
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
DOCUMENT BACK SEAL

Authorized:     R.K. Girdhari, Sovereign Architect
Version:        6.1.3 FINAL
Build ID:       AUTARCH-OS-v6.1.3-MASTER
Chain Status:   INTACT

Verify:         genesis verify --document AUTARCH-v6.1.3
Expected Hash:  SHA3-256 e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855

sovereignty.init()
  → nine_gates.all()
    → genesis.seal()
      → DOCUMENT SEALED ✅

"The architecture is law.
 The code is sovereign.
 The future is now."

             ⚖️  HAMMURABI CODING COMPANY  ⚖️
         hcc@hammurabicodingcompany.com
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
```
