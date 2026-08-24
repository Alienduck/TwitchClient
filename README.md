# TwitchClient -> Discord Notifier

![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Discord](https://img.shields.io/badge/Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white)
![Twitch](https://img.shields.io/badge/Twitch-9146FF?style=for-the-badge&logo=twitch&logoColor=white)

A lightweight and fast service written in Rust that automatically sends a Discord webhook notification as soon as you go live on Twitch. It runs silently in the background with minimal resource footprint.

---

## How to configure

### 1. Environment variables
First, you need to set up your configuration file.
1. Create a `.env` file in the root directory.
2. Copy the content from `.env.example` into your new `.env` file.
3. Fill in the missing values using the steps below.

### 2. Get Twitch API Credentials
To interact with the Twitch API, you need a Developer App.
1. Go to the [Twitch Developer Console](https://dev.twitch.tv/console/apps) and click **Register Your Application**.
2. **Name:** Must be globally unique (Tip: include your username, e.g., `DiscordNotif_YourUsername`).
3. **OAuth Redirect URLs:** Enter `http://localhost`.
4. **Category:** Choose `Application Integration`.
5. **Client Type:** Select **Confidential**.
6. Click **Create**, then go to **Manage** to retrieve your `CLIENT_ID` and generate a new `CLIENT_SECRET`.

### 3. Get Discord Webhook URL
1. Go to your Discord server and open the settings of the specific channel where you want the notification to appear.
2. Navigate to **Integrations** > **Webhooks** > **New Webhook**.
3. Copy the Webhook URL and paste it into your `.env` file.

> [!TIP]
> Once your `.env` is fully configured, you can manually start the application. Whenever you start your stream, a notification will be automatically sent to your Discord channel!

---

## How to automatically start the app in the background?

> [!WARNING]
> If you want this script to be truly useful, it should start automatically and silently when you boot your PC. Follow these instructions carefully.

First, you need the compiled executable. You can either compile the code yourself (`cargo build --release`) or check the **Releases** tab of this repository to download it directly.

### Windows Setup

To make the app run silently on startup without leaving a console window open, we use the Windows Task Scheduler.

1. **Move your files:** Place the `.exe` and the `.env` file together in a permanent folder (e.g., `C:\TwitchNotifier\`).
2. Press the Windows key, search for **Task Scheduler** and open it.
3. Click on **Create Task...** (Do *not* select "Create Basic Task").
4. **General tab:** 
   - Name your task (e.g., "Twitch Notifier").
   - Check the **Hidden** box at the bottom.
5. **Triggers tab:** 
   - Click **New...**
   - Begin the task: Select **At log on**, then click OK.
6. **Actions tab:** 
   - Click **New...**
   - Action: **Start a program**.
   - **Program/script:** Browse and select your `.exe`.
   - **Start in (optional):** You MUST enter the path to the folder containing your `.exe` and `.env` (e.g., `C:\TwitchNotifier\`). If you skip this, the app won't find the `.env` file and will crash.
7. **Conditions tab:** Uncheck "Start the task only if the computer is on AC power" (especially if you stream from a laptop).
8. Click **OK** to save.

The app will now run silently in the background every time you start Windows!

### Linux Setup

You dont need a documentation you already know how to do if you are on Linux lol.
