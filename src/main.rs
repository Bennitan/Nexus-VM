mod instruction_set;
mod registers;
mod executor;

use instruction_set::NexusInstruction;
use registers::RegisterFile;
use executor::execute;

fn main() {
    println!("--- Nexus VM Boot Sequence ---");
    let mut rf = RegisterFile::new();

    // The Final Program: Load -> Compute -> Activate -> Store -> Halt
    let program = vec![
        // 1. Load the actual CSV files
        NexusInstruction::LoadMatrix { 
            reg: "NX0".to_string(), 
            path: "data.csv".to_string() 
        }, 
        NexusInstruction::LoadMatrix { 
            reg: "NX1".to_string(), 
            path: "weights.csv".to_string() 
        }, 
        
        // 2. Perform Parallel Matrix Multiplication
        NexusInstruction::MatMul { 
            out: "NX2".to_string(), 
            a: "NX0".to_string(), 
            b: "NX1".to_string() 
        },

        // 3. Perform Accelerated C++ Matrix Addition (Bias Addition)
        NexusInstruction::MatAdd { 
            out: "NX2".to_string(), 
            a: "NX2".to_string(), 
            b: "NX1".to_string() 
        },
        
        // 4. Apply ReLU Activation
        NexusInstruction::ApplyReLU { reg: "NX2".to_string() },

        // 5. NEW: Save the final results to a new CSV file
        NexusInstruction::StoreMatrix { 
            reg: "NX2".to_string(), 
            path: "output.csv".to_string() 
        },

        // 6. System Shutdown
        NexusInstruction::Halt,
    ];

    // Execute the instruction stream
    for instr in program {
        execute(instr, &mut rf);
    }

    // Final verification
    if let Some(result) = rf.get("NX2") {
        println!("--- Execution Complete ---");
        println!("Final Result in NX2 (Top-Left Element): {}", result.data[0]);
        println!("Full results saved to 'output.csv'.");
    }
}