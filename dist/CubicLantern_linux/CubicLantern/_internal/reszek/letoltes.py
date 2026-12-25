from typing import Any, TYPE_CHECKING

if TYPE_CHECKING:
    import base64
    import json
    import os
    import re
    import shlex
    import shutil
    import subprocess
    import sys
    import tarfile
    import time
    import urllib.request
    import uuid
    from pathlib import Path

    javamappa: Path
    playitmappa: Path
    pinggymappa: Path
    allapot: dict[str, Any]
    ugynok: str
    architektura: Any
    platformnev: Any
    fajlletoltes: Any
    fajlkivonat: Any
    jsonlekeres: Any
    eszkozvalasztas: Any
    mappakeszites: Any
    lan_ipv4_cim: Any
    t: Any


def javautvonal(foverzio):
    mappa = javamappa / str(foverzio)
    nev = "java"
    if mappa.exists():
        for ut in mappa.rglob(nev):
            if ut.parent.name == "bin" and ut.is_file():
                return ut
    return None


def javaletoltes(foverzio, haladas=None):
    letezo = javautvonal(foverzio)
    if letezo:
        return letezo
    arch = "aarch64" if architektura() == "arm64" else "x64"
    kiadasok = jsonlekeres(
        "https://api.adoptium.net/v3/assets/latest/%d/hotspot?architecture=%s&image_type=jre&os=%s&vendor=eclipse"
        % (foverzio, arch, platformnev())
    )
    if not kiadasok:
        raise RuntimeError("No matching Eclipse Temurin Java runtime was found.")
    csomag = kiadasok[0].get("binary", {}).get("package", {})
    url = csomag.get("link")
    sha256 = str(csomag.get("checksum") or "").lower()
    if not url or not re.fullmatch(r"[0-9a-f]{64}", sha256):
        raise RuntimeError("Eclipse Temurin Java package metadata has no valid SHA-256 checksum.")
    ideiglenes = javamappa / ("letoltes_%d.pkg" % foverzio)
    fajlletoltes(url, ideiglenes, haladas)
    if fajlkivonat(ideiglenes, "sha256") != sha256:
        ideiglenes.unlink(missing_ok=True)
        raise RuntimeError("Java package SHA-256 checksum mismatch.")
    cel = javamappa / str(foverzio)
    if cel.exists():
        shutil.rmtree(cel)
    cel.mkdir(parents=True)
    try:
        with tarfile.open(ideiglenes) as archivum:
            if hasattr(tarfile, "data_filter"):
                archivum.extractall(cel, filter="data")
            else:
                archivum.extractall(cel)
    finally:
        ideiglenes.unlink(missing_ok=True)
    ut = javautvonal(foverzio)
    if not ut:
        raise RuntimeError("Java")
    ut.chmod(0o755)
    return ut


def javamappatorles():
    if javamappa.is_symlink():
        raise RuntimeError("The managed Java directory must not be a symbolic link.")
    if javamappa.exists():
        shutil.rmtree(javamappa)
    javamappa.mkdir(parents=True, exist_ok=True)


def playitletoltes(haladas=None):
    nev = "playit"
    cel = playitmappa / nev
    if cel.exists():
        return cel
    url = None
    try:
        kiadas = jsonlekeres("https://api.github.com/repos/playit-cloud/playit-agent/releases/latest")
        eszkoznev = {
            "x86_64": "playit-linux-amd64",
            "arm64": "playit-linux-aarch64",
        }.get(architektura())
        eszkoz = next(
            (elem for elem in kiadas["assets"] if elem["name"] == eszkoznev),
            None,
        ) if eszkoznev else eszkozvalasztas(kiadas["assets"])
        if eszkoz:
            url = eszkoz["browser_download_url"]
    except Exception:
        url = None
    if not url:
        url = "https://github.com/playit-cloud/playit-agent/releases/latest/download/playit-linux-amd64"
    fajlletoltes(url, cel, haladas)
    cel.chmod(0o755)
    return cel


