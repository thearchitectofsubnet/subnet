# NETRUNNING — Complete System Plan

## 1. Vision

NETRUNNING is a file-driven knowledge infrastructure designed to build, maintain, explore and expand a structured representation of reality.

It combines:

- A custom notation and file format.
- A hierarchical knowledge architecture.
- AI-powered research and continuous monitoring.
- Evidence management and validation.
- Knowledge graph construction.
- Automated learning and practice environments.
- Workflow execution and scheduling.
- Interactive visualization and navigation.
- A specialized editor and AI interface.

**Core principle:**

Files and notation define knowledge. AI investigates and interprets. Automation executes. Visualization makes the structure navigable.

The filesystem is the source of truth. Databases, indexes, graphs and caches are derived structures that can be rebuilt from canonical files.

---

## 2. Three Primary File Types

### 2.1 `.pre-run` — Research and Preparation Directives

Defines what should be investigated, monitored, prepared and maintained.

It can specify:

- Research objectives and questions.
- Geographic and temporal scope.
- Source requirements and priorities.
- Monitoring schedules.
- AI profiles and tool permissions.
- Evidence and validation rules.
- Output and publication policies.
- Dependencies and execution conditions.

A `.pre-run` file is a directive/configuration file. Opening a `.run` file must not automatically execute every research directive. The engine determines when research is due or triggered.

### 2.2 `.run` — Canonical Knowledge Document

Contains the actual structured knowledge.

It can contain:

- Definitions and terminology.
- Concepts and principles.
- Mechanisms and explanations.
- Relationships and dependencies.
- Historical development.
- Research findings.
- Evidence and citations.
- Formulas, methods and applications.

The `.run` file is the canonical representation of established knowledge.

### 2.3 `.running` — Learning and Practice Environment

Transforms canonical knowledge into learning experiences.

It can contain or reference:

- Learning paths and curricula.
- Lessons and explanations.
- Exercises and questions.
- Practical projects.
- Simulations.
- Assessments and examinations.
- Spaced repetition.
- Progress and competency tracking.

The `.running` environment references `.run` rather than duplicating canonical knowledge.

Learning gaps can generate research tasks, creating a feedback loop between learning and research.

### 2.4 Proposed Supporting Extensions

These are proposals, not finalized decisions:

- `.state` — Runtime state, scheduling and execution history.
- `.evidence` — Source records, claims, observations and provenance.
- `.history` — Historical changes and revisions.
- `.index` — Search and navigation metadata.

Illustrative structure:

    SUBJECT/
    ├── subject.pre-run
    ├── subject.run
    ├── subject.running
    ├── subject.state
    ├── subject.history
    └── evidence/
        ├── source-001.evidence
        └── source-002.evidence

---

## 3. Knowledge Hierarchy and Mapping

NETRUNNING must support a large hierarchical structure without forcing everything into one rigid tree.

Illustrative hierarchy:

    UNIVERSE
    ├── PHYSICAL REALITY
    │   ├── Physics
    │   ├── Chemistry
    │   ├── Astronomy
    │   └── Geology
    ├── EARTH
    │   ├── Atmosphere
    │   ├── Hydrosphere
    │   ├── Geosphere
    │   └── Biosphere
    ├── LIFE
    │   ├── Biology
    │   ├── Genetics
    │   ├── Ecology
    │   └── Evolution
    ├── HUMANS
    │   ├── Human Biology
    │   ├── Psychology
    │   ├── Society
    │   └── Civilization
    └── TECHNOLOGY
        ├── Computer Science
        ├── Artificial Intelligence
        ├── Engineering
        └── Infrastructure

The hierarchy must support:

1. Parent-child relationships.
2. Cross-domain relationships.
3. Multiple views of the same concept.
4. Stable identifiers.
5. Configuration inheritance.
6. References without unnecessary duplication.
7. Expansion without restructuring existing knowledge.
8. Navigation from broad domains to individual concepts.

A concept can have one canonical identity while appearing in multiple visual contexts.

