use crate::credentials::{Credentials, Keychain, Vault};
use crate::library::Repository;
use chrono::{DateTime, Utc};
use reqwest::blocking::{Client, Request, Response};
use reqwest::header::{ACCEPT, AUTHORIZATION, HeaderValue};
use reqwest::{Method, StatusCode, Url, redirect};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;

const JSON: &str = "application/vnd.github+json";
const STARS: &str = "application/vnd.github.star+json";
const HTML: &str = "application/vnd.github.html+json";
const PAGE_SIZE: usize = 100;

#[derive(Debug, PartialEq)]
pub enum Error {
    Keychain(i32),
    InvalidCredential,
    MissingToken,
    InvalidToken,
    WrongAccount,
    InvalidName,
    InvalidResponse,
    Network,
    Interrupted,
    RateLimit(Option<DateTime<Utc>>),
    Permission(String),
    Http(u16),
    #[cfg(not(target_os = "macos"))]
    Unsupported,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct User {
    pub id: u64,
    pub login: String,
}

#[derive(Deserialize)]
struct Owner {
    login: String,
    avatar_url: String,
}

#[derive(Deserialize)]
struct Star {
    starred_at: Option<DateTime<Utc>>,
    repo: RemoteRepo,
}

// GitHub's wire format is separate from the camelCase v1 archive contract.
#[derive(Deserialize)]
struct RemoteRepo {
    id: i64,
    name: String,
    full_name: String,
    description: Option<String>,
    html_url: String,
    stargazers_count: i64,
    forks: Option<i64>,
    forks_count: Option<i64>,
    language: Option<String>,
    topics: Option<Vec<String>>,
    owner: Owner,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    pushed_at: Option<DateTime<Utc>>,
}

impl From<Star> for Repository {
    fn from(star: Star) -> Self {
        let repo = star.repo;
        Self {
            id: repo.id,
            name: repo.name,
            full_name: repo.full_name,
            description_text: repo.description,
            html_url: repo.html_url,
            stars: repo.stargazers_count,
            forks: repo.forks.or(repo.forks_count).unwrap_or_default(),
            language: repo.language,
            topics: repo.topics.unwrap_or_default(),
            owner_login: repo.owner.login,
            owner_avatar_url: repo.owner.avatar_url,
            created_at: repo.created_at,
            updated_at: repo.updated_at,
            pushed_at: repo.pushed_at,
            starred_at: star.starred_at,
            manual_category_id: None,
            notes: String::new(),
            last_viewed_at: None,
        }
    }
}

fn repository_name(full_name: &str) -> Result<&str, Error> {
    let (owner, repo) = full_name.split_once('/').ok_or(Error::InvalidName)?;
    for part in [owner, repo] {
        if matches!(part, "" | "." | "..")
            || !part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        {
            return Err(Error::InvalidName);
        }
    }
    Ok(full_name)
}

#[derive(Clone)]
pub struct GitHub {
    send: Arc<dyn Fn(Request) -> Result<Response, Error> + Send + Sync>,
    credentials: Arc<dyn Credentials>,
    pub account_id: Option<u64>,
}

impl GitHub {
    pub fn new(direct: bool) -> Result<Self, Error> {
        let mut builder = Client::builder();
        if direct {
            builder = builder.no_proxy();
        }
        let client = builder
            .user_agent(concat!("StarMagpie/", env!("CARGO_PKG_VERSION")))
            .https_only(true)
            .redirect(redirect::Policy::none())
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|_| Error::Network)?;
        Ok(Self {
            send: Arc::new(move |request| client.execute(request).map_err(|_| Error::Network)),
            credentials: Arc::new(Keychain),
            account_id: None,
        })
    }

    pub fn set_direct(&mut self, direct: bool) -> Result<(), Error> {
        self.send = Self::new(direct)?.send;
        Ok(())
    }

    fn token(&self) -> Result<String, Error> {
        let id = self.account_id.ok_or(Error::MissingToken)?;
        Vault::load(self.credentials.as_ref())?.token(id)
    }

