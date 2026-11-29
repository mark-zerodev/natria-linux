use std::process::Command;

fn run(cmd: &str, args: &[&str], envs: &[(&str, &str)]) {
    let mut c = Command::new(cmd);
    c.args(args);
    for (k, v) in envs {
        c.env(k, v);
    }
    let _ = c.status();
}

fn main() {
    let apt_env = [("DEBIAN_FRONTEND", "noninteractive")];

    // 1. Update package lists and safely upgrade installed apps without prompts
    run("apt-get", &["update", "-q"], &apt_env);
    run(
        "apt-get",
        &[
            "upgrade",
        "-y",
        "-q",
        "-o",
        "Dpkg::Options::=--force-confdef",
        "-o",
        "Dpkg::Options::=--force-confold",
        ],
        &apt_env,
    );

    // 2. Remove dead dependencies and clean old package cache
    run("apt-get", &["autoremove", "-y", "-q"], &apt_env);
    run("apt-get", &["autoclean", "-q"], &apt_env);

    // 3. Update Flatpak store apps and remove unused runtimes
    run("flatpak", &["update", "-y", "--noninteractive"], &[]);
    run("flatpak", &["uninstall", "--unused", "-y", "--noninteractive"], &[]);

    // 4. Wipe system logs older than 7 days and cap journal size at 50 MB
    run("journalctl", &["--vacuum-time=7d"], &[]);
    run("journalctl", &["--vacuum-size=50M"], &[]);
}
