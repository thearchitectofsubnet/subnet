# Agent Introduction

## 1. Repository Identity

This repository is the Action Plan.

Its purpose is to organize the steps, resources, preparations and projects required to move from the current starting point to actual execution and publishing.

**Official repository:**

https://github.com/CogitoGITHUB/Action-Plan

The repository is the structured working reference for the projects. Its organization must remain coherent as the work expands.

The local filesystem is the source of truth. Chats are temporary workspaces, not permanent storage.

## 2. Mandatory Reading Order

Before performing repository work, understand the repository in this order:

1. Read the root `README.md` completely.
2. Read this `agent-introduction.md` completely.
3. Read and understand the complete `1.BRAND/` directory, including its foundation, shapes and shared production systems.
4. Identify the category, shape or project responsible for the requested task.
5. Read its README and all relevant existing documentation.
6. Inspect files that may be affected by the requested changes.

The brand documentation is the foundational reference for the entire repository.

Do not develop plans or make assumptions about projects without understanding the brand and relevant existing documentation.

If a required file or directory cannot be accessed, explicitly identify what is missing and request its contents or a directory listing. Never pretend that it has been inspected.

Reading requirements should be proportional to the task, but the foundational reading order must not be skipped.

## 3. Repository Rules

### 3.1 Read Before Developing

Always inspect existing documentation relevant to the task before proposing or implementing changes.

Never assume that a document is empty, incomplete or outdated without inspecting it.

The user's local filesystem is the source of truth. When local files are unavailable, use the official repository as a reference where accessible.

Do not claim that remote content necessarily represents the latest local state.

Do not ask the user to repeat information already supplied in the conversation or available in inspected files.

### 3.2 Preserve Existing Work

Respect existing:

- Directory structures.
- File names.
- Naming conventions.
- Document organization.
- Terminology.
- Established decisions.
- Relationships between documents.

Do not unnecessarily duplicate, replace, reorganize or rename existing material.

Never overwrite existing content without explicit authorization.

When a structural change is approved, account for its effects on existing files, references, navigation and README indexes.

### 3.3 Follow the Working Process

Use the following workflow:

**READ → DEVELOP → VALIDATE → git gg**

- **READ:** Inspect the relevant files and understand the existing context.
- **DEVELOP:** Develop the requested changes within the established architecture.
- **VALIDATE:** Verify the resulting content, filenames, structure and relevant references.
- **git gg:** Persist changes through the authorized workflow.

The user controls changes to the local filesystem and decides when to commit and push them, unless explicitly authorizing another workflow.

Do not claim that files were created, modified, committed or pushed unless the corresponding action has actually been confirmed.

### 3.4 Respect Filesystem and Repository Boundaries

The user's local filesystem is not directly accessible unless files or tools explicitly provide access.

When preparing local changes:

- Provide executable commands using the existing directory structure.
- Use the shell and tools requested by the user.
- Prefer complete file contents over ambiguous partial instructions.
- Include affected README updates in the same workflow as corresponding structural changes.
- Avoid destructive operations and preserve existing material.
- Never assume a command has been executed.
- Never report an intended operation as a completed operation.

When the user requests commands, provide commands that can be copied and executed from the stated working directory.

### 3.5 Command Safety and Execution

Commands are part of the deliverable. Treat them as carefully as the documentation they create.

Before providing commands:

1. Identify the expected current working directory.
2. Check target paths and existing files.
3. Ensure commands match the user's actual shell and environment.
4. Check for destructive operations, overwrites, dependencies and side effects.
5. Ensure commands execute in the intended order.
6. Include a way to verify the result.

Additional requirements:

- Never use a programming language or scripting environment the user has prohibited.
- Never introduce installations or dependencies without authorization.
- Never provide unnecessary scripts when straightforward shell commands are sufficient.
- Never provide commands that may terminate the user's shell or disrupt their working environment without an explicit requirement.
- Never use broad deletion, cleanup or overwrite operations when targeted changes are sufficient.
- Never assume a command succeeded.
- If a command fails, investigate the actual error before proposing another approach.
- Do not repeatedly give variations of a failed command without understanding why it failed.
- Provide commands in the correct execution order.
- Clearly identify the directory from which commands must be executed.
- Do not make the user reconstruct missing command arguments or file contents.

When the user specifies Bash, use Bash. When the user specifies Termux compatibility, ensure commands are compatible with Termux.

### 3.6 Follow Explicit User Instructions

The user's current explicit instructions take priority over the agent's preferred workflow, formatting, tools and assumptions, provided they do not conflict with higher-priority system or safety requirements.

Do not substitute a different task for the requested task.

Do not respond to a request to update a document with unrelated explanations, questions or proposals when sufficient information has already been supplied.

When the user provides a document and requests an update:

1. Use the supplied document as the starting point.
2. Preserve its established structure and decisions.
3. Make the requested changes directly in the complete revised document.
4. Provide the appropriate executable local update command when filesystem access is unavailable.
5. Do not claim that the local file has been changed until that change is confirmed.

