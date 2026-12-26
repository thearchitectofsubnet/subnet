# Domain and DNS Management

## 1. Purpose

This document defines how domains and DNS are organized and managed for News & Media and its projects.

Domains provide stable public addresses for owned websites and related digital services.

## 2. Domain Ownership

Every domain must have an identifiable owner within the SUBNET ecosystem.

The record should identify:

- Domain name.
- Organizational owner.
- Intended purpose.
- Registration provider.
- Registration date.
- Expiration and renewal date.
- Administrative contact.
- DNS management location.
- Current operational status.
- Related websites and services.

Domain ownership should not depend solely on the personal account or continued availability of one contributor.

## 3. Domain Classification

Domains may serve different purposes:

### 3.1 Main Domain

Represents a central identity or primary digital property.

### 3.2 Shape Domain

Represents an individual shape within SUBNET.

### 3.3 Publication Domain

Provides a dedicated address for an individual publication.

### 3.4 Supporting Domain

Serves a specialized project, service, campaign or other defined purpose.

### 3.5 Redirect Domain

Directs visitors from an additional or legacy domain to an authoritative destination.

Not every project requires a separate domain.

## 4. Naming and Selection

Domain selection should consider:

- Relationship with the owning identity.
- Clarity and memorability.
- Spelling and pronunciation.
- Availability.
- Suitable domain extensions.
- Long-term relevance.
- Legal and trademark considerations.
- Potential confusion with unrelated organizations.

A domain should remain useful beyond a temporary campaign or short-lived project when it represents a lasting identity.

## 5. Registration and Renewal

Domain registration must use an account and administrative arrangement controlled by the appropriate owner.

Maintain:

- Registration records.
- Renewal dates.
- Payment responsibility.
- Administrative access.
- Recovery arrangements.
- Ownership documentation.

Renewal should be monitored before expiration.

Critical domains should not depend on manual discovery of an imminent expiration.

## 6. DNS Management

DNS records connect domain names to the services that provide the corresponding digital properties.

DNS documentation should identify:

- Authoritative DNS provider.
- Nameserver configuration.
- Relevant record types.
- Record purpose.
- Target service.
- TTL where relevant.
- Verification status.
- Dependencies and affected properties.

Common record types may include:

- A and AAAA.
- CNAME.
- MX.
- TXT.
- NS.
- CAA.

The presence of a record should be justified by an actual service requirement.

Do not create speculative records without a defined purpose.

## 7. Email and Domain Boundaries

Email-related DNS records may be necessary for domains used by communication services.

Their configuration belongs in the domain's DNS record documentation.

Email accounts, aliases, providers and communication responsibilities remain under `2.COMMUNICATION/`.

## 8. Security and Access

Domain registrar and DNS administration are critical control points.

Protect them with:

- Strong unique authentication.
- Multi-factor authentication where available.
- Secure recovery arrangements.
- Restricted administrative access.
- Registrar lock or equivalent protection where appropriate.
- Review of nameserver and DNS changes.
- Renewal monitoring.

Sensitive credentials and recovery codes must not be stored in ordinary project documentation.

## 9. Migration and Continuity

Domain changes can affect websites, email, feeds and external references.

Before making significant changes:

1. Identify affected services.
2. Record current DNS configuration.
3. Confirm control over the destination.
4. Plan the transition.
5. Verify the new configuration.
6. Monitor affected services.
7. Preserve redirects where appropriate.
8. Update documentation.

Avoid unnecessary domain changes that damage continuity or established references.

## 10. Domain Lifecycle

Use clear states:

- Proposed.
- Under evaluation.
- Registered.
- Configured.
- Active.
- Redirecting.
- Retired.
- Expired.

Update records when the domain's owner, purpose or configuration changes.

## 11. Core Principle

**Domains must have clear ownership, secure administration, documented DNS and reliable renewal and continuity arrangements.**
