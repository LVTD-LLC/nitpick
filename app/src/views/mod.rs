//! HTML templates (maud, compile-time checked). `layout` wraps every page.

pub mod attribution;
pub use attribution::GENERATOR;
#[cfg(feature = "auth")]
pub mod admin;
#[cfg(feature = "api")]
pub mod api_docs;
#[cfg(feature = "blog")]
pub mod blog;
pub mod company;
#[cfg(feature = "docs")]
pub mod docs;
pub mod legal;
#[cfg(feature = "api")]
pub mod oauth_server;
pub mod pages;
#[cfg(feature = "auth")]
pub mod settings;
pub mod tools;
#[cfg(feature = "auth")]
pub mod two_factor;

use crate::AppState;
use app_auth::User;
use maud::{DOCTYPE, Markup, PreEscaped, html};

pub const SITE_NAME: &str = "Nitpick";
pub fn hosted_beta(state: &AppState) -> bool {
    cfg!(feature = "auth") && state.cfg.site_url.trim_end_matches('/') == "https://nitpick.sh"
}

pub const HOME_TITLE: &str = "AI code review for GitHub pull requests";
/// Search and link-preview summary for pages that do not pass their own description.
pub const SITE_DESCRIPTION: &str =
    "AI code review for GitHub pull requests. Get a merge safety score and fixes on the lines that matter.";
/// Alt text for `assets/og-image.png`; update both together (see app/og-image/).
const OG_IMAGE_ALT: &str = "AI code review for GitHub pull requests.";

/// `08 Oct 2026`, for account and key listings.
pub fn short_date(t: time::OffsetDateTime) -> String {
    t.format(time::macros::format_description!("[day] [month repr:short] [year]")).unwrap_or_default()
}

pub struct Page<'a> {
    pub title: &'a str,
    /// Path (starting with `/`) used for the canonical URL; empty to omit.
    pub path: &'a str,
    pub user: Option<&'a User>,
    pub body: Markup,
}

pub fn layout(state: &AppState, page: Page<'_>) -> Markup {
    layout_with_metadata(state, page, None, None)
}

