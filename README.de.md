<div align="center">

# 文

[English](./README.md) | [简体中文](./README.zh-CN.md) | [繁體中文](./README.zh-TW.md) | [日本語](./README.ja.md) | Deutsch | [Français](./README.fr.md) | [Русский](./README.ru.md)

<img src="./docs/screenshot.png" alt="文 Screenshot" width="720" />

Eine minimalistische Desktop-Schreib-App auf Basis von Rust und GPUI. Konzentriere dich ganz aufs Schreiben – ohne unnötigen Ballast.

</div>

## Funktionen

- **Bücher & Kapitel** — Verwalte mehrere Bücher und Kapitel lokal als Markdown-Dateien
- **Automatisches Speichern** — 500 ms entprelltes Autosave beim Schreiben; Kapiteltitel, Text und Buchname werden beim Navigieren und Schließen des Fensters automatisch gesichert
- **Wortanzahl & Statistiken** — Live-Zählung nach Unicode-Graphem-Clustern; gespeicherte Gesamtwörter, insgesamt getippte Wörter und eine 53-Wochen-Schreib-Heatmap
- **Anpassung** — Akzentfarbe mit dynamischer heller/dunkler HSL-Papierpalette, Schriftarten und -größen für UI und Editor, Zeilenhöhe und Absatzabstand; Schieberegler zeigen nach 200 ms Ruhezeit einen Reset-Button
- **Mehrsprachig (7 Sprachen)** — Unterstützt vereinfachtes Chinesisch, traditionelles Chinesisch, Englisch, Japanisch, Deutsch, Französisch und Russisch; folgt der Systemsprache (Fallback auf Englisch) oder ist manuell wählbar
- **Vollbild-Schreiben & Immersion** — Umschalten per `F11` oder Button; Kopfzeile blendet sich nach 3 s Inaktivität automatisch aus und bei Scroll/Mausbewegung wieder ein; schwebende Scrollbar blendet nach 1 s aus; der Kapiteltitel erscheint beim Wegscrollen in der Kopfzeile; die Cursorposition bleibt beim Vollbildwechsel erhalten
- **Schreibmaschinen-Scrolling** — Die aktive Zeile wird beim Tippen oder Drücken von Enter sanft vertikal zentriert; ein Klick auf den Titel scrollt zurück nach oben
- **IME & CJK-Typografie** — Eigener mehrzeiliger Editor mit weichem Zeilenumbruch, IME-Vorauswahl-Unterstreichung, Absatzabstand, Rückgängig/Wiederholen, Maus-/Tastaturauswahl und strikter chinesischer Interpunktions-Kinsoku-Regel
- **Plattformtypische Fenstersteuerungen** — Native macOS-Ampelknöpfe, runde GNOME-Libadwaita-Schaltflächen unter Linux/FreeBSD (beachtet `gsettings` `button-layout` und `icon-theme` mit eingebetteten GTK4-Symbolic-Fallbacks und `15px`-Fensterecken) sowie klassische rechteckige Schaltflächen unter Windows
- **Lokale Speicherkompatibilität** — Vollständig kompatibel mit bestehenden Electron-Daten (`library.json`, `settings.json`, `stats.json`, `book.json`, `chapters/*.md`)

## Tech-Stack

- [Rust](https://www.rust-lang.org/) (Edition 2024, `rustc 1.100.1+`)
- [GPUI](https://gpui.rs/) `0.3.0` + `gpui_platform 0.3.0` (`wgpu`, Wayland & X11 unter Linux)
- `serde` / `serde_json`, `chrono`, `uuid`, `unicode-segmentation`, `dirs`, `anyhow`, `smallvec`

## Entwicklung

```bash
# Formatierung prüfen
cargo fmt --all -- --check

# Unit-Tests ausführen
cargo test

# Im Debug-Modus starten
cargo run

# Optimiertes Release-Binary bauen
cargo build --release
```

> **Hinweis:** Unter Linux werden Entwicklungsbibliotheken für `pkg-config`, `dbus`, `fontconfig`, `openssl`, `vulkan`, `wayland`, `xcb` und `xkbcommon` benötigt.

## Datenspeicherung

### Buchdaten

Jedes Buch liegt in dem beim Erstellen gewählten Verzeichnis:

```text
<Buchverzeichnis>/
├── book.json          # Buch-Metadaten und Kapitelliste
└── chapters/
    ├── <KapitelID>.md # Kapitelinhalt (Markdown)
    └── ...
```

### App-Daten

Gespeichert im Plattform-Konfigurationsverzeichnis (`dirs::config_dir()/wen`, mit automatischer Migration von `just-write-it`):

| Datei | Beschreibung |
|-------|--------------|
| `library.json` | Bibliotheksindex (Name, Pfad, zuletzt geöffnet) |
| `settings.json` | App-Einstellungen |
| `stats.json` | Schreibstatistiken (insgesamt getippte Wörter, Tageswerte) |

## Projektstruktur

```text
wen/
├── Cargo.toml
├── src/
│   ├── main.rs            # Einstiegspunkt, Fensteroptionen, Tastenkürzel
│   ├── app.rs             # WenApp-Zustand, Routing, Animationen, Autosave
│   ├── models.rs          # Datenstrukturen & Migration älterer Einstellungen
│   ├── storage.rs         # Lokale Dateipersistenz & Wortzählung
│   ├── theme.rs           # Dynamischer HSL-Papierpaletten-Generator
│   ├── fonts.rs           # Systemschrift-Erkennung & Font-Stack-Auflösung
│   ├── i18n.rs            # Übersetzungen für 7 Sprachen & Pluralregeln
│   ├── kinsoku.rs         # Strikte chinesische Kinsoku-Umbruchregeln
│   ├── assets.rs          # Eingebettete & systemseitige symbolische SVG-Icons
│   ├── components/        # Wiederverwendbare UI-Komponenten & Editor
│   └── pages/             # Startseite, Kapitel, Editor, Bucheinstellungen, App-Einstellungen, Statistiken
├── build/                 # App-Icons
└── docs/                  # Screenshots
```

## Lizenz

[MIT](./LICENSE)
