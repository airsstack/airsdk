fn main() {
    println!("{}", concat!(env!("CARGO_PKG_NAME"), "-transport/", env!("CARGO_PKG_VERSION")));
}
