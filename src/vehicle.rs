
use axum::Json;
use axum::debug_handler;

#[derive(Debug, serde::Serialize)]

#[derive(serde::Deserialize)]
pub struct Vehicle{
    man:String,
    model:String,
    year:u32,
    id: Option<String>,
}
#[debug_handler]
pub async fn vehicle_get()->Json<Vehicle>{

    println!("client requested vehicle data");
Json::from(Vehicle{
    man:"dodge".to_string(),
    model:"Ram".to_string(),
    year:2021,
    id:Some(uuid::Uuid::new_v4().to_string()),
})

}

pub async fn vehicle_post(Json(mut v):Json<Vehicle>)->Json<Vehicle>{

    println!("manu:{0},model:{1},year:{2}",v.man,v.model,v.year);
    v.id=Some(uuid::Uuid::new_v4().to_string());

    Json::from(v)

}