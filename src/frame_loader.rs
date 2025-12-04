use dsl_ractor::{actor, actor_handle, actor_pre_start};
use opencv::{
    core::Mat,
    prelude::{MatTraitConst, VideoCaptureTrait, VideoCaptureTraitConst},
    videoio::{VideoCapture, VideoCaptureAPIs},
};
use ractor::{Actor, ActorRef, cast, factory::FactoryMessage};
use tokio::task;

use crate::frame_processor::{FrameProcessorMessage, FrameProcessorWorker};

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
        })
    );

    actor_handle!({
        match msg {
            FrameLoaderMsg::Start => {
                let myself = myself.clone();
                match VideoCapture::from_file(
                    &state.video_path,
                    VideoCaptureAPIs::CAP_AVFOUNDATION as i32,
                ) {
                    Ok(mut video) => {
                        match video.is_opened() {
                            Ok(true) => {
                                println!("Successfully opened video: {}", state.video_path);

                                let mut frame_id = 0;
                                let mut frame = Mat::default();
                                loop {
                                    match video.read(&mut frame) {
                                        Ok(true) => {
                                            println!(
                                                "Read frame {}, dispatching to factory...",
                                                frame_id
                                            );

                                            let frame_msg = FrameMessage {
                                                frame_id,
                                                data: frame.clone(),
                                            };

                                            use ractor::factory::{Job, JobOptions};

                                            let _ =
                                                state.factory.cast(FactoryMessage::Dispatch(Job {
                                                    key: (),
                                                    msg: FrameProcessorMessage::Process(frame_msg),
                                                    options: JobOptions::default(),
                                                    accepted: None,
                                                }));

                                            // if let Ok((processor_actor, _handle)) = Actor::spawn(None, FrameProcessorActor, ()).await {
                                            //     let _ = cast!(processor_actor, frame_msg);
                                            // }
                                            frame_id += 1;
                                            task::yield_now().await;
                                        }
                                        Ok(false) => {
                                            println!(
                                                "End of video. Processed {} frames.",
                                                frame_id
                                            );
                                            break;
                                        }
                                        Err(e) => {
                                            println!("Error: {}", e);
                                            break;
                                        }
                                    }
                                }
                            }
                            Ok(false) => println!("Failed to open video: {}", state.video_path),
                            Err(e) => println!("Error checking video status: {}", e),
                        }
                    }
                    Err(e) => println!("Error opening video file: {}", e),
                }

                // Stop the actor after processing is complete
                myself.stop(None);
            }
            FrameLoaderMsg::ReadNext => {
                ;
            }
        }
        Ok(())
    });
}
