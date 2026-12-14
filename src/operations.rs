//! The menu actions: add, display and search students.

use crate::input::read_required;
use crate::storage::{self, DATA_FILE};
use crate::student::Student;

/// Asks for a student's details, saves the record and adds it to the list.
pub fn add_student(students: &mut Vec<Student>) {
    println!("\n--- Add Student ---");

    let name = match read_required("Enter Name: ") {
        Some(value) => value,
        None => return,
    };

    let student_id = match read_required("Enter Student ID: ") {
        Some(value) => value,
        None => return,
    };

    // Student IDs must be unique.
    if find_student(students, &student_id).is_some() {
        println!(
            "A student with ID '{}' already exists. Record not added.",
            student_id
        );
        return;
    }

    let course = match read_required("Enter Course: ") {
        Some(value) => value,
        None => return,
    };

    let student = Student::new(name, student_id, course);

    // Save to the file right away, so the record is kept even if the
    // program is closed without choosing "Exit".
    match storage::append_student(&student) {
        Ok(()) => {
            students.push(student);
            println!("Student added and saved successfully!");
        }
        Err(error) => println!("Could not save the student to {}: {}", DATA_FILE, error),
    }
}

/// Prints every student record in a table.
pub fn display_students(students: &[Student]) {
    println!("\n--- All Student Records ---");

    if students.is_empty() {
        println!("No student records found.");
        return;
    }

    println!(
        "{:<5} {:<25} {:<15} {:<25}",
        "No.", "Name", "Student ID", "Course"
    );
    println!("{}", "-".repeat(70));

    for (index, student) in students.iter().enumerate() {
        let number: usize = index + 1;
        println!(
            "{:<5} {:<25} {:<15} {:<25}",
            number, student.name, student.student_id, student.course
        );
    }

    println!("{}", "-".repeat(70));
    println!("Total students: {}", students.len());
}

/// Asks for a Student ID and shows the matching record, if any.
pub fn search_student(students: &[Student]) {
    println!("\n--- Search Student ---");

    let student_id = match read_required("Enter Student ID to search: ") {
        Some(value) => value,
        None => return,
    };

    match find_student(students, &student_id) {
        Some(student) => {
            println!("Student found:");
            println!("  Name       : {}", student.name);
            println!("  Student ID : {}", student.student_id);
            println!("  Course     : {}", student.course);
        }
        None => println!("No student found with ID '{}'.", student_id),
    }
}

/// Looks up a student by ID (case-insensitive).
fn find_student<'a>(students: &'a [Student], student_id: &str) -> Option<&'a Student> {
    students
        .iter()
        .find(|student| student.student_id.eq_ignore_ascii_case(student_id))
}