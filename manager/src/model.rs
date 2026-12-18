//! Portfolio content model + validation.
//!
//! Mirrors `shared/content-types.ts` and the validation rules in
//! `DASHBOARD.md` of the AL KHALIL portfolio repo. Pure logic only — no
//! browser dependencies — so `cargo test` runs it natively.

use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::{Deserialize, Serialize};

pub const TEAM_TRACKS: [&str; 2] = ["design", "frontend"];
pub const SERVICE_TRACKS: [&str; 3] = ["design", "frontend", "both"];
pub const PROJECT_CATEGORIES: [&str; 3] = ["uiux", "frontend", "product"];
pub const PROJECT_PLATFORMS: [&str; 5] = ["vue", "react", "react-native", "uiux", "other"];

/// The repo's real `src/data/content.json` at build time, embedded
/// directly from `../../src/data/content.json` so the seed can never go
/// stale and the first run works offline with real data.
pub const SEED_JSON: &str = include_str!("../../src/data/content.json");

fn is_none_or_empty(v: &Option<String>) -> bool {
    v.as_deref().map(str::trim).unwrap_or("").is_empty()
}
fn is_not_true(v: &Option<bool>) -> bool {
    *v != Some(true)
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SocialLinks {
    #[serde(skip_serializing_if = "is_none_or_empty")]
    pub linkedin: Option<String>,
    #[serde(skip_serializing_if = "is_none_or_empty")]
    pub github: Option<String>,
    #[serde(skip_serializing_if = "is_none_or_empty")]
    pub dribbble: Option<String>,
    #[serde(skip_serializing_if = "is_none_or_empty")]
    pub website: Option<String>,
    #[serde(skip_serializing_if = "is_none_or_empty")]
    pub x: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TeamMember {
    pub id: String,
    pub name: String,
    pub role: String,
    pub track: String,
    pub bio: String,
    pub location: String,
    #[serde(skip_serializing_if = "is_none_or_empty")]
    pub initials: Option<String>,
    #[serde(skip_serializing_if = "is_none_or_empty")]
    pub photo: Option<String>,
    pub skills: Vec<String>,
    pub hue: f64,
    pub socials: SocialLinks,
}
impl Default for TeamMember {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            role: String::new(),
            track: "design".into(),
            bio: String::new(),
            location: String::new(),
            initials: None,
            photo: None,
            skills: Vec::new(),
            hue: 258.0,
            socials: SocialLinks::default(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProjectMetric {
    pub value: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Project {
    pub slug: String,
    pub title: String,
    pub client: String,
    pub year: String,
    pub category: String,
    #[serde(skip_serializing_if = "is_none_or_empty")]
    pub platform: Option<String>,
    pub summary: String,
    pub cover: String,
    pub cover_alt: String,
    #[serde(skip_serializing_if = "is_none_or_empty")]
    pub live_url: Option<String>,
    #[serde(skip_serializing_if = "is_none_or_empty")]
    pub repo_url: Option<String>,
    pub tags: Vec<String>,
    #[serde(skip_serializing_if = "is_not_true")]
    pub featured: Option<bool>,
    pub services: Vec<String>,
    pub stack: Vec<String>,
    pub deliverables: Vec<String>,
    pub challenge: String,
    pub approach: String,
    pub outcome: String,
    pub metrics: Vec<ProjectMetric>,
}
impl Default for Project {
    fn default() -> Self {
        Self {
            slug: String::new(),
            title: String::new(),
            client: String::new(),
            year: String::new(),
            category: "uiux".into(),
            platform: None,
            summary: String::new(),
            cover: String::new(),
            cover_alt: String::new(),
            live_url: None,
            repo_url: None,
            tags: Vec::new(),
            featured: None,
            services: Vec::new(),
            stack: Vec::new(),
            deliverables: Vec::new(),
            challenge: String::new(),
            approach: String::new(),
            outcome: String::new(),
            metrics: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Service {
    pub icon: String,
    pub track: String,
    pub title: String,
    pub description: String,
    pub points: Vec<String>,
}
impl Default for Service {
    fn default() -> Self {
        Self {
            icon: "sparkles".into(),
            track: "both".into(),
            title: String::new(),
            description: String::new(),
            points: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Testimonial {
    pub quote: String,
    pub name: String,
    pub role: String,
    pub company: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProcessStep {
    pub number: String,
    pub title: String,
    pub description: String,
    pub duration: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SiteStat {
    pub value: String,
    pub label: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SiteSettings {
    pub name: String,
    pub suffix: String,
    pub tagline: String,
    pub hero_title_top: String,
    pub hero_title_accent: String,
    pub hero_title_bottom: String,
    pub hero_lead: String,
    pub email: String,
    pub phone: String,
    pub location: String,
    pub availability: String,
    pub stats: Vec<SiteStat>,
    pub clients: Vec<String>,
    pub marquee: Vec<String>,
    pub socials: SocialLinks,
}

/// Shape of `src/data/content.json` — everything the manager edits.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PortfolioContent {
    pub site: SiteSettings,
    pub services: Vec<Service>,
    pub process_steps: Vec<ProcessStep>,
    pub team_members: Vec<TeamMember>,
    pub projects: Vec<Project>,
    pub testimonials: Vec<Testimonial>,
}

pub const TOP_LEVEL_KEYS: [&str; 6] = [
    "site",
    "services",
    "processSteps",
    "teamMembers",
    "projects",
    "testimonials",
];

/// Parse + shape-check a content.json document. Structurally wrong files
/// (missing/unknown top-level keys, wrong types) are rejected with a
/// readable message, matching the old dashboard's import behaviour.
pub fn parse_content(text: &str) -> Result<PortfolioContent, String> {
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("Not valid JSON: {e}"))?;
    let obj = value
        .as_object()
        .ok_or_else(|| "content.json must be a JSON object.".to_string())?;
    for key in TOP_LEVEL_KEYS {
        if !obj.contains_key(key) {
            return Err(format!(
                "Missing top-level key \"{key}\". Expected: {}.",
                TOP_LEVEL_KEYS.join(", ")
            ));
        }
    }
    for key in obj.keys() {
        if !TOP_LEVEL_KEYS.contains(&key.as_str()) {
            return Err(format!(
                "Unknown top-level key \"{key}\". Expected only: {}.",
                TOP_LEVEL_KEYS.join(", ")
            ));
        }
    }
    let mut content: PortfolioContent = serde_json::from_value(value)
        .map_err(|e| format!("Content does not match the portfolio schema: {e}"))?;
    normalize(&mut content);
    Ok(content)
}

pub fn seed_content() -> PortfolioContent {
    parse_content(SEED_JSON).expect("embedded seed content.json must parse")
}

/// Pretty-printed JSON + trailing newline — exactly what gets committed.
pub fn to_pretty_json(content: &PortfolioContent) -> String {
    let mut normalized = content.clone();
    normalize(&mut normalized);
    let mut out = serde_json::to_string_pretty(&normalized).unwrap_or_else(|_| "{}".into());
    out.push('\n');
    out
}

fn clean_list(list: &mut Vec<String>) {
    list.retain(|s| !s.trim().is_empty());
    for s in list.iter_mut() {
        *s = s.trim().to_string();
    }
}
fn clean_opt(v: &mut Option<String>) {
    match v {
        Some(s) if s.trim().is_empty() => *v = None,
        Some(s) => *s = s.trim().to_string(),
        None => {}
    }
}
fn clean_socials(s: &mut SocialLinks) {
    clean_opt(&mut s.linkedin);
    clean_opt(&mut s.github);
    clean_opt(&mut s.dribbble);
    clean_opt(&mut s.website);
    clean_opt(&mut s.x);
}

/// Drop empty optional strings, trim list entries, drop empty list items —
/// the same normalisation the old dashboard applied on load/import/save.
pub fn normalize(content: &mut PortfolioContent) {
    clean_list(&mut content.site.clients);
    clean_list(&mut content.site.marquee);
    clean_socials(&mut content.site.socials);
    for svc in &mut content.services {
        clean_list(&mut svc.points);
    }
    for member in &mut content.team_members {
        clean_opt(&mut member.initials);
        clean_opt(&mut member.photo);
        clean_list(&mut member.skills);
        clean_socials(&mut member.socials);
    }
    for project in &mut content.projects {
        clean_opt(&mut project.platform);
        clean_opt(&mut project.live_url);
        clean_opt(&mut project.repo_url);
        if project.featured != Some(true) {
            project.featured = None;
        }
        clean_list(&mut project.tags);
        clean_list(&mut project.services);
        clean_list(&mut project.stack);
        clean_list(&mut project.deliverables);
    }
}

/// "Lumen Bank — Mobile App!" -> "lumen-bank-mobile-app"
pub fn slugify(input: &str) -> String {
    let mut out = String::new();
    let mut last_dash = true; // suppress leading dash
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    out.trim_end_matches('-').to_string()
}

/// Make `base` unique against `taken` by appending -2, -3, …
pub fn unique_slug(base: &str, taken: &[String]) -> String {
    let base = if base.is_empty() { "item" } else { base };
    if !taken.iter().any(|t| t == base) {
        return base.to_string();
    }
    for n in 2..10_000 {
        let candidate = format!("{base}-{n}");
        if !taken.iter().any(|t| t == &candidate) {
            return candidate;
        }
    }
    format!("{base}-copy")
}

pub fn is_kebab_case(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && !s.ends_with('-')
        && !s.contains("--")
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

pub fn looks_like_email(s: &str) -> bool {
    let s = s.trim();
    let mut parts = s.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    !local.is_empty()
        && !local.contains(char::is_whitespace)
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains(char::is_whitespace)
        && domain.rsplit('.').next().map(|t| t.len() >= 2).unwrap_or(false)
}

pub fn is_http_url(s: &str) -> bool {
    let s = s.trim();
    let rest = s
        .strip_prefix("https://")
        .or_else(|| s.strip_prefix("http://"));
    match rest {
        Some(host) => {
            let host = host.split(['/', '?', '#']).next().unwrap_or("");
            !host.is_empty()
                && !host.contains(char::is_whitespace)
                && (host.contains('.') || host.starts_with("localhost"))
        }
        None => false,
    }
}

/// GitHub Contents API returns base64 with embedded newlines.
pub fn decode_base64_text(encoded: &str) -> Result<String, String> {
    let cleaned: String = encoded.chars().filter(|c| !c.is_whitespace()).collect();
    let bytes = STANDARD
        .decode(cleaned.as_bytes())
        .map_err(|e| format!("Could not base64-decode the file from GitHub: {e}"))?;
    String::from_utf8(bytes).map_err(|e| format!("File from GitHub is not valid UTF-8: {e}"))
}

pub fn encode_base64(bytes: &[u8]) -> String {
    STANDARD.encode(bytes)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Issue {
    pub section: &'static str,
    pub message: String,
    pub warning: bool,
}

fn err(section: &'static str, message: String) -> Issue {
    Issue { section, message, warning: false }
}
fn warn(section: &'static str, message: String) -> Issue {
    Issue { section, message, warning: true }
}
fn required(issues: &mut Vec<Issue>, section: &'static str, label: &str, value: &str) {
    if value.trim().is_empty() {
        issues.push(err(section, format!("{label} is required.")));
    }
}
fn check_url(issues: &mut Vec<Issue>, section: &'static str, label: &str, value: &Option<String>) {
    if let Some(v) = value {
        if !v.trim().is_empty() && !is_http_url(v) {
            issues.push(err(
                section,
                format!("{label} must be a valid http(s) URL (got \"{v}\")."),
            ));
        }
    }
}
fn check_socials(issues: &mut Vec<Issue>, section: &'static str, who: &str, s: &SocialLinks) {
    check_url(issues, section, &format!("{who} LinkedIn"), &s.linkedin);
    check_url(issues, section, &format!("{who} GitHub"), &s.github);
    check_url(issues, section, &format!("{who} Dribbble"), &s.dribbble);
    check_url(issues, section, &format!("{who} website"), &s.website);
    check_url(issues, section, &format!("{who} X"), &s.x);
}

/// Validation mirroring DASHBOARD.md. Errors block publishing; warnings don't.
pub fn validate(content: &PortfolioContent) -> Vec<Issue> {
    let mut issues = Vec::new();
    let site = &content.site;

    // ---- Site ----
    required(&mut issues, "Site", "Site name", &site.name);
    required(&mut issues, "Site", "Site suffix", &site.suffix);
    required(&mut issues, "Site", "Tagline", &site.tagline);
    required(&mut issues, "Site", "Hero title (top line)", &site.hero_title_top);
    required(&mut issues, "Site", "Hero title (accent)", &site.hero_title_accent);
    required(&mut issues, "Site", "Hero title (bottom line)", &site.hero_title_bottom);
    required(&mut issues, "Site", "Hero lead", &site.hero_lead);
    required(&mut issues, "Site", "Contact email", &site.email);
    if !site.email.trim().is_empty() && !looks_like_email(&site.email) {
        issues.push(err("Site", format!("Contact email \"{}\" doesn't look like an email address.", site.email)));
    }
    required(&mut issues, "Site", "Location", &site.location);
    required(&mut issues, "Site", "Availability", &site.availability);
    if site.phone.trim().is_empty() {
        issues.push(warn("Site", "No phone number set.".into()));
    }
    for (i, stat) in site.stats.iter().enumerate() {
        required(&mut issues, "Site", &format!("Stat {} value", i + 1), &stat.value);
        required(&mut issues, "Site", &format!("Stat {} label", i + 1), &stat.label);
    }
    if site.clients.iter().all(|c| c.trim().is_empty()) {
        issues.push(warn("Site", "No client names listed.".into()));
    }
    check_socials(&mut issues, "Site", "Site", &site.socials);

    // ---- Services ----
    for (i, svc) in content.services.iter().enumerate() {
        let who = if svc.title.trim().is_empty() {
            format!("Service {}", i + 1)
        } else {
            format!("Service \"{}\"", svc.title)
        };
        required(&mut issues, "Services", &format!("{who} icon"), &svc.icon);
        required(&mut issues, "Services", &format!("{who} title"), &svc.title);
        required(&mut issues, "Services", &format!("{who} description"), &svc.description);
        if !SERVICE_TRACKS.contains(&svc.track.as_str()) {
            issues.push(err("Services", format!("{who} track must be one of: {}.", SERVICE_TRACKS.join(", "))));
        }
        if svc.points.iter().all(|p| p.trim().is_empty()) {
            issues.push(warn("Services", format!("{who} has no bullet points.")));
        }
    }
    if content.services.is_empty() {
        issues.push(warn("Services", "No services yet — the services section will be empty.".into()));
    }

    // ---- Process ----
    for (i, step) in content.process_steps.iter().enumerate() {
        let who = if step.title.trim().is_empty() {
            format!("Process step {}", i + 1)
        } else {
            format!("Process step \"{}\"", step.title)
        };
        required(&mut issues, "Process", &format!("{who} number"), &step.number);
        required(&mut issues, "Process", &format!("{who} title"), &step.title);
        required(&mut issues, "Process", &format!("{who} description"), &step.description);
        required(&mut issues, "Process", &format!("{who} duration"), &step.duration);
    }

    // ---- Team ----
    let mut seen_ids: Vec<String> = Vec::new();
    for (i, m) in content.team_members.iter().enumerate() {
        let who = if m.name.trim().is_empty() {
            format!("Team member {}", i + 1)
        } else {
            format!("Team member \"{}\"", m.name)
        };
        required(&mut issues, "Team", &format!("{who} id"), &m.id);
        if !m.id.trim().is_empty() {
            if !is_kebab_case(m.id.trim()) {
                issues.push(err("Team", format!("{who} id \"{}\" must be kebab-case (a-z, 0-9, -).", m.id)));
            }
            if seen_ids.contains(&m.id) {
                issues.push(err("Team", format!("Duplicate team id \"{}\".", m.id)));
            }
            seen_ids.push(m.id.clone());
        }
        required(&mut issues, "Team", &format!("{who} name"), &m.name);
        required(&mut issues, "Team", &format!("{who} role"), &m.role);
        required(&mut issues, "Team", &format!("{who} bio"), &m.bio);
        required(&mut issues, "Team", &format!("{who} location"), &m.location);
        if !TEAM_TRACKS.contains(&m.track.as_str()) {
            issues.push(err("Team", format!("{who} track must be one of: {}.", TEAM_TRACKS.join(", "))));
        }
        if !(0.0..=360.0).contains(&m.hue) || m.hue.is_nan() {
            issues.push(err("Team", format!("{who} hue must be between 0 and 360 (got {}).", m.hue)));
        }
        if m.skills.iter().all(|s| s.trim().is_empty()) {
            issues.push(warn("Team", format!("{who} has no skills listed.")));
        }
        if is_none_or_empty(&m.photo) {
            issues.push(warn("Team", format!("{who} has no photo — the initials avatar will be used.")));
        }
        check_socials(&mut issues, "Team", &who, &m.socials);
    }

    // ---- Projects ----
    let mut seen_slugs: Vec<String> = Vec::new();
    for (i, p) in content.projects.iter().enumerate() {
        let who = if p.title.trim().is_empty() {
            format!("Project {}", i + 1)
        } else {
            format!("Project \"{}\"", p.title)
        };
        required(&mut issues, "Projects", &format!("{who} slug"), &p.slug);
        if !p.slug.trim().is_empty() {
            if !is_kebab_case(p.slug.trim()) {
                issues.push(err("Projects", format!("{who} slug \"{}\" must be kebab-case (a-z, 0-9, -).", p.slug)));
            }
            if seen_slugs.contains(&p.slug) {
                issues.push(err("Projects", format!("Duplicate project slug \"{}\".", p.slug)));
            }
            seen_slugs.push(p.slug.clone());
        }
        required(&mut issues, "Projects", &format!("{who} title"), &p.title);
        required(&mut issues, "Projects", &format!("{who} client"), &p.client);
        required(&mut issues, "Projects", &format!("{who} year"), &p.year);
        required(&mut issues, "Projects", &format!("{who} summary"), &p.summary);
        required(&mut issues, "Projects", &format!("{who} cover image"), &p.cover);
        if !PROJECT_CATEGORIES.contains(&p.category.as_str()) {
            issues.push(err("Projects", format!("{who} category must be one of: {}.", PROJECT_CATEGORIES.join(", "))));
        }
        if let Some(platform) = &p.platform {
            if !platform.trim().is_empty() && !PROJECT_PLATFORMS.contains(&platform.as_str()) {
                issues.push(err("Projects", format!("{who} platform must be one of: {}.", PROJECT_PLATFORMS.join(", "))));
            }
        }
        check_url(&mut issues, "Projects", &format!("{who} live URL"), &p.live_url);
        check_url(&mut issues, "Projects", &format!("{who} repo URL"), &p.repo_url);
        if p.cover_alt.trim().is_empty() {
            issues.push(warn("Projects", format!("{who} is missing cover alt text.")));
        }
        if is_none_or_empty(&p.live_url) {
            issues.push(warn("Projects", format!("{who} has no live demo URL.")));
        }
        if p.challenge.trim().is_empty() || p.approach.trim().is_empty() || p.outcome.trim().is_empty() {
            issues.push(warn("Projects", format!("{who} case study (challenge/approach/outcome) is incomplete.")));
        }
        for (j, metric) in p.metrics.iter().enumerate() {
            required(&mut issues, "Projects", &format!("{who} metric {} value", j + 1), &metric.value);
            required(&mut issues, "Projects", &format!("{who} metric {} label", j + 1), &metric.label);
        }
    }
    if content.projects.is_empty() {
        issues.push(warn("Projects", "No projects yet — the work section will be empty.".into()));
    } else if !content.projects.iter().any(|p| p.featured == Some(true)) {
        issues.push(warn("Projects", "No featured project selected.".into()));
    }

    // ---- Testimonials ----
    for (i, t) in content.testimonials.iter().enumerate() {
        let who = if t.name.trim().is_empty() {
            format!("Testimonial {}", i + 1)
        } else {
            format!("Testimonial from \"{}\"", t.name)
        };
        required(&mut issues, "Testimonials", &format!("{who} quote"), &t.quote);
        required(&mut issues, "Testimonials", &format!("{who} name"), &t.name);
        required(&mut issues, "Testimonials", &format!("{who} role"), &t.role);
        required(&mut issues, "Testimonials", &format!("{who} company"), &t.company);
    }

    issues
}

pub fn error_count(issues: &[Issue]) -> usize {
    issues.iter().filter(|i| !i.warning).count()
}
#[allow(dead_code)] // used by tests / future health summaries
pub fn warning_count(issues: &[Issue]) -> usize {
    issues.iter().filter(|i| i.warning).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_round_trips_with_real_shape() {
        let content = seed_content();
        assert_eq!(content.site.name, "AL");
        assert_eq!(content.site.suffix, "KHALIL");
        assert_eq!(content.site.clients.len(), 8);
        assert_eq!(content.projects.len(), 1);
        let json = to_pretty_json(&content);
        assert!(json.ends_with('\n'));
        let reparsed = parse_content(&json).expect("round-trip parses");
        assert_eq!(reparsed, content);
        // camelCase field names, optional empties omitted
        assert!(json.contains("\"heroTitleTop\""));
        assert!(json.contains("\"processSteps\""));
        assert!(!json.contains("\"linkedin\": \"\""));
    }

    #[test]
    fn seed_has_no_validation_errors() {
        let issues = validate(&seed_content());
        assert_eq!(error_count(&issues), 0, "issues: {issues:?}");
    }

    #[test]
    fn full_project_round_trip_omits_empty_optionals() {
        let mut content = seed_content();
        let seed_project_count = content.projects.len();
        content.projects.push(Project {
            slug: "lumen-bank".into(),
            title: "Lumen Bank".into(),
            client: "Lumen".into(),
            year: "2026".into(),
            category: "product".into(),
            platform: Some("vue".into()),
            summary: "Mobile banking".into(),
            cover: "/images/projects/lumen-bank.svg".into(),
            cover_alt: "App screens".into(),
            live_url: Some("https://example.github.io/lumen/".into()),
            repo_url: Some(String::new()),
            tags: vec!["Fintech".into(), " ".into()],
            featured: Some(true),
            services: vec!["UI Design".into()],
            stack: vec!["Vue 3".into()],
            deliverables: vec!["Design system".into()],
            challenge: "c".into(),
            approach: "a".into(),
            outcome: "o".into(),
            metrics: vec![ProjectMetric { value: "+32%".into(), label: "Activation".into() }],
        });
        let json = to_pretty_json(&content);
        assert!(json.contains("\"liveUrl\""));
        assert!(!json.contains("\"repoUrl\""), "empty optional omitted: {json}");
        assert!(json.contains("\"featured\": true"));
        let reparsed = parse_content(&json).unwrap();
        assert_eq!(reparsed.projects.len(), seed_project_count + 1);
        assert_eq!(
            reparsed.projects.last().unwrap().tags,
            vec!["Fintech".to_string()]
        );
        assert_eq!(error_count(&validate(&reparsed)), 0);
    }

    #[test]
    fn validation_catches_duplicate_slug_bad_email_url_and_hue() {
        let mut content = seed_content();
        content.site.email = "not-an-email".into();
        let project = Project {
            slug: "Bad Slug!".into(),
            title: "T".into(),
            client: "C".into(),
            year: "2026".into(),
            summary: "S".into(),
            cover: "/images/projects/x.svg".into(),
            live_url: Some("ftp://nope".into()),
            ..Project::default()
        };
        content.projects.push(project.clone());
        content.projects.push(project);
        content.team_members.push(TeamMember {
            id: "maya".into(),
            name: "Maya".into(),
            role: "Designer".into(),
            bio: "Bio".into(),
            location: "Hama".into(),
            hue: 400.0,
            ..TeamMember::default()
        });
        let messages: Vec<String> = validate(&content).into_iter().map(|i| i.message).collect();
        let joined = messages.join("\n");
        assert!(joined.contains("doesn't look like an email"), "{joined}");
        assert!(joined.contains("kebab-case"), "{joined}");
        assert!(joined.contains("Duplicate project slug"), "{joined}");
        assert!(joined.contains("valid http(s) URL"), "{joined}");
        assert!(joined.contains("hue must be between 0 and 360"), "{joined}");
    }

    #[test]
    fn slugify_and_unique_slug() {
        assert_eq!(slugify("Lumen Bank — Mobile App!"), "lumen-bank-mobile-app");
        assert_eq!(slugify("  --Hello__World-- "), "hello-world");
        assert_eq!(slugify(""), "");
        assert_eq!(unique_slug("app", &["app".into(), "app-2".into()]), "app-3");
        assert_eq!(unique_slug("", &[]), "item");
        assert!(is_kebab_case("lumen-bank-2"));
        assert!(!is_kebab_case("-lumen"));
        assert!(!is_kebab_case("Lumen"));
    }

    #[test]
    fn base64_decode_handles_github_newlines() {
        let original = "{\n  \"site\": {}\n}\n";
        let encoded = encode_base64(original.as_bytes());
        // GitHub wraps base64 at 60 chars with \n
        let wrapped: Vec<String> = encoded
            .as_bytes()
            .chunks(10)
            .map(|c| String::from_utf8(c.to_vec()).unwrap())
            .collect();
        let decoded = decode_base64_text(&wrapped.join("\n")).unwrap();
        assert_eq!(decoded, original);
        assert!(decode_base64_text("!!!not-base64!!!").is_err());
    }

    #[test]
    fn import_rejects_wrong_shape() {
        assert!(parse_content("{}").is_err());
        assert!(parse_content("not json").is_err());
        let extra = SEED_JSON.replace("\"site\"", "\"extra\": 1, \"site\"");
        assert!(parse_content(&extra).is_err());
    }

    #[test]
    fn email_and_url_checks() {
        assert!(looks_like_email("hello@forma.studio"));
        assert!(!looks_like_email("hello@forma"));
        assert!(!looks_like_email("a b@c.com"));
        assert!(is_http_url("https://github.com/khalilSarme/Al-Khalil"));
        assert!(is_http_url("http://localhost:5173/"));
        assert!(!is_http_url("github.com/x"));
        assert!(!is_http_url("javascript:alert(1)"));
    }
}
