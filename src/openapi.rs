use utoipa::OpenApi;

use crate::models;
use crate::routes;

#[derive(OpenApi)]
#[openapi(
    paths(
        routes::todos::list_todos,
        routes::todos::get_todo,
        routes::todos::create_todo,
        routes::todos::update_todo,
        routes::todos::delete_todo,
    ),
    components(
        schemas(models::Todo, models::CreateTodo, models::UpdateTodo)
    ),
    tags(
        (name = "todos", description = "Todo management endpoints")
    ),
    info(
        title = "Todo API",
        version = "1.0.0",
        description = "A simple Todo API built with Axum"
    )
)]
pub struct ApiDoc;
