use dsl_ractor::{actor, actor_handle, actor_pre_start};
use opencv::{
    core::Mat,
    prelude::{MatTraitConst, VideoCaptureTrait, VideoCaptureTraitConst},
    videoio::{VideoCapture, VideoCaptureAPIs},
};
use ractor::ActorRef;

pub struct FrameMessage {
    pub frame_id: usize,
    pub data: Mat,
}

pub enum FrameLoaderMsg {
    Start(ActorRef<FrameMessage>),
}

pub struct FrameLoaderState {
    pub video_path: String,
}

// Specify what message enum this actor should handle
// Specify that the argument for the constructor is a String
#[actor(msg = FrameLoaderMsg, state = FrameLoaderState, args = String)]
pub struct FrameLoaderActor;

impl FrameLoaderActor {
    actor_pre_start!(
        // Construct a FrameLoaderState from the args and return a result
        Ok(FrameLoaderState {
            video_path: args,
        })
    );

    actor_handle!({
        match msg {
            FrameLoaderMsg::Start => {
                match VideoCapture::from_file(&state.video_path, VideoCaptureAPIs::CAP_ANY as i32) {
                    Ok(mut video) => {
                        match video.is_opened() {
                            Ok(true) => {
                                println!("Successfully opened video: {}", state.video_path);

                                let mut frame = Mat::default();
                                match video.read(&mut frame) {
                                    Ok(true) => {
                                        println!("Successfully read first frame!");
                                        println!("  Size: {}x{}", frame.cols(), frame.rows());
                                        println!("  Channels: {}", frame.channels());
                                        println!("  Depth: {}", frame.depth());
                                        println!("  Type: {}", frame.typ());
                                    }
                                    Ok(false) => println!("Failed to read frame (end of video or empty)"),
                                    Err(e) => println!("Error reading frame: {}", e),
                                }
                            }
                            Ok(false) => println!("Failed to open video: {}", state.video_path),
                            Err(e) => println!("Error checking video status: {}", e),
                        }
                    }
                    Err(e) => println!("Error opening video file: {}", e),
                }
            }
        }
        Ok(())
    });
}
