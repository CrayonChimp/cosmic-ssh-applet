use std::{
    fs,
    io::{self, Write},
    path::PathBuf,
    process::{Command, Stdio},
};

fn home_dir() -> io::Result<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "HOME is not set"))
}

pub fn load_hosts() -> io::Result<Vec<String>> {
    let path = home_dir()?.join(".ssh/config");
    let content = fs::read_to_string(path)?;

    let mut hosts = Vec::new();

    for line in content.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        let mut parts = line.split_whitespace();

        let Some(directive) = parts.next() else {
            continue;
        };

        if !directive.eq_ignore_ascii_case("Host") {
            continue;
        }

        for host in parts {
            if host.starts_with('!') || host.contains('*') || host.contains('?') {
                continue;
            }

            if !hosts.iter().any(|existing| existing == host) {
                hosts.push(host.to_string());
            }
        }
    }

    hosts.sort();
    Ok(hosts)
}

fn default_terminal() -> io::Result<PathBuf> {
    let path =
        home_dir()?.join(".config/cosmic/com.system76.CosmicSettings.Shortcuts/v1/system_actions");

    let content = fs::read_to_string(path)?;

    let value = content
        .split_once("Terminal:")
        .map(|(_, value)| value.trim_start())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "Terminal setting not found in COSMIC configuration",
            )
        })?;

    let value = value
        .strip_prefix('"')
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Invalid Terminal setting"))?;

    let end = value
        .find('"')
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Invalid Terminal setting"))?;

    Ok(PathBuf::from(&value[..end]))
}

pub fn connect(host: &str) -> io::Result<()> {
    let terminal = default_terminal()?;

    let name = terminal
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");

    if name == "kitty-session-launcher" {
        Command::new(&terminal)
            .arg("--")
            .arg("ssh")
            .arg(host)
            .spawn()?;
        return Ok(());
    }

    if name == "kitty" {
        let mut session = String::from(
            "launch --type=os-window-dock --dock-edge=bottom --dock-size=1 --dock-skip-focus --spacing margin=4 --spacing padding-v=4 --spacing padding-h=2 /usr/bin/python3 -u /home/crayonchimp/.config/kitty/statusbar.py\n",
        );

        session.push_str(&format!("launch ssh {}\n", host));

        let mut child = Command::new(&terminal)
            .arg("-o")
            .arg("allow_remote_control=yes")
            .arg("--session")
            .arg("-")
            .stdin(Stdio::piped())
            .spawn()?;

        let mut stdin = child.stdin.take().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::BrokenPipe,
                "Failed to open Kitty session input",
            )
        })?;

        stdin.write_all(session.as_bytes())?;
        drop(stdin);

        return Ok(());
    }

    let mut command = Command::new(&terminal);

    match name {
        "foot" => {
            command.arg("ssh").arg(host);
        }
        "alacritty" => {
            command.arg("-e").arg("ssh").arg(host);
        }
        "gnome-terminal" | "kgx" => {
            command.arg("--").arg("ssh").arg(host);
        }
        "konsole" => {
            command.arg("-e").arg("ssh").arg(host);
        }
        "wezterm" => {
            command.arg("start").arg("--").arg("ssh").arg(host);
        }
        "xfce4-terminal" => {
            command.arg("--execute").arg("ssh").arg(host);
        }
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                format!("Unsupported terminal: {}", terminal.display()),
            ));
        }
    }

    command.spawn()?;
    Ok(())
}
