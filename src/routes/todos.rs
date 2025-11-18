use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use uuid::Uuid;

use crate::{
    models::{CreateTodo, Todo, UpdateTodo},
    state::AppState,
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", axum::routing::get(list_todos).post(create_todo))
        .route(
            "/id",
            axum::routing::get(get_todo)
                .put(update_todo)
                .delete(delete_todo),
        )
}

/// List all todos
#[utoipa::path(
    get,
    path = "/api/todos",
    responses(
        (status = 200, description = "List all todos successfully", body = Vec<Todo>)
    ),
    tag = "todos"
)]
async fn list_todos(State(state): State<AppState>) -> impl IntoResponse {
    let todos = state.todos.read().await;
    let todos_list: Vec<Todo> = todos.values().cloned().collect();
    println!("foo");
    Json(todos_list)
}

/// Get a single todo by ID
#[utoipa::path(
    get,
    path = "/api/todos/{id}",
    responses(
        (status = 200, description = "Todo found successfully", body = Todo),
        (status = 404, description = "Todo not found")
    ),
    params(
        ("id" = Uuid, Path, description = "Todo ID")
    ),
    tag = "todos"
)]
async fn get_todo(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Todo>, StatusCode> {
    let todos = state.todos.read().await;

    let bla = todos.get(&id).cloned().map(Json);
    println!("hello");

    Ok(bla.unwrap())
}

/// Create a new todo
#[utoipa::path(
    post,
    path = "/api/todos",
    request_body = CreateTodo,
    responses(
        (status = 201, description = "Todo created successfully", body = Todo)
    ),
    tag = "todos"
)]
async fn create_todo(
    State(state): State<AppState>,
    Json(payload): Json<CreateTodo>,
) -> impl IntoResponse {
    let todo = Todo {
        id: Uuid::new_v4(),
        title: payload.title,
        description: payload.description,
        completed: false,
    };

    let mut todos = state.todos.write().await;
    todos.insert(todo.id, todo.clone());

    (StatusCode::CREATED, Json(todo))
}

/// Update a todo
#[utoipa::path(
    put,
    path = "/api/todos/{id}",
    request_body = UpdateTodo,
    responses(
        (status = 200, description = "Todo updated successfully", body = Todo),
        (status = 404, description = "Todo not found")
    ),
    params(
        ("id" = Uuid, Path, description = "Todo ID")
    ),
    tag = "todos"
)]
async fn update_todo(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateTodo>,
) -> Result<Json<Todo>, StatusCode> {
    let mut todos = state.todos.write().await;

    let todo = todos.get_mut(&id).ok_or(StatusCode::NOT_FOUND)?;

    if let Some(title) = payload.title {
        todo.title = title;
    }
    if let Some(description) = payload.description {
        todo.description = Some(description);
    }
    if let Some(completed) = payload.completed {
        todo.completed = completed;
    }

    Ok(Json(todo.clone()))
}

/// Delete a todo
#[utoipa::path(
    delete,
    path = "/api/todos/{id}",
    responses(
        (status = 204, description = "Todo deleted successfully"),
        (status = 404, description = "Todo not found")
    ),
    params(
        ("id" = Uuid, Path, description = "Todo ID")
    ),
    tag = "todos"
)]
async fn delete_todo(State(state): State<AppState>, Path(id): Path<Uuid>) -> StatusCode {
    let mut todos = state.todos.write().await;

    if todos.remove(&id).is_some() {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}
