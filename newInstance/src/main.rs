struct User {
  active: bool,
  username: String,
}

fn main() {
  let user1 = User {
    active: true,
    username: String::from("darelife"),
  };
  if user1.active {
    println!("{} is active", user1.username);
  } else {
    println!("{} is inactive", user1.username);
  }
  // println!((user1.active?"The user is active":"The user is inactive"));
}
