# Stage 2 — Steam Deck, Phone and Camera Environment

## 1. Purpose

Expand the existing phone-based working environment into an integrated computing and production environment built around the Steam Deck, the existing smartphone, the GoPro MISSION 1 PRO ILS and a dedicated hardware teleprompter.

The objective is to establish the computing infrastructure required for more advanced development, research, documentation, production, automation and AI-assisted workflows.

Stage 2 builds upon Stage 1. The GoPro MISSION 1 PRO ILS replaces the phone as the primary camera. The smartphone remains an integrated mobile device for communication, field research, secondary angles, behind-the-scenes capture and backup recording.

The Steam Deck OLED 1TB is the primary computing machine. Any need for a separate computer will be evaluated only after practical use reveals a limitation. Stage 2 also introduces the Elgato Prompter as the primary dedicated hardware teleprompter, paired with the GoPro for scripted direct-to-camera production.

## 2. Starting Environment

Stage 2 consists of:

- The existing smartphone from Stage 1, retained as an integrated mobile and secondary capture device.
- A Steam Deck OLED 1TB as the primary computing machine.
- GoPro MISSION 1 PRO ILS as the primary dedicated camera, with an initial compatible lens configuration.
- Elgato Prompter as the primary dedicated hardware teleprompter.
- Elgato Green Screen XL as the portable, freestanding green-screen backdrop.
- Internet connectivity.
- The existing Action Plan repository.
- The software and development environment established during this stage.

The Steam Deck is the central computing environment for this stage.

## 3. Computing Hardware

### Steam Deck

The primary computing device for Stage 2 is the Steam Deck OLED 1TB. Its equipment configuration and protective accessories are documented in:

`../NETRUNNING-GEAR/COMPUTING-HARDWARE/steam-deck.md`

The Steam Deck OLED 1TB is the primary computing machine. Its capabilities will be evaluated through actual development, research, documentation and production workflows before considering additional computing hardware.


### Input Devices

The planned input devices are documented in the relevant equipment records:

- ZSA Voyager ergonomic keyboard.
- Wacom Intuos Small drawing tablet.

These peripherals expand the workstation but are not prerequisites for beginning Stage 2.

### Power



External power equipment should be introduced according to actual mobility and runtime requirements.

## 4. Operating System and System Environment

Linux is the operating-system requirement.

The intended system direction is ShapelessOS, developed around the user's modular Linux architecture and the relevant Guix, OSTree and LFS components.

The Steam Deck environment should support:

- Reproducible and documented system configuration.
- Modular software management.
- Clearly separated system components.
- Development environments that can be maintained independently.
- Version-controlled configuration.
- Recovery and restoration procedures.
- A consistent command-line environment.

The exact installation, boot architecture, filesystem arrangement and system deployment procedure must be established and validated during implementation.

Do not assume that the complete operating system is ready merely because the Steam Deck is available.

## 5. Development Environment

The Steam Deck becomes the primary environment for software development and technical work.

The intended working environment includes:

### Command-Line Environment

- Shell and command-line utilities.
- Nushell.
- Starship.
- Zellij.
- Git.
- SSH and remote development tools where required.

### Editor and Documentation

- Emacs.
- Org mode for personal knowledge and configuration workflows.
- Org Babel for executable and documented configuration.
- Denote and Denote Explorer for knowledge organization.
- Markdown for Action Plan repository documents.

The Action Plan continues to use its existing Markdown structure. The use of Org mode in the personal Emacs environment does not change the repository's document format.

### Keyboard and Input Configuration

- Kanata for keyboard-layer configuration.
- Dvorak layout.
- Home-row modes.
- ZSA Voyager when acquired.

The workstation should remain usable through keyboard-driven workflows without requiring a mouse for ordinary development operations.

## 6. Repository and Filesystem Integration

The Steam Deck becomes the primary environment for working directly with the Action Plan repository and other project files.

Establish:

- Local repository access.
- Git-based version control.
- Structured project directories.
- Reliable synchronization with remote repositories.
- Documentation editing.
- Source-code development.
- Backup and recovery procedures.

The filesystem remains the authoritative location for established project knowledge.

Important decisions, research and finalized work must be preserved in their appropriate files.

AI conversations must not become the only location where project information exists.

