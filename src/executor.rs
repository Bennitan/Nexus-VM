use crate::instruction_set::NexusInstruction;
use crate::registers::{RegisterFile, Matrix};
use rayon::prelude::*; // Fix: This was likely missing!

pub fn execute(instruction: NexusInstruction, rf: &mut RegisterFile) {
    match instruction {
        NexusInstruction::LoadMatrix { reg, width, height } => {
            let data = vec![1.0; (width * height) as usize];
            let matrix = Matrix { data, rows: height as usize, cols: width as usize };
            rf.set(&reg, matrix);
            println!("Loaded matrix into {}", reg);
        }

        NexusInstruction::MatAdd { out, a, b } => {
            let mat_a = rf.get(&a).expect("Register A not found");
            let mat_b = rf.get(&b).expect("Register B not found");

            let result_data: Vec<f32> = mat_a.data.par_iter()
                .zip(mat_b.data.par_iter())
                .map(|(val_a, val_b)| val_a + val_b)
                .collect();

            let out_matrix = Matrix { data: result_data, rows: mat_a.rows, cols: mat_a.cols };
            rf.set(&out, out_matrix);
            println!("Performed Parallel MatAdd: {} + {} -> {}", a, b, out);
        }

        NexusInstruction::MatMul { out, a, b } => {
            let mat_a = rf.get(&a).expect("Register A not found");
            let mat_b = rf.get(&b).expect("Register B not found");
            assert_eq!(mat_a.cols, mat_b.rows, "Dimension mismatch!");

            let mut result_data = vec![0.0; mat_a.rows * mat_b.cols];
            result_data.par_chunks_mut(mat_b.cols).enumerate().for_each(|(i, row_result)| {
                for k in 0..mat_a.cols {
                    let a_val = mat_a.data[i * mat_a.cols + k];
                    for j in 0..mat_b.cols {
                        row_result[j] += a_val * mat_b.data[k * mat_b.cols + j];
                    }
                }
            });

            let out_matrix = Matrix { data: result_data, rows: mat_a.rows, cols: mat_b.cols };
            rf.set(&out, out_matrix);
            println!("Performed Parallel MatMul: {} * {} -> {}", a, b, out);
        }

        // NEW: ReLU Activation (Sets negative numbers to 0.0)
        NexusInstruction::ApplyReLU { reg } => {
            if let Some(matrix) = rf.storage.get_mut(&reg) {
                matrix.data.par_iter_mut().for_each(|x| {
                    if *x < 0.0 { *x = 0.0; } // The ReLU logic: f(x) = max(0, x)
                });
                println!("Applied Parallel ReLU to {}", reg);
            }
        }

        NexusInstruction::Halt => println!("System Halted."),
        _ => println!("Instruction not implemented yet!"),
    }
}