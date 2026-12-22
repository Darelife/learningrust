enum Shape {
  Rectangle(f64, f64),
  Circle(f64),
}

fn main() {
  let rect = Shape::Rectangle(10.0, 20.0);
  calculate_area(rect);
}

fn calculate_area(shape: Shape) -> f64 {
  let area = match shape {
    Shape::Rectangle(width, height) => width * height,
    Shape::Circle(radius) => 3.14 * radius * radius,
  };
  area
}