## 7. AI and Agent Integration

Stage 2 introduces a more capable environment for AI-assisted technical work. AI must be integrated with the working environment, repositories, research processes and production workflows rather than remain limited to a mobile chat interface.

Capabilities include:

- CLI-based AI workflows.
- AI-assisted repository investigation and file-aware development.
- Code generation, review, testing and documentation.
- Research collection, source comparison and evidence checking.
- Structured content development and platform-specific adaptation.
- Multi-step workflow execution and agent coordination.
- Local AI and machine-learning experimentation.
- Integration with development tools and external services.

### Workflow and Publishing Automation

Use this division of responsibility:

- **Orch8:** Durable workflow orchestration. Coordinates multi-step processes, schedules and triggers work, tracks execution state and handles retries and failed executions.
- **OpenPost:** Social publishing management. Manages connected social accounts, publication drafts, scheduling, delivery status and supported platform publishing operations.
- **AI agents:** Research, summarization, drafting, adaptation, metadata preparation and review support.
- **Human operator:** Editorial decisions, factual verification, approval and publication control.

Orch8 is the workflow engine, not the social publishing interface. OpenPost is the publishing system, not the general-purpose workflow orchestrator.

Orch8's workflow engine is written in Rust and uses JSON-defined workflows. Its CLI is a separate Go-based tool. It supports self-hosted operation with SQLite or PostgreSQL, durable execution, retries and triggers. Verify the installed release's CLI and API capabilities against its documentation before implementation.

OpenPost is self-hostable and provides API and MCP integration. MCP permissions must be restricted according to the operations required. Start with read-only access and grant write access only where necessary.

AI tools must not silently overwrite established project files, bypass editorial approval or make unapproved system changes.

## 8. Phone and Steam Deck Integration

The smartphone remains an independent and useful component of the environment.

### Phone Responsibilities

- Mobile communication.
- Field research and reference access.
- Secondary camera angles and backup video capture.
- Behind-the-scenes and spontaneous mobile recording.
- Capturing audio where appropriate.
- Field observations and notes.
- Internet connectivity and tethering when needed.
- Access to services while away from the Steam Deck.

### Steam Deck Responsibilities

- Main development environment.
- Repository and filesystem management.
- Advanced research and analysis.
- Documentation and configuration.
- Software development.
- AI-agent workflows.
- Media-file organization and editing.
- More advanced production tasks.

### Shared Workflows

Establish reliable ways to move information and files between devices.

These may include:

- Local network transfers.
- USB transfers.
- Secure remote access.
- Cloud services when appropriate.
- Repository synchronization.
- Direct capture followed by Steam Deck-based processing.

Choose methods according to security, reliability and practical requirements.

The phone must remain useful independently when the Steam Deck is unavailable.

## 9. Research and Knowledge Development

The expanded workstation should support more advanced research and knowledge-management workflows.

Activities include:

- Maintaining organized research documents.
- Managing references and source material.
- Connecting related subjects.
- Developing structured knowledge maps.
- Preserving research history.
- Automating repetitive research tasks where appropriate.
- Developing the netrunning research environment.

Research systems should remain modular and understandable.

Do not introduce automation before the underlying process and information structure are sufficiently established.

## 10. Content Production

Stage 2 expands production capabilities while preserving the independent production systems defined by SUBNET.

The Steam Deck can support:

- More advanced video editing.
- Audio editing and processing.
- Image and graphic development.
- Script and document preparation.
- Research-intensive publications.
- Media organization and preservation.
- Production automation.

The GoPro MISSION 1 PRO ILS becomes the primary camera in Stage 2. The Elgato Prompter is introduced in the same stage so scripted recordings can use a dedicated camera and teleprompter together. The phone remains available for secondary angles, spontaneous field capture and backup recording.

### Video Production

Follow the existing video architecture and workflow:

- `../1.BRAND/8.VIDEO/video-production-system.md`
- `../1.BRAND/8.VIDEO/video-production-workflow.md`

The Steam Deck expands editing and post-production capabilities without changing the independence of video as a medium.

Continue producing and publishing throughout the transition to the Stage 2 camera setup.

### Camera and Teleprompter Hardware

**Primary camera — GoPro MISSION 1 PRO ILS**

