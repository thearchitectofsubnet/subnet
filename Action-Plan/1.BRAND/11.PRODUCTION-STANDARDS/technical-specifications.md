# SUBNET Technical Specifications

## 1. Purpose

This document defines how technical requirements are established, documented, maintained and applied across SUBNET production.

Technical specifications describe measurable requirements and compatibility conditions necessary to create, process, preserve and deliver production outputs.

Their purpose is to make production technically reliable without imposing identical technical configurations on different media, tools or distribution environments.

This document establishes the shared framework for technical specifications. It does not attempt to define every technical value or platform requirement in advance.

## 2. Scope

Technical specifications may cover:

- Image dimensions and resolution.
- Aspect ratios.
- Color spaces and color profiles.
- Image formats and compression.
- Video dimensions and frame rates.
- Video codecs and encoding.
- Audio formats and encoding.
- Sample rates and bit depths.
- Loudness and audio levels.
- Typography and font requirements.
- Document formats and page dimensions.
- File naming and packaging.
- Software and hardware compatibility.
- Storage and preservation formats.
- Platform-specific delivery requirements.
- Accessibility requirements.
- Technical quality and validation criteria.

Specifications should be created according to actual production requirements.

## 3. Technical Specification Principles

### 3.1 Purpose-Driven Requirements

Every technical requirement should serve a defined purpose.

Do not establish technical values simply because they are common, familiar or available in a particular tool.

### 3.2 Medium Independence

Different production categories have different technical requirements.

Text, static visuals, stories, video, audio and documents must maintain their own appropriate technical specifications.

Shared principles should not force unrelated media into identical configurations.

### 3.3 Compatibility

Specifications must account for the environments in which an output will be created, processed, displayed, distributed or preserved.

A technically valid file is not necessarily compatible with every application or platform.

### 3.4 Measurability

Where possible, requirements should be expressed through measurable values, supported formats, defined ranges or explicit compatibility conditions.

Avoid ambiguous requirements such as high quality, suitable resolution or good audio without defining what they mean in the relevant context.

### 3.5 Traceability

Important specifications should identify their source and the context in which they apply.

This makes it possible to review, verify and update requirements when their source changes.

### 3.6 Adaptability

Technical requirements must evolve as production tools, platforms, standards and distribution methods change.

Do not preserve outdated specifications merely because they were previously used.

## 4. Specification Categories

Technical specifications should be organized according to their application.

### 4.1 Shared Technical Requirements

Requirements applicable across multiple production categories.

Examples include:

- File integrity.
- Naming conventions where shared.
- Source preservation.
- Version identification.
- General compatibility documentation.
- Delivery and archival principles.

### 4.2 Medium-Specific Requirements

Requirements belonging to an individual production medium.

Examples include:

- Image resolution and color profiles.
- Video encoding and frame rates.
- Audio sample rates and loudness.
- Document page dimensions and typography.
- Story-specific display or interaction requirements.

### 4.3 Format-Specific Requirements

Requirements associated with a particular output format.

Examples include:

- File extensions.
- Container formats.
- Encoding parameters.
- Compression settings.
- Embedded metadata.
- Supported feature limitations.

### 4.4 Platform-Specific Requirements

Requirements imposed by a distribution platform or external service.

These may include:

- Supported dimensions.
- Maximum file sizes.
- Duration restrictions.
- Accepted codecs.
- Audio requirements.
- Thumbnail specifications.
- Metadata requirements.
- Accessibility requirements.

Platform-specific requirements must not automatically become general SUBNET production standards.

### 4.5 Environment-Specific Requirements

Requirements associated with particular production environments.

Examples include:

- Software compatibility.
- Hardware capabilities.
- Plugin dependencies.
- Operating system requirements.
- Rendering configurations.
- Required libraries or codecs.

## 5. Specification Structure

A technical specification should contain enough information to be understood, implemented and verified.

Where relevant, record:

- Specification name.
- Purpose.
- Applicable production category.
- Applicable output or format.
- Requirement.
- Required value or permitted range.
- Unit of measurement.
- Source or authority.
- Applicable software or platform version.
- Date verified.
- Current status.
- Validation method.
- Known limitations.
- Related specifications.

Not every specification requires every field.

Documentation should reflect the complexity and importance of the requirement.

## 6. Sources of Technical Requirements

Technical requirements may originate from different sources.

### 6.1 Official Standards

Published technical standards and formal specifications.

### 6.2 Platform Documentation

Official requirements published by distribution platforms and external services.

### 6.3 Software Documentation

Requirements and supported capabilities documented by the software used in production.

### 6.4 Hardware Documentation

Technical limitations and capabilities documented by production hardware manufacturers.

### 6.5 SUBNET Production Decisions

Requirements established internally through testing, production experience or deliberate technical decisions.

### 6.6 Practical Testing

Requirements verified through actual production, export, playback, transfer or distribution tests.

The source of a requirement should be distinguishable from SUBNET's decision to adopt it.

A platform recommendation, for example, is not automatically an internal brand requirement.

## 7. Requirement Status

Technical specifications should distinguish between established requirements and information that remains uncertain.

### Proposed

A requirement has been suggested but has not been approved.

### Experimental

A requirement is being evaluated through testing.

### Verified

A requirement has been checked against its stated source or tested in its intended environment.

### Approved

A requirement has been accepted for its defined application.

### Deprecated

A requirement should no longer be used for new production but may remain relevant to existing work.

