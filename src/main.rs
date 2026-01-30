use std::env;

use actix_web::middleware::Logger;
use actix_web::{App, HttpServer, web};
use env_logger::Env;
use log::info;
use reqwest::header;

mod v1;

#[derive(Debug, Clone)]
struct AppState {
    client: reqwest::Client,
    upstream_url: reqwest::Url,
}

fn load_env() {
    let env_name = env::var("APP_ENV").unwrap_or_else(|_| "dev".into());

    let env_file = format!(".env.{}", env_name);
    dotenvy::from_filename(&env_file).ok();

    dotenvy::dotenv().ok();
}

fn require_env(key: &str) -> String {
    match env::var(key) {
        Ok(v) if !v.trim().is_empty() => v,
        _ => {
            eprintln!("Missing required environment variable: {key}");
            std::process::exit(1);
        }
    }
}

fn init_reqwest_client_pool() -> reqwest::Client {
    let mut headers = header::HeaderMap::new();
    headers.insert(
        reqwest::header::ACCEPT,
        header::HeaderValue::from_static("application/json"),
    );
    headers.insert(
        reqwest::header::CONTENT_TYPE,
        header::HeaderValue::from_static("application/json"),
    );

    reqwest::Client::builder()
        .pool_max_idle_per_host(40)
        .tcp_keepalive(Some(std::time::Duration::from_secs(60)))
        .connect_timeout(std::time::Duration::from_secs(5))
        .timeout(std::time::Duration::from_secs(30))
        .redirect(reqwest::redirect::Policy::none())
        .default_headers(headers)
        .build()
        .expect("error when build reqest client")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    load_env();
    env_logger::init_from_env(Env::default().default_filter_or("info"));

    let state = web::Data::new(AppState {
        client: init_reqwest_client_pool(),
        upstream_url: reqwest::Url::parse(require_env("NVAI_URL").as_str()).expect("Invalid URL"),
    });

    let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".into());
    let port: u16 = env::var("PORT")
        .unwrap_or_else(|_| "8080".into())
        .parse()
        .expect("PORT must be a valid u16");
    info!("Starting server at http://{}:{}", host, port);
    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .wrap(Logger::default())
            .service(
                web::scope("/v1")
                    .service(v1::models)
                    .service(v1::embeddings)
                    .service(v1::retrieve_model),
            )
    })
    .bind((host.as_str(), port))?
    .run()
    .await
}
