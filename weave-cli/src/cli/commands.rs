use crate::cli::{
    auth_handler::{handle_login, handle_logout, handle_register},
    daemon_handler::{
        handle_daemon_run, handle_daemon_start, handle_daemon_status, handle_daemon_stop,
    },
    network_handler::{
        handle_network_create, handle_network_join, handle_network_leave, handle_network_list,
    },
};

#[derive(Debug, clap::Parser)]
pub struct Cli {
    #[clap(subcommand)]
    pub commands: Commands,
}

#[derive(Debug, clap::Subcommand)]
pub enum Commands {
    /// authentication related command
    Auth(Auth),

    /// network related command
    Network(Network),

    /// daemon related command
    #[clap(hide = true)]
    Daemon(Daemon),
}

#[derive(Debug, clap::Args)]
pub struct Auth {
    #[clap(subcommand)]
    pub commands: AuthCommands,
}

#[derive(Debug, clap::Subcommand)]
pub enum AuthCommands {
    /// login to existing account
    Login(LoginArgs),

    /// register a new account
    Register(RegisterArgs),

    /// logout from current account
    Logout,
}

#[derive(Debug, clap::Args)]
pub struct LoginArgs {
    /// Email address
    #[clap(short, long)]
    pub email: Option<String>,

    /// Password
    #[clap(short, long)]
    pub password: Option<String>,
}

#[derive(Debug, clap::Args)]
pub struct RegisterArgs {
    /// Username
    #[clap(short, long)]
    pub username: Option<String>,

    /// Email address
    #[clap(short, long)]
    pub email: Option<String>,

    /// Password
    #[clap(short, long)]
    pub password: Option<String>,
}

#[derive(Debug, clap::Args)]
pub struct Network {
    #[clap(subcommand)]
    pub commands: NetworkCommands,
}

#[derive(Debug, clap::Subcommand)]
pub enum NetworkCommands {
    /// create a new network
    Create(CreateNetworkArgs),

    /// join the network
    Join(JoinLeaveNetworkArgs),

    /// leave the network
    Leave(JoinLeaveNetworkArgs),

    /// list all available networks
    List,
}

#[derive(Debug, clap::Args)]
pub struct CreateNetworkArgs {
    /// Network name
    #[clap(short, long)]
    pub name: Option<String>,
}

#[derive(Debug, clap::Args)]
pub struct JoinLeaveNetworkArgs {
    /// Network ID
    #[clap(short, long)]
    pub id: Option<String>,
}

#[derive(Debug, clap::Args)]
pub struct Daemon {
    #[clap(subcommand)]
    commands: DaemonCommands,
}

#[derive(Debug, clap::Subcommand)]
pub enum DaemonCommands {
    /// Start the daemon
    Start,

    /// Run the daemon mode
    Run,

    /// Fetch the daemon status
    Status,

    /// Stop the daemon
    Stop,
}

impl Cli {
    pub async fn run(self) -> Result<(), Box<dyn std::error::Error>> {
        match self.commands {
            Commands::Auth(auth_commands) => match auth_commands.commands {
                AuthCommands::Login(args) => handle_login(args).await?,
                AuthCommands::Register(args) => handle_register(args).await?,
                AuthCommands::Logout => handle_logout()?,
            },
            Commands::Network(network_commands) => match network_commands.commands {
                NetworkCommands::Create(args) => handle_network_create(args).await?,
                NetworkCommands::List => handle_network_list().await?,
                NetworkCommands::Join(args) => handle_network_join(args).await?,
                NetworkCommands::Leave(args) => handle_network_leave(args).await?,
            },
            Commands::Daemon(daemon_commands) => match daemon_commands.commands {
                DaemonCommands::Start => handle_daemon_start().await?,
                DaemonCommands::Stop => handle_daemon_stop().await?,
                DaemonCommands::Run => handle_daemon_run().await?,
                DaemonCommands::Status => handle_daemon_status().await?,
            },
        };

        Ok(())
    }
}
