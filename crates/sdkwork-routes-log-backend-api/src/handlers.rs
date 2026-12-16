//! Thin HTTP adapters for the log backend-api (`WEB_BACKEND_SPEC.md` §2).

use crate::dto::{
    AdminLogListQuery, LogRequestDetailEnvelope, LogRequestDetailItem, LogRequestListItem,
    LogStatusSummaryEnvelope, LogStatusSummaryItem,
};
use crate::pagination::{offset_page, validated_offset_params};
use crate::response::{finish_api_json, ok_json, ApiProblem};
use crate::state::LogQueryState;
use crate::tenant_scope::{require_tenant_read, resolve_list_tenant_id};
use axum::extract::{Path, Query, State};
use axum::response::Response;
use sdkwork_log_core::{
    HttpStatusClass, LogApiSurface, RequestLogListQuery, RequestLogSort, DEFAULT_LIST_PAGE_SIZE,
};
use sdkwork_web_core::WebRequestContext;

/// Validates the filter query shared by `requestLogs.list` and
/// `requestLogs.statusSummary.retrieve`, so both operations reject the same
/// invalid filters with the same problem.
fn validate_filters(query: &AdminLogListQuery) -> Result<(), ApiProblem> {
    if let Some(status) = query.status {
        if !(100..=599).contains(&status) {
            return Err(ApiProblem::bad_request(
                "status must be an HTTP status code in 100..599",
            ));
        }
    }
    if let Some(status_class) = query.status_class.as_deref().map(str::trim) {
        if !status_class.is_empty() && HttpStatusClass::parse(status_class).is_none() {
            return Err(ApiProblem::bad_request(
                "status_class must be one of 2xx, 3xx, 4xx, 5xx",
            ));
        }
    }
    if let Some(min) = query.duration_min {
        if min < 0 {
            return Err(ApiProblem::bad_request("duration_min must be >= 0"));
        }
    }
    if let Some(max) = query.duration_max {
        if max < 0 {
            return Err(ApiProblem::bad_request("duration_max must be >= 0"));
        }
    }
    if let (Some(min), Some(max)) = (query.duration_min, query.duration_max) {
        if min > max {
            return Err(ApiProblem::bad_request(
                "duration_min must be <= duration_max",
            ));
        }
    }
    if let Some(sort) = query.sort.as_deref().map(str::trim) {
        if !sort.is_empty() && RequestLogSort::parse_list(sort).is_none() {
            return Err(ApiProblem::bad_request(
                "sort must be a comma-separated list of at most 3 fields from \
                 createdAt, durationMs, statusCode, each optionally prefixed \
                 with - for descending",
            ));
        }
    }
    Ok(())
}

/// Resolves the log row organization scope from the verified request context:
/// the tenant-level sentinel `0` for a tenant login, the organization id for an
/// organization login. It is never read from the request query.
fn resolved_organization_id(ctx: &WebRequestContext) -> String {
    ctx.organization_id()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("0")
        .to_owned()
}

/// Maps the validated wire filters onto the framework-agnostic store query.
/// `page` / `page_size` are only consulted by the list operation.
fn filtered_store_query(
    query: &AdminLogListQuery,
    tenant_id: Option<String>,
    organization_id: String,
    page: i64,
    page_size: i64,
) -> RequestLogListQuery {
    let mut store_query = RequestLogListQuery::new(page, page_size);
    store_query.tenant_id = tenant_id;
    store_query.organization_id = Some(organization_id);
    store_query.trace_id = query.trace_id.clone().filter(|value| !value.is_empty());
    store_query.request_id = query.request_id.clone().filter(|value| !value.is_empty());
    store_query.path_prefix = query
        .path
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    store_query.api_surface = query
        .api_surface
        .as_deref()
        .filter(|value| !value.is_empty())
        .map(LogApiSurface::parse);
    store_query.method = query.method.clone().filter(|value| !value.is_empty());
    store_query.operation_id = query.operation_id.clone().filter(|value| !value.is_empty());
    store_query.service = query.service.clone().filter(|value| !value.is_empty());
    store_query.status_code = query.status.map(|value| value as u16);
    store_query.status_class = query
        .status_class
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .and_then(HttpStatusClass::parse);
    store_query.duration_min = query.duration_min;
    store_query.duration_max = query.duration_max;
    // `validate_filters` has already rejected an unparsable sort, so this
    // parse cannot fail here; the status summary simply ignores the order.
    store_query.sort = query
        .sort
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .and_then(RequestLogSort::parse_list)
        .unwrap_or_else(|| vec![RequestLogSort::DEFAULT]);
    store_query.created_from = query.created_from;
    store_query.created_to = query.created_to;
    store_query
}

