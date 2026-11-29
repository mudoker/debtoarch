// debtoarch — High-Speed Debian to Arch Linux Package Converter

mod archetype;
mod config;
mod control;
mod deb;
mod extractor;
mod installer;
mod launcher;
mod orchestrator;
mod packager;
mod remediator;
mod resolver;
mod scanner;
mod terminal;
mod verifier;

use orchestrator::ConversionOrchestrator;
use terminal::print_error;

fn main() {
    let config = match config::parse_cli_args() {
        Ok(cfg) => cfg,
        Err(err) => {
            print_error(&err);
            std::process::exit(1);
        }
    };

    let orchestrator = ConversionOrchestrator::new(config);
    orchestrator.run();
}
