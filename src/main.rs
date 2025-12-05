use ractor::{Actor, cast, factory::{Factory, FactoryArguments, queues, routing}};

mod frame_loader;
mod frame_processor;
mod time_utils;

use frame_loader::{FrameLoaderActor, FrameLoaderMsg};
use frame_processor::{FrameProcessorMessage, FrameProcessorWorker, FrameProcessorWorkerBuilder};

#[tokio::main]
async fn main() {
    // Specify factory skeleton
    let frame_processor_factory_definition =
        Factory::<
            (),
            FrameProcessorMessage,
            (),
            FrameProcessorWorker,
            routing::QueuerRouting<(), FrameProcessorMessage>,
            // routing::RoundRobinRouting<(), FrameProcessorMessage>,
            queues::DefaultQueue<(), FrameProcessorMessage>,
        >::default();

    // Specify factory arguments
    let frame_processor_factory_arguments =
        FactoryArguments::builder()
            .worker_builder(Box::new(FrameProcessorWorkerBuilder { initial_value: () }))
            .queue(Default::default())
            .router(Default::default())
            .num_initial_workers(10)
            .build();

    // Spawn the factory
    let (frame_processor_factory, frame_processor_factory_handle) =
        Actor::spawn(None, frame_processor_factory_definition, frame_processor_factory_arguments)
            .await
            .expect("Failed to startup frame processor factory");

    let factory_ref = frame_processor_factory.clone();

    // Spawn frame loader
    let (frame_loader_actor, frame_loader_handle) =
        Actor::spawn(None, FrameLoaderActor, ("Project1.mp4".to_string(), frame_processor_factory))
            .await
            .expect("Frame loader actor failed to start");

    // Async call to frame loader to start loading the frames
    let _ = cast!(frame_loader_actor, FrameLoaderMsg::Start);

    // Wait until all jobs have been queued
    frame_loader_handle.await.unwrap();

    frame_processor_factory_handle.await.unwrap();
}
