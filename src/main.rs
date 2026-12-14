//! Lawrence Magno
//! Student Information Management System
//!
//! Entry point of the program. It shows the menu and calls the right
//! function for each choice. The real work is done in the other modules:
//!
//!   student.rs    - the Student data type
//!   input.rs      - reading what the user types
//!   storage.rs    - saving and loading records (students.txt)
//!   operations.rs - add, display and search students

mod input;  
mod operations;
mod storage;
mod student;

use student::Student;

fn main() {
    println!("==========================================");
    println!("   Student Information Management System");
    println!("==========================================");

    // Load the records saved by earlier runs of the program.
    let mut students: Vec<Student> = storage::load_students();
    println!(
        "Loaded {} student record(s) from {}.",
        students.len(),
        storage::DATA_FILE
    );

    // Main program loop: keep showing the menu until the user exits.
    loop {
        show_menu();

        let choice = match input::read_input("Enter your choice (1-4): ") {
            Some(text) => text,
            // End of input (e.g. Ctrl+D): leave the program cleanly.
            None => {
                println!("\nNo more input. Exiting the program. Goodbye!");
                break;
            }
        };

        match choice.as_str() {
            "1" => operations::add_student(&mut students),
            "2" => operations::display_students(&students),
            "3" => operations::search_student(&students),
            "4" => {
                println!("Exiting the program. Goodbye!");
                break;
            }
            _ => println!("Invalid choice. Please enter a number from 1 to 4."),
        }
    }
}

/// Prints the main menu.
fn show_menu() {
    println!();
    println!("--------------- MAIN MENU ----------------");
    println!("1. Add Student");
    println!("2. Display All Students");
    println!("3. Search Student by ID");
    println!("4. Exit");
    println!("------------------------------------------");
}