fn main() {
  let x = 10;
  println!("{}", fib(x));
  let my_string = String::from("Hello World");
  println!("String length = {} {}", get_string_length(my_string), "!!!");
}

fn fib(num: i32) -> i32 {
  let (mut a, mut b) = (0, 1);
  if num == 0 {
    return 0;
  } else if num == 1 {
    return 1;
  }
  print!("0 1 ");
  for _ in 0..num - 1 {
    let temp = b;
    b = a + b;
    a = temp;
    print!("{} ", b);
  }
  println!("");
  return b;
}

fn get_string_length(s: String) -> usize {
  s.chars().count()
}
