//! Yew UI: editors for every portfolio section, offline drafts in
//! localStorage, GitHub sync, import/export and image upload.

use crate::github::{
    load_content, preview_url, publish_content, upload_image, LoadedContent, PublishOutcome,
    SyncSettings, UploadOutcome,
};
use crate::model::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;
use web_sys::{HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement};
use yew::prelude::*;

const STORAGE_KEY: &str = "al-khalil-manager:v1";
const TOKEN_KEY: &str = "al-khalil-manager:token";
const SERVICE_ICONS: [&str; 6] = ["sparkles", "pen-tool", "code", "search", "rocket", "accessibility"];

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window, js_name = __alkPromptInstall)]
    fn prompt_install() -> bool;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Overview,
    Projects,
    Team,
    Services,
    Process,
    Testimonials,
    Site,
    Sync,
}
impl Section {
    fn label(self) -> &'static str {
        match self {
            Section::Overview => "Overview",
            Section::Projects => "Projects",
            Section::Team => "Team",
            Section::Services => "Services",
            Section::Process => "Process",
            Section::Testimonials => "Testimonials",
            Section::Site => "Site",
            Section::Sync => "Sync",
        }
    }
    fn icon(self) -> &'static str {
        match self {
            Section::Overview => "◈",
            Section::Projects => "▦",
            Section::Team => "◎",
            Section::Services => "✦",
            Section::Process => "☰",
            Section::Testimonials => "❝",
            Section::Site => "⚙",
            Section::Sync => "⇅",
        }
    }
    fn issue_section(self) -> Option<&'static str> {
        match self {
            Section::Projects => Some("Projects"),
            Section::Team => Some("Team"),
            Section::Services => Some("Services"),
            Section::Process => Some("Process"),
            Section::Testimonials => Some("Testimonials"),
            Section::Site => Some("Site"),
            _ => None,
        }
    }
    const ALL: [Section; 8] = [
        Section::Overview,
        Section::Projects,
        Section::Team,
        Section::Services,
        Section::Process,
        Section::Testimonials,
        Section::Site,
        Section::Sync,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListKind {
    Projects,
    Team,
    Services,
    Process,
    Testimonials,
}
impl ListKind {
    fn index(self) -> usize {
        match self {
            ListKind::Projects => 0,
            ListKind::Team => 1,
            ListKind::Services => 2,
            ListKind::Process => 3,
            ListKind::Testimonials => 4,
        }
    }
    fn section(self) -> Section {
        match self {
            ListKind::Projects => Section::Projects,
            ListKind::Team => Section::Team,
            ListKind::Services => Section::Services,
            ListKind::Process => Section::Process,
            ListKind::Testimonials => Section::Testimonials,
        }
    }
    fn singular(self) -> &'static str {
        match self {
            ListKind::Projects => "project",
            ListKind::Team => "team member",
            ListKind::Services => "service",
            ListKind::Process => "process step",
            ListKind::Testimonials => "testimonial",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocialKind {
    Linkedin,
    Github,
    Dribbble,
    Website,
    X,
}
impl SocialKind {
    fn get<'a>(self, s: &'a SocialLinks) -> &'a Option<String> {
        match self {
            SocialKind::Linkedin => &s.linkedin,
            SocialKind::Github => &s.github,
            SocialKind::Dribbble => &s.dribbble,
            SocialKind::Website => &s.website,
            SocialKind::X => &s.x,
        }
    }
    fn set(self, s: &mut SocialLinks, value: String) {
        let slot = match self {
            SocialKind::Linkedin => &mut s.linkedin,
            SocialKind::Github => &mut s.github,
            SocialKind::Dribbble => &mut s.dribbble,
            SocialKind::Website => &mut s.website,
            SocialKind::X => &mut s.x,
        };
        *slot = if value.is_empty() { None } else { Some(value) };
    }
    const ALL: [(SocialKind, &'static str); 5] = [
        (SocialKind::Linkedin, "LinkedIn URL"),
        (SocialKind::Github, "GitHub URL"),
        (SocialKind::Dribbble, "Dribbble URL"),
        (SocialKind::Website, "Website URL"),
        (SocialKind::X, "X (Twitter) URL"),
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectField {
    Slug,
    Title,
    Client,
    Year,
    Category,
    Platform,
    Summary,
    Cover,
    CoverAlt,
    LiveUrl,
    RepoUrl,
    Challenge,
    Approach,
    Outcome,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectListField {
    Tags,
    Services,
    Stack,
    Deliverables,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamField {
    Id,
    Name,
    Role,
    Track,
    Bio,
    Location,
    Initials,
    Photo,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceField {
    Icon,
    Track,
    Title,
    Description,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessField {
    Number,
    Title,
    Description,
    Duration,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestimonialField {
    Quote,
    Name,
    Role,
    Company,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SiteField {
    Name,
    Suffix,
    Tagline,
    HeroTitleTop,
    HeroTitleAccent,
    HeroTitleBottom,
    HeroLead,
    Email,
    Phone,
    Location,
    Availability,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsField {
    Owner,
    Repo,
    Branch,
    Path,
    CommitMessage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StatusKind {
    Success,
    Error,
    Info,
}
#[derive(Debug, Clone)]
struct Status {
    kind: StatusKind,
    text: String,
    link: Option<String>,
}
impl Status {
    fn success(text: impl Into<String>) -> Self {
        Self { kind: StatusKind::Success, text: text.into(), link: None }
    }
    fn error(text: impl Into<String>) -> Self {
        Self { kind: StatusKind::Error, text: text.into(), link: None }
    }
    fn info(text: impl Into<String>) -> Self {
        Self { kind: StatusKind::Info, text: text.into(), link: None }
    }
}

pub enum Msg {
    Navigate(Section),
    DismissStatus,
    ToggleExpand(ListKind, usize),
    Add(ListKind),
    Duplicate(ListKind, usize),
    Delete(ListKind, usize),
    Move(ListKind, usize, i32),
    ProjectField(usize, ProjectField, String),
    ProjectFeatured(usize, bool),
    ProjectList(usize, ProjectListField, String),
    MetricField(usize, usize, bool, String),
    AddMetric(usize),
    DeleteMetric(usize, usize),
    TeamField(usize, TeamField, String),
    TeamHue(usize, String),
    TeamSkills(usize, String),
    TeamSocial(usize, SocialKind, String),
    ServiceField(usize, ServiceField, String),
    ServicePoints(usize, String),
    ProcessField(usize, ProcessField, String),
    TestimonialField(usize, TestimonialField, String),
    SiteField(SiteField, String),
    SiteList(bool, String), // true = clients, false = marquee
    SiteSocial(SocialKind, String),
    StatField(usize, bool, String),
    AddStat,
    DeleteStat(usize),
    SettingsField(SettingsField, String),
    TokenChanged(String),
    RememberToken(bool),
    ForgetToken,
    LoadGithub,
    GithubLoaded(Result<LoadedContent, String>),
    PublishGithub,
    GithubPublished(Result<PublishOutcome, String>),
    UploadImage(ListKind, usize, web_sys::File),
    ImageUploaded(ListKind, usize, Result<UploadOutcome, String>),
    ImportFile(web_sys::File),
    ImportLoaded(Result<String, String>),
    Export,
    DiscardDraft,
    ResetToSeed,
    Install,
}

#[derive(Debug, Serialize, Deserialize)]
struct Persisted {
    content: PortfolioContent,
    synced: PortfolioContent,
    sha: Option<String>,
    settings: SyncSettings,
    last_commit_url: Option<String>,
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}
fn confirm(message: &str) -> bool {
    web_sys::window()
        .and_then(|w| w.confirm_with_message(message).ok())
        .unwrap_or(false)
}
fn parse_lines(value: &str) -> Vec<String> {
    value.split('\n').map(|s| s.to_string()).collect()
}
fn initials_of(name: &str) -> String {
    let parts: Vec<&str> = name.split_whitespace().collect();
    match parts.len() {
        0 => "AK".into(),
        1 => parts[0].chars().take(2).collect::<String>().to_uppercase(),
        _ => format!(
            "{}{}",
            parts[0].chars().next().unwrap_or('A'),
            parts[parts.len() - 1].chars().next().unwrap_or('K')
        )
        .to_uppercase(),
    }
}
fn sanitize_filename(stem: &str, original: &str) -> String {
    let ext = original
        .rsplit('.')
        .next()
        .filter(|e| !e.is_empty() && e.len() <= 5 && e.chars().all(|c| c.is_ascii_alphanumeric()))
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_else(|| "png".into());
    let stem = slugify(stem);
    let stem = if stem.is_empty() { "image".to_string() } else { stem };
    format!("{stem}.{ext}")
}

pub struct App {
    content: PortfolioContent,
    synced: PortfolioContent,
    sha: Option<String>,
    settings: SyncSettings,
    token: String,
    section: Section,
    expanded: [Option<usize>; 5],
    status: Option<Status>,
    busy: bool,
    last_commit_url: Option<String>,
}

impl App {
    fn dirty(&self) -> bool {
        let mut current = self.content.clone();
        normalize(&mut current);
        current != self.synced
    }
    fn issues(&self) -> Vec<Issue> {
        validate(&self.content)
    }
    fn persist(&self) {
        if let Some(store) = storage() {
            let persisted = Persisted {
                content: self.content.clone(),
                synced: self.synced.clone(),
                sha: self.sha.clone(),
                settings: self.settings.clone(),
                last_commit_url: self.last_commit_url.clone(),
            };
            if let Ok(json) = serde_json::to_string(&persisted) {
                let _ = store.set_item(STORAGE_KEY, &json);
            }
            if self.settings.remember_token && !self.token.is_empty() {
                let _ = store.set_item(TOKEN_KEY, &self.token);
            } else {
                let _ = store.remove_item(TOKEN_KEY);
            }
        }
    }
    fn item_label(&self, kind: ListKind, index: usize) -> String {
        match kind {
            ListKind::Projects => self
                .content
                .projects
                .get(index)
                .map(|p| if p.title.is_empty() { "Untitled project".into() } else { p.title.clone() })
                .unwrap_or_default(),
            ListKind::Team => self
                .content
                .team_members
                .get(index)
                .map(|m| if m.name.is_empty() { "Unnamed member".into() } else { m.name.clone() })
                .unwrap_or_default(),
            ListKind::Services => self
                .content
                .services
                .get(index)
                .map(|s| if s.title.is_empty() { "Untitled service".into() } else { s.title.clone() })
                .unwrap_or_default(),
            ListKind::Process => self
                .content
                .process_steps
                .get(index)
                .map(|s| if s.title.is_empty() { "Untitled step".into() } else { s.title.clone() })
                .unwrap_or_default(),
            ListKind::Testimonials => self
                .content
                .testimonials
                .get(index)
                .map(|t| if t.name.is_empty() { "Unnamed testimonial".into() } else { t.name.clone() })
                .unwrap_or_default(),
        }
    }
    fn add_item(&mut self, kind: ListKind) {
        let index = match kind {
            ListKind::Projects => {
                let taken: Vec<String> = self.content.projects.iter().map(|p| p.slug.clone()).collect();
                let year = js_sys::Date::new_0().get_full_year().to_string();
                self.content.projects.push(Project {
                    slug: unique_slug("new-project", &taken),
                    title: "New project".into(),
                    year,
                    ..Project::default()
                });
                self.content.projects.len() - 1
            }
            ListKind::Team => {
                let taken: Vec<String> = self.content.team_members.iter().map(|m| m.id.clone()).collect();
                self.content.team_members.push(TeamMember {
                    id: unique_slug("new-team-member", &taken),
                    name: "New team member".into(),
                    ..TeamMember::default()
                });
                self.content.team_members.len() - 1
            }
            ListKind::Services => {
                self.content.services.push(Service {
                    title: "New service".into(),
                    ..Service::default()
                });
                self.content.services.len() - 1
            }
            ListKind::Process => {
                let number = format!("{:02}", self.content.process_steps.len() + 1);
                self.content.process_steps.push(ProcessStep {
                    number,
                    title: "New step".into(),
                    ..ProcessStep::default()
                });
                self.content.process_steps.len() - 1
            }
            ListKind::Testimonials => {
                self.content.testimonials.push(Testimonial::default());
                self.content.testimonials.len() - 1
            }
        };
        self.expanded[kind.index()] = Some(index);
        self.section = kind.section();
    }
}

impl Component for App {
    type Message = Msg;
    type Properties = ();

    fn create(_ctx: &Context<Self>) -> Self {
        let restored = storage()
            .and_then(|s| s.get_item(STORAGE_KEY).ok().flatten())
            .and_then(|json| serde_json::from_str::<Persisted>(&json).ok());
        let stored_token = storage()
            .and_then(|s| s.get_item(TOKEN_KEY).ok().flatten())
            .unwrap_or_default();
        match restored {
            Some(p) => {
                let mut settings = p.settings;
                if !stored_token.is_empty() {
                    settings.remember_token = true;
                }
                Self {
                    content: p.content,
                    synced: p.synced,
                    sha: p.sha,
                    settings,
                    token: stored_token,
                    section: Section::Overview,
                    expanded: [None; 5],
                    status: Some(Status::info(
                        "Draft restored from this device. Load from GitHub to check for newer content.",
                    )),
                    busy: false,
                    last_commit_url: p.last_commit_url,
                }
            }
            None => {
                let seed = seed_content();
                Self {
                    content: seed.clone(),
                    synced: seed,
                    sha: None,
                    settings: SyncSettings::default(),
                    token: stored_token,
                    section: Section::Overview,
                    expanded: [None; 5],
                    status: Some(Status::info(
                        "Seeded with the portfolio's current content.json. Load from GitHub to sync with the live repo.",
                    )),
                    busy: false,
                    last_commit_url: None,
                }
            }
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Msg) -> bool {
        match msg {
            Msg::Navigate(section) => self.section = section,
            Msg::DismissStatus => self.status = None,
            Msg::ToggleExpand(kind, index) => {
                let slot = &mut self.expanded[kind.index()];
                *slot = if *slot == Some(index) { None } else { Some(index) };
            }
            Msg::Add(kind) => self.add_item(kind),
            Msg::Duplicate(kind, index) => {
                let new_index = match kind {
                    ListKind::Projects => {
                        if let Some(mut p) = self.content.projects.get(index).cloned() {
                            let taken: Vec<String> =
                                self.content.projects.iter().map(|x| x.slug.clone()).collect();
                            p.slug = unique_slug(&format!("{}-copy", p.slug), &taken);
                            p.title = format!("{} copy", p.title);
                            p.featured = None;
                            self.content.projects.insert(index + 1, p);
                            Some(index + 1)
                        } else {
                            None
                        }
                    }
                    ListKind::Team => {
                        if let Some(mut m) = self.content.team_members.get(index).cloned() {
                            let taken: Vec<String> =
                                self.content.team_members.iter().map(|x| x.id.clone()).collect();
                            m.id = unique_slug(&format!("{}-copy", m.id), &taken);
                            m.name = format!("{} copy", m.name);
                            self.content.team_members.insert(index + 1, m);
                            Some(index + 1)
                        } else {
                            None
                        }
                    }
                    ListKind::Services => {
                        if let Some(mut s) = self.content.services.get(index).cloned() {
                            s.title = format!("{} copy", s.title);
                            self.content.services.insert(index + 1, s);
                            Some(index + 1)
                        } else {
                            None
                        }
                    }
                    ListKind::Process => {
                        if let Some(mut s) = self.content.process_steps.get(index).cloned() {
                            s.title = format!("{} copy", s.title);
                            self.content.process_steps.insert(index + 1, s);
                            Some(index + 1)
                        } else {
                            None
                        }
                    }
                    ListKind::Testimonials => {
                        if let Some(t) = self.content.testimonials.get(index).cloned() {
                            self.content.testimonials.insert(index + 1, t);
                            Some(index + 1)
                        } else {
                            None
                        }
                    }
                };
                if let Some(i) = new_index {
                    self.expanded[kind.index()] = Some(i);
                }
            }
            Msg::Delete(kind, index) => {
                let label = self.item_label(kind, index);
                if confirm(&format!(
                    "Delete this {} \"{label}\"? This only changes your draft until you publish.",
                    kind.singular()
                )) {
                    match kind {
                        ListKind::Projects => {
                            if index < self.content.projects.len() {
                                self.content.projects.remove(index);
                            }
                        }
                        ListKind::Team => {
                            if index < self.content.team_members.len() {
                                self.content.team_members.remove(index);
                            }
                        }
                        ListKind::Services => {
                            if index < self.content.services.len() {
                                self.content.services.remove(index);
                            }
                        }
                        ListKind::Process => {
                            if index < self.content.process_steps.len() {
                                self.content.process_steps.remove(index);
                            }
                        }
                        ListKind::Testimonials => {
                            if index < self.content.testimonials.len() {
                                self.content.testimonials.remove(index);
                            }
                        }
                    }
                    self.expanded[kind.index()] = None;
                }
            }
            Msg::Move(kind, index, delta) => {
                let target = index as i32 + delta;
                let len = match kind {
                    ListKind::Projects => self.content.projects.len(),
                    ListKind::Team => self.content.team_members.len(),
                    ListKind::Services => self.content.services.len(),
                    ListKind::Process => self.content.process_steps.len(),
                    ListKind::Testimonials => self.content.testimonials.len(),
                } as i32;
                if target >= 0 && target < len {
                    let target = target as usize;
                    match kind {
                        ListKind::Projects => self.content.projects.swap(index, target),
                        ListKind::Team => self.content.team_members.swap(index, target),
                        ListKind::Services => self.content.services.swap(index, target),
                        ListKind::Process => self.content.process_steps.swap(index, target),
                        ListKind::Testimonials => self.content.testimonials.swap(index, target),
                    }
                    if self.expanded[kind.index()] == Some(index) {
                        self.expanded[kind.index()] = Some(target);
                    } else if self.expanded[kind.index()] == Some(target) {
                        self.expanded[kind.index()] = Some(index);
                    }
                }
            }
            Msg::ProjectField(index, field, value) => {
                // Auto-suggest slug from title while it still matches the old title.
                let old_slug_source = if field == ProjectField::Title {
                    self.content.projects.get(index).map(|p| (slugify(&p.title), p.slug.clone()))
                } else {
                    None
                };
                if let Some(p) = self.content.projects.get_mut(index) {
                    match field {
                        ProjectField::Slug => p.slug = value,
                        ProjectField::Title => p.title = value,
                        ProjectField::Client => p.client = value,
                        ProjectField::Year => p.year = value,
                        ProjectField::Category => p.category = value,
                        ProjectField::Platform => {
                            p.platform = if value.is_empty() { None } else { Some(value) }
                        }
                        ProjectField::Summary => p.summary = value,
                        ProjectField::Cover => p.cover = value,
                        ProjectField::CoverAlt => p.cover_alt = value,
                        ProjectField::LiveUrl => {
                            p.live_url = if value.is_empty() { None } else { Some(value) }
                        }
                        ProjectField::RepoUrl => {
                            p.repo_url = if value.is_empty() { None } else { Some(value) }
                        }
                        ProjectField::Challenge => p.challenge = value,
                        ProjectField::Approach => p.approach = value,
                        ProjectField::Outcome => p.outcome = value,
                    }
                }
                if let Some((old_derived, old_slug)) = old_slug_source {
                    if old_slug == old_derived || old_slug.is_empty() || old_slug.starts_with("new-project") {
                        let taken: Vec<String> = self
                            .content
                            .projects
                            .iter()
                            .enumerate()
                            .filter(|(i, _)| *i != index)
                            .map(|(_, p)| p.slug.clone())
                            .collect();
                        if let Some(p) = self.content.projects.get_mut(index) {
                            let base = slugify(&p.title);
                            if !base.is_empty() {
                                p.slug = unique_slug(&base, &taken);
                            }
                        }
                    }
                }
            }
            Msg::ProjectFeatured(index, featured) => {
                if let Some(p) = self.content.projects.get_mut(index) {
                    p.featured = if featured { Some(true) } else { None };
                }
            }
            Msg::ProjectList(index, field, value) => {
                if let Some(p) = self.content.projects.get_mut(index) {
                    let list = parse_lines(&value);
                    match field {
                        ProjectListField::Tags => p.tags = list,
                        ProjectListField::Services => p.services = list,
                        ProjectListField::Stack => p.stack = list,
                        ProjectListField::Deliverables => p.deliverables = list,
                    }
                }
            }
            Msg::MetricField(index, metric, is_value, value) => {
                if let Some(m) = self
                    .content
                    .projects
                    .get_mut(index)
                    .and_then(|p| p.metrics.get_mut(metric))
                {
                    if is_value {
                        m.value = value;
                    } else {
                        m.label = value;
                    }
                }
            }
            Msg::AddMetric(index) => {
                if let Some(p) = self.content.projects.get_mut(index) {
                    p.metrics.push(ProjectMetric::default());
                }
            }
            Msg::DeleteMetric(index, metric) => {
                if let Some(p) = self.content.projects.get_mut(index) {
                    if metric < p.metrics.len() {
                        p.metrics.remove(metric);
                    }
                }
            }
            Msg::TeamField(index, field, value) => {
                let old_id_source = if field == TeamField::Name {
                    self.content.team_members.get(index).map(|m| (slugify(&m.name), m.id.clone()))
                } else {
                    None
                };
                if let Some(m) = self.content.team_members.get_mut(index) {
                    match field {
                        TeamField::Id => m.id = value,
                        TeamField::Name => m.name = value,
                        TeamField::Role => m.role = value,
                        TeamField::Track => m.track = value,
                        TeamField::Bio => m.bio = value,
                        TeamField::Location => m.location = value,
                        TeamField::Initials => {
                            m.initials = if value.is_empty() { None } else { Some(value) }
                        }
                        TeamField::Photo => {
                            m.photo = if value.is_empty() { None } else { Some(value) }
                        }
                    }
                }
                if let Some((old_derived, old_id)) = old_id_source {
                    if old_id == old_derived || old_id.is_empty() || old_id.starts_with("new-team-member") {
                        let taken: Vec<String> = self
                            .content
                            .team_members
                            .iter()
                            .enumerate()
                            .filter(|(i, _)| *i != index)
                            .map(|(_, m)| m.id.clone())
                            .collect();
                        if let Some(m) = self.content.team_members.get_mut(index) {
                            let base = slugify(&m.name);
                            if !base.is_empty() {
                                m.id = unique_slug(&base, &taken);
                            }
                        }
                    }
                }
            }
            Msg::TeamHue(index, value) => {
                if let Some(m) = self.content.team_members.get_mut(index) {
                    if let Ok(hue) = value.parse::<f64>() {
                        m.hue = hue;
                    }
                }
            }
            Msg::TeamSkills(index, value) => {
                if let Some(m) = self.content.team_members.get_mut(index) {
                    m.skills = parse_lines(&value);
                }
            }
            Msg::TeamSocial(index, kind, value) => {
                if let Some(m) = self.content.team_members.get_mut(index) {
                    kind.set(&mut m.socials, value);
                }
            }
            Msg::ServiceField(index, field, value) => {
                if let Some(s) = self.content.services.get_mut(index) {
                    match field {
                        ServiceField::Icon => s.icon = value,
                        ServiceField::Track => s.track = value,
                        ServiceField::Title => s.title = value,
                        ServiceField::Description => s.description = value,
                    }
                }
            }
            Msg::ServicePoints(index, value) => {
                if let Some(s) = self.content.services.get_mut(index) {
                    s.points = parse_lines(&value);
                }
            }
            Msg::ProcessField(index, field, value) => {
                if let Some(s) = self.content.process_steps.get_mut(index) {
                    match field {
                        ProcessField::Number => s.number = value,
                        ProcessField::Title => s.title = value,
                        ProcessField::Description => s.description = value,
                        ProcessField::Duration => s.duration = value,
                    }
                }
            }
            Msg::TestimonialField(index, field, value) => {
                if let Some(t) = self.content.testimonials.get_mut(index) {
                    match field {
                        TestimonialField::Quote => t.quote = value,
                        TestimonialField::Name => t.name = value,
                        TestimonialField::Role => t.role = value,
                        TestimonialField::Company => t.company = value,
                    }
                }
            }
            Msg::SiteField(field, value) => {
                let site = &mut self.content.site;
                match field {
                    SiteField::Name => site.name = value,
                    SiteField::Suffix => site.suffix = value,
                    SiteField::Tagline => site.tagline = value,
                    SiteField::HeroTitleTop => site.hero_title_top = value,
                    SiteField::HeroTitleAccent => site.hero_title_accent = value,
                    SiteField::HeroTitleBottom => site.hero_title_bottom = value,
                    SiteField::HeroLead => site.hero_lead = value,
                    SiteField::Email => site.email = value,
                    SiteField::Phone => site.phone = value,
                    SiteField::Location => site.location = value,
                    SiteField::Availability => site.availability = value,
                }
            }
            Msg::SiteList(is_clients, value) => {
                if is_clients {
                    self.content.site.clients = parse_lines(&value);
                } else {
                    self.content.site.marquee = parse_lines(&value);
                }
            }
            Msg::SiteSocial(kind, value) => kind.set(&mut self.content.site.socials, value),
            Msg::StatField(index, is_value, value) => {
                if let Some(stat) = self.content.site.stats.get_mut(index) {
                    if is_value {
                        stat.value = value;
                    } else {
                        stat.label = value;
                    }
                }
            }
            Msg::AddStat => self.content.site.stats.push(SiteStat::default()),
            Msg::DeleteStat(index) => {
                if index < self.content.site.stats.len() {
                    self.content.site.stats.remove(index);
                }
            }
            Msg::SettingsField(field, value) => match field {
                SettingsField::Owner => self.settings.owner = value,
                SettingsField::Repo => self.settings.repo = value,
                SettingsField::Branch => self.settings.branch = value,
                SettingsField::Path => self.settings.path = value,
                SettingsField::CommitMessage => self.settings.commit_message = value,
            },
            Msg::TokenChanged(value) => self.token = value,
            Msg::RememberToken(remember) => {
                self.settings.remember_token = remember;
                if remember {
                    self.status = Some(Status::info(
                        "Token will be remembered on this device only (localStorage). Anyone with access to this browser profile could read it — use Forget token on shared devices.",
                    ));
                }
            }
            Msg::ForgetToken => {
                self.token.clear();
                self.settings.remember_token = false;
                if let Some(store) = storage() {
                    let _ = store.remove_item(TOKEN_KEY);
                }
                self.status = Some(Status::success("Token forgotten on this device."));
            }
            Msg::LoadGithub => {
                if self.busy {
                    return false;
                }
                if self.dirty()
                    && !confirm(
                        "You have unsaved changes vs the last synced version. Loading from GitHub will replace your draft. Continue?",
                    )
                {
                    return false;
                }
                self.busy = true;
                self.status = Some(Status::info("Loading content.json from GitHub…"));
                let settings = self.settings.clone();
                let token = self.token.clone();
                let link = ctx.link().clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let result = load_content(&settings, &token).await;
                    link.send_message(Msg::GithubLoaded(result));
                });
            }
            Msg::GithubLoaded(result) => {
                self.busy = false;
                match result {
                    Ok(loaded) => {
                        self.content = loaded.content.clone();
                        self.synced = loaded.content;
                        self.sha = Some(loaded.sha);
                        self.expanded = [None; 5];
                        self.status = Some(Status::success(
                            "Loaded the latest content.json from GitHub. Your draft now matches the repo.",
                        ));
                    }
                    Err(e) => self.status = Some(Status::error(e)),
                }
            }
            Msg::PublishGithub => {
                if self.busy {
                    return false;
                }
                let errors = error_count(&self.issues());
                if errors > 0 {
                    self.status = Some(Status::error(format!(
                        "Fix the {errors} validation error(s) in Overview before publishing."
                    )));
                    self.section = Section::Overview;
                    self.persist();
                    return true;
                }
                if self.token.trim().is_empty() {
                    self.status = Some(Status::error(
                        "Paste a GitHub token in the Sync tab before publishing.",
                    ));
                    self.section = Section::Sync;
                    self.persist();
                    return true;
                }
                if self.sha.is_none()
                    && !confirm(
                        "You haven't loaded from GitHub in this session, so there's no blob SHA to check against. If content.json already exists in the repo, GitHub will reject this publish (nothing will be overwritten). Publish anyway?",
                    )
                {
                    return false;
                }
                self.busy = true;
                self.status = Some(Status::info("Publishing content.json to GitHub…"));
                let settings = self.settings.clone();
                let token = self.token.clone();
                let content = self.content.clone();
                let sha = self.sha.clone();
                let link = ctx.link().clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let result =
                        publish_content(&settings, &token, &content, sha.as_deref()).await;
                    link.send_message(Msg::GithubPublished(result));
                });
            }
            Msg::GithubPublished(result) => {
                self.busy = false;
                match result {
                    Ok(outcome) => {
                        self.synced = outcome.published.clone();
                        self.content = outcome.published;
                        self.sha = Some(outcome.new_sha);
                        self.last_commit_url = outcome.commit_url.clone();
                        let mut status = Status::success(
                            "Published. GitHub Pages will rebuild the portfolio from the new commit.",
                        );
                        status.link = outcome.commit_url;
                        self.status = Some(status);
                    }
                    Err(e) => self.status = Some(Status::error(e)),
                }
            }
            Msg::UploadImage(kind, index, file) => {
                if self.busy {
                    return false;
                }
                if self.token.trim().is_empty() {
                    self.status = Some(Status::error(
                        "Paste a GitHub token in the Sync tab before uploading images.",
                    ));
                    self.section = Section::Sync;
                    self.persist();
                    return true;
                }
                let (folder, stem) = match kind {
                    ListKind::Projects => (
                        "projects",
                        self.content
                            .projects
                            .get(index)
                            .map(|p| p.slug.clone())
                            .unwrap_or_default(),
                    ),
                    _ => (
                        "team",
                        self.content
                            .team_members
                            .get(index)
                            .map(|m| m.id.clone())
                            .unwrap_or_default(),
                    ),
                };
                let filename = sanitize_filename(&stem, &file.name());
                if !confirm(&format!(
                    "Upload \"{filename}\" to public/images/{folder}/ ? This commits the image to GitHub immediately, separately from publishing content.json. If a file with that name exists it will be replaced."
                )) {
                    return false;
                }
                self.busy = true;
                self.status = Some(Status::info(format!("Uploading {filename} to GitHub…")));
                let settings = self.settings.clone();
                let token = self.token.clone();
                let link = ctx.link().clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let result = async {
                        let gloo_file = gloo_file::File::from(file);
                        let bytes = gloo_file::futures::read_as_bytes(&gloo_file)
                            .await
                            .map_err(|e| format!("Could not read the selected file: {e}"))?;
                        upload_image(&settings, &token, folder, &filename, &bytes).await
                    }
                    .await;
                    link.send_message(Msg::ImageUploaded(kind, index, result));
                });
            }
            Msg::ImageUploaded(kind, index, result) => {
                self.busy = false;
                match result {
                    Ok(outcome) => {
                        match kind {
                            ListKind::Projects => {
                                if let Some(p) = self.content.projects.get_mut(index) {
                                    p.cover = outcome.site_path.clone();
                                }
                            }
                            _ => {
                                if let Some(m) = self.content.team_members.get_mut(index) {
                                    m.photo = Some(outcome.site_path.clone());
                                }
                            }
                        }
                        let mut status = Status::success(format!(
                            "Image committed to the repo and set to {}. Publish content.json to make the site use it.",
                            outcome.site_path
                        ));
                        status.link = outcome.commit_url;
                        self.status = Some(status);
                    }
                    Err(e) => self.status = Some(Status::error(e)),
                }
            }
            Msg::ImportFile(file) => {
                let link = ctx.link().clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let gloo_file = gloo_file::File::from(file);
                    let result = gloo_file::futures::read_as_text(&gloo_file)
                        .await
                        .map_err(|e| format!("Could not read the selected file: {e}"));
                    link.send_message(Msg::ImportLoaded(result));
                });
            }
            Msg::ImportLoaded(result) => match result {
                Ok(text) => match parse_content(&text) {
                    Ok(content) => {
                        self.content = content;
                        self.expanded = [None; 5];
                        self.status = Some(Status::success(
                            "Imported content.json into your draft. Review it, then publish when ready.",
                        ));
                    }
                    Err(e) => {
                        self.status = Some(Status::error(format!("Import rejected: {e}")));
                    }
                },
                Err(e) => self.status = Some(Status::error(e)),
            },
            Msg::Export => {
                download_text("content.json", &to_pretty_json(&self.content));
                self.status = Some(Status::success("Exported content.json."));
            }
            Msg::DiscardDraft => {
                if confirm("Discard your draft and revert to the last synced version?") {
                    self.content = self.synced.clone();
                    self.expanded = [None; 5];
                    self.status = Some(Status::success("Draft discarded."));
                }
            }
            Msg::ResetToSeed => {
                if confirm(
                    "Replace your draft with the content.json that was embedded when this app was built? Your synced version and GitHub are untouched.",
                ) {
                    self.content = seed_content();
                    self.expanded = [None; 5];
                    self.status = Some(Status::success("Draft reset to the embedded seed content."));
                }
            }
            Msg::Install => {
                if !prompt_install() {
                    self.status = Some(Status::info(
                        "No install prompt is available right now. In Chrome/Edge use the browser menu → \"Install app\"; on iPhone Safari use Share → \"Add to Home Screen\". Installing requires HTTPS or localhost.",
                    ));
                }
            }
        }
        self.persist();
        true
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let link = ctx.link();
        let issues = self.issues();
        let errors = error_count(&issues);
        let dirty = self.dirty();
        html! {
            <div class="shell">
                <header class="topbar">
                    <div class="brand-mark" aria-hidden="true">{ "AK" }</div>
                    <div class="brand-text">
                        <h1>{ "AL KHALIL Manager" }</h1>
                        <p>{ format!("{}/{} · {}", self.settings.owner, self.settings.repo, self.settings.branch) }</p>
                    </div>
                    if dirty {
                        <span class="pill warn">{ "● Unsaved changes" }</span>
                    } else {
                        <span class="pill ok">{ "✓ Synced" }</span>
                    }
                    <button
                        class="btn primary small"
                        disabled={self.busy || errors > 0}
                        onclick={link.callback(|_| Msg::PublishGithub)}
                    >
                        { if self.busy { "Working…" } else { "Publish" } }
                    </button>
                </header>

                <nav class="nav" aria-label="Sections">
                    { for Section::ALL.iter().map(|section| {
                        let section = *section;
                        let section_errors = section.issue_section()
                            .map(|name| issues.iter().filter(|i| !i.warning && i.section == name).count())
                            .unwrap_or(0);
                        html! {
                            <button
                                class={if self.section == section { "active" } else { "" }}
                                onclick={link.callback(move |_| Msg::Navigate(section))}
                                aria-current={if self.section == section { "page" } else { "false" }}
                            >
                                <span class="nav-icon" aria-hidden="true">{ section.icon() }</span>
                                <span>{ section.label() }</span>
                                if section_errors > 0 {
                                    <span class="badge">{ section_errors }</span>
                                }
                            </button>
                        }
                    }) }
                </nav>

                <main>
                    if let Some(status) = &self.status {
                        <div class={match status.kind {
                            StatusKind::Success => "notice success",
                            StatusKind::Error => "notice error",
                            StatusKind::Info => "notice",
                        }} role="status">
                            <div>{ &status.text }</div>
                            <div class="btn-row">
                                if let Some(url) = &status.link {
                                    <a class="btn small" href={url.clone()} target="_blank" rel="noopener noreferrer">
                                        { "View commit on GitHub ↗" }
                                    </a>
                                }
                                <button class="btn small ghost" onclick={link.callback(|_| Msg::DismissStatus)}>
                                    { "Dismiss" }
                                </button>
                            </div>
                        </div>
                    }
                    { self.view_section(ctx, &issues) }
                    <p class="footer-note">
                        { "Drafts autosave on this device. Publishing commits " }
                        <span class="mono">{ "src/data/content.json" }</span>
                        { " to GitHub, which rebuilds the portfolio." }
                    </p>
                </main>
            </div>
        }
    }
}

fn download_text(filename: &str, text: &str) {
    let parts = js_sys::Array::new();
    parts.push(&JsValue::from_str(text));
    let options = web_sys::BlobPropertyBag::new();
    options.set_type("application/json");
    if let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&parts, &options) {
        if let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) {
            if let Some(document) = web_sys::window().and_then(|w| w.document()) {
                if let Ok(anchor) = document.create_element("a") {
                    if let Ok(anchor) = anchor.dyn_into::<web_sys::HtmlAnchorElement>() {
                        anchor.set_href(&url);
                        anchor.set_download(filename);
                        anchor.click();
                    }
                }
            }
            let _ = web_sys::Url::revoke_object_url(&url);
        }
    }
}

// ---- form field helpers -------------------------------------------------

fn input_value(e: &InputEvent) -> String {
    if let Some(input) = e.target_dyn_into::<HtmlInputElement>() {
        return input.value();
    }
    if let Some(area) = e.target_dyn_into::<HtmlTextAreaElement>() {
        return area.value();
    }
    String::new()
}
fn select_value(e: &Event) -> String {
    e.target_dyn_into::<HtmlSelectElement>()
        .map(|s| s.value())
        .unwrap_or_default()
}
fn checkbox_value(e: &Event) -> bool {
    e.target_dyn_into::<HtmlInputElement>()
        .map(|i| i.checked())
        .unwrap_or(false)
}

fn text_field(label: &str, value: &str, cb: Callback<String>) -> Html {
    text_field_typed(label, value, "text", None, cb)
}
fn text_field_hint(label: &str, value: &str, hint: &str, cb: Callback<String>) -> Html {
    text_field_typed(label, value, "text", Some(hint), cb)
}
fn text_field_typed(
    label: &str,
    value: &str,
    input_type: &str,
    hint: Option<&str>,
    cb: Callback<String>,
) -> Html {
    html! {
        <label class="field">
            <span>{ label }</span>
            <input
                type={input_type.to_string()}
                value={value.to_string()}
                oninput={Callback::from(move |e: InputEvent| cb.emit(input_value(&e)))}
            />
            if let Some(hint) = hint {
                <small>{ hint }</small>
            }
        </label>
    }
}
fn textarea_field(label: &str, value: &str, rows: u32, cb: Callback<String>) -> Html {
    html! {
        <label class="field">
            <span>{ label }</span>
            <textarea
                rows={rows.to_string()}
                value={value.to_string()}
                oninput={Callback::from(move |e: InputEvent| cb.emit(input_value(&e)))}
            />
        </label>
    }
}
fn list_field(label: &str, items: &[String], cb: Callback<String>) -> Html {
    html! {
        <label class="field">
            <span>{ label }</span>
            <textarea
                rows="4"
                value={items.join("\n")}
                oninput={Callback::from(move |e: InputEvent| cb.emit(input_value(&e)))}
            />
            <small>{ "One item per line." }</small>
        </label>
    }
}
fn select_field(
    label: &str,
    value: &str,
    options: &[(&str, &str)],
    cb: Callback<String>,
) -> Html {
    html! {
        <label class="field">
            <span>{ label }</span>
            <select onchange={Callback::from(move |e: Event| cb.emit(select_value(&e)))}>
                { for options.iter().map(|(val, text)| html! {
                    <option value={val.to_string()} selected={*val == value}>{ *text }</option>
                }) }
            </select>
        </label>
    }
}
fn check_field(label: &str, hint: Option<&str>, checked: bool, cb: Callback<bool>) -> Html {
    html! {
        <label class="checkrow">
            <input
                type="checkbox"
                checked={checked}
                onchange={Callback::from(move |e: Event| cb.emit(checkbox_value(&e)))}
            />
            <span>
                { label }
                if let Some(hint) = hint {
                    <small>{ hint }</small>
                }
            </span>
        </label>
    }
}

// ---- section views ------------------------------------------------------

impl App {
    fn view_section(&self, ctx: &Context<Self>, issues: &[Issue]) -> Html {
        match self.section {
            Section::Overview => self.view_overview(ctx, issues),
            Section::Projects => self.view_projects(ctx),
            Section::Team => self.view_team(ctx),
            Section::Services => self.view_services(ctx),
            Section::Process => self.view_process(ctx),
            Section::Testimonials => self.view_testimonials(ctx),
            Section::Site => self.view_site(ctx),
            Section::Sync => self.view_sync(ctx, issues),
        }
    }

    fn section_header(&self, ctx: &Context<Self>, title: &str, blurb: &str, add: Option<ListKind>) -> Html {
        let link = ctx.link();
        html! {
            <div class="section-head">
                <h2>{ title }</h2>
                if let Some(kind) = add {
                    <button class="btn primary" onclick={link.callback(move |_| Msg::Add(kind))}>
                        { format!("+ Add {}", kind.singular()) }
                    </button>
                }
                <p>{ blurb }</p>
            </div>
        }
    }

    fn item_head(
        &self,
        ctx: &Context<Self>,
        kind: ListKind,
        index: usize,
        len: usize,
        title: String,
        sub: String,
        pills: Html,
    ) -> Html {
        let link = ctx.link();
        let expanded = self.expanded[kind.index()] == Some(index);
        html! {
            <div class="item-head">
                <span class="item-title">{ title }</span>
                { pills }
                <button class="icon-btn" title="Move up" aria-label="Move up" disabled={index == 0}
                    onclick={link.callback(move |_| Msg::Move(kind, index, -1))}>{ "↑" }</button>
                <button class="icon-btn" title="Move down" aria-label="Move down" disabled={index + 1 >= len}
                    onclick={link.callback(move |_| Msg::Move(kind, index, 1))}>{ "↓" }</button>
                <button class="icon-btn" title="Duplicate" aria-label="Duplicate"
                    onclick={link.callback(move |_| Msg::Duplicate(kind, index))}>{ "⧉" }</button>
                <button class="icon-btn danger" title="Delete" aria-label="Delete"
                    onclick={link.callback(move |_| Msg::Delete(kind, index))}>{ "✕" }</button>
                <button class="btn small" onclick={link.callback(move |_| Msg::ToggleExpand(kind, index))}>
                    { if expanded { "Close" } else { "Edit" } }
                </button>
                if !sub.is_empty() {
                    <span class="item-sub">{ sub }</span>
                }
            </div>
        }
    }

    fn empty_state(&self, ctx: &Context<Self>, kind: ListKind, text: &str) -> Html {
        let link = ctx.link();
        html! {
            <div class="empty">
                <p>{ text }</p>
                <button class="btn primary" onclick={link.callback(move |_| Msg::Add(kind))}>
                    { format!("+ Add your first {}", kind.singular()) }
                </button>
            </div>
        }
    }

    fn view_overview(&self, ctx: &Context<Self>, issues: &[Issue]) -> Html {
        let link = ctx.link();
        let errors: Vec<&Issue> = issues.iter().filter(|i| !i.warning).collect();
        let warnings: Vec<&Issue> = issues.iter().filter(|i| i.warning).collect();
        let dirty = self.dirty();
        let counts = [
            (Section::Projects, self.content.projects.len(), "Projects"),
            (Section::Team, self.content.team_members.len(), "Team members"),
            (Section::Services, self.content.services.len(), "Services"),
            (Section::Process, self.content.process_steps.len(), "Process steps"),
            (Section::Testimonials, self.content.testimonials.len(), "Testimonials"),
        ];
        html! {
            <>
                { self.section_header(ctx, "Overview",
                    "Everything on the portfolio site comes from one file: src/data/content.json. Edit here, publish to GitHub, and Pages rebuilds the site.",
                    None) }
                <div class="counts">
                    { for counts.iter().map(|(section, count, label)| {
                        let section = *section;
                        html! {
                            <button class="count-card" onclick={link.callback(move |_| Msg::Navigate(section))}>
                                <strong>{ count }</strong>
                                <span>{ *label }</span>
                            </button>
                        }
                    }) }
                </div>

                <section class="card">
                    <h3>{ "Sync status" }</h3>
                    <dl class="kv">
                        <div><dt>{ "Repository" }</dt><dd class="mono">{ format!("{}/{}", self.settings.owner, self.settings.repo) }</dd></div>
                        <div><dt>{ "Branch / path" }</dt><dd class="mono">{ format!("{} · {}", self.settings.branch, self.settings.path) }</dd></div>
                        <div>
                            <dt>{ "Draft" }</dt>
                            <dd>
                                if dirty {
                                    <span class="pill warn">{ "Unsaved changes vs last synced" }</span>
                                } else {
                                    <span class="pill ok">{ "Matches last synced version" }</span>
                                }
                            </dd>
                        </div>
                        <div>
                            <dt>{ "Loaded blob SHA" }</dt>
                            <dd class="mono">
                                { self.sha.as_deref().map(|s| s.chars().take(12).collect::<String>())
                                    .unwrap_or_else(|| "not loaded yet".into()) }
                            </dd>
                        </div>
                        <div>
                            <dt>{ "Token" }</dt>
                            <dd>
                                if self.token.trim().is_empty() {
                                    <span class="pill warn">{ "Not set — needed to publish" }</span>
                                } else if self.settings.remember_token {
                                    <span class="pill accent">{ "Set · remembered on this device" }</span>
                                } else {
                                    <span class="pill accent">{ "Set · this session only" }</span>
                                }
                            </dd>
                        </div>
                    </dl>
                    <div class="btn-row">
                        <button class="btn" disabled={self.busy} onclick={link.callback(|_| Msg::LoadGithub)}>
                            { "↓ Load from GitHub" }
                        </button>
                        <button class="btn primary" disabled={self.busy || !errors.is_empty()}
                            onclick={link.callback(|_| Msg::PublishGithub)}>
                            { "↑ Publish to GitHub" }
                        </button>
                        <button class="btn" onclick={link.callback(|_| Msg::Add(ListKind::Projects))}>
                            { "+ New project" }
                        </button>
                        <button class="btn ghost" disabled={!dirty} onclick={link.callback(|_| Msg::DiscardDraft)}>
                            { "Discard draft" }
                        </button>
                    </div>
                    if let Some(url) = &self.last_commit_url {
                        <p>
                            <a href={url.clone()} target="_blank" rel="noopener noreferrer">
                                { "Last publish commit on GitHub ↗" }
                            </a>
                        </p>
                    }
                </section>

                <section class="card">
                    <h3>
                        { "Content health " }
                        if errors.is_empty() {
                            <span class="pill ok">{ "Ready to publish" }</span>
                        } else {
                            <span class="pill err">{ format!("{} error(s) block publishing", errors.len()) }</span>
                        }
                        if !warnings.is_empty() {
                            <span class="pill warn">{ format!("{} warning(s)", warnings.len()) }</span>
                        }
                    </h3>
                    if issues.is_empty() {
                        <p>{ "No errors or warnings. Everything validates against the portfolio schema." }</p>
                    } else {
                        <ul class="issue-list">
                            { for errors.iter().map(|issue| html! {
                                <li class="error">
                                    <span class="pill err">{ issue.section }</span>
                                    <span>{ &issue.message }</span>
                                </li>
                            }) }
                            { for warnings.iter().map(|issue| html! {
                                <li class="warning">
                                    <span class="pill warn">{ issue.section }</span>
                                    <span>{ &issue.message }</span>
                                </li>
                            }) }
                        </ul>
                    }
                </section>
            </>
        }
    }

    fn view_projects(&self, ctx: &Context<Self>) -> Html {
        let link = ctx.link();
        let len = self.content.projects.len();
        html! {
            <>
                { self.section_header(ctx, "Projects",
                    "Case studies shown on Home and /work. Slug becomes the /work/:slug URL.",
                    Some(ListKind::Projects)) }
                if len == 0 {
                    { self.empty_state(ctx, ListKind::Projects, "No projects yet. Add your first case study.") }
                }
                { for self.content.projects.iter().enumerate().map(|(i, p)| {
                    let expanded = self.expanded[ListKind::Projects.index()] == Some(i);
                    let pills = html! {
                        <>
                            <span class="pill accent">{ p.category.clone() }</span>
                            if p.featured == Some(true) {
                                <span class="pill ok">{ "★ Featured" }</span>
                            }
                        </>
                    };
                    html! {
                        <section class="card" key={format!("project-{i}")}>
                            { self.item_head(ctx, ListKind::Projects, i, len,
                                if p.title.is_empty() { "Untitled project".into() } else { p.title.clone() },
                                format!("/work/{} · {} · {}", p.slug, p.client, p.year), pills) }
                            if expanded {
                                <div class="grid two">
                                    { text_field("Title", &p.title, link.callback(move |v| Msg::ProjectField(i, ProjectField::Title, v))) }
                                    { text_field_hint("Slug (URL)", &p.slug, "Kebab-case, unique. Auto-suggested from the title.",
                                        link.callback(move |v| Msg::ProjectField(i, ProjectField::Slug, v))) }
                                    { text_field("Client", &p.client, link.callback(move |v| Msg::ProjectField(i, ProjectField::Client, v))) }
                                    { text_field("Year", &p.year, link.callback(move |v| Msg::ProjectField(i, ProjectField::Year, v))) }
                                    { select_field("Category", &p.category,
                                        &[("uiux", "UI/UX"), ("frontend", "Front-End"), ("product", "Design + Build")],
                                        link.callback(move |v| Msg::ProjectField(i, ProjectField::Category, v))) }
                                    { select_field("Platform (optional)", p.platform.as_deref().unwrap_or(""),
                                        &[("", "— none —"), ("vue", "Vue"), ("react", "React"),
                                          ("react-native", "React Native"), ("uiux", "UI/UX only"), ("other", "Other")],
                                        link.callback(move |v| Msg::ProjectField(i, ProjectField::Platform, v))) }
                                </div>
                                { check_field("Featured project", Some("Highlighted on the home page."),
                                    p.featured == Some(true),
                                    link.callback(move |v| Msg::ProjectFeatured(i, v))) }
                                { textarea_field("Summary (shown on cards)", &p.summary, 3,
                                    link.callback(move |v| Msg::ProjectField(i, ProjectField::Summary, v))) }
                                <div class="grid two">
                                    { text_field_hint("Cover image path", &p.cover,
                                        "e.g. /images/projects/my-project.svg — or upload below.",
                                        link.callback(move |v| Msg::ProjectField(i, ProjectField::Cover, v))) }
                                    { text_field("Cover alt text", &p.cover_alt,
                                        link.callback(move |v| Msg::ProjectField(i, ProjectField::CoverAlt, v))) }
                                </div>
                                if let Some(url) = preview_url(&self.settings, &p.cover) {
                                    <img class="preview" src={url} alt={p.cover_alt.clone()} loading="lazy" />
                                }
                                <label class="field">
                                    <span>{ "Upload cover image (commits to GitHub immediately)" }</span>
                                    <input type="file" accept="image/*"
                                        onchange={link.callback(move |e: Event| {
                                            let file = e.target_dyn_into::<HtmlInputElement>()
                                                .and_then(|input| input.files())
                                                .and_then(|files| files.get(0));
                                            match file {
                                                Some(file) => Msg::UploadImage(ListKind::Projects, i, file),
                                                None => Msg::DismissStatus,
                                            }
                                        })} />
                                    <small>{ "Saved to public/images/projects/ in the repo and the cover path is set for you. Needs a token (Sync tab)." }</small>
                                </label>
                                <div class="grid two">
                                    { text_field_typed("Live demo URL (optional)", p.live_url.as_deref().unwrap_or(""), "url", None,
                                        link.callback(move |v| Msg::ProjectField(i, ProjectField::LiveUrl, v))) }
                                    { text_field_typed("Repository URL (optional)", p.repo_url.as_deref().unwrap_or(""), "url", None,
                                        link.callback(move |v| Msg::ProjectField(i, ProjectField::RepoUrl, v))) }
                                </div>
                                <div class="grid two">
                                    { list_field("Tags", &p.tags, link.callback(move |v| Msg::ProjectList(i, ProjectListField::Tags, v))) }
                                    { list_field("Services", &p.services, link.callback(move |v| Msg::ProjectList(i, ProjectListField::Services, v))) }
                                    { list_field("Stack", &p.stack, link.callback(move |v| Msg::ProjectList(i, ProjectListField::Stack, v))) }
                                    { list_field("Deliverables", &p.deliverables, link.callback(move |v| Msg::ProjectList(i, ProjectListField::Deliverables, v))) }
                                </div>
                                { textarea_field("Challenge", &p.challenge, 4,
                                    link.callback(move |v| Msg::ProjectField(i, ProjectField::Challenge, v))) }
                                { textarea_field("Approach", &p.approach, 4,
                                    link.callback(move |v| Msg::ProjectField(i, ProjectField::Approach, v))) }
                                { textarea_field("Outcome", &p.outcome, 4,
                                    link.callback(move |v| Msg::ProjectField(i, ProjectField::Outcome, v))) }
                                <div class="sublist">
                                    <span class="field-label">{ "Metrics" }</span>
                                    { for p.metrics.iter().enumerate().map(|(j, metric)| html! {
                                        <div class="subrow" key={format!("metric-{i}-{j}")}>
                                            { text_field("Value", &metric.value,
                                                link.callback(move |v| Msg::MetricField(i, j, true, v))) }
                                            { text_field("Label", &metric.label,
                                                link.callback(move |v| Msg::MetricField(i, j, false, v))) }
                                            <button class="icon-btn danger" title="Remove metric" aria-label="Remove metric"
                                                onclick={link.callback(move |_| Msg::DeleteMetric(i, j))}>{ "✕" }</button>
                                        </div>
                                    }) }
                                    <div>
                                        <button class="btn small" onclick={link.callback(move |_| Msg::AddMetric(i))}>
                                            { "+ Add metric" }
                                        </button>
                                    </div>
                                </div>
                            }
                        </section>
                    }
                }) }
            </>
        }
    }

    fn view_team(&self, ctx: &Context<Self>) -> Html {
        let link = ctx.link();
        let len = self.content.team_members.len();
        html! {
            <>
                { self.section_header(ctx, "Team",
                    "People shown on Home and /team, filterable by UI/UX vs Front-End track.",
                    Some(ListKind::Team)) }
                if len == 0 {
                    { self.empty_state(ctx, ListKind::Team, "No team members yet.") }
                }
                { for self.content.team_members.iter().enumerate().map(|(i, m)| {
                    let expanded = self.expanded[ListKind::Team.index()] == Some(i);
                    let initials = m.initials.clone().filter(|s| !s.trim().is_empty())
                        .unwrap_or_else(|| initials_of(&m.name));
                    let pills = html! {
                        <span class="pill accent">
                            { if m.track == "frontend" { "Front-End" } else { "UI/UX" } }
                        </span>
                    };
                    html! {
                        <section class="card" key={format!("team-{i}")}>
                            { self.item_head(ctx, ListKind::Team, i, len,
                                if m.name.is_empty() { "Unnamed member".into() } else { m.name.clone() },
                                format!("{} · {}", m.role, m.location), pills) }
                            if expanded {
                                <div class="grid two">
                                    { text_field("Name", &m.name, link.callback(move |v| Msg::TeamField(i, TeamField::Name, v))) }
                                    { text_field_hint("ID", &m.id, "Kebab-case, unique. Auto-suggested from the name.",
                                        link.callback(move |v| Msg::TeamField(i, TeamField::Id, v))) }
                                    { text_field("Role", &m.role, link.callback(move |v| Msg::TeamField(i, TeamField::Role, v))) }
                                    { select_field("Track", &m.track,
                                        &[("design", "UI/UX"), ("frontend", "Front-End")],
                                        link.callback(move |v| Msg::TeamField(i, TeamField::Track, v))) }
                                    { text_field("Location", &m.location, link.callback(move |v| Msg::TeamField(i, TeamField::Location, v))) }
                                    { text_field_hint("Initials (optional)", m.initials.as_deref().unwrap_or(""),
                                        "Computed from the name when empty.",
                                        link.callback(move |v| Msg::TeamField(i, TeamField::Initials, v))) }
                                </div>
                                { textarea_field("Bio", &m.bio, 4,
                                    link.callback(move |v| Msg::TeamField(i, TeamField::Bio, v))) }
                                { list_field("Skills", &m.skills, link.callback(move |v| Msg::TeamSkills(i, v))) }
                                <div class="field">
                                    <span>{ format!("Avatar hue: {:.0}° (0–360)", m.hue) }</span>
                                    <div class="hue-row">
                                        <div class="hue-swatch"
                                            style={format!("background: linear-gradient(135deg, hsl({:.0} 70% 55%), hsl({:.0} 70% 38%))", m.hue, (m.hue + 40.0) % 360.0)}>
                                            { initials.clone() }
                                        </div>
                                        <input type="range" min="0" max="360" step="1" value={format!("{:.0}", m.hue)}
                                            oninput={link.callback(move |e: InputEvent| Msg::TeamHue(i, input_value(&e)))} />
                                        <input type="number" min="0" max="360" step="1" value={format!("{:.0}", m.hue)}
                                            style="width: 92px"
                                            oninput={link.callback(move |e: InputEvent| Msg::TeamHue(i, input_value(&e)))} />
                                    </div>
                                    <small>{ "Used for the initials avatar gradient when there's no photo." }</small>
                                </div>
                                { text_field_hint("Photo path (optional)", m.photo.as_deref().unwrap_or(""),
                                    "e.g. /images/team/maya.jpg — or upload below.",
                                    link.callback(move |v| Msg::TeamField(i, TeamField::Photo, v))) }
                                if let Some(url) = m.photo.as_deref().and_then(|p| preview_url(&self.settings, p)) {
                                    <img class="preview" src={url} alt={m.name.clone()} loading="lazy" />
                                }
                                <label class="field">
                                    <span>{ "Upload photo (commits to GitHub immediately)" }</span>
                                    <input type="file" accept="image/*"
                                        onchange={link.callback(move |e: Event| {
                                            let file = e.target_dyn_into::<HtmlInputElement>()
                                                .and_then(|input| input.files())
                                                .and_then(|files| files.get(0));
                                            match file {
                                                Some(file) => Msg::UploadImage(ListKind::Team, i, file),
                                                None => Msg::DismissStatus,
                                            }
                                        })} />
                                    <small>{ "Saved to public/images/team/ in the repo. Needs a token (Sync tab)." }</small>
                                </label>
                                <div class="grid two">
                                    { for SocialKind::ALL.iter().map(|(kind, label)| {
                                        let kind = *kind;
                                        text_field_typed(label, kind.get(&m.socials).as_deref().unwrap_or(""), "url", None,
                                            link.callback(move |v| Msg::TeamSocial(i, kind, v)))
                                    }) }
                                </div>
                            }
                        </section>
                    }
                }) }
            </>
        }
    }
}

impl App {
    fn view_services(&self, ctx: &Context<Self>) -> Html {
        let link = ctx.link();
        let len = self.content.services.len();
        html! {
            <>
                { self.section_header(ctx, "Services",
                    "What you offer, grouped by UI/UX, Front-End, or Design + Build.",
                    Some(ListKind::Services)) }
                if len == 0 {
                    { self.empty_state(ctx, ListKind::Services, "No services yet.") }
                }
                { for self.content.services.iter().enumerate().map(|(i, s)| {
                    let expanded = self.expanded[ListKind::Services.index()] == Some(i);
                    let pills = html! {
                        <span class="pill accent">
                            { match s.track.as_str() {
                                "design" => "UI/UX",
                                "frontend" => "Front-End",
                                _ => "Design + Build",
                            } }
                        </span>
                    };
                    // Keep a non-standard icon (from a hand edit) selectable.
                    let mut icon_options: Vec<(&str, &str)> =
                        SERVICE_ICONS.iter().map(|icon| (*icon, *icon)).collect();
                    if !SERVICE_ICONS.contains(&s.icon.as_str()) && !s.icon.is_empty() {
                        icon_options.push((s.icon.as_str(), s.icon.as_str()));
                    }
                    html! {
                        <section class="card" key={format!("service-{i}")}>
                            { self.item_head(ctx, ListKind::Services, i, len,
                                if s.title.is_empty() { "Untitled service".into() } else { s.title.clone() },
                                s.description.clone(), pills) }
                            if expanded {
                                <div class="grid two">
                                    { text_field("Title", &s.title, link.callback(move |v| Msg::ServiceField(i, ServiceField::Title, v))) }
                                    { select_field("Track", &s.track,
                                        &[("design", "UI/UX"), ("frontend", "Front-End"), ("both", "Design + Build")],
                                        link.callback(move |v| Msg::ServiceField(i, ServiceField::Track, v))) }
                                    { select_field("Icon (site icon map)", &s.icon, &icon_options,
                                        link.callback(move |v| Msg::ServiceField(i, ServiceField::Icon, v))) }
                                </div>
                                { textarea_field("Description", &s.description, 3,
                                    link.callback(move |v| Msg::ServiceField(i, ServiceField::Description, v))) }
                                { list_field("Bullet points", &s.points, link.callback(move |v| Msg::ServicePoints(i, v))) }
                            }
                        </section>
                    }
                }) }
            </>
        }
    }

    fn view_process(&self, ctx: &Context<Self>) -> Html {
        let link = ctx.link();
        let len = self.content.process_steps.len();
        html! {
            <>
                { self.section_header(ctx, "Process",
                    "The step-by-step way you work, shown on the home page.",
                    Some(ListKind::Process)) }
                if len == 0 {
                    { self.empty_state(ctx, ListKind::Process, "No process steps yet.") }
                }
                { for self.content.process_steps.iter().enumerate().map(|(i, s)| {
                    let expanded = self.expanded[ListKind::Process.index()] == Some(i);
                    let pills = html! { <span class="pill accent">{ s.number.clone() }</span> };
                    html! {
                        <section class="card" key={format!("process-{i}")}>
                            { self.item_head(ctx, ListKind::Process, i, len,
                                if s.title.is_empty() { "Untitled step".into() } else { s.title.clone() },
                                s.duration.clone(), pills) }
                            if expanded {
                                <div class="grid two">
                                    { text_field("Number", &s.number, link.callback(move |v| Msg::ProcessField(i, ProcessField::Number, v))) }
                                    { text_field("Title", &s.title, link.callback(move |v| Msg::ProcessField(i, ProcessField::Title, v))) }
                                    { text_field("Duration", &s.duration, link.callback(move |v| Msg::ProcessField(i, ProcessField::Duration, v))) }
                                </div>
                                { textarea_field("Description", &s.description, 3,
                                    link.callback(move |v| Msg::ProcessField(i, ProcessField::Description, v))) }
                            }
                        </section>
                    }
                }) }
            </>
        }
    }

    fn view_testimonials(&self, ctx: &Context<Self>) -> Html {
        let link = ctx.link();
        let len = self.content.testimonials.len();
        html! {
            <>
                { self.section_header(ctx, "Testimonials",
                    "Quotes from clients, shown on the home page.",
                    Some(ListKind::Testimonials)) }
                if len == 0 {
                    { self.empty_state(ctx, ListKind::Testimonials, "No testimonials yet.") }
                }
                { for self.content.testimonials.iter().enumerate().map(|(i, t)| {
                    let expanded = self.expanded[ListKind::Testimonials.index()] == Some(i);
                    html! {
                        <section class="card" key={format!("testimonial-{i}")}>
                            { self.item_head(ctx, ListKind::Testimonials, i, len,
                                if t.name.is_empty() { "Unnamed testimonial".into() } else { t.name.clone() },
                                format!("{} · {}", t.role, t.company), html! {}) }
                            if expanded {
                                { textarea_field("Quote", &t.quote, 4,
                                    link.callback(move |v| Msg::TestimonialField(i, TestimonialField::Quote, v))) }
                                <div class="grid two">
                                    { text_field("Name", &t.name, link.callback(move |v| Msg::TestimonialField(i, TestimonialField::Name, v))) }
                                    { text_field("Role", &t.role, link.callback(move |v| Msg::TestimonialField(i, TestimonialField::Role, v))) }
                                    { text_field("Company", &t.company, link.callback(move |v| Msg::TestimonialField(i, TestimonialField::Company, v))) }
                                </div>
                            }
                        </section>
                    }
                }) }
            </>
        }
    }

    fn view_site(&self, ctx: &Context<Self>) -> Html {
        let link = ctx.link();
        let site = &self.content.site;
        html! {
            <>
                { self.section_header(ctx, "Site settings",
                    "Brand, hero, contact details and footer socials for the whole portfolio.",
                    None) }
                <section class="card">
                    <h3>{ "Brand & hero" }</h3>
                    <div class="grid two">
                        { text_field("Name", &site.name, link.callback(|v| Msg::SiteField(SiteField::Name, v))) }
                        { text_field("Suffix", &site.suffix, link.callback(|v| Msg::SiteField(SiteField::Suffix, v))) }
                        { text_field("Tagline", &site.tagline, link.callback(|v| Msg::SiteField(SiteField::Tagline, v))) }
                        { text_field("Availability", &site.availability, link.callback(|v| Msg::SiteField(SiteField::Availability, v))) }
                        { text_field("Hero title — top line", &site.hero_title_top, link.callback(|v| Msg::SiteField(SiteField::HeroTitleTop, v))) }
                        { text_field("Hero title — accent", &site.hero_title_accent, link.callback(|v| Msg::SiteField(SiteField::HeroTitleAccent, v))) }
                        { text_field("Hero title — bottom line", &site.hero_title_bottom, link.callback(|v| Msg::SiteField(SiteField::HeroTitleBottom, v))) }
                    </div>
                    { textarea_field("Hero lead paragraph", &site.hero_lead, 4,
                        link.callback(|v| Msg::SiteField(SiteField::HeroLead, v))) }
                    <div class="notice">
                        { format!("Hero preview: {} ", site.hero_title_top) }
                        <strong>{ &site.hero_title_accent }</strong>
                        { format!(" {}", site.hero_title_bottom) }
                    </div>
                </section>

                <section class="card">
                    <h3>{ "Contact" }</h3>
                    <div class="grid two">
                        { text_field_typed("Email", &site.email, "email", None,
                            link.callback(|v| Msg::SiteField(SiteField::Email, v))) }
                        { text_field_typed("Phone", &site.phone, "tel", None,
                            link.callback(|v| Msg::SiteField(SiteField::Phone, v))) }
                        { text_field("Location", &site.location, link.callback(|v| Msg::SiteField(SiteField::Location, v))) }
                    </div>
                    <div class="grid two">
                        { for SocialKind::ALL.iter().map(|(kind, label)| {
                            let kind = *kind;
                            text_field_typed(label, kind.get(&site.socials).as_deref().unwrap_or(""), "url", None,
                                link.callback(move |v| Msg::SiteSocial(kind, v)))
                        }) }
                    </div>
                </section>

                <section class="card">
                    <h3>{ "Hero stats" }</h3>
                    <div class="sublist">
                        { for site.stats.iter().enumerate().map(|(i, stat)| html! {
                            <div class="subrow" key={format!("stat-{i}")}>
                                { text_field("Value", &stat.value, link.callback(move |v| Msg::StatField(i, true, v))) }
                                { text_field("Label", &stat.label, link.callback(move |v| Msg::StatField(i, false, v))) }
                                <button class="icon-btn danger" title="Remove stat" aria-label="Remove stat"
                                    onclick={link.callback(move |_| Msg::DeleteStat(i))}>{ "✕" }</button>
                            </div>
                        }) }
                        <div>
                            <button class="btn small" onclick={link.callback(|_| Msg::AddStat)}>
                                { "+ Add stat" }
                            </button>
                        </div>
                    </div>
                    <div class="grid two">
                        { list_field("Clients", &site.clients, link.callback(|v| Msg::SiteList(true, v))) }
                        { list_field("Marquee words", &site.marquee, link.callback(|v| Msg::SiteList(false, v))) }
                    </div>
                </section>
            </>
        }
    }

    fn view_sync(&self, ctx: &Context<Self>, issues: &[Issue]) -> Html {
        let link = ctx.link();
        let errors = error_count(issues);
        html! {
            <>
                { self.section_header(ctx, "Sync & settings",
                    "Load and publish src/data/content.json through the GitHub Contents API. Publishing triggers the repo's GitHub Pages deploy.",
                    None) }

                <section class="card">
                    <h3>{ "GitHub repository" }</h3>
                    <div class="grid two">
                        { text_field("Owner", &self.settings.owner, link.callback(|v| Msg::SettingsField(SettingsField::Owner, v))) }
                        { text_field("Repository", &self.settings.repo, link.callback(|v| Msg::SettingsField(SettingsField::Repo, v))) }
                        { text_field("Branch", &self.settings.branch, link.callback(|v| Msg::SettingsField(SettingsField::Branch, v))) }
                        { text_field("Content path", &self.settings.path, link.callback(|v| Msg::SettingsField(SettingsField::Path, v))) }
                    </div>
                    { text_field("Commit message", &self.settings.commit_message,
                        link.callback(|v| Msg::SettingsField(SettingsField::CommitMessage, v))) }
                    <div class="btn-row">
                        <button class="btn" disabled={self.busy} onclick={link.callback(|_| Msg::LoadGithub)}>
                            { "↓ Load from GitHub" }
                        </button>
                        <button class="btn primary" disabled={self.busy || errors > 0}
                            onclick={link.callback(|_| Msg::PublishGithub)}>
                            { "↑ Publish to GitHub" }
                        </button>
                        if errors > 0 {
                            <span class="pill err">{ format!("{errors} error(s) block publishing") }</span>
                        }
                        if self.dirty() {
                            <span class="pill warn">{ "Unsaved changes vs last synced" }</span>
                        } else {
                            <span class="pill ok">{ "Draft matches last synced" }</span>
                        }
                    </div>
                    <small>
                        { "Load works without a token (public repo). If the file changed on GitHub since you loaded it, publish is refused instead of overwriting — load again and re-apply your edits." }
                    </small>
                </section>

                <section class="card">
                    <h3>{ "GitHub token" }</h3>
                    <p>
                        { "Create a " }
                        <strong>{ "fine-grained personal access token" }</strong>
                        { " scoped to only " }
                        <span class="mono">{ format!("{}/{}", self.settings.owner, self.settings.repo) }</span>
                        { " with Repository permissions → Contents: Read and write, and nothing else. " }
                        <a href="https://github.com/settings/personal-access-tokens/new"
                            target="_blank" rel="noopener noreferrer">
                            { "Create one on GitHub ↗" }
                        </a>
                    </p>
                    <label class="field">
                        <span>{ "Token (never sent anywhere except api.github.com)" }</span>
                        <input
                            type="password"
                            autocomplete="off"
                            placeholder="github_pat_…"
                            value={self.token.clone()}
                            oninput={link.callback(|e: InputEvent| Msg::TokenChanged(input_value(&e)))}
                        />
                    </label>
                    { check_field(
                        "Remember token on this device",
                        Some("Off by default: the token lives in memory only and is gone when the app closes. On = stored in this browser's localStorage, readable by anyone with access to this browser profile."),
                        self.settings.remember_token,
                        link.callback(|v| Msg::RememberToken(v))) }
                    <div class="btn-row">
                        <button class="btn danger" disabled={self.token.is_empty()}
                            onclick={link.callback(|_| Msg::ForgetToken)}>
                            { "Forget token" }
                        </button>
                    </div>
                </section>

                <section class="card">
                    <h3>{ "Import / export" }</h3>
                    <div class="btn-row">
                        <button class="btn" onclick={link.callback(|_| Msg::Export)}>
                            { "↓ Export content.json" }
                        </button>
                        <label class="btn">
                            { "↑ Import content.json" }
                            <input type="file" accept="application/json,.json" style="display:none"
                                onchange={link.callback(|e: Event| {
                                    let file = e.target_dyn_into::<HtmlInputElement>()
                                        .and_then(|input| input.files())
                                        .and_then(|files| files.get(0));
                                    match file {
                                        Some(file) => Msg::ImportFile(file),
                                        None => Msg::DismissStatus,
                                    }
                                })} />
                        </label>
                    </div>
                    <small>{ "Import replaces your draft after validating the file shape. It does not touch GitHub until you publish." }</small>
                </section>

                <section class="card">
                    <h3>{ "This device" }</h3>
                    <p>
                        { "Your draft autosaves to this browser on every change and is restored when you reopen the app — including fully offline. Install the app for a home-screen icon and offline shell." }
                    </p>
                    <div class="btn-row">
                        <button class="btn" onclick={link.callback(|_| Msg::Install)}>
                            { "Install app" }
                        </button>
                        <button class="btn ghost" disabled={!self.dirty()}
                            onclick={link.callback(|_| Msg::DiscardDraft)}>
                            { "Discard draft" }
                        </button>
                        <button class="btn ghost" onclick={link.callback(|_| Msg::ResetToSeed)}>
                            { "Reset draft to embedded seed" }
                        </button>
                    </div>
                </section>
            </>
        }
    }
}
