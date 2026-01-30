use actix_web::{HttpRequest, HttpResponse, Responder, get, post, web};
use serde::{Deserialize, Serialize};

use crate::AppState;

#[derive(Debug, Serialize)]
struct NvEmbeddingPayload {
    messages: [NvEmbeddingMessage; 1],
}

#[derive(Debug, Serialize)]
struct NvEmbeddingMessage {
    content: NvEmbeddingContent,
}

#[derive(Debug, Serialize)]
struct NvEmbeddingContent {
    #[serde(rename = "type")]
    kind: &'static str,
    image_url: NvEmbeddingImageUrl,
}

#[derive(Debug, Serialize)]
struct NvEmbeddingImageUrl {
    url: String,
}

#[post("/embeddings")]
pub async fn embeddings(
    req: HttpRequest,
    erj: web::Json<EmbeddingRequestJson>,
    state: web::Data<AppState>,
) -> impl Responder {
    let auth_token = match req.headers().get(actix_web::http::header::AUTHORIZATION) {
        Some(v) => match reqwest::header::HeaderValue::from_bytes(v.as_bytes()) {
            Ok(by) => by,
            Err(e) => {
                return HttpResponse::BadRequest().body(format!("Invalid auth token: {e}"));
            }
        },
        _ => return HttpResponse::Unauthorized().body("Missing auth"),
    };
    if !erj.input.starts_with("data:image/") || !erj.input.contains(";base64,") {
        return HttpResponse::BadRequest().body("Input should be base64 string");
    }
    let (_meta, b64) = match erj.input.split_once(',') {
        Some(x) => x,
        _ => return HttpResponse::BadRequest().body("Invalid data URL"),
    };
    match calc_base64_str_len(&b64) {
        Some(length) => {
            // 200 * 1024
            if length > 204_800 {
                return HttpResponse::BadRequest().body(format!(
                    "Input should be less than 200KB, now is: {}",
                    length
                ));
            }
        }
        _ => return HttpResponse::BadRequest().body("Invalid data URL"),
    };
    let payload = NvEmbeddingPayload {
        messages: [NvEmbeddingMessage {
            content: NvEmbeddingContent {
                kind: "image_url",
                image_url: NvEmbeddingImageUrl {
                    url: erj.into_inner().input,
                },
            },
        }],
    };
    let upstream_resp = match state
        .client
        .post(state.upstream_url.clone()) // need to optimize
        .header(reqwest::header::AUTHORIZATION, auth_token)
        .json(&payload)
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => {
            return HttpResponse::BadGateway().body(format!("Upstream request failed: {e}"));
        }
    };
    let status = upstream_resp.status();
    let body_text = match upstream_resp.bytes().await {
        Ok(t) => t,
        Err(e) => {
            return HttpResponse::BadGateway().body(format!("Read upstream body failed: {e}"));
        }
    };
    if !status.is_success() {
        return HttpResponse::build(
            actix_web::http::StatusCode::from_u16(status.as_u16())
                .unwrap_or(actix_web::http::StatusCode::BAD_GATEWAY),
        )
        .content_type("application/json")
        .body(body_text);
    }

    let nv: NvResponse = match serde_json::from_slice(&body_text) {
        Ok(v) => v,
        Err(e) => {
            return HttpResponse::BadGateway().body(format!(
                "Upstream returned invalid JSON (parse failed): {e}"
            ));
        }
    };
    let openai = match nv_to_openai_embeddings(nv) {
        Ok(v) => v,
        Err(msg) => return HttpResponse::BadGateway().body(msg),
    };
    HttpResponse::Ok().json(openai)
}

#[get("/models")]
pub async fn models() -> impl Responder {
    let m = Model {
        id: "nv-dinov2",
        object: "model",
    };
    let res = ModelResponse {
        object: "list",
        data: vec![m],
    };
    HttpResponse::Ok().json(res)
}

#[get("/models/{model}")]
pub async fn retrieve_model(_model: web::Path<(String,)>) -> impl Responder {
    HttpResponse::Ok().json(Model {
        id: "nv-dinov2",
        object: "model",
    })
}

#[derive(Debug, Serialize)]
struct Model {
    id: &'static str,
    object: &'static str,
}

#[derive(Debug, Serialize)]
struct ModelResponse {
    object: &'static str,
    data: Vec<Model>,
}

#[derive(Debug, Deserialize)]
struct EmbeddingRequestJson {
    input: String,
}

#[derive(Debug, Deserialize)]
pub struct NvResponse {
    pub metadata: Vec<NvMetadataItem>,
}

#[derive(Debug, Deserialize)]
pub struct NvMetadataItem {
    pub embedding: Vec<f32>,
}

#[derive(Debug, Serialize)]
pub struct OpenAIEmbeddingsResponse {
    pub object: &'static str, // "list"
    pub data: Vec<OpenAIEmbeddingItem>,
    pub model: String,
    pub usage: OpenAIUsage,
}

#[derive(Debug, Serialize)]
pub struct OpenAIEmbeddingItem {
    pub object: &'static str, // "embedding"
    pub embedding: Vec<f32>,
    pub index: usize,
}

#[derive(Debug, Serialize)]
pub struct OpenAIUsage {
    pub prompt_tokens: u32,
    pub total_tokens: u32,
}

fn nv_to_openai_embeddings(nv: NvResponse) -> Result<OpenAIEmbeddingsResponse, String> {
    let metadata = nv.metadata.into_iter().next().ok_or_else(|| {
        "Upstream NVIDIA response has empty metadata; embedding not found".to_string()
    })?;

    Ok(OpenAIEmbeddingsResponse {
        object: "list",
        data: vec![OpenAIEmbeddingItem {
            object: "embedding",
            embedding: metadata.embedding,
            index: 0,
        }],
        model: "nv-dinov2".into(),
        usage: OpenAIUsage {
            prompt_tokens: 0,
            total_tokens: 0,
        },
    })
}

fn calc_base64_str_len(b64: &str) -> Option<usize> {
    if b64.len() % 4 != 0 {
        return None;
    }

    let pad = b64
        .as_bytes()
        .iter()
        .rev()
        .take_while(|&&c| c == b'=')
        .count();
    if pad > 2 {
        return None;
    }

    Some((b64.len() / 4) * 3 - pad)
}