- Introduce the interchangeable-lens camera in Stage 2 rather than postponing the primary camera until Stage 3.
- Use it as the primary recording device for planned direct-to-camera and other controlled productions.
- Select and validate an initial compatible lens configuration.
- Confirm the actual mount, lens compatibility, recording formats, power requirements, thermal behavior, media requirements and supported camera-control options against the final production configuration.
- Keep `../NETRUNNING-GEAR/VIDEOGRAPHY/CAMERA-BODIES/interchangeable-lens-action-camera.md` as the authoritative equipment specification.

**Primary teleprompter — Elgato Prompter**

- Introduce the Elgato Prompter hardware in Stage 2 as the primary dedicated teleprompter.
- Integrate it with the GoPro camera setup for scripted direct-to-camera recording.
- Establish script preparation, display, scrolling and operator-control workflows.
- Validate physical mounting, camera alignment, viewing distance, readability, reflections and practical eye-line before relying on the setup.
- Confirm the required camera, lens, adapter, mounting and teleprompter configuration before final assembly.
- Keep scripts and production notes in the existing content-development workflow.

Begin with the existing phone while the dedicated setup is being acquired and integrated.

## 11. Social Publishing and Workflow Automation

Stage 2 establishes the initial self-hosted automation and publishing infrastructure for SUBNET. It must support multiple specialized SUBNET accounts and social platforms without making automation a prerequisite for beginning to publish.

### 11.1 System Components

**Orch8 — Workflow orchestration**

- Self-hosted Rust workflow engine.
- JSON-defined workflows.
- Durable execution state and recovery after interruption.
- Retries and failure handling.
- Scheduled and event-triggered execution.
- REST API and external worker interfaces.
- SQLite for initial local development; PostgreSQL for persistent or multi-node deployments.

**OpenPost — Social publishing**

- Self-hosted social media management and publishing.
- Separate connected accounts according to SUBNET's account structure.
- Draft creation and review.
- Platform-specific post preparation.
- Scheduling and publication.
- Delivery status and available analytics.
- API integration with Orch8.
- MCP integration for AI assistants, restricted by explicit permissions.

Platform capabilities differ. Validate the actual publishing formats, account requirements, API permissions, media constraints and available analytics for every intended platform.

### 11.2 Responsibility Boundaries

- **Orch8:** Coordinates workflows and records execution.
- **OpenPost:** Manages social accounts and performs supported publishing operations.
- **AI services and agents:** Research, analysis, drafting, rewriting, classification and preparation.
- **Source and media storage:** Preserves source references, original assets, working files and approved publication assets.
- **Git:** Preserves workflow definitions, scripts, deployment templates and documentation. Never commit credentials or access tokens.
- **Human operator:** Retains editorial authority and publication approval.

Do not add n8n or another general workflow engine alongside Orch8 unless a demonstrated requirement cannot be handled by the selected architecture.

### 11.3 End-to-End Publication Workflow

1. **Source intake:** Collect material from approved feeds, websites, APIs, research notes and submitted ideas.
2. **Capture and provenance:** Preserve source URLs, publication dates, retrieval times, publishers and relevant captured material.
3. **Triage:** Classify by subject, SUBNET publication, account, urgency, relevance and intended format.
4. **Research and verification:** Retrieve primary sources, compare claims, identify uncertainty and distinguish facts from interpretation.
5. **Editorial decision:** Determine suitability and intended editorial angle.
6. **Canonical content:** Prepare the underlying article, script, summary or other source content.
7. **Platform adaptation:** Produce separate versions for each selected platform and account.
8. **Media preparation:** Process approved images, video, audio, captions, thumbnails and other assets.
9. **Human review:** Present the draft, sources, destinations, media and proposed publication time.
10. **Approval gate:** Do not schedule or publish until human approval has been recorded. AI cannot approve its own content.
11. **Scheduling and publication:** Send approved content to OpenPost through its documented API or integration.
12. **Delivery verification:** Check publication status and verify the live post where supported.
13. **Record and preserve:** Store final content, platform variants, sources, media references, approval record, destination, publication ID, timestamps and delivery result.
14. **Post-publication review:** Collect available performance information.

### 11.4 Reusable Workflow Types

Develop workflows for:

