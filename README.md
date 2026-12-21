# LuxNotes

Ein Markdown-Reader in Rust: Dokumente **gerendert**, als **Klartext** oder als
**Quelltext** lesen, mit Bildern, Darkmode und Export nach **PDF**, **HTML** und
**TXT**.

```
luxnotes                     Startet die GUI
luxnotes notiz.md            Öffnet eine Datei in der GUI
```

---

## Funktionen

| Bereich      | Details |
|:-------------|:--------|
| **Lesen**    | Gerenderte Ansicht (Überschriften, fett/kursiv, `Code`, ~~durchgestrichen~~, Links, Aufzählungen, nummerierte Listen, Tasklisten, Tabellen, Zitate, Fußnoten, Trennlinien) |
| **Klartext** | Sauber umgebrochener Klartext, Listen und Tabellen als ASCII |
| **Quelltext**| Das unveränderte Markdown |
| **Bilder**   | Relativ zur `.md`-Datei aufgelöst, skaliert, in PDF/HTML eingebettet (PNG, JPEG, GIF, WebP, BMP) |
| **Darkmode** | Umschaltbar (Strg+Shift+D), volles Licht-/Dunkel-Design |
| **Export**   | PDF (A4, automatischer Umbruch, Seitenwechsel, anklickbare Links), HTML (eigenständige Datei mit eingebetteten Bildern, Light & Dark), TXT |
| **Navigation** | Inhaltsverzeichnis aus den Überschriften mit Klick-Sprung |
| **Zoom**     | Stufenlos 0,6×–2,5× |
| **Extras**   | Drag & Drop von `.md`-Dateien, Wort-/Zeichenzahl, Klick auf Links |

### Tastaturkürzel

| Kürzel | Funktion |
|:-------|:---------|
| `Strg+O` | Datei öffnen |
| `Strg+S` | Exportieren (Standardformat) |
| `Strg+1` / `Strg+2` / `Strg+3` | Gerendert / Klartext / Quelltext |
| `Strg+T` | Inhaltsverzeichnis ein-/ausblenden |
| `Strg+Shift+D` | Darkmode umschalten |
| `Strg+,` | Einstellungen |
| `Strg+H` | Tastaturkürzel anzeigen |
| `Strg++` / `Strg+-` / `Strg+0` | Zoom vergrößern / verkleinern / zurücksetzen |

---

## Einstellungen

Der Einstellungsdialog (Zahnrad-Symbol oder `Strg+,`) gliedert sich in drei
Bereiche; alles wird in `%APPDATA%\LuxNotes\settings.txt` gespeichert.

**Sprache & Theme** — Deutsch/Englisch/Spanisch, Design Dunkel/Hell/System,
Inhaltsverzeichnis beim Start.

**Dokument & Lesen** — Schriftgröße, Zeilenabstand, Seitenbreite des
Dokuments, Bilder ein-/ausblenden.

**Export** — Standardformat für `Strg+S`, Zielordner (oder neben der
Markdown-Datei), HTML-Design, Bilder einbetten, PDF-Seitenformat (A4/Letter)
und Rand.

---

## Updates

Die Anwendung kann sich selbst aktualisieren. Der Check liest
`https://api.github.com/repos/luxsy-tech/LuxNotes/releases/latest` und
vergleicht das Tag mit der laufenden Version.

1. **Nach Updates suchen** im Einstellungsdialog (`Info & Updates`).
2. Ist eine neuere Version da, erscheinen Release-Titel, Versionsnotizen und
   die Schaltflächen **Release-Seite öffnen** und **Jetzt installieren**.
3. **Jetzt installieren** lädt die `luxnotes.exe` aus dem Release, legt sie
   neben die laufende Installation und startet ein kleines Skript, das nach
   dem Beenden der Anwendung die Datei austauscht und sie neu startet.

Fällt kein passendes Asset im Release, bleibt der Installieren-Knopf gesperrt
und verweist auf die Release-Seite. Gibt es noch kein Release, meldet der
Check das verständlich, statt still zu scheitern.

Neue Version veröffentlichen:

```bash
# Version in Cargo.toml erhöhen, dann:
cargo build --release
git commit -am "v1.2.0" && git push
gh release create v1.2.0 target/release/luxnotes.exe \
   --title "LuxNotes 1.2.0" --notes "Änderungen …"
```

---

## Kommandozeile

