use std::{
    env,
    process::{Command, Stdio},
};

use crate::daemon::Daemon;

pub async fn handle_daemon_start() -> Result<(), Box<dyn std::error::Error>> {
    let exe = env::current_exe()?;
    Command::new(exe)
        .args(["daemon", "run"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .stdin(Stdio::null())
        .spawn()?;
    Ok(())
}

pub async fn handle_daemon_run() -> Result<(), Box<dyn std::error::Error>> {
    let mut deamon = Daemon::new("weave");
    deamon.start().await?;
    Ok(())
}

pub async fn handle_daemon_stop() -> Result<(), Box<dyn std::error::Error>> {
      let deamon = Daemon::new("weave");
    deamon.stop().await?;
    Ok(())
}

pub async fn handle_daemon_status() -> Result<(), Box<dyn std::error::Error>> {
    let daemon = Daemon::new("weave");
    daemon.status().await?;
    Ok(())
}