- News and current-affairs intake.
- Research and source verification.
- Editorial triage and assignment.
- Article, script and short-form content preparation.
- Platform-specific adaptation.
- Media preparation and asset checks.
- Human review and approval.
- Scheduled multi-account publication.
- Publication failure detection and retry.
- Delivery logging and archive updates.
- Post-publication analytics collection where supported.

Start with one narrow workflow and one test account. Expand only after the complete process has been validated.

### 11.5 AI and Human Approval Rules

- AI may research, summarize, classify, draft, adapt and prepare content.
- AI must preserve source references and identify uncertainty.
- AI must not invent citations, factual claims, publication results or approval records.
- Draft creation and publication are separate permissions.
- Use read-only OpenPost MCP access wherever possible.
- Grant write access only to the specific agent or workflow that needs it.
- Require explicit human approval before scheduling or publishing during initial implementation.
- Record who or what initiated a workflow and which approval authorized publication.
- Retries must not create duplicate posts. Use idempotency controls and inspect existing publication state before repeating an external side effect.

More autonomous operation may be introduced only after workflows, failure modes and authorization rules have been validated.

### 11.6 Deployment and Operations

- Run and test both tools locally on the Stage 2 environment first.
- Keep workflow definitions, scripts and deployment templates under version control.
- Store secrets outside Git.
- Back up workflow state, OpenPost database data, media files, configuration and encryption/signing secrets.
- Test restoration.
- Pin tested application versions.
- Monitor service health, workflow failures, publishing failures, storage and backups.
- Document installation, upgrades, rollback, recovery and account reconnection.

The Steam Deck is a portable workstation, not automatically an always-on production server. Local development and testing can run there. If scheduled publication must continue while it is powered off or disconnected, deploy the services to an independently available host.

OpenPost OAuth callbacks and some platform media-fetch operations require publicly reachable HTTPS addresses and media URLs. Establish this only when moving beyond local testing. Do not expose unauthenticated development services publicly.

### 11.7 Licensing and Platform Constraints

Review current licenses and deployment terms before adopting or redistributing either project:

- Orch8: Business Source License 1.1, subject to its stated future conversion terms.
- OpenPost: AGPL-3.0-only.

Each social platform has its own API access, app approval, account-type, rate-limit, media and publishing restrictions. Document and validate these before depending on a publishing integration.

### 11.8 Implementation Sequence

1. Read current Orch8 and OpenPost installation, API, security and upgrade documentation.
2. Confirm license implications and deployment model.
3. Install Orch8 locally and run a minimal durable workflow.
4. Install OpenPost locally and configure one test workspace.
5. Connect one test social account and complete a manual test publication.
6. Connect Orch8 to OpenPost through a documented API integration or external worker.
7. Implement source intake and research capture.
8. Implement draft preparation and platform adaptation.
9. Add human review and approval.
10. Add scheduling, publication and delivery verification.
11. Test failures, retries, duplicate prevention, restart recovery and backup restoration.
12. Expand to additional SUBNET accounts and platforms.
13. Decide whether an always-on host is required.
14. Document the operational system and remaining limitations.

Do not build the entire automation network before publishing. Establish a minimal working pipeline, use it for real content and expand it from demonstrated needs.

## 12. Data Management and Preservation

The expanded environment requires more deliberate file management.

Establish:

- A consistent project-file organization.
- Source-media organization.
- Backup procedures.
- Version control.
- Recovery procedures.
- Separation between original files and working copies.
- Preservation of approved publications and their source material.

Follow the shared production standards for asset management, delivery and preservation.

Do not treat synchronization as a replacement for backup.

## 13. Security and System Administration

The Steam Deck introduces a broader computing environment and therefore additional security responsibilities.

Establish:

- System update procedures.
- Access control.
- Authentication and credential management.
- Disk and data protection where appropriate.
- Backup and recovery.
- Network security.
- Isolation for virtual machines and laboratory environments.
- Safe handling of development tools and external code.
- Documented system configuration.

Security research and laboratory activities must remain appropriately separated from the everyday production environment.

## 14. Development Priorities