---

## 4. Research and Preparation System

The research engine continuously maintains knowledge and answers:

- What changed?
- What new evidence exists?
- What is relevant?
- What contradicts existing knowledge?
- What needs correction?
- What remains unknown?
- Which other subjects might be affected?

### 4.1 Geographic and Subject-Based Research

Example: Romanian water quality.

    world/
    └── europe/
        └── romania/
            └── environment/
                ├── environment.pre-run
                ├── environment.run
                └── water-quality/
                    ├── water-quality.pre-run
                    ├── water-quality.run
                    ├── drinking-water/
                    ├── groundwater/
                    ├── rivers/
                    ├── lakes/
                    └── industrial-contamination/

Research configuration should support:

- Country and region.
- Topics and subtopics.
- Scientific studies.
- Government publications.
- Environmental measurements.
- Regulatory changes.
- Contamination incidents.
- Infrastructure failures.
- Publication and event dates.
- Languages.
- Source credibility requirements.
- Update frequency.
- Alert urgency.

### 4.2 Configuration Inheritance

Example:

    world.pre-run
      → romania.pre-run
        → environment.pre-run
          → water-quality.pre-run
            → groundwater.pre-run

Children inherit parent settings and override them locally.

Critical provenance and security requirements must not be silently weakened by child configurations.

### 4.3 Research Pipeline

1. Load `.pre-run` and resolve inherited configuration.
2. Determine which research jobs are due.
3. Retrieve new or modified material.
4. Deduplicate documents and records.
5. Extract claims, events, measurements and entities.
6. Compare findings against existing knowledge.
7. Search for corrections and contradictory evidence.
8. Validate sources, dates, context and relevance.
9. Generate proposed `.run` modifications.
10. Publish according to authorization rules.
11. Record execution state and preserve history.

### 4.4 Incremental Research

Avoid repeating entire investigations unnecessarily.

Track:

- Source cursors.
- Document hashes.
- Previously extracted claims.
- Known events.
- Last successful execution.
- Retry information.
- Expected publications.
- Pending investigations.

Research can be triggered by:

- Schedules.
- New publications.
- Source changes.
- Significant events.
- Regulatory changes.
- New evidence.
- Manual requests.

---

## 5. Intelligence and AI Infrastructure

NETRUNNING should support multiple models and specialized agents while preferring deterministic code for tasks that do not require AI.

### 5.1 Specialized Responsibilities

| Component | Responsibility |
|---|---|
| Planner | Build bounded research plans |
| Retriever | Search approved sources |
| Extractor | Extract structured information |
| Analyst | Compare findings and identify changes |
| Validator | Validate evidence and policy |
| Publisher | Generate proposed knowledge changes |
| Tutor | Explain and teach concepts |

These components can be agents, functions or combinations. Not every task requires an autonomous agent.

### 5.2 DeepTutor Integration

Reference:

https://github.com/HKUDS/DeepTutor

Role: research and learning intelligence.

Potential capabilities to investigate:

- Deep research.
- Knowledge retrieval.
- Question answering.
- Document analysis.
- Guided explanations.
- Learning assistance.
- Exercise generation.
- Assessment generation.

Integrate DeepTutor through a dedicated adapter.

DeepTutor is not the canonical knowledge store, file manager or global orchestrator.

NETRUNNING owns:

- Identifiers.
- Canonical files.
- Knowledge relationships.
- Learning records.
- Research policies.
- Provenance.

Exact APIs and capabilities must be verified against the actual repository documentation before implementation.

---

## 6. Workflow Execution and Automation

### 6.1 Windmill Integration

Reference:

https://github.com/windmill-labs/windmill

Role: execution and orchestration reference.

Potential capabilities:

- Scheduled research.
- Multi-stage workflows.
- Script execution.
- External API calls.
- Document processing.
- Webhooks and triggers.
- Worker management.
- Approval workflows.
- Job monitoring.
- Retry and failure handling.

