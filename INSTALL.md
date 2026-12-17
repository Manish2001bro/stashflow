# How to install Stashflow (no app store needed)

This app is free and open source. It is not in an app store, so your computer or phone may show a warning the first time. That is normal for apps that are downloaded directly. Here is exactly what to click.

**Step 1.** Open the [Releases page](https://github.com/Manish2001bro/stashflow/releases/latest) and download the file for your device.

## Windows
1. Download the file ending in **`-setup.exe`**.
2. Double-click it. If Windows shows a blue "Windows protected your PC" box, click **More info** and then **Run anyway**.
3. Finish the installer. Open **Stashflow** from the Start menu.

## macOS
1. Download the **`.dmg`** file and open it.
2. Drag **Stashflow** into **Applications**.
3. The first time, **right-click** the app and choose **Open**, then **Open** again.
4. If macOS says the app is "damaged", open **Terminal** and paste this, then try again:
   `xattr -dr com.apple.quarantine "/Applications/Stashflow.app"`

## Linux
- **AppImage:** download it, right-click, **Properties**, allow "Run as program" (or `chmod +x file.AppImage`), then double-click.
- **Debian / Ubuntu:** download the `.deb` and run `sudo apt install ./file.deb`.

## Android
1. Open the Releases page **on your phone** and download the file ending in **`.apk`**.
2. Tap the downloaded file. If Android asks, allow your browser or Files app to **install unknown apps** (one-time switch).
3. If Play Protect says it does not recognise the app, tap **More details** and then **Install anyway**.

## Optional: turn on AI (free)
Some features can use AI. You bring your own free key, so nobody ever pays.
1. In the app tap **⚙ AI setup**.
2. Choose **Google Gemini** (easiest). Tap **1. Get your free key**, sign in, click **Create API key**, copy it.
3. Paste it in the app and tap **3. Save & test**. When you see "Connected", you are done.

Your key stays on your device. Remove it any time with **Remove key**.

## Updating
Download the newest file from the Releases page and install it over the old one. Your settings are kept.

## Uninstalling
Use your system's normal uninstall (Windows: Settings > Apps; macOS: drag to Trash; Android: long-press the icon).
