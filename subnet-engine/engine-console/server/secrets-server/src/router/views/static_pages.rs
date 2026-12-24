use std::sync::Arc;

use axum::extract::State;

use crate::app_state::AppState;
use crate::html_templates::{
    docs::DocsSecretsHtml,
    integrations::IntegrationsHtml,
    legal::{PrivacyHtml, TermsHtml},
    seo::SeoMeta,
};

pub async fn integrations(State(app_state): State<Arc<AppState>>) -> IntegrationsHtml {
    let seo = SeoMeta::new(
        app_state.url(),
        "/integrations",
        "Integrations — Secrets",
        "Integrate Secrets with Slack, Discord, Raycast, AI coding agents like Claude Code and Cursor, and Microsoft Teams. Share encrypted, self-destructing secrets directly from your favorite tools.",
    );
    IntegrationsHtml { seo }
}

pub async fn docs_secrets(State(app_state): State<Arc<AppState>>) -> DocsSecretsHtml {
    let seo = SeoMeta::new(
        app_state.url(),
        "/docs/secrets",
        "secrets CLI Docs — Secrets",
        "Documentation for secrets: a zero-knowledge .env secret manager. Push, pull and run with encrypted secrets from the command line or your AI coding agent. No signup required.",
    );
    DocsSecretsHtml { seo }
}

pub async fn privacy(State(app_state): State<Arc<AppState>>) -> PrivacyHtml {
    let seo = SeoMeta::new(
        app_state.url(),
        "/privacy",
        "Privacy Policy — Secrets",
        "Secrets's privacy policy. We collect minimal data — your secrets are end-to-end encrypted and automatically deleted after expiration or first retrieval.",
    );
    PrivacyHtml { seo }
}

pub async fn terms(State(app_state): State<Arc<AppState>>) -> TermsHtml {
    let seo = SeoMeta::new(
        app_state.url(),
        "/terms",
        "Terms of Service — Secrets",
        "Secrets's terms of service. Read about acceptable use, data handling, and the rules for using this encrypted secret-sharing service.",
    );
    TermsHtml { seo }
}