Die Exporte laufen auch komplett ohne GUI — praktisch für Stapelverarbeitung
oder Build-Pipelines. Die Anwendung ist als Windows-GUI-Programm gebaut, das
**kein Konsolenfenster** öffnet; wird sie aus einem Terminal gestartet, hängt
sie sich an dessen Konsolenfenster an, sodass die Ausgabe wie gewohnt sichtbar
bleibt.

```bash
# alle drei Formate neben die Quelldatei schreiben
luxnotes export notiz.md --all

# nur PDF in einen Ordner
luxnotes export notiz.md --pdf -o build/

# HTML mit erzwungenem Dark-Design, Bildern als Base64 eingebettet
luxnotes export notiz.md --html --dark -o build/notiz.html

# Klartext auf die Konsole
luxnotes render notiz.md
```

| Option | Bedeutung |
|:-------|:----------|
| `--pdf` / `--html` / `--txt` | einzelne Formate (Standard: alle) |
| `--all` | alle Formate |
| `-o, --out <pfad>` | Zieldatei (bei einem Format) oder Zielordner |
| `--dark` / `--light` | Design des HTML-Exports erzwingen (Standard: Systemeinstellung) |
| `--no-embed` | Bilder im HTML als Links lassen statt einzubetten |

---

## Installer (Windows)

Das ausgelieferte Artefakt ist ein Installer, keine lose Binary. Er legt
LuxNotes im Programmordner ab, legt Einträge im Startmenü an, registriert
Markdown-Dateien (`*.md`, `*.markdown`, `*.mdown`) für „Öffnen mit" und bringt
einen Deinstaller mit. Die Installationssprache folgt dem System (Deutsch,
Englisch, Spanisch).

```bash
cargo build --release
ISCC installer\setup.iss      # nach Inno Setup 6, https://jrsoftware.org/isinfo.php
# -> dist/LuxNotes-Setup-<version>.exe
```

Silent-Installation für Verteilungsskripte:

```
LuxNotes_Setup_1.3.2.exe /VERYSILENT /NORESTART /TASKS=associate
```

**Namenskonvention der Release-Assets:** GitHub listet Assets nach Namen
sortiert, und ältere Clients (bis 1.3.1) nehmen für die Selbstaktualisierung
das *erste* `.exe`-Asset. Deshalb muss die Anwendungs-Binary **vor** dem
Installer einsortieren: sie heißt `LuxNotes.exe` und der Installer
`LuxNotes_Setup_<version>.exe` (`.` < `_`). Beibehalten, sonst ersetzt ein
Update die installierte App durch den Installer.

## Bauen

