pub enum Event {
    Init,
    InitFail(anyhow::Error),
}
