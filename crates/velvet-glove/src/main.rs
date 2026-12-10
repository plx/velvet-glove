use velvet_glove::scaffold::cli::Cli;

fn main() -> std::process::ExitCode {
    match Cli::parse_validated() {
        Ok(cli) => velvet_glove::run(cli),
        Err(status) => status,
    }
}
