use ractor::{cast, Actor};

mod frame_loader;
use frame_loader::{FrameLoaderActor, FrameLoaderMsg};

#[tokio::main]
async fn main() {
    let (frame_loader_actor, frame_loader_actor_handle) = Actor::spawn(None, FrameLoaderActor, "Project1.mp4".to_string())
        .await
        .expect("Actor failed to start");

    let _ = cast!(frame_loader_actor, FrameLoaderMsg::Start);

    // Give the actor time to process the message
    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
}
