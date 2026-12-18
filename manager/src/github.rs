//! GitHub REST Contents API client (browser fetch via gloo-net).
//!
//! Contract used (https://docs.github.com/en/rest/repos/contents):
//! - GET  /repos/{owner}/{repo}/contents/{path}?ref={branch}
//!        -> { content: "<base64, newline-wrapped>", sha, encoding: "base64" }
//! - PUT  /repos/{owner}/{repo}/contents/{path}
//!        body { message, content: "<base64>", branch, sha? }
//!        -> { content: { sha, html_url }, commit: { sha, html_url } }
//!        `sha` is required when updating an existing file; a stale sha
//!        yields 409/422, which we surface as a conflict and never retry
//!        blindly (no force-overwrite).

use crate::model::{decode_base64_text, encode_base64, parse_content, to_pretty_json, PortfolioContent};
use gloo_net::http::Request;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SyncSettings {
    pub owner: String,
    pub repo: String,
    pub branch: String,
    pub path: String,
    pub commit_message: String,
    pub remember_token: bool,
}
impl Default for SyncSettings {
    fn default() -> Self {
        Self {
            owner: "khalilSarme".into(),
            repo: "Al-Khalil".into(),
            branch: "main".into(),
            path: "src/data/content.json".into(),
            commit_message: "Update portfolio content via AL KHALIL Manager".into(),
            remember_token: false,
        }
    }
}

#[derive(Debug)]
pub struct LoadedContent {
    pub content: PortfolioContent,
    pub sha: String,
}

#[derive(Debug)]
pub struct PublishOutcome {
    pub new_sha: String,
    pub commit_url: Option<String>,
    pub published: PortfolioContent,
}

#[derive(Debug)]
pub struct UploadOutcome {
    pub site_path: String,
    pub commit_url: Option<String>,
}

