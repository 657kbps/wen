<div align="center">

# 文

[English](./README.md) | [简体中文](./README.zh-CN.md) | [繁體中文](./README.zh-TW.md) | [日本語](./README.ja.md) | [Deutsch](./README.de.md) | Français | [Русский](./README.ru.md)

<img src="./docs/screenshot.png" alt="Capture d’écran de 文" width="720" />

Une application d’écriture minimaliste pour ordinateur, conçue avec Rust et GPUI. Concentrez-vous sur l’écriture, sans distractions superflues.

</div>

## Fonctionnalités

- **Livres et chapitres** — Gérez plusieurs livres et chapitres enregistrés localement en fichiers Markdown
- **Sauvegarde automatique** — Enregistrement automatique avec délai de 500 ms pendant la saisie ; le titre du chapitre, le corps et le nom du livre sont sauvegardés lors de la navigation et de la fermeture de la fenêtre
- **Compteur de mots et statistiques** — Comptage en temps réel par grappes de graphèmes Unicode ; total de mots enregistrés, total de mots saisis et carte thermique d’écriture sur 53 semaines
- **Personnalisation** — Couleur de thème générant dynamiquement une palette papier HSL claire/sombre, polices et tailles de l’interface et de l’éditeur, interlignage et espacement des paragraphes ; les curseurs affichent un bouton de réinitialisation après 200 ms d’inactivité
- **Multilingue (7 langues)** — Prend en charge le chinois simplifié, le chinois traditionnel, l’anglais, le japonais, l’allemand, le français et le russe ; suit la langue du système (anglais par défaut) ou se choisit manuellement
- **Plein écran immersif** — Basculez avec `F11` ou le bouton d’en-tête ; la barre supérieure s’estompe après 3 s d’inactivité et réapparaît au défilement ou au mouvement de la souris ; la barre de défilement flottante s’estompe après 1 s ; le titre du chapitre apparaît dans l’en-tête lorsqu’il sort de l’écran ; la position du curseur est conservée lors du basculement plein écran
- **Défilement machine à écrire** — La ligne active est doucement centrée verticalement pendant la frappe ou Entrée ; un clic sur le titre ramène en haut en douceur
- **Support IME et typographie CJK** — Éditeur multiligne à retour automatique conçu sur mesure avec soulignement de pré-édition IME, espacement de paragraphes, annuler/rétablir, sélection souris/clavier et règles strictes de césure kinsoku pour la ponctuation chinoise
- **Boutons de fenêtre natifs par plateforme** — Feux tricolores natifs sur macOS, boutons circulaires GNOME Libadwaita sur Linux/FreeBSD (respectant `gsettings` `button-layout` et `icon-theme` avec icônes symboliques GTK4 intégrées en secours et coins arrondis de `15px`), et boutons rectangulaires classiques sur Windows
- **Compatibilité de stockage local** — Entièrement compatible avec les données Electron existantes (`library.json`, `settings.json`, `stats.json`, `book.json` et `chapters/*.md`)

## Stack technique

- [Rust](https://www.rust-lang.org/) (Edition 2024, `rustc 1.100.1+`)
- [GPUI](https://gpui.rs/) `0.3.0` + `gpui_platform 0.3.0` (`wgpu`, Wayland & X11 sous Linux)
- `serde` / `serde_json`, `chrono`, `uuid`, `unicode-segmentation`, `dirs`, `anyhow`, `smallvec`

## Développement

```bash
# Vérifier le formatage
cargo fmt --all -- --check

# Lancer les tests unitaires
cargo test

# Exécuter en mode debug
cargo run

# Compiler le binaire release optimisé
cargo build --release
```

> **Remarque :** Sous Linux, les bibliothèques de développement `pkg-config`, `dbus`, `fontconfig`, `openssl`, `vulkan`, `wayland`, `xcb` et `xkbcommon` sont nécessaires.

## Stockage des données

### Données des livres

Chaque livre se trouve dans le dossier choisi lors de sa création :

```text
<dossier-du-livre>/
├── book.json          # Métadonnées du livre et liste des chapitres
└── chapters/
    ├── <idChapitre>.md # Contenu du chapitre (Markdown)
    └── ...
```

### Données de l’application

Stockées dans le répertoire de configuration du système (`dirs::config_dir()/wen`, avec migration automatique depuis `just-write-it`) :

| Fichier | Description |
|---------|-------------|
| `library.json` | Index de la bibliothèque (nom, chemin, dernière ouverture) |
| `settings.json` | Paramètres de l’application |
| `stats.json` | Statistiques d’écriture (total de mots saisis, compteurs quotidiens) |

## Structure du projet

```text
wen/
├── Cargo.toml
├── src/
│   ├── main.rs            # Point d’entrée, options de fenêtre, raccourcis clavier
│   ├── app.rs             # État WenApp, routage, animations, sauvegarde automatique
│   ├── models.rs          # Structures de données et migration des anciens paramètres
│   ├── storage.rs         # Persistance locale et comptage de mots
│   ├── theme.rs           # Générateur dynamique de palette papier HSL
│   ├── fonts.rs           # Découverte des polices système et résolution
│   ├── i18n.rs            # Traductions (7 langues) et règles de pluriel
│   ├── kinsoku.rs         # Règles strictes de césure kinsoku pour la ponctuation chinoise
│   ├── assets.rs          # Icônes SVG symboliques intégrées et système
│   ├── components/        # Composants UI réutilisables et éditeur multiligne
│   └── pages/             # Accueil, Chapitres, Éditeur, Paramètres du livre, Paramètres, Statistiques
├── build/                 # Icônes de l’application
└── docs/                  # Captures d’écran
```

## Licence

[MIT](./LICENSE)
