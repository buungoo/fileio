use ractor::{Actor, cast, factory::{Factory, FactoryArguments, queues, routing}};

mod frame_loader;
mod frame_processor;

use frame_loader::{FrameLoaderActor, FrameLoaderMsg};
use frame_processor::{FrameProcessorMessage, FrameProcessorWorker, FrameProcessorWorkerBuilder};

#[tokio::main]
async fn main() {
    let frame_processor_factory_definition =
        Factory::<
            (),
            FrameProcessorMessage,
            (),
            FrameProcessorWorker,
            routing::QueuerRouting<(), FrameProcessorMessage>,
            queues::DefaultQueue<(), FrameProcessorMessage>,
        >::default();

    let frame_processor_factory_arguments =
        FactoryArguments::builder()
            .worker_builder(Box::new(FrameProcessorWorkerBuilder { initial_value: () }))
            .queue(Default::default())
            .router(Default::default())
            .num_initial_workers(10)
            .build();

    let (frame_processor_factory, frame_processor_factory_handle) =
        Actor::spawn(None, frame_processor_factory_definition, frame_processor_factory_arguments)
            .await
            .expect("Failed to startup frame processor factory");

    let factory_ref = frame_processor_factory.clone();

    let (frame_loader_actor, frame_loader_handle) =
        Actor::spawn(None, FrameLoaderActor, ("Project1.mp4".to_string(), frame_processor_factory))
            .await
            .expect("Frame loader actor failed to start");

    let _ = cast!(frame_loader_actor, FrameLoaderMsg::Start);
    frame_loader_handle.await.unwrap();

    // Stop the factory and wait for all queued work to complete
    factory_ref.stop(None);
    frame_processor_factory_handle.await.unwrap();
}
