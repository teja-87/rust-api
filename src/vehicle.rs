
use axum::Json;
use axum::debug_handler;

#[derive(Debug, serde::Serialize)]
pub struct Vehicle{
    man:String,
    model:String,
    year:u32,
    id: String,
}
#[debug_handler]
pub async fn vehicle_get()->Json<Vehicle>{

    println!("client requested vehicle data");
Json::from(Vehicle{
    man:"dodge".to_string(),
    model:"Ram".to_string(),
    year:2021,
    id:uuid::Uuid::new_v4().to_string(),
})

}


pub async fn vehicle_post(){

}