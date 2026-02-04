#[allow(dead_code)] // Prevents warnings for instructions not yet used in main
#[derive(Debug, Clone)]
pub enum NexusInstruction {
    // Memory Operations: Now updated to load and store from CSV file paths
    LoadMatrix { reg: String, path: String }, 
    StoreMatrix { reg: String, path: String }, 

    // Math Operations: The core engine commands
    MatMul { out: String, a: String, b: String },
    MatAdd { out: String, a: String, b: String },

    // Activation: For AI-style processing (f(x) = max(0, x))
    ApplyReLU { reg: String },
    
    // System control
    Halt,
}