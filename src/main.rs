use axum::{routing::{get}, Router};
mod vehicle;


#[tokio::main]


async fn main(){

    let router01=Router::new()
    .route("/vehicle", get(vehicle::vehicle_get).post(vehicle::vehicle_post));

    let address="0.0.0.0:6570";
    
    let listener=tokio::net::TcpListener::bind(address).await.unwrap();

    axum::serve(listener,router01).await.unwrap();
}
