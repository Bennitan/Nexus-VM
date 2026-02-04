#[derive(Debug, Clone)]
pub enum NexusInstruction {
    // Memory Operations: Load/Store matrices into our NX registers
    LoadMatrix { reg: String, width: u32, height: u32 },
    StoreMatrix { reg: String },

    // Math Operations: The core engine commands
    MatMul { out: String, a: String, b: String },
    MatAdd { out: String, a: String, b: String },

    // Activation: For AI-style processing
    ApplyReLU { reg: String },
    
    // System control
    Halt,
}