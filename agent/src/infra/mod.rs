use async_trait::async_trait;

pub struct CompletionRequest {
    pub prompt: String,
    pub temperature: Option<f32>,
}

#[async_trait]
pub trait LlmClient {
    async fn prompt(&self, req: CompletionRequest) -> Result<String, anyhow::Error>;
}

#[async_trait]
pub trait AgentMemory {
    fn push(&mut self, role: String, content: String);
    async fn summarize(&mut self) -> Result<String, anyhow::Error>;
    async fn save(&mut self, text: String) -> Result<(), anyhow::Error>;
    async fn recall(&mut self, text: Option<String>) -> Result<String, anyhow::Error>;
    fn clear(&mut self);
}
