use axum::{Router,routing::get};
use crate::shared::AppState;

pub fn router(myzt:AppState) -> Router {
    let app=Router::new()
        .route("/",get(||async { "Hello, world!" }));
    app
}