use dsl_ractor::{actor, actor_handle, actor_pre_start};
use opencv::{
    core::Mat,
    prelude::{MatTraitConst, VideoCaptureTrait, VideoCaptureTraitConst},
    videoio::{VideoCapture, VideoCaptureAPIs},
};
use ractor::{Actor, ActorRef, cast, factory::FactoryMessage};
use tokio::task;

use crate::frame_processor::{FrameProcessorMessage, FrameProcessorWorker};
use crate::time_utils::elapsed_ms;

pub struct FrameMessage {
    pub frame_id: usize,
    pub data: Mat,
}

pub enum FrameLoaderMsg {
    Start,
    ReadNext,
}

pub struct FrameLoaderState {
    pub video_path: String,
    pub factory: ActorRef<FactoryMessage<(), FrameProcessorMessage>>,
    pub video: Option<VideoCapture>,
    pub frame_id: usize,
}

// Specify what message enum this actor should handle
// Specify that the argument for the constructor is a tuple of (String, factory ActorRef)
#[actor(msg = FrameLoaderMsg, state = FrameLoaderState, args = (String, ActorRef<FactoryMessage<(), FrameProcessorMessage>>))]
pub struct FrameLoaderActor;

impl FrameLoaderActor {
    actor_pre_start!(
        // Construct a FrameLoaderState from the args and return a result
        Ok(FrameLoaderState {
            video_path: args.0,
            factory: args.1,
            video: None,
            frame_id: 0,
        })
    );

    actor_handle!({
        match msg {
            FrameLoaderMsg::Start => {
                // Open video once
                match VideoCapture::from_file(
                    &state.video_path,
                    VideoCaptureAPIs::CAP_AVFOUNDATION as i32,
                ) {
                    Ok(video) => {
                        if let Ok(true) = video.is_opened() {
                            println!("Successfully opened video: {}", state.video_path);
                            state.video = Some(video);

                            // Kick off first read
                            let _ = cast!(myself, FrameLoaderMsg::ReadNext);
                        } else {
                            println!("Failed to open video: {}", state.video_path);
                            myself.stop(None);
                        }
                    }
                    Err(e) => {
                        println!("Error opening video file: {}", e);
                        myself.stop(None);
                    }
                }
            }
            FrameLoaderMsg::ReadNext => {
                let mut done = false;

                if let Some(video) = &mut state.video {
                    let mut frame = Mat::default();
                    match video.read(&mut frame) {
                        Ok(true) => {
                            let frame_id = state.frame_id;
                            println!(
                                "[{:>6} ms] Loader on thread: {:?}, frame {} dispatching",
                                elapsed_ms(),
                                std::thread::current().id(),
                                frame_id
                            );
                            println!("Read frame {}, dispatching to factory...", frame_id);
                            println!();

                            let frame_msg = FrameMessage {
                                frame_id,
                                data: frame.clone(),
                            };

                            use ractor::factory::{Job, JobOptions};

                            let _ = state.factory.cast(FactoryMessage::Dispatch(Job {
                                key: (),
                                msg: FrameProcessorMessage::Process(frame_msg),
                                options: JobOptions::default(),
                                accepted: None,
                            }));

                            state.frame_id += 1;

                            // if state.frame_id % 5 == 0 {
                            //     task::yield_now().await;
                            // }

                            // Schedule *next* frame as a new message
                            let _ = cast!(myself, FrameLoaderMsg::ReadNext);
                        }
                        Ok(false) => {
                            println!("End of video. Processed {} frames.", state.frame_id);
                            done = true;
                        }
                        Err(e) => {
                            println!("Error: {}", e);
                            done = true;
                        }
                    }
                } else {
                    println!("Video not opened; stopping.");
                    done = true;
                }

                if done {
                    // Tell the factory to finish the current requests and then exit
                    let _ = state.factory.cast(FactoryMessage::DrainRequests);

                    // Tell the loader to exit
                    myself.stop(None);
                }
            }
        }
        Ok(())
    });
}
