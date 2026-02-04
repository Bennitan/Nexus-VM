fn main() {
    cc::Build::new()
        .file("src/kernels.cpp")
        .compile("nexus_kernels");
}
