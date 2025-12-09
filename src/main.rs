use std::thread;

use ractor::{
    Actor, cast,
    factory::{Factory, FactoryArguments, queues, routing},
};

mod frame_loader;
mod frame_processor;
mod time_utils;

use frame_loader::{FrameLoaderActor, FrameLoaderMsg};
use frame_processor::{FrameProcessorMessage, FrameProcessorWorker, FrameProcessorWorkerBuilder};

#[tokio::main]
async fn main() {
    let config = env!("YOLOV7_CFG");
    let weights = env!("YOLOV7_WEIGHTS");
    println!("{config} {weights}");
    // Specify factory skeleton
    let frame_processor_factory_definition = Factory::<
        (),
        FrameProcessorMessage,
        (),
        FrameProcessorWorker,
        // routing::QueuerRouting<(), FrameProcessorMessage>,
        routing::RoundRobinRouting<(), FrameProcessorMessage>,
        queues::DefaultQueue<(), FrameProcessorMessage>,
    >::default();

    // Specify factory arguments
    let frame_processor_factory_arguments = FactoryArguments::builder()
        .worker_builder(Box::new(FrameProcessorWorkerBuilder { initial_value: () }))
        .queue(Default::default())
        .router(Default::default())
        .num_initial_workers(9)
        .build();

    // Spawn the factory
    let (frame_processor_factory, frame_processor_factory_handle) = Actor::spawn(
        None,
        frame_processor_factory_definition,
        frame_processor_factory_arguments,
    )
    .await
    .expect("Failed to startup frame processor factory");

    // Create a channel to communicate with the frame loader thread
    let (tx, rx) = std::sync::mpsc::channel();

    // Spawn frame loader on a dedicated thread
    let factory_ref = frame_processor_factory.clone();
    let video_path = "Project1.mp4".to_string();

    let loader_thread = thread::spawn(move || {
        // Create a separate Tokio runtime for the frame loader
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();

        rt.block_on(async {
            // Spawn frame loader on its own runtime
            let (frame_loader_actor, frame_loader_handle) =
                Actor::spawn(None, FrameLoaderActor, (video_path, factory_ref))
                    .await
                    .expect("Frame loader actor failed to start");

            // Async call to frame loader to start loading the frames
            let _ = cast!(frame_loader_actor, FrameLoaderMsg::Start);

            // Wait until all jobs have been queued
            let _ = frame_loader_handle.await;

            tx.send(()).unwrap();
        });
    });

    // Wait for frame loader to finish
    rx.recv().unwrap();
    loader_thread.join().unwrap();

    frame_processor_factory_handle.await.unwrap();
}
