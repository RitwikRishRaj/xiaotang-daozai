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

This is the English edition of [Daozai by Renly1994](https://github.com/Renly1994/xiaotang-daozai), made and maintained by [RitwikRishRaj](https://github.com/RitwikRishRaj). The whole app and installer are in English, and services that only work in China are left out. See [what this edition adds](#what-this-edition-adds).

![Opening the island on a song with lyrics, then turning through its pages with the right arrow key](docs/images/readme-en/tour.gif)

<sub>Drawn by the app itself with sample data. Demo song: "For A Reason" by Karan Aujla, with lyrics from LRCLIB. The cover is a placeholder.</sub>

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

## Moving around

Move the mouse to the island and it opens. Then turn its pages any way you like:

- **Touchpad:** swipe left or right with two fingers. One swipe turns one page.
- **Keyboard:** press **←** or **→** while the mouse is on the open island.
- **Mouse wheel:** scroll. On a page with a long list, the wheel scrolls the list first; at the end, pause for a moment and scroll once more.
- **Mouse:** click the arrows at the sides or the dots at the bottom.
- **Hover:** turn on **Settings → General → Switch pages on hover**, then rest the mouse on a dot, a page shortcut or a pinned item for a moment.

## Themes

Ten skins, all in **Settings → Appearance**. These five move:

| Star Rain | Glass Lens |
| :---: | :---: |
| ![Star Rain: glowing motes fall through a dark island](docs/images/readme-en/star-rain.gif) | ![Glass Lens: the island bends the window behind it like glass](docs/images/readme-en/glass-lens.gif) |
| **Deep Sea** | **Snowfall** |
| ![Deep Sea: bubbles rise through a violet glow](docs/images/readme-en/deep-sea.gif) | ![Snowfall: snow drifts down and settles on the lower edge](docs/images/readme-en/snowfall.gif) |

<div align="center">

**Rainfall**

<img src="docs/images/readme-en/rainfall.gif" width="50%" alt="Rainfall: rain falls onto a water line at the lower edge" />

</div>

Glass Lens and Snowfall show the real desktop through the island. Daozai hides from screenshots and recordings while they are on. Settings stays open while you try themes; the first time you pick one of these two, the full glass effect may start only when you close Settings.

The other five stay still: **Classic**, **Cream**, **Frosted Light**, **Frosted Dark** and **Floating Cloud**, which takes its colours from the album cover.

![Classic, Cream, Frosted Light, Frosted Dark and Floating Cloud](docs/images/readme-en/skins.webp)

You can also pick a **notch or pill shape**, size it from **80% to 300%**, and **place it** at the top, bottom, left, right or inside the taskbar, on any monitor.

## What it does

### Workbench

Your calendar, tasks, messages, shelf and clipboard on one page. Turn it on in **Settings → General → Workbench**, then press **Ctrl+Shift+Space** from any app.

![Workbench with today's meetings, tasks and messages](docs/images/readme-en/workbench.webp)

Type a task the way you would say it. "Send weekly report tomorrow 3pm" becomes a task with a reminder. "in 20 minutes", "next Monday 9:05" and "Jan 3" work too.

![Typing "Send weekly report tomorrow 3pm" creates a task due tomorrow at 15:00](docs/images/readme-en/quick-add.webp)

A **presentation guard** holds back private messages while you share your screen, and **Wrap up** helps you close the day and move unfinished tasks to tomorrow.

### Music and lyrics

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

### Mail and calendar

| | |
| --- | --- |
| ![Mail page with a sign-in code ready to copy](docs/images/readme-en/mail.webp) | ![Calendar page with a button to join the current meeting](docs/images/readme-en/calendar.webp) |

- **Mail:** read your inbox, copy verification codes with one click and see calendar invitations. Works with Gmail, iCloud and other IMAP accounts, using an app password. Outlook and Hotmail are not supported yet.
- **Calendar:** iCloud, CalDAV, Exchange ActiveSync and `.ics` files, with join buttons for Google Meet, Zoom, Teams and Webex.

### Shelf and clipboard

| | |
| --- | --- |
| ![Shelf page holding four files](docs/images/readme-en/shelf.webp) | ![Clipboard page with recent texts](docs/images/readme-en/clipboard.webp) |

- **Shelf:** drop files on the island and drag them out later. You can also zip them, shrink or join images, and pull tasks out of screenshots.
- **Clipboard history:** the last 30 texts you copied. Anything a password manager marks as private is skipped.

### Your PC and your devices

| | |
| --- | --- |
| ![Performance page with processor, graphics, memory, disk and network](docs/images/readme-en/performance.webp) | ![Battery levels of three wireless devices](docs/images/readme-en/batteries.webp) |

- **System performance:** CPU, GPU, memory, disk and network. GPU temperature works by itself; CPU temperature needs [Core Temp](https://www.alcpu.com/CoreTemp/) running. **Settings → Performance** lists what each reading needs.
- **Wireless devices:** battery level of Bluetooth devices and many 2.4 GHz receivers.

### AI usage and assistants

<img src="docs/images/readme-en/ai-usage.webp" width="50%" alt="AI Usage page with the five-hour and weekly allowance left" />

- **AI usage:** see what is left on Codex, Claude, Gemini, Kimi, GLM, DeepSeek, Kiro, MiniMax, OpenCode Go, WorkBuddy, Antigravity and API relays.
- **AI assistants (MCP):** let an assistant add tasks, read your calendar or run the focus timer. Off until you allow it.

### Plugins and the rest

- **Plugin market:** more than 90 community plugins that add pages, pets and looks. They come from the original project's market. Names and descriptions are in English here, but a plugin itself may still show Chinese.
- **Notifications:** show Windows notifications from the apps you choose.
- **A mascot** that sings along with your music, dozes off when you are away and takes out a fan when your PC runs hot.
- **Choose your pages:** hide the ones you don't use and drag the rest into order.

## What this edition adds

Daozai itself is Renly1994's work. This is what [RitwikRishRaj](https://github.com/RitwikRishRaj) added or changed for this edition:

**English everywhere**
- The app, tray menu, installer and this page, plus the plugin guide and 418 time zones.
- Names and descriptions of the market plugins, with a **Translate** button for ones that are too new to be included.
- Typed dates in Workbench, such as "tomorrow 3pm" or "next Monday 9:05".
- A 12-hour clock setting that every page follows.

**Lyrics for Indian songs**
- Lyrics in Hindi, Punjabi, Bengali, Gujarati, Odia, Tamil, Telugu, Kannada and Malayalam scripts are turned into Latin letters on your PC, so you can sing along.
- Long lines wrap between words instead of in the middle of one.

**Easier to move around**
- Two-finger swipes, arrow keys and the mouse wheel turn pages. One swipe turns exactly one page; before, one swipe could skip several.
- Settings stays open while you change themes. Before, it closed because the app had to restart.

**Clearer and lighter**
- A card in Settings that says what each temperature and power reading needs.
- Services that only work in China are hidden, and the 40 MB CPU sensor tool is left out of the download.
- Updates come from this repository.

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
