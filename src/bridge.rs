extern "C" {
    fn c_parallel_add(a: *const f32, b: *const f32, out: *mut f32, size: i32);
}

pub fn fast_add(a: &[f32], b: &[f32]) -> Vec<f32> {
    let mut result = vec![0.0; a.len()];
    unsafe {
        c_parallel_add(a.as_ptr(), b.as_ptr(), result.as_mut_ptr(), a.len() as i32);
    }
    result
}