### 6.2 Responsibility Boundary

| NETRUNNING | Windmill |
|---|---|
| Defines what should happen | Executes workflows |
| Defines research policies | Runs scheduled jobs |
| Owns canonical knowledge | Handles job execution |
| Validates changes | Runs validation tasks |
| Controls permissions | Enforces worker-level execution isolation |
| Defines file lifecycle | Coordinates operations |

Windmill must remain replaceable through an execution adapter.

NETRUNNING should be able to use its own scheduler or another execution runtime without changing its notation or knowledge model.

Start with a simple internal scheduler if necessary. Windmill should not be a prerequisite for proving the core engine.

---

## 7. Knowledge Graph and Visualization

### 7.1 Floorplan as a Reference

Reference:

https://github.com/haydenschmitty/floorplan

Role: visualization and navigation inspiration.

Relevant ideas to study:

- Hierarchical views.
- Zoom levels.
- Relationship visualization.
- Map queries.
- Blueprints.
- Change tracking.
- Navigation through complex structures.

Floorplan maps software architecture. NETRUNNING maps knowledge and reality. Its interaction concepts are useful, but its model should not be adopted unchanged.

### 7.2 NETRUNNING Visualizer

Build a native visualizer inspired by Floorplan.

#### A. Hierarchical Navigation

Navigate through:

    Universe
      → Domain
        → Subject
          → Subtopic
            → Concept

Users should be able to zoom in and out without losing context.

#### B. Relationship Visualization

Show cross-domain connections.

Examples:

- Neuroscience ↔ Psychology.
- Neuroscience ↔ Medicine.
- Neuroscience ↔ Computer Science.
- Linguistics ↔ Cognitive Science.
- Physics ↔ Chemistry.
- Ecology ↔ Economics.

Relationships must be typed rather than represented as undifferentiated lines.

#### C. Node Inspection

Selecting a node exposes:

- Its `.run` document.
- Its `.pre-run` directives.
- Its `.running` learning environment.
- Related nodes.
- Evidence and sources.
- Research history.
- Dependencies.
- Update status.

#### D. Ask-the-Map

Users can ask natural-language questions:

- How are these subjects connected?
- What depends on this concept?
- Which concepts are missing?
- What evidence supports this conclusion?
- Which subjects are affected by an update?
- Show the shortest path between these ideas.

The response should include a focused graph view, not only text.

#### E. Blueprint Mode

Generate proposed knowledge structures before files exist.

AI can suggest:

- Parent relationships.
- Concepts.
- Subtopics.
- Dependencies.
- Cross-domain links.
- Research requirements.
- Learning progression.

Blueprints are proposals, not established knowledge. They must be reviewed and approved before being committed.

#### F. Change and Impact Tracking

Display:

- Recently updated nodes.
- New concepts.
- Changed relationships.
- Broken references.
- Conflicting evidence.
- Downstream dependencies.
- Related research activity.

#### G. Multiple Visual Perspectives

Support different views of the same canonical knowledge:

- Hierarchical tree.
- Relationship graph.
- Timeline.
- Subject cluster.
- Dependency map.
- Geographic map.
- Learning progression.
- Research activity map.

**Critical rule: The graph is a projection of the files, not the database that owns knowledge.**

Stable IDs, explicit relationship types, temporal history and multiple views are required.

---

## 8. Knowledge Engine

The knowledge engine manages canonical `.run` documents and their relationships.

Responsibilities:

- File creation and modification.
- Stable node IDs.
- Schema validation.
- Relationship management.
- Cross-link resolution.
- Duplicate detection.
- Knowledge indexing.
- Historical versioning.
- Research gap detection.
- Knowledge consistency checks.

### 8.1 Temporal Knowledge

Knowledge must support historical observations and changing claims.

For example, an environmental measurement should retain:

- Value.
- Unit.
- Location.
- Measurement date.
- Reporting date.
- Source.
- Methodology.
- Previous observations.
- Corrections.

