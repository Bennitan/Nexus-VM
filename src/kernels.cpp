extern "C" {
    // This function adds two arrays of floats as fast as possible
    void c_parallel_add(const float* a, const float* b, float* out, int size) {
        for (int i = 0; i < size; ++i) {
            out[i] = a[i] + b[i];
        }
    }
}