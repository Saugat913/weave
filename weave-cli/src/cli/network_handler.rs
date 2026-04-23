use inquire::{Select, Text};
use weave_core::api::{NetworkApi, models::network::CreateNetworkRequest};

use crate::cli::{CreateNetworkArgs, JoinLeaveNetworkArgs, create_base_client};



pub async fn handle_network_create(
    args: CreateNetworkArgs,
) -> Result<(), Box<dyn std::error::Error>> {
    let name = match args.name {
        Some(n) => n,
        None => Text::new("Network name: ")
            .with_help_message("Enter a name for your network")
            .prompt()
            .map_err(|e| format!("Failed to read network name: {}", e))?,
    };

    let base_client = create_base_client();
    let network_api = NetworkApi::new(&base_client);

    let request = CreateNetworkRequest { name: name.clone() };

    match network_api.create(request).await {
        Ok(response) => {
            println!("✓ Network created successfully!");
            println!("  Name: {}", response.data.name);
            println!("  ID: {}", response.data.id);
        }
        Err(e) => {
            println!("✗ Failed to create network: {}", e);
            std::process::exit(1);
        }
    }
    Ok(())
}

pub async fn handle_network_list() -> Result<(), Box<dyn std::error::Error>> {
    let base_client = create_base_client();
    let network_api = NetworkApi::new(&base_client);

    match network_api.get_all().await {
        Ok(response) => {
            let networks = response.data;
            if networks.is_empty() {
                println!("No networks found.");
            } else {
                println!("Available networks:");
                for (i, network) in networks.iter().enumerate() {
                    println!("  {}. {} (ID: {})", i + 1, network.name, network.id);
                }
            }
        }
        Err(e) => {
            println!("✗ Failed to list networks: {}", e);
            std::process::exit(1);
        }
    }
    Ok(())
}

pub async fn handle_network_join(
    args: JoinLeaveNetworkArgs,
) -> Result<(), Box<dyn std::error::Error>> {
    let network_id = if let Some(id) = args.id {
        id
    } else {
        Text::new("Network ID: ")
            .with_help_message("Enter the network ID to join")
            .prompt()
            .map_err(|e| format!("Failed to read network ID: {}", e))?
    };

    let base_client = create_base_client();
    let network_api = NetworkApi::new(&base_client);

    match network_api.join(&network_id).await {
        Ok(_) => {
            println!("✓ Successfully joined network!");
            println!("  Network ID: {}", network_id);
        }
        Err(e) => {
            println!("✗ Failed to join network: {}", e);
            std::process::exit(1);
        }
    }
    Ok(())
}

pub async fn handle_network_leave(
    args: JoinLeaveNetworkArgs,
) -> Result<(), Box<dyn std::error::Error>> {
    let base_client = create_base_client();
    let network_api = NetworkApi::new(&base_client);

    let network_id = if let Some(id) = args.id {
        id
    } else {
        let networks = network_api
            .get_all()
            .await
            .map_err(|e| format!("Failed to fetch networks: {}", e))?;

        if networks.data.is_empty() {
            println!("No networks to leave.");
            std::process::exit(1);
        }

        let choices: Vec<String> = networks
            .data
            .iter()
            .map(|n| format!("{} ({})", n.name, n.id))
            .collect();

        let selected = Select::new("Select a network to leave:", choices.clone())
            .prompt()
            .map_err(|e| format!("Failed to select network: {}", e))?;

        let idx = choices.iter().position(|c| c == &selected).unwrap();
        networks.data[idx].id.clone()
    };

    let confirm = inquire::Confirm::new(&format!(
        "Are you sure you want to leave network {}?",
        network_id
    ))
    .with_default(false)
    .prompt()
    .map_err(|e| format!("Failed to confirm: {}", e))?;

    if !confirm {
        println!("Cancelled.");
        return Ok(());
    }

    match network_api.leave(&network_id).await {
        Ok(_) => {
            println!("✓ Successfully left network!");
            println!("  Network ID: {}", network_id);
        }
        Err(e) => {
            println!("✗ Failed to leave network: {}", e);
            std::process::exit(1);
        }
    }
    Ok(())
}