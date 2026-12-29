# CubicLantern Server Manager

[English version](README.md)

A CubicLantern Server Manager egy PySide6-alapú alkalmazás Minecraft Java-, Bedrock- és PumpkinMC-szerverek létrehozásához, beállításához és futtatásához.

## Funkciók

- Vanilla, Paper, Purpur, Fabric, Forge, NeoForge, Bedrock és PumpkinMC szerver létrehozása.
- Java-, szerver- és Bedrock-fájlok automatikus letöltése.
- Az alkalmazásbeállítások között módosítható a tálcára minimalizálás, a nyelv és az alkalmazásfrissítés ellenőrzése, valamint törölhetők a Java-futtatók; a szerverfájlok érintetlenek maradnak, a Java szükség esetén újra letöltődik.
- Automatikus Paper-, Purpur-, Fabric-, Forge-, NeoForge- és PumpkinMC-frissítéskeresés a szerver megnyitásakor, opcionális letöltéssel.
- Újabb Minecraft-verzió esetén külön szerver hozható létre a világ és a szerverbeállítások átvitelével. A régi szerver megmarad; a modokat és pluginokat újra kell telepíteni.
- Az alkalmazás induláskor ellenőrzi az új kiadást; a verziók a `docs/version.txt` fájlban és a platformforrásokban vannak megadva.
- `server.properties` szerkesztő, világkezelő, játékoskezelő, biztonsági mentések, mod- és pluginkezelés.
- A PumpkinMC a gyenge gépekre javasolt szervertípusként jelenik meg.
- A szerver megnyitásakor betöltési jelzés jelenik meg. A játékosok oldalon keresés és frissítés érhető el, a játékosok online/offline állapota látszik, a ban és OP műveletek visszavonhatók. Fabric szervernél piros figyelmeztetés jelzi, ha hiányzik a Fabric API; ezt kézzel kell a mods mappába helyezni.
- Playit és Pinggy tunnel külön vagy egyszerre is futtatható.
- A Playit címe stabilan megmarad. Az ingyenes verziónál több ping fordulhat elő; hosszú ideig futó szerverhez az előfizetés való.
- A Pinggy fiók nélkül, egyszerűen használható rövid alkalmakhoz. Ingyenesen egyszerre három tunnel futtatható, de 60 percenként új cím készül.
- Pinggy TCP-, UDP/Bedrock- és HTTP-tunnel, szerkeszthető helyi porttal. Mindegyik jelszó nélkül indul.
- Minden kiválasztott Pinggy-tunnel saját CMD- vagy terminálablakban indul, interaktív megerősítés nélkül.
- A Pinggy-folyamatot az alkalmazás felügyeli a 60 perces ingyenes limit miatt. Leálláskor automatikusan újraindul, opcionálisan `/say` üzenetet küld 10 és 5 perccel a lejárat előtt, és van kézi újraindító gomb is, amely visszaállítja az időzítőt.
- A Simple Voice Chat beállításához útmutató mutatja, hová kell beírni a nyilvános UDP-címet és portot. SVC-hez kényelmes a Playit, mert a címe stabil.
- Angol (alapértelmezett) és magyar felület.

## Alkalmazásbeállítások

A szerverlista **Beállítások** gombjával nyithatod meg az alkalmazásszintű beállításokat, a szerverek saját beállításaitól elkülönítve. Itt állítható be, hogy az ablak bezárásakor az alkalmazás a rendszertálcára minimalizálódjon-e (ha az elérhető), kiválasztható a felület nyelve, ellenőrizhetők az alkalmazásfrissítések, és törölhetők a CubicLantern által letöltött Java-futtatókörnyezetek. Az alkalmazás induláskor is ellenőrzi az új kiadást. A nyelv módosításakor a futó szerverek leállnak, az alkalmazás pedig újraindul. A frissítés kiválasztása megnyitja a CubicLantern webhelyét; az alkalmazás nem cseréli le automatikusan a futó példányt.

## Szerverfrissítések és verzióátvitel

