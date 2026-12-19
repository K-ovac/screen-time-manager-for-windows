# Screen Time Manager

**English** | [Русский](docs/README_RU.md) | [Deutsch](docs/README_DE.md)

A simple Windows app to manage your child's computer time. Set daily limits, and when time's up, the screen is blocked until you enter the passcode.

No complicated setup. No special accounts needed. Just run it and configure your limits.

Confirmed to be effectively blocking Fortnite, Roblox and Minecraft.

---

## What It Does

- **Daily Time Limits** - Set different limits for each day (e.g., 2 hours on school days, 4 hours on weekends)
- **Timer Display** - A discreet timer sits in the bottom-right corner, just above where Windows draws its "Activate Windows" watermark. It looks like plain text; move the mouse over it and it gets a solid background
- **Warnings** - Alerts your child before time runs out ("10 minutes left!")
- **Screen Block** - When time's up, the screen is blocked until you enter the passcode
- **Extra Time** - Grant +15, +30, or +60 minutes when needed
- **Pause Feature** - Kids can pause the timer for breaks (with built-in limits to prevent abuse)
- **Shut Down Option** - Shut down the computer directly from the lock screen
- **Works on All Monitors** - Blocks all connected screens
- **One Account Only** - Can be tied to the child's Windows account, so it never limits the parent (see below)
- **Learning and Personal Time Modes** - The app starts in Learning mode, where personal time is frozen and learning time is tracked against an optional daily cap. The child can switch modes without a passcode, and you get a Telegram notification when they switch to Personal Time
- **Offline Codes** - One-time 6-digit codes from an authenticator app unlock the PC without internet or Telegram

---

## Learning and Personal Time Modes

Screen Time Manager has two modes. It always starts in **Learning** mode, and the child can switch between them without a passcode.

- **Learning** - The personal daily limit does not count down; the remaining personal time is frozen. Instead, the app tracks "Learning today" and compares it with an optional daily learning limit (set it in Settings; the default is 180 minutes, and `0` means no cap). When the learning limit is reached, the same lock screen appears as when personal time runs out.
- **Personal Time** - The regular daily limit counts down as usual.

**How to switch:**
- On startup a small banner appears in the bottom-right corner with a **Personal Time** button; click it to switch. The banner hides itself after about 10 seconds.
- In the tray menu, choose **Mode: Learning** or **Mode: Personal Time** (a checkmark shows the active mode).
- From Telegram, send `/mode` to see the current mode, or `/mode learning` / `/mode personal` to switch. The inline menu also has **📚 Learning** and **🎮 Personal** buttons.

In Personal Time, `/extend` and `/reduce` change the remaining personal time; in Learning mode they increase or decrease today's learning limit instead. The parent receives a Telegram notification whenever the child switches to Personal Time (enabled by default in Settings). Time spent in each mode is shown in Today's Stats and in the `/today` and `/history` Telegram commands.

Lesson mode (`/whitelist 90`, max 240 minutes) is separate: it freezes both counters while active, and `/whitelist off` ends it early. Pausing and idle pausing also work in both modes and freeze both counters.

---

## Getting Started

1. **Run the app** - Double-click to start. A small timer appears in the top-right corner.

2. **Find the tray icon** - Look for the clock icon in the system tray (bottom-right of your screen, near the clock).

   ![System tray icon](docs/images/tray.png)

3. **Open the menu** - Right-click the tray icon to see all options.

   ![Tray menu](docs/images/menu.png)

4. **Open Settings** - Click "Settings..." and enter the passcode (default is `0000`).

   ![Passcode entry](docs/images/passcode-entry.png)

5. **Configure your limits** - Set daily time limits, warning messages, and optionally set up Telegram remote control.

   ![Settings dialog](docs/images/settings.png)

6. **Change the passcode** - Use the "Change Passcode" section to set something your child won't guess!

---

## When Time Runs Out

A "Time's Up!" screen appears that blocks the entire computer.

![Lock screen](docs/images/lock-screen.png)

- **Extend buttons** (+15, +30, +60 min) - Enter passcode to grant more time
- **Unlock button** - Enter passcode to remove the block completely
- **Shut Down button** - Shut down the computer (with confirmation)

---

## The Pause Feature

Your child can pause the timer for meals, homework, or breaks without needing your passcode.

**Built-in limits prevent abuse:**
- 45 minutes total pause time per day
- Each pause auto-resumes after 20 minutes
- Must wait 15 minutes between pauses

You can view pause usage in "Today's Stats..." from the tray menu.

---

## Viewing Stats

Right-click the tray icon and select "Today's Stats..." to see:
- Time used today
- Time remaining
- Pause usage
- Option to reset the timer

---

## Remote Control via Telegram (Optional)

You can monitor and control screen time from your phone using Telegram. This is useful when you're not near the computer.

**What you can do from Telegram:**
- `/status` - Check remaining time and pause status
- `/time` - Quick time check
- `/extend 30` - Add extra time (e.g., 30 minutes)
- `/pause` - Pause the timer
- `/resume` - Resume the timer
- `/history` - See today's pause activity
- `/today` - Limit for today, time used and time left
- `/whitelist 90` - Lesson mode: lift the limit for 90 minutes (max 240), the timer stands still. `/whitelist off` ends it early
- `/block` - Lock the screen right now (same as `/lock`)
- `/menu` - Show buttons for the most common actions. The same buttons appear under `/status`, `/time` and `/today`

