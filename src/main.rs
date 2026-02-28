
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

    let x = 5; 
    if x == 5 {
        println!("x is equal to 5");
    } else {
        println!("x is not equal to 5");
    }
  }

  