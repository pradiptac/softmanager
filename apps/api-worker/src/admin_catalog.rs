//! Product and customer admin APIs (Phase 5).

use api_contracts::{
    CreateCustomerRequest, CreateProductRequest, CustomerResponse, PageMeta, ProductListResponse,
    ProductResponse, UpdateCustomerRequest,
};
use auth_core::new_session_token;
use serde::{Deserialize, Serialize};
use worker::*;

use crate::admin_auth::require_permission;

fn now_iso() -> String {
    crate::timefmt::now_iso()
}

fn new_id() -> String {
    // UUID-shaped opaque id from session entropy helper.
    let hex = new_session_token().unwrap_or_else(|_| "0".repeat(32));
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

async fn audit(
    db: &D1Database,
    admin_user_id: &str,
    action: &str,
    entity_type: &str,
    entity_id: &str,
) -> Result<()> {
    db.prepare(
        "INSERT INTO audit_logs (id, admin_user_id, action, entity_type, entity_id, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )
    .bind(&[
        new_session_token()
            .unwrap_or_else(|_| "audit".into())
            .into(),
        admin_user_id.into(),
        action.into(),
        entity_type.into(),
        entity_id.into(),
        now_iso().into(),
    ])?
    .run()
    .await?;
    Ok(())
}

pub async fn list_products(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "products.read").await {
        return Ok(res);
    }
    let url = req.url()?;
    let limit = url
        .query_pairs()
        .find(|(k, _)| k == "limit")
        .and_then(|(_, v)| v.parse::<u32>().ok())
        .unwrap_or(50)
        .min(200);
    let offset = url
        .query_pairs()
        .find(|(k, _)| k == "offset")
        .and_then(|(_, v)| v.parse::<u32>().ok())
        .unwrap_or(0);

    #[derive(Deserialize)]
    struct Row {
        id: String,
        product_code: String,
        name: String,
        description: Option<String>,
        status: String,
        created_at: String,
        updated_at: String,
    }

    let rows = db
        .prepare(
            "SELECT id, product_code, name, description, status, created_at, updated_at
             FROM products ORDER BY product_code LIMIT ?1 OFFSET ?2",
        )
        .bind(&[(limit as f64).into(), (offset as f64).into()])?
        .all()
        .await?
        .results::<Row>()?;

    let items = rows
        .into_iter()
        .map(|r| ProductResponse {
            id: domain::EntityId(r.id),
            product_code: domain::ProductCode(r.product_code),
            name: r.name,
            description: r.description,
            status: parse_status(&r.status),
            created_at: r.created_at,
            updated_at: r.updated_at,
        })
        .collect();

    Response::from_json(&ProductListResponse {
        items,
        page: PageMeta {
            limit,
            offset,
            total: None,
        },
    })
}

pub async fn create_product(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let session = match require_permission(&db, &req, &ctx.env, "products.write").await {
        Ok(s) => s,
        Err(res) => return Ok(res),
    };
    let body: CreateProductRequest = req.json().await?;
    let code = body.product_code.0.trim().to_ascii_uppercase();
    if code.is_empty() || body.name.trim().is_empty() {
        return Response::error("validation failed", 400);
    }
    let id = new_id();
    let now = now_iso();
    let result = db
        .prepare(
            "INSERT INTO products (id, product_code, name, description, status, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, 'active', ?5, ?5)",
        )
        .bind(&[
            id.clone().into(),
            code.clone().into(),
            body.name.trim().into(),
            body.description.clone().unwrap_or_default().into(),
            now.clone().into(),
        ])?
        .run()
        .await;

    if result.is_err() {
        return Response::error("product_code must be unique", 409);
    }

    let _ = audit(
        &db,
        &session.admin_user_id,
        "product.create",
        "product",
        &id,
    )
    .await;

    let res = Response::from_json(&ProductResponse {
        id: domain::EntityId(id),
        product_code: domain::ProductCode(code),
        name: body.name.trim().into(),
        description: body.description,
        status: domain::EntityStatus::Active,
        created_at: now.clone(),
        updated_at: now,
    })?;
    Ok(res.with_status(201))
}

pub async fn list_customers(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "licenses.read").await {
        return Ok(res);
    }
    let url = req.url()?;
    let q = url
        .query_pairs()
        .find(|(k, _)| k == "q")
        .map(|(_, v)| v.to_string())
        .unwrap_or_default();
    let limit = url
        .query_pairs()
        .find(|(k, _)| k == "limit")
        .and_then(|(_, v)| v.parse::<i64>().ok())
        .unwrap_or(50)
        .min(200);
    let offset = url
        .query_pairs()
        .find(|(k, _)| k == "offset")
        .and_then(|(_, v)| v.parse::<i64>().ok())
        .unwrap_or(0);

    #[derive(Deserialize)]
    struct Row {
        id: String,
        customer_code: String,
        company_name: String,
        contact_name: Option<String>,
        email: Option<String>,
        status: String,
        created_at: String,
        updated_at: String,
    }

    let like = format!("%{}%", q.trim());
    let rows = db
        .prepare(
            "SELECT id, customer_code, company_name, contact_name, email, status, created_at, updated_at
             FROM customers
             WHERE (?1 = '' OR company_name LIKE ?2 OR customer_code LIKE ?2 OR IFNULL(email,'') LIKE ?2)
             ORDER BY company_name
             LIMIT ?3 OFFSET ?4",
        )
        .bind(&[
            q.trim().into(),
            like.into(),
            (limit as f64).into(),
            (offset as f64).into(),
        ])?
        .all()
        .await?
        .results::<Row>()?;

    #[derive(Serialize)]
    struct List {
        items: Vec<CustomerResponse>,
        page: PageMeta,
    }

    let items = rows
        .into_iter()
        .map(|r| CustomerResponse {
            id: domain::EntityId(r.id),
            customer_code: r.customer_code,
            company_name: r.company_name,
            contact_name: r.contact_name,
            email: r.email,
            status: parse_status(&r.status),
            created_at: r.created_at,
            updated_at: r.updated_at,
        })
        .collect();

    Response::from_json(&List {
        items,
        page: PageMeta {
            limit: limit as u32,
            offset: offset as u32,
            total: None,
        },
    })
}

