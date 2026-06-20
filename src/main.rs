use std::env;
use std::path::PathBuf;
use std::process::{Command, ExitCode};
use sysinfo::Pid;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_usage(&args[0]);
        return ExitCode::FAILURE;
    }

    let flag_or_cmd = &args[1];

    let (target_command, command_args, target_dir) = match flag_or_cmd.as_str() {
        "-s" => {
            let mut system = sysinfo::System::new();
            system.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

            let my_pid = Pid::from_u32(std::process::id());
            
            let current_shell = system
                .process(my_pid)
                .and_then(|me| me.parent())
                .and_then(|parent_pid| system.process(parent_pid))
                .map(|parent_proc| parent_proc.name().to_string_lossy().into_owned())
                .unwrap_or_else(|| String::from("sh")); 

            (current_shell, vec![], None)
        }
        "-i" => {
            let shell = env::var("SHELL").unwrap_or_else(|_| String::from("/bin/sh"));
            let home_dir = env::var("HOME")
                .map(PathBuf::from)
                .or_else(|_| env::var("USERPROFILE").map(PathBuf::from))
                .ok();

            if home_dir.is_none() {
                eprintln!("Warning: Could not resolve home directory.");
            }
            (shell, vec![], home_dir)
        }
        _ => {
            let target = flag_or_cmd.clone();
            let sub_args = args[2..].to_vec();
            (target, sub_args, None)
        }
    };

    let mut cmd = Command::new(&target_command);
    cmd.args(&command_args);
    cmd.env("TERM", "xterm-256color");

    if let Some(dir) = target_dir {
        cmd.current_dir(dir);
    }

    match cmd.status() {
        Ok(exit_status) => {
            if let Some(code) = exit_status.code() {
                if code == 0 { ExitCode::SUCCESS } else { ExitCode::from(code as u8) }
            } else {
                ExitCode::FAILURE
            }
        }
        Err(e) => {
            eprintln!("Error executing '{}': {}", target_command, e);
            ExitCode::FAILURE
        }
    }
}

fn print_usage(binary_name: &str) {
    eprintln!("Usage:");
    eprintln!("  {} <command> [args...]  Executes a specific command with $TERM as xterm-256color", binary_name);
    eprintln!("  {} -s                   Spawns current interactive shell and preserves $PWD", binary_name);
    eprintln!("  {} -i                   Spawns login shell in home directory", binary_name);
}