/// Pages may pass their own description (else `SITE_DESCRIPTION`); blog posts add article metadata.
pub fn layout_with_metadata(
    state: &AppState,
    page: Page<'_>,
    description: Option<&str>,
    article: Option<(&str, time::Date, time::Date)>,
) -> Markup {
    let full_title = if page.path == "/" {
        format!("{SITE_NAME} — {}", page.title)
    } else {
        format!("{} — {SITE_NAME}", page.title)
    };
    let description = description
        .or_else(|| {
            legal::PAGES
                .iter()
                .chain(company::PAGES)
                .chain(tools::PAGES)
                .find(|entry| entry.0 == page.path)
                .map(|entry| entry.2)
        })
        .unwrap_or(SITE_DESCRIPTION);
    let site_url = state.cfg.site_url.trim_end_matches('/');
    let (image, image_alt) = og_image(state, page.path);
    let structured_data = state.structured_data.get(page.path);
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                meta name="generator" content=(GENERATOR);
                title { (full_title) }
                meta name="robots" content=(if structured_data.is_some() { "index, follow, max-image-preview:large" } else { "noindex, follow" });
                @if let Some(data) = structured_data {
                    (data)
                }
                @if !page.path.is_empty() {
                    link rel="canonical" href={ (site_url) (page.path) };
                }
                meta name="description" content=(description);
                meta property="og:title" content=(full_title);
                meta property="og:description" content=(description);
                meta property="og:site_name" content=(SITE_NAME);
                @if !page.path.is_empty() {
                    meta property="og:url" content={ (site_url) (page.path) };
                }
                meta property="og:type" content=(if article.is_some() { "article" } else { "website" });
                // Public pages use generated cards; unregistered pages fall back to og-image.png.
                meta property="og:image" content={ (site_url) (image) };
                meta property="og:image:type" content="image/png";
                meta property="og:image:width" content="1200";
                meta property="og:image:height" content="630";
                meta property="og:image:alt" content=(image_alt);
                meta name="twitter:card" content="summary_large_image";
                meta name="twitter:title" content=(full_title);
                meta name="twitter:description" content=(description);
                meta name="twitter:image" content={ (site_url) (image) };
                meta name="twitter:image:alt" content=(image_alt);
                @if let Some((author, published, modified)) = article {
                    meta name="author" content=(author);
                    meta property="article:published_time" content={ (published) "T00:00:00Z" };
                    @if modified != published {
                        meta property="article:modified_time" content={ (modified) "T00:00:00Z" };
                    }
                }
                @if cfg!(feature = "blog") {
                    link rel="alternate" type="application/rss+xml" title={ (SITE_NAME) " Blog" } href="/blog/rss.xml";
                }
                link rel="icon" href=(state.asset_url("favicon.png")) type="image/png";
                link rel="preload" href="/assets/fonts/instrument-sans.woff2" as="font" type="font/woff2" crossorigin;
                link rel="stylesheet" href=(state.asset_url("style.css"));
                // Apply the saved theme before first paint to avoid a flash.
                script { (PreEscaped(THEME_BOOT)) }
                (analytics_script(state, page.user))
                (sentry_script(state))
            }
            body {
                (navbar(state, &page))
                main class="container" { (page.body) }
                footer class="site-footer" {
                    div class="container footer-inner" {
                        span class="muted" {
                            "© " (time::OffsetDateTime::now_utc().year()) " " (legal::COMPANY) ". "
                            // Optional attribution: remove this link if you prefer.
                            a href=(attribution::URL) { (attribution::CREDIT) }
                        }
                        nav aria-label="Footer" {
                            @if cfg!(feature = "docs") { a class="muted" href="/docs" { "Docs" } }
                            @if cfg!(feature = "blog") {
                                a class="muted" href="/blog" { "Blog" }
                                a class="muted" href="/blog/rss.xml" { "RSS" }
                            }
                            a class="muted" href=(tools::CODEOWNERS_PATH) { "CODEOWNERS validator" }
                            a class="muted" href="/about" { "About" }
                            a class="muted" href="/contact" { "Contact" }
                            a class="muted" href="/terms" { "Terms" }
                            a class="muted" href="/privacy" { "Privacy" }
                            a class="muted" href="/healthz" { "Status" }
                        }
                    }
                }
                script { (PreEscaped(THEME_TOGGLE)) }
            }
        }
    }
}

/// The page's generated card when it has one, else the static default image.
fn og_image<'a>(state: &'a AppState, path: &str) -> (String, &'a str) {
    if let Some(card) = state.og.image(path) {
        return card;
    }
    (state.asset_url("og-image.png"), OG_IMAGE_ALT)
}

const THEME_BOOT: &str = r#"(function(){var t;try{t=localStorage.getItem('theme')}catch(e){}if(t==='dark'||(t==='system'&&matchMedia('(prefers-color-scheme: dark)').matches))document.documentElement.dataset.theme='dark';})();"#;

const THEME_TOGGLE: &str = r#"(function(){
var media=matchMedia('(prefers-color-scheme: dark)'),preference='light';
try{var saved=localStorage.getItem('theme');if(saved==='light'||saved==='dark'||saved==='system')preference=saved}catch(e){}
function apply(){document.documentElement.dataset.theme=preference==='system'?(media.matches?'dark':'light'):preference;document.querySelectorAll('[data-theme-value]').forEach(function(button){button.setAttribute('aria-pressed',String(button.dataset.themeValue===preference))})}
function choose(value){preference=value;try{localStorage.setItem('theme',value)}catch(e){}apply()}
document.querySelectorAll('[data-theme-value]').forEach(function(button){button.addEventListener('click',function(){choose(button.dataset.themeValue)})});
media.addEventListener('change',apply);apply();
document.addEventListener('keydown',function(e){if(e.key==='Escape')document.querySelectorAll('.account-menu[open]').forEach(function(menu){menu.removeAttribute('open');menu.querySelector('summary').focus()})});
document.addEventListener('click',function(e){document.querySelectorAll('.account-menu[open]').forEach(function(menu){if(!menu.contains(e.target))menu.removeAttribute('open')})});
})();"#;

