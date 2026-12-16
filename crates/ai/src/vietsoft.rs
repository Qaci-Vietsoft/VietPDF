//! VietSoft AI: the platform's AI through the V-Eco SDK (`fsdk::ai`, V-Eco change
//! ai-cloud-or-local). Nothing to set up: opened by VietLauncher, VietPDF exchanges the launch
//! code for the signed-in VietSoft session once, and the account's choice decides where the AI
//! runs (V-Eco's server, or the AI on this computer that VietLauncher provides). No API key.

use std::sync::OnceLock;

use serde_json::Value;

use crate::Error;

const NAME: &str = "VietSoft AI";

fn runtime() -> Result<&'static tokio::runtime::Runtime, Error> {
    static RUNTIME: OnceLock<Option<tokio::runtime::Runtime>> = OnceLock::new();
    RUNTIME
        .get_or_init(|| tokio::runtime::Builder::new_current_thread().enable_all().build().ok())
        .as_ref()
        .ok_or(Error::Network { provider: NAME, message: "không khởi động được bộ chạy nền".into() })
}

/// What VietPDF asks of the account: who it is, a refresh token, and the AI.
pub const SCOPES: &str = "openid offline_access ai";
/// VietPDF's own loopback address for a browser sign-in; VietMail and VietCalendar share 47280.
pub const REDIRECT_URI: &str = "http://127.0.0.1:47281/callback";

/// The session from VietLauncher's launch code, exchanged once (the code works only once). The
/// first time, before the account has agreed to these scopes, the browser asks once.
async fn session() -> Result<Option<fsdk::Session>, Error> {
    static SESSION: tokio::sync::Mutex<Option<fsdk::Session>> = tokio::sync::Mutex::const_new(None);
    let failed = |e: fsdk::Error| Error::Network { provider: NAME, message: e.to_string() };
    let mut held = SESSION.lock().await;
    if held.is_none()
        && let Some(launch) = fsdk::Launch::from_env()
    {
        let config = fsdk::Config::from_env().map_err(failed)?.scopes(SCOPES).redirect_uri(REDIRECT_URI);
        let session = match fsdk::session_from_launch(&config, &launch).await {
            Err(fsdk::Error::ConsentRequired) => fsdk::login_with_browser(&config).await.map_err(failed)?,
            other => other.map_err(failed)?,
        };
        *held = Some(session);
    }
    Ok(held.clone())
}

/// Whether VietSoft AI can be asked here: opened by VietLauncher (signed in), or with
/// VietLauncher's AI on this computer.
pub fn available() -> bool {
    fsdk::Launch::from_env().is_some() || std::env::var_os("FECO_AI_URL").is_some_and(|v| !v.is_empty())
}

/// The answer to the OpenAI-style `messages`.
pub(crate) fn chat(messages: &Value) -> Result<String, Error> {
    if !available() {
        return Err(Error::NotLaunched);
    }
    runtime()?.block_on(async {
        let session = session().await?;
        let ai = fsdk::ai(session.as_ref()).await.map_err(|e| Error::Network { provider: NAME, message: e.to_string() })?;
        ai.chat(messages).await.map_err(|e| Error::Refused { provider: NAME, status: 0, message: e.to_string() })
    })
}