def kulonterminal(program, argumentumok, munkamappa, cim):
    munkamappa = str(munkamappa)
    parancs = [str(program)] + [str(x) for x in argumentumok]
    terminal = shutil.which("gnome-terminal") or shutil.which("konsole") or shutil.which("xterm") or shutil.which("x-terminal-emulator")
    if terminal and Path(terminal).name == "gnome-terminal":
        parancs = [terminal, "--title", cim, "--"] + parancs
    elif terminal and Path(terminal).name == "konsole":
        parancs = [terminal, "--workdir", munkamappa, "-e"] + parancs
    elif terminal:
        parancs = [terminal, "-T", cim, "-e"] + parancs
    else:
        return subprocess.Popen(parancs, cwd=munkamappa, env=tisztakornyezet())
    return subprocess.Popen(parancs, cwd=munkamappa, env=tisztakornyezet())


def tisztakornyezet():
    # A PyInstaller a sajat konyvtarait teszi a kornyezetbe; a rendszerprogramok
    # (terminal, ssh) ezektol elromolhatnak.
    kornyezet = dict(os.environ)
    if not getattr(sys, "frozen", False):
        return kornyezet
    eredeti = kornyezet.pop("LD_LIBRARY_PATH_ORIG", None)
    if eredeti is None:
        kornyezet.pop("LD_LIBRARY_PATH", None)
    else:
        kornyezet["LD_LIBRARY_PATH"] = eredeti
    csomag = getattr(sys, "_MEIPASS", None)
    for kulcs in ("QT_PLUGIN_PATH", "QML_IMPORT_PATH", "QML2_IMPORT_PATH"):
        if csomag and kornyezet.get(kulcs, "").startswith(csomag):
            kornyezet.pop(kulcs)
    kornyezet["PYINSTALLER_RESET_ENVIRONMENT"] = "1"
    return kornyezet


def pinggyprogram():
    nev = "pinggy"
    jeloltek = [pinggymappa / nev, Path.cwd() / nev, Path(__file__).resolve().parent / nev]
    if getattr(sys, "frozen", False):
        jeloltek.insert(0, Path(sys.executable).resolve().parent / nev)
    for jelolt in jeloltek:
        if jelolt.is_file():
            return str(jelolt)
    return shutil.which(nev)


def pinggyimportal(forras):
    mappakeszites()
    cel = pinggymappa / "pinggy"
    shutil.copy2(forras, cel)
    cel.chmod(cel.stat().st_mode | 0o111)
    return cel


def pinggyimportalttorles():
    cel = pinggymappa / "pinggy"
    try:
        cel.unlink()
    except FileNotFoundError:
        return False
    return True


def sshprogram():
    return shutil.which("ssh")


def pinggysshparancs(tunnel):
    tipus = tunnel.get("tipus", "tcp")
    if tipus == "udp":
        return None
    port = int(tunnel.get("port") or (19132 if tipus == "udp" else 25565))
    cel = "127.0.0.1:%d" % port
    celirany = "free.pinggy.io" if tipus == "http" else "tcp@free.pinggy.io"
    program = sshprogram() or "ssh"
    argumentumok = ["-p", "443", "-o", "StrictHostKeyChecking=accept-new", "-o", "ServerAliveInterval=30", "-o", "ServerAliveCountMax=3", "-o", "ExitOnForwardFailure=yes", "-R0:" + cel, celirany]
    return program, argumentumok


def pinggyparancs(tunnel):
    tipus = tunnel.get("tipus", "tcp")
    port = int(tunnel.get("port") or (19132 if tipus == "udp" else 25565))
    cel = "127.0.0.1:%d" % port
    program = pinggyprogram()
    if tipus == "udp":
        program = program or "pinggy"
        return program, ["-p", "443", "-R0:localhost:%d" % port, "udp@free.pinggy.io"]
    if program:
        cel = "localhost:%d" % port
        celirany = "free.pinggy.io" if tipus == "http" else "tcp@free.pinggy.io"
        return program, ["-p", "443", "-R0:" + cel, celirany]
    return pinggysshparancs(tunnel)


def pinggyparancsszoveg(program, argumentumok):
    return shlex.join([program] + argumentumok)


def pinggysegitoprogram(program, argumentumok, fallback=None, tipus="tcp", statusz=None):
    if getattr(sys, "frozen", False):
        elo = [sys.executable, "--cubiclantern-pinggy-tunnel"]
    else:
        elo = [sys.executable, str(Path(__file__).resolve()), "--cubiclantern-pinggy-tunnel"]
    adatok = {
        "program": str(program),
        "argumentumok": [str(x) for x in argumentumok],
        "fallback": fallback,
        "tipus": tipus,
        "statusz": statusz,
        "pinggy_cli": program == pinggyprogram(),
        "nyelv": allapot.get("nyelv", "en"),
    }
    if fallback:
        adatok["fallback"] = [str(fallback[0])] + [str(x) for x in fallback[1]]
    payload = base64.b64encode(json.dumps(adatok).encode("utf-8")).decode("ascii")
    return elo + [payload]


