# RISC-V Calculator Emulator

This project is a RISC-V calculator emulator implemented in Rust. It supports basic arithmetic operations such as addition, subtraction, multiplication, and division. The emulator includes a command-line interface for user interaction.

## Installation

To install the RISC-V calculator emulator, follow these steps:

1. Clone the repository:
   ```
   git clone https://github.com/Augustus-PM-Jacobin/risc.git
   ```
2. Navigate to the project directory:
   ```
   cd risc
   ```
3. Build the project using Cargo:
   ```
   cargo build --release
   ```

## Usage

To use the RISC-V calculator emulator, follow these steps:

1. Run the emulator:
   ```
   cargo run --release
   ```
2. Enter arithmetic expressions using the command-line interface. For example:
   ```
   > 5 + 3
   8
   > 10 - 2
   8
   > 4 * 7
   28
   > 20 / 4
   5
   ```
