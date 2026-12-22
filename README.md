# 🍎 Fruit Guessing Game in Rust 🦀

## 📌 About the Project

Fruit Guessing Game is a simple command-line game developed
using Rust. The game randomly selects a fruit from a predefined
list, and the player must guess the correct fruit.

This project was built to practice fundamental Rust programming
concepts such as variables, arrays, loops, functions, user input,
random number generation, and error handling.

## 🎮 How the Game Works

1. The game contains five fruits:
   - Grape
   - Banana
   - Orange
   - Apple
   - Kiwi

2. The program randomly selects one fruit using the `rand` crate.

3. The player enters a fruit name through the terminal.

4. The program validates whether the entered fruit exists in
   the predefined list.

5. If the guess is correct, the game displays a success message
   and terminates.

6. If the guess is incorrect, the player can try again.

7. Invalid fruit names are rejected.

## 🚀 Features

- Random fruit selection
- Interactive command-line interface
- User input validation
- Case-insensitive fruit comparison
- Unlimited guessing attempts
- Error handling using Rust's `match` expression
- Separate function for checking guesses

## 🧠 What I Learned

While developing this project, I practiced several important
Rust programming concepts.

### 1. Arrays
Learned how to store multiple values in a fixed-size array
and access individual elements using indexing.

### 2. Random Number Generation
Used the `rand` crate to generate a random index and select
a fruit from the array.

### 3. User Input Handling
Learned how to read user input from the terminal using
`std::io::stdin().read_line()`.

### 4. Loops and Control Flow
Used the `loop` keyword to allow repeated guessing.

Practiced:
- `break` to terminate the game.
- `continue` to skip invalid inputs.
- `if` and `else` for conditional logic.

### 5. Error Handling
Used `match` with `Ok` and `Err` to handle the result
of reading user input.

### 6. String Manipulation
Practiced:
- `trim()` to remove whitespace and newline characters.
- `to_lowercase()` for case-insensitive input.
- `as_str()` to convert a String reference into a string slice.

### 7. Functions and Borrowing
Created a separate `guess_checker()` function to compare
the player's guess with the randomly selected fruit.

Learned how to pass string slices (`&str`) to functions
without transferring ownership.

### 8. Boolean Return Values
Practiced returning `true` or `false` from functions
based on comparison results.

## 🛠️ Technologies Used

- Language: Rust
- Package Manager: Cargo
- External Crate: rand
- Interface: Command Line (CLI)

## 🎯 Project Objective

The main objective of this project was to strengthen my
understanding of Rust fundamentals by building a small,
interactive application.

It helped me gain practical experience with Rust syntax,
control flow, borrowing, functions, and external crates.

## 🔮 Future Improvements

- Add a maximum number of guessing attempts.
- Implement a scoring system.
- Add difficulty levels.
- Provide hints after incorrect guesses.
- Allow players to restart the game.
- Track the total number of attempts.

## 👨‍💻 Author

**Ritesh Kumar Das**

Learning Rust through hands-on projects.