    pub fn restore_session(&self, try_swift: bool) -> Result<Vec<User>, Error> {
        let old = if let Some(raw) = self.credentials.load()? {
            if let Some(vault) = Vault::decode(&raw)? {
                return Ok(vault.users());
            }
            Some(raw)
        } else if try_swift {
            self.credentials.load_swift()?
        } else {
            None
        };
        let Some(token) = old else {
            return Ok(Vec::new());
        };
        let user = self.validate(&token)?;
        let mut vault = Vault::default();
        vault.insert(&user, &token);
        vault.save(self.credentials.as_ref())?;
        Ok(vec![user])
    }

    fn validate(&self, token: &str) -> Result<User, Error> {
        if token.is_empty() {
            return Err(Error::MissingToken);
        }
        let response = self.request(Method::GET, "/user", JSON, token)?;
        let user: User = serde_json::from_slice(&response.bytes().map_err(|_| Error::Network)?)
            .map_err(|_| Error::InvalidResponse)?;
        if user.id == 0 || user.login.is_empty() {
            return Err(Error::InvalidResponse);
        }
        Ok(user)
    }

    pub fn connect(&self, input: &str, expected: Option<u64>) -> Result<User, Error> {
        let token = input.trim();
        let user = self.validate(token)?;
        if expected.is_some_and(|id| id != user.id) {
            return Err(Error::WrongAccount);
        }
        // A successful explicit sign-in can replace a legacy token that failed validation.
        let mut vault = match self.credentials.load()? {
            Some(raw) => Vault::decode(&raw)?.unwrap_or_default(),
            None => Vault::default(),
        };
        vault.insert(&user, token);
        vault.save(self.credentials.as_ref())?;
        Ok(user)
    }

    pub fn sign_out(&self, id: u64) -> Result<(), Error> {
        let mut vault = Vault::load(self.credentials.as_ref())?;
        vault.remove(id);
        vault.save(self.credentials.as_ref())
    }

    pub fn latest_version(&self) -> Result<semver::Version, Error> {
        #[derive(Deserialize)]
        struct Release {
            tag_name: String,
        }
        let url = Url::parse("https://api.github.com/repos/YangsonHung/starmagpie/releases/latest")
            .unwrap();
        let mut request = Request::new(Method::GET, url);
        request
            .headers_mut()
            .insert(ACCEPT, HeaderValue::from_static(JSON));
        let response = (self.send)(request)?;
        if !response.status().is_success() {
            return Err(Error::Http(response.status().as_u16()));
        }
        let release: Release =
            serde_json::from_reader(response).map_err(|_| Error::InvalidResponse)?;
        semver::Version::parse(release.tag_name.trim_start_matches('v'))
            .map_err(|_| Error::InvalidResponse)
    }