def pinggyfolyamatadatok(folyamat, statusz, tunnel, cim):
    folyamat.pinggy_statusz = statusz
    folyamat.pinggy_tunnel = dict(tunnel)
    folyamat.pinggy_ablakcim = cim
    folyamat.pinggy_cim = None
    folyamat.pinggy_hibak = []


def pinggystatuszolvasas(statusz):
    try:
        adat = json.loads(Path(statusz).read_text(encoding="utf-8"))
        return {"cim": str(adat["cim"]), "ido": float(adat["ido"])}
    except (OSError, ValueError, KeyError, TypeError):
        return None


def pinggyterminal(tunnel, mappa, cim):
    mappa = Path(mappa)
    launcher = mappa / (".cubiclantern_pinggy_%s.sh" % uuid.uuid4().hex)
    pidfajl = mappa / (".cubiclantern_pinggy_%s.pid" % uuid.uuid4().hex)
    parancs = pinggyparancs(tunnel)
    if parancs is None:
        raise RuntimeError("The selected Pinggy tunnel type is not supported.")
    program, argumentumok = parancs
    cli = pinggyprogram()
    fallback = pinggysshparancs(tunnel) if cli and tunnel.get("tipus", "tcp") != "udp" else None
    statusz = mappa / (".cubiclantern_pinggy_%s.status" % uuid.uuid4().hex)
    segito = pinggysegitoprogram(program, argumentumok, fallback, tunnel.get("tipus", "tcp"), str(statusz))
    parancs = pinggyparancsszoveg(segito[0], segito[1:])
    sorok = [
        "#!/bin/sh",
        "child=",
        "pidfile=" + shlex.quote(str(pidfajl)),
        "launcher=" + shlex.quote(str(launcher)),
        "printf '%s\\n' \"$$\" > \"$pidfile\"",
        "cleanup() {",
        "  if [ -n \"$child\" ]; then kill \"$child\" 2>/dev/null || true; wait \"$child\" 2>/dev/null || true; fi",
        "  exit 0",
        "}",
        "trap cleanup INT TERM HUP",
        "trap 'rm -f \"$pidfile\" \"$launcher\"' EXIT",
        "printf '%s\\n' 'CubicLantern Pinggy tunnels: no password or interactive confirmation is required.'",
    ]
    tipus = tunnel.get("tipus", "tcp")
    port = int(tunnel.get("port") or (19132 if tipus == "udp" else 25565))
    lan = lan_ipv4_cim() or t("pinggy_lan_nincs")
    uzenetek = t("pinggy_csatlakozas", port=port, lan=lan).splitlines()
    if tunnel.get("tipus", "tcp") == "tcp":
        uzenetek.append(t("pinggy_tcp_tipp"))
    sorok += ["printf '%%s\\n' %s" % shlex.quote(uzenet) for uzenet in uzenetek]
    sorok += [
        "delay=2",
        "while true; do",
        "  start=$(date +%s)",
        "  " + parancs + " & child=$!; wait \"$child\"; child=",
        "  if [ $(( $(date +%s) - start )) -lt 20 ]; then delay=$(( delay * 2 )); [ $delay -gt 30 ] && delay=30; else delay=2; fi",
        "  sleep $delay & child=$!; wait \"$child\"; child=",
        "done",
    ]
    launcher.write_text("\n".join(sorok) + "\n", encoding="utf-8")
    launcher.chmod(0o755)
    terminal = shutil.which("gnome-terminal") or shutil.which("konsole") or shutil.which("xterm") or shutil.which("x-terminal-emulator")
    terminalnev = Path(os.path.realpath(terminal)).name if terminal else ""
    if "gnome-terminal" in terminalnev:
        parancs = [terminal, "--wait", "--title", cim, "--", "sh", str(launcher)]
    elif terminalnev == "konsole":
        parancs = [terminal, "--nofork", "--workdir", str(mappa), "-e", "sh", str(launcher)]
    elif terminal:
        parancs = [terminal, "-T", cim, "-e", "sh", str(launcher)]
    else:
        raise RuntimeError("No graphical terminal emulator was found.")
    folyamat = subprocess.Popen(parancs, cwd=str(mappa), start_new_session=True, env=tisztakornyezet())
    setattr(folyamat, "pinggy_pidfajl", pidfajl)
    setattr(folyamat, "pinggy_launcher", launcher)
    pinggyfolyamatadatok(folyamat, statusz, tunnel, cim)
    return folyamat


