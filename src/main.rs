mod cli;

use clap::Parser;
use cli::Cli;
use std::io::{self, Write};

fn main() {
    // parse startup arguments
    let cli = Cli::parse();

    println!("AgriDSB started");
    println!("Type 'help' for commands, 'quit' to exit");

    // Persistent interactive loop
    loop {
        // Prompt
        print!("> ");
        io::stdout()
            .flush()
            .unwrap();

        // Read input
        let mut input = String::new();
        if io::stdin()
            .read_line(&mut input)
            .is_err() {
            println!("Failed to read input");
            continue;
        }

        let command = input.trim();

        match command {
            "help" => {
                println!("Available commands:");
                println!("  help - Show this message");
                println!("  status - Show current status");
                println!("  quit   - Exit the program");
            }
            "status" => {
                println!("CLI config: {cli:#?}");
            }
            "quit" => {
                println!("Exiting AgriDSB");
                break;
            }
            "" => {
                // Ignore empty input
            }
            _ => {
                println!("Unknown command: {command}");
            }
        }
    }
}
