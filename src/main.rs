mod instruction_set; // 1. Link the file
mod registers;       // 2. Link the file
mod executor;        // 3. Link the file

use instruction_set::NexusInstruction; // 4. Use the specific type
use registers::RegisterFile;           // 5. Use the specific type
use executor::execute;                 // 6. Use the specific function

fn main() {
    println!("--- Nexus VM Boot Sequence ---");
    let mut rf = RegisterFile::new();

    // The Neural Program
    let program = vec![
        NexusInstruction::LoadMatrix { reg: "NX0".to_string(), width: 2, height: 2 }, 
        NexusInstruction::LoadMatrix { reg: "NX1".to_string(), width: 2, height: 2 }, 
        NexusInstruction::MatMul { out: "NX2".to_string(), a: "NX0".to_string(), b: "NX1".to_string() },
        NexusInstruction::LoadMatrix { reg: "NX3".to_string(), width: 2, height: 2 },
        NexusInstruction::MatAdd { out: "NX4".to_string(), a: "NX2".to_string(), b: "NX3".to_string() },
        NexusInstruction::ApplyReLU { reg: "NX4".to_string() },
    ];

    for instr in program {
        execute(instr, &mut rf);
    }

    if let Some(result) = rf.get("NX4") {
        println!("Neural Layer Output (First element): {}", result.data[0]); 
    }
}