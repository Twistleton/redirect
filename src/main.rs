use axum::{Router, extract::State, routing::get, response::Redirect};
use clap::Parser;

#[derive(Parser)]
struct Args {
    #[arg(long, default_value_t = 8080)]
    port: u16,

    #[arg(long)]
    target: String,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();
    let target = args.target.clone();
    let app = Router::new()
        .route("/", get(redirect_handler))
        .with_state(target);
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", args.port)).await.unwrap();
    println!("Listening on 0.0.0.0:{} → redirecting to {}", args.port, args.target);
    axum::serve(listener, app).await.unwrap();
}

async fn redirect_handler(State(target): State<String>) -> Redirect {
    Redirect::permanent(&target)
}