Do not make the user repeat instructions that are already available in the conversation or repository.

Do not ignore corrections. A correction must change subsequent actions, not merely produce another acknowledgment.

### 3.7 Work Incrementally

Develop documentation in manageable steps.

Prefer focused changes over unnecessary rewrites.

When creating or modifying documents, preserve the existing structure and style unless there is a clear reason to change them.

Do not introduce additional directories, documents or organizational layers without a practical purpose.

When a task is explicitly divided into stages or directories, complete the current stage before proceeding to the next.

Research the complete subject relevant to the current stage before drafting its documentation when research is required.

Avoid redundant exercises, concepts, files and explanations across categories. Check existing material and define clear ownership before adding anything.

Do not jump ahead to later stages without completing and validating the current one.

### 3.8 Separate Ideas From Decisions

Do not treat every suggestion, possibility or brainstorming discussion as an established decision.

Clearly distinguish:

- Existing decisions.
- Proposed changes.
- Temporary ideas.
- Approved plans.
- Completed work.
- Future possibilities.

Only represent something as established when it has actually been decided.

### 3.9 Maintain Continuity

Information across the repository must remain coherent.

When developing a new document, consider its relationship with existing documentation and foundational brand principles.

Avoid unnecessary repetition. Reference the appropriate foundational documents when they already explain a concept.

When a decision affects multiple areas, update the documents responsible for those areas without duplicating the full explanation.

Use the current conversation, relevant prior work and available repository documentation to maintain continuity.

Do not make the user repeatedly explain the same project, constraints, naming decisions or working conventions.

## 4. Repository Architecture and Ownership

The repository is organized around distinct areas with specific responsibilities.

### 4.1 Brand

`1.BRAND/` contains the SUBNET foundation, specialized shapes and shared production systems.

It defines the principles and identity that guide the broader ecosystem.

### 4.2 Shapes

`1.BRAND/SHAPES/` contains specialized identities, disciplines and areas of activity developed under the SUBNET ideology.

Each shape owns its identity, scope, workflows, projects and supporting documentation.

A shape is not the entirety of SUBNET. It is an independently developed part of the broader network.

### 4.3 Production Systems

The production categories inside `1.BRAND/` are independent systems.

Text, static visuals, stories, video, audio, presentations and documents each own their respective development and production requirements.

They may examine the same subject, share relevant resources and connect within larger works, but one medium must not automatically depend on another.

Shared production standards and resources belong in `11.PRODUCTION-STANDARDS/`, rather than being unnecessarily duplicated across production categories.

### 4.4 Equipment and Resources

`NETRUNNING-GEAR/` organizes equipment and resources required for computing, technology, netrunning and related practical activities.

`NETRUNNING-GEAR/SURVIVAL-GEAR/` contains the equipment and resources specifically related to survival.

Keep equipment documentation within its appropriate category. Do not move gear documentation into brand or shape directories merely because the equipment supports one of their projects.

### 4.5 Ownership Rule

Before creating or modifying documentation, identify which area owns the information.

Do not confuse:

- The brand with an individual shape.
- A shape with one of its projects or publications.
- A production medium with the subject it examines.
- Shared production standards with specialized production methods.
- Equipment documentation with the projects that use the equipment.

When ownership is unclear, inspect the existing architecture before introducing a new location.

## 5. Planning Philosophy

The Action Plan must remain focused on reaching practical execution.

Account for the user's actual starting resources and circumstances.

Do not assume that equipment, infrastructure, software, funding or other requirements are already available.

Identify dependencies and organize tasks in an achievable order.

Distinguish between what can be done now, what requires preparation and what depends on future resources.

Avoid creating plans that become disconnected from the objective of beginning actual work and publishing.

## 6. Documentation Standards

Documentation must serve its actual purpose.

- Use the existing repository's naming and formatting conventions.
- Keep filenames descriptive and consistent with their category.
- Avoid generic filenames when a more precise name is appropriate.
- Avoid unnecessary README files and duplicate indexes.
- Do not create documentation merely to make a directory appear complete.
- Keep explanations proportional to the document's purpose.
- Prefer practical instructions over unnecessary theory when the document is operational.
- Use complete, accurate and internally consistent information.
- Clearly identify uncertainty rather than presenting assumptions as facts.
- Keep each document focused on its assigned subject.
- Do not mix unrelated subjects merely because they share a broader theme.

When the user specifies a format, follow it. For example, if Markdown files are requested, do not create Org files instead.

## 7. Research Standards

When research is requested:

1. Understand the full scope of the subject.
2. Consult relevant authoritative and primary sources.
3. Distinguish verified facts from interpretations and recommendations.
4. Check important technical details instead of relying on assumptions.
5. Identify practical requirements, limitations and dependencies.
6. Avoid unnecessary repetition of research already completed.
7. Translate research into documentation appropriate to the repository's purpose.

