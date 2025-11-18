use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Todo {
    #[schema(example = "550e8400-e29b-41d4-a716-446655440000")]
    pub id: Uuid,

    #[schema(example = "Buy groceries")]
    pub title: String,

    #[schema(example = "Milk, eggs, bread")]
    pub description: Option<String>,

    #[schema(example = false)]
    pub completed: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateTodo {
    #[schema(example = "Buy groceries")]
    pub title: String,

    #[schema(example = "Milk, eggs, bread")]
    pub description: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateTodo {
    #[schema(example = "Buy groceries")]
    pub title: Option<String>,

    #[schema(example = "Milk, eggs, bread")]
    pub description: Option<String>,

    #[schema(example = true)]
    pub completed: Option<bool>,
}
