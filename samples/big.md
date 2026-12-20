# LuxNotes Handbuch

Ein **Markdown-Reader** in Rust mit sauberer Darstellung, Klartextansicht,
Bildunterstützung, Darkmode und Export nach *PDF*, *HTML* und *TXT*.

> **Tipp:** Alles, was in diesem Dokument vorkommt, wird von allen Ausgaben
> (Bildschirm, PDF, HTML, Klartext) unterstützt — so kannst du die Qualität
> der Konvertierung direkt vergleichen.

## Textauszeichnung

Hier stehen **fett**, *kursiv*, ***beides***, ~~durchgestrichen~~ und
`inline code` in einem Fließtext. Umlaute und Sonderzeichen funktionieren
selbstverständlich: ÄÖÜ äöü ß — „Anführungszeichen“, Pfeile → ← ↑ ↓.

Ein Link zu [rust-lang.org](https://www.rust-lang.org "Rust Programmiersprache")
und ein zweiter mit Klartextziel: <https://docs.rs>.

### Aufzählungen

- Erster Punkt
- Zweiter Punkt mit `Code`
  - verschachtelt tiefer
  - noch tiefer
- Dritter Punkt

1. Nummerierter Eintrag
2. Noch einer
3. Und ein dritter

### Taskliste

- [x] Markdown parsen
- [x] Bilder darstellen
- [ ] Noch offen

## Code

```rust
fn main() {
    let doc = luxnotes::parse("# Hallo");
    println!("{} Wörter", doc.word_count());
}
```

```json
{
  "name": "LuxNotes",
  "version": "1.0.0",
  "features": ["pdf", "html", "txt", "darkmode"]
}
```

## Bilder

Bilder werden relativ zur Markdown-Datei aufgelöst, skaliert und in PDF
bzw. HTML eingebettet.

![Ein Hero-Bild](assets/hero.jpg)

*Abb. 1 — relativ referenziert (`assets/hero.jpg`)*

![Ein Detailbild](assets/detail.jpg "Detailansicht")

*Abb. 2 — zweites Bild*

## Tabelle

| Format | Erweiterung | Bilder | Darkmode | Bemerkung            |
|:-------|:-----------:|:------:|:--------:|:---------------------|
| PDF    | `.pdf`      | ja     | n/a      | A4, Umbruch, Links   |
| HTML   | `.html`     | ja     | ja       | eigenständige Datei  |
| Text   | `.txt`      | alt    | n/a      | reiner Klartext      |

## Zitate und Trennlinien

> Erste Ebene des Zitats.
>
> > Zweite Ebene — verschachtelte Zitate werden ebenfalls gerendert.
>
> Zurück auf der ersten Ebene.

---

## Fußnoten und Sonderfälle

Das hier ist eine Fußnote[^1] und hier eine zweite[^note].

[^1]: Die erste Fußnote erklärt etwas Wichtiges.

[^note]: Fußnoten können auch ganze Absätze enthalten und werden am Dokumentende
    aufgelistet.

| Unsortierte Tabelle | Ohne Ausrichtung |
| --- | --- |
| A | B |

Ein langer Absatz zum Testen des Umbruchs: Lorem ipsum dolor sit amet,
consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et
dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation
ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor
in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla
pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui
officia deserunt mollit anim id est laborum.

### Fünfte Ebene

Ein letzter Satz mit Sonderzeichen: ½ × ÷ ≈ ≠ ≤ ≥ § ¶ © ® ™ € £ ¥.
# LuxNotes Handbuch

Ein **Markdown-Reader** in Rust mit sauberer Darstellung, Klartextansicht,
Bildunterstützung, Darkmode und Export nach *PDF*, *HTML* und *TXT*.

> **Tipp:** Alles, was in diesem Dokument vorkommt, wird von allen Ausgaben
> (Bildschirm, PDF, HTML, Klartext) unterstützt — so kannst du die Qualität
> der Konvertierung direkt vergleichen.

## Textauszeichnung

Hier stehen **fett**, *kursiv*, ***beides***, ~~durchgestrichen~~ und
`inline code` in einem Fließtext. Umlaute und Sonderzeichen funktionieren
selbstverständlich: ÄÖÜ äöü ß — „Anführungszeichen“, Pfeile → ← ↑ ↓.

Ein Link zu [rust-lang.org](https://www.rust-lang.org "Rust Programmiersprache")
und ein zweiter mit Klartextziel: <https://docs.rs>.

### Aufzählungen

- Erster Punkt
- Zweiter Punkt mit `Code`
  - verschachtelt tiefer
  - noch tiefer
- Dritter Punkt

1. Nummerierter Eintrag
2. Noch einer
3. Und ein dritter

### Taskliste

- [x] Markdown parsen
- [x] Bilder darstellen
- [ ] Noch offen

## Code

```rust
fn main() {
    let doc = luxnotes::parse("# Hallo");
    println!("{} Wörter", doc.word_count());
}
```

```json
{
  "name": "LuxNotes",
  "version": "1.0.0",
  "features": ["pdf", "html", "txt", "darkmode"]
}
```

## Bilder

Bilder werden relativ zur Markdown-Datei aufgelöst, skaliert und in PDF
bzw. HTML eingebettet.

![Ein Hero-Bild](assets/hero.jpg)

*Abb. 1 — relativ referenziert (`assets/hero.jpg`)*

![Ein Detailbild](assets/detail.jpg "Detailansicht")

*Abb. 2 — zweites Bild*

## Tabelle

| Format | Erweiterung | Bilder | Darkmode | Bemerkung            |
|:-------|:-----------:|:------:|:--------:|:---------------------|
| PDF    | `.pdf`      | ja     | n/a      | A4, Umbruch, Links   |
| HTML   | `.html`     | ja     | ja       | eigenständige Datei  |
| Text   | `.txt`      | alt    | n/a      | reiner Klartext      |

## Zitate und Trennlinien

> Erste Ebene des Zitats.
>
> > Zweite Ebene — verschachtelte Zitate werden ebenfalls gerendert.
>
> Zurück auf der ersten Ebene.

---

## Fußnoten und Sonderfälle

Das hier ist eine Fußnote[^1] und hier eine zweite[^note].

[^1]: Die erste Fußnote erklärt etwas Wichtiges.

[^note]: Fußnoten können auch ganze Absätze enthalten und werden am Dokumentende
    aufgelistet.

| Unsortierte Tabelle | Ohne Ausrichtung |
| --- | --- |
| A | B |

Ein langer Absatz zum Testen des Umbruchs: Lorem ipsum dolor sit amet,
consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et
dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation
ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor
in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla
pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui
officia deserunt mollit anim id est laborum.

### Fünfte Ebene

Ein letzter Satz mit Sonderzeichen: ½ × ÷ ≈ ≠ ≤ ≥ § ¶ © ® ™ € £ ¥.
# LuxNotes Handbuch

Ein **Markdown-Reader** in Rust mit sauberer Darstellung, Klartextansicht,
Bildunterstützung, Darkmode und Export nach *PDF*, *HTML* und *TXT*.

> **Tipp:** Alles, was in diesem Dokument vorkommt, wird von allen Ausgaben
> (Bildschirm, PDF, HTML, Klartext) unterstützt — so kannst du die Qualität
> der Konvertierung direkt vergleichen.

## Textauszeichnung

Hier stehen **fett**, *kursiv*, ***beides***, ~~durchgestrichen~~ und
`inline code` in einem Fließtext. Umlaute und Sonderzeichen funktionieren
selbstverständlich: ÄÖÜ äöü ß — „Anführungszeichen“, Pfeile → ← ↑ ↓.

Ein Link zu [rust-lang.org](https://www.rust-lang.org "Rust Programmiersprache")
und ein zweiter mit Klartextziel: <https://docs.rs>.

### Aufzählungen

- Erster Punkt
- Zweiter Punkt mit `Code`
  - verschachtelt tiefer
  - noch tiefer
- Dritter Punkt

1. Nummerierter Eintrag
2. Noch einer
3. Und ein dritter

### Taskliste

- [x] Markdown parsen
- [x] Bilder darstellen
- [ ] Noch offen

## Code

```rust
fn main() {
    let doc = luxnotes::parse("# Hallo");
    println!("{} Wörter", doc.word_count());
}
```

```json
{
  "name": "LuxNotes",
  "version": "1.0.0",
  "features": ["pdf", "html", "txt", "darkmode"]
}
```

## Bilder

Bilder werden relativ zur Markdown-Datei aufgelöst, skaliert und in PDF
bzw. HTML eingebettet.

![Ein Hero-Bild](assets/hero.jpg)

*Abb. 1 — relativ referenziert (`assets/hero.jpg`)*

![Ein Detailbild](assets/detail.jpg "Detailansicht")

*Abb. 2 — zweites Bild*

## Tabelle

| Format | Erweiterung | Bilder | Darkmode | Bemerkung            |
|:-------|:-----------:|:------:|:--------:|:---------------------|
| PDF    | `.pdf`      | ja     | n/a      | A4, Umbruch, Links   |
| HTML   | `.html`     | ja     | ja       | eigenständige Datei  |
| Text   | `.txt`      | alt    | n/a      | reiner Klartext      |

## Zitate und Trennlinien

> Erste Ebene des Zitats.
>
> > Zweite Ebene — verschachtelte Zitate werden ebenfalls gerendert.
>
> Zurück auf der ersten Ebene.

---

## Fußnoten und Sonderfälle

Das hier ist eine Fußnote[^1] und hier eine zweite[^note].

[^1]: Die erste Fußnote erklärt etwas Wichtiges.

[^note]: Fußnoten können auch ganze Absätze enthalten und werden am Dokumentende
    aufgelistet.

| Unsortierte Tabelle | Ohne Ausrichtung |
| --- | --- |
| A | B |

Ein langer Absatz zum Testen des Umbruchs: Lorem ipsum dolor sit amet,
consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et
dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation
ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor
in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla
pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui
officia deserunt mollit anim id est laborum.

### Fünfte Ebene

Ein letzter Satz mit Sonderzeichen: ½ × ÷ ≈ ≠ ≤ ≥ § ¶ © ® ™ € £ ¥.
# LuxNotes Handbuch

Ein **Markdown-Reader** in Rust mit sauberer Darstellung, Klartextansicht,
Bildunterstützung, Darkmode und Export nach *PDF*, *HTML* und *TXT*.

> **Tipp:** Alles, was in diesem Dokument vorkommt, wird von allen Ausgaben
> (Bildschirm, PDF, HTML, Klartext) unterstützt — so kannst du die Qualität
> der Konvertierung direkt vergleichen.

## Textauszeichnung

Hier stehen **fett**, *kursiv*, ***beides***, ~~durchgestrichen~~ und
`inline code` in einem Fließtext. Umlaute und Sonderzeichen funktionieren
selbstverständlich: ÄÖÜ äöü ß — „Anführungszeichen“, Pfeile → ← ↑ ↓.

Ein Link zu [rust-lang.org](https://www.rust-lang.org "Rust Programmiersprache")
und ein zweiter mit Klartextziel: <https://docs.rs>.

### Aufzählungen

- Erster Punkt
- Zweiter Punkt mit `Code`
  - verschachtelt tiefer
  - noch tiefer
- Dritter Punkt

1. Nummerierter Eintrag
2. Noch einer
3. Und ein dritter

### Taskliste

- [x] Markdown parsen
- [x] Bilder darstellen
- [ ] Noch offen

## Code

```rust
fn main() {
    let doc = luxnotes::parse("# Hallo");
    println!("{} Wörter", doc.word_count());
}
```

```json
{
  "name": "LuxNotes",
  "version": "1.0.0",
  "features": ["pdf", "html", "txt", "darkmode"]
}
```

## Bilder

Bilder werden relativ zur Markdown-Datei aufgelöst, skaliert und in PDF
bzw. HTML eingebettet.

![Ein Hero-Bild](assets/hero.jpg)

*Abb. 1 — relativ referenziert (`assets/hero.jpg`)*

![Ein Detailbild](assets/detail.jpg "Detailansicht")

*Abb. 2 — zweites Bild*

## Tabelle

| Format | Erweiterung | Bilder | Darkmode | Bemerkung            |
|:-------|:-----------:|:------:|:--------:|:---------------------|
| PDF    | `.pdf`      | ja     | n/a      | A4, Umbruch, Links   |
| HTML   | `.html`     | ja     | ja       | eigenständige Datei  |
| Text   | `.txt`      | alt    | n/a      | reiner Klartext      |

## Zitate und Trennlinien

> Erste Ebene des Zitats.
>
> > Zweite Ebene — verschachtelte Zitate werden ebenfalls gerendert.
>
> Zurück auf der ersten Ebene.

---

## Fußnoten und Sonderfälle

Das hier ist eine Fußnote[^1] und hier eine zweite[^note].

[^1]: Die erste Fußnote erklärt etwas Wichtiges.

[^note]: Fußnoten können auch ganze Absätze enthalten und werden am Dokumentende
    aufgelistet.

| Unsortierte Tabelle | Ohne Ausrichtung |
| --- | --- |
| A | B |

Ein langer Absatz zum Testen des Umbruchs: Lorem ipsum dolor sit amet,
consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et
dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation
ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor
in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla
pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui
officia deserunt mollit anim id est laborum.

### Fünfte Ebene

Ein letzter Satz mit Sonderzeichen: ½ × ÷ ≈ ≠ ≤ ≥ § ¶ © ® ™ € £ ¥.
# LuxNotes Handbuch

Ein **Markdown-Reader** in Rust mit sauberer Darstellung, Klartextansicht,
Bildunterstützung, Darkmode und Export nach *PDF*, *HTML* und *TXT*.

> **Tipp:** Alles, was in diesem Dokument vorkommt, wird von allen Ausgaben
> (Bildschirm, PDF, HTML, Klartext) unterstützt — so kannst du die Qualität
> der Konvertierung direkt vergleichen.

## Textauszeichnung

Hier stehen **fett**, *kursiv*, ***beides***, ~~durchgestrichen~~ und
`inline code` in einem Fließtext. Umlaute und Sonderzeichen funktionieren
selbstverständlich: ÄÖÜ äöü ß — „Anführungszeichen“, Pfeile → ← ↑ ↓.

Ein Link zu [rust-lang.org](https://www.rust-lang.org "Rust Programmiersprache")
und ein zweiter mit Klartextziel: <https://docs.rs>.

### Aufzählungen

- Erster Punkt
- Zweiter Punkt mit `Code`
  - verschachtelt tiefer
  - noch tiefer
- Dritter Punkt

1. Nummerierter Eintrag
2. Noch einer
3. Und ein dritter

### Taskliste

- [x] Markdown parsen
- [x] Bilder darstellen
- [ ] Noch offen

## Code

```rust
fn main() {
    let doc = luxnotes::parse("# Hallo");
    println!("{} Wörter", doc.word_count());
}
```

```json
{
  "name": "LuxNotes",
  "version": "1.0.0",
  "features": ["pdf", "html", "txt", "darkmode"]
}
```

## Bilder

Bilder werden relativ zur Markdown-Datei aufgelöst, skaliert und in PDF
bzw. HTML eingebettet.

![Ein Hero-Bild](assets/hero.jpg)

*Abb. 1 — relativ referenziert (`assets/hero.jpg`)*

![Ein Detailbild](assets/detail.jpg "Detailansicht")

*Abb. 2 — zweites Bild*

## Tabelle

| Format | Erweiterung | Bilder | Darkmode | Bemerkung            |
|:-------|:-----------:|:------:|:--------:|:---------------------|
| PDF    | `.pdf`      | ja     | n/a      | A4, Umbruch, Links   |
| HTML   | `.html`     | ja     | ja       | eigenständige Datei  |
| Text   | `.txt`      | alt    | n/a      | reiner Klartext      |

## Zitate und Trennlinien

> Erste Ebene des Zitats.
>
> > Zweite Ebene — verschachtelte Zitate werden ebenfalls gerendert.
>
> Zurück auf der ersten Ebene.

---

## Fußnoten und Sonderfälle

Das hier ist eine Fußnote[^1] und hier eine zweite[^note].

[^1]: Die erste Fußnote erklärt etwas Wichtiges.

[^note]: Fußnoten können auch ganze Absätze enthalten und werden am Dokumentende
    aufgelistet.

| Unsortierte Tabelle | Ohne Ausrichtung |
| --- | --- |
| A | B |

Ein langer Absatz zum Testen des Umbruchs: Lorem ipsum dolor sit amet,
consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et
dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation
ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor
in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla
pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui
officia deserunt mollit anim id est laborum.

### Fünfte Ebene

Ein letzter Satz mit Sonderzeichen: ½ × ÷ ≈ ≠ ≤ ≥ § ¶ © ® ™ € £ ¥.
# LuxNotes Handbuch

Ein **Markdown-Reader** in Rust mit sauberer Darstellung, Klartextansicht,
Bildunterstützung, Darkmode und Export nach *PDF*, *HTML* und *TXT*.

> **Tipp:** Alles, was in diesem Dokument vorkommt, wird von allen Ausgaben
> (Bildschirm, PDF, HTML, Klartext) unterstützt — so kannst du die Qualität
> der Konvertierung direkt vergleichen.

## Textauszeichnung

Hier stehen **fett**, *kursiv*, ***beides***, ~~durchgestrichen~~ und
`inline code` in einem Fließtext. Umlaute und Sonderzeichen funktionieren
selbstverständlich: ÄÖÜ äöü ß — „Anführungszeichen“, Pfeile → ← ↑ ↓.

Ein Link zu [rust-lang.org](https://www.rust-lang.org "Rust Programmiersprache")
und ein zweiter mit Klartextziel: <https://docs.rs>.

### Aufzählungen

- Erster Punkt
- Zweiter Punkt mit `Code`
  - verschachtelt tiefer
  - noch tiefer
- Dritter Punkt

1. Nummerierter Eintrag
2. Noch einer
3. Und ein dritter

### Taskliste

- [x] Markdown parsen
- [x] Bilder darstellen
- [ ] Noch offen

## Code

```rust
fn main() {
    let doc = luxnotes::parse("# Hallo");
    println!("{} Wörter", doc.word_count());
}
```

```json
{
  "name": "LuxNotes",
  "version": "1.0.0",
  "features": ["pdf", "html", "txt", "darkmode"]
}
```

## Bilder

Bilder werden relativ zur Markdown-Datei aufgelöst, skaliert und in PDF
bzw. HTML eingebettet.

![Ein Hero-Bild](assets/hero.jpg)

*Abb. 1 — relativ referenziert (`assets/hero.jpg`)*

![Ein Detailbild](assets/detail.jpg "Detailansicht")

*Abb. 2 — zweites Bild*

## Tabelle

| Format | Erweiterung | Bilder | Darkmode | Bemerkung            |
|:-------|:-----------:|:------:|:--------:|:---------------------|
| PDF    | `.pdf`      | ja     | n/a      | A4, Umbruch, Links   |
| HTML   | `.html`     | ja     | ja       | eigenständige Datei  |
| Text   | `.txt`      | alt    | n/a      | reiner Klartext      |

## Zitate und Trennlinien

> Erste Ebene des Zitats.
>
> > Zweite Ebene — verschachtelte Zitate werden ebenfalls gerendert.
>
> Zurück auf der ersten Ebene.

---

## Fußnoten und Sonderfälle

Das hier ist eine Fußnote[^1] und hier eine zweite[^note].

[^1]: Die erste Fußnote erklärt etwas Wichtiges.

[^note]: Fußnoten können auch ganze Absätze enthalten und werden am Dokumentende
    aufgelistet.

| Unsortierte Tabelle | Ohne Ausrichtung |
| --- | --- |
| A | B |

Ein langer Absatz zum Testen des Umbruchs: Lorem ipsum dolor sit amet,
consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et
dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation
ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor
in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla
pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui
officia deserunt mollit anim id est laborum.

### Fünfte Ebene

Ein letzter Satz mit Sonderzeichen: ½ × ÷ ≈ ≠ ≤ ≥ § ¶ © ® ™ € £ ¥.
# LuxNotes Handbuch

Ein **Markdown-Reader** in Rust mit sauberer Darstellung, Klartextansicht,
Bildunterstützung, Darkmode und Export nach *PDF*, *HTML* und *TXT*.

> **Tipp:** Alles, was in diesem Dokument vorkommt, wird von allen Ausgaben
> (Bildschirm, PDF, HTML, Klartext) unterstützt — so kannst du die Qualität
> der Konvertierung direkt vergleichen.

## Textauszeichnung

Hier stehen **fett**, *kursiv*, ***beides***, ~~durchgestrichen~~ und
`inline code` in einem Fließtext. Umlaute und Sonderzeichen funktionieren
selbstverständlich: ÄÖÜ äöü ß — „Anführungszeichen“, Pfeile → ← ↑ ↓.

Ein Link zu [rust-lang.org](https://www.rust-lang.org "Rust Programmiersprache")
und ein zweiter mit Klartextziel: <https://docs.rs>.

### Aufzählungen

- Erster Punkt
- Zweiter Punkt mit `Code`
  - verschachtelt tiefer
  - noch tiefer
- Dritter Punkt

1. Nummerierter Eintrag
2. Noch einer
3. Und ein dritter

### Taskliste

- [x] Markdown parsen
- [x] Bilder darstellen
- [ ] Noch offen

## Code

```rust
fn main() {
    let doc = luxnotes::parse("# Hallo");
    println!("{} Wörter", doc.word_count());
}
```

```json
{
  "name": "LuxNotes",
  "version": "1.0.0",
  "features": ["pdf", "html", "txt", "darkmode"]
}
```

## Bilder

Bilder werden relativ zur Markdown-Datei aufgelöst, skaliert und in PDF
bzw. HTML eingebettet.

![Ein Hero-Bild](assets/hero.jpg)

*Abb. 1 — relativ referenziert (`assets/hero.jpg`)*

![Ein Detailbild](assets/detail.jpg "Detailansicht")

*Abb. 2 — zweites Bild*

## Tabelle

| Format | Erweiterung | Bilder | Darkmode | Bemerkung            |
|:-------|:-----------:|:------:|:--------:|:---------------------|
| PDF    | `.pdf`      | ja     | n/a      | A4, Umbruch, Links   |
| HTML   | `.html`     | ja     | ja       | eigenständige Datei  |
| Text   | `.txt`      | alt    | n/a      | reiner Klartext      |

## Zitate und Trennlinien

> Erste Ebene des Zitats.
>
> > Zweite Ebene — verschachtelte Zitate werden ebenfalls gerendert.
>
> Zurück auf der ersten Ebene.

---

## Fußnoten und Sonderfälle

Das hier ist eine Fußnote[^1] und hier eine zweite[^note].

[^1]: Die erste Fußnote erklärt etwas Wichtiges.

[^note]: Fußnoten können auch ganze Absätze enthalten und werden am Dokumentende
    aufgelistet.

| Unsortierte Tabelle | Ohne Ausrichtung |
| --- | --- |
| A | B |

Ein langer Absatz zum Testen des Umbruchs: Lorem ipsum dolor sit amet,
consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et
dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation
ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor
in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla
pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui
officia deserunt mollit anim id est laborum.

### Fünfte Ebene

Ein letzter Satz mit Sonderzeichen: ½ × ÷ ≈ ≠ ≤ ≥ § ¶ © ® ™ € £ ¥.
# LuxNotes Handbuch

Ein **Markdown-Reader** in Rust mit sauberer Darstellung, Klartextansicht,
Bildunterstützung, Darkmode und Export nach *PDF*, *HTML* und *TXT*.

> **Tipp:** Alles, was in diesem Dokument vorkommt, wird von allen Ausgaben
> (Bildschirm, PDF, HTML, Klartext) unterstützt — so kannst du die Qualität
> der Konvertierung direkt vergleichen.

## Textauszeichnung

Hier stehen **fett**, *kursiv*, ***beides***, ~~durchgestrichen~~ und
`inline code` in einem Fließtext. Umlaute und Sonderzeichen funktionieren
selbstverständlich: ÄÖÜ äöü ß — „Anführungszeichen“, Pfeile → ← ↑ ↓.

Ein Link zu [rust-lang.org](https://www.rust-lang.org "Rust Programmiersprache")
und ein zweiter mit Klartextziel: <https://docs.rs>.

### Aufzählungen

- Erster Punkt
- Zweiter Punkt mit `Code`
  - verschachtelt tiefer
  - noch tiefer
- Dritter Punkt

1. Nummerierter Eintrag
2. Noch einer
3. Und ein dritter

### Taskliste

- [x] Markdown parsen
- [x] Bilder darstellen
- [ ] Noch offen

## Code

```rust
fn main() {
    let doc = luxnotes::parse("# Hallo");
    println!("{} Wörter", doc.word_count());
}
```

```json
{
  "name": "LuxNotes",
  "version": "1.0.0",
  "features": ["pdf", "html", "txt", "darkmode"]
}
```

## Bilder

Bilder werden relativ zur Markdown-Datei aufgelöst, skaliert und in PDF
bzw. HTML eingebettet.

![Ein Hero-Bild](assets/hero.jpg)

*Abb. 1 — relativ referenziert (`assets/hero.jpg`)*

![Ein Detailbild](assets/detail.jpg "Detailansicht")

*Abb. 2 — zweites Bild*

## Tabelle

| Format | Erweiterung | Bilder | Darkmode | Bemerkung            |
|:-------|:-----------:|:------:|:--------:|:---------------------|
| PDF    | `.pdf`      | ja     | n/a      | A4, Umbruch, Links   |
| HTML   | `.html`     | ja     | ja       | eigenständige Datei  |
| Text   | `.txt`      | alt    | n/a      | reiner Klartext      |

## Zitate und Trennlinien

> Erste Ebene des Zitats.
>
> > Zweite Ebene — verschachtelte Zitate werden ebenfalls gerendert.
>
> Zurück auf der ersten Ebene.

---

## Fußnoten und Sonderfälle

Das hier ist eine Fußnote[^1] und hier eine zweite[^note].

[^1]: Die erste Fußnote erklärt etwas Wichtiges.

[^note]: Fußnoten können auch ganze Absätze enthalten und werden am Dokumentende
    aufgelistet.

| Unsortierte Tabelle | Ohne Ausrichtung |
| --- | --- |
| A | B |

Ein langer Absatz zum Testen des Umbruchs: Lorem ipsum dolor sit amet,
consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et
dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation
ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor
in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla
pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui
officia deserunt mollit anim id est laborum.

### Fünfte Ebene

Ein letzter Satz mit Sonderzeichen: ½ × ÷ ≈ ≠ ≤ ≥ § ¶ © ® ™ € £ ¥.
# LuxNotes Handbuch

Ein **Markdown-Reader** in Rust mit sauberer Darstellung, Klartextansicht,
Bildunterstützung, Darkmode und Export nach *PDF*, *HTML* und *TXT*.

> **Tipp:** Alles, was in diesem Dokument vorkommt, wird von allen Ausgaben
> (Bildschirm, PDF, HTML, Klartext) unterstützt — so kannst du die Qualität
> der Konvertierung direkt vergleichen.

## Textauszeichnung

Hier stehen **fett**, *kursiv*, ***beides***, ~~durchgestrichen~~ und
`inline code` in einem Fließtext. Umlaute und Sonderzeichen funktionieren
selbstverständlich: ÄÖÜ äöü ß — „Anführungszeichen“, Pfeile → ← ↑ ↓.

Ein Link zu [rust-lang.org](https://www.rust-lang.org "Rust Programmiersprache")
und ein zweiter mit Klartextziel: <https://docs.rs>.

### Aufzählungen

- Erster Punkt
- Zweiter Punkt mit `Code`
  - verschachtelt tiefer
  - noch tiefer
- Dritter Punkt

1. Nummerierter Eintrag
2. Noch einer
3. Und ein dritter

### Taskliste

- [x] Markdown parsen
- [x] Bilder darstellen
- [ ] Noch offen

## Code

```rust
fn main() {
    let doc = luxnotes::parse("# Hallo");
    println!("{} Wörter", doc.word_count());
}
```

```json
{
  "name": "LuxNotes",
  "version": "1.0.0",
  "features": ["pdf", "html", "txt", "darkmode"]
}
```

## Bilder

Bilder werden relativ zur Markdown-Datei aufgelöst, skaliert und in PDF
bzw. HTML eingebettet.

![Ein Hero-Bild](assets/hero.jpg)

*Abb. 1 — relativ referenziert (`assets/hero.jpg`)*

![Ein Detailbild](assets/detail.jpg "Detailansicht")

*Abb. 2 — zweites Bild*

## Tabelle

| Format | Erweiterung | Bilder | Darkmode | Bemerkung            |
|:-------|:-----------:|:------:|:--------:|:---------------------|
| PDF    | `.pdf`      | ja     | n/a      | A4, Umbruch, Links   |
| HTML   | `.html`     | ja     | ja       | eigenständige Datei  |
| Text   | `.txt`      | alt    | n/a      | reiner Klartext      |

## Zitate und Trennlinien

> Erste Ebene des Zitats.
>
> > Zweite Ebene — verschachtelte Zitate werden ebenfalls gerendert.
>
> Zurück auf der ersten Ebene.

---

## Fußnoten und Sonderfälle

Das hier ist eine Fußnote[^1] und hier eine zweite[^note].

[^1]: Die erste Fußnote erklärt etwas Wichtiges.

[^note]: Fußnoten können auch ganze Absätze enthalten und werden am Dokumentende
    aufgelistet.

| Unsortierte Tabelle | Ohne Ausrichtung |
| --- | --- |
| A | B |

Ein langer Absatz zum Testen des Umbruchs: Lorem ipsum dolor sit amet,
consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et
dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation
ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor
in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla
pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui
officia deserunt mollit anim id est laborum.

### Fünfte Ebene

Ein letzter Satz mit Sonderzeichen: ½ × ÷ ≈ ≠ ≤ ≥ § ¶ © ® ™ € £ ¥.
# LuxNotes Handbuch

Ein **Markdown-Reader** in Rust mit sauberer Darstellung, Klartextansicht,
Bildunterstützung, Darkmode und Export nach *PDF*, *HTML* und *TXT*.

> **Tipp:** Alles, was in diesem Dokument vorkommt, wird von allen Ausgaben
> (Bildschirm, PDF, HTML, Klartext) unterstützt — so kannst du die Qualität
> der Konvertierung direkt vergleichen.

## Textauszeichnung

Hier stehen **fett**, *kursiv*, ***beides***, ~~durchgestrichen~~ und
`inline code` in einem Fließtext. Umlaute und Sonderzeichen funktionieren
selbstverständlich: ÄÖÜ äöü ß — „Anführungszeichen“, Pfeile → ← ↑ ↓.

Ein Link zu [rust-lang.org](https://www.rust-lang.org "Rust Programmiersprache")
und ein zweiter mit Klartextziel: <https://docs.rs>.

### Aufzählungen

- Erster Punkt
- Zweiter Punkt mit `Code`
  - verschachtelt tiefer
  - noch tiefer
- Dritter Punkt

1. Nummerierter Eintrag
2. Noch einer
3. Und ein dritter

### Taskliste

- [x] Markdown parsen
- [x] Bilder darstellen
- [ ] Noch offen

## Code

```rust
fn main() {
    let doc = luxnotes::parse("# Hallo");
    println!("{} Wörter", doc.word_count());
}
```

```json
{
  "name": "LuxNotes",
  "version": "1.0.0",
  "features": ["pdf", "html", "txt", "darkmode"]
}
```

## Bilder

Bilder werden relativ zur Markdown-Datei aufgelöst, skaliert und in PDF
bzw. HTML eingebettet.

![Ein Hero-Bild](assets/hero.jpg)

*Abb. 1 — relativ referenziert (`assets/hero.jpg`)*

![Ein Detailbild](assets/detail.jpg "Detailansicht")

*Abb. 2 — zweites Bild*

## Tabelle

| Format | Erweiterung | Bilder | Darkmode | Bemerkung            |
|:-------|:-----------:|:------:|:--------:|:---------------------|
| PDF    | `.pdf`      | ja     | n/a      | A4, Umbruch, Links   |
| HTML   | `.html`     | ja     | ja       | eigenständige Datei  |
| Text   | `.txt`      | alt    | n/a      | reiner Klartext      |

## Zitate und Trennlinien

> Erste Ebene des Zitats.
>
> > Zweite Ebene — verschachtelte Zitate werden ebenfalls gerendert.
>
> Zurück auf der ersten Ebene.

---

## Fußnoten und Sonderfälle

Das hier ist eine Fußnote[^1] und hier eine zweite[^note].

[^1]: Die erste Fußnote erklärt etwas Wichtiges.

[^note]: Fußnoten können auch ganze Absätze enthalten und werden am Dokumentende
    aufgelistet.

| Unsortierte Tabelle | Ohne Ausrichtung |
| --- | --- |
| A | B |

Ein langer Absatz zum Testen des Umbruchs: Lorem ipsum dolor sit amet,
consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et
dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation
ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor
in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla
pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui
officia deserunt mollit anim id est laborum.

### Fünfte Ebene

Ein letzter Satz mit Sonderzeichen: ½ × ÷ ≈ ≠ ≤ ≥ § ¶ © ® ™ € £ ¥.
# LuxNotes Handbuch

Ein **Markdown-Reader** in Rust mit sauberer Darstellung, Klartextansicht,
Bildunterstützung, Darkmode und Export nach *PDF*, *HTML* und *TXT*.

> **Tipp:** Alles, was in diesem Dokument vorkommt, wird von allen Ausgaben
> (Bildschirm, PDF, HTML, Klartext) unterstützt — so kannst du die Qualität
> der Konvertierung direkt vergleichen.

## Textauszeichnung

Hier stehen **fett**, *kursiv*, ***beides***, ~~durchgestrichen~~ und
`inline code` in einem Fließtext. Umlaute und Sonderzeichen funktionieren
selbstverständlich: ÄÖÜ äöü ß — „Anführungszeichen“, Pfeile → ← ↑ ↓.

Ein Link zu [rust-lang.org](https://www.rust-lang.org "Rust Programmiersprache")
und ein zweiter mit Klartextziel: <https://docs.rs>.

### Aufzählungen

- Erster Punkt
- Zweiter Punkt mit `Code`
  - verschachtelt tiefer
  - noch tiefer
- Dritter Punkt

1. Nummerierter Eintrag
2. Noch einer
3. Und ein dritter

### Taskliste

- [x] Markdown parsen
- [x] Bilder darstellen
- [ ] Noch offen

## Code

```rust
fn main() {
    let doc = luxnotes::parse("# Hallo");
    println!("{} Wörter", doc.word_count());
}
```

```json
{
  "name": "LuxNotes",
  "version": "1.0.0",
  "features": ["pdf", "html", "txt", "darkmode"]
}
```

## Bilder

Bilder werden relativ zur Markdown-Datei aufgelöst, skaliert und in PDF
bzw. HTML eingebettet.

![Ein Hero-Bild](assets/hero.jpg)

*Abb. 1 — relativ referenziert (`assets/hero.jpg`)*

![Ein Detailbild](assets/detail.jpg "Detailansicht")

*Abb. 2 — zweites Bild*

## Tabelle

| Format | Erweiterung | Bilder | Darkmode | Bemerkung            |
|:-------|:-----------:|:------:|:--------:|:---------------------|
| PDF    | `.pdf`      | ja     | n/a      | A4, Umbruch, Links   |
| HTML   | `.html`     | ja     | ja       | eigenständige Datei  |
| Text   | `.txt`      | alt    | n/a      | reiner Klartext      |

## Zitate und Trennlinien

> Erste Ebene des Zitats.
>
> > Zweite Ebene — verschachtelte Zitate werden ebenfalls gerendert.
>
> Zurück auf der ersten Ebene.

---

## Fußnoten und Sonderfälle

Das hier ist eine Fußnote[^1] und hier eine zweite[^note].

[^1]: Die erste Fußnote erklärt etwas Wichtiges.

[^note]: Fußnoten können auch ganze Absätze enthalten und werden am Dokumentende
    aufgelistet.

| Unsortierte Tabelle | Ohne Ausrichtung |
| --- | --- |
| A | B |

Ein langer Absatz zum Testen des Umbruchs: Lorem ipsum dolor sit amet,
consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et
dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation
ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor
in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla
pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui
officia deserunt mollit anim id est laborum.

### Fünfte Ebene

Ein letzter Satz mit Sonderzeichen: ½ × ÷ ≈ ≠ ≤ ≥ § ¶ © ® ™ € £ ¥.
# LuxNotes Handbuch

Ein **Markdown-Reader** in Rust mit sauberer Darstellung, Klartextansicht,
Bildunterstützung, Darkmode und Export nach *PDF*, *HTML* und *TXT*.

> **Tipp:** Alles, was in diesem Dokument vorkommt, wird von allen Ausgaben
> (Bildschirm, PDF, HTML, Klartext) unterstützt — so kannst du die Qualität
> der Konvertierung direkt vergleichen.

## Textauszeichnung

Hier stehen **fett**, *kursiv*, ***beides***, ~~durchgestrichen~~ und
`inline code` in einem Fließtext. Umlaute und Sonderzeichen funktionieren
selbstverständlich: ÄÖÜ äöü ß — „Anführungszeichen“, Pfeile → ← ↑ ↓.

Ein Link zu [rust-lang.org](https://www.rust-lang.org "Rust Programmiersprache")
und ein zweiter mit Klartextziel: <https://docs.rs>.

### Aufzählungen

- Erster Punkt
- Zweiter Punkt mit `Code`
  - verschachtelt tiefer
  - noch tiefer
- Dritter Punkt

1. Nummerierter Eintrag
2. Noch einer
3. Und ein dritter

### Taskliste

- [x] Markdown parsen
- [x] Bilder darstellen
- [ ] Noch offen

## Code

```rust
fn main() {
    let doc = luxnotes::parse("# Hallo");
    println!("{} Wörter", doc.word_count());
}
```

```json
{
  "name": "LuxNotes",
  "version": "1.0.0",
  "features": ["pdf", "html", "txt", "darkmode"]
}
```

## Bilder

Bilder werden relativ zur Markdown-Datei aufgelöst, skaliert und in PDF
bzw. HTML eingebettet.

![Ein Hero-Bild](assets/hero.jpg)

*Abb. 1 — relativ referenziert (`assets/hero.jpg`)*

![Ein Detailbild](assets/detail.jpg "Detailansicht")

*Abb. 2 — zweites Bild*

## Tabelle

| Format | Erweiterung | Bilder | Darkmode | Bemerkung            |
|:-------|:-----------:|:------:|:--------:|:---------------------|
| PDF    | `.pdf`      | ja     | n/a      | A4, Umbruch, Links   |
| HTML   | `.html`     | ja     | ja       | eigenständige Datei  |
| Text   | `.txt`      | alt    | n/a      | reiner Klartext      |

## Zitate und Trennlinien

> Erste Ebene des Zitats.
>
> > Zweite Ebene — verschachtelte Zitate werden ebenfalls gerendert.
>
> Zurück auf der ersten Ebene.

---

## Fußnoten und Sonderfälle

Das hier ist eine Fußnote[^1] und hier eine zweite[^note].

[^1]: Die erste Fußnote erklärt etwas Wichtiges.

[^note]: Fußnoten können auch ganze Absätze enthalten und werden am Dokumentende
    aufgelistet.

| Unsortierte Tabelle | Ohne Ausrichtung |
| --- | --- |
| A | B |

Ein langer Absatz zum Testen des Umbruchs: Lorem ipsum dolor sit amet,
consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et
dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation
ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor
in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla
pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui
officia deserunt mollit anim id est laborum.

### Fünfte Ebene

Ein letzter Satz mit Sonderzeichen: ½ × ÷ ≈ ≠ ≤ ≥ § ¶ © ® ™ € £ ¥.
# LuxNotes Handbuch

Ein **Markdown-Reader** in Rust mit sauberer Darstellung, Klartextansicht,
Bildunterstützung, Darkmode und Export nach *PDF*, *HTML* und *TXT*.

> **Tipp:** Alles, was in diesem Dokument vorkommt, wird von allen Ausgaben
> (Bildschirm, PDF, HTML, Klartext) unterstützt — so kannst du die Qualität
> der Konvertierung direkt vergleichen.

## Textauszeichnung

Hier stehen **fett**, *kursiv*, ***beides***, ~~durchgestrichen~~ und
`inline code` in einem Fließtext. Umlaute und Sonderzeichen funktionieren
selbstverständlich: ÄÖÜ äöü ß — „Anführungszeichen“, Pfeile → ← ↑ ↓.

Ein Link zu [rust-lang.org](https://www.rust-lang.org "Rust Programmiersprache")
und ein zweiter mit Klartextziel: <https://docs.rs>.

### Aufzählungen

- Erster Punkt
- Zweiter Punkt mit `Code`
  - verschachtelt tiefer
  - noch tiefer
- Dritter Punkt

1. Nummerierter Eintrag
2. Noch einer
3. Und ein dritter

### Taskliste

- [x] Markdown parsen
- [x] Bilder darstellen
- [ ] Noch offen

## Code

```rust
fn main() {
    let doc = luxnotes::parse("# Hallo");
    println!("{} Wörter", doc.word_count());
}
```

```json
{
  "name": "LuxNotes",
  "version": "1.0.0",
  "features": ["pdf", "html", "txt", "darkmode"]
}
```

## Bilder

Bilder werden relativ zur Markdown-Datei aufgelöst, skaliert und in PDF
bzw. HTML eingebettet.

![Ein Hero-Bild](assets/hero.jpg)

*Abb. 1 — relativ referenziert (`assets/hero.jpg`)*

![Ein Detailbild](assets/detail.jpg "Detailansicht")

*Abb. 2 — zweites Bild*

## Tabelle

| Format | Erweiterung | Bilder | Darkmode | Bemerkung            |
|:-------|:-----------:|:------:|:--------:|:---------------------|
| PDF    | `.pdf`      | ja     | n/a      | A4, Umbruch, Links   |
| HTML   | `.html`     | ja     | ja       | eigenständige Datei  |
| Text   | `.txt`      | alt    | n/a      | reiner Klartext      |

## Zitate und Trennlinien

> Erste Ebene des Zitats.
>
> > Zweite Ebene — verschachtelte Zitate werden ebenfalls gerendert.
>
> Zurück auf der ersten Ebene.

---

## Fußnoten und Sonderfälle

Das hier ist eine Fußnote[^1] und hier eine zweite[^note].

[^1]: Die erste Fußnote erklärt etwas Wichtiges.

[^note]: Fußnoten können auch ganze Absätze enthalten und werden am Dokumentende
    aufgelistet.

| Unsortierte Tabelle | Ohne Ausrichtung |
| --- | --- |
| A | B |

Ein langer Absatz zum Testen des Umbruchs: Lorem ipsum dolor sit amet,
consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et
dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation
ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor
in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla
pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui
officia deserunt mollit anim id est laborum.

### Fünfte Ebene

Ein letzter Satz mit Sonderzeichen: ½ × ÷ ≈ ≠ ≤ ≥ § ¶ © ® ™ € £ ¥.
# LuxNotes Handbuch

Ein **Markdown-Reader** in Rust mit sauberer Darstellung, Klartextansicht,
Bildunterstützung, Darkmode und Export nach *PDF*, *HTML* und *TXT*.

> **Tipp:** Alles, was in diesem Dokument vorkommt, wird von allen Ausgaben
> (Bildschirm, PDF, HTML, Klartext) unterstützt — so kannst du die Qualität
> der Konvertierung direkt vergleichen.

## Textauszeichnung

Hier stehen **fett**, *kursiv*, ***beides***, ~~durchgestrichen~~ und
`inline code` in einem Fließtext. Umlaute und Sonderzeichen funktionieren
selbstverständlich: ÄÖÜ äöü ß — „Anführungszeichen“, Pfeile → ← ↑ ↓.

Ein Link zu [rust-lang.org](https://www.rust-lang.org "Rust Programmiersprache")
und ein zweiter mit Klartextziel: <https://docs.rs>.

### Aufzählungen

- Erster Punkt
- Zweiter Punkt mit `Code`
  - verschachtelt tiefer
  - noch tiefer
- Dritter Punkt

1. Nummerierter Eintrag
2. Noch einer
3. Und ein dritter

### Taskliste

- [x] Markdown parsen
- [x] Bilder darstellen
- [ ] Noch offen

## Code

```rust
fn main() {
    let doc = luxnotes::parse("# Hallo");
    println!("{} Wörter", doc.word_count());
}
```

```json
{
  "name": "LuxNotes",
  "version": "1.0.0",
  "features": ["pdf", "html", "txt", "darkmode"]
}
```

## Bilder

Bilder werden relativ zur Markdown-Datei aufgelöst, skaliert und in PDF
bzw. HTML eingebettet.

![Ein Hero-Bild](assets/hero.jpg)

*Abb. 1 — relativ referenziert (`assets/hero.jpg`)*

![Ein Detailbild](assets/detail.jpg "Detailansicht")

*Abb. 2 — zweites Bild*

## Tabelle

| Format | Erweiterung | Bilder | Darkmode | Bemerkung            |
|:-------|:-----------:|:------:|:--------:|:---------------------|
| PDF    | `.pdf`      | ja     | n/a      | A4, Umbruch, Links   |
| HTML   | `.html`     | ja     | ja       | eigenständige Datei  |
| Text   | `.txt`      | alt    | n/a      | reiner Klartext      |

## Zitate und Trennlinien

> Erste Ebene des Zitats.
>
> > Zweite Ebene — verschachtelte Zitate werden ebenfalls gerendert.
>
> Zurück auf der ersten Ebene.

---

## Fußnoten und Sonderfälle

Das hier ist eine Fußnote[^1] und hier eine zweite[^note].

[^1]: Die erste Fußnote erklärt etwas Wichtiges.

[^note]: Fußnoten können auch ganze Absätze enthalten und werden am Dokumentende
    aufgelistet.

| Unsortierte Tabelle | Ohne Ausrichtung |
| --- | --- |
| A | B |

Ein langer Absatz zum Testen des Umbruchs: Lorem ipsum dolor sit amet,
consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et
dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation
ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor
in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla
pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui
officia deserunt mollit anim id est laborum.

### Fünfte Ebene

Ein letzter Satz mit Sonderzeichen: ½ × ÷ ≈ ≠ ≤ ≥ § ¶ © ® ™ € £ ¥.
# LuxNotes Handbuch

Ein **Markdown-Reader** in Rust mit sauberer Darstellung, Klartextansicht,
Bildunterstützung, Darkmode und Export nach *PDF*, *HTML* und *TXT*.

> **Tipp:** Alles, was in diesem Dokument vorkommt, wird von allen Ausgaben
> (Bildschirm, PDF, HTML, Klartext) unterstützt — so kannst du die Qualität
> der Konvertierung direkt vergleichen.

## Textauszeichnung

Hier stehen **fett**, *kursiv*, ***beides***, ~~durchgestrichen~~ und
`inline code` in einem Fließtext. Umlaute und Sonderzeichen funktionieren
selbstverständlich: ÄÖÜ äöü ß — „Anführungszeichen“, Pfeile → ← ↑ ↓.

Ein Link zu [rust-lang.org](https://www.rust-lang.org "Rust Programmiersprache")
und ein zweiter mit Klartextziel: <https://docs.rs>.

### Aufzählungen

- Erster Punkt
- Zweiter Punkt mit `Code`
  - verschachtelt tiefer
  - noch tiefer
- Dritter Punkt

1. Nummerierter Eintrag
2. Noch einer
3. Und ein dritter

### Taskliste

- [x] Markdown parsen
- [x] Bilder darstellen
- [ ] Noch offen

## Code

```rust
fn main() {
    let doc = luxnotes::parse("# Hallo");
    println!("{} Wörter", doc.word_count());
}
```

```json
{
  "name": "LuxNotes",
  "version": "1.0.0",
  "features": ["pdf", "html", "txt", "darkmode"]
}
```

## Bilder

Bilder werden relativ zur Markdown-Datei aufgelöst, skaliert und in PDF
bzw. HTML eingebettet.

![Ein Hero-Bild](assets/hero.jpg)

*Abb. 1 — relativ referenziert (`assets/hero.jpg`)*

![Ein Detailbild](assets/detail.jpg "Detailansicht")

*Abb. 2 — zweites Bild*

## Tabelle

| Format | Erweiterung | Bilder | Darkmode | Bemerkung            |
|:-------|:-----------:|:------:|:--------:|:---------------------|
| PDF    | `.pdf`      | ja     | n/a      | A4, Umbruch, Links   |
| HTML   | `.html`     | ja     | ja       | eigenständige Datei  |
| Text   | `.txt`      | alt    | n/a      | reiner Klartext      |

## Zitate und Trennlinien

> Erste Ebene des Zitats.
>
> > Zweite Ebene — verschachtelte Zitate werden ebenfalls gerendert.
>
> Zurück auf der ersten Ebene.

---

## Fußnoten und Sonderfälle

Das hier ist eine Fußnote[^1] und hier eine zweite[^note].

[^1]: Die erste Fußnote erklärt etwas Wichtiges.

[^note]: Fußnoten können auch ganze Absätze enthalten und werden am Dokumentende
    aufgelistet.

| Unsortierte Tabelle | Ohne Ausrichtung |
| --- | --- |
| A | B |

Ein langer Absatz zum Testen des Umbruchs: Lorem ipsum dolor sit amet,
consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et
dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation
ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor
in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla
pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui
officia deserunt mollit anim id est laborum.

### Fünfte Ebene

Ein letzter Satz mit Sonderzeichen: ½ × ÷ ≈ ≠ ≤ ≥ § ¶ © ® ™ € £ ¥.
# LuxNotes Handbuch

Ein **Markdown-Reader** in Rust mit sauberer Darstellung, Klartextansicht,
Bildunterstützung, Darkmode und Export nach *PDF*, *HTML* und *TXT*.

> **Tipp:** Alles, was in diesem Dokument vorkommt, wird von allen Ausgaben
> (Bildschirm, PDF, HTML, Klartext) unterstützt — so kannst du die Qualität
> der Konvertierung direkt vergleichen.

## Textauszeichnung

Hier stehen **fett**, *kursiv*, ***beides***, ~~durchgestrichen~~ und
`inline code` in einem Fließtext. Umlaute und Sonderzeichen funktionieren
selbstverständlich: ÄÖÜ äöü ß — „Anführungszeichen“, Pfeile → ← ↑ ↓.

Ein Link zu [rust-lang.org](https://www.rust-lang.org "Rust Programmiersprache")
und ein zweiter mit Klartextziel: <https://docs.rs>.

### Aufzählungen

- Erster Punkt
- Zweiter Punkt mit `Code`
  - verschachtelt tiefer
  - noch tiefer
- Dritter Punkt

1. Nummerierter Eintrag
2. Noch einer
3. Und ein dritter

### Taskliste

- [x] Markdown parsen
- [x] Bilder darstellen
- [ ] Noch offen

## Code

```rust
fn main() {
    let doc = luxnotes::parse("# Hallo");
    println!("{} Wörter", doc.word_count());
}
```

```json
{
  "name": "LuxNotes",
  "version": "1.0.0",
  "features": ["pdf", "html", "txt", "darkmode"]
}
```

## Bilder

Bilder werden relativ zur Markdown-Datei aufgelöst, skaliert und in PDF
bzw. HTML eingebettet.

![Ein Hero-Bild](assets/hero.jpg)

*Abb. 1 — relativ referenziert (`assets/hero.jpg`)*

![Ein Detailbild](assets/detail.jpg "Detailansicht")

*Abb. 2 — zweites Bild*

## Tabelle

| Format | Erweiterung | Bilder | Darkmode | Bemerkung            |
|:-------|:-----------:|:------:|:--------:|:---------------------|
| PDF    | `.pdf`      | ja     | n/a      | A4, Umbruch, Links   |
| HTML   | `.html`     | ja     | ja       | eigenständige Datei  |
| Text   | `.txt`      | alt    | n/a      | reiner Klartext      |

## Zitate und Trennlinien

> Erste Ebene des Zitats.
>
> > Zweite Ebene — verschachtelte Zitate werden ebenfalls gerendert.
>
> Zurück auf der ersten Ebene.

---

## Fußnoten und Sonderfälle

Das hier ist eine Fußnote[^1] und hier eine zweite[^note].

[^1]: Die erste Fußnote erklärt etwas Wichtiges.

[^note]: Fußnoten können auch ganze Absätze enthalten und werden am Dokumentende
    aufgelistet.

| Unsortierte Tabelle | Ohne Ausrichtung |
| --- | --- |
| A | B |

Ein langer Absatz zum Testen des Umbruchs: Lorem ipsum dolor sit amet,
consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et
dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation
ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor
in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla
pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui
officia deserunt mollit anim id est laborum.

### Fünfte Ebene

Ein letzter Satz mit Sonderzeichen: ½ × ÷ ≈ ≠ ≤ ≥ § ¶ © ® ™ € £ ¥.
# LuxNotes Handbuch

Ein **Markdown-Reader** in Rust mit sauberer Darstellung, Klartextansicht,
Bildunterstützung, Darkmode und Export nach *PDF*, *HTML* und *TXT*.

> **Tipp:** Alles, was in diesem Dokument vorkommt, wird von allen Ausgaben
> (Bildschirm, PDF, HTML, Klartext) unterstützt — so kannst du die Qualität
> der Konvertierung direkt vergleichen.

## Textauszeichnung

Hier stehen **fett**, *kursiv*, ***beides***, ~~durchgestrichen~~ und
`inline code` in einem Fließtext. Umlaute und Sonderzeichen funktionieren
selbstverständlich: ÄÖÜ äöü ß — „Anführungszeichen“, Pfeile → ← ↑ ↓.

Ein Link zu [rust-lang.org](https://www.rust-lang.org "Rust Programmiersprache")
und ein zweiter mit Klartextziel: <https://docs.rs>.

### Aufzählungen

- Erster Punkt
- Zweiter Punkt mit `Code`
  - verschachtelt tiefer
  - noch tiefer
- Dritter Punkt

1. Nummerierter Eintrag
2. Noch einer
3. Und ein dritter

### Taskliste

- [x] Markdown parsen
- [x] Bilder darstellen
- [ ] Noch offen

## Code

```rust
fn main() {
    let doc = luxnotes::parse("# Hallo");
    println!("{} Wörter", doc.word_count());
}
```

```json
{
  "name": "LuxNotes",
  "version": "1.0.0",
  "features": ["pdf", "html", "txt", "darkmode"]
}
```

## Bilder

Bilder werden relativ zur Markdown-Datei aufgelöst, skaliert und in PDF
bzw. HTML eingebettet.

![Ein Hero-Bild](assets/hero.jpg)

*Abb. 1 — relativ referenziert (`assets/hero.jpg`)*

![Ein Detailbild](assets/detail.jpg "Detailansicht")

*Abb. 2 — zweites Bild*

## Tabelle

| Format | Erweiterung | Bilder | Darkmode | Bemerkung            |
|:-------|:-----------:|:------:|:--------:|:---------------------|
| PDF    | `.pdf`      | ja     | n/a      | A4, Umbruch, Links   |
| HTML   | `.html`     | ja     | ja       | eigenständige Datei  |
| Text   | `.txt`      | alt    | n/a      | reiner Klartext      |

## Zitate und Trennlinien

> Erste Ebene des Zitats.
>
> > Zweite Ebene — verschachtelte Zitate werden ebenfalls gerendert.
>
> Zurück auf der ersten Ebene.

---

## Fußnoten und Sonderfälle

Das hier ist eine Fußnote[^1] und hier eine zweite[^note].

[^1]: Die erste Fußnote erklärt etwas Wichtiges.

[^note]: Fußnoten können auch ganze Absätze enthalten und werden am Dokumentende
    aufgelistet.

| Unsortierte Tabelle | Ohne Ausrichtung |
| --- | --- |
| A | B |

Ein langer Absatz zum Testen des Umbruchs: Lorem ipsum dolor sit amet,
consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et
dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation
ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor
in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla
pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui
officia deserunt mollit anim id est laborum.

### Fünfte Ebene

Ein letzter Satz mit Sonderzeichen: ½ × ÷ ≈ ≠ ≤ ≥ § ¶ © ® ™ € £ ¥.
# LuxNotes Handbuch

Ein **Markdown-Reader** in Rust mit sauberer Darstellung, Klartextansicht,
Bildunterstützung, Darkmode und Export nach *PDF*, *HTML* und *TXT*.

> **Tipp:** Alles, was in diesem Dokument vorkommt, wird von allen Ausgaben
> (Bildschirm, PDF, HTML, Klartext) unterstützt — so kannst du die Qualität
> der Konvertierung direkt vergleichen.

## Textauszeichnung

Hier stehen **fett**, *kursiv*, ***beides***, ~~durchgestrichen~~ und
`inline code` in einem Fließtext. Umlaute und Sonderzeichen funktionieren
selbstverständlich: ÄÖÜ äöü ß — „Anführungszeichen“, Pfeile → ← ↑ ↓.

Ein Link zu [rust-lang.org](https://www.rust-lang.org "Rust Programmiersprache")
und ein zweiter mit Klartextziel: <https://docs.rs>.

### Aufzählungen

- Erster Punkt
- Zweiter Punkt mit `Code`
  - verschachtelt tiefer
  - noch tiefer
- Dritter Punkt

1. Nummerierter Eintrag
2. Noch einer
3. Und ein dritter

### Taskliste

- [x] Markdown parsen
- [x] Bilder darstellen
- [ ] Noch offen

## Code

```rust
fn main() {
    let doc = luxnotes::parse("# Hallo");
    println!("{} Wörter", doc.word_count());
}
```

```json
{
  "name": "LuxNotes",
  "version": "1.0.0",
  "features": ["pdf", "html", "txt", "darkmode"]
}
```

## Bilder

Bilder werden relativ zur Markdown-Datei aufgelöst, skaliert und in PDF
bzw. HTML eingebettet.

![Ein Hero-Bild](assets/hero.jpg)

*Abb. 1 — relativ referenziert (`assets/hero.jpg`)*

![Ein Detailbild](assets/detail.jpg "Detailansicht")

*Abb. 2 — zweites Bild*

## Tabelle

| Format | Erweiterung | Bilder | Darkmode | Bemerkung            |
|:-------|:-----------:|:------:|:--------:|:---------------------|
| PDF    | `.pdf`      | ja     | n/a      | A4, Umbruch, Links   |
| HTML   | `.html`     | ja     | ja       | eigenständige Datei  |
| Text   | `.txt`      | alt    | n/a      | reiner Klartext      |

## Zitate und Trennlinien

> Erste Ebene des Zitats.
>
> > Zweite Ebene — verschachtelte Zitate werden ebenfalls gerendert.
>
> Zurück auf der ersten Ebene.

---

## Fußnoten und Sonderfälle

Das hier ist eine Fußnote[^1] und hier eine zweite[^note].

[^1]: Die erste Fußnote erklärt etwas Wichtiges.

[^note]: Fußnoten können auch ganze Absätze enthalten und werden am Dokumentende
    aufgelistet.

| Unsortierte Tabelle | Ohne Ausrichtung |
| --- | --- |
| A | B |

Ein langer Absatz zum Testen des Umbruchs: Lorem ipsum dolor sit amet,
consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et
dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation
ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor
in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla
pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui
officia deserunt mollit anim id est laborum.

### Fünfte Ebene

Ein letzter Satz mit Sonderzeichen: ½ × ÷ ≈ ≠ ≤ ≥ § ¶ © ® ™ € £ ¥.
# LuxNotes Handbuch

Ein **Markdown-Reader** in Rust mit sauberer Darstellung, Klartextansicht,
Bildunterstützung, Darkmode und Export nach *PDF*, *HTML* und *TXT*.

> **Tipp:** Alles, was in diesem Dokument vorkommt, wird von allen Ausgaben
> (Bildschirm, PDF, HTML, Klartext) unterstützt — so kannst du die Qualität
> der Konvertierung direkt vergleichen.

## Textauszeichnung

Hier stehen **fett**, *kursiv*, ***beides***, ~~durchgestrichen~~ und
`inline code` in einem Fließtext. Umlaute und Sonderzeichen funktionieren
selbstverständlich: ÄÖÜ äöü ß — „Anführungszeichen“, Pfeile → ← ↑ ↓.

Ein Link zu [rust-lang.org](https://www.rust-lang.org "Rust Programmiersprache")
und ein zweiter mit Klartextziel: <https://docs.rs>.

### Aufzählungen

- Erster Punkt
- Zweiter Punkt mit `Code`
  - verschachtelt tiefer
  - noch tiefer
- Dritter Punkt

1. Nummerierter Eintrag
2. Noch einer
3. Und ein dritter

### Taskliste

- [x] Markdown parsen
- [x] Bilder darstellen
- [ ] Noch offen

## Code

```rust
fn main() {
    let doc = luxnotes::parse("# Hallo");
    println!("{} Wörter", doc.word_count());
}
```

```json
{
  "name": "LuxNotes",
  "version": "1.0.0",
  "features": ["pdf", "html", "txt", "darkmode"]
}
```

## Bilder

Bilder werden relativ zur Markdown-Datei aufgelöst, skaliert und in PDF
bzw. HTML eingebettet.

![Ein Hero-Bild](assets/hero.jpg)

*Abb. 1 — relativ referenziert (`assets/hero.jpg`)*

![Ein Detailbild](assets/detail.jpg "Detailansicht")

*Abb. 2 — zweites Bild*

## Tabelle

| Format | Erweiterung | Bilder | Darkmode | Bemerkung            |
|:-------|:-----------:|:------:|:--------:|:---------------------|
| PDF    | `.pdf`      | ja     | n/a      | A4, Umbruch, Links   |
| HTML   | `.html`     | ja     | ja       | eigenständige Datei  |
| Text   | `.txt`      | alt    | n/a      | reiner Klartext      |

## Zitate und Trennlinien

> Erste Ebene des Zitats.
>
> > Zweite Ebene — verschachtelte Zitate werden ebenfalls gerendert.
>
> Zurück auf der ersten Ebene.

---

## Fußnoten und Sonderfälle

Das hier ist eine Fußnote[^1] und hier eine zweite[^note].

[^1]: Die erste Fußnote erklärt etwas Wichtiges.

[^note]: Fußnoten können auch ganze Absätze enthalten und werden am Dokumentende
    aufgelistet.

| Unsortierte Tabelle | Ohne Ausrichtung |
| --- | --- |
| A | B |

Ein langer Absatz zum Testen des Umbruchs: Lorem ipsum dolor sit amet,
consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et
dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation
ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor
in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla
pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui
officia deserunt mollit anim id est laborum.

### Fünfte Ebene

Ein letzter Satz mit Sonderzeichen: ½ × ÷ ≈ ≠ ≤ ≥ § ¶ © ® ™ € £ ¥.
# LuxNotes Handbuch

Ein **Markdown-Reader** in Rust mit sauberer Darstellung, Klartextansicht,
Bildunterstützung, Darkmode und Export nach *PDF*, *HTML* und *TXT*.

> **Tipp:** Alles, was in diesem Dokument vorkommt, wird von allen Ausgaben
> (Bildschirm, PDF, HTML, Klartext) unterstützt — so kannst du die Qualität
> der Konvertierung direkt vergleichen.

## Textauszeichnung

Hier stehen **fett**, *kursiv*, ***beides***, ~~durchgestrichen~~ und
`inline code` in einem Fließtext. Umlaute und Sonderzeichen funktionieren
selbstverständlich: ÄÖÜ äöü ß — „Anführungszeichen“, Pfeile → ← ↑ ↓.

Ein Link zu [rust-lang.org](https://www.rust-lang.org "Rust Programmiersprache")
und ein zweiter mit Klartextziel: <https://docs.rs>.

### Aufzählungen

- Erster Punkt
- Zweiter Punkt mit `Code`
  - verschachtelt tiefer
  - noch tiefer
- Dritter Punkt

1. Nummerierter Eintrag
2. Noch einer
3. Und ein dritter

### Taskliste

- [x] Markdown parsen
- [x] Bilder darstellen
- [ ] Noch offen

## Code

```rust
fn main() {
    let doc = luxnotes::parse("# Hallo");
    println!("{} Wörter", doc.word_count());
}
```

```json
{
  "name": "LuxNotes",
  "version": "1.0.0",
  "features": ["pdf", "html", "txt", "darkmode"]
}
```

## Bilder

Bilder werden relativ zur Markdown-Datei aufgelöst, skaliert und in PDF
bzw. HTML eingebettet.

![Ein Hero-Bild](assets/hero.jpg)

*Abb. 1 — relativ referenziert (`assets/hero.jpg`)*

![Ein Detailbild](assets/detail.jpg "Detailansicht")

*Abb. 2 — zweites Bild*

## Tabelle

| Format | Erweiterung | Bilder | Darkmode | Bemerkung            |
|:-------|:-----------:|:------:|:--------:|:---------------------|
| PDF    | `.pdf`      | ja     | n/a      | A4, Umbruch, Links   |
| HTML   | `.html`     | ja     | ja       | eigenständige Datei  |
| Text   | `.txt`      | alt    | n/a      | reiner Klartext      |

## Zitate und Trennlinien

> Erste Ebene des Zitats.
>
> > Zweite Ebene — verschachtelte Zitate werden ebenfalls gerendert.
>
> Zurück auf der ersten Ebene.

---

## Fußnoten und Sonderfälle

Das hier ist eine Fußnote[^1] und hier eine zweite[^note].

[^1]: Die erste Fußnote erklärt etwas Wichtiges.

[^note]: Fußnoten können auch ganze Absätze enthalten und werden am Dokumentende
    aufgelistet.

| Unsortierte Tabelle | Ohne Ausrichtung |
| --- | --- |
| A | B |

Ein langer Absatz zum Testen des Umbruchs: Lorem ipsum dolor sit amet,
consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et
dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation
ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor
in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla
pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui
officia deserunt mollit anim id est laborum.

### Fünfte Ebene

Ein letzter Satz mit Sonderzeichen: ½ × ÷ ≈ ≠ ≤ ≥ § ¶ © ® ™ € £ ¥.