Voraussetzungen: [Rust](https://rustup.rs) (1.80+).

```bash
cargo build --release        # Binary in target/release/luxnotes(.exe)
cargo run -- samples/demo.md # Beispiel öffnen
```

Es sind keine externen Tools nötig. Das Programm sucht seine Schriften in
einem `fonts/`-Ordner neben der Binary und danach im System-Fontverzeichnis
(Windows: `C:\Windows\Fonts`, Linux: `/usr/share/fonts`, macOS:
`/System/Library/Fonts`). Fehlt eine Variante, wird auf die nächstliegende
zurückgegriffen.

### Rendering-Backend

Die GUI startet mit **wgpu** (Direct3D 12 auf Windows, Vulkan auf Linux, Metal
auf macOS) und fällt bei Bedarf auf einen Software-Rasterizer (WARP) zurück —
sie läuft damit auch auf VMs und Servern ohne Grafiktreiber. Ist wgpu nicht
verfügbar, wird automatisch **glow** (OpenGL) versucht.

---

## Sicherheit

Abhängigkeiten, geprüfte CVEs und deren Bewertung stehen in
[SECURITY.md](SECURITY.md). Kurzfassung: im ausgelieferten Windows-Build ist
keine bekannte Schwachstelle aktiv; `lopdf` (Stack-Overflow-CVE) ist durch das
`printpdf`-Upgrade 0.7 → 0.14 gefixt.

---

## Design & Icon

LuxNotes folgt dem **Luxbox-Designsystem** der Geschwisterprojekte (Luxbox,
LuxPic) — nicht nur in den Farben, sondern auch in den Bausteinen: `.toolbar`
mit `.tbtn`-Schaltflächen und hauchdünnen `.group-sep`-Trennern, `.statusbar`,
`.toast`-Meldungen unten rechts, `.kbd`-Chips für Tastaturkürzel und
`.empty-card` für Dialoge. Das Dokument schwebt als „Seite" auf einer
arretierten Arbeitsfläche mit Punktraster (`--canvas-bg`).

```
--bg #131418   --panel #1b1d23   --panel-2 #24262d   --border #2e313a
--canvas-bg #0e0f13
--text #e9ebef --text-dim #9aa1ab
--accent #722ec5  --accent-strong #9a63e8  --orange #f2a541
```

Referenz ist `LuxPic/src/styles.css`. Werkzeugleisten-Icons werden gezeichnet
(Mond, Mondsichel, Menü, Auslassungspunkte) statt gesetzt, damit sie nicht von
der Schriftabdeckung des Systems abhängen.

Das Icon ist als Vektor in `assets/icon.svg` hinterlegt (gleiche Bauweise wie
`LuxPic/src-tauri/icons/icon.svg`) und wird daraus erzeugt:

```bash
cargo run --example make_icon     # schreibt assets/icon.png + assets/icon.ico
```

`build.rs` bettet die `.ico` mit Versionsmetadaten in die Windows-Executable
ein, sodass Explorer und Taskbar das Icon zeigen. Fensterleiste und Programm
nutzen dieselbe Grafik.

---

## Sprachen

Deutsch, Englisch und Spanisch — wie in `LuxPic/src/i18n.tsx` als
abgeschlossene Menge (`Lang = de | en | es`), sodass jeder Oberflächenschlüssel
alle drei Sprachen vorhalten muss. Die Auswahl liegt in
`%APPDATA%\LuxNotes\settings.txt`, wird aber auch ohne Eintrag automatisch aus
der Systemsprache abgeleitet (`detect_lang`). Umschalten über die
Sprachauswahl in der Werkzeugleiste.

---

## Projektstruktur

```
build.rs           Windows-Ressourcen (Icon, Versionsinfo) einbetten
assets/
  icon.svg         Vektorquelle des Anwendungsicons
  icon.png         1024x1024 Master (auch fuer das Fenster-Icon)
  icon.ico         Windows-Icon (16..256 px)
examples/
  make_icon.rs     erzeugt icon.png + icon.ico aus icon.svg
src/
  main.rs          CLI + GUI-Start (Renderer-Auswahl, Konsolenanbindung)
  app.rs           eframe/egui-Anwendung: Toolbar, Canvas, Statusleiste, Toast
  i18n.rs          Sprachen de/en/es mit Systemsprach-Erkennung
  render.rs        Markdown-AST -> egui-Widgets (Theme, Bilder, Link-Hit-Test)
  fonts.rs         Systemschriftsuche für GUI und PDF
  markdown/
    ast.rs         Eigene, gebaute Markdown-Baumstruktur
    parse.rs       pulldown-cmark-Events -> AST
  export/
    pdf.rs         Eigenes Layout-Engine auf printpdf (Umbruch, Paginierung)
    html.rs        Eigenständiges HTML mit CSS und eingebetteten Bildern
    text.rs        Sauberer Klartext mit ASCII-Tabellen
samples/
  demo.md          Alle unterstützten Markdown-Features
  assets/          Beispieldateien für die Bildanzeige
```

Alle Ansichten und Exporte arbeiten auf **derselben** AST
(`markdown::ast::Document`), damit Bildschirm und Dateien immer übereinstimmen.

### PDF-Details

* A4, 20 mm Rand, automatischer Zeilenumbruch und Seitenwechsel
* Überschriften mit Trennlinie, Zitate mit Akzentbalken, Codeblöcke mit
  Hintergrund und Monospace-Schrift
* Tabellen mit fester Spaltenbreite, Ausrichtung und Kopfzeilenlinie
* Bilder werden auf 200 dpi heruntergerechnet und als JPEG eingebettet
  (hält die Datei klein), Transparenz wird auf Weiß abgeflacht
* Links werden blau/unterstrichen gesetzt **und** als PDF-Annotation
  anklickbar hinterlegt
* Schriften werden beim Export auf die tatsächlich verwendeten Zeichen
  reduziert (Subsetting)

---

## Markdown-Unterstützung

Überschriften, Absätze, fett/kursiv/durchgestrichen, Inline-Code,
Codeblöcke mit Sprachangabe, Links, Bilder, Aufzählungen (verschachtelt),
nummerierte Listen, Tasklisten, Tabellen mit Ausrichtung, Blockzitate
(verschachtelt), Trennlinien, Fußnoten, Definitionstabellen sowie rohes HTML.

## Lizenz

Frei verwendbar.
