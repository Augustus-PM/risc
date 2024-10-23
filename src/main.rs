mod cpu;
mod mem;
mod bus;

use cpu::CPU;
use mem::Memory;
use bus::Bus;
use std::io::Write;

fn main() {
    let memory_size = 1024;
    let memory = Memory::new(memory_size);
    let bus = Bus::new(memory_size);
    let mut cpu = CPU::new(bus);

    loop {
        print!("> ");
        std::io::stdout().flush().unwrap();

        let mut input = String::new();
        std::io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        if input.is_empty() {
            continue;
        }

        let tokens: Vec<&str> = input.split_whitespace().collect();
        if tokens.len() != 3 {
            println!("Invalid input. Please enter an expression in the format: <number> <operator> <number>");
            continue;
        }

        let num1: i32 = match tokens[0].parse() {
            Ok(n) => n,
            Err(_) => {
                println!("Invalid number: {}", tokens[0]);
                continue;
            }
        };

        let num2: i32 = match tokens[2].parse() {
            Ok(n) => n,
            Err(_) => {
                println!("Invalid number: {}", tokens[2]);
                continue;
            }
        };

        let result = match tokens[1] {
            "+" => num1.wrapping_add(num2),
            "-" => num1.wrapping_sub(num2),
            "*" => num1.wrapping_mul(num2),
            "/" => {
                if num2 == 0 {
                    println!("Division by zero is not allowed.");
                    continue;
                }
                num1.wrapping_div(num2)
            }
            _ => {
                println!("Invalid operator: {}", tokens[1]);
                continue;
            }
        };

        println!("{}", result);
    }
}
