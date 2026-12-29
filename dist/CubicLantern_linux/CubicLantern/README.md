# CubicLantern Server Manager for Linux

[Magyar változat](README_hu.md)

This folder contains the Linux source, Linux dependencies, and Linux build tools for CubicLantern Server Manager.

## Features

- Create Vanilla, Paper, Purpur, Fabric, Forge, NeoForge, Bedrock and PumpkinMC servers.
- Download server files and the required Java runtime automatically.
- Update Paper, Purpur, Fabric, Forge, NeoForge and PumpkinMC server files without changing the configured Minecraft version.
- Create a separate server for a newer Minecraft version while preserving the original server.
- Edit server properties and manage worlds, players, backups, mods and plugins.
- Show a loading indicator while opening a server. Search and refresh the player list, see online/offline status, and toggle bans and operator status.
- Warn in red when a Fabric server is missing Fabric API. Add Fabric API manually to the mods folder; CubicLantern does not download it.
- Configure Playit and up to three Pinggy tunnels per server; both services can run at the same time.
- Configure TCP, UDP/Bedrock and HTTP Pinggy tunnels with editable local ports.
- Pinggy runs in separate terminal windows, is supervised for its 60-minute free-plan limit, restarts automatically, can send optional 10- and 5-minute warnings, and has a manual restart control that resets the timer.
- Use the Simple Voice Chat guidance for configuring a public UDP address and port.
- Choose English or Hungarian for the interface.

## Application settings

Open **Settings** from the server list to change application-wide options, separate from each server's own settings. The page controls whether closing the window minimizes the app to the system tray (when available), the interface language, application update checks, and cleanup of Java runtimes downloaded by CubicLantern. The app also checks for a release at startup. Changing the language stops running servers and restarts the app. Choosing to update opens the CubicLantern website; it does not replace the running application automatically.

## Run from source

Python 3.9 or newer is required. From this `Linux` folder, run:

```bash
./linux_build.sh
```

The script creates `Linux/.venv`, upgrades pip, and installs `Linux/requirements.txt`. Answer `n` when prompted if you only want to prepare the source environment.

## Build a Linux binary

Run `./linux_build.sh` from a terminal, including the VS Code integrated terminal. It is executable after a Git clone. The script asks whether to build, then offers a normal windowed build and a debug build with a console.

The normal build is placed in `../dist/CubicLantern_linux/CubicLantern`. The debug build is placed in `../dist/CubicLantern_linux/CubicLantern-Debug`. These separate folders never replace the Windows output in `../dist/CubicLantern`.

The Linux app checks for new CubicLantern releases on startup and can check for Paper, Purpur, Fabric, Forge, NeoForge and PumpkinMC server updates when a server is opened.

## Server updates and version transfers

Paper and Purpur updates install the newest server build for the Minecraft version already selected for that server. Fabric updates install the newest stable Fabric loader and installer for that same Minecraft version. Forge and NeoForge updates run the matching server installer for the same Minecraft version. PumpkinMC updates its server binary. These updates do not change the Minecraft version.

For a newer Minecraft version, open the server settings and choose the transfer option. CubicLantern creates a separate server named after the original with the new version in its name, downloads the Java runtime required by that version when needed, and copies the world, `server.properties`, applicable player and permission lists (including Bedrock `allowlist.json` and `permissions.json`), server icon, and CubicLantern settings. The old server is left untouched. Mods and plugins are deliberately not copied because they may not support the new version; install compatible versions in the new server yourself. The transfer is available for Vanilla, Paper, Purpur, Fabric, Forge, NeoForge, and Bedrock when that type offers a newer version.

The Linux `.tar.gz` file is built and tested on Fedora 45 KDE. If it does not work on another distribution, build a local binary with this script. If Python, pip, or virtual-environment support is missing, the script detects a supported distribution package manager, explains why administrator permission is needed, and then requests `sudo` only to install the missing system packages. On another distribution, install those packages with its package manager and run the script again.

## Manual build

See [make_executable_from_py.txt](make_executable_from_py.txt) for the equivalent PyInstaller commands.

## Tunnel selection

Playit and Pinggy are configured separately, so they can be used at the same time. Pinggy supports up to three TCP, UDP or HTTP tunnels. The default Java tunnel is TCP on port 25565; the default Bedrock tunnel is UDP on port 19132. HTTP defaults to local port 8000. The local port must match the server or web service you want to expose.

For Simple Voice Chat, use a separate UDP tunnel and enter its public host and port in the `voice_host` and `port` fields of the mod/plugin configuration, or the equivalent fields in your version. If the Pinggy address changes, update the configuration and restart the server. Playit is preferable for SVC when a stable address is important.

## Third-party services and legal notice

CubicLantern can launch [Playit](https://playit.gg/) and [Pinggy](https://pinggy.io/), but it is an independent, unofficial project and is not affiliated with, endorsed by, sponsored by, or an official partner of either service. Their names and trademarks belong to their respective owners.

The Playit agent is downloaded from the official `playit-cloud/playit-agent` release repository. Pinggy is not bundled with CubicLantern; download the appropriate client from the official [Pinggy CLI page](https://pinggy.io/cli/) and import it into the application. Use both services according to their own terms and acceptable-use policies.

## Data location

`~/.local/share/CubicLantern`, unless `XDG_DATA_HOME` is set. The earlier `MinecraftServerMaker` folder is migrated automatically.

## Release versions

The current Linux release version is `v2.0.2L`. The app reads release versions from `docs/version.txt`. When preparing a release, update the Linux version there and the matching `APP_VERSION` in `Linux/reszek/alap.py`. See the [main README](../README.md#release-versions) for the version-file format and Windows instructions.

## Releases

- [GitHub / README](https://github.com/zoardgodor/CubicLantern)
- [Releases / downloads](https://github.com/zoardgodor/CubicLantern/releases)

## Contact

- Support, questions, and help: [support@cubiclantern.xyz](mailto:support@cubiclantern.xyz)
- Feedback: [feedback@cubiclantern.xyz](mailto:feedback@cubiclantern.xyz)
- Bug reports and problems: [issues@cubiclantern.xyz](mailto:issues@cubiclantern.xyz)
- General inquiries: [contact@cubiclantern.xyz](mailto:contact@cubiclantern.xyz)
- Contact page: [cubiclantern.xyz/contact](https://cubiclantern.xyz/contact/)
