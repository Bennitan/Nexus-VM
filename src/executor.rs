use crate::instruction_set::NexusInstruction;
use crate::registers::{RegisterFile, Matrix};
use rayon::prelude::*; 
use std::fs::File;

// The Bridge to our C++ acceleration kernel
// Rust now requires 'unsafe' directly on the extern block for foreign functions
unsafe extern "C" {
    fn c_parallel_add(a: *const f32, b: *const f32, out: *mut f32, size: i32);
}

pub fn execute(instruction: NexusInstruction, rf: &mut RegisterFile) {
    match instruction {
        NexusInstruction::LoadMatrix { reg, path } => {
            let file = File::open(&path).expect("Unable to open CSV file");
            let mut rdr = csv::ReaderBuilder::new()
                .has_headers(false)
                .from_reader(file);

            let mut data = Vec::new();
            let mut rows = 0;
            let mut cols = 0;

            for result in rdr.records() {
                let record = result.expect("Error reading CSV record");
                if rows == 0 {
                    cols = record.len();
                }
                for field in record.iter() {
                    data.push(field.parse::<f32>().unwrap_or(0.0));
                }
                rows += 1;
            }

            let matrix = Matrix { data, rows, cols };
            rf.set(&reg, matrix);
            println!("Loaded matrix from {} into {} ({}x{})", path, reg, rows, cols);
        }

        // StoreMatrix logic to save results to disk
        NexusInstruction::StoreMatrix { reg, path } => {
            if let Some(matrix) = rf.get(&reg) {
                let file = File::create(&path).expect("Unable to create output file");
                // Uses from_writer to correctly initialize the CSV handle
                let mut wtr = csv::Writer::from_writer(file);

                // Chunk the flat data back into rows for the CSV
                for row_data in matrix.data.chunks(matrix.cols) {
                    let record: Vec<String> = row_data.iter().map(|&x| x.to_string()).collect();
                    wtr.write_record(&record).expect("Failed to write CSV row");
                }
                wtr.flush().expect("Failed to flush writer");
                println!("Saved {} results to {}", reg, path);
            } else {
                println!("Error: Register {} not found for storage", reg);
            }
        }

        // Using the C++ Kernel for MatAdd via FFI
        NexusInstruction::MatAdd { out, a, b } => {
            let mat_a = rf.get(&a).expect("Register A not found");
            let mat_b = rf.get(&b).expect("Register B not found");

            let mut result_data = vec![0.0; mat_a.data.len()];
            
            unsafe {
                c_parallel_add(
                    mat_a.data.as_ptr(), 
                    mat_b.data.as_ptr(), 
                    result_data.as_mut_ptr(), 
                    mat_a.data.len() as i32
                );
            }

            let out_matrix = Matrix { data: result_data, rows: mat_a.rows, cols: mat_a.cols };
            rf.set(&out, out_matrix);
            println!("Performed Accelerated C++ MatAdd: {} + {} -> {}", a, b, out);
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

        NexusInstruction::ApplyReLU { reg } => {
            if let Some(matrix) = rf.storage.get_mut(&reg) {
                matrix.data.par_iter_mut().for_each(|x| {
                    if *x < 0.0 { *x = 0.0; } 
                });
                println!("Applied Parallel ReLU to {}", reg);
            }
        }

        NexusInstruction::Halt => println!("System Halted."),
    }
}