## [1.2.1](https://github.com/d0kur0/koe/compare/v1.2.0...v1.2.1) (2027-01-01)

### Bug Fixes

* **ci:** retry flaky hdiutil when packaging macOS images ([4f88416](https://github.com/d0kur0/koe/commit/4f8841689515073b8079fba167a6efe807d3ba54))
* **macos:** render overlay with alpha above the Dock ([e5ccd29](https://github.com/d0kur0/koe/commit/e5ccd291f4a1937a9c02388b5a899660968b57a5))


### Что скачать

| Система | Какой файл выбрать |
| :--- | :--- |
| macOS — Apple Silicon (M1 / M2 / M3 / M4, с 2020 года) (.dmg) | [Koe-1.2.1-macos-arm64.dmg](https://github.com/d0kur0/koe/releases/download/v1.2.1/Koe-1.2.1-macos-arm64.dmg) |
| macOS — Intel (старые Mac до 2020 года) (.dmg) | [Koe-1.2.1-macos-x64.dmg](https://github.com/d0kur0/koe/releases/download/v1.2.1/Koe-1.2.1-macos-x64.dmg) |
| Windows 10 / 11 (64-bit, установщик .exe) | [Koe-1.2.1-windows-x64-setup.exe](https://github.com/d0kur0/koe/releases/download/v1.2.1/Koe-1.2.1-windows-x64-setup.exe) |
| Windows 10 / 11 (64-bit, портативный архив .zip) | [Koe-1.2.1-windows-x64.zip](https://github.com/d0kur0/koe/releases/download/v1.2.1/Koe-1.2.1-windows-x64.zip) |
| Linux — Ubuntu / Debian / Mint (x64, .deb) | [Koe-1.2.1-linux-x64.deb](https://github.com/d0kur0/koe/releases/download/v1.2.1/Koe-1.2.1-linux-x64.deb) |
| Linux — универсальный архив (x64, .tar.gz) | [Koe-1.2.1-linux-x64.tar.gz](https://github.com/d0kur0/koe/releases/download/v1.2.1/Koe-1.2.1-linux-x64.tar.gz) |
| Linux — универсальный архив (ARM64, .tar.gz) | [Koe-1.2.1-linux-arm64.tar.gz](https://github.com/d0kur0/koe/releases/download/v1.2.1/Koe-1.2.1-linux-arm64.tar.gz) |

**Как узнать, какой у вас Mac** — откройте  → «Об этом Mac». Для чипа Apple выберите arm64, для процессора Intel — x64.

Перед установкой сверьте SHA-256 файла с [SHA256SUMS.txt](https://github.com/d0kur0/koe/releases/download/v1.2.1/SHA256SUMS.txt).

### Первый запуск на macOS

Откройте DMG и перетащите Koe.app в «Программы». Приложение подписано ad-hoc без notarization. Если macOS блокирует проверенную копию, снимите карантин в Терминале.

```sh
xattr -dr com.apple.quarantine /Applications/Koe.app
```

Если прав недостаточно, повторите команду с sudo. При вводе пароля символы не отображаются.

```sh
sudo xattr -dr com.apple.quarantine /Applications/Koe.app
```

В системных настройках разрешите Koe доступ к микрофону («Микрофон») и «Универсальный доступ» (Accessibility).

### Первый запуск на Windows

Установщик добавляет koe-ctl в PATH пользователя. Откройте новый терминал. У Koe нет сертификата издателя. Для проверенного файла в SmartScreen выберите «Подробнее» → «Выполнить в любом случае».

### Запуск на Linux

Установите .deb через sudo apt install ./Koe-1.2.1-linux-x64.deb или распакуйте .tar.gz и запустите ./koe. Нужны AppIndicator и libxkbcommon-x11-0. В Wayland привяжите `koe-ctl trigger toggle` к системному сочетанию клавиш.

## [1.2.0](https://github.com/d0kur0/koe/compare/v1.1.0...v1.2.0) (2026-12-30)

### Features

* **app:** migrate settings to Native Shell and fix hotkey capture ([1f6b729](https://github.com/d0kur0/koe/commit/1f6b729c545e8a1f6d8ee1b9c2ced8d4d6731fdb))
* **polish:** manage local GGUF editing and retry failed dictation from the pill ([e7f269f](https://github.com/d0kur0/koe/commit/e7f269f074def55e5481feff4017dc85ef307463))

### Bug Fixes

* **macos:** use AppKit BOOL values for overlay window flags ([07f3235](https://github.com/d0kur0/koe/commit/07f323557da9ff86c3d518afeb3177fa72169f33))


### Что скачать

| Система | Какой файл выбрать |
| :--- | :--- |
| macOS — Apple Silicon (M1 / M2 / M3 / M4, с 2020 года) (.dmg) | [Koe-1.2.0-macos-arm64.dmg](https://github.com/d0kur0/koe/releases/download/v1.2.0/Koe-1.2.0-macos-arm64.dmg) |
| macOS — Intel (старые Mac до 2020 года) (.dmg) | [Koe-1.2.0-macos-x64.dmg](https://github.com/d0kur0/koe/releases/download/v1.2.0/Koe-1.2.0-macos-x64.dmg) |
| Windows 10 / 11 (64-bit, установщик .exe) | [Koe-1.2.0-windows-x64-setup.exe](https://github.com/d0kur0/koe/releases/download/v1.2.0/Koe-1.2.0-windows-x64-setup.exe) |
| Windows 10 / 11 (64-bit, портативный архив .zip) | [Koe-1.2.0-windows-x64.zip](https://github.com/d0kur0/koe/releases/download/v1.2.0/Koe-1.2.0-windows-x64.zip) |
| Linux — Ubuntu / Debian / Mint (x64, .deb) | [Koe-1.2.0-linux-x64.deb](https://github.com/d0kur0/koe/releases/download/v1.2.0/Koe-1.2.0-linux-x64.deb) |
| Linux — универсальный архив (x64, .tar.gz) | [Koe-1.2.0-linux-x64.tar.gz](https://github.com/d0kur0/koe/releases/download/v1.2.0/Koe-1.2.0-linux-x64.tar.gz) |
| Linux — универсальный архив (ARM64, .tar.gz) | [Koe-1.2.0-linux-arm64.tar.gz](https://github.com/d0kur0/koe/releases/download/v1.2.0/Koe-1.2.0-linux-arm64.tar.gz) |

**Как узнать, какой у вас Mac** — откройте  → «Об этом Mac». Для чипа Apple выберите arm64, для процессора Intel — x64.

Перед установкой сверьте SHA-256 файла с [SHA256SUMS.txt](https://github.com/d0kur0/koe/releases/download/v1.2.0/SHA256SUMS.txt).

### Первый запуск на macOS

Откройте DMG и перетащите Koe.app в «Программы». Приложение подписано ad-hoc без notarization. Если macOS блокирует проверенную копию, снимите карантин в Терминале.

```sh
xattr -dr com.apple.quarantine /Applications/Koe.app
```

Если прав недостаточно, повторите команду с sudo. При вводе пароля символы не отображаются.

```sh
sudo xattr -dr com.apple.quarantine /Applications/Koe.app
```

В системных настройках разрешите Koe доступ к микрофону («Микрофон») и «Универсальный доступ» (Accessibility).

### Первый запуск на Windows

Установщик добавляет koe-ctl в PATH пользователя. Откройте новый терминал. У Koe нет сертификата издателя. Для проверенного файла в SmartScreen выберите «Подробнее» → «Выполнить в любом случае».

### Запуск на Linux

Установите .deb через sudo apt install ./Koe-1.2.0-linux-x64.deb или распакуйте .tar.gz и запустите ./koe. Нужны AppIndicator и libxkbcommon-x11-0. В Wayland привяжите `koe-ctl trigger toggle` к системному сочетанию клавиш.

## [1.1.0](https://github.com/d0kur0/koe/compare/v1.0.0...v1.1.0) (2026-12-30)

### Features

* **server:** add built-in OpenAI-compatible transcription API and polish tray autostart ([84088ca](https://github.com/d0kur0/koe/commit/84088cae332b1e3ca053b4950b70c300161f0a0b))


### Что скачать

| Система | Какой файл выбрать |
| :--- | :--- |
| macOS — Apple Silicon (M1 / M2 / M3 / M4, с 2020 года) (.dmg) | [Koe-1.1.0-macos-arm64.dmg](https://github.com/d0kur0/koe/releases/download/v1.1.0/Koe-1.1.0-macos-arm64.dmg) |
| macOS — Intel (старые Mac до 2020 года) (.dmg) | [Koe-1.1.0-macos-x64.dmg](https://github.com/d0kur0/koe/releases/download/v1.1.0/Koe-1.1.0-macos-x64.dmg) |
| Windows 10 / 11 (64-bit, установщик .exe) | [Koe-1.1.0-windows-x64-setup.exe](https://github.com/d0kur0/koe/releases/download/v1.1.0/Koe-1.1.0-windows-x64-setup.exe) |
| Windows 10 / 11 (64-bit, портативный архив .zip) | [Koe-1.1.0-windows-x64.zip](https://github.com/d0kur0/koe/releases/download/v1.1.0/Koe-1.1.0-windows-x64.zip) |
| Linux — Ubuntu / Debian / Mint (x64, .deb) | [Koe-1.1.0-linux-x64.deb](https://github.com/d0kur0/koe/releases/download/v1.1.0/Koe-1.1.0-linux-x64.deb) |
| Linux — универсальный архив (x64, .tar.gz) | [Koe-1.1.0-linux-x64.tar.gz](https://github.com/d0kur0/koe/releases/download/v1.1.0/Koe-1.1.0-linux-x64.tar.gz) |
| Linux — универсальный архив (ARM64, .tar.gz) | [Koe-1.1.0-linux-arm64.tar.gz](https://github.com/d0kur0/koe/releases/download/v1.1.0/Koe-1.1.0-linux-arm64.tar.gz) |

**Как узнать, какой у вас Mac** — откройте  → «Об этом Mac». Для чипа Apple выберите arm64, для процессора Intel — x64.

Перед установкой сверьте SHA-256 файла с [SHA256SUMS.txt](https://github.com/d0kur0/koe/releases/download/v1.1.0/SHA256SUMS.txt).

### Первый запуск на macOS

Откройте DMG и перетащите Koe.app в «Программы». Приложение подписано ad-hoc без notarization. Если macOS блокирует проверенную копию, снимите карантин в Терминале.

```sh
xattr -dr com.apple.quarantine /Applications/Koe.app
```

Если прав недостаточно, повторите команду с sudo. При вводе пароля символы не отображаются.

```sh
sudo xattr -dr com.apple.quarantine /Applications/Koe.app
```

В системных настройках разрешите Koe доступ к микрофону («Микрофон») и «Универсальный доступ» (Accessibility).

### Первый запуск на Windows

Установщик добавляет koe-ctl в PATH пользователя. Откройте новый терминал. У Koe нет сертификата издателя. Для проверенного файла в SmartScreen выберите «Подробнее» → «Выполнить в любом случае».

### Запуск на Linux

Установите .deb через sudo apt install ./Koe-1.1.0-linux-x64.deb или распакуйте .tar.gz и запустите ./koe. Нужны AppIndicator и libxkbcommon-x11-0. В Wayland привяжите `koe-ctl trigger toggle` к системному сочетанию клавиш.

## 1.0.0 (2026-12-30)

### Features

* Koe desktop app and AI-first CLI ([1350aa9](https://github.com/d0kur0/koe/commit/1350aa963b0eb6148493244dc57e853d4d70ecca))

### Bug Fixes

* **asr:** avoid usize underflow in aarch64 i8mm kernel column offset ([b9c5663](https://github.com/d0kur0/koe/commit/b9c5663d7fb842166ff1421887bc23299b96c4cb))


### Что скачать

| Система | Какой файл выбрать |
| :--- | :--- |
| macOS — Apple Silicon (M1 / M2 / M3 / M4, с 2020 года) (.dmg) | [Koe-1.0.0-macos-arm64.dmg](https://github.com/d0kur0/koe/releases/download/v1.0.0/Koe-1.0.0-macos-arm64.dmg) |
| macOS — Intel (старые Mac до 2020 года) (.dmg) | [Koe-1.0.0-macos-x64.dmg](https://github.com/d0kur0/koe/releases/download/v1.0.0/Koe-1.0.0-macos-x64.dmg) |
| Windows 10 / 11 (64-bit, установщик .exe) | [Koe-1.0.0-windows-x64-setup.exe](https://github.com/d0kur0/koe/releases/download/v1.0.0/Koe-1.0.0-windows-x64-setup.exe) |
| Windows 10 / 11 (64-bit, портативный архив .zip) | [Koe-1.0.0-windows-x64.zip](https://github.com/d0kur0/koe/releases/download/v1.0.0/Koe-1.0.0-windows-x64.zip) |
| Linux — Ubuntu / Debian / Mint (x64, .deb) | [Koe-1.0.0-linux-x64.deb](https://github.com/d0kur0/koe/releases/download/v1.0.0/Koe-1.0.0-linux-x64.deb) |
| Linux — универсальный архив (x64, .tar.gz) | [Koe-1.0.0-linux-x64.tar.gz](https://github.com/d0kur0/koe/releases/download/v1.0.0/Koe-1.0.0-linux-x64.tar.gz) |
| Linux — универсальный архив (ARM64, .tar.gz) | [Koe-1.0.0-linux-arm64.tar.gz](https://github.com/d0kur0/koe/releases/download/v1.0.0/Koe-1.0.0-linux-arm64.tar.gz) |

**Как узнать, какой у вас Mac** — откройте  → «Об этом Mac». Для чипа Apple выберите arm64, для процессора Intel — x64.

Перед установкой сверьте SHA-256 файла с [SHA256SUMS.txt](https://github.com/d0kur0/koe/releases/download/v1.0.0/SHA256SUMS.txt).

### Первый запуск на macOS

Откройте DMG и перетащите Koe.app в «Программы». Приложение подписано ad-hoc без notarization. Если macOS блокирует проверенную копию, снимите карантин в Терминале.

```sh
xattr -dr com.apple.quarantine /Applications/Koe.app
```

Если прав недостаточно, повторите команду с sudo. При вводе пароля символы не отображаются.

```sh
sudo xattr -dr com.apple.quarantine /Applications/Koe.app
```

В системных настройках разрешите Koe доступ к микрофону («Микрофон») и «Универсальный доступ» (Accessibility).

### Первый запуск на Windows

Установщик добавляет koe-ctl в PATH пользователя. Откройте новый терминал. У Koe нет сертификата издателя. Для проверенного файла в SmartScreen выберите «Подробнее» → «Выполнить в любом случае».

### Запуск на Linux

Установите .deb через sudo apt install ./Koe-1.0.0-linux-x64.deb или распакуйте .tar.gz и запустите ./koe. Нужны AppIndicator и libxkbcommon-x11-0. В Wayland привяжите `koe-ctl trigger toggle` к системному сочетанию клавиш.