### Archived

A requirement is retained for historical or reference purposes.

Verification and approval are different:

A requirement may be verified as accurate information without being adopted as a SUBNET production requirement.

## 8. Technical Values and Units

Technical values should be recorded precisely.

Where applicable:

- Include the unit of measurement.
- Distinguish between required values and permitted ranges.
- Identify whether values are minimums, maximums, targets or recommendations.
- Distinguish between decimal and binary units where relevant.
- Identify rounding or tolerance conditions when they matter.
- Avoid relying on unexplained abbreviations.
- Preserve the original terminology used by authoritative sources when necessary.

A specification should not leave important technical interpretation to guesswork.

## 9. Format and Encoding Requirements

Format specifications should identify the actual file characteristics required by their intended application.

Depending on the medium, these may include:

- File extension.
- Container.
- Codec.
- Compression.
- Bitrate.
- Resolution.
- Color information.
- Audio encoding.
- Metadata.
- Embedded resources.
- Transparency support.
- Compatibility limitations.

File extensions alone are not sufficient to establish complete technical compatibility.

Where different encoding configurations serve different purposes, document them separately.

## 10. Software and Hardware Compatibility

Specifications should identify relevant dependencies when compatibility could affect production.

Consider:

- Application name.
- Application version.
- Operating system.
- Hardware requirements.
- Plugins and extensions.
- Supported formats.
- Required codecs.
- External libraries.
- Rendering capabilities.
- Known incompatibilities.

Avoid making a specification dependent on a single tool unless the intended workflow genuinely requires it.

Where possible, maintain alternatives or migration paths.

## 11. Platform Requirements

Platform requirements must be treated as externally governed and potentially changeable.

When documenting them:

1. Identify the platform.
2. Identify the specific feature or destination.
3. Consult its official technical documentation.
4. Record the applicable requirement.
5. Record the source and verification date.
6. Identify relevant version or regional limitations.
7. Test the output where practical.
8. Revisit the requirement when the platform changes.

Do not assume that one platform's requirements apply to another.

Do not assume that a requirement for one publishing format applies to every format supported by that platform.

## 12. Technical Validation

Specifications should have a corresponding validation method where practical.

Validation may include:

- Inspecting file properties.
- Checking dimensions and duration.
- Verifying codecs and encoding parameters.
- Testing playback.
- Checking audio levels.
- Confirming font availability.
- Opening files in supported applications.
- Inspecting embedded metadata.
- Testing platform uploads.
- Checking file integrity.
- Reviewing rendering or export results.

Validation should reflect the actual requirement.

A file passing one technical check does not establish that it satisfies every other requirement.

## 13. Technical Profiles and Presets

Frequently reused combinations of technical settings may be documented as profiles or presets.

Examples include:

- Video export profiles.
- Audio delivery profiles.
- Image export configurations.
- Document output configurations.
- Software project presets.

Each profile should identify:

- Intended application.
- Associated specification.
- Required settings.
- Dependencies.
- Applicable software version.
- Current status.

Profiles should be maintained separately when their purposes or technical requirements differ.

A preset is an implementation of a specification, not a replacement for documenting the requirement itself.

## 14. Changes and Versioning

Technical specifications should be updated when their sources, environments or intended applications change.

Meaningful changes should be traceable.

Where relevant, preserve:

- Previous values.
- Updated values.
- Reason for the change.
- Source of the new requirement.
- Date of verification.
- Affected production categories.
- Compatibility implications.

Do not silently replace requirements that existing production projects depend on.

When a change could affect existing work, identify the affected outputs and determine whether migration is necessary.

## 15. Exceptions and Alternative Configurations

Not every production must use the default technical configuration.

Exceptions may be necessary because of:

- Creative requirements.
- Distribution constraints.
- Legacy compatibility.
- Hardware limitations.
- Software limitations.
- Accessibility requirements.
- Specialized production environments.
- Experimental formats.

An exception should identify why the standard configuration is unsuitable and what alternative is being used.

An exception for one production does not automatically establish a new universal requirement.

## 16. Documentation Organization

Technical specifications should be organized so that requirements can be located without searching through unrelated production documents.

Shared requirements belong in the shared technical specification infrastructure.

Medium-specific requirements should be grouped according to their production category.

Platform-specific requirements should remain identifiable by their destination.

Where multiple documents depend on the same requirement, reference its authoritative specification instead of duplicating its values.

The directory structure should evolve according to the actual volume and complexity of documented requirements.

## 17. Relationship with Other Production Standards

Technical specifications have a defined responsibility within the shared production system.

- Production architecture defines the overall system.
- Production workflow defines the operational process.
- Brand consistency defines how brand identity is maintained.
- Asset management defines how production resources are organized.
- Template management defines how reusable production structures are maintained.
- Technical specifications define measurable technical requirements.
- Specialized production documentation defines how those requirements are applied within individual media.

Technical specifications should support production rather than replace creative direction or production methodology.

## 18. Evolution

Technical requirements will change as software, hardware, formats, standards and distribution environments evolve.

The specification system must support these changes without requiring the entire production architecture to be rewritten.

New requirements should be introduced when a real need exists.

Existing requirements should be reviewed when their sources become outdated or their intended applications change.

Technical documentation should remain accurate, traceable and useful.

## 19. Core Principle

**Define the requirement. Identify its source. Verify its application. Preserve compatibility. Update when reality changes.**
