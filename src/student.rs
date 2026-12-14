//! The Student data type and how one student is turned into a line of
//! text (for saving) and back again (for loading).

use crate::storage::SEPARATOR;

/// A single student record.
pub struct Student {
    pub name: String,
    pub student_id: String,
    pub course: String,
}

impl Student {
    /// Creates a new student.
    pub fn new(name: String, student_id: String, course: String) -> Student {
        Student {
            name,
            student_id,
            course,
        }
    }

    /// Turns the student into one line of text, e.g.
    /// `Juan Dela Cruz|2024-0001|BS Computer Science`
    pub fn to_line(&self) -> String {
        format!(
            "{}{}{}{}{}",
            self.name, SEPARATOR, self.student_id, SEPARATOR, self.course
        )
    }

    /// Reads a student from one line of text.
    /// Returns `None` if the line does not have exactly 3 fields.
    pub fn from_line(line: &str) -> Option<Student> {
        let parts: Vec<&str> = line.split(SEPARATOR).collect();

        if parts.len() == 3 {
            Some(Student::new(
                parts[0].to_string(),
                parts[1].to_string(),
                parts[2].to_string(),
            ))
        } else {
            None
        }
    }
}