/// Lists request logs with optional filters (traceId, requestId, status,
/// status class, apiSurface, operationId, time range) — offset pagination and
/// filtering pushed to SQL.
pub async fn list_request_logs(
    ctx: WebRequestContext,
    State(state): State<LogQueryState>,
    Query(query): Query<AdminLogListQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            require_tenant_read(&ctx)?;
            let tenant_id = resolve_list_tenant_id(&ctx, query.tenant_id.as_deref())?;
            let organization_id = resolved_organization_id(&ctx);
            validate_filters(&query)?;
            let params = validated_offset_params(query.page, query.page_size, query.limit)
                .map_err(|code| ApiProblem::bad_request(code.title()))?;

            let store_query =
                filtered_store_query(&query, tenant_id, organization_id, params.page, params.page_size);
            let page = state.service.list_request_logs(store_query).await?;
            ok_json(offset_page(
                page.items
                    .into_iter()
                    .map(LogRequestListItem::from_row)
                    .collect(),
                page.total,
                params,
            ))
        }
        .await,
    )
}

/// Fetches one request log row by id, including the full redacted
/// request/response bodies. Tenant isolation mirrors list semantics: tenant
/// admins only ever see rows of their own tenant; a missing or foreign row is
/// reported as 404 so existence is not leaked.
pub async fn get_request_log(
    ctx: WebRequestContext,
    State(state): State<LogQueryState>,
    Path(id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            require_tenant_read(&ctx)?;
            let tenant_scope = resolve_list_tenant_id(&ctx, None)?;
            let organization_scope = resolved_organization_id(&ctx);
            let row = state
                .service
                .get_request_log(&id)
                .await?
                .filter(|row| match &tenant_scope {
                    Some(scope) => row.record.tenant_id.as_deref() == Some(scope.as_str()),
                    None => true,
                })
                .filter(|row| row.record.organization_id.as_deref() == Some(organization_scope.as_str()))
                .ok_or_else(|| ApiProblem::not_found("request log was not found"))?;
            ok_json(LogRequestDetailEnvelope {
                item: LogRequestDetailItem::from_row(row),
            })
        }
        .await,
    )
}

/// Retrieves the server-side HTTP status-class aggregate over the request-log
/// filters. The aggregate covers the complete filtered set (pagination does not
/// apply), and every count comes from the persisted `log_request` rows.
pub async fn get_request_status_summary(
    ctx: WebRequestContext,
    State(state): State<LogQueryState>,
    Query(query): Query<AdminLogListQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            require_tenant_read(&ctx)?;
            let tenant_id = resolve_list_tenant_id(&ctx, query.tenant_id.as_deref())?;
            let organization_id = resolved_organization_id(&ctx);
            validate_filters(&query)?;
            let store_query = filtered_store_query(
                &query,
                tenant_id,
                organization_id,
                1,
                DEFAULT_LIST_PAGE_SIZE,
            );
            let summary = state.service.status_summary(store_query).await?;
            ok_json(LogStatusSummaryEnvelope {
                item: LogStatusSummaryItem::from_summary(summary),
            })
        }
        .await,
    )
}
