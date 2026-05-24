use super::Sin;
pub fn check(line: &str, line_num: usize, repent: bool) -> Option<Sin> {
    let lower = line.to_lowercase();
    if lower.contains("kill") {
        return Some(Sin { line: line_num, message: "Lacks grace".to_string() });
    }
    None
}
