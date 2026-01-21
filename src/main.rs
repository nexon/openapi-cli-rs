// Copyright (c) 2025 alberto.lagos
//
// Created: January 17, 2025

use clap::Parser;
use openapi_rs_cli::presentation::{Cli, Commands, Config, Generator};

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Generate(args) => {
            let config = Config::from(args);
            let mut generator = Generator::new(config);

            if let Err(e) = generator.run() {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
    }
}
