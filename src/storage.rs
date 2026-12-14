//! Saving and loading student records using a plain text file,
//! one student per line.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};

use crate::student::Student;

/// The file where student records are saved.
pub const DATA_FILE: &str = "students.txt";

/// The character that separates the fields of a record in the data file.
pub const SEPARATOR: char = '|';

/// Reads all student records from the data file.
/// Returns an empty list if the file does not exist yet.
pub fn load_students() -> Vec<Student> {
    let mut students: Vec<Student> = Vec::new();

    let content = match fs::read_to_string(DATA_FILE) {
        Ok(text) => text,
        Err(_) => return students, // first run: no file yet
    };

    for (index, line) in content.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }

        match Student::from_line(line) {
            Some(student) => students.push(student),
            None => println!(
                "Warning: skipped invalid line {} in {}.",
                index + 1,
                DATA_FILE
            ),
        }
    }

    students
}

/// Adds one student as a new line at the end of the data file.
/// The file is created if it does not exist.
pub fn append_student(student: &Student) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(DATA_FILE)?;

    writeln!(file, "{}", student.to_line())
}