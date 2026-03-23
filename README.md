# Is Odd Or Even 🦀

A clean and efficient Rust program designed to determine if a user-provided integer is **Odd** or **Even**. This project serves as a perfect example of basic Rust syntax and terminal I/O. 🖥️

## Key Features ✨

* **User Input Integration:** Uses `std::io` to capture real-time input from the terminal. 📥
* **Safe Parsing:** Implements `trim()` and `parse()` with `unwrap_or(0)` for basic error resilience. 🛡️
* **Pure Rust Logic:** Utilizes the modulo operator `%` for lightning-fast parity checks. ⚡
* **No Bloat:** Built to be compiled directly with `rustc`. No Cargo overhead! 📦

## How to Compile 🛠️

To generate your executable, run this command in your terminal:

```bash
rustc Source/main.rs -o main
