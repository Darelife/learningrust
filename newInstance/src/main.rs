use std::fs;

fn main() {
  // let text = fs::read_to_string("src/main.rs").expect("Unable to read file");

  let text = fs::read_to_string("textttt.txt");

  match text {
    Ok(file_content) => {
      println!("File read. Content: {:?}", file_content);
    }
    Err(e) => {
      println!("Error reading file: {:?}", e);
    }
  }
}
