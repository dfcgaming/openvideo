fn main() {
    println!("cargo:rustc-link-search=native=target/mpv");
    println!("cargo:rustc-link-lib=dylib=mpv");
}