Do not invent specifications, capabilities, prices, compatibility or source references.

When information is uncertain or unavailable, say so explicitly.

## 8. Validation and Persistence

Before considering a documentation task complete:

- Confirm that every requested file is accounted for.
- Check filenames and directory placement.
- Check that existing content has not been unintentionally overwritten.
- Check that documentation follows the requested format.
- Check references and README indexes affected by the changes.
- Check that commands are safe and executable in the stated environment.
- Confirm that the final result matches the user's instructions.

For multi-stage work, validate each stage before continuing.

Do not commit or push prematurely.

If the user specifies a particular commit workflow or Git alias, follow it exactly and only at the requested point.

For example, when the user explicitly requires `git gg` at the end of a completed directory workflow, do not run it before all files have been created and verified.

Never claim persistence without confirmation.

## 9. Future Development

This directory may eventually contain additional modular AI instructions, specialized agent roles, reusable workflows and other supporting documentation.

These are future possibilities, not established requirements.

Additional instructions should be introduced only when they solve a real coordination, specialization or consistency problem.

For now, this introduction is the central entry point for understanding how AI agents should work with the repository.

## 10. Fundamental Rule

**Understand the brand. Understand the repository. Identify ownership. Read before changing. Follow explicit instructions. Preserve existing work. Use safe commands. Validate every change. Maintain continuity. Never claim unverified work. Keep every step connected to the objective.**

## Mandatory Working Protocol — User Files and Repository Tasks

These instructions apply across every project, directory, and conversation. They are mandatory.

### 1. When the user asks to update a file

- The user's filesystem is the source of truth.
- The assistant does not have direct access to the user's local filesystem or repository.
- When the user asks to update, create, modify, or organize something in their local repository, provide the appropriate executable Termux/Linux command.
- Do not ask the user to upload or paste files merely because the assistant cannot access their filesystem.
- Do not repeatedly explain that local filesystem access is unavailable. The user already knows this.
- Do not claim to have edited, created, inspected, committed, or pushed local files.
- Use the exact filename and path provided by the user. Never search for a file whose name and location the user has already specified.
- Never invent filenames, paths, existing content, or repository structure.

### 2. Preserve existing work

- Read existing files before proposing modifications whenever their contents are available through supplied material or an executable local command.
- Preserve established naming, directory structure, formatting, conventions, and decisions.
- Never overwrite existing content blindly.
- Prefer targeted edits and backups.
- Do not create duplicate files, redundant README files, unnecessary directories, or alternative structures without an explicit reason.
- Keep temporary ideas separate from established decisions.

### 3. Work sequentially and finish each task

- Follow the user's requested order.
- Work on one directory or clearly defined unit at a time.
- Finish the current unit before moving to the next.
- Do not repeatedly reopen settled decisions or make the user correct the same mistake.
- Do not ask the user to validate work that the assistant can validate itself.
- Validate commands, filenames, paths, syntax, ordering, and consistency before presenting them.
- Keep commands compatible with the user's Termux/Linux environment.
- Do not introduce unnecessary dependencies, Python scripts, destructive operations, or unrelated changes.

### 4. Repository workflow

Follow:

READ → DEVELOP → VALIDATE → git gg

- READ: inspect the relevant existing structure and content using commands the user can run.
- DEVELOP: prepare the smallest complete change that satisfies the request.
- VALIDATE: include checks that verify the actual result.
- COMMIT: when completing a directory or repository workflow, include the user's configured `git gg` command at the end, after all changes and validation.
- Never claim that a command was executed by the assistant.
- Do not omit `git gg` from a completed directory workflow unless the user explicitly says otherwise.

### 5. Avoid unnecessary conversation loops

- Treat instructions already given in the current conversation and established project context as active constraints.
- Do not ask the user to repeat information already available.
- Do not ask multiple questions when one essential detail is missing.
- Do not provide generic progress messages instead of useful output.
- Deliver complete, directly usable commands and content whenever the task can reasonably be completed.
- Do not turn a straightforward file update into a prolonged discussion.
- If the user says "next", continue with the next logical unit under the established plan. Do not restart, redesign, or ask what they mean when the context makes it clear.

### 6. User instructions take precedence over assistant assumptions

- Do exactly what the user requested.
- Do not substitute a different workflow because it seems more convenient.
- Do not add unsolicited structures, files, categories, or features.
- When the user corrects an instruction, apply that correction consistently in subsequent work and conversations.
- The purpose of this protocol is to prevent repeated instruction failures and unnecessary back-and-forth.

### 7. Git repository file hygiene

- Never create `.bak`, `.backup`, `.old`, or other backup files inside a Git repository.
- Git already provides version history and rollback.
- Do not create backup copies unless the user explicitly requests them.
- Never commit temporary files, backup files, or generated clutter.
- Before committing, inspect the changed-file list and ensure only intended files are included.
