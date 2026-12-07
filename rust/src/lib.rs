//! Official NacreCraft Web API client.
//!
//! Every capability hangs off a typed surface; the transport, cookie handling and
//! error mapping stay private to this module.

use std::cell::RefCell;

use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};

pub const DEFAULT_BASE_URL: &str = "https://api.nacrecraft.dpdns.org";

/// The server answered with an error status.
#[derive(Debug)]
pub struct NcwsError {
    pub status: u16,
    pub code: Option<String>,
    pub message: String,
}

impl std::fmt::Display for NcwsError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{} (status {})", self.message, self.status)
    }
}

impl std::error::Error for NcwsError {}

// ---------------------------------------------------------------- models ---

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcwsUser {
    pub id: String,
    pub user_name: String,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub avatar: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcwsLoginResult {
    #[serde(default)]
    pub user: Option<NcwsUser>,
    #[serde(default)]
    pub totp_required: bool,
    #[serde(default)]
    pub challenge: Option<String>,
    #[serde(default)]
    pub expires_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcwsProvider {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcwsHumanChallenge {
    #[serde(default)]
    pub backend: Option<String>,
    pub required: bool,
    #[serde(default)]
    pub site_key: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcwsProfile {
    pub id: String,
    pub user_name: String,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub avatar: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub is_developer: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcwsTotpStatus {
    pub enabled: bool,
    pub pending: bool,
    #[serde(default)]
    pub recovery_codes_remaining: i32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcwsTotpSetup {
    #[serde(default)]
    pub secret: Option<String>,
    #[serde(default)]
    pub otpauth_uri: Option<String>,
    #[serde(default)]
    pub recovery_codes: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcwsIdentity {
    pub id: String,
    pub name: String,
    pub linked: bool,
    #[serde(default)]
    pub login: Option<String>,
    #[serde(default)]
    pub linked_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcwsBindTicket {
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub expires_in_seconds: i32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcwsPublicProfile {
    pub id: String,
    pub user_name: String,
    #[serde(default)]
    pub avatar: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub is_developer: bool,
    #[serde(default)]
    pub crowned: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcwsContributor {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub avatar_url: Option<String>,
    #[serde(default)]
    pub profile_url: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub secondary: Option<NcwsContributorIdentity>,
    #[serde(default)]
    pub crowned: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcwsContributorIdentity {
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub profile_url: Option<String>,
    #[serde(default)]
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcwsNotification {
    pub id: String,
    pub title: String,
    pub body: String,
    #[serde(default)]
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcwsNotificationList {
    #[serde(default)]
    pub read_seconds: i32,
    #[serde(default)]
    pub user_id: Option<String>,
    #[serde(default)]
    pub notifications: Vec<NcwsNotification>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcwsModFile {
    pub id: String,
    #[serde(default)]
    pub file_name: Option<String>,
    #[serde(default)]
    pub sha512: Option<String>,
    #[serde(default)]
    pub size: i64,
    #[serde(default)]
    pub content_type: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcwsModVersion {
    pub id: String,
    #[serde(default)]
    pub project_id: Option<String>,
    #[serde(default)]
    pub version_number: Option<String>,
    #[serde(default)]
    pub release_channel: Option<String>,
    #[serde(default)]
    pub changelog: Option<String>,
    #[serde(default)]
    pub requires_mod_api: bool,
    #[serde(default)]
    pub game_versions: Vec<String>,
    #[serde(default)]
    pub loader_versions: Option<Vec<String>>,
    #[serde(default)]
    pub dependencies: Option<Value>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub file: Option<NcwsModFile>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcwsModProject {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub author_uid: Option<String>,
    #[serde(default)]
    pub author_name: Option<String>,
    #[serde(default)]
    pub version_count: i32,
    #[serde(default)]
    pub published: bool,
    #[serde(default)]
    pub has_icon: bool,
    #[serde(default)]
    pub downloads: i64,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcwsModSummary {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub author_uid: Option<String>,
    #[serde(default)]
    pub author_name: Option<String>,
    #[serde(default)]
    pub version_count: i32,
    #[serde(default)]
    pub published: bool,
    #[serde(default)]
    pub has_icon: bool,
    #[serde(default)]
    pub downloads: i64,
    #[serde(default)]
    pub latest_version: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcwsModDetail {
    pub project: NcwsModProject,
    #[serde(default)]
    pub versions: Vec<NcwsModVersion>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcwsUploadTicket {
    #[serde(default)]
    pub session_id: Option<String>,
    #[serde(default)]
    pub mode: Option<String>,
    #[serde(default)]
    pub key: Option<String>,
    #[serde(default)]
    pub size: i64,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub part_size: i64,
    #[serde(default)]
    pub part_count: i32,
    #[serde(default)]
    pub presign_minutes: i32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcwsIssue {
    pub id: i64,
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub steps: Option<String>,
    #[serde(default)]
    pub product: Option<String>,
    #[serde(default)]
    pub severity: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub reporter: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcwsIssueList {
    #[serde(default)]
    pub issues: Vec<NcwsIssue>,
    #[serde(default)]
    pub products: Vec<String>,
    #[serde(default)]
    pub user: Option<NcwsUser>,
    #[serde(default)]
    pub site_url: Option<String>,
    #[serde(default)]
    pub login_url: Option<String>,
    #[serde(default)]
    pub can_status: bool,
    #[serde(default)]
    pub can_comment: bool,
    #[serde(default)]
    pub can_delete_comments: bool,
    #[serde(default)]
    pub can_edit: bool,
    #[serde(default)]
    pub can_edit_any: bool,
    #[serde(default)]
    pub can_delete: bool,
    #[serde(default)]
    pub is_developer: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcwsIssueComment {
    pub id: i64,
    #[serde(default)]
    pub issue_id: i64,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub author_id: Option<String>,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub developer: bool,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub read: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcwsIssueComments {
    #[serde(default)]
    pub comments: Vec<NcwsIssueComment>,
    #[serde(default)]
    pub user: Option<NcwsUser>,
    #[serde(default)]
    pub can_modify: bool,
    #[serde(default)]
    pub can_delete_comments: bool,
}

// ------------------------------------------------------------ transport ---

struct Transport {
    base_url: String,
    cookie: RefCell<String>,
    agent_no_redirect: ureq::Agent,
}

impl Transport {
    fn new(base_url: &str) -> Self {
        let base = base_url.trim_end_matches('/').to_string();
        Self {
            base_url: base,
            cookie: RefCell::new(String::new()),
            agent_no_redirect: ureq::AgentBuilder::new().redirects(0).build(),
        }
    }

    fn set_cookie(&self, cookie: &str) {
        *self.cookie.borrow_mut() = cookie.to_string();
    }

    fn store_cookies(&self, response: &ureq::Response) {
        let mut parts = Vec::new();
        for entry in response.all("set-cookie") {
            for line in entry.split(',') {
                let first = line.split(';').next().unwrap_or("").trim();
                let name = first.split('=').next().unwrap_or("").to_ascii_lowercase();
                if name == "nc_session" || name == "nc_remember" {
                    parts.push(first.to_string());
                }
            }
        }
        if !parts.is_empty() {
            self.set_cookie(&parts.join("; "));
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    fn get<T: DeserializeOwned>(&self, path: &str, allow_null: bool) -> Result<Option<T>, NcwsError> {
        self.request(ureq::get(&self.url(path)), path, allow_null, None)
    }

    fn post<T: DeserializeOwned>(&self, path: &str, body: &Value) -> Result<Option<T>, NcwsError> {
        self.send_body(ureq::post(&self.url(path)), path, body)
    }

    fn patch<T: DeserializeOwned>(&self, path: &str, body: &Value) -> Result<Option<T>, NcwsError> {
        self.send_body(ureq::request("PATCH", &self.url(path)), path, body)
    }

    fn delete<T: DeserializeOwned>(&self, path: &str) -> Result<Option<T>, NcwsError> {
        self.request(ureq::delete(&self.url(path)), path, false, None)
    }

    fn send_body<T: DeserializeOwned>(
        &self,
        request: ureq::Request,
        path: &str,
        body: &Value,
    ) -> Result<Option<T>, NcwsError> {
        self.request(request, path, false, Some(body.clone()))
    }

    fn request<T: DeserializeOwned>(
        &self,
        request: ureq::Request,
        _path: &str,
        allow_null: bool,
        body: Option<Value>,
    ) -> Result<Option<T>, NcwsError> {
        let cookie = self.cookie.borrow().clone();
        let mut request = request.set("Accept", "application/json");
        if !cookie.is_empty() {
            request = request.set("Cookie", &cookie);
        }

        let result = match body {
            Some(value) => request.send_json(value),
            None => request.call(),
        };

        match result {
            Ok(response) => {
                self.store_cookies(&response);
                parse_body::<T>(response)
            }
            Err(ureq::Error::Status(status, response)) => {
                self.store_cookies(&response);
                if allow_null && status == 401 {
                    return Ok(None);
                }
                Err(error_from(response, status))
            }
            Err(ureq::Error::Transport(transport)) => Err(NcwsError {
                status: 0,
                code: None,
                message: transport.to_string(),
            }),
        }
    }

    fn redirect_url(&self, path: &str) -> Result<String, NcwsError> {
        let cookie = self.cookie.borrow().clone();
        let mut request = self.agent_no_redirect.get(&self.url(path));
        if !cookie.is_empty() {
            request = request.set("Cookie", &cookie);
        }

        match request.call() {
            Ok(response) => Err(NcwsError {
                status: response.status(),
                code: None,
                message: "The download endpoint did not redirect".into(),
            }),
            Err(ureq::Error::Status(status, response)) => {
                if (300..400).contains(&status) {
                    return response
                        .header("location")
                        .map(|value| value.to_string())
                        .ok_or_else(|| NcwsError {
                            status,
                            code: None,
                            message: "The server returned no location".into(),
                        });
                }
                Err(error_from(response, status))
            }
            Err(ureq::Error::Transport(transport)) => Err(NcwsError {
                status: 0,
                code: None,
                message: transport.to_string(),
            }),
        }
    }
}

fn parse_body<T: DeserializeOwned>(response: ureq::Response) -> Result<Option<T>, NcwsError> {
    let status = response.status();
    let text = response.into_string().map_err(|error| NcwsError {
        status,
        code: None,
        message: error.to_string(),
    })?;

    if text.trim().is_empty() {
        return Ok(None);
    }

    serde_json::from_str::<T>(&text)
        .map(Some)
        .map_err(|error| NcwsError {
            status,
            code: None,
            message: format!("unexpected response body: {error}"),
        })
}

fn error_from(response: ureq::Response, status: u16) -> NcwsError {
    let text = response.into_string().unwrap_or_default();
    let parsed: Option<Value> = serde_json::from_str(&text).ok();
    let code = parsed
        .as_ref()
        .and_then(|value| value.get("code"))
        .and_then(Value::as_str)
        .map(str::to_string);
    let message = parsed
        .as_ref()
        .and_then(|value| value.get("message"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| format!("HTTP {status}"));

    NcwsError {
        status,
        code,
        message,
    }
}

// ----------------------------------------------------------------- apis ---

pub struct AuthApi<'a> {
    transport: &'a Transport,
}

impl AuthApi<'_> {
    pub fn get_session_user(&self) -> Result<Option<NcwsUser>, NcwsError> {
        let session: Option<Value> = self.transport.get("/api/session", true)?;
        Ok(session
            .and_then(|value| value.get("user").cloned())
            .and_then(|user| serde_json::from_value(user).ok()))
    }

    pub fn logout(&self) -> Result<(), NcwsError> {
        self.transport.post::<Value>("/api/logout", &json!({}))?;
        Ok(())
    }

    pub fn login(
        &self,
        account: &str,
        password: &str,
        remember_me: bool,
    ) -> Result<Option<NcwsLoginResult>, NcwsError> {
        self.transport.post(
            "/api/login",
            &json!({"account": account, "password": password, "rememberMe": remember_me}),
        )
    }

    pub fn login_with_totp(&self, challenge: &str, code: &str) -> Result<Option<NcwsLoginResult>, NcwsError> {
        self.transport
            .post("/api/login/totp", &json!({"challenge": challenge, "code": code}))
    }

    pub fn get_providers(&self) -> Result<Vec<NcwsProvider>, NcwsError> {
        let result: Option<Value> = self.transport.get("/api/auth/providers", false)?;
        Ok(result
            .and_then(|value| value.get("providers").cloned())
            .and_then(|providers| serde_json::from_value(providers).ok())
            .unwrap_or_default())
    }

    pub fn get_oauth_url(&self, provider: &str, bind_code: Option<&str>) -> String {
        match bind_code {
            Some(code) => format!(
                "{}/api/auth/{}?bind={}",
                self.transport.base_url,
                provider,
                urlencode(code)
            ),
            None => format!("{}/api/auth/{}", self.transport.base_url, provider),
        }
    }

    pub fn get_human_challenge(&self) -> Result<Option<NcwsHumanChallenge>, NcwsError> {
        self.transport.get("/api/verify/challenge", false)
    }

    pub fn register(
        &self,
        email: &str,
        user_name: &str,
        password: &str,
        challenge_answer: Option<&str>,
    ) -> Result<(), NcwsError> {
        self.transport.post::<Value>(
            "/api/register",
            &json!({
                "email": email,
                "userName": user_name,
                "password": password,
                "challengeId": "",
                "challengeAnswer": challenge_answer,
            }),
        )?;
        Ok(())
    }

    pub fn verify_email(&self, token: &str) -> Result<(), NcwsError> {
        self.transport.post::<Value>("/api/register/verify", &json!({"token": token}))?;
        Ok(())
    }

    pub fn request_password_reset(
        &self,
        email: &str,
        challenge_answer: Option<&str>,
    ) -> Result<(), NcwsError> {
        self.transport.post::<Value>(
            "/api/password/forgot",
            &json!({"email": email, "challengeId": "", "challengeAnswer": challenge_answer}),
        )?;
        Ok(())
    }

    pub fn reset_password(&self, token: &str, password: &str) -> Result<(), NcwsError> {
        self.transport
            .post::<Value>("/api/password/reset", &json!({"token": token, "password": password}))?;
        Ok(())
    }
}

pub struct ProfileApi<'a> {
    transport: &'a Transport,
}

impl ProfileApi<'_> {
    pub fn get(&self) -> Result<Option<NcwsProfile>, NcwsError> {
        self.transport.get("/api/profile", false)
    }

    pub fn set_name(&self, user_name: &str) -> Result<Option<String>, NcwsError> {
        let result: Option<Value> = self
            .transport
            .post("/api/profile/name", &json!({"userName": user_name}))?;
        Ok(result
            .and_then(|value| value.get("userName").cloned())
            .and_then(|value| serde_json::from_value(value).ok()))
    }

    pub fn set_avatar(&self, avatar: Option<&str>) -> Result<Option<String>, NcwsError> {
        let result: Option<Value> = self
            .transport
            .post("/api/profile/avatar", &json!({"avatar": avatar}))?;
        Ok(result
            .and_then(|value| value.get("avatar").cloned())
            .and_then(|value| serde_json::from_value(value).ok()))
    }

    pub fn sync_avatar(&self, provider: &str) -> Result<Option<String>, NcwsError> {
        let result: Option<Value> = self
            .transport
            .post("/api/profile/avatar/sync", &json!({"provider": provider}))?;
        Ok(result
            .and_then(|value| value.get("avatar").cloned())
            .and_then(|value| serde_json::from_value(value).ok()))
    }

    pub fn change_password(&self, current_password: &str, new_password: &str) -> Result<(), NcwsError> {
        self.transport.post::<Value>(
            "/api/profile/password",
            &json!({"currentPassword": current_password, "newPassword": new_password}),
        )?;
        Ok(())
    }

    pub fn set_theme(&self, theme: &Value) -> Result<(), NcwsError> {
        self.transport.post::<Value>("/api/profile/theme", &json!({"theme": theme}))?;
        Ok(())
    }

    pub fn get_identities(&self) -> Result<Vec<NcwsIdentity>, NcwsError> {
        let result: Option<Value> = self.transport.get("/api/profile/identities", false)?;
        Ok(result
            .and_then(|value| value.get("providers").cloned())
            .and_then(|providers| serde_json::from_value(providers).ok())
            .unwrap_or_default())
    }

    pub fn start_identity_bind(&self, provider: &str) -> Result<Option<NcwsBindTicket>, NcwsError> {
        self.transport.post(
            &format!("/api/profile/identities/{provider}/bind"),
            &json!({}),
        )
    }

    pub fn unbind_identity(&self, provider: &str) -> Result<(), NcwsError> {
        self.transport
            .delete::<Value>(&format!("/api/profile/identities/{provider}"))?;
        Ok(())
    }

    pub fn get_totp_status(&self) -> Result<Option<NcwsTotpStatus>, NcwsError> {
        self.transport.get("/api/profile/totp", false)
    }

    pub fn start_totp(&self, password: &str) -> Result<Option<NcwsTotpSetup>, NcwsError> {
        self.transport.post("/api/profile/totp/start", &json!({"password": password}))
    }

    pub fn confirm_totp(&self, code: &str) -> Result<Vec<String>, NcwsError> {
        let result: Option<Value> = self
            .transport
            .post("/api/profile/totp/confirm", &json!({"code": code}))?;
        Ok(result
            .and_then(|value| value.get("recoveryCodes").cloned())
            .and_then(|codes| serde_json::from_value(codes).ok())
            .unwrap_or_default())
    }

    pub fn disable_totp(&self, password: &str, code: &str) -> Result<(), NcwsError> {
        self.transport.post::<Value>(
            "/api/profile/totp/disable",
            &json!({"password": password, "code": code}),
        )?;
        Ok(())
    }
}

pub struct ModsApi<'a> {
    transport: &'a Transport,
}

impl ModsApi<'_> {
    pub fn search(&self, query: Option<&str>) -> Result<Vec<NcwsModSummary>, NcwsError> {
        let path = match query {
            Some(text) if !text.is_empty() => format!("/api/mods?q={}", urlencode(text)),
            _ => "/api/mods".to_string(),
        };
        let result: Option<Value> = self.transport.get(&path, false)?;
        Ok(result
            .and_then(|value| value.get("mods").cloned())
            .and_then(|mods| serde_json::from_value(mods).ok())
            .unwrap_or_default())
    }

    pub fn get(&self, project_id: &str) -> Result<Option<NcwsModDetail>, NcwsError> {
        self.transport.get(&format!("/api/mods/{project_id}"), false)
    }

    pub fn get_by_name(&self, name: &str) -> Result<Option<NcwsModDetail>, NcwsError> {
        self.transport
            .get(&format!("/api/mods/by-name/{}", urlencode(name)), false)
    }

    pub fn get_field(&self, project_id: &str, field: &str) -> Result<Option<Value>, NcwsError> {
        let result: Option<Value> = self
            .transport
            .get(&format!("/api/mods/{project_id}/field/{field}"), false)?;
        Ok(result.and_then(|value| value.get("value").cloned()))
    }

    pub fn get_file_url(&self, version_id: &str) -> Result<String, NcwsError> {
        self.transport
            .redirect_url(&format!("/api/mods/versions/{version_id}/file"))
    }

    pub fn create_project(
        &self,
        name: &str,
        description: Option<&str>,
    ) -> Result<Option<NcwsModProject>, NcwsError> {
        self.transport
            .post("/api/mods", &json!({"name": name, "description": description}))
    }

    pub fn update_field(
        &self,
        project_id: &str,
        field: &str,
        value: &Value,
    ) -> Result<Option<NcwsModDetail>, NcwsError> {
        self.transport
            .patch(&format!("/api/mods/{project_id}"), &json!({"field": field, "value": value}))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn create_version(
        &self,
        project_id: &str,
        version_number: &str,
        version_name: Option<&str>,
        release_channel: Option<&str>,
        changelog: Option<&str>,
        requires_mod_api: bool,
        game_versions: &[String],
        loader_versions: &[String],
        dependencies: Option<&Value>,
    ) -> Result<Option<NcwsModVersion>, NcwsError> {
        self.transport.post(
            &format!("/api/mods/{project_id}/versions"),
            &json!({
                "versionNumber": version_number,
                "versionName": version_name,
                "releaseChannel": release_channel,
                "changelog": changelog,
                "requiresModApi": requires_mod_api,
                "gameVersions": game_versions,
                "loaderVersions": loader_versions,
                "dependencies": dependencies,
            }),
        )
    }

    pub fn prepare_file(
        &self,
        version_id: &str,
        size: i64,
        content_type: &str,
        extension: &str,
    ) -> Result<Option<NcwsUploadTicket>, NcwsError> {
        self.transport.post(
            &format!("/api/mods/versions/{version_id}/file"),
            &json!({"size": size, "contentType": content_type, "extension": extension}),
        )
    }

    pub fn get_file_part_url(&self, version_id: &str, part_number: i32) -> Result<String, NcwsError> {
        let result: Option<Value> = self.transport.get(
            &format!("/api/mods/versions/{version_id}/file/parts/{part_number}"),
            false,
        )?;
        result
            .and_then(|value| value.get("url").and_then(Value::as_str).map(str::to_string))
            .ok_or_else(|| NcwsError {
                status: 500,
                code: None,
                message: "The server returned no part url".into(),
            })
    }

    /// Pushes bytes straight to storage through the presigned urls.
    pub fn upload(&self, ticket: &NcwsUploadTicket, data: &[u8], version_id: &str) -> Result<(), NcwsError> {
        if ticket.mode.as_deref() == Some("single") {
            let url = ticket.url.as_deref().ok_or_else(|| NcwsError {
                status: 500,
                code: None,
                message: "The server returned no upload url".into(),
            })?;

            match ureq::put(url).send_bytes(data) {
                Ok(_) => return Ok(()),
                Err(ureq::Error::Status(status, response)) => {
                    return Err(error_from(response, status));
                }
                Err(ureq::Error::Transport(transport)) => {
                    return Err(NcwsError {
                        status: 0,
                        code: None,
                        message: transport.to_string(),
                    });
                }
            }
        }

        let part_size = ticket.part_size.max(1) as usize;
        for part in 1..=ticket.part_count {
            let start = (part as usize - 1) * part_size;
            if start >= data.len() {
                return Err(NcwsError {
                    status: 400,
                    code: None,
                    message: "The content ended before every part was sent".into(),
                });
            }

            let end = usize::min(start + part_size, data.len());
            let url = self.get_file_part_url(version_id, part)?;
            match ureq::put(&url).send_bytes(&data[start..end]) {
                Ok(_) => {}
                Err(ureq::Error::Status(status, response)) => {
                    return Err(error_from(response, status));
                }
                Err(ureq::Error::Transport(transport)) => {
                    return Err(NcwsError {
                        status: 0,
                        code: None,
                        message: transport.to_string(),
                    });
                }
            }
        }

        Ok(())
    }

    pub fn complete_file(&self, version_id: &str) -> Result<Option<NcwsModVersion>, NcwsError> {
        self.transport.post(
            &format!("/api/mods/versions/{version_id}/file/complete"),
            &json!({}),
        )
    }

    pub fn register_external_file(
        &self,
        version_id: &str,
        url: &str,
    ) -> Result<Option<NcwsModVersion>, NcwsError> {
        self.transport.post(
            &format!("/api/mods/versions/{version_id}/file/external"),
            &json!({"url": url}),
        )
    }

    pub fn abort_upload(&self, version_id: &str) -> Result<(), NcwsError> {
        self.transport
            .delete::<Value>(&format!("/api/mods/versions/{version_id}/file"))?;
        Ok(())
    }

    pub fn delete_version(&self, version_id: &str) -> Result<(), NcwsError> {
        self.transport
            .delete::<Value>(&format!("/api/mods/versions/{version_id}"))?;
        Ok(())
    }
}

pub struct IssuesApi<'a> {
    transport: &'a Transport,
}

impl IssuesApi<'_> {
    pub fn list(&self) -> Result<Option<NcwsIssueList>, NcwsError> {
        self.transport.get("/api/issues", false)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn submit(
        &self,
        title: &str,
        description: &str,
        steps: Option<&str>,
        product: Option<&str>,
        contact: Option<&str>,
        severity: Option<&str>,
        challenge_answer: Option<&str>,
    ) -> Result<i64, NcwsError> {
        let result: Option<Value> = self.transport.post(
            "/api/issues/submit",
            &json!({
                "title": title,
                "description": description,
                "steps": steps,
                "product": product,
                "contact": contact,
                "severity": severity,
                "challengeAnswer": challenge_answer,
            }),
        )?;
        Ok(result
            .and_then(|value| value.get("id").and_then(Value::as_i64))
            .unwrap_or(0))
    }

    pub fn set_status(&self, issue_id: i64, status: &str) -> Result<(), NcwsError> {
        self.transport
            .post::<Value>("/api/issues/status", &json!({"id": issue_id, "status": status}))?;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn edit(
        &self,
        issue_id: i64,
        title: &str,
        description: &str,
        steps: Option<&str>,
        product: Option<&str>,
        contact: Option<&str>,
        severity: Option<&str>,
    ) -> Result<(), NcwsError> {
        self.transport.post::<Value>(
            "/api/issues/edit",
            &json!({
                "id": issue_id,
                "title": title,
                "description": description,
                "steps": steps,
                "product": product,
                "contact": contact,
                "severity": severity,
            }),
        )?;
        Ok(())
    }

    pub fn delete(&self, issue_id: i64) -> Result<(), NcwsError> {
        self.transport
            .post::<Value>("/api/issues/delete", &json!({"id": issue_id}))?;
        Ok(())
    }

    pub fn list_comments(&self, issue_id: i64) -> Result<Option<NcwsIssueComments>, NcwsError> {
        self.transport
            .get(&format!("/api/issues/comments?issueId={issue_id}"), false)
    }

    pub fn comment(&self, issue_id: i64, body: &str) -> Result<i64, NcwsError> {
        let result: Option<Value> = self.transport.post(
            "/api/issues/comments",
            &json!({"issueId": issue_id, "body": body}),
        )?;
        Ok(result
            .and_then(|value| value.get("id").and_then(Value::as_i64))
            .unwrap_or(0))
    }

    pub fn mark_read(&self, issue_id: i64) -> Result<(), NcwsError> {
        self.transport
            .post::<Value>("/api/issues/comments/read", &json!({"issueId": issue_id}))?;
        Ok(())
    }

    pub fn delete_comment(&self, comment_id: i64) -> Result<(), NcwsError> {
        self.transport
            .delete::<Value>(&format!("/api/issues/comments/{comment_id}"))?;
        Ok(())
    }
}

pub struct UsersApi<'a> {
    transport: &'a Transport,
}

impl UsersApi<'_> {
    pub fn get(&self, user_name: &str) -> Result<Option<NcwsPublicProfile>, NcwsError> {
        self.transport
            .get(&format!("/api/users/{}", urlencode(user_name)), false)
    }
}

pub struct ContributorsApi<'a> {
    transport: &'a Transport,
}

impl ContributorsApi<'_> {
    pub fn list(&self) -> Result<Vec<NcwsContributor>, NcwsError> {
        let result: Option<Value> = self.transport.get("/api/contributors", false)?;
        Ok(result
            .and_then(|value| value.get("contributors").cloned())
            .and_then(|entries| serde_json::from_value(entries).ok())
            .unwrap_or_default())
    }
}

pub struct NotificationsApi<'a> {
    transport: &'a Transport,
}

impl NotificationsApi<'_> {
    pub fn list(&self) -> Result<Option<NcwsNotificationList>, NcwsError> {
        self.transport.get("/api/notifications", true)
    }

    pub fn ack(&self, notification_id: &str, user_id: &str) -> Result<(), NcwsError> {
        self.transport.post::<Value>(
            &format!("/api/notifications/{notification_id}/ack"),
            &json!({"userId": user_id}),
        )?;
        Ok(())
    }
}

// ---------------------------------------------------------------- client ---

/// One entry point for the whole api.
pub struct NcwsClient {
    transport: Transport,
}

impl NcwsClient {
    pub fn new(base_url: &str) -> Self {
        Self {
            transport: Transport::new(base_url),
        }
    }

    pub fn with_default_base_url() -> Self {
        Self::new(DEFAULT_BASE_URL)
    }

    pub fn base_url(&self) -> &str {
        &self.transport.base_url
    }

    pub fn set_session_cookie(&self, cookie: &str) {
        self.transport.set_cookie(cookie);
    }

    pub fn auth(&self) -> AuthApi<'_> {
        AuthApi {
            transport: &self.transport,
        }
    }

    pub fn profile(&self) -> ProfileApi<'_> {
        ProfileApi {
            transport: &self.transport,
        }
    }

    pub fn mods(&self) -> ModsApi<'_> {
        ModsApi {
            transport: &self.transport,
        }
    }

    pub fn issues(&self) -> IssuesApi<'_> {
        IssuesApi {
            transport: &self.transport,
        }
    }

    pub fn users(&self) -> UsersApi<'_> {
        UsersApi {
            transport: &self.transport,
        }
    }

    pub fn contributors(&self) -> ContributorsApi<'_> {
        ContributorsApi {
            transport: &self.transport,
        }
    }

    pub fn notifications(&self) -> NotificationsApi<'_> {
        NotificationsApi {
            transport: &self.transport,
        }
    }
}

impl Default for NcwsClient {
    fn default() -> Self {
        Self::with_default_base_url()
    }
}

fn urlencode(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}