Do not silently overwrite old observations. Preserve what was known at a particular point in time.

---

## 9. Evidence and Provenance

Every meaningful research finding should retain its provenance.

Evidence records should include:

- Original URL or source identifier.
- Publication date.
- Event or measurement date.
- Geographic scope.
- Supporting passages or data.
- Extracted claims.
- Corroborating sources.
- Conflicting sources.
- Extraction method.
- Model or processing version.
- Reliability explanation.

Source authority depends on context.

For example, a government source is authoritative about its own published decision, but that does not automatically make it definitive about scientific causes.

The research engine should actively search for:

- Counter-evidence.
- Corrections.
- Alternative explanations.
- Independent confirmation.
- Methodological weaknesses.

---

## 10. Learning and Practice System

The `.running` environment transforms accumulated knowledge into practical capability.

### 10.1 Learning Progression

1. Orientation.
2. Foundations.
3. Conceptual understanding.
4. Application.
5. Analysis.
6. Mastery.

### 10.2 Capabilities

- Generate curricula.
- Create lessons from `.run`.
- Generate exercises.
- Create examinations.
- Build practical projects.
- Generate simulations.
- Track performance.
- Identify weaknesses.
- Schedule spaced repetition.
- Measure competency.

DeepTutor can support tutoring and reasoning.

NETRUNNING retains the learning structure, references and progress.

Learning gaps can trigger new research tasks.

---

## 11. NETRUNNING Command System

Proposed command vocabulary:

| Command | Purpose |
|---|---|
| `PREPARE` | Create or revise research directives |
| `RESEARCH` | Execute research |
| `UPDATE` | Propose or apply knowledge updates |
| `VALIDATE` | Check evidence and structure |
| `LEARN` | Generate or enter a learning environment |
| `PRACTICE` | Run exercises and assessments |
| `REVIEW` | Evaluate existing knowledge |
| `FULL-RUN` | Execute the complete lifecycle |

Examples:

    PREPARE biology.neuroscience
    RESEARCH biology.neuroscience
    UPDATE biology.neuroscience
    VALIDATE biology.neuroscience

    LEARN biology.neuroscience
    PRACTICE biology.neuroscience

    FULL-RUN biology.neuroscience
    FULL-RUN world.romania.environment

Parent operations may include descendants, subject to resource and concurrency limits.

These are NETRUNNING commands, not Windmill commands.

---

## 12. MCP and External Integrations

MCP is an integration interface, not the foundation of the system.

Potential exposed operations:

    research.get_directive
    research.list_due_directives
    research.search_evidence
    research.inspect_event
    research.compare_claims

    knowledge.get_node
    knowledge.search
    knowledge.get_relationships
    knowledge.preview_update

    learning.get_path
    learning.generate_exercise
    learning.record_assessment

    visualizer.get_subgraph
    visualizer.trace_relationships

Potential providers:

- RSS and news feeds.
- Scientific literature databases.
- Government open-data portals.
- Search providers.
- Document extraction systems.
- Monitoring and change-detection systems.
- External AI models.
- Local model servers.

Every integration requires explicit permissions, data boundaries and provenance.

---

## 13. Proposed Software Architecture

The following is an implementation proposal, not finalized naming.

    NETRUNNING/
    │
    ├── core/
    │   ├── parser/
    │   ├── schema/
    │   ├── resolver/
    │   ├── orchestrator/
    │   ├── policy/
    │   └── versioning/
    │
    ├── execution/
    │   ├── scheduler/
    │   ├── workflows/
    │   ├── workers/
    │   └── adapters/
    │       └── windmill/
    │
    ├── intelligence/
    │   ├── agents/
    │   ├── profiles/
    │   ├── prompts/
    │   ├── providers/
    │   └── adapters/
    │       └── deeptutor/
    │
    ├── research/
    │   ├── sources/
    │   ├── retrieval/
    │   ├── documents/
    │   ├── claims/
    │   ├── events/
    │   └── investigations/
    │
    ├── evidence/
    │   ├── provenance/
    │   ├── validation/
    │   ├── citations/
    │   └── contradictions/
    │
    ├── knowledge/
    │   ├── files/
    │   ├── relationships/
    │   ├── graph/
    │   └── history/
    │
    ├── learning/
    │   ├── curricula/
    │   ├── lessons/
    │   ├── exercises/
    │   ├── assessments/
    │   └── progress/
    │
    ├── visualizer/
    │   ├── api/
    │   ├── graph/
    │   ├── layouts/
    │   ├── navigation/
    │   └── interface/
    │
    ├── runtime/
    │   ├── state/
    │   ├── logs/
    │   ├── cache/
    │   └── monitoring/
    │
    └── integrations/
        ├── mcp/
        ├── external-apis/
        └── import-export/

