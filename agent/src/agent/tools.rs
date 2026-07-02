pub enum Calc {
    Sum,
    Sub,
    Mul,
    Div,
    Log10,
    Ln,
    Exp,
    Pow,
    Sqrt,
}

pub enum AgentTool {
    ReadFile,
    WriteFile,
    ListDir,
    MakeDir,
    CreateFile,
    NixShell,
    NixFlake,
    Bash,
    Calc(Calc),
    WebSearch,
}
