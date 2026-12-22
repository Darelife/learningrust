use std::fs::read_to_string;

fn main() {
  let result = func(String::from("abc.txt"));
}

fn func(file_path: String) -> Result<String, String> {
  let result = read_to_string(file_path);
  match result {
    Ok(text) => return Ok(text),
    Err(e) => return Err(String::from("Contents not found")),
  }
}
