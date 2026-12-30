use crate::game::GameConfig;

pub enum Action {
    Run(GameConfig),
    Adventure {
        path: String,
        seed: Option<u64>,
        resume: bool,
    },
    Print(String),
    ValidateConfig(Vec<String>),
}

pub fn parse(args: impl Iterator<Item = String>) -> Result<Action, String> {
    let mut args = args.peekable();
    if args.peek().is_some_and(|arg| arg == "--validate-config") {
        args.next();
        let paths: Vec<_> = args.collect();
        if paths.is_empty() {
            return Err("--validate-config requires at least one path".into());
        }
        return Ok(Action::ValidateConfig(paths));
    }

    if args.peek().is_some_and(|arg| arg == "--adventure") {
        args.next();
        let path = value(&mut args, "--adventure")?;
        let mut seed = None;
        let mut resume = false;
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--seed" => seed = Some(number(&mut args, &arg)?),
                "--resume" => resume = true,
                _ => return Err(format!("unknown adventure option: {arg}")),
            }
        }
        return Ok(Action::Adventure { path, seed, resume });
    }

    let mut difficulty = "intermediate".to_string();
    let mut width = None;
    let mut height = None;
    let mut mines = None;
    let mut seed = None;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Action::Print(help())),
            "-V" | "--version" => {
                return Ok(Action::Print(format!(
                    "treasure-hunt {}",
                    env!("CARGO_PKG_VERSION")
                )));
            }
            "-d" | "--difficulty" => difficulty = value(&mut args, &arg)?,
            "--width" => width = Some(number(&mut args, &arg)?),
            "--height" => height = Some(number(&mut args, &arg)?),
            "--mines" => mines = Some(number(&mut args, &arg)?),
            "--seed" => seed = Some(number(&mut args, &arg)?),
            unknown => return Err(format!("unknown option: {unknown}")),
        }
    }

    let mut config = match difficulty.as_str() {
        "beginner" => GameConfig::beginner(),
        "intermediate" => GameConfig::intermediate(),
        "expert" => GameConfig::expert(),
        "custom" => GameConfig::new(
            width.ok_or("custom difficulty requires --width")?,
            height.ok_or("custom difficulty requires --height")?,
            mines.ok_or("custom difficulty requires --mines")?,
            "custom",
        )?,
        _ => return Err("difficulty must be beginner, intermediate, expert, or custom".into()),
    };
    if (width.is_some() || height.is_some() || mines.is_some()) && difficulty != "custom" {
        return Err("--width, --height, and --mines require --difficulty custom".into());
    }
    config.seed = seed;
    Ok(Action::Run(config))
}

fn value(args: &mut impl Iterator<Item = String>, option: &str) -> Result<String, String> {
    args.next()
        .ok_or_else(|| format!("{option} requires a value"))
}

fn number<T: std::str::FromStr>(
    args: &mut impl Iterator<Item = String>,
    option: &str,
) -> Result<T, String> {
    value(args, option)?
        .parse()
        .map_err(|_| format!("invalid value for {option}"))
}

pub fn help() -> String {
    format!(
        "treasure-hunt {}\nA fast, responsive treasure-hunt prototype for the terminal.\n\nUSAGE:\n  treasure-hunt [OPTIONS]\n\nOPTIONS:\n  -d, --difficulty <LEVEL>  beginner, intermediate, expert, or custom [default: intermediate]\n      --width <COLUMNS>      Custom board width (5..=100)\n      --height <ROWS>        Custom board height (5..=100)\n      --mines <COUNT>        Custom mine count\n      --seed <NUMBER>        Reproducible board seed\n      --adventure <PATH> [--seed <NUMBER>] [--resume]  Play adventure JSON or a browser export\n      --validate-config <PATH>...  Validate adventure JSON configurations\n  -h, --help                 Print help\n  -V, --version              Print version\n\nEXAMPLES:\n  treasure-hunt -d beginner\n  treasure-hunt -d expert\n  treasure-hunt -d custom --width 40 --height 20 --mines 130",
        env!("CARGO_PKG_VERSION")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_intermediate() {
        let Action::Run(config) = parse(std::iter::empty()).expect("default config") else {
            panic!("expected run");
        };
        assert_eq!((config.width, config.height, config.mines), (16, 16, 40));
    }

    #[test]
    fn parses_custom_board() {
        let args = [
            "-d", "custom", "--width", "40", "--height", "20", "--mines", "130",
        ];
        let Action::Run(config) = parse(args.into_iter().map(str::to_string)).expect("custom")
        else {
            panic!("expected run");
        };
        assert_eq!((config.width, config.height, config.mines), (40, 20, 130));
    }

    #[test]
    fn rejects_partial_custom_board() {
        let args = ["-d", "custom", "--width", "10"];
        assert!(parse(args.into_iter().map(str::to_string)).is_err());
    }
}
