// This line avoid windows to open an empty terminal windows
#![windows_subsystem = "windows"]

use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::time::sleep;

#[derive(Deserialize)]
struct TwitchAuthResponse {
    access_token: String,
}

#[derive(Deserialize)]
struct TwitchStreamsResponse {
    data: Vec<Stream>,
}

#[derive(Deserialize)]
struct Stream {
    title: String,
    game_name: String,
}

#[derive(Serialize)]
struct DiscordMessage {
    content: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv::dotenv().ok();
    let twitch_client_id = &dotenv::var("CLIENT_ID")?;
    let twitch_client_secret = &dotenv::var("CLIENT_SECRET")?;
    let twitch_username = &dotenv::var("PSEUDO")?;
    let discord_webhook_url = &dotenv::var("DISCORD_WEBHOOK")?;
    let check_interval_seconds = 60;

    let client = Client::new();
    let mut was_live = false;
    let mut access_token = String::new();

    println!("Starting Twitch Service -> Discord Notifier...");

    loop {
        if access_token.is_empty() {
            let auth_url = format!(
                "https://id.twitch.tv/oauth2/token?client_id={}&client_secret={}&grant_type=client_credentials",
                twitch_client_id, twitch_client_secret
            );

            let auth_res = client.post(&auth_url).send().await?;
            if auth_res.status().is_success() {
                let auth_data: TwitchAuthResponse = auth_res.json().await?;
                access_token = auth_data.access_token;
            } else {
                eprintln!("❌ Error to authenticate, check your oauth key.");
                sleep(Duration::from_secs(10)).await;
                continue;
            }
        }

        let stream_url = format!(
            "https://api.twitch.tv/helix/streams?user_login={}",
            twitch_username
        );
        let stream_res = client
            .get(&stream_url)
            .header("Client-Id", twitch_client_id)
            .header("Authorization", format!("Bearer {}", access_token))
            .send()
            .await?;

        if stream_res.status() == reqwest::StatusCode::UNAUTHORIZED {
            access_token.clear();
            continue;
        }

        if stream_res.status().is_success() {
            let stream_data: TwitchStreamsResponse = stream_res.json().await?;
            let is_live = !stream_data.data.is_empty();

            if is_live && !was_live {
                let stream_info = &stream_data.data[0];
                let message = format!(
                    "Salut @everyone !\n Je suis en live en train de jouer à **{}** !\n{}\nRejoignez le stream ici : https://twitch.tv/{}",
                    stream_info.game_name, stream_info.title, twitch_username
                );

                let discord_payload = DiscordMessage { content: message };
                let discord_res = client
                    .post(discord_webhook_url)
                    .json(&discord_payload)
                    .send()
                    .await?;

                if discord_res.status().is_success() {
                    println!("Discord Notification send with success !");
                } else {
                    eprintln!("Error while attempting to send the notification.");
                }

                was_live = true;
            } else if !is_live && was_live {
                println!("The stream is over.");
                was_live = false;
            }
        }

        sleep(Duration::from_secs(check_interval_seconds)).await;
    }
}