pub fn theme_choices() -> Markup {
    html! {
        div class="theme-choices" role="group" aria-label="Color theme" {
            button type="button" data-theme-value="light" aria-pressed="true" { (sun_icon()) "Light" }
            button type="button" data-theme-value="dark" aria-pressed="false" { (moon_icon()) "Dark" }
            button type="button" data-theme-value="system" aria-pressed="false" {
                svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true" {
                    rect x="3" y="4" width="18" height="12" rx="2" {} path d="M8 20h8m-4-4v4" {}
                }
                "System"
            }
        }
    }
}

/// The uploaded picture when there is one, else the email's first letter.
#[cfg(feature = "auth")]
fn account_avatar(state: &AppState, user: &User) -> Markup {
    #[cfg(feature = "storage")]
    if let Some(key) = &user.avatar_key {
        return html! {
            img class="account-avatar" src=(crate::avatars::url(&state.storage, key)) alt="" width="30" height="30";
        };
    }
    let _ = state;
    html! { span class="account-avatar" aria-hidden="true" { (settings::initial(user)) } }
}

fn navbar(state: &AppState, page: &Page<'_>) -> Markup {
    // Setup adds repositories, so it belongs to the same entry as the list.
    #[cfg(feature = "api")]
    let agents_active = page.path == crate::reviews::AGENTS_PATH;
    #[cfg(not(feature = "api"))]
    let agents_active = false;
    let dashboard_active = page.path == "/dashboard" || (page.path == "/reviews" && !agents_active);
    let settings_active = page.path.starts_with("/settings");
    html! {
        header class=(if page.user.is_some() { "site-header nav-account" } else { "site-header" }) {
            div class="container header-inner" {
                a class="brand" href=(if page.user.is_some() { "/dashboard" } else { "/" }) { img class="brand-icon" src=(state.asset_url("logo.png")) alt="" width="32" height="32"; span { (SITE_NAME) } }
                @if page.user.is_some() {
                    nav class="primary-nav" aria-label="Main navigation" {
                        a class="nav-item" href="/dashboard" aria-current=[dashboard_active.then_some("page")] { (if cfg!(feature = "api") { "Repositories" } else { "Dashboard" }) }
                        @if cfg!(feature = "api") {
                            a class="nav-item" href="/reviews?tab=agents" aria-current=[agents_active.then_some("page")] { "Agent setup" }
                        }
                        a class="nav-item" href="/settings" aria-current=[settings_active.then_some("page")] { "Settings" }
                    }
                }
                div class="header-actions" {
                    @if cfg!(feature = "docs") {
                        nav class="resource-nav" aria-label="Resources" {
                            a class="nav-link" href="/docs" { "Docs" }
                        }
                    }
                    a class="github-link" href="https://github.com/LVTD-LLC/nitpick" aria-label="Nitpick on GitHub" title="Nitpick on GitHub" {
                        // Primer Octicons mark-github-16, see docs/octicons-license.txt.
                        svg viewBox="0 0 16 16" width="20" height="20" fill="currentColor" aria-hidden="true" {
                            path d="M6.766 11.328c-2.063-.25-3.516-1.734-3.516-3.656 0-.781.281-1.625.75-2.188-.203-.515-.172-1.609.063-2.062.625-.078 1.468.25 1.968.703.594-.187 1.219-.281 1.985-.281.765 0 1.39.094 1.953.265.484-.437 1.344-.765 1.969-.687.218.422.25 1.515.046 2.047.5.593.766 1.39.766 2.203 0 1.922-1.453 3.375-3.547 3.64.531.344.89 1.094.89 1.954v1.625c0 .468.391.734.86.547C13.781 14.359 16 11.53 16 8.03 16 3.61 12.406 0 7.984 0 3.563 0 0 3.61 0 8.031a7.88 7.88 0 0 0 5.172 7.422c.422.156.828-.125.828-.547v-1.25c-.219.094-.5.156-.75.156-1.031 0-1.64-.562-2.078-1.609-.172-.422-.36-.672-.719-.719-.187-.015-.25-.093-.25-.187 0-.188.313-.328.625-.328.453 0 .844.281 1.25.86.313.452.64.655 1.031.655s.641-.14 1-.5c.266-.265.47-.5.657-.656" {}
                        }
                    }
                    (account_actions(state, page))
                }
            }
        }
    }
}