    pub fn stars(&self) -> Result<Vec<Repository>, Error> {
        let token = self.token()?;
        let mut all = Vec::new();
        for page in 1.. {
            let path = format!("/user/starred?page={page}&per_page={PAGE_SIZE}&sort=updated");
            let response = self.request(Method::GET, &path, STARS, &token)?;
            let bytes = response.bytes().map_err(|_| Error::Network)?;
            let stars: Vec<Star> =
                serde_json::from_slice(&bytes).map_err(|_| Error::InvalidResponse)?;
            let last = stars.len() < PAGE_SIZE;
            all.extend(stars.into_iter().map(Repository::from));
            if last {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        Ok(all)
    }

    pub fn unstar(&self, full_name: &str) -> Result<(), Error> {
        let name = repository_name(full_name)?;
        self.request(
            Method::DELETE,
            &format!("/user/starred/{name}"),
            JSON,
            &self.token()?,
        )?;
        Ok(())
    }

    pub fn readme(&self, full_name: &str) -> Result<Option<String>, Error> {
        let name = repository_name(full_name)?;
        let path = format!("/repos/{name}/readme");
        let response = match self.request(Method::GET, &path, HTML, &self.token()?) {
            Err(Error::Http(404)) => return Ok(None),
            result => result?,
        };
        let bytes = response.bytes().map_err(|_| Error::Network)?;
        let html = String::from_utf8(bytes.to_vec()).map_err(|_| Error::InvalidResponse)?;
        Ok((!html.trim().is_empty()).then_some(html))
    }

    pub fn avatar(&self, address: &str) -> Option<cpui::Bitmap> {
        let mut url = Url::parse(address).ok()?;
        if url.scheme() != "https" || url.host_str() != Some("avatars.githubusercontent.com") {
            return None;
        }
        url.query_pairs_mut().append_pair("s", "80");
        // Only API requests carry credentials. Even an imported avatar cannot opt in.
        let response = (self.send)(Request::new(Method::GET, url)).ok()?;
        if !response.status().is_success() {
            return None;
        }
        let bytes = response.bytes().ok()?;
        match &bytes[..] {
            [0x89, b'P', b'N', b'G', ..] => cpui::Bitmap::from_png(&bytes).ok(),
            [0xff, 0xd8, ..] => cpui::Bitmap::from_jpeg(&bytes).ok(),
            [b'R', b'I', b'F', b'F', ..] => cpui::Bitmap::from_webp(&bytes).ok(),
            _ => None,
        }
    }

    fn request(
        &self,
        method: Method,
        path: &str,
        accept: &'static str,
        token: &str,
    ) -> Result<Response, Error> {
        let url =
            Url::parse(&format!("https://api.github.com{path}")).map_err(|_| Error::InvalidName)?;
        let mut request = Request::new(method, url);
        let mut auth =
            HeaderValue::from_str(&format!("Bearer {token}")).map_err(|_| Error::InvalidToken)?;
        auth.set_sensitive(true);
        let headers = request.headers_mut();
        headers.insert(AUTHORIZATION, auth);
        headers.insert(ACCEPT, HeaderValue::from_static(accept));
        headers.insert(
            "X-GitHub-Api-Version",
            HeaderValue::from_static("2022-11-28"),
        );
        let response = (self.send)(request)?;
        let headers = response.headers();
        match response.status() {
            code if code.is_success() => Ok(response),
            StatusCode::UNAUTHORIZED => Err(Error::InvalidToken),
            code if code == StatusCode::TOO_MANY_REQUESTS
                || (code == StatusCode::FORBIDDEN
                    && headers
                        .get("X-RateLimit-Remaining")
                        .is_some_and(|h| h == "0")) =>
            {
                let reset = headers
                    .get("X-RateLimit-Reset")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|value| value.parse().ok())
                    .and_then(|seconds| DateTime::from_timestamp(seconds, 0));
                Err(Error::RateLimit(reset))
            }
            StatusCode::FORBIDDEN => {
                let mut details = Vec::new();
                if let Some(permissions) = headers
                    .get("X-Accepted-GitHub-Permissions")
                    .and_then(|h| h.to_str().ok())
                {
                    details.push(format!("X-Accepted-GitHub-Permissions: {permissions}"));
                }
                #[derive(Deserialize)]
                struct Denied {
                    message: String,
                }
                if let Ok(denied) = serde_json::from_reader::<_, Denied>(response) {
                    details.insert(0, denied.message);
                }
                Err(Error::Permission(details.join(" ")))
            }
            status => Err(Error::Http(status.as_u16())),
        }
    }
}

#[cfg(test)]
impl GitHub {
    fn set_test_token(&mut self, token: &str) {
        let mut vault = Vault::default();
        vault.insert(
            &User {
                id: 1,
                login: "octocat".into(),
            },
            token,
        );
        vault.save(self.credentials.as_ref()).unwrap();
        self.account_id = Some(1);
    }

    pub fn mock(send: impl Fn(Request) -> Result<Response, Error> + Send + Sync + 'static) -> Self {
        Self::mock_with_swift(|| Ok(None), send)
    }