fn encode_segment(segment: &str) -> String {
    let mut out = String::new();
    for byte in segment.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn encode_path(path: &str) -> String {
    path.trim_matches('/')
        .split('/')
        .map(encode_segment)
        .collect::<Vec<_>>()
        .join("/")
}

fn contents_url(settings: &SyncSettings, path: &str) -> String {
    format!(
        "https://api.github.com/repos/{}/{}/contents/{}",
        encode_segment(settings.owner.trim()),
        encode_segment(settings.repo.trim()),
        encode_path(path)
    )
}

#[derive(Debug, Deserialize)]
struct ContentsResponse {
    content: Option<String>,
    sha: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PutResponse {
    content: Option<PutContent>,
    commit: Option<PutCommit>,
}
#[derive(Debug, Deserialize)]
struct PutContent {
    sha: Option<String>,
}
#[derive(Debug, Deserialize)]
struct PutCommit {
    html_url: Option<String>,
}
#[derive(Debug, Deserialize)]
struct ErrorResponse {
    message: Option<String>,
}

fn friendly_error(status: u16, body: &str, action: &str) -> String {
    let api_message = serde_json::from_str::<ErrorResponse>(body)
        .ok()
        .and_then(|e| e.message)
        .unwrap_or_default();
    let detail = if api_message.is_empty() {
        String::new()
    } else {
        format!(" GitHub said: {api_message}")
    };
    match status {
        401 => format!(
            "{action} failed: GitHub rejected the token (401 Unauthorized). Check the token is correct and hasn't expired.{detail}"
        ),
        403 => format!(
            "{action} failed: forbidden (403). The token may lack \"Contents: Read and write\" for this repository, or you hit the API rate limit.{detail}"
        ),
        404 => format!(
            "{action} failed: not found (404). Check owner/repo/branch/path — and note a fine-grained token only sees repositories it was granted.{detail}"
        ),
        409 => format!(
            "{action} stopped: conflict (409). The file on GitHub changed since you loaded it. Nothing was overwritten — use \"Load from GitHub\", re-apply your edits, then publish again.{detail}"
        ),
        422 => format!(
            "{action} stopped: GitHub rejected the update (422), usually because the file changed since you loaded it (SHA mismatch). Nothing was overwritten — use \"Load from GitHub\" first, then publish again.{detail}"
        ),
        _ => format!("{action} failed with HTTP {status}.{detail}"),
    }
}

async fn request(
    method: &str,
    url: &str,
    token: &str,
    json_body: Option<String>,
    action: &str,
) -> Result<(u16, String), String> {
    let builder = match method {
        "PUT" => Request::put(url),
        _ => Request::get(url),
    }
    .header("Accept", "application/vnd.github+json")
    .header("X-GitHub-Api-Version", "2022-11-28");
    let builder = if token.trim().is_empty() {
        builder
    } else {
        builder.header("Authorization", &format!("Bearer {}", token.trim()))
    };
    let request = match json_body {
        Some(body) => builder
            .header("Content-Type", "application/json")
            .body(body)
            .map_err(|e| format!("{action} failed to build the request: {e}"))?,
        None => builder
            .build()
            .map_err(|e| format!("{action} failed to build the request: {e}"))?,
    };
    let response = request.send().await.map_err(|e| {
        format!("{action} failed: network error ({e}). Are you online? Your draft is saved on this device.")
    })?;
    let status = response.status();
    let text = response
        .text()
        .await
        .map_err(|e| format!("{action} failed reading GitHub's response: {e}"))?;
    Ok((status, text))
}

fn validate_settings(settings: &SyncSettings) -> Result<(), String> {
    if settings.owner.trim().is_empty()
        || settings.repo.trim().is_empty()
        || settings.branch.trim().is_empty()
        || settings.path.trim().is_empty()
    {
        return Err("Owner, repository, branch and content path must all be filled in (Sync tab).".into());
    }
    Ok(())
}

/// GET content.json. Works without a token for a public repo; sends the
/// token when one is provided (needed for private repos / higher limits).
pub async fn load_content(settings: &SyncSettings, token: &str) -> Result<LoadedContent, String> {
    validate_settings(settings)?;
    let url = format!(
        "{}?ref={}",
        contents_url(settings, &settings.path),
        encode_segment(settings.branch.trim())
    );
    let (status, body) = request("GET", &url, token, None, "Load from GitHub").await?;
    if status != 200 {
        return Err(friendly_error(status, &body, "Load from GitHub"));
    }
    let parsed: ContentsResponse = serde_json::from_str(&body)
        .map_err(|e| format!("Unexpected response from GitHub: {e}"))?;
    let encoded = parsed
        .content
        .ok_or_else(|| "GitHub returned no file content (is the path a directory?).".to_string())?;
    let text = decode_base64_text(&encoded)?;
    let content = parse_content(&text)
        .map_err(|e| format!("The content.json on GitHub could not be used: {e}"))?;
    let sha = parsed
        .sha
        .ok_or_else(|| "GitHub returned no blob SHA for the file.".to_string())?;
    Ok(LoadedContent { content, sha })
}

/// PUT content.json with the blob SHA we loaded. On conflict the caller
/// shows the error and nothing is overwritten.
pub async fn publish_content(
    settings: &SyncSettings,
    token: &str,
    content: &PortfolioContent,
    sha: Option<&str>,
) -> Result<PublishOutcome, String> {
    validate_settings(settings)?;
    if token.trim().is_empty() {
        return Err(
            "A GitHub token is required to publish. Paste one in the Sync tab (it stays on this device)."
                .into(),
        );
    }
    let mut normalized = content.clone();
    crate::model::normalize(&mut normalized);
    let json = to_pretty_json(&normalized);
    let mut payload = serde_json::json!({
        "message": if settings.commit_message.trim().is_empty() {
            "Update portfolio content via AL KHALIL Manager"
        } else {
            settings.commit_message.trim()
        },
        "content": encode_base64(json.as_bytes()),
        "branch": settings.branch.trim(),
    });
    if let Some(sha) = sha {
        payload["sha"] = serde_json::Value::String(sha.to_string());
    }
    let url = contents_url(settings, &settings.path);
    let (status, body) = request(
        "PUT",
        &url,
        token,
        Some(payload.to_string()),
        "Publish to GitHub",
    )
    .await?;
    if status != 200 && status != 201 {
        return Err(friendly_error(status, &body, "Publish to GitHub"));
    }
    let parsed: PutResponse = serde_json::from_str(&body)
        .map_err(|e| format!("Published, but GitHub's response was unexpected: {e}"))?;
    let new_sha = parsed
        .content
        .and_then(|c| c.sha)
        .ok_or_else(|| "Published, but GitHub returned no new blob SHA. Load from GitHub to resync.".to_string())?;
    Ok(PublishOutcome {
        new_sha,
        commit_url: parsed.commit.and_then(|c| c.html_url),
        published: normalized,
    })
}

/// Commit an image file to `public/images/{projects|team}/{filename}`.
/// Checks for an existing file first so re-uploading replaces it (with its
/// current SHA) instead of failing. This commits immediately, separately
/// from publishing content.json.
pub async fn upload_image(
    settings: &SyncSettings,
    token: &str,
    folder: &str, // "projects" or "team"
    filename: &str,
    bytes: &[u8],
) -> Result<UploadOutcome, String> {
    validate_settings(settings)?;
    if token.trim().is_empty() {
        return Err("A GitHub token is required to upload images (Sync tab).".into());
    }
    let repo_path = format!("public/images/{folder}/{filename}");
    let url = contents_url(settings, &repo_path);

    // Existing file? Fetch its SHA so the PUT is an update, not a conflict.
    let get_url = format!("{url}?ref={}", encode_segment(settings.branch.trim()));
    let (status, body) = request("GET", &get_url, token, None, "Image upload").await?;
    let existing_sha = match status {
        200 => serde_json::from_str::<ContentsResponse>(&body)
            .ok()
            .and_then(|r| r.sha),
        404 => None,
        _ => return Err(friendly_error(status, &body, "Image upload")),
    };

    let mut payload = serde_json::json!({
        "message": format!("Upload {filename} via AL KHALIL Manager"),
        "content": encode_base64(bytes),
        "branch": settings.branch.trim(),
    });
    if let Some(sha) = existing_sha {
        payload["sha"] = serde_json::Value::String(sha);
    }
    let (status, body) = request("PUT", &url, token, Some(payload.to_string()), "Image upload").await?;
    if status != 200 && status != 201 {
        return Err(friendly_error(status, &body, "Image upload"));
    }
    let parsed: PutResponse = serde_json::from_str(&body).unwrap_or(PutResponse {
        content: None,
        commit: None,
    });
    Ok(UploadOutcome {
        site_path: format!("/images/{folder}/{filename}"),
        commit_url: parsed.commit.and_then(|c| c.html_url),
    })
}

/// Preview URL for a site image path like `/images/projects/cover.svg`,
/// resolved against the repo's `public/` folder on raw.githubusercontent.com.
pub fn preview_url(settings: &SyncSettings, site_path: &str) -> Option<String> {
    let path = site_path.trim();
    if path.is_empty() {
        return None;
    }
    if path.starts_with("https://") || path.starts_with("http://") || path.starts_with("data:") {
        return Some(path.to_string());
    }
    let clean = path.trim_start_matches('/');
    Some(format!(
        "https://raw.githubusercontent.com/{}/{}/{}/public/{}",
        encode_segment(settings.owner.trim()),
        encode_segment(settings.repo.trim()),
        encode_segment(settings.branch.trim()),
        encode_path(clean)
    ))
}
