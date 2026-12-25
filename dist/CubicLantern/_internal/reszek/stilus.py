stilus = """
QWidget { background: #0d1310; color: #dfe8e2; font-size: 14px; }
QLabel, QCheckBox { background: transparent; }
QLabel#focim { font-size: 26px; font-weight: 600; }
QLabel#oldalcim { font-size: 21px; font-weight: 600; }
QLabel#alcim { font-size: 15px; font-weight: 600; color: #a9cdb4; }
QLabel#szervernev { font-size: 16px; font-weight: 600; }
QLabel#urescim { font-size: 20px; font-weight: 500; color: #dfe8e2; }
QLabel#halvany, QLabel#all { color: #809187; }
QLabel#fut { color: #72c58c; font-weight: 600; }
QLabel#figyelmeztetes { background: #231f14; color: #dcb873; border: 1px solid #443a22; border-radius: 6px; padding: 12px; }
QFrame#figysav { background: #231f14; border: 1px solid #443a22; border-radius: 6px; }
QFrame#figysav QLabel { color: #dcb873; border: none; }
QPushButton#sav_bezaras { background: transparent; border: none; color: #dcb873; padding: 4px 10px; }
QPushButton#sav_bezaras:hover { background: #3a321d; }
QPushButton#navgomb[tiltott="true"] { color: #4d5b52; }
QFrame#oldalsav { background: #0a0f0c; border-right: 1px solid #1f2b24; }
QFrame#oldalsav QLabel { background: transparent; }
QFrame#szerversor { background: #131b16; border: 1px solid #223028; border-radius: 8px; }
QFrame#szerversor:hover { border-color: #46765a; }
QPushButton { background: #19231d; border: 1px solid #2b3b31; border-radius: 6px; padding: 8px 16px; }
QPushButton:hover { background: #213027; border-color: #46765a; }
QPushButton:pressed { background: #16201a; }
QPushButton:focus { border-color: #72c58c; }
QPushButton#elsodleges, QPushButton#zold { background: #3f8f5c; border-color: #3f8f5c; color: #f4fbf6; font-weight: 600; }
QPushButton#elsodleges:hover, QPushButton#zold:hover { background: #48a069; }
QPushButton#piros { background: transparent; border-color: #6e3a39; color: #e59a96; }
QPushButton#piros:hover { background: #3a1f1f; }
QPushButton:disabled, QPushButton#elsodleges:disabled, QPushButton#zold:disabled, QPushButton#piros:disabled { background: #111713; border-color: #1f2923; color: #55645b; }
QPushButton#navgomb { text-align: left; padding: 8px 12px; background: transparent; border-color: transparent; }
QPushButton#navgomb:hover { background: #131b16; }
QPushButton#navgomb:checked { background: #1c2e23; color: #9bdcb0; font-weight: 600; }
QPushButton#navgomb:disabled { color: #4d5b52; }
QLineEdit, QSpinBox, QDoubleSpinBox, QComboBox, QPlainTextEdit { background: #090d0b; border: 1px solid #27352c; border-radius: 6px; padding: 8px 10px; selection-background-color: #2f6b47; }
QLineEdit:focus, QSpinBox:focus, QDoubleSpinBox:focus, QComboBox:focus { border-color: #5aa877; }
QLineEdit:disabled { color: #55645b; }
QPlainTextEdit#konzol { font-family: Consolas, "DejaVu Sans Mono", monospace; font-size: 12px; padding: 12px; }
QComboBox QAbstractItemView { background: #131b16; selection-background-color: #1c2e23; }
QCheckBox { spacing: 10px; }
QCheckBox::indicator { width: 16px; height: 16px; border: 1px solid #4a5d51; border-radius: 4px; background: #090d0b; }
QCheckBox::indicator:checked { background: #56ad75; border-color: #56ad75; }
QListWidget { background: transparent; border: none; outline: 0; }
QListWidget::item { margin: 4px 0; border-radius: 8px; }
QListWidget::item:selected, QListWidget#szerverlista::item:hover { background: #17221b; }
QGroupBox { border: 1px solid #223028; border-radius: 8px; margin-top: 16px; padding: 20px 16px 16px 16px; font-weight: 600; }
QGroupBox::title { subcontrol-origin: margin; left: 14px; padding: 0 6px; color: #a9cdb4; }
QProgressBar { background: #090d0b; border: 1px solid #27352c; border-radius: 6px; height: 18px; text-align: center; }
QProgressBar::chunk { background: #35784e; border-radius: 5px; }
QTabWidget::pane { border: 1px solid #223028; border-radius: 6px; }
QTabBar::tab { background: transparent; color: #809187; padding: 8px 16px; border-bottom: 2px solid transparent; }
QTabBar::tab:selected { color: #dfe8e2; border-bottom-color: #56ad75; }
QScrollArea { background: transparent; border: none; }
QScrollBar:vertical { background: transparent; width: 10px; }
QScrollBar::handle:vertical { background: #2b3b31; border-radius: 5px; min-height: 28px; }
QScrollBar::add-line:vertical, QScrollBar::sub-line:vertical { height: 0; }
QToolTip { background: #131b16; color: #dfe8e2; border: 1px solid #2b3b31; }
"""
