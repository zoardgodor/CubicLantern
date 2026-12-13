# CubicLantern Server Manager for Linux

[Magyar változat](README_hu.md)

This folder contains the Linux source, Linux dependencies, and Linux build tools for CubicLantern Server Manager.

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

Paper and Purpur updates install the newest server build for the Minecraft version already selected for that server. Fabric updates install the newest stable Fabric loader and installer for that same Minecraft version. Forge and NeoForge updates run the matching server installer for the same Minecraft version. These updates do not change the Minecraft version.

For a newer Minecraft version, open the server settings and choose the transfer option. CubicLantern creates a separate server named after the original with the new version in its name, downloads the Java runtime required by that version when needed, and copies the world, `server.properties`, player/permission lists, server icon, and CubicLantern settings. The old server is left untouched. Mods and plugins are deliberately not copied because they may not support the new version; install compatible versions in the new server yourself. The transfer is available for Java and Bedrock server types when that type offers a newer version.

The builder was created and tested on Linux Mint. If the supplied Linux release does not work on another distribution, build a local binary with this script. If Python, pip, or virtual-environment support is missing, the script detects a supported distribution package manager, explains why administrator permission is needed, and then requests `sudo` only to install the missing system packages. On another distribution, install those packages with its package manager and run the script again.

## Manual build

See [make_executable_from_py.txt](make_executable_from_py.txt) for the equivalent PyInstaller commands.

## Data location

`~/.local/share/CubicLantern`, unless `XDG_DATA_HOME` is set. The earlier `MinecraftServerMaker` folder is migrated automatically.
