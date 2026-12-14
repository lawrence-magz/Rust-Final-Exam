# Student Information Management System (Rust)

A basic command-line **Student Information Management System** written in Rust for the Rust final exam.

The program provides a simple menu to manage student records and saves them to a plain text file (`students.txt`), so the data is still there the next time the program runs.

## Features

1. **Add Student** – enter a student's Name, Student ID, and Course.
2. **Display All Students** – show every saved record in a table.
3. **Search Student by ID** – find and display one student using their Student ID.
4. **Exit** – close the program.

Extra checks:

- Empty fields are not accepted; the program asks again.
- Student IDs must be unique, so the same ID cannot be added twice.
- Searching by ID ignores upper/lower case (`s001` finds `S001`).
- Invalid menu choices show an error message instead of crashing.
- Every new student is saved to `students.txt` immediately, so no data is lost when the program is closed.

## Rust Concepts Used

| Concept | Where it is used |
|---|---|
| Variables & data types | `String`, `usize`, `Vec<Student>`, `Option<T>`, constants |
| Struct & methods | `Student` holds name, student ID, and course; `new`, `to_line`, `from_line` |
| Functions | `show_menu`, `add_student`, `display_students`, `search_student`, `find_student`, `read_input`, `read_required`, `load_students`, `append_student` |
| Modules | The code is split into `main`, `student`, `input`, `storage`, and `operations` |
| File handling | `fs::read_to_string` to load, `OpenOptions` + `writeln!` to save |
| Loops | `loop` for the main menu and input retries, `for` to go through records |
| Conditional statements | `if` / `else` and `match` for menu choices and validation |
| Borrowing | `&mut Vec<Student>` to add, `&[Student]` to read |

## Project Structure

```
rust-final-exam/
├── Cargo.toml      # Project configuration
├── README.md       # This file
├── .gitignore      # Ignores the build folder (target/)
└── src/
    ├── main.rs        # Starts the program: menu and main loop
    ├── student.rs     # Student struct; converts a student to/from a line of text
    ├── input.rs       # Reads and validates keyboard input
    ├── storage.rs     # Loads and saves records in students.txt
    └── operations.rs  # Menu actions: add, display, search
```

### How the modules work together

```
main.rs ──► operations.rs ──► input.rs     (ask the user for data)
   │              │
   │              └──────────► storage.rs ──► student.rs   (save a record)
   └──► storage.rs (load all records when the program starts)
```

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) (includes `cargo`). Check that it is installed:

```bash
rustc --version
cargo --version
```

## How to Run

1. Clone the repository:

   ```bash
   git clone https://github.com/<your-username>/rust-final-exam.git
   cd rust-final-exam
   ```

2. Build and run the program:

   ```bash
   cargo run
   ```

3. Choose an option from the menu by typing its number and pressing **Enter**.

To build an optimized executable instead:

```bash
cargo build --release
./target/release/rust-final-exam        # Linux / macOS
target\release\rust-final-exam.exe      # Windows
```

## Example Session

```
==========================================
   Student Information Management System
==========================================
Loaded 0 student record(s) from students.txt.

--------------- MAIN MENU ----------------
1. Add Student
2. Display All Students
3. Search Student by ID
4. Exit
------------------------------------------
Enter your choice (1-4): 1

--- Add Student ---
Enter Name: Juan Dela Cruz
Enter Student ID: 2024-0001
Enter Course: BS Computer Science
Student added and saved successfully!

...
Enter your choice (1-4): 2

--- All Student Records ---
No.   Name                      Student ID      Course
----------------------------------------------------------------------
1     Juan Dela Cruz            2024-0001       BS Computer Science
----------------------------------------------------------------------
Total students: 1

...
Enter your choice (1-4): 3

--- Search Student ---
Enter Student ID to search: 2024-0001
Student found:
  Name       : Juan Dela Cruz
  Student ID : 2024-0001
  Course     : BS Computer Science

...
Enter your choice (1-4): 4
Exiting the program. Goodbye!
```

## Data File

Records are saved in `students.txt`, created in the folder where you run the program. Each line holds one student, with fields separated by `|`:

```
Juan Dela Cruz|2024-0001|BS Computer Science
Maria Santos|2024-0002|BS Information Technology
```

Because `|` is the separator, it cannot be used inside a name, ID, or course. Delete `students.txt` to start with an empty list.