---

## 14. Storage Architecture

Recommended initial hybrid approach:

| Storage | Responsibility |
|---|---|
| Custom files | Canonical knowledge |
| SQLite | Local state, indexes and metadata |
| PostgreSQL | Concurrent workflows and larger deployments |
| Graph index | Relationship traversal |
| Vector index | Semantic retrieval |
| Object storage | Large documents and datasets |
| Git | Revision history and reviewable changes |

Files remain authoritative.

Databases and indexes are derived and rebuildable.

Do not introduce every storage component immediately. Begin with the minimum required for a working core and add infrastructure when actual requirements justify it.

---

## 15. Editor and Interface

The specialized editor is a central control surface, not merely a text editor.

Six interfaces:

### 15.1 File Editor

Edit:

- `.pre-run`
- `.run`
- `.running`

Provide syntax awareness, validation, references and navigation.

### 15.2 Knowledge Visualizer

Explore hierarchical maps and relationships.

### 15.3 Research Dashboard

Inspect investigations, evidence, updates and research activity.

### 15.4 Learning Environment

Study concepts, follow curricula, practice and assess competency.

### 15.5 Execution Dashboard

Inspect jobs, workflows, schedules, logs and failures.

### 15.6 Evidence Explorer

Inspect sources, claims, provenance, contradictions and validation.

All interfaces use the same underlying data model.

Selecting a visual node should open the corresponding file and expose its research, evidence and learning information.

---

## 16. Security and Reliability

The system must enforce:

- Read-only research permissions by default.
- Separate publishing permissions.
- No arbitrary shell execution by research agents.
- Retrieved content treated as untrusted data.
- Isolated secrets.
- Execution time limits.
- Resource limits.
- Concurrency limits.
- Audit logs.
- Versioning of meaningful knowledge changes.
- Rollback support.
- Preservation of contradictory evidence.
- Explicit authorization for sensitive operations.

AI is not an authority.

The notation engine, schemas and policy system determine what is valid and what can be persisted.

---

## 17. External Project Reference Library

Three core references:

### 17.1 DeepTutor

https://github.com/HKUDS/DeepTutor

Purpose: research and learning intelligence.

Integration: dedicated adapter.

### 17.2 Windmill

https://github.com/windmill-labs/windmill

Purpose: workflow execution and automation.

Integration: execution adapter.

### 17.3 Floorplan

https://github.com/haydenschmitty/floorplan

Purpose: interactive maps, navigation, blueprints and change-tracking inspiration.

Integration: design reference for a native NETRUNNING visualizer.

### 17.4 Licensing

Previously identified licenses require verification against the actual repositories and dependencies before use:

- DeepTutor: Apache-2.0.
- Windmill: AGPLv3 open-source application; commercial licensing considerations.
- Floorplan: MIT.

Verify repository license files and dependency licenses before commercial distribution.

---

## 18. Implementation Roadmap

### Phase 1 — Notation and File Foundation

- Define the language and syntax.
- Define the three primary file schemas.
- Build the parser.
- Implement stable IDs.
- Implement hierarchy and inheritance.
- Implement file operations.
- Validate basic documents.

### Phase 2 — Knowledge Engine

