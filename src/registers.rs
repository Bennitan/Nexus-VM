use std::collections::HashMap;

#[derive(Debug)]
pub struct Matrix {
    pub data: Vec<f32>,
    pub rows: usize,
    pub cols: usize,
}

pub struct RegisterFile {
    // Maps a name like "NX0" to a Matrix
    pub storage: HashMap<String, Matrix>,
}

impl RegisterFile {
    pub fn new() -> Self {
        Self {
            storage: HashMap::new(),
        }
    }

    pub fn set(&mut self, name: &str, matrix: Matrix) {
        self.storage.insert(name.to_string(), matrix);
    }

    pub fn get(&self, name: &str) -> Option<&Matrix> {
        self.storage.get(name)
    }
}