def playitapipost(utvonal, adatok):
    kerelem = urllib.request.Request(
        "https://api.playit.gg" + utvonal,
        data=json.dumps(adatok).encode("utf-8"),
        headers={"User-Agent": ugynok, "Content-Type": "application/json"},
        method="POST",
    )
    with urllib.request.urlopen(kerelem, timeout=15) as valasz:
        eredmeny = json.loads(valasz.read().decode("utf-8"))
    if eredmeny.get("status") != "success":
        hiba = eredmeny.get("data") or eredmeny.get("error") or eredmeny
        raise RuntimeError(json.dumps(hiba, ensure_ascii=True))
    return eredmeny.get("data")


def playitkulcsigenyles(kod):
    hatarido = time.monotonic() + 300
    kerelem = {
        "code": kod,
        "agent_type": "self-managed",
        "version": "Minecraft Server Maker",
    }
    while time.monotonic() < hatarido:
        allapot = playitapipost("/claim/setup", kerelem)
        if allapot == "UserAccepted":
            break
        if allapot == "UserRejected":
            raise RuntimeError("The playit agent claim was rejected.")
        if allapot not in ("WaitingForUserVisit", "WaitingForUser"):
            raise RuntimeError("Unexpected playit claim response: " + str(allapot))
        time.sleep(2)
    else:
        raise RuntimeError("Timed out waiting for playit account approval.")
    while time.monotonic() < hatarido:
        try:
            return playitapipost("/claim/exchange", {"code": kod})["secret_key"]
        except RuntimeError as hiba:
            if "NotAccepted" not in str(hiba):
                raise
            time.sleep(2)
    raise RuntimeError("Timed out while receiving the playit agent key.")


def propkodolas(ertek):
    kimenet = []
    for jel in ertek:
        kod = ord(jel)
        if jel == "\\":
            kimenet.append("\\\\")
        elif kod > 126:
            if kod > 0xFFFF:
                kod -= 0x10000
                kimenet.append("\\u%04x\\u%04x" % (0xD800 + (kod >> 10), 0xDC00 + (kod & 0x3FF)))
            else:
                kimenet.append("\\u%04x" % kod)
        else:
            kimenet.append(jel)
    return "".join(kimenet)


def propdekodolas(ertek):
    def csere(talalat):
        resz = talalat.group(1)
        if len(resz) == 5:
            return chr(int(resz[1:], 16))
        return resz

    szoveg = re.sub(r"\\(u[0-9a-fA-F]{4}|.)", csere, ertek)
    try:
        return szoveg.encode("utf-16", "surrogatepass").decode("utf-16")
    except Exception:
        return szoveg


def tulajdonsagolvasas(ut, escape=True):
    adat = {}
    ut = Path(ut)
    if ut.exists():
        for sor in ut.read_text(encoding="utf-8", errors="replace").splitlines():
            sor = sor.strip()
            if not sor or sor.startswith("#") or "=" not in sor:
                continue
            kulcs, ertek = sor.split("=", 1)
            ertek = ertek.strip()
            adat[kulcs.strip()] = propdekodolas(ertek) if escape else ertek
    return adat


def tulajdonsagiras(ut, ertekek, escape=True):
    ut = Path(ut)
    sorok = ut.read_text(encoding="utf-8", errors="replace").splitlines() if ut.exists() else []
    kesz = set()
    uj = []
    for sor in sorok:
        resz = sor.strip()
        if resz and not resz.startswith("#") and "=" in resz:
            kulcs = resz.split("=", 1)[0].strip()
            if kulcs in ertekek:
                ertek = propkodolas(ertekek[kulcs]) if escape else ertekek[kulcs]
                uj.append("%s=%s" % (kulcs, ertek))
                kesz.add(kulcs)
                continue
        uj.append(sor)
    for kulcs, ertek in ertekek.items():
        if kulcs not in kesz:
            ertek = propkodolas(ertek) if escape else ertek
            uj.append("%s=%s" % (kulcs, ertek))
    ut.write_text("\n".join(uj) + "\n", encoding="utf-8")