A Paper- és Purpur-frissítés az adott szervernél kiválasztott Minecraft-verzió legújabb szerver buildjét telepíti. A Fabric-frissítés ugyanahhoz a Minecraft-verzióhoz a legújabb stabil Fabric loadert és installert telepíti. A Forge- és NeoForge-frissítés az adott Minecraft-verzióhoz tartozó szervertelepítőt futtatja. Ezek a frissítések nem változtatják meg a Minecraft-verziót.

Újabb Minecraft-verzió esetén nyisd meg a szerver beállításait, majd válaszd az átviteli lehetőséget. A CubicLantern az eredeti nevét és az új verziószámot tartalmazó névvel külön szervert hoz létre, szükség esetén letölti az új verzióhoz kellő Javát, és átmásolja a világot, a `server.properties` fájlt, a szervertípushoz tartozó játékos- és jogosultságlistákat (Bedrocknál az `allowlist.json` és `permissions.json` fájlokat is), a szerver ikonját és a CubicLantern-beállításokat. A régi szerver változatlanul megmarad. A modokat és pluginokat szándékosan nem másolja át, mert lehet, hogy nem kompatibilisek az új verzióval; az új szerverre neked kell kompatibilis példányokat telepítened. Az átvitel Vanilla, Paper, Purpur, Fabric, Forge, NeoForge és Bedrock szervereknél jelenik meg, ha az adott típushoz van újabb verzió.

## Futtatás forrásból Windowson

Python 3.9 vagy újabb szükséges. PowerShellben hozd létre és aktiváld a virtuális környezetet:

```powershell
py -3 -m venv .venv
.\.venv\Scripts\Activate.ps1
python -m pip install -r requirements.txt
python main.py
```

## Windowsos bináris készítése

A projekt Windowsos buildert tartalmaz, amely friss Git-klónból is használható. Létrehozza a `.venv` virtuális környezetet, frissíti a pipet, telepíti a `requirements.txt` függőségeit, majd megkérdezi, hogy készüljön-e bináris. Választhatsz normál, ablakos vagy konzolos hibakereső változatot; a `y` vagy `yes` választól eltérő válasz után csak a telepítés készül el, a script kilép.

Windowson a `windows_build.bat` dupla kattintással, Parancssorból vagy a VS Code integrált termináljából indítható:

```bat
windows_build.bat
```

Ehhez előzetesen telepített, `py` vagy `python` parancsként elérhető Python 3.9 vagy újabb szükséges. Az elkészült alkalmazás a `dist/CubicLantern` vagy a `dist/CubicLantern-Debug` mappába kerül.

A Releases oldalon letölthető egy Inno Setup Compilerrel készített Windows-telepítő és egy telepítés nélküli Windows-bináris ZIP-ben.

## Tunnel kiválasztása

A Playit és a Pinggy külön állítható be, ezért egyszerre is használhatók. A Pinggy szerkesztője három sort tartalmaz, így több TCP-, UDP- vagy HTTP-tunnel is létrehozható. Az alapértelmezett Java-tunnel TCP a 25565-ös porton, az alapértelmezett Bedrock-tunnel UDP a 19132-es porton. A HTTP alapértelmezett helyi portja 8000. A helyi portnak egyeznie kell a megosztani kívánt szerver vagy webszolgáltatás portjával.

Simple Voice Chathez külön UDP-tunnelt használj, majd írd be a nyilvános címet és portot a mod/plugin konfigurációjának `voice_host` és `port` mezőibe, vagy a verziódnak megfelelő mezőkbe. Pinggy esetén új cím generálásakor a konfigurációt frissíteni és a szervert újraindítani kell. Stabil SVC-címhez a Playit praktikusabb.

## Külső szolgáltatások és jogi tájékoztató