**Setup (one-time):**

1. Open Telegram and search for **@BotFather**
2. Send `/newbot` and follow the steps to create your bot
3. Copy the **bot token** you receive
4. Start a chat with your new bot and send `/start`
5. Note your **chat ID** shown in the reply
6. In Screen Time Manager settings, scroll to "Telegram Bot" section
7. Paste your bot token and chat ID, then enable the bot

Once configured, only you can control the bot - it ignores messages from anyone else.

---

## Offline Codes (no internet, no Telegram)

If the PC is offline or Telegram is unreachable, you can still extend time without telling your child the passcode:

1. Open **Settings...** and click **Offline codes...** next to the lock screen timeout. A secret key is shown.
2. Add the key to an authenticator app on your phone (Google Authenticator, Aegis, 2FAS, ...) as a **time-based** key: 6 digits, 30 seconds, SHA-1.
3. When the PC is locked, read the current 6-digit code to your child. They type it into the passcode field instead of the passcode and press an extend button.

The lock screen accepts the current code instead of the passcode for both extending time and unlocking, and it works entirely offline—no internet or Telegram is needed. Each code works only once. Keep the phone's clock correct (automatic time). **Create a new key** from the same dialog if you suspect it leaked.

---

## Only for the Child's Windows Account

If the PC has separate accounts for you and your child, the app should only run for the child's. Tell it which one:

- **With the installer:** run `install.ps1 -ChildUser kid` (or enter the name when asked). The scheduled task is then created for that account only.
- **Manually:** put the account name in `%ProgramData%\ScreenTimeManager\allowed_user.txt`, or start the app with `screen-time-manager.exe --user kid`.

In any other account the app exits immediately, silently. The name is the Windows user name (what `whoami` shows after the backslash), not the display name or e-mail. If nothing is configured the app behaves as before and runs for everyone.

---

## Tips

- **Change the default passcode** - The default `0000` is easy to guess!
- **Set reasonable limits** - Too strict and kids get frustrated; too loose and they won't learn limits
- **Check stats occasionally** - See if pause mode is being used appropriately
- **The timer survives restarts** - Restarting the computer won't reset the timer

---

## Windows Installer (Inno Setup)

For non-technical users, the release also includes `ScreenTimeManager-Setup-<version>.exe`.

1. Run the installer **as administrator**.
2. On the account page, select the child's **local Windows account** from the drop-down list (Administrator, Guest, DefaultAccount and WDAGUtilityAccount are excluded).
3. The installer copies the app to `C:\Program Files\ScreenTimeManager`, writes `%ProgramData%\ScreenTimeManager\allowed_user.txt` as UTF-8 without BOM, and creates the `ScreenTimeManager` scheduled task for that account with the same parameters as `install.ps1`.
4. The app is **not** started during installation. Log in to the selected account; the program will launch automatically. The installer shows a reminder with the chosen account name at the end.
5. The app is registered in **Settings → Apps → Installed apps** ("Programs and Features") and can be removed there. The uninstaller removes the scheduled task, deletes the application files and `%ProgramData%\ScreenTimeManager`, and asks whether to also remove the settings and history for all users.

The installer is available in English, German and Russian. It does **not** ask for access codes, bot tokens or other sensitive information; configure those inside the app after installation.

> **SmartScreen / Defender note:** the installer and the app are unsigned, so Windows SmartScreen or your antivirus may warn about an "unknown publisher". This is expected for unsigned software — see the section below for details and for building it yourself.

`install.ps1` / `uninstall.ps1` remain available for manual installation and updates.

---

## Making It Start Automatically

To have Screen Time Manager start when Windows boots:

1. Press `Win + R` on your keyboard
2. Type `shell:startup` and press Enter
3. Copy the Screen Time Manager app into this folder (or create a shortcut to it)

Now it will start automatically every time the computer turns on.

---

## Antivirus & Windows SmartScreen Warnings

When you download or first run the app, Windows SmartScreen or your antivirus may warn that it's from an "unknown publisher" or flag it as suspicious. **This is a false positive.**

Here's why it happens: this app does things that look identical to malware when a scanner only looks at *behavior* and not *intent*. It locks the screen, blocks keyboard and mouse input, can shut the computer down, and accepts remote commands over Telegram. That's exactly what a parental-control tool needs to do, and also exactly what a scanner's generic "this looks like a trojan" heuristic is tuned to catch. The app is also unsigned (a code-signing certificate costs money), which removes the one signal that would tell the scanner who built it.

It contains no malware. Nothing is hidden, nothing phones home except the Telegram bot *you* configure with *your own* token.

**If you don't want to take that on trust, don't. Build it yourself from source — then the exe you run is the code you can read.**

### Build It Yourself

1. Install [Rust](https://rustup.rs/) (the installer adds `cargo` to your PATH).
2. Clone or download this repository.
3. From the project folder, run:

   ```
   cargo build --release
   ```

4. The compiled app is at `target\release\screen-time-manager.exe`. Run it directly, or copy it next to the install scripts.

The release binary on GitHub is built this exact way, from this exact source, on a clean GitHub Actions runner. Building locally just lets you verify that for yourself.

---

## Requirements

- Windows 10 or Windows 11
- That's it!
