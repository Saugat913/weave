use inquire::{Password, Text};
use weave_core::api::{AuthApi, models::auth::{LoginRequest, RegisterRequest}};

use crate::{auth_token, cli::{self, LoginArgs, create_base_client}};


pub async fn handle_login(args: LoginArgs) -> Result<(), Box<dyn std::error::Error>> {
    let email = match args.email {
        Some(e) => e,
        None => Text::new("Email: ")
            .with_help_message("Enter your email address")
            .prompt()
            .map_err(|e| format!("Failed to read email: {}", e))?,
    };

    let password = match args.password {
        Some(p) => p,
        None => Password::new("Password: ")
            .with_help_message("Enter your password")
            .prompt()
            .map_err(|e| format!("Failed to read password: {}", e))?,
    };

    let base_client = create_base_client();
    let auth_api = AuthApi::new(&base_client);

    let request = LoginRequest {
        email: email.clone(),
        password,
    };

    match auth_api.login(request).await {
        Ok(response) => {
            let token = auth_token::AuthToken {
                access_token: response.data.access_token.clone(),
                refresh_token: response.data.refresh_token.clone(),
                token_type: response.data.token_type.clone(),
            };
            token.save()?;
            println!("✓ Login successful!");
            println!("  Welcome, {}!", email);
        }
        Err(e) => {
            println!("✗ Login failed: {}", e);
            std::process::exit(1);
        }
    }
    Ok(())
}

pub async fn handle_register(args: cli::RegisterArgs) -> Result<(), Box<dyn std::error::Error>> {
    let username = match args.username {
        Some(u) => u,
        None => Text::new("Username: ")
            .with_help_message("Enter a username")
            .prompt()
            .map_err(|e| format!("Failed to read username: {}", e))?,
    };

    let email = match args.email {
        Some(e) => e,
        None => Text::new("Email: ")
            .with_help_message("Enter your email address")
            .prompt()
            .map_err(|e| format!("Failed to read email: {}", e))?,
    };

    let password = match args.password {
        Some(p) => p,
        None => Password::new("Password: ")
            .with_help_message("Enter a password")
            .prompt()
            .map_err(|e| format!("Failed to read password: {}", e))?,
    };

    let base_client = create_base_client();
    let auth_api = AuthApi::new(&base_client);

    let request = RegisterRequest {
        username: username.clone(),
        email: email.clone(),
        password,
    };

    match auth_api.register(request).await {
        Ok(response) => {
            println!("✓ Registration successful!");
            println!("  Welcome, {}!", response.data.username);
            println!("  Email: {}", response.data.email);
        }
        Err(e) => {
            println!("✗ Registration failed: {}", e);
            std::process::exit(1);
        }
    }
    Ok(())
}

pub fn handle_logout() -> Result<(), Box<dyn std::error::Error>> {
    auth_token::AuthToken::clear()?;
    println!("✓ Logged out successfully!");
    Ok(())
}
