class foablak(QMainWindow):
    def __init__(self):
        super().__init__()
        self.setWindowTitle(t("cim"))
        self.resize(1150, 780)
        self.szerverek = {}
        self.biztoskilepes = False
        self.aktualisoldal = None
        self.frissitesi_verzio = None
        self.talca_kilepes = False
        self.verem = QStackedWidget()
        self.setCentralWidget(self.verem)
        self.talcaikon = QSystemTrayIcon(QIcon(), self)
        csomagoltmappa = Path(getattr(sys, "_MEIPASS", ""))
        ikonok = (
            csomagoltmappa / "icon-CL.ico",
            Path(__file__).resolve().parent / "icon-CL.ico",
            Path(__file__).resolve().parent.parent / "icon-CL.ico",
            Path(__file__).resolve().parent.parent / "icon-CL-icon-pack" / "icon-CL.ico",
        )
        for ikon in ikonok:
            if ikon.exists():
                self.talcaikon.setIcon(QIcon(str(ikon)))
                break
        self.talcamenu = QMenu(self)
        megnyitas = QAction(t("megnyitas"), self)
        megnyitas.triggered.connect(self.talcamegnyitasa)
        kilepes = QAction(t("kilepes"), self)
        kilepes.triggered.connect(self.talcakilepes)
        self.talcamenu.addAction(megnyitas)
        self.talcamenu.addSeparator()
        self.talcamenu.addAction(kilepes)
        self.talcaikon.setContextMenu(self.talcamenu)
        self.talcaikon.activated.connect(self.talcaesemeny)
        self.talcaikon.setVisible(False)
        self.fooldal = QWidget()
        fo = QVBoxLayout(self.fooldal)
        fo.setContentsMargins(40, 32, 40, 32)
        felso = QHBoxLayout()
        felso.setSpacing(12)
        cim = QLabel(t("cim"))
        cim.setObjectName("focim")
        felso.addWidget(cim)
        felso.addStretch()
        self.letrehozgomb = QPushButton(t("szerver_letrehozasa"))
        self.letrehozgomb.setObjectName("elsodleges")
        self.letrehozgomb.clicked.connect(self.letrehozas)
        self.beallitasgomb = QPushButton(t("menu_beallitasok"))
        self.beallitasgomb.clicked.connect(self.beallitasokmegnyitasa)
        felso.addWidget(self.beallitasgomb)
        felso.addWidget(self.letrehozgomb)
        fo.addLayout(felso)
        fo.addSpacing(24)
        self.lista = QListWidget()
        self.lista.setObjectName("szerverlista")
        self.lista.itemClicked.connect(self.szervermegnyitas)
        fo.addWidget(self.lista, 1)
        self.uresallapot = QWidget()
        ureselrendezes = QVBoxLayout(self.uresallapot)
        ureselrendezes.setContentsMargins(0, 0, 0, 0)
        ureselrendezes.setSpacing(8)
        ureselrendezes.addStretch()
        self.urescimke = QLabel(t("nincs_szerver"))
        self.urescimke.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self.urescimke.setObjectName("urescim")
        ureselrendezes.addWidget(self.urescimke)
        self.uresleiras = QLabel(t("nincs_szerver_leiras"))
        self.uresleiras.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self.uresleiras.setWordWrap(True)
        self.uresleiras.setObjectName("halvany")
        ureselrendezes.addWidget(self.uresleiras)
        ureselrendezes.addStretch()
        fo.addWidget(self.uresallapot, 1)
        self.verem.addWidget(self.fooldal)
        self.betoltesoldal = QWidget()
        betolteselrendezes = QVBoxLayout(self.betoltesoldal)
        betolteselrendezes.addStretch()
        betolteselrendezes.addWidget(QLabel(t("szerver_betoltes")), 0, Qt.AlignmentFlag.AlignCenter)
        betoltesjelzo = QProgressBar()
        betoltesjelzo.setRange(0, 0)
        betoltesjelzo.setFixedWidth(280)
        betolteselrendezes.addWidget(betoltesjelzo, 0, Qt.AlignmentFlag.AlignCenter)
        betolteselrendezes.addStretch()
        self.verem.addWidget(self.betoltesoldal)
        self.alkalmazasbeallitasok = QWidget()
        beallitaselrendezes = QVBoxLayout(self.alkalmazasbeallitasok)
        beallitaselrendezes.setContentsMargins(40, 32, 40, 32)
        beallitaselrendezes.setSpacing(16)
        fejlec = QHBoxLayout()
        visszagomb = QPushButton(t("vissza"))
        visszagomb.clicked.connect(self.beallitasokbezarasa)
        fejlec.addWidget(visszagomb)
        beallitascim = QLabel(t("app_settings_title"))
        beallitascim.setObjectName("focim")
        fejlec.addWidget(beallitascim)
        fejlec.addStretch()
        beallitaselrendezes.addLayout(fejlec)
        self.talcagomb = QCheckBox(t("app_settings_tray"))
        self.talcagomb.setChecked(beallitasbetoltes().get("talca", False))
        self.talcagomb.toggled.connect(self.talcamentese)
        beallitaselrendezes.addWidget(self.talcagomb)
        nyelvsor = QHBoxLayout()
        nyelvsor.addWidget(QLabel(t("app_settings_language")))
        self.nyelvdoboz = QComboBox()
        self.nyelvdoboz.addItem("English", "en")
        self.nyelvdoboz.addItem("Magyar", "hu")
        self.nyelvdoboz.setCurrentIndex(self.nyelvdoboz.findData(allapot["nyelv"]))
        nyelvsor.addWidget(self.nyelvdoboz)
        nyelvmentesgomb = QPushButton(t("app_settings_apply_language"))
        nyelvmentesgomb.clicked.connect(lambda: self.nyelvvaltoztatas(self.nyelvdoboz.currentData()))
        nyelvsor.addWidget(nyelvmentesgomb)
        nyelvsor.addStretch()
        beallitaselrendezes.addLayout(nyelvsor)
        hibabejelentogomb = QPushButton(t("app_settings_report_bug"))
        hibabejelentogomb.clicked.connect(self.hibabejelentes)
        beallitaselrendezes.addWidget(hibabejelentogomb, 0, Qt.AlignmentFlag.AlignLeft)
        self.appfrissitescimke = QLabel()
        self.appfrissitescimke.setWordWrap(True)
        self.appfrissitescimke.setObjectName("halvany")
        beallitaselrendezes.addWidget(self.appfrissitescimke)
        self.appfrissitesellenorzegomb = QPushButton(t("app_update_check_button"))
        self.appfrissitesellenorzegomb.clicked.connect(self.appfrissiteskeresese)
        beallitaselrendezes.addWidget(self.appfrissitesellenorzegomb, 0, Qt.AlignmentFlag.AlignLeft)
        self.frissitesgomb = QPushButton(t("app_update_button"))
        self.frissitesgomb.clicked.connect(self.appfrissitesinditasa)
        self.frissitesgomb.setVisible(False)
        beallitaselrendezes.addWidget(self.frissitesgomb, 0, Qt.AlignmentFlag.AlignLeft)
        self.javatorlesgomb = QPushButton(t("java_torles_gomb"))
        self.javatorlesgomb.clicked.connect(self.javatakaritas)
        beallitaselrendezes.addWidget(self.javatorlesgomb, 0, Qt.AlignmentFlag.AlignLeft)
        beallitaselrendezes.addStretch()
        self.verem.addWidget(self.alkalmazasbeallitasok)
        self.talcabeallitasa(beallitasbetoltes().get("talca", False))
        self.listafrissites()
        QTimer.singleShot(0, self.appfrissiteskeresese)

    def appfrissiteskeresese(self):
        self.appfrissitesellenorzegomb.setEnabled(False)
        self.appfrissitescimke.setText(t("app_update_checking"))
        hatterfeladat(
            legujabbappverzio,
            self.appfrissiteskereseskesz,
            self.appfrissiteskereseshhiba,
        )

    def appfrissiteskereseshhiba(self, hiba):
        self.appfrissitesellenorzegomb.setEnabled(True)
        self.appfrissitescimke.setText(t("app_update_error", hiba=hiba))
        self.frissitesgomb.setToolTip(str(hiba))

    def appfrissiteskereseskesz(self, verzio):
        self.appfrissitesellenorzegomb.setEnabled(True)
        if not verzio:
            self.appfrissitescimke.setText(t("app_update_none"))
            return
        self.frissitesi_verzio = verzio
        self.appfrissitescimke.setText(t("app_update_available", verzio=verzio))
        uzenet = QMessageBox(self)
        uzenet.setWindowTitle(t("app_update_title"))
        uzenet.setText(t("app_update_prompt", verzio=verzio))
        frissitesgomb = uzenet.addButton(t("app_update_now"), QMessageBox.ButtonRole.AcceptRole)
        uzenet.addButton(t("app_update_later"), QMessageBox.ButtonRole.RejectRole)
        uzenet.exec()
        if uzenet.clickedButton() == frissitesgomb:
            self.appfrissitesinditasa()
        else:
            self.frissitesgomb.setVisible(True)

    def beallitasokmegnyitasa(self):
        self.verem.setCurrentWidget(self.alkalmazasbeallitasok)

    def beallitasokbezarasa(self):
        self.verem.setCurrentWidget(self.fooldal)

    def hibabejelentes(self):
        QMessageBox.information(self, t("app_settings_report_bug"), t("app_settings_report_bug_email"))

    def talcamentese(self, engedelyezve):
        beallitasok = beallitasbetoltes()
        beallitasok["talca"] = engedelyezve
        beallitasmentes(beallitasok)
        self.talcabeallitasa(engedelyezve)

    def appfrissitesinditasa(self):
        if not QDesktopServices.openUrl(QUrl(APP_WEBSITE_URL)):
            QMessageBox.information(
                self,
                t("app_update_title"),
                t("app_update_website", url=APP_WEBSITE_URL),
            )
            return
        self.mindenleallitasa()
        self.biztoskilepes = True
        self.close()

    def talcabeallitasa(self, engedelyezve):
        if engedelyezve and QSystemTrayIcon.isSystemTrayAvailable():
            self.talcaikon.show()
        else:
            self.talcaikon.hide()

    def talcamegnyitasa(self):
        self.showNormal()
        self.raise_()
        self.activateWindow()

    def talcaesemeny(self, ok):
        if ok in (QSystemTrayIcon.ActivationReason.Trigger, QSystemTrayIcon.ActivationReason.DoubleClick):
            self.talcamegnyitasa()

    def talcakilepes(self):
        self.talca_kilepes = True
        if self.close():
            self.talcaikon.hide()
            QApplication.quit()

    def sorkeszites(self, szerver):
        kocka = QFrame()
        kocka.setObjectName("szerversor")
        elrendezes = QHBoxLayout(kocka)
        elrendezes.setContentsMargins(20, 14, 20, 14)
        bal = QVBoxLayout()
        nev = QLabel(szerver.meta.get("nev", "?"))
        nev.setObjectName("szervernev")
        verzio = szerver.meta.get("verzio", "")
        if verzio == "latest":
            verzio = t("legfrissebb")
        leiras = QLabel("%s · %s" % (tipusnevek.get(szerver.tipus(), szerver.tipus()), verzio))
        leiras.setObjectName("halvany")
        bal.addWidget(nev)
        bal.addWidget(leiras)
        if szerver.fut():
            allapotcimke = QLabel("● " + t("fut"))
            allapotcimke.setObjectName("fut")
        else:
            allapotcimke = QLabel("○ " + t("all"))
            allapotcimke.setObjectName("all")
        elrendezes.addLayout(bal, 1)
        elrendezes.addWidget(allapotcimke)
        kocka.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
        for gyerek in kocka.findChildren(QWidget):
            gyerek.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
        return kocka

    def listafrissites(self):
        nevek = []
        if szerverekmappa.exists():
            for mappa in sorted(szerverekmappa.iterdir(), key=lambda ut: ut.name.lower()):
                if (mappa / "mcmaker.json").exists():
                    nevek.append(mappa.name)
        for nev in list(nevek):
            if nev not in self.szerverek:
                try:
                    folyamat = szerverfolyamat(szerverekmappa / nev)
                except Exception:
                    nevek.remove(nev)
                    continue
                folyamat.allapotvaltozas.connect(self.listafrissites)
                self.szerverek[nev] = folyamat
        for nev in list(self.szerverek):
            if nev not in nevek and not self.szerverek[nev].fut():
                self.szerverek[nev].deleteLater()
                del self.szerverek[nev]
        self.lista.clear()
        for nev in nevek:
            szerver = self.szerverek[nev]
            kocka = self.sorkeszites(szerver)
            elem = QListWidgetItem()
            elem.setSizeHint(QSize(0, 90))
            elem.setData(Qt.ItemDataRole.UserRole, nev)
            self.lista.addItem(elem)
            self.lista.setItemWidget(elem, kocka)
        self.lista.setVisible(bool(nevek))
        self.uresallapot.setVisible(not nevek)

    def szervermegnyitas(self, elem):
        nev = elem.data(Qt.ItemDataRole.UserRole)
        szerver = self.szerverek.get(nev)
        if szerver is None:
            return
        self.verem.setCurrentWidget(self.betoltesoldal)
        QApplication.processEvents()
        szerver.meta = metabetoltes(szerver.mappa)
        oldal = szerveroldal(szerver)
        oldal.vissza.connect(self.visszalepes)
        self.verem.addWidget(oldal)
        self.verem.setCurrentWidget(oldal)
        self.aktualisoldal = oldal

    def visszalepes(self):
        oldal = self.aktualisoldal
        self.verem.setCurrentWidget(self.fooldal)
        if oldal is not None:
            self.verem.removeWidget(oldal)
            oldal.deleteLater()
        self.aktualisoldal = None
        self.listafrissites()

    def letrehozas(self):
        ablak = letrehozoablak(self)
        if ablak.exec() == QDialog.DialogCode.Accepted:
            self.listafrissites()

    def futoszerverek(self):
        return [szerver for szerver in self.szerverek.values() if szerver.fut()]

    def javatakaritas(self):
        if any(
            (szerver.fut() and szerver.tipus() in javatipusok)
            or getattr(szerver, "javafoglalt", False)
            or getattr(szerver, "atvitel_foglalt", False)
            for szerver in self.szerverek.values()
        ):
            QMessageBox.warning(self, t("figyelem"), t("java_torles_aktiv"))
            return
        valasz = QMessageBox.question(
            self,
            t("figyelem"),
            t("java_torles_kerdes"),
            QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
            QMessageBox.StandardButton.No,
        )
        if valasz != QMessageBox.StandardButton.Yes:
            return
        try:
            javamappatorles()
        except (OSError, RuntimeError) as hiba:
            QMessageBox.critical(self, t("hiba"), str(hiba))
            return
        QMessageBox.information(self, t("kesz"), t("java_torles_kesz"))

    def mindenleallitasa(self):
        ablak = QDialog(self)
        ablak.setWindowTitle(t("leallitas_folyamatban"))
        elrendezes = QVBoxLayout(ablak)
        elrendezes.addWidget(QLabel(t("leallitas_folyamatban")))
        savja = QProgressBar()
        savja.setRange(0, 0)
        elrendezes.addWidget(savja)
        ablak.setModal(True)
        ablak.show()
        QApplication.processEvents()
        for szerver in self.szerverek.values():
            szerver.playitleallitas()
            szerver.pinggyleallitas()
            szerver.leallitas()
        hatar = time.time() + 70
        while self.futoszerverek() and time.time() < hatar:
            QApplication.processEvents()
            time.sleep(0.05)
        for szerver in self.futoszerverek():
            szerver.folyamat.kill()
            szerver.folyamat.waitForFinished(3000)
        ablak.close()

    def nyelvvaltoztatas(self, uj):
        if uj == allapot["nyelv"]:
            return
        if self.futoszerverek():
            if QMessageBox.question(self, t("figyelem"), t("nyelv_leallitas")) != QMessageBox.StandardButton.Yes:
                return
        self.mindenleallitasa()
        beallitasok = beallitasbetoltes()
        beallitasok["nyelv"] = uj
        beallitasmentes(beallitasok)
        self.biztoskilepes = True
        if getattr(sys, "frozen", False):
            argumentumok = [sys.executable] + sys.argv[1:]
        else:
            argumentumok = [sys.executable] + sys.argv
        subprocess.Popen(argumentumok)
        QApplication.quit()

    def closeEvent(self, esemeny):
        if self.biztoskilepes:
            esemeny.accept()
            return
        if not self.talca_kilepes and beallitasbetoltes().get("talca", False) and QSystemTrayIcon.isSystemTrayAvailable():
            self.hide()
            self.talcaikon.show()
            esemeny.ignore()
            return
        if self.futoszerverek():
            valasz = QMessageBox.question(self, t("kilepes_cim"), t("kilepes_szoveg"), QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No, QMessageBox.StandardButton.No)
            if valasz != QMessageBox.StandardButton.Yes:
                esemeny.ignore()
                return
        self.mindenleallitasa()
        self.biztoskilepes = True
        esemeny.accept()
