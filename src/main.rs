use axum::{
    extract::{State,Path,},
    Json,
    routing::{get,post,put,delete},
    Router,

};
use serde::{Serialize,Deserialize};
use std::sync::{Arc,Mutex};
use std::net::SocketAddr;
use tokio::net::TcpListener;
use axum ::http::StatusCode;
use serde_json::json;

#[derive(Serialize,Clone)]
struct User{
    id:u32,
    name:String,
}

#[derive(Deserialize)]
struct NewUser{
    name:String,
}

#[derive(Clone)]
struct AppState{
    users:Arc<Mutex<Vec<User>>>,
}

async fn list_users(State(state):State<AppState>) -> Json<Vec<User>>{
    let users=state.users.lock().unwrap();
    Json(users.clone())

}


async fn get_user_by_id(State(state):State<AppState>,Path(id):Path<u32>,)->Result<Json<User>,(StatusCode,Json<serde_json::Value>)>{
    let users=state.users.lock().unwrap();
    if let Some(u)=users.iter().find(|u| u.id==id).cloned(){
        Ok(Json(u))
    }else{
        Err((StatusCode::NOT_FOUND,Json(json!({"error" :"user not found"}))))

    }
}


async fn add_user(State(state):State<AppState>,Json(payload):Json<NewUser>,)->Json<User>{
    let mut users=state.users.lock().unwrap();
    let new_id=(users.len()as u32)+1;
    let new_user =User{
        id:new_id,
        name:payload.name,
    };
    users.push(new_user. clone());
    Json(new_user)

}
async fn update_user(State(state):State<AppState>,Path(id):Path<u32>,Json(payload):Json<NewUser>,
)->Result<Json<User>,(StatusCode,Json<serde_json::Value>)>{
    let mut users=state.users.lock().unwrap();
    if let Some(user)=users.iter_mut().find(|u|u.id==id){
        user.name=payload.name;
        Ok(Json(user.clone()))
    }else {
        Err((StatusCode::NOT_FOUND, Json(json!({"error":"user not found"}))))

}
}


async fn delete_user(State(state):State<AppState>,Path(id):Path<u32>)->Result<StatusCode,(StatusCode,Json<serde_json::Value>)>{
    let mut users=state.users.lock().unwrap();
    if let Some(pos)=users.iter().position(|u|u.id==id){
        users.remove(pos);
        Ok(StatusCode::NO_CONTENT)
    }else{
        Err((StatusCode::NOT_FOUND,Json(json!({"error":"user not found"}))))

    }
}


#[tokio::main]
async fn main(){
    let state=AppState{
        users:Arc ::new (Mutex ::new (vec![
            User{id:1,name:"zeynab".to_string()},
            User{id:2,name:"ali".to_string()}
        ]))
    };
    let app=Router::new()
        .route("/users",get(list_users).post(add_user))
        .route("/users/:id",get(get_user_by_id).put(update_user).delete(delete_user))
        .with_state(state);

    let addr = SocketAddr::from(([127,0,0,1], 3000));
    println!("server running on  http://{}", addr);

    let listener = TcpListener::bind(addr).await.unwrap();
    axum::serve(listener,app).await.unwrap();
}