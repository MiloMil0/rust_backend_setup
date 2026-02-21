use axum::{
    extract::{State, WebSocketUpgrade, ws::{Message, WebSocket}},
    response::IntoResponse,
};
use futures_util::{ StreamExt};
use sqlx::PgPool;

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(_pool): State<PgPool>,
) -> impl IntoResponse {
    ws.on_upgrade(handle_socket)
}

async fn handle_socket(mut socket: WebSocket) {
    while let Some(Ok(msg)) = socket.next().await {
        match msg {
            Message::Text(text) => {
                let _ = socket.send(Message::Text(text)).await;
            }
            Message::Binary(data) => {
                let _ = socket.send(Message::Binary(data)).await;
            }
            Message::Close(_) => {
                break;
            }
            _ => {}
        }
    }
}