pub async fn create_customer(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let session = match require_permission(&db, &req, &ctx.env, "licenses.write").await {
        Ok(s) => s,
        Err(res) => return Ok(res),
    };
    let body: CreateCustomerRequest = req.json().await?;
    let code = body.customer_code.trim().to_ascii_uppercase();
    if code.is_empty() || body.company_name.trim().is_empty() {
        return Response::error("validation failed", 400);
    }
    let email = body.email.trim().to_ascii_lowercase();
    if email.is_empty() {
        return Response::error("email is required", 400);
    }
    if !email.contains('@') || email.len() < 3 {
        return Response::error("email is invalid", 400);
    }
    let id = new_id();
    let now = now_iso();
    let result = db
        .prepare(
            "INSERT INTO customers (id, customer_code, company_name, contact_name, email, phone, notes, status, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'active', ?8, ?8)",
        )
        .bind(&[
            id.clone().into(),
            code.clone().into(),
            body.company_name.trim().into(),
            body.contact_name.clone().unwrap_or_default().into(),
            email.clone().into(),
            body.phone.clone().unwrap_or_default().into(),
            body.notes.clone().unwrap_or_default().into(),
            now.clone().into(),
        ])?
        .run()
        .await;

    if result.is_err() {
        return Response::error("customer_code must be unique", 409);
    }

    let _ = audit(
        &db,
        &session.admin_user_id,
        "customer.create",
        "customer",
        &id,
    )
    .await;

    let res = Response::from_json(&CustomerResponse {
        id: domain::EntityId(id),
        customer_code: code,
        company_name: body.company_name.trim().into(),
        contact_name: body.contact_name,
        email: Some(email),
        status: domain::EntityStatus::Active,
        created_at: now.clone(),
        updated_at: now,
    })?;
    Ok(res.with_status(201))
}

pub async fn update_customer(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let session = match require_permission(&db, &req, &ctx.env, "licenses.write").await {
        Ok(s) => s,
        Err(res) => return Ok(res),
    };
    let id = ctx.param("id").cloned().unwrap_or_default();
    if id.is_empty() {
        return Response::error("customer id required", 400);
    }
    let body: UpdateCustomerRequest = match req.json().await {
        Ok(b) => b,
        Err(_) => return Response::error("validation failed", 400),
    };
    if body.company_name.trim().is_empty() {
        return Response::error("company_name is required", 400);
    }
    let email = body.email.trim().to_ascii_lowercase();
    if email.is_empty() {
        return Response::error("email is required", 400);
    }
    if !email.contains('@') || email.len() < 3 {
        return Response::error("email is invalid", 400);
    }
    let status = body
        .status
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("active");
    if !matches!(status, "active" | "inactive") {
        return Response::error("status must be active or inactive", 400);
    }

    #[derive(Deserialize)]
    struct Existing {
        id: String,
        customer_code: String,
        created_at: String,
    }
    let Some(existing) = db
        .prepare("SELECT id, customer_code, created_at FROM customers WHERE id = ?1")
        .bind(&[id.clone().into()])?
        .first::<Existing>(None)
        .await?
    else {
        return Response::error("customer not found", 404);
    };

    let now = now_iso();
    db.prepare(
        "UPDATE customers
         SET company_name = ?1, contact_name = ?2, email = ?3, phone = ?4, notes = ?5,
             status = ?6, updated_at = ?7
         WHERE id = ?8",
    )
    .bind(&[
        body.company_name.trim().into(),
        body.contact_name.clone().unwrap_or_default().into(),
        email.clone().into(),
        body.phone.clone().unwrap_or_default().into(),
        body.notes.clone().unwrap_or_default().into(),
        status.into(),
        now.clone().into(),
        existing.id.clone().into(),
    ])?
    .run()
    .await?;

    let _ = audit(
        &db,
        &session.admin_user_id,
        "customer.update",
        "customer",
        &existing.id,
    )
    .await;

    Response::from_json(&CustomerResponse {
        id: domain::EntityId(existing.id),
        customer_code: existing.customer_code,
        company_name: body.company_name.trim().into(),
        contact_name: body.contact_name,
        email: Some(email),
        status: parse_status(status),
        created_at: existing.created_at,
        updated_at: now,
    })
}

fn parse_status(raw: &str) -> domain::EntityStatus {
    match raw {
        "inactive" => domain::EntityStatus::Inactive,
        "archived" => domain::EntityStatus::Archived,
        "suspended" => domain::EntityStatus::Suspended,
        "revoked" => domain::EntityStatus::Revoked,
        _ => domain::EntityStatus::Active,
    }
}
