# Nexus VM: Hybrid Rust & C++ Execution Engine

Nexus VM is a high-performance mathematical virtual machine that bridges the safety and modern concurrency of **Rust** with the raw computational power of **C++**. It is designed to handle large-scale matrix operations using a custom instruction set.

## 🚀 Key Features
- **Hybrid Architecture**: Uses a Foreign Function Interface (FFI) to call optimized C++ kernels for performance-critical math operations.
- **Parallel Computing**: Leverages `Rayon` for multi-threaded matrix multiplication and activation layers.
- **Custom Instruction Set**: Supports memory operations (Load/Store), math (MatMul/MatAdd), and AI-standard activations (ReLU).
- **Data Pipeline**: Includes a Python-based data generator and a CSV ingestion/export system for handling large datasets.

## 🛠️ Tech Stack
- **Rust**: Main VM logic, register management, and parallel execution.
- **C++**: Accelerated math kernels for bias addition.
- **Python**: Data generation and preprocessing scripts.
- **Tools**: Cargo, MSVC/Clang, Rayon, and the `csv` crate.

## 🏁 Getting Started
1. **Generate Test Data**: 
   ```powershell
   python generate_data.py