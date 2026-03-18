use clap::Parser;
use std::io::{self, Read, Write};
use std::process::{Command, Stdio};

#[derive(Parser)]
#[command(name = "clipboard")]
#[command(about = "Copy text to clipboard from stdin or arguments", long_about = None)]
struct Cli {
    #[arg(help = "Text to copy to clipboard")]
    text: Option<String>,
}

fn get_clipboard_command() -> Option<(&'static str, Vec<&'static str>)> {
    if cfg!(target_os = "macos") {
        Some(("pbcopy", vec![]))
    } else if cfg!(target_os = "linux") {
        if Command::new("which")
            .arg("xclip")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            Some(("xclip", vec!["-selection", "clipboard"]))
        } else if Command::new("which")
            .arg("xsel")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            Some(("xsel", vec!["--clipboard", "--input"]))
        } else {
            None
        }
    } else {
        None
    }
}

fn copy_to_clipboard(content: &str) -> Result<(), String> {
    let (cmd, args) = get_clipboard_command().ok_or_else(|| {
        "No clipboard command available. Install xclip or xsel on Linux.".to_string()
    })?;

    let mut child = Command::new(cmd)
        .args(&args)
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to start {}: {}", cmd, e))?;

    child
        .stdin
        .as_mut()
        .ok_or_else(|| "Failed to get stdin".to_string())?
        .write_all(content.as_bytes())
        .map_err(|e| format!("Failed to write to clipboard: {}", e))?;

    child
        .wait()
        .map_err(|e| format!("Failed to wait for clipboard command: {}", e))?;

    Ok(())
}

fn main() {
    let cli = Cli::parse();

    let input = if let Some(text) = cli.text {
        text
    } else {
        let mut input = String::new();
        if atty::is(atty::Stream::Stdin) {
            eprintln!("Error: No input provided. Use --help for usage information.");
            std::process::exit(1);
        }
        io::stdin()
            .read_to_string(&mut input)
            .expect("Failed to read stdin");
        input
    };

    let input = input.trim();

    if input.is_empty() {
        eprintln!("Error: No text to copy.");
        std::process::exit(1);
    }

    match copy_to_clipboard(input) {
        Ok(()) => {
            let preview = if input.len() > 50 {
                format!("{}...", &input[..50])
            } else {
                input.to_string()
            };
            println!("Copied to clipboard: {}", preview);
        }
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}
