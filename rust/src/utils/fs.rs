pub fn readfile(path: &str) -> String {
    std::fs::read_to_string(path).expect("Failed to read");
}