A CubicLantern képes elindítani a [Playitet](https://playit.gg/) és a [Pinggyt](https://pinggy.io/), de független, nem hivatalos projekt. A CubicLantern nem áll kapcsolatban a Playittel vagy a Pinggyvel, nem hivatalos partnerük, nem támogatják és nem szponzorálják. A szolgáltatások külső szolgáltatások, neveik és védjegyeik a saját tulajdonosaikhoz tartoznak. Ez az integráció nem reklám.

A Playit agentet a hivatalos `playit-cloud/playit-agent` kiadási tárhelyről tölti le az alkalmazás. A Pinggy nincs beépítve a CubicLanternbe; a felhasználó a hivatalos [Pinggy CLI oldalról](https://pinggy.io/cli/) tölti le a megfelelő klienst, majd importálja az alkalmazásba. Mindkét szolgáltatást a saját felhasználási feltételeik és elfogadható használati szabályaik szerint használd.

## Adatok helye

| Rendszer | Útvonal |
|---|---|
| Windows | `%APPDATA%\CubicLantern` |

A korábbi `MinecraftServerMaker` mappát a program automatikusan áthelyezi.

## Kiadási verziók

A `docs/version.txt` fájl formátuma maradjon ilyen, és minden kiadáskor módosítsd a megfelelő `APP_VERSION` értéket a `reszek/alap.py` vagy a `Linux/reszek/alap.py` fájlban:

```text
windows=v1.1.0
linux=v1.2.1L
```

Az alkalmazás ezt a fájlt a GitHub Pages webhelyről olvassa be. Hálózati vagy webhelyhiba nem akadályozza az alkalmazás elindítását.

## Kapcsolat

- Kérdések, segítség: [support@cubiclantern.xyz](mailto:support@cubiclantern.xyz)
- Visszajelzés: [feedback@cubiclantern.xyz](mailto:feedback@cubiclantern.xyz)
- Hibák, problémák jelentése: [issues@cubiclantern.xyz](mailto:issues@cubiclantern.xyz)
- Általános elérhetőség: [contact@cubiclantern.xyz](mailto:contact@cubiclantern.xyz)
- Kapcsolati oldal: [cubiclantern.xyz/contact](https://cubiclantern.xyz/contact/)


# CubicLantern Server Manager Linuxra

Ez a mappa tartalmazza a CubicLantern Server Manager Linuxos forrását, Linuxos függőségeit és buildelőeszközeit.

## Futtatás forrásból

Python 3.9 vagy újabb szükséges. Ebből a `Linux` mappából futtasd:

```bash
./linux_build.sh
```

A script létrehozza a `Linux/.venv` virtuális környezetet, frissíti a pipet, és telepíti a `Linux/requirements.txt` függőségeit. Ha csak a forráskörnyezetet szeretnéd előkészíteni, a kérdésnél válaszolj `n`-nel.

## Linuxos bináris készítése

A `./linux_build.sh` terminálból, akár a VS Code integrált termináljából is futtatható. Git-klónozás után futtatható jogosultsággal rendelkezik. A script megkérdezi, készüljön-e build, majd normál ablakos és konzolos hibakereső változatot ajánl fel.

A normál build a `../dist/CubicLantern_linux/CubicLantern`, a debug build a `../dist/CubicLantern_linux/CubicLantern-Debug` mappába kerül. Ezek külön mappák, ezért nem írják felül a `../dist/CubicLantern` Windowsos kimenetét.

A Linuxos kiadási csomag Fedora 45 KDE-n készül és ott van tesztelve. Ha más disztribúción nem működik, készíts helyi binárist a Linux build scripttel. Ha hiányzik a Python, a pip vagy a virtuális környezet támogatása, a script megkeresi a támogatott disztribúciós csomagkezelőt, elmagyarázza, miért kell rendszergazdai jogosultság, majd csak a hiányzó rendszercsomagok telepítéséhez kér `sudo` jelszót. Más disztribúción a hiányzó csomagokat a saját csomagkezelővel telepítsd, majd futtasd újra a scriptet.

## Kézi build

Az ennek megfelelő PyInstaller-parancsokat a [make_executable_from_py.txt](make_executable_from_py.txt) fájl tartalmazza.

## Adatok helye

`~/.local/share/CubicLantern`, kivéve ha az `XDG_DATA_HOME` más értékre van állítva. A korábbi `MinecraftServerMaker` mappát a program automatikusan áthelyezi.

## Letöltések

- [GitHub / README](https://github.com/zoardgodor/CubicLantern)
- [Releases / letöltések](https://github.com/zoardgodor/CubicLantern/releases)
