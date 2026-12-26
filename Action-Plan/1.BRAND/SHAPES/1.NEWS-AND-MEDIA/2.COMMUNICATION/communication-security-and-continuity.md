# Communication Security and Continuity

## 1. Purpose

This document defines the security and continuity requirements for communication accounts and platforms.

It aims to protect account ownership, prevent unauthorized access, preserve recoverability and maintain communication operations when devices, people or external services change.

## 2. Security Responsibilities

Every active communication account must have:

- An identifiable owner.
- A responsible administrator.
- Appropriate authentication.
- A known recovery method.
- Controlled access.
- A documented operational purpose.

Security responsibilities apply to public-facing, administrative and operational accounts.

## 3. Authentication

Use the strongest authentication methods supported by each service and appropriate to the account's risk.

Security practices should include:

- Unique passwords.
- A reputable password manager.
- Multi-factor authentication where available.
- Passkeys or hardware security keys where supported and appropriate.
- Secure handling of recovery codes.
- Review of active sessions and connected devices.
- Removal of obsolete authentication methods.

Do not reuse passwords between accounts.

Do not place passwords, authentication tokens, private keys or recovery codes in ordinary Markdown files, source repositories or public documentation.

## 4. Account Recovery

Recovery must not depend entirely on one device or one person.

For each important account, document the recovery method and the secure location of the relevant recovery material.

Consider:

- Recovery email access.
- Recovery phone access.
- Backup authentication methods.
- Recovery codes.
- Administrative ownership.
- Provider-specific recovery procedures.
- Access to the devices or credentials required for recovery.

Recovery arrangements must be tested where the service permits safe verification.

## 5. Access Control

Access should be limited to people who require it for a defined responsibility.

Use separate personal accounts and delegated roles where a platform supports them.

Avoid sharing a single login among multiple people when individual access can be provided.

Review access when:

- A person changes responsibilities.
- A contributor leaves.
- A device is lost or replaced.
- An account is transferred.
- Suspicious activity is detected.
- A platform changes its access model.

Remove access that is no longer required.

## 6. Device Security

Devices used for communication operations should be protected as part of the account security system.

Relevant measures include:

- Device authentication and screen locking.
- Current security updates.
- Application and permission review.
- Encryption where supported.
- Secure device backup.
- Separation of unrelated operational environments where practical.
- Remote locking or wiping capabilities where appropriate.
- Secure handling before repair, transfer or disposal.

A lost device must not automatically mean loss of account ownership or recovery capability.

## 7. Operational Separation

Where distinct projects or account clusters have materially different security requirements, separate their working environments.

This may involve dedicated devices, separate user profiles, isolated application environments or other suitable controls.

The choice should reflect actual risk and available resources.

Physical device separation can reduce accidental account mixing, but it does not replace strong authentication, access control or recovery planning.

## 8. Incident Response

A suspected compromise, unauthorized login, lost device or exposed credential should trigger a controlled response.

The response should include:

1. Identify the affected account, device or service.
2. Protect remaining access and administrative ownership.
3. Revoke suspicious sessions and tokens where possible.
4. Change affected credentials through a trusted device.
5. Review recovery methods and authentication settings.
6. Check for unauthorized changes or connected applications.
7. Restore access through the provider's official recovery process if necessary.
8. Document the incident and corrective measures.
9. Review related accounts for shared exposure.

The response should prioritize containment and recovery before returning to normal operations.

## 9. Continuity

Communication operations should remain recoverable when:

- A device becomes unavailable.
- An administrator is unavailable.
- A contributor leaves.
- A platform restricts or suspends an account.
- An email provider becomes inaccessible.
- A service changes its policies or technical requirements.

Important accounts should have more than one viable recovery path where supported.

Critical communication relationships should not rely exclusively on a single external platform.

## 10. Security Documentation

Documentation may record:

- Account owner.
- Responsible administrator.
- Security status.
- Authentication method category.
- Recovery procedure reference.
- Secure storage reference.
- Last review date.
- Relevant incidents and corrective actions.

It must not contain the secrets themselves.

## 11. Review

Security arrangements should be reviewed when accounts are created, when responsibilities change and after relevant incidents.

High-impact accounts should receive periodic review even when no changes have occurred.

## 12. Core Principle

**Protect account ownership, restrict access, preserve independent recovery and ensure that communication operations can survive the loss of a device, person or service.**