1. Acquire and configure the Steam Deck OLED 1TB as the primary computing machine.
2. Acquire and configure the GoPro MISSION 1 PRO ILS as the primary camera, including an initial compatible lens.
3. Acquire and integrate the Elgato Prompter as the primary hardware teleprompter.
4. Acquire and integrate the portable Elgato Green Screen XL backdrop.
5. Configure the Steam Deck for immediate portable use.
5. Establish the Linux operating environment.
6. Build the initial ShapelessOS configuration.
7. Establish the command-line environment.
8. Configure Emacs and the documentation environment.
9. Establish Git and repository workflows.
10. Integrate the existing phone with the Steam Deck.
11. Establish reliable file transfer and backup procedures.
12. Establish the Orch8 and OpenPost publishing-automation architecture.
13. Introduce AI-assisted development and research workflows.
14. Build and validate one complete human-approved publication workflow.
15. Establish and test the GoPro-to-Elgato Prompter recording configuration.
16. Expand media editing and production capabilities.
17. Test the complete working environment through actual projects.
18. Document remaining limitations and requirements.

These priorities should be adjusted according to dependencies and actual hardware availability.

## 15. Explicit Boundaries

Stage 2 does not require:

- Replacing the existing smartphone.
- Selecting or purchasing a new phone.
- Migrating to GrapheneOS.
- Establishing an intermediate mobile CLI-agent stage.
- Acquiring every possible lens or completing the full Stage 3 supporting production setup.
- Acquiring a complete studio.
- Completing every planned AI integration before working.
- Building every automation system before publishing.
- Hosting production services on the Steam Deck continuously when an independently available host is required.\n- Enabling unattended AI publication before approval, permissions and failure handling have been validated.

The Steam Deck should expand practical capabilities without becoming another reason to postpone production.

## 16. Completion Criteria

- [ ] The Steam Deck OLED 1TB has been acquired and configured.
- [ ] Its protective accessories have been installed and validated.
- [ ] A functional Linux environment is established.
- [ ] The initial ShapelessOS configuration is documented and operational.
- [ ] The command-line environment is usable.
- [ ] Emacs and the documentation environment are operational.
- [ ] Git and repository workflows operate from the Steam Deck.
- [ ] The existing phone and Steam Deck work together.
- [ ] The GoPro MISSION 1 PRO ILS is configured as the primary camera with an initial compatible lens.
- [ ] The Elgato Prompter is integrated with the camera for scripted recording.
- [ ] The portable Elgato Green Screen XL is acquired and integrated into the recording setup.
- [ ] A complete camera-to-prompter recording has been tested and its limitations documented.
- [ ] Files can be transferred and preserved reliably.
- [ ] Backup and recovery procedures have been tested.
- [ ] AI-assisted development and research workflows are operational.
- [ ] The environment supports actual software development and technical work.
- [ ] Media can be organized and processed using the expanded environment.
- [ ] Actual projects have been completed using the expanded environment.
- [ ] Remaining limitations and Stage 3 requirements are documented.

Completion is determined by demonstrated capability, not by installing a particular number of applications or producing documentation alone.

## 17. Transition to Stage 3

Stage 3 expands the production system established in Stage 2. The GoPro MISSION 1 PRO ILS is already the primary camera, and the Elgato Prompter is already the primary dedicated teleprompter.

Stage 3 focuses on completing and expanding the professional production environment around that foundation, including additional validated lenses, camera support and movement systems, audio, lighting, monitoring, power, storage, transport and field-production equipment. The Micro Four Thirds lens collection can be expanded after the initial Stage 2 camera-and-lens configuration has been validated.

The Even Realities G2 smart-glasses teleprompter role remains an optional secondary or specialized workflow, subject to capability and workflow validation. It does not replace the Elgato Prompter as the primary dedicated teleprompter.

Stage 3 should build upon the research, development, file-management, AI-assisted workflow, camera, teleprompter and publishing capabilities established in Stage 2. Orch8 and OpenPost remain the shared publishing infrastructure; Stage 3 expands the production system rather than introducing the primary camera again.

## 18. Core Principle

**Use the Steam Deck as the primary computing machine and keep the existing phone integrated. Build the development, AI and publishing-automation environment around actual projects. Use Orch8 for durable workflow orchestration and OpenPost for social publishing, with human editorial approval and recoverable operations. Expand production capabilities without making future equipment or complete automation a prerequisite for current work.**
