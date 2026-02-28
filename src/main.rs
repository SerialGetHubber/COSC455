
//my hello world program

fn main() {
    let mut letters = ['a', 'b', 'c', 'd', 'e'];
    letters [0] = 'z';
    let first_letter = letters[0];
    println!("The first letter is {}", first_letter);

    say_hello();
  }
  

  fn say_hello() {
    println!("Hello, world!");
  }

  