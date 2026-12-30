use treasure_hunt::{cli, config, ui::App};

fn main() {
    match cli::parse(std::env::args().skip(1)) {
        Ok(cli::Action::Run(config)) => {
            if let Err(error) = App::new(config).run() {
                eprintln!("treasure-hunt: {error}");
                std::process::exit(1);
            }
        }
        Ok(cli::Action::Adventure { path, seed, resume }) => {
            if let Err(error) = treasure_hunt::ui::expedition::run(&path, seed, resume) {
                eprintln!("treasure-hunt: {error}");
                std::process::exit(1);
            }
        }
        Ok(cli::Action::ValidateConfig(paths)) => {
            let mut failed = false;
            for path in paths {
                let result = std::fs::read_to_string(&path)
                    .map_err(|error| error.to_string())
                    .and_then(|input| config::validate(&input));
                match result {
                    Ok(_) => println!("{path}: valid"),
                    Err(error) => {
                        eprintln!("{path}: {error}");
                        failed = true;
                    }
                }
            }
            if failed {
                std::process::exit(2);
            }
        }
        Ok(cli::Action::Print(text)) => println!("{text}"),
        Err(error) => {
            eprintln!("treasure-hunt: {error}\n\n{}", cli::help());
            std::process::exit(2);
        }
    }
}
