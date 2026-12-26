<div align="center">

<img src="assets/daozai-logo.png" width="112" alt="Daozai logo" />

# Daozai · English Edition

**A small island on your Windows desktop for music, tasks, meetings, mail, weather and more.**

[![Latest release](https://img.shields.io/github/v/release/RitwikRishRaj/xiaotang-daozai?color=7955b8&label=release)](https://github.com/RitwikRishRaj/xiaotang-daozai/releases/latest)
[![Windows 10 / 11](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D4)](#download)
[![License: MIT](https://img.shields.io/badge/License-MIT-3cbf91)](LICENSE)
[![Rust and egui](https://img.shields.io/badge/Rust-egui-8b6ca8)](#build-from-source)

**[Download for Windows](https://github.com/RitwikRishRaj/xiaotang-daozai/releases/latest)** · [Original project](https://github.com/Renly1994/xiaotang-daozai)

</div>

Daozai sits at the edge of your screen as a small black island. Move the mouse to it and it opens: change the song, check your next meeting, copy a verification code or add a task, then it folds away again. It is written in Rust and does not use Electron.

This is the English edition of [Daozai by Renly1994](https://github.com/Renly1994/xiaotang-daozai). The whole app and installer are in English, and services that only work in China are left out.

![Workbench with today's meetings, tasks and messages](docs/images/readme-en/workbench.webp)

## Download

Get the latest version from the **[releases page](https://github.com/RitwikRishRaj/xiaotang-daozai/releases/latest)**.

| File | Use it when |
| --- | --- |
| `Daozai-Setup-vX.Y.Z-x64.exe` | **Recommended.** A normal installer. No admin rights needed. |
| `Daozai-vX.Y.Z-windows-x64.zip` | You don't want to install. Unzip it and run `daozai.exe`. |
| `SHA256SUMS.txt` | You want to check that your download is intact. |

- **System:** Windows 10 or 11, 64-bit.
- **First run:** the app isn't code-signed, so Windows SmartScreen may warn you. Choose **More info → Run anyway**.
- **Updates:** go to **Settings → About → Check for updates**. Updates come only from this repository, and your settings are kept.

To open Settings, hover over the island and click the gear, or use the tray icon.

## What it does

### Workbench

Your calendar, tasks, messages, shelf and clipboard on one page. Turn it on in **Settings → General → Workbench**, then press **Ctrl+Shift+Space** from any app.

Type a task the way you would say it. "Send weekly report tomorrow 3pm" becomes a task with a reminder. "in 20 minutes", "next Monday 9:05" and "Jan 3" work too.

![Typing "Send weekly report tomorrow 3pm" creates a task due tomorrow at 15:00](docs/images/readme-en/quick-add.webp)

A **presentation guard** holds back private messages while you share your screen, and **Wrap up** helps you close the day and move unfinished tasks to tomorrow.

### Music and lyrics

![Music page with playback controls and lyrics](docs/images/readme-en/music.webp)

Play, pause, skip, seek and change the volume for Spotify, Apple Music, browsers and other players that show up in Windows' media controls. Synced lyrics appear next to the song, or as a single line on the closed island.

Lyrics come from [LRCLIB](https://lrclib.net). Songs in Hindi, Punjabi, Bengali, Gujarati, Odia, Tamil, Telugu, Kannada or Malayalam are shown in Latin letters ("tere ton meri na nazar"), with the timing kept. Not every song has lyrics there.

### Tasks, focus and health

| | |
| --- | --- |
| ![Tasks page](docs/images/readme-en/tasks.webp) | ![Pomodoro page](docs/images/readme-en/focus.webp) |

- **Tasks** with one-time, daily or weekly reminders.
- **Pomodoro** focus and break timer.
- **Water and stand-up reminders** with your own goals and hours.

### Weather and Time Isle

| | |
| --- | --- |
| ![Weather page with a seven-day forecast](docs/images/readme-en/weather.webp) | ![Time Isle page with a time slider](docs/images/readme-en/time-isle.webp) |

- **Weather:** current conditions, hourly and seven-day forecast from Open-Meteo. No account or key needed.
- **Time Isle:** drag the slider to see the weather and your plans for the next hours.

### And also

- **Mail:** read your inbox, copy verification codes with one click and see calendar invitations. Works with Gmail, iCloud and other IMAP accounts, using an app password. Outlook and Hotmail are not supported yet.
- **Calendar:** iCloud, CalDAV, Exchange ActiveSync and `.ics` files, with join buttons for Google Meet, Zoom, Teams and Webex.
- **Shelf:** drop files on the island and drag them out later. You can also zip them, shrink or join images, and pull tasks out of screenshots.
- **Clipboard history:** the last 30 texts you copied. Anything a password manager marks as private is skipped.
- **AI usage:** see what is left on Codex, Claude, Gemini, Kimi, GLM, DeepSeek, Kiro, MiniMax, OpenCode Go, WorkBuddy, Antigravity and API relays.
- **AI assistants (MCP):** let an assistant add tasks, read your calendar or run the focus timer. Off until you allow it.
- **System performance:** CPU, GPU, memory, disk and network. GPU temperature works by itself; CPU temperature needs [Core Temp](https://www.alcpu.com/CoreTemp/) running.
- **Wireless devices:** battery level of Bluetooth devices and many 2.4 GHz receivers.
- **Notifications:** show Windows notifications from the apps you choose.

### Make it yours

- **Ten skins:** Classic, Cream, Frosted Light, Frosted Dark, Floating Cloud, Star Rain, Deep Sea, Glass Lens, Snowfall and Rainfall.
- **Notch or pill shape**, sized from 80% to 300%.
- **Place it** at the top, bottom, left, right or inside the taskbar, on any monitor.
- **Choose your pages:** hide the ones you don't use and drag the rest into order.
- **Plugins** add more pages and looks. They come from the original project's community market. Names and descriptions are in English here, but a plugin itself may still show Chinese.

## What's different from the original

| | Original | English edition |
| --- | --- | --- |
| Language | Chinese and English | English only |
| Typed dates in Workbench | Chinese | English |
| Lyrics | NetEase, QQ Music, LRCLIB | LRCLIB, with Indian scripts in Latin letters |
| WeChat, WeCom, Feishu, DingTalk and QQ alerts | Yes | Hidden |
| Feishu, DingTalk and WeCom calendars | Yes | Hidden |
| QQ, 163, 126 and Exmail mail | Yes | Hidden |
| QWeather, Doubao usage, lunar dates | Yes | Hidden |
| Built-in CPU sensor reader | Included | Left out to keep the download small |
| Updates | Original repository | This repository |

## Privacy

- There is no Daozai account and no Daozai server for your mail or calendar.
- Settings, tasks, local events, clipboard history and shelf file paths stay on your PC in `%APPDATA%\Daozai`. Don't share that folder; it can contain email addresses and account names.
- Mail and calendar passwords and API keys are kept in Windows Credential Manager.
- The app goes online only for the features you use:

| Feature | Contacts |
| --- | --- |
| Mail, calendar, AI usage | The service you connect |
| Weather | Open-Meteo. Automatic location uses `ipwho.is`, or FreeIPAPI as a backup |
| Lyrics | LRCLIB, with the song title, artist and length |
| Missing album covers | NetEase Cloud Music, with the song title and artist |
| Updates | GitHub |
| Plugin market | Gitee, plus a counter for downloads and likes that uses a random install ID |
| Translating a new plugin | MyMemory, with that plugin's public name and description, only when you click **Translate** |
| Wireless battery add-on (optional) | Gitee |

## Build from source

You need Rust (stable, MSVC), the Visual Studio C++ build tools and the Windows SDK.

```powershell
git clone https://github.com/RitwikRishRaj/xiaotang-daozai.git
cd xiaotang-daozai
cargo build --locked --release --features sdk-js,sdk-material --bin daozai
.\target\release\daozai.exe
```

Run the tests, then build the installer (needs [NSIS 3](https://nsis.sourceforge.io)):

```powershell
cargo test --locked --features sdk-js,sdk-material --lib -- --test-threads=1
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\package.ps1
```

The `english` branch holds this edition; `main` follows the original project. The other documents in this repository, such as the changelog and the files in `docs/`, come from the original project and are in Chinese.

## Credits and license

Daozai was created by [Renly1994](https://github.com/Renly1994). If you like the app, please [visit and star the original project](https://github.com/Renly1994/xiaotang-daozai).

The code is under the [MIT License](LICENSE). Libraries, icons and brand marks keep their own licenses; see [THIRD_PARTY_NOTICES.txt](THIRD_PARTY_NOTICES.txt). Daozai is not affiliated with the services it connects to.
