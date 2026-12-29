# CubicLantern Server Manager Linuxra

[English version](README.md)

Ez a mappa tartalmazza a CubicLantern Server Manager Linuxos forrását, Linuxos függőségeit és buildelőeszközeit.

## Funkciók

- Vanilla, Paper, Purpur, Fabric, Forge, NeoForge, Bedrock és PumpkinMC szerverek létrehozása.
- A szerverfájlok és a szükséges Java-futtatókörnyezet automatikus letöltése.
- Paper-, Purpur-, Fabric-, Forge-, NeoForge- és PumpkinMC-szerverfájlok frissítése a beállított Minecraft-verzió megváltoztatása nélkül.
- Külön szerver létrehozása újabb Minecraft-verzióhoz úgy, hogy az eredeti szerver megmaradjon.
- Szerverbeállítások, világok, játékosok, biztonsági mentések, modok és pluginok kezelése.
- Szerver megnyitásakor betöltési jelzés jelenik meg. A játékoslista kereshető és frissíthető, az online/offline állapot látszik, a ban és OP műveletek visszavonhatók.
- Fabric szervernél piros figyelmeztetés jelzi, ha hiányzik a Fabric API. Ezt kézzel kell a mods mappába helyezni; a CubicLantern nem tölti le.
- Playit és szerverenként legfeljebb három Pinggy-tunnel beállítása; a két szolgáltatás egyszerre is használható.
- Szerkeszthető helyi portú TCP-, UDP/Bedrock- és HTTP-Pinggy-tunnelek.
- A Pinggy külön terminálablakokban fut; az alkalmazás felügyeli a 60 perces ingyenes limitet, automatikus újraindítást végez, opcionális figyelmeztetést küld 10 és 5 perccel a lejárat előtt, és a kézi újraindítógomb visszaállítja az időzítőt.
- Útmutató a Simple Voice Chat nyilvános UDP-címének és portjának beállításához.
- Angol és magyar felület.

## Alkalmazásbeállítások

A szerverlista **Beállítások** gombjával nyithatod meg az alkalmazásszintű beállításokat, a szerverek saját beállításaitól elkülönítve. Itt állítható be, hogy az ablak bezárásakor az alkalmazás a rendszertálcára minimalizálódjon-e (ha az elérhető), kiválasztható a felület nyelve, ellenőrizhetők az alkalmazásfrissítések, és törölhetők a CubicLantern által letöltött Java-futtatókörnyezetek. Az alkalmazás induláskor is ellenőrzi az új kiadást. A nyelv módosításakor a futó szerverek leállnak, az alkalmazás pedig újraindul. A frissítés kiválasztása megnyitja a CubicLantern webhelyét; az alkalmazás nem cseréli le automatikusan a futó példányt.

## Futtatás forrásból

Python 3.9 vagy újabb szükséges. Ebből a `Linux` mappából futtasd:

```bash
./linux_build.sh
```

A script létrehozza a `Linux/.venv` virtuális környezetet, frissíti a pipet, és telepíti a `Linux/requirements.txt` függőségeit. Ha csak a forráskörnyezetet szeretnéd előkészíteni, a kérdésnél válaszolj `n`-nel.

## Linuxos bináris készítése

A `./linux_build.sh` terminálból, akár a VS Code integrált termináljából is futtatható. Git-klónozás után futtatható jogosultsággal rendelkezik. A script megkérdezi, készüljön-e build, majd normál ablakos és konzolos hibakereső változatot ajánl fel.

A normál build a `../dist/CubicLantern_linux/CubicLantern`, a debug build a `../dist/CubicLantern_linux/CubicLantern-Debug` mappába kerül. Ezek külön mappák, ezért nem írják felül a `../dist/CubicLantern` Windowsos kimenetét.

A Linuxos alkalmazás induláskor keresi az új CubicLantern-kiadásokat, a szerver megnyitásakor pedig Paper-, Purpur-, Fabric-, Forge-, NeoForge- és PumpkinMC-frissítéseket keres.

## Szerverfrissítések és verzióátvitel

A Paper- és Purpur-frissítés az adott szervernél kiválasztott Minecraft-verzió legújabb szerver buildjét telepíti. A Fabric-frissítés ugyanahhoz a Minecraft-verzióhoz a legújabb stabil Fabric loadert és installert telepíti. A Forge- és NeoForge-frissítés az adott Minecraft-verzióhoz tartozó szervertelepítőt futtatja. A PumpkinMC a szerverbinárist frissíti. Ezek a frissítések nem változtatják meg a Minecraft-verziót.

