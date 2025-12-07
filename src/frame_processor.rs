use std::time::Duration;

use ractor::{Actor, ActorProcessingErr, ActorRef, call, cast, factory::*};
// use dsl_ractor::{actor, actor_handle, actor_pre_start};

use crate::frame_loader::FrameMessage;
use crate::time_utils::elapsed_ms;

pub enum FrameProcessorMessage {
    Process(FrameMessage),
}

pub struct FrameProcessorState;

pub struct FrameProcessorWorker;

impl Worker for FrameProcessorWorker {
    type Key = ();

    type Message = FrameProcessorMessage;

    type Arguments = ();

    type State = ();

    async fn pre_start(
        &self,
        wid: WorkerId,
        factory: &ActorRef<FactoryMessage<Self::Key, Self::Message>>,
        args: Self::Arguments,
    ) -> Result<Self::State, ActorProcessingErr> {
        Ok(args)
    }

    async fn handle(
        &self,
        wid: WorkerId,
        factory: &ActorRef<FactoryMessage<Self::Key, Self::Message>>,
        Job { msg, key, .. }: Job<Self::Key, Self::Message>,
        state: &mut Self::State,
    ) -> Result<Self::Key, ActorProcessingErr> {
        match msg {
            FrameProcessorMessage::Process(frame_message) => {
                // tokio::time::sleep(Duration::from_millis(5)).await;
                println!(
                    "[{:>6} ms] Worker {} on thread {:?} processing frame {}",
                    elapsed_ms(),
                    wid,
                    std::thread::current().id(),
                    frame_message.frame_id,
                );
                println!();
                // println!(
                //     "Worker {} received frame_id {} :",
                //     wid, frame_message.frame_id
                // );
                // println!("  Size: {}x{}", frame_message.data.cols(), frame_message.data.rows());
                // println!("  Channels: {}", frame_message.data.channels());
                // println!("  Depth: {}", frame_message.data.depth());
                // println!("  Type: {}", frame_message.data.typ());
            }
        }
        Ok(())
    }
}

pub struct FrameProcessorWorkerBuilder {
    pub initial_value: (),
}

impl WorkerBuilder<FrameProcessorWorker, ()> for FrameProcessorWorkerBuilder {
    fn build(&mut self, wid: WorkerId) -> (FrameProcessorWorker, ()) {
        (FrameProcessorWorker, self.initial_value)
    }
}
