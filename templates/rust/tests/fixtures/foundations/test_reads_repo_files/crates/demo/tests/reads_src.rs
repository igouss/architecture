#[test]
fn reads_src() {
    let _ = std::fs::read_to_string("src/lib.rs");
}