Újabb Minecraft-verzió esetén nyisd meg a szerver beállításait, majd válaszd az átviteli lehetőséget. A CubicLantern az eredeti nevét és az új verziószámot tartalmazó névvel külön szervert hoz létre, szükség esetén letölti az új verzióhoz kellő Javát, és átmásolja a világot, a `server.properties` fájlt, a szervertípushoz tartozó játékos- és jogosultságlistákat (Bedrocknál az `allowlist.json` és `permissions.json` fájlokat is), a szerver ikonját és a CubicLantern-beállításokat. A régi szerver változatlanul megmarad. A modokat és pluginokat szándékosan nem másolja át, mert lehet, hogy nem kompatibilisek az új verzióval; az új szerverre neked kell kompatibilis példányokat telepítened. Az átvitel Vanilla, Paper, Purpur, Fabric, Forge, NeoForge és Bedrock szervereknél jelenik meg, ha az adott típushoz van újabb verzió.

A Linuxos `.tar.gz` fájl Fedora 45 KDE-n készül és ott van tesztelve. Ha más disztribúción nem működik, készíts helyi binárist ezzel a scripttel. Ha hiányzik a Python, a pip vagy a virtuális környezet támogatása, a script megkeresi a támogatott disztribúciós csomagkezelőt, elmagyarázza, miért kell rendszergazdai jogosultság, majd csak a hiányzó rendszercsomagok telepítéséhez kér `sudo` jelszót. Más disztribúción a hiányzó csomagokat a saját csomagkezelővel telepítsd, majd futtasd újra a scriptet.

## Kézi build

Az ennek megfelelő PyInstaller-parancsokat a [make_executable_from_py.txt](make_executable_from_py.txt) fájl tartalmazza.

## Tunnel kiválasztása

A Playit és a Pinggy külön állítható be, ezért egyszerre is használhatók. A Pinggy szerverenként legfeljebb három TCP-, UDP- vagy HTTP-tunnelt támogat. Az alapértelmezett Java-tunnel TCP a 25565-ös porton, az alapértelmezett Bedrock-tunnel UDP a 19132-es porton. A HTTP alapértelmezett helyi portja 8000. A helyi portnak egyeznie kell a megosztani kívánt szerver vagy webszolgáltatás portjával.

Simple Voice Chathez külön UDP-tunnelt használj, majd írd be a nyilvános címet és portot a mod/plugin konfigurációjának `voice_host` és `port` mezőibe, vagy a verziódnak megfelelő mezőkbe. Pinggy esetén új cím generálásakor a konfigurációt frissíteni és a szervert újraindítani kell. Stabil SVC-címhez a Playit praktikusabb.

## Külső szolgáltatások és jogi tájékoztató

A CubicLantern képes elindítani a [Playitet](https://playit.gg/) és a [Pinggyt](https://pinggy.io/), de független, nem hivatalos projekt, nem áll kapcsolatban velük, nem támogatják és nem szponzorálják. A szolgáltatások nevei és védjegyei a saját tulajdonosaikhoz tartoznak.

A Playit agentet a hivatalos `playit-cloud/playit-agent` kiadási tárhelyről tölti le az alkalmazás. A Pinggy nincs beépítve a CubicLanternbe; a felhasználó a hivatalos [Pinggy CLI oldalról](https://pinggy.io/cli/) tölti le a megfelelő klienst, majd importálja az alkalmazásba. Mindkét szolgáltatást a saját felhasználási feltételeik szerint használd.

## Adatok helye

`~/.local/share/CubicLantern`, kivéve ha az `XDG_DATA_HOME` más értékre van állítva. A korábbi `MinecraftServerMaker` mappát a program automatikusan áthelyezi.

## Kiadási verziók

A jelenlegi Linux-verzió `v2.0.2L`. Az alkalmazás a `docs/version.txt` fájlból olvassa be a kiadási verziókat. Új kiadás előkészítésekor frissítsd benne a Linux-verziót, valamint a hozzá tartozó `APP_VERSION` értéket a `Linux/reszek/alap.py` fájlban. A verziófájl formátumát és a Windowsra vonatkozó útmutatót a [fő README](../README_hu.md#kiadási-verziók) tartalmazza.

## Letöltések

- [GitHub / README](https://github.com/zoardgodor/CubicLantern)
- [Releases / letöltések](https://github.com/zoardgodor/CubicLantern/releases)

## Kapcsolat

- Kérdések, segítség: [support@cubiclantern.xyz](mailto:support@cubiclantern.xyz)
- Visszajelzés: [feedback@cubiclantern.xyz](mailto:feedback@cubiclantern.xyz)
- Hibák, problémák jelentése: [issues@cubiclantern.xyz](mailto:issues@cubiclantern.xyz)
- Általános elérhetőség: [contact@cubiclantern.xyz](mailto:contact@cubiclantern.xyz)
- Kapcsolati oldal: [cubiclantern.xyz/contact](https://cubiclantern.xyz/contact/)