    pub fn mock_with_swift(
        read_swift: impl Fn() -> Result<Option<String>, Error> + Send + Sync + 'static,
        send: impl Fn(Request) -> Result<Response, Error> + Send + Sync + 'static,
    ) -> Self {
        struct Memory {
            rust: std::sync::Mutex<Option<String>>,
            swift: Box<dyn Fn() -> Result<Option<String>, Error> + Send + Sync>,
        }

        impl Credentials for Memory {
            fn load(&self) -> Result<Option<String>, Error> {
                Ok(self.rust.lock().unwrap().clone())
            }

            fn load_swift(&self) -> Result<Option<String>, Error> {
                (self.swift)()
            }

            fn save(&self, token: &str) -> Result<(), Error> {
                *self.rust.lock().unwrap() = Some(token.to_owned());
                Ok(())
            }

            fn remove(&self) -> Result<(), Error> {
                *self.rust.lock().unwrap() = None;
                Ok(())
            }
        }

        Self {
            send: Arc::new(send),
            account_id: None,
            credentials: Arc::new(Memory {
                rust: std::sync::Mutex::new(None),
                swift: Box::new(read_swift),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn response(status: u16, text: impl Into<String>) -> Result<Response, Error> {
        Ok(http::Response::builder()
            .status(status)
            .body(text.into())
            .unwrap()
            .into())
    }

    fn starred_page(start: usize, count: usize) -> String {
        let rows: Vec<_> = (start..start + count).map(|id| json!({
            "starred_at": "2024-04-05T14:00:00Z",
            "repo": {
                "id": id, "name": format!("Repo{id}"), "full_name": format!("octocat/Repo{id}"),
                "html_url": format!("https://github.com/octocat/Repo{id}"),
                "owner": { "login": "octocat", "avatar_url": "https://avatars.githubusercontent.com/u/1" },
                "stargazers_count": 22, "forks_count": 8,
                "created_at": "2024-01-01T00:00:00Z", "updated_at": "2024-02-03T00:00:00Z"
            }
        })).collect();
        serde_json::to_string(&rows).unwrap()
    }

    #[test]
    fn existing_rust_login_never_requests_swift_access() {
        let mut api = GitHub::mock_with_swift(
            || panic!("unexpected Keychain prompt"),
            |_| panic!("unexpected network request"),
        );
        api.set_test_token("existing");
        assert_eq!(api.restore_session(true).unwrap()[0].id, 1);
        api.sign_out(1).unwrap();
        assert_eq!(api.restore_session(false), Ok(vec![]));
    }

    #[test]
    fn failed_swift_login_does_not_create_rust_credentials() {
        let denied = GitHub::mock_with_swift(
            || Err(Error::Keychain(-128)),
            |_| panic!("unexpected network request"),
        );
        assert_eq!(denied.restore_session(true), Err(Error::Keychain(-128)));
        assert!(denied.credentials.load().unwrap().is_none());

        let expired = GitHub::mock_with_swift(|| Ok(Some("expired".into())), |_| response(401, ""));
        assert_eq!(expired.restore_session(true), Err(Error::InvalidToken));
        assert!(expired.credentials.load().unwrap().is_none());
    }

    #[test]
    fn replacing_a_token_validates_before_writing() {
        let mut api = GitHub::mock(|request| {
            assert_eq!(request.url().as_str(), "https://api.github.com/user");
            assert!(request.headers()[AUTHORIZATION].is_sensitive());
            if request.headers()[AUTHORIZATION] == "Bearer accepted" {
                response(200, r#"{"id":1,"login":"octocat"}"#)
            } else {
                response(401, "")
            }
        });
        assert!(api.credentials.load().unwrap().is_none());
        api.account_id = Some(api.connect(" accepted\n", None).unwrap().id);
        assert_eq!(api.connect("rejected", Some(1)), Err(Error::InvalidToken));
        assert_eq!(api.connect("accepted", Some(2)), Err(Error::WrongAccount));
        assert_eq!(api.token().unwrap(), "accepted");
        api.sign_out(1).unwrap();
        assert_eq!(api.stars(), Err(Error::MissingToken));
    }

    #[test]
    fn legacy_login_is_validated_once_and_release_check_is_anonymous() {
        let api = GitHub::mock_with_swift(
            || panic!("unexpected legacy read"),
            |request| match request.url().path() {
                "/user" => response(200, r#"{"id":7,"login":"sample"}"#),
                "/repos/YangsonHung/starmagpie/releases/latest" => {
                    assert!(!request.headers().contains_key(AUTHORIZATION));
                    response(200, r#"{"tag_name":"v0.10.0"}"#)
                }
                _ => panic!("unexpected request"),
            },
        );
        api.credentials.save("legacy").unwrap();
        assert_eq!(api.restore_session(true).unwrap()[0].id, 7);
        assert!(
            Vault::load(api.credentials.as_ref())
                .unwrap()
                .token(7)
                .is_ok()
        );
        assert!(api.latest_version().unwrap() > semver::Version::new(0, 9, 0));
    }

    #[test]
    fn pagination_only_returns_complete_results() {
        for fail in [false, true] {
            let mut api = GitHub::mock(move |request| {
                assert_eq!(request.method(), Method::GET);
                assert_eq!(request.headers()[ACCEPT], STARS);
                assert_eq!(request.headers()["X-GitHub-Api-Version"], "2022-11-28");
                assert_eq!(request.url().path(), "/user/starred");
                match request.url().query().unwrap() {
                    "page=1&per_page=100&sort=updated" => response(200, starred_page(1, 100)),
                    "page=2&per_page=100&sort=updated" if fail => Err(Error::Network),
                    "page=2&per_page=100&sort=updated" => response(200, starred_page(101, 2)),
                    _ => panic!("unexpected page"),
                }
            });
            api.set_test_token("accepted");
            let result = api.stars();
            if fail {
                assert_eq!(result, Err(Error::Network));
            } else {
                let rows = result.unwrap();
                assert_eq!(rows.len(), 102);
                assert_eq!(rows[101].id, 102);
                assert_eq!(rows[0].forks, 8);
                assert!(rows[0].topics.is_empty());
                assert_eq!(
                    rows[0].starred_at.unwrap().to_rfc3339(),
                    "2024-04-05T14:00:00+00:00"
                );
            }
        }
    }

    #[test]
    fn readme_unstar_and_avatar_use_separate_requests() {
        let mut api = GitHub::mock(|request| match request.url().path() {
            "/repos/octocat/Atlas/readme" => {
                assert_eq!(request.headers()[ACCEPT], HTML);
                response(200, "<h1>Atlas</h1>")
            }
            "/repos/octocat/Empty/readme" => response(200, "  "),
            "/repos/octocat/Missing/readme" => response(404, ""),
            "/user/starred/octocat/Atlas" => {
                assert_eq!(request.method(), Method::DELETE);
                assert_eq!(request.headers()[ACCEPT], JSON);
                assert!(request.headers().contains_key(AUTHORIZATION));
                response(204, "")
            }
            "/u/1" => {
                assert!(!request.headers().contains_key(AUTHORIZATION));
                response(200, "bad image")
            }
            _ => panic!("unexpected request"),
        });
        api.set_test_token("accepted");
        assert_eq!(
            api.readme("octocat/Atlas").unwrap().as_deref(),
            Some("<h1>Atlas</h1>")
        );
        assert_eq!(api.readme("octocat/Empty"), Ok(None));
        assert_eq!(api.readme("octocat/Missing"), Ok(None));
        api.unstar("octocat/Atlas").unwrap();
        for invalid in ["owner", "/repo", "owner/", "o/../r", "a/b?c", "a/.."] {
            assert_eq!(api.unstar(invalid), Err(Error::InvalidName));
        }
        assert!(
            api.avatar("https://avatars.githubusercontent.com/u/1")
                .is_none()
        );
        assert!(api.avatar("https://example.invalid/image").is_none());
    }

    #[test]
    fn distinguishes_permissions_from_rate_limits() {
        let mut api = GitHub::mock(|req| {
            let response = http::Response::builder().status(403);
            if req.url().path().ends_with("/Limited") {
                Ok(response
                    .header("X-RateLimit-Remaining", "0")
                    .header("X-RateLimit-Reset", "1700000000")
                    .body("")
                    .unwrap()
                    .into())
            } else {
                Ok(response
                    .header("X-Accepted-GitHub-Permissions", "starring=write")
                    .body(r#"{"message":"Missing permission"}"#)
                    .unwrap()
                    .into())
            }
        });
        api.set_test_token("accepted");
        assert_eq!(
            api.unstar("test/Limited"),
            Err(Error::RateLimit(DateTime::from_timestamp(1700000000, 0)))
        );
        assert_eq!(
            api.unstar("test/Private"),
            Err(Error::Permission(
                "Missing permission X-Accepted-GitHub-Permissions: starring=write".into()
            ))
        );
    }
}