- Canonical documents.
- Relationships.
- Search and indexing.
- Evidence and provenance.
- Versioning and history.
- Cross-link resolution.
- Consistency validation.

### Phase 3 — Visualizer

- Hierarchical navigation.
- Interactive graph.
- Node inspection.
- File links.
- Cross-domain relationships.
- Blueprint mode.
- Map queries.

Floorplan is the primary interaction reference.

The visualizer should be developed relatively early so weaknesses in the knowledge model are discovered before they spread.

### Phase 4 — Research Engine

- `.pre-run` processing.
- Source connectors.
- Retrieval and extraction.
- Claim and event tracking.
- Evidence validation.
- Reviewable `.run` patches.
- Incremental research.

### Phase 5 — Workflow Execution

- Execution abstraction.
- Scheduler and job manager.
- Windmill integration.
- Retries and logs.
- Approvals.
- Worker isolation.
- Recovery mechanisms.

### Phase 6 — Intelligence Integration

- AI provider abstraction.
- DeepTutor integration.
- Specialized research workflows.
- Graph connections.
- Research gap detection.
- Contradiction detection.

### Phase 7 — Learning Engine

- `.running` implementation.
- Curricula.
- Lessons.
- Exercises.
- Assessments.
- Competency tracking.
- Feedback into research.

### Phase 8 — Full Automation

- Continuous research.
- Event-driven monitoring.
- Cross-domain impact analysis.
- Automated maintenance.
- Advanced visualization.
- Multiple AI providers.
- More sophisticated learning environments.

---

## 19. Final Architecture Responsibilities

| Layer | Owns |
|---|---|
| NETRUNNING core | Notation, schemas, policies and canonical knowledge |
| DeepTutor | Research, reasoning and tutoring capabilities |
| Windmill | Workflow execution and automation |
| Floorplan-inspired visualizer | Navigation and visual exploration |
| Research subsystem | Discovery and investigation |
| Evidence subsystem | Provenance and validation |
| Knowledge subsystem | `.run` documents and relationships |
| Learning subsystem | `.running` and competency |
| Runtime | State, logs, indexes and job history |

High-level architecture:

    YOUR NOTATION AND FILE SYSTEM
    .pre-run · .run · .running
                |
         NETRUNNING CORE
    Parser · Resolver · Schema · Policy · Orchestration
                |
          +-----+-----+
          |     |     |
      DeepTutor Windmill Floorplan-inspired UI
      Intelligence Execution Visualization
          |     |     |
          +-----+-----+
                |
       KNOWLEDGE INFRASTRUCTURE
    Research · Evidence · Relationships · History · Learning
                |
            YOUR INTERFACE
    Editor · Maps · Research · Learning · Search · Navigation

The visualizer is an interface to the entire knowledge infrastructure.

From a graph node, users should be able to navigate to:

- Its canonical file.
- Its evidence.
- Its research directives.
- Its learning path.
- Its history.
- Its dependencies and relationships.

---

## 20. Guiding Principles

1. Files are the source of truth.
2. Notation defines the knowledge model.
3. AI assists; it does not own or govern the system.
4. Research is evidence-based and traceable.
5. Knowledge is connected, not needlessly duplicated.
6. Learning derives from and links to canonical knowledge.
7. Visualization never becomes the canonical data store.
8. External projects remain replaceable.
9. Automation operates within explicit permissions.
10. The system grows without rebuilding its foundation.

---

## 21. End Goal

NETRUNNING is intended to become a continuously evolving knowledge infrastructure capable of:

- Researching reality.
- Organizing discoveries.
- Connecting domains.
- Tracking changes over time.
- Exposing unknowns and knowledge gaps.
- Preserving evidence and competing explanations.
- Turning accumulated knowledge into practical understanding and skill.
- Providing multiple ways to navigate and explore the resulting structure.

**The files define the knowledge. The engine maintains it. Research expands it. Evidence validates it. Learning turns it into capability. Visualization makes it navigable.**
