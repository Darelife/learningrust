struct Rect {
  width: i32,
  height: i32,
}

impl Rect {
  fn area(&self) -> i32 {
    self.width * self.height
  }
  fn get_area(rect: &Rect) -> i32 {
    rect.width * rect.height
  }
}

fn main() {
  let rect = Rect {
    width: 10,
    height: 12,
  };
  println!("{}", rect.area());
  println!("{}", Rect::get_area(&rect));
}
