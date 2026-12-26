# Video Technical Delivery Profiles

## Purpose

Define how video export and delivery profiles are specified, validated, maintained, and selected for production destinations.

## Source of Authority

Shared Production Standards owns the technical specification framework.

Video identifies its production and delivery requirements and maintains the relationship between video deliverables and approved technical profiles.

Destination-specific requirements must be verified against current official platform documentation before a profile is approved.

## Profile Requirements

Each approved profile must specify:

- Profile identifier and version.
- Intended destination and use.
- Container.
- Video codec.
- Audio codec.
- Resolution.
- Aspect ratio.
- Frame rate.
- Scan type, where applicable.
- Video bitrate or encoding mode.
- Audio sample rate and bitrate.
- Color space and transfer characteristics.
- Maximum duration and file size, where applicable.
- Caption and subtitle requirements.
- Thumbnail requirements.
- Relevant platform restrictions.
- Validation procedure.
- Verification source and date.

## Profile Status

Profiles must be marked as one of:

- Draft: requirements are being collected.
- Verified: requirements have been checked against authoritative destination documentation.
- Approved: profile is authorized for production delivery.
- Deprecated: profile must no longer be selected for new deliveries.

Do not invent or assume destination specifications. An unverified value must remain explicitly unverified.

## Export Validation

Before delivery, verify the exported file against its selected profile.

Check playback, image integrity, audio integrity, duration, dimensions, frame rate, encoding properties, file size, and required accessibility assets.

Record validation results and exceptions.

## Versioning and Maintenance

Assign each profile a version and review it when destination requirements change.

Preserve the previous version and document changes, verification sources, and approval.

## Profile Inventory

Maintain a separate profile record for each required destination and delivery type. Do not treat one generic export preset as universally suitable for every platform.
