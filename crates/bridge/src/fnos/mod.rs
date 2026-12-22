//! fnOS exposes an administrator-only Unix socket and the usual separate mobile bridge.
mod neighbors;
mod store;

use self::store::{Manager, Store};
use crate::{Shared, WakeError, bridge_routes, config::Entry, wake_device};
use anyhow::{Context, Result, ensure};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, FromRef, Path, Request, State},
    http::{HeaderMap, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post, put},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    env, fs,
    os::unix::fs::{FileTypeExt, PermissionsExt},
    path::PathBuf,
};
use tokio::net::{TcpListener, UnixListener};

type ApiResult = Result<Json<Value>, (StatusCode, &'static str)>;

fn single<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    let mut values = headers.get_all(name).iter();
    let value = values.next()?.to_str().ok()?;
    values.next().is_none().then_some(value)
}

// Only the fnOS gateway reaches this socket. The TCP router never accepts these headers for auth.
async fn admin(req: Request, next: Next) -> Response {
    let h = req.headers();
    let authorized = single(h, "x-trim-isadmin") == Some("true")
        && single(h, "x-trim-userid").is_some_and(|id| id.parse::<u32>().is_ok());
    let api = req.uri().path().starts_with("/app/wakey/api/");
    let allowed = !api
        || (single(h, "x-wakey-ui") == Some("1")
            && (!h.contains_key("sec-fetch-site")
                || single(h, "sec-fetch-site") == Some("same-origin")));
    let mut response = if authorized && allowed {
        next.run(req).await
    } else {
        (StatusCode::FORBIDDEN, "请使用飞牛管理员账号打开 Wakey。").into_response()
    };
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, "no-store".parse().unwrap());
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, "nosniff".parse().unwrap());
    headers.insert(header::CONTENT_SECURITY_POLICY,
        "default-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'self'; form-action 'self'".parse().unwrap());
    response
}

async fn state(State(manager): State<Manager>) -> Json<Value> {
    Json(manager.0.read().unwrap().state())
}

async fn nearby() -> ApiResult {
    let items = neighbors::discover().map_err(|_| {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            "无法读取 NAS 的邻居记录，请手动填写 MAC 地址。",
        )
    })?;
    Ok(Json(json!(items)))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Update {
    revision: String,
    devices: Vec<Entry>,
}

const CONFLICT: (StatusCode, &str) = (
    StatusCode::CONFLICT,
    "设备或令牌已在别处修改。请刷新页面后重试。",
);
const WRITE_ERROR: (StatusCode, &str) = (
    StatusCode::INTERNAL_SERVER_ERROR,
    "保存失败，请检查 NAS 配置目录权限和可用空间。",
);

async fn save(State(manager): State<Manager>, Json(update): Json<Update>) -> ApiResult {
    let mut store = manager.0.write().unwrap();
    if update.revision != store.revision {
        return Err(CONFLICT);
    }
    store.save(update.devices).map_err(|err| {
        if err.downcast_ref::<std::io::Error>().is_some() {
            WRITE_ERROR
        } else {
            (
                StatusCode::BAD_REQUEST,
                "请检查设备 ID 是否重复、MAC 地址是否有效，以及广播和控制地址的格式。",
            )
        }
    })?;
    Ok(Json(store.state()))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Revision {
    revision: String,
}

async fn rotate(State(manager): State<Manager>, Json(body): Json<Revision>) -> ApiResult {
    let mut store = manager.0.write().unwrap();
    if body.revision != store.revision {
        return Err(CONFLICT);
    }
    store.rotate().map_err(|_| WRITE_ERROR)?;
    Ok(Json(store.state()))
}

async fn reveal(State(manager): State<Manager>) -> Json<Value> {
    Json(json!({"token": manager.0.read().unwrap().token()}))
}

async fn wake(
    State(config): State<Shared>,
    Path(id): Path<String>,
) -> Result<StatusCode, WakeError> {
    let device = config.devices.get(&id).ok_or(WakeError::UnknownDevice)?;
    wake_device(device).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn management(ui: PathBuf, manager: Manager) -> Result<Router> {
    let mut admin_routes = Router::new()
        .route("/app/wakey/api/state", get(state))
        .route("/app/wakey/api/neighbors", get(nearby))
        .route("/app/wakey/api/devices", put(save))
        .route("/app/wakey/api/devices/{id}/wake", post(wake))
        .route("/app/wakey/api/token", post(reveal))
        .route("/app/wakey/api/token/rotate", post(rotate))
        .layer(DefaultBodyLimit::max(1024 * 1024));
    // No generic file server: secrets and config are never static assets.
    for (url, file, mime) in [
        ("/app/wakey", "index.html", "text/html; charset=utf-8"),
        ("/app/wakey/", "index.html", "text/html; charset=utf-8"),
        ("/app/wakey/app.css", "app.css", "text/css; charset=utf-8"),
        (
            "/app/wakey/app.js",
            "app.js",
            "text/javascript; charset=utf-8",
        ),
        ("/app/wakey/icon.png", "images/icon_256.png", "image/png"),
    ] {
        let bytes = axum::body::Bytes::from(fs::read(ui.join(file))?);
        admin_routes = admin_routes.route(
            url,
            get(move || async move { ([(header::CONTENT_TYPE, mime)], bytes) }),
        );
    }
    Ok(admin_routes
        .layer(middleware::from_fn(admin))
        .with_state(manager))
}

pub async fn run() -> Result<()> {
    let target =
        PathBuf::from(env::var_os("WAKEY_FNOS_TARGET").context("missing application directory")?);
    let etc =
        PathBuf::from(env::var_os("WAKEY_FNOS_ETC").context("missing configuration directory")?);
    ensure!(
        target.is_absolute() && etc.is_absolute(),
        "expected absolute fnOS paths"
    );
    let socket = target.join("app.sock");
    let manager = Store::load(etc)?;
    let admin = management(target.join("ui"), manager.clone())?;
    let tcp = TcpListener::bind("127.0.0.1:8787")
        .await
        .context("cannot bind HTTP listener")?;
    if let Ok(info) = fs::symlink_metadata(&socket) {
        ensure!(info.file_type().is_socket(), "unexpected app.sock file");
        fs::remove_file(&socket)?;
    }
    let unix = UnixListener::bind(&socket).context("cannot bind fnOS socket")?;
    fs::set_permissions(&socket, fs::Permissions::from_mode(0o600))?;
    eprintln!(
        "Wakey listening on {} ({} devices)",
        tcp.local_addr()?,
        Shared::from_ref(&manager).devices.len()
    );
    tokio::try_join!(
        async { axum::serve(tcp, bridge_routes(manager)).await },
        async { axum::serve(unix, admin).await },
    )?;
    Ok(())
}
