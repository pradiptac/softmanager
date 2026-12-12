//! Optional CORS for browser admin SPA (Phase 19).
//! Set `ALLOWED_ORIGINS` to a comma-separated list of https origins.
//! When unset, no ACAO header is added (non-browser / same-origin clients still work).

use worker::*;

fn allowed_list(env: &Env) -> Option<String> {
    env.var("ALLOWED_ORIGINS")
        .ok()
        .map(|v| v.to_string())
        .filter(|s| !s.trim().is_empty())
}

pub fn apply_cors_origin(origin: &str, env: &Env, mut res: Response) -> Result<Response> {
    let Some(allowed) = allowed_list(env) else {
        return Ok(res);
    };
    if origin.is_empty() {
        return Ok(res);
    }
    let ok = allowed
        .split(',')
        .map(str::trim)
        .any(|o| !o.is_empty() && o == origin);
    if !ok {
        return Ok(res);
    }
    let headers = res.headers_mut();
    headers.set("Access-Control-Allow-Origin", origin)?;
    headers.set("Access-Control-Allow-Credentials", "true")?;
    headers.set(
        "Access-Control-Allow-Headers",
        "content-type, authorization",
    )?;
    headers.set("Access-Control-Allow-Methods", "GET, POST, PUT, OPTIONS")?;
    headers.set("Vary", "Origin")?;
    Ok(res)
}

pub fn preflight(req: &Request, env: &Env) -> Result<Response> {
    let origin = req.headers().get("Origin")?.unwrap_or_default();
    let res = Response::empty()?.with_status(204);
    apply_cors_origin(&origin, env, res)
}
