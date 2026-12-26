# Web Infrastructure and Deployment

## 1. Purpose

This document defines the infrastructure required to operate, deploy and maintain owned websites and web services.

It establishes the responsibilities and technical areas that must be considered without prematurely selecting providers or technologies.

## 2. Infrastructure Responsibilities

Web infrastructure supports:

- Website delivery.
- Application execution.
- Content management.
- Data storage.
- Databases.
- Media storage and delivery.
- Deployment.
- Backups and restoration.
- Security.
- Monitoring.
- Maintenance.

Each component should have a defined purpose and operational owner.

## 3. Hosting Architecture

Hosting may use different models depending on requirements.

Potential approaches include:

- Shared hosting.
- Virtual private servers.
- Dedicated servers.
- Managed hosting.
- Cloud infrastructure.
- Static site hosting.
- Self-hosted infrastructure.
- Hybrid arrangements.

Selection should consider control, reliability, cost, maintenance, security, portability and available operational capacity.

No hosting model is universally required.

## 4. Application and Software Components

A website may depend on several components:

- Web server or reverse proxy.
- Application runtime.
- Content management system.
- Database.
- Search service.
- Cache.
- Object or file storage.
- Media processing.
- Authentication.
- External APIs.
- Monitoring and logging.

Document components when they become part of the actual implementation.

Avoid adding services without a clear functional requirement.

## 5. Environment Separation

Where appropriate, separate environments for:

- Development.
- Testing or staging.
- Production.

Development and testing changes should not unintentionally affect the public website.

Environment separation should reflect the complexity and risk of the property.

Small static properties may not require a large multi-environment architecture.

## 6. Deployment

A deployment process should define:

- Source of truth for website files and configuration.
- Build or preparation process.
- Deployment method.
- Required permissions.
- Environment configuration.
- Database migration requirements.
- Verification steps.
- Rollback or recovery procedure.
- Deployment record.

Production changes should be traceable.

Where practical, use repeatable deployment procedures rather than undocumented manual changes.

## 7. Configuration and Secrets

Configuration should be separated from application source where appropriate.

Sensitive values must not be committed to public repositories.

Examples include:

- Database credentials.
- API keys.
- Private tokens.
- Signing keys.
- Authentication secrets.
- Provider credentials.

Use secure secret-management mechanisms appropriate to the infrastructure.

## 8. Storage and Databases

Document storage responsibilities and dependencies.

Consider:

- Database ownership.
- Media and file storage.
- Storage capacity.
- Retention.
- Backup frequency.
- Restore procedures.
- Data portability.
- Migration.
- Integrity verification.

Important publication content should remain recoverable independently of the hosting provider where practical.

## 9. Backups and Recovery

Backup arrangements should cover the components necessary to restore the property.

This may include:

- Website source and configuration.
- Databases.
- Uploaded media.
- Content repositories.
- Required deployment information.
- Relevant infrastructure configuration.

A backup is not proven reliable merely because it exists.

Restoration should be tested periodically according to the importance of the property.

## 10. Security and Availability

Infrastructure operations should consider:

- Software updates.
- Access control.
- Network exposure.
- TLS and secure transport.
- Application security.
- Database security.
- Dependency vulnerabilities.
- Abuse and automated traffic.
- Availability monitoring.
- Error reporting.
- Incident response.

Security requirements should reflect the actual exposure and sensitivity of each property.

## 11. Performance

Performance should be evaluated across:

- Server response.
- Page loading.
- Media delivery.
- Database operations.
- Caching.
- Resource size.
- Mobile networks.
- Geographic distribution where relevant.

Optimization should improve actual user experience without introducing unjustified infrastructure complexity.

## 12. Portability and Migration

Infrastructure should be documented sufficiently to support migration.

Record:

- Hosting dependencies.
- Software requirements.
- Data formats.
- Deployment process.
- Domain and DNS dependencies.
- External service dependencies.
- Backup and export procedures.

Avoid unnecessary lock-in when a portable alternative provides comparable value.

## 13. Core Principle

**Build infrastructure that is secure, recoverable, maintainable and proportionate to the actual requirements of each owned digital property.**
