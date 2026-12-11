use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Serialize;
use tower_http::trace::TraceLayer;

/// Shared application state, cloned into every handler.
///
/// Put database pools, HTTP clients and config here.
#[derive(Debug, Clone, Default)]
pub struct App {}

impl App {
    pub fn router(self) -> Router {
        Router::new()
            .route("/health", get(health))
            .route("/hello/{name}", get(hello))
            .layer(TraceLayer::new_for_http())
            .with_state(self)
    }
}

/// Errors a handler can return; each maps to an HTTP status.
#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("name must not be blank")]
    BlankName,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match self {
            Self::BlankName => StatusCode::UNPROCESSABLE_ENTITY,
        };
        (
            status,
            Json(ErrorBody {
                error: self.to_string(),
            }),
        )
            .into_response()
    }
}

#[derive(Debug, Serialize)]
struct ErrorBody {
    error: String,
}

#[derive(Debug, Serialize)]
pub struct Greeting {
    pub message: String,
}

async fn health() -> StatusCode {
    StatusCode::OK
}

async fn hello(
    State(_app): State<App>,
    Path(name): Path<String>,
) -> Result<Json<Greeting>, ApiError> {
    Some(name.trim())
        .filter(|name| !name.is_empty())
        .map(|name| {
            Json(Greeting {
                message: format!("Hello, {name}!"),
            })
        })
        .ok_or(ApiError::BlankName)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn get(uri: &str) -> (StatusCode, serde_json::Value) {
        let response = App::default()
            .router()
            .oneshot(Request::get(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let json = serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
        (status, json)
    }

    #[tokio::test]
    async fn health_is_ok() {
        assert_eq!(get("/health").await.0, StatusCode::OK);
    }

    #[tokio::test]
    async fn hello_greets_by_name() {
        let (status, body) = get("/hello/world").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["message"], "Hello, world!");
    }

    #[tokio::test]
    async fn hello_rejects_blank_name() {
        let (status, body) = get("/hello/%20").await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body["error"], "name must not be blank");
    }
}
