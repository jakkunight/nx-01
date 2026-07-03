#[derive(Debug)]
pub struct AgentLog {
    pub role: String,
    pub content: String,
}

pub struct AgentMemory(pub Vec<AgentLog>);

#[derive(Debug)]
pub enum AgentState {
    Loading,
    Listening,
    Thinking,
    Working,
    End,
}

#[derive(Debug)]
pub enum Job {
    WebSearch { search_text: String },
    RunBashCommand { command: String },
}

#[derive(Debug)]
pub enum AgentMessage {
    Init,           // Loaded resources.
    Think(String),  // Must think about something.
    Job(Job),       // Run a tool.
    Eval(String),   // The result of the executed tool.
    Finish(String), // Generated the final result.
    Quit,           // Quit the agent.
}

pub struct Agent {
    state: AgentState,
}

impl Agent {
    pub fn new() -> Self {
        Self {
            state: AgentState::Loading,
        }
    }

    pub fn update(&mut self, event: AgentMessage) {
        match (&self.state, event) {
            (AgentState::Loading, AgentMessage::Init) => self.state = AgentState::Listening,
            (AgentState::Listening, AgentMessage::Think(_)) => self.state = AgentState::Thinking,
            (AgentState::Thinking, AgentMessage::Job(_)) => self.state = AgentState::Working,
            (AgentState::Working, AgentMessage::Eval(_)) => self.state = AgentState::Thinking,
            (AgentState::Thinking, AgentMessage::Finish(_)) => self.state = AgentState::Listening,
            (_, AgentMessage::Quit) => self.state = AgentState::End,
            _ => {} // Invalid mmessages are ignored.
        }
    }

    pub async fn run(&mut self) -> anyhow::Result<()> {
        println!("Running agent!");
        loop {
            if let AgentState::End = &self.state {
                break;
            }
        }
        println!("Finishing agent!");
        Ok(())
    }
}

impl Default for Agent {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    #[test]
    fn oneshot() {
        let mut agent = Agent::new();
        assert_matches!(agent.state, AgentState::Loading);
        agent.update(AgentMessage::Init);
        assert_matches!(agent.state, AgentState::Listening);
        agent.update(AgentMessage::Think(String::new()));
        assert_matches!(agent.state, AgentState::Thinking);
        agent.update(AgentMessage::Finish(String::new()));
        assert_matches!(agent.state, AgentState::Listening);
        agent.update(AgentMessage::Quit);
        assert_matches!(agent.state, AgentState::End);
        agent.update(AgentMessage::Init);
        assert_matches!(agent.state, AgentState::End);
    }

    #[test]
    fn working() {
        let mut agent = Agent::new();
        assert_matches!(agent.state, AgentState::Loading);
        agent.update(AgentMessage::Init);
        assert_matches!(agent.state, AgentState::Listening);
        agent.update(AgentMessage::Think(String::new()));
        assert_matches!(agent.state, AgentState::Thinking);
        for _ in 0..20 {
            agent.update(AgentMessage::Job(Job::WebSearch {
                search_text: String::new(),
            }));
            assert_matches!(agent.state, AgentState::Working);
            agent.update(AgentMessage::Eval(String::new()));
            assert_matches!(agent.state, AgentState::Thinking);
        }
        agent.update(AgentMessage::Finish(String::new()));
        assert_matches!(agent.state, AgentState::Listening);
        agent.update(AgentMessage::Quit);
        assert_matches!(agent.state, AgentState::End);
        agent.update(AgentMessage::Init);
        assert_matches!(agent.state, AgentState::End);
    }

    #[test]
    fn sudden_quit() {
        let mut agent = Agent::new();
        assert_matches!(agent.state, AgentState::Loading);
        agent.update(AgentMessage::Init);
        assert_matches!(agent.state, AgentState::Listening);
        agent.update(AgentMessage::Think(String::new()));
        assert_matches!(agent.state, AgentState::Thinking);
        for _ in 0..20 {
            agent.update(AgentMessage::Job(Job::WebSearch {
                search_text: String::new(),
            }));
            assert_matches!(agent.state, AgentState::Working);
            agent.update(AgentMessage::Quit);
            assert_matches!(agent.state, AgentState::End);
            if let AgentState::End = &agent.state {
                return;
            }
        }
        agent.update(AgentMessage::Finish(String::new()));
        assert_matches!(agent.state, AgentState::Listening);
        agent.update(AgentMessage::Quit);
        assert_matches!(agent.state, AgentState::End);
        agent.update(AgentMessage::Init);
        assert_matches!(agent.state, AgentState::End);
    }
}