/// The account menu when signed in, else sign-in and sign-up buttons.
#[cfg(feature = "auth")]
fn account_actions(state: &AppState, page: &Page<'_>) -> Markup {
    html! {
        @match page.user {
            Some(user) => {
                details class="account-menu" {
                    summary aria-label="Account menu" {
                        (account_avatar(state, user))
                        svg class="account-chevron" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" aria-hidden="true" { path d="m4 6 4 4 4-4" {} }
                    }
                    div class="account-dropdown" {
                        div class="account-identity" { span { "Signed in as" } strong { (user.email) } }
                        @if user.is_admin {
                            a href="/admin" aria-current=[(page.path == "/admin").then_some("page")] { "Admin panel" }
                        }
                        a href="/settings" { "Account settings" }
                        form method="post" action="/sign-out" { button type="submit" { "Sign out" } }
                    }
                }
            }
            None => {
                a class="btn" href="/sign-in" { "Sign in" }
                @if hosted_beta(state) {
                    @if page.path != "/waitlist" { a class="btn btn-primary" href="/waitlist" { "Join waitlist" } }
                } @else { a class="btn btn-primary" href="/sign-up" { "Get started" } }
            }
        }
    }
}

/// Without accounts there is nobody to sign in.
#[cfg(not(feature = "auth"))]
fn account_actions(_: &AppState, _: &Page<'_>) -> Markup {
    html! {}
}

pub fn sun_icon() -> Markup {
    html! { svg class="icon icon-sun" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true" { circle cx="12" cy="12" r="4" {} path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" {} } }
}
pub fn moon_icon() -> Markup {
    html! { svg class="icon icon-moon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" { path d="M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8z" {} } }
}

fn analytics_script(state: &AppState, user: Option<&User>) -> Markup {
    #[cfg(feature = "posthog-web")]
    if let Some(config) = &state.analytics {
        return html! {
            script defer src=(state.asset_url("analytics.js"))
                data-project-token=(config.project_token)
                data-api-host=(config.api_host) data-sdk-url=(config.sdk_url)
                data-web-analytics=(cfg!(feature = "posthog-web"))
                data-user-id=(user.map(|user| user.id.to_string()).unwrap_or_default()) {}
        };
    }
    let _ = (state, user);
    html! {}
}

fn sentry_script(state: &AppState) -> Markup {
    #[cfg(feature = "sentry")]
    if let Some(sentry) = &state.sentry {
        return html! {
            @for (name, value) in crate::sentry::trace_headers() {
                meta name=(name) content=(value);
            }
            script defer src=(state.asset_url("sentry.js"))
                data-errors=(cfg!(feature = "sentry-errors"))
                data-traces=(cfg!(feature = "sentry-traces"))
                data-logs=(cfg!(feature = "sentry-logs"))
                data-metrics=(cfg!(feature = "sentry-metrics"))
                data-replay=(cfg!(feature = "sentry-replay"))
                data-dsn=(sentry.dsn)
                data-environment=(sentry.environment)
                data-release=(crate::sentry::release())
                data-traces-rate=(sentry.traces_sample_rate)
                data-replay-rate=(sentry.replay_sample_rate)
                data-profile-rate=(sentry.profile_sample_rate) {}
        };
    }
    let _ = state;
    html! {}
}
