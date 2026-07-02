use std::range::RangeInclusive;

#[derive(Debug, Clone)]
pub enum MessageRole {
    User,
    System,
    Agent,
    Tool,
}

#[derive(Debug, Clone)]
pub struct Message {
    role: MessageRole,
    content: String,
}

#[derive(Debug, Clone)]
pub struct Conversation {
    history: Vec<Message>,
}

#[derive(Debug, Clone)]
pub enum LlmProvider {
    LlamaCpp { base_url: &'static str },
}

#[derive(Debug, Clone)]
pub enum LlmModel {
    Gemma4,
}

#[derive(Debug, Clone)]
pub struct Llm {
    provider: LlmProvider,
    model: LlmModel,
}

#[derive(Debug, Clone, thiserror::Error)]
pub enum LlmError {
    #[error("Unknown error: {0}")]
    Unknown(String),
}

#[derive(Debug, Clone)]
pub enum State {
    Begin {
        init_count: RangeInclusive<u8>,
    },
    Listening {
        summary: String,
        memory: Conversation,
        llm: Llm,
        system_prompt: String,
        input_buffer: String,
    },
    Thinking {
        summary: String,
        memory: Conversation,
        llm: Llm,
        system_prompt: String,
        answer_buffer: String,
    },
    Working {
        summary: String,
        memory: Conversation,
        llm: Llm,
        system_prompt: String,
        answer_buffer: String,
        result_buffer: String,
    },
    Crash {
        summary: String,
        memory: Conversation,
        llm: Llm,
        system_prompt: String,
        error: LlmError,
    },
    End,
}
