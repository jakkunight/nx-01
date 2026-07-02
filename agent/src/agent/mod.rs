use std::process::Command;

use tokio::sync::{
    broadcast::Sender,
    mpsc::{UnboundedReceiver, UnboundedSender},
};

use crate::{AgentMemory, LlmClient, events::Event, states::State};

pub mod commands;
pub mod events;
pub mod states;
pub mod tools;

pub struct Agent {
    state: State,
    memory: Box<dyn AgentMemory>,
    llm: Box<dyn LlmClient>,
    brd: Sender<State>,
    rx: UnboundedReceiver<Event>,
    tx: UnboundedSender<Event>,
}

impl Agent {
    pub fn new(
        state: State,
        memory: Box<dyn AgentMemory>,
        llm: Box<dyn LlmClient>,
        brd: Sender<State>,
        rx: UnboundedReceiver<Event>,
        tx: UnboundedSender<Event>,
    ) -> Self {
        Self {
            state,
            memory,
            llm,
            brd,
            rx,
            tx,
        }
    }

    pub async fn run(&mut self) -> Result<(), anyhow::Error> {
        loop {
            self.broadcast()?;
            match self.recv_msg().await {
                None => continue,
                Some(event) => {
                    let cmds = self.update(event);
                    for cmd in cmds {
                        self.run_cmd(cmd);
                    }
                    self.broadcast()?;
                }
            }
            if let State::End = self.state {
                break;
            }
        }
        Ok(())
    }

    async fn recv_msg(&mut self) -> Option<Event> {
        self.rx.recv().await
    }

    fn update(&mut self, event: Event) -> Vec<Command> {
        match (&self.state, event) {
            _ => todo!(),
        }
    }

    fn run_cmd(&mut self, cmd: Command) {
        match cmd {
            _ => todo!(),
        }
    }

    fn broadcast(&self) -> Result<(), anyhow::Error> {
        let _ = self.brd.send(self.state.clone())?;
        Ok(())
    }
}
