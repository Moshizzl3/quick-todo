mod models;
mod openapi;
mod routes;
mod state;

use axum::Router;
use openapi::ApiDoc;
use state::AppState;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[tokio::main]
async fn main() {
    let state = AppState::new();
    let state2 = AppState::new();

    let app = Router::new()
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .nest("/api/todos", routes::todos::routes())
        .with_state(state)
        .with_state(state2);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("Server running on http://localhost:3000");
    println!("Swagger UI available at http://localhost:3000/swagger-ui");

    axum::serve(listener, app).await.unwrap();
}
