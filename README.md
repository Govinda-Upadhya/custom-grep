# Custom Grep

A simple command-line search tool written in Rust that recursively searches for a pattern inside files, similar to the Unix `grep` command.

## Features

* 🔍 Search for a word or regular expression
* 📂 Recursively search through directories
* 📄 Display the file name and line number of each match
* 🔢 Count the number of matching lines using the `-c` flag
* ⚡ Built with Rust using the `clap`, `regex`, and `walkdir` crates

---

## Installation

Clone the repository:

```bash
git clone <repository-url>
cd custom-grep
```

Build the project:

```bash
cargo build --release
```

Run directly with Cargo:

```bash
cargo run -- --help
```

---

## Usage

```bash
cargo run -- -p <PATTERN> -f <FILE_OR_DIRECTORY>
```

### Options

| Flag              | Description                                          |
| ----------------- | ---------------------------------------------------- |
| `-p`, `--pattern` | Pattern or regular expression to search for          |
| `-f`, `--file`    | File or directory to search                          |
| `-c`, `--count`   | Print only the number of matching lines in each file |

---

## Examples

Search the `src` directory for the word `hello`:

```bash
cargo run -- -p hello -f src
```

Search the current directory recursively:

```bash
cargo run -- -p hello -f .
```

Count the number of matching lines instead of printing them:

```bash
cargo run -- -p hello -f src -c
```

---

## Example Output

```text
src/main.rs:18: println!("hello");
src/lib.rs:42: let greeting = "hello";
```

With the `-c` flag:

```text
src/main.rs: 3
src/lib.rs: 1
```

---

## Project Structure

```text
custom-grep/
├── src/
│   └── main.rs
├── Cargo.toml
├── Cargo.lock
└── README.md
```

---

## Crates Used

* **clap** – Command-line argument parsing
* **regex** – Regular expression matching
* **walkdir** – Recursive directory traversal

---


## Learning Goals

This project was built to practice:

* Rust file handling
* Recursive directory traversal
* Command-line argument parsing with `clap`
* Regular expressions with `regex`
* Error handling using `Result`
* Building real-world command-line utilities

---

## License

This project is open source and available under the MIT License.
