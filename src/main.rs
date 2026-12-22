use rand::prelude::*;
use std::io;
fn main() {
    let guess_list = ["grape", "banana", "orange", "apple", "kiwi"];
    let mut rng = rand::rng();
    let index = rng.random_range(0..guess_list.len());

    let random_fruit = guess_list[index];
    println!("Random fruit: {}", random_fruit);
    let mut input = String::new();
    loop {
        match io::stdin().read_line(&mut input) {
            Ok(_) => {
                let fruit_selected = input.trim().to_lowercase();
                println!("You selected: {}", fruit_selected);
                if !guess_list.contains(&&fruit_selected.as_str()) {
                    println!("Invalid fruit selected");
                    continue;
                }
                if guess_checker(&fruit_selected, random_fruit) {
                    println!("You guessed it right!");
                    break;
                } else {
                    println!("Retry! The correct fruit was: {}", random_fruit);
                }
            }
            Err(_) => {
                println!("Error reading input");
            }
        }
    }
}

fn guess_checker(fruit_selected: &str, random_fruit: &str) -> bool {
   return  fruit_selected == random_fruit;
}