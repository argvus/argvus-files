---
title: ARGVUS Files
description: Dateien und Ordner durchsuchen, öffnen und ändern, Dateien für Anwendungen auswählen und Ordnern eigene Farben geben.
---

# ARGVUS Files

ARGVUS Files ist die Dateiverwaltung des ARGVUS-Desktops. Es stellt außerdem die Dateiauswahl bereit, das Fenster, das Anwendungen zeigen, wenn sie eine Datei öffnen oder speichern. Beide laufen nur auf Ihrem Computer.

ARGVUS Files ist ein eigenständiges Projekt. Es funktioniert auch ohne den ARGVUS-Desktop. Mit dem Paket `argvus` nutzt es das Design und die Sprache von ARGVUS, und `argvus files` startet es.

Das Paket enthält zwei Programme:

- **Die Dateiverwaltung**, `argvus-files`. Jeder Start öffnet ein eigenes Fenster.
- **Die Dateiauswahl**, `xdg-desktop-portal-argvus`. Sie starten sie nicht selbst. Eine Anwendung startet sie, wenn sie nach einer Datei fragt.

## Dateiverwaltung starten

Öffnen Sie **ARGVUS Files** im Anwendungsmenü oder führen Sie in einem Terminal einen dieser Befehle aus:

```bash
argvus-files                      # der persönliche Ordner
argvus files                      # dasselbe, mit dem Paket argvus
```

Weitere Optionen stehen unter [Befehlszeile](#befehlszeile).

## Das Fenster

- **Seitenliste**: in dieser Reihenfolge **Zuletzt verwendet**, **Persönlicher Ordner**, die üblichen Ordner, die vorhanden sind (**Desktop**, **Documents**, **Downloads**, **Pictures**, **Music**, **Videos**), **Papierkorb**, dann die Überschrift **Favoriten** und die Überschrift **Geräte**. **Dateisystem** ist der erste Eintrag unter **Geräte**, danach folgen die eingebundenen Datenträger. Drücken Sie `F9` (**Seitenliste**), um sie ein- oder auszublenden.
- **Favoriten**: `Ctrl+D` (**Zu Favoriten hinzufügen oder daraus entfernen**) wirkt auf den ausgewählten Ordner oder, wenn kein einzelner Ordner ausgewählt ist, auf den geöffneten Ordner. Die Favoriten werden mit GTK-Anwendungen geteilt.
- **Pfadleiste**: `Alt+Left` und `Alt+Right` gehen zurück und vor, `Alt+Up` wechselt zur **Übergeordneter Ordner**, und `Alt+Home` öffnet den persönlichen Ordner.
- **Tabs**: `Ctrl+T` (**Neuer Tab**), `Ctrl+W` (**Tab schließen**), `Ctrl+Shift+T` (**Geschlossenen Tab wieder öffnen**). `Ctrl+Tab` und `Ctrl+Page_Down` wechseln zum nächsten Tab, `Ctrl+Shift+Tab` und `Ctrl+Page_Up` zum vorherigen.
- **Zwei Bereiche**: `F3` (**Zwei Bereiche**) teilt das Fenster, und `F6` (**Anderer Bereich**) wechselt zwischen den Bereichen. `Shift+F5` und `Shift+F6` kopieren oder verschieben die ausgewählten Dateien in den anderen Bereich.
- **Statuszeile**: zeigt **Objekte: {count}**, **Ausgewählt: {count}** und den freien Platz des Datenträgers.

### Liste, Raster, Sortierung und Zoom

- `Ctrl+G` wechselt zwischen Liste und Raster.
- Die Liste hat die Spalten **Name**, **Größe**, **Typ** und **Geändert**. Eine Suche fügt **Speicherort** hinzu. Klicken Sie auf eine Spaltenüberschrift, um danach zu sortieren.
- Die Ansicht hat fünf Zoomstufen. `Ctrl+Plus` (**Größer**), `Ctrl+Minus` (**Kleiner**) und `Ctrl+0` (**Normale Größe**) ändern sie.
- `Ctrl+H` (**Versteckte Dateien**) zeigt versteckte Dateien an oder blendet sie aus. **Ordner zuerst** ist ein Schalter im Fenstermenü.

### Fenstermenü, Kontextmenü und Befehlsliste

Das Fenstermenü enthält **Neuer Tab**, **Neues Fenster**, **Neuer Ordner**, **Neue Datei**, **Rückgängig**, **Wiederholen**, die Ansichtsumschalter, die Zoom-Einträge, **Farbe aller Ordner**, **Terminal hier öffnen**, **Befehle und Tastenkürzel** und **Info**. Dort liegt auch der Schalter **Letzte Tabs wieder öffnen**.

Klicken Sie mit der rechten Maustaste auf eine Datei oder einen Ordner, oder drücken Sie `Menu` oder `Shift+F10`, um das Kontextmenü zu öffnen. Es zeigt die Befehle, die zur Auswahl passen. Ein Ordner zeigt **In neuem Tab öffnen**, **In neuem Fenster öffnen** und **Farbe dieses Ordners**. Ein Objekt im Papierkorb zeigt **Wiederherstellen**, **Endgültig löschen** und **Eigenschaften**.

Drücken Sie `F1` oder `Ctrl+Shift+P` für die Befehlsliste. Tippen Sie, um sie zu filtern, `Enter` führt den ausgewählten Befehl aus, und `Down` wechselt aus der Suche in die Liste.

## Öffnen, Vorschau und Details

- **Öffnen**: `Enter` öffnet die ausgewählten Objekte. `Ctrl+Enter` öffnet einen Ordner in einem neuen Tab, und `Shift+Enter` in einem neuen Fenster.
- **Öffnen mit**: `Ctrl+O`. Wählen Sie eine Anwendung aus der Liste der Anwendungen für diesen Dateityp.
- **Terminal hier öffnen**: `F4`. ARGVUS Files verwendet das erste Terminal, das es findet, in dieser Reihenfolge: `argvus terminal`, `xdg-terminal-exec`, `kitty`, `foot`, `alacritty`, `ghostty`, `wezterm`, `gnome-terminal`, `konsole` und `xterm`.
- **Vorschau**: Wählen Sie eine Datei aus und drücken Sie `Space`. Eine Textdatei zeigt ihre ersten 128 KiB. Ein Ordner zeigt seine Anzahl an Dateien, seine Anzahl an Ordnern und seine Größe.
- **Eigenschaften**: Drücken Sie `Alt+Enter`. Die Seite zeigt die Angaben und Daten des Objekts. Bei einer Datei zeigt sie außerdem **Besitzer und Gruppe** und **Berechtigungen**, aufgeteilt in **Lesen**, **Schreiben** und **Ausführen** für **Besitzer**, **Gruppe** und **Andere**. Drücken Sie **Berechnen**, um die **SHA-256**-Summe zu erhalten.

### Suche und eingegebener Pfad

- `Ctrl+F` durchsucht den geöffneten Ordner. `Ctrl+Shift+F` durchsucht den Ordner und seine Unterordner.
- Eine Suche zeigt höchstens 5000 Dateien. Schreiben Sie mehr vom Namen, wenn sie zu viele Treffer meldet.
- `Ctrl+L` gibt einen Pfad ein. Solange die Liste den Fokus hat, starten auch `/` oder `~` eine Pfadeingabe.

## Erstellen, umbenennen und kopieren

- **Neuer Ordner**: `Ctrl+Shift+N`, dann den **Ordnername:**. **Neue Datei**: `Ctrl+Alt+N`, dann den **Dateiname:**.
- Ein Name, der nicht verwendet werden kann, zeigt **Dieser Name kann nicht verwendet werden**. Ein belegter Name zeigt **Dieser Name wird bereits verwendet**.
- **Umbenennen**: `F2`. Bei einer Datei geben Sie den **Neuer Name:** ein.

### Mehrere Dateien umbenennen

Wählen Sie mehrere Dateien aus und drücken Sie `F2`. Die Seite hat drei Felder:

- **Suchen**: der Text, der in jedem Namen gesucht wird.
- **Ersetzen durch**: der Text, der ihn ersetzt.
- **Neuer Name**: eine Vorlage. `{name}` ist der alte Name ohne die Endung, und `{n}` ist die Nummer der Datei, ab 1. Wiederholen Sie das `n`, um die Nummer aufzufüllen: `{nnn}` ergibt `001`.

Die Endung bleibt erhalten. Die Seite zeigt den neuen Namen jeder Datei, bevor Sie ihn anwenden. Ein Name, der nicht verwendet werden kann, oder einer, den zwei Dateien teilen würden, wird abgelehnt und nicht angewendet.

### Kopieren, ausschneiden, einfügen und Verknüpfungen

- **Kopieren** `Ctrl+C`, **Ausschneiden** `Ctrl+X`, **Einfügen** `Ctrl+V`.
- **Als Verknüpfung einfügen**: `Ctrl+Shift+V`. **Duplizieren**: `Ctrl+Shift+D`. **Pfad kopieren**: `Ctrl+Shift+C`.
- Die Zwischenablage nutzt die Formate der Dateiverwaltungen von GNOME und KDE.

### Namenskonflikte

Wenn der Zielordner bereits eine Datei mit demselben Namen hat, zeigt die Seite **„{name}“ ist in diesem Ordner bereits vorhanden** die Optionen **Ersetzen**, **Überspringen**, **Beide behalten** (die neue Datei erhält einen Namen wie `name (1)`) und **Abbrechen**. Hat ein Ordner denselben Namen, lautet die Auswahl **Zusammenführen**, was die beiden Ordner vereint. Setzen Sie den Haken bei **Für die nächsten ebenso**, um die Antwort auch für die übrigen zu verwenden.

## Vorgänge, Fehler und die Warteschlange

Kopieren, Verschieben, Löschen und ähnliche Vorgänge laufen nacheinander in einer Warteschlange. Jeder Vorgang hat eine Zeile mit seinem Fortschritt und einer Schaltfläche zum Abbrechen.

Wenn Sie ein Fenster mit unfertigen Vorgängen schließen, fragt ARGVUS Files zuerst **Nicht beendete Vorgänge: {count}. Anhalten und das Fenster schließen?**.

Eine Datei, bei der es nicht klappt, zeigt eine kurze Meldung mit dem Grund, etwa **Es ist nicht genug Platz vorhanden** oder **Sie haben keine Berechtigung**. Mehrere fehlgeschlagene Dateien öffnen die Seite **Dateien mit Problemen**, die jede Datei und ihren Grund auflistet.

## Papierkorb

- **In den Papierkorb verschieben**: `Delete`. Die Dateien bleiben im Papierkorb, bis Sie ihn leeren.
- **Papierkorb** in der Seitenliste zeigt den Papierkorb. Wählen Sie ein Objekt aus und wählen Sie **Wiederherstellen**, um es an seinen Platz zurückzulegen.
- **Papierkorb leeren** fragt zuerst: **Objekte im Papierkorb endgültig löschen ({count})? Das kann nicht rückgängig gemacht werden.**
- **Endgültig löschen**: `Shift+Delete`. Es fragt zuerst **„{name}“ endgültig löschen? Das kann nicht rückgängig gemacht werden.**.

## Rückgängig und wiederholen

- `Ctrl+Z` (**Rückgängig**) und `Ctrl+Shift+Z` oder `Ctrl+Y` (**Wiederholen**). Der Verlauf speichert 100 Schritte, solange das Fenster offen ist.
- Das Rückgängigmachen eines Verschiebens oder Umbenennens stellt die Dateien wieder her. Das Rückgängigmachen eines Kopierens, einer Verknüpfung, einer Komprimierung oder eines Entpackens verschiebt die neuen Dateien in den Papierkorb. Das Rückgängigmachen eines Verschiebens in den Papierkorb stellt sie wieder her.
- Ein endgültiges Löschen und **Papierkorb leeren** können nicht rückgängig gemacht werden.

## Komprimieren und entpacken

- **Komprimieren**: `Ctrl+Alt+C`, für Dateien in einem Ordner. Geben Sie den **Name des Archivs:** ein. Der Name muss mit `zip`, `tar.zst`, `tar.gz`, `tar.xz` oder `7z` enden. In einer Suche über Unterordner ist es nicht verfügbar.
- **Hier entpacken**: `Ctrl+Alt+E`. Es ist verfügbar, wenn jede ausgewählte Datei ein Archiv ist. ARGVUS Files liest Archive mit `bsdtar` (aus `libarchive`). Ein Archiv mit nur einem Objekt legt dieses Objekt in den Ordner. Andere Archive werden in einen Ordner entpackt, der nach dem Archiv benannt ist. Ein belegter Name bekommt eine Nummer, etwa `name (1)`.

## Symbole

ARGVUS Files hat eigene Zeichnungen, die in `/usr/share/argvus/files/icons/` in drei Sätzen liegen:

- **dunkle** und **helle** farbige Zeichnungen. Ein heller Designhintergrund nutzt den hellen Satz, ein dunkler den dunklen.
- **Symbolische** Zeichnungen für die Seitenliste und die Schaltflächen. Die Seitenliste zeichnet sie in der Akzentfarbe des Designs, die Schaltflächen in der Textfarbe. Beide folgen dem Design.

Ordner erhalten eine Zeichnung anhand ihres Namens:

- Ihr persönlicher Ordner hat eine eigene Zeichnung, ebenso **Desktop**, **Documents**, **Downloads**, **Pictures**, **Music**, **Videos**, **Templates** und **Public**, in der Sprache Ihres Systems.
- Übliche Namen haben eigene Zeichnungen. `Projects` zeigt `folder-projects`, `.git` zeigt `folder-git`, `Scripts` oder `bin` zeigt `folder-scripts`, `Notes` zeigt `folder-notes`, und `Backups` zeigt `folder-backup`.
- Ein Ordner, den Sie nicht lesen können, zeigt ein Schloss. Ein symbolischer Link auf einen Ordner und ein versteckter Ordner haben eigene Zeichnungen. Jeder andere Ordner zeigt die einfache Ordnerzeichnung.

Dateien erhalten die Zeichnung ihres Typs. Eine PDF-Datei, ein Archiv, eine Quelldatei oder eine Schrift hat eine eigene Zeichnung, ebenso ein defekter symbolischer Link.

Fehlt eine Zeichnung, nutzt ARGVUS Files das Symbol des System-Icon-Designs. Bilder zeigen ein Vorschaubild.

## Ordnerfarben

Eine Ordnerfarbe ändert nur die Zeichnung des Ordners. Andere Programme sehen sie nicht.

### Einem oder mehreren Ordnern eine Farbe geben

1. Wählen Sie die Ordner aus. Klicken Sie mit der rechten Maustaste auf sie, oder drücken Sie `F1` und suchen Sie den Befehl. Wählen Sie **Farbe dieses Ordners**.
2. Auf der Farbseite ist die aktuelle Farbe ausgewählt. Wählen Sie eine Farbe, dann ändern sich die Ordner sofort.

### Allen Ordnern eine Farbe geben

Öffnen Sie das Fenstermenü und wählen Sie **Farbe aller Ordner**, oder suchen Sie den Befehl mit `F1`. Die Seite ist dieselbe. Sie gilt für jeden Ordner, der keine eigene Farbe hat.

### Die Farbseite

Die Seite bietet **Standard**, **Farbe des Designs** (die Akzentfarbe Ihres ARGVUS-Designs), **Blau**, **Cyan**, **Grün**, **Gelb**, **Orange**, **Rot**, **Rosa**, **Lila**, **Braun** und **Grau**. **Standard** hebt die Auswahl auf.

Wechseln Sie zwischen den Farben mit den Pfeiltasten und drücken Sie `Enter`, oder klicken Sie auf eine Farbe. Die Seite schließt sich, sobald Sie wählen.

Der Hinweis von **Farbe dieses Ordners** lautet **Nur für die ausgewählten Ordner. Standard folgt der Farbe aller Ordner.** Der Hinweis von **Farbe aller Ordner** lautet **Für alle Ordner ohne eigene Farbe. Standard gibt jeder Ordnerart ihre Farbe.**

### Welche Farbe gilt

Ein Ordner zeigt die erste der folgenden Farben, die gesetzt ist:

1. Seine eigene Farbe.
2. Die Farbe aller Ordner.
3. Seine gezeichnete Farbe.

### Was mit einer Farbe passiert

- **Umbenennen oder Verschieben** in ARGVUS Files: Die Farbe wandert mit dem Ordner und mit den Ordnern darin.
- **Rückgängig** eines Umbenennens oder Verschiebens: Die Farbe kehrt ebenfalls zurück.
- **In den Papierkorb verschieben**: Die Farbe bleibt erhalten und kommt zurück, wenn der Ordner wiederhergestellt wird.
- **Endgültig löschen**: Die Farbe wird entfernt.
- **Kopieren**: Die Kopie erhält die Farbe nicht.
- **Ein anderes Programm** verschiebt oder benennt den Ordner um: Die Farbe bleibt beim alten Pfad, daher zeigt der Ordner die Farbe aller Ordner oder seine gezeichnete Farbe.

Farben werden in `$XDG_STATE_HOME/argvus/files/folder-colors.toml` gespeichert (standardmäßig `~/.local/state/argvus/files/folder-colors.toml`). Andere offene Fenster zeigen eine Änderung, wenn sie erneut geöffnet werden. Die Dateiauswahl nutzt dieselben Farben.

## Dateiauswahl

Anwendungen öffnen die Dateiauswahl, wenn sie über das Portal nach einer Datei fragen. Sie starten sie nicht selbst.

- **Öffnen** einer oder mehrerer Dateien oder eines Ordners, oder **Speichern** einer Datei mit einem **Name:**, oder mehrerer Dateien auf einmal.
- Die Liste **Anzeigen:** enthält die Filter, nach Muster oder nach Typ. Die Anwendung kann unter der Liste Kontrollkästchen und Menüs ergänzen.
- **Schreibgeschützt öffnen** erscheint beim Öffnen von Dateien.
- Beim Speichern über einen belegten Namen fragt **„{name}“ ist bereits vorhanden. Ersetzen?** mit **Ersetzen** und **Abbrechen**. Beim Speichern mehrerer Dateien erhält ein belegter Name eine Nummer, etwa `name (1)`.
- Die Dateiauswahl zeigt die Orte der Dateiverwaltung, außer dem **Papierkorb** und den nicht eingebundenen Datenträgern. Sie hat dieselbe Suche, dieselben Ansichten, versteckte Dateien, dieselbe Sortierung, dieselben Symbole und Ordnerfarben.

| Taste | Aktion |
|---|---|
| `Ctrl+Enter` | Die ausgewählten Dateien wählen |
| `Escape` | Zuerst die Frage oder den Pfad schließen, dann die Suche leeren, dann die Dateiauswahl schließen |
| `Ctrl+L` | Einen Pfad eingeben |
| `Ctrl+F` | Im Ordner suchen |
| `Ctrl+H` | Versteckte Dateien ein- oder ausblenden |
| `Ctrl+G` | Zwischen Liste und Raster wechseln |
| `Ctrl+Shift+N` | Neuer Ordner |
| `Alt+Up`, `Alt+Left`, `Alt+Right`, `Alt+Home` | Übergeordneter Ordner, zurück, vor, persönlicher Ordner |
| `Backspace` | Übergeordneter Ordner, solange die Liste den Fokus hat |
| `/`, `~` | Einen Pfad eingeben, solange die Liste den Fokus hat |
| `F5` | Den Ordner erneut einlesen |
| `Down` | Die Suche verlassen und zur Dateiliste wechseln |

### Den ARGVUS-Dateiauswähler für Anwendungen festlegen

Der ARGVUS-Desktop bevorzugt diese Dateiauswahl, mit GTK als Ersatz:

```text
org.freedesktop.impl.portal.FileChooser=argvus;gtk
```

Um zur GTK-Dateiauswahl zurückzukehren, legen Sie `~/.config/xdg-desktop-portal/hyprland-portals.conf` an. Die Datei ersetzt die Systemdatei, daher muss sie die gesamte Konfiguration enthalten:

```ini
[preferred]
default=hyprland;gtk
org.freedesktop.impl.portal.FileChooser=gtk
```

Starten Sie danach `systemctl --user restart xdg-desktop-portal`.

## Standard-Dateiverwaltung

1. Öffnen Sie das **Kontrollzentrum**, dann **Standard-Apps**.
2. Wählen Sie die Kategorie **Dateimanager**.
3. Wählen Sie **ARGVUS Files**.

Die Kategorie listet **superfile** zuerst. ARGVUS Files registriert `org.freedesktop.FileManager1` nicht, daher können Anwendungen es nicht bitten, eine Datei anzuzeigen. Verwenden Sie dafür `argvus-files --select FILE`.

## Befehlszeile

```bash
argvus-files [PATH]...
argvus-files --select FILE
argvus-files --split DIR1 DIR2
argvus-files --completions zsh
```

| Option | Aktion |
|---|---|
| `PATH` | Ein Ordner, eine Datei oder eine Adresse wie `trash:///` oder `sftp://host/`. Jede öffnet sich in einem Tab |
| `-s`, `--select` | Öffnet den Ordner jedes Pfads mit der ausgewählten Datei |
| `--split` | Öffnet die ersten beiden Ordner nebeneinander |
| `--completions SHELL` | Gibt das Vervollständigungsskript einer Shell aus |
| `-h`, `--help` | Zeigt die Hilfe |
| `-V`, `--version` | Zeigt die Version |

Ohne Pfad öffnet sich der persönliche Ordner oder, wenn **Letzte Tabs wieder öffnen** aktiv ist, die Ordner des letzten Fensters, die noch existieren. Ein Pfad, der keine vorhandene Datei ist, öffnet sich als Ordner.

Das Programm der Dateiauswahl akzeptiert nur `-h` und `-V`: `/usr/lib/xdg-desktop-portal-argvus --help`.

## Tastenkürzel

Die erste Taste jeder Zeile ist die, die die Menüs anzeigen. Tasten, die auf Dateien wirken, tun nichts, solange ein Textfeld die Tastatur hat.

### Öffnen und Anzeigen

| Taste | Aktion |
|---|---|
| `Enter` | Die ausgewählten Objekte öffnen |
| `Ctrl+Enter` | In neuem Tab öffnen |
| `Shift+Enter` | In neuem Fenster öffnen |
| `Ctrl+O` | Öffnen mit |
| `Space` | Vorschau |
| `Alt+Enter` | Eigenschaften |
| `F4` | Terminal hier öffnen |
| `F1`, `Ctrl+Shift+P` | Befehle und Tastenkürzel |
| `Ctrl+H` | Versteckte Dateien |
| `Ctrl+G` | Liste oder Raster |
| `Ctrl+Plus`, `Ctrl+=`, `Ctrl+KP_Add` | Größer |
| `Ctrl+Minus`, `Ctrl+KP_Subtract` | Kleiner |
| `Ctrl+0`, `Ctrl+KP_0` | Normale Größe |
| `F9` | Seitenliste |
| `F5`, `Ctrl+R` | Aktualisieren |

### Navigieren

| Taste | Aktion |
|---|---|
| `Alt+Left`, `Alt+Right` | Zurück, vor |
| `Alt+Up` | Übergeordneter Ordner |
| `Alt+Home` | Persönlicher Ordner |
| `Ctrl+L` | Pfad eingeben |
| `Ctrl+F` | Im Ordner suchen |
| `Ctrl+Shift+F` | In den Unterordnern suchen |
| `Backspace` | Übergeordneter Ordner, solange die Liste den Fokus hat |
| `/`, `~` | Einen Pfad beginnen, solange die Liste den Fokus hat |

### Tabs, Fenster und Bereiche

| Taste | Aktion |
|---|---|
| `Ctrl+T` | Neuer Tab |
| `Ctrl+W` | Tab schließen |
| `Ctrl+Shift+T` | Geschlossenen Tab wieder öffnen |
| `Ctrl+Tab`, `Ctrl+Page_Down` | Nächster Tab |
| `Ctrl+Shift+Tab`, `Ctrl+Page_Up` | Vorheriger Tab |
| `Ctrl+N` | Neues Fenster |
| `F3` | Zwei Bereiche |
| `F6` | Anderer Bereich |
| `Shift+F5` | In den anderen Bereich kopieren |
| `Shift+F6` | In den anderen Bereich verschieben |
| `Ctrl+Q` | Fenster schließen |

### Dateien erstellen und ändern

| Taste | Aktion |
|---|---|
| `Ctrl+Shift+N` | Neuer Ordner |
| `Ctrl+Alt+N` | Neue Datei |
| `F2` | Umbenennen |
| `Ctrl+X`, `Ctrl+C`, `Ctrl+V` | Ausschneiden, kopieren, einfügen |
| `Ctrl+Shift+V` | Als Verknüpfung einfügen |
| `Ctrl+Shift+D` | Duplizieren |
| `Ctrl+Shift+C` | Pfad kopieren |
| `Ctrl+D` | Zu Favoriten hinzufügen oder daraus entfernen |
| `Delete`, `KP_Delete` | In den Papierkorb verschieben |
| `Shift+Delete`, `Shift+KP_Delete` | Endgültig löschen |
| `Ctrl+Alt+C` | Komprimieren |
| `Ctrl+Alt+E` | Hier entpacken |
| `Ctrl+Z` | Rückgängig |
| `Ctrl+Shift+Z`, `Ctrl+Y` | Wiederholen |
| `Ctrl+A`, `Ctrl+Shift+A`, `Ctrl+I` | Alles auswählen, Auswahl aufheben, Auswahl umkehren |
| `Menu`, `Shift+F10` | Kontextmenü |

`Escape` schließt das, was offen ist, in dieser Reihenfolge: eine Frage, eine Seite, den Pfad oder die Suche, die Meldung und dann die Auswahl. Das Fenster schließt es nie.

## Wo Daten gespeichert werden

```text
$XDG_STATE_HOME/argvus/files/manager.toml        (Standard: ~/.local/state/argvus/files/manager.toml)
$XDG_STATE_HOME/argvus/files/chooser.toml        (Standard: ~/.local/state/argvus/files/chooser.toml)
$XDG_STATE_HOME/argvus/files/folder-colors.toml  (Standard: ~/.local/state/argvus/files/folder-colors.toml)
$XDG_CONFIG_HOME/gtk-3.0/bookmarks               (Standard: ~/.config/gtk-3.0/bookmarks)
```

- `manager.toml` speichert Ansicht, versteckte Dateien, Ordner zuerst, Zoom, Seitenliste, Sortierung, die Ordner der letzten Tabs und **Letzte Tabs wieder öffnen**.
- `chooser.toml` speichert Ansicht, versteckte Dateien, Sortierung und den letzten Ordner der Dateiauswahl.
- `folder-colors.toml` speichert die Ordnerfarben.
- `gtk-3.0/bookmarks` speichert die Favoriten.

Die Fenstergröße wird nicht gespeichert, weil der Compositor sie bestimmt.

## Abhängigkeiten

Erforderlich: `gcc-libs`, `gdk-pixbuf2`, `glib2`, `glibc`, `gtk4`, `hicolor-icon-theme`, `libarchive`, `pango` und `xdg-desktop-portal`.

Optional: `argvus` (das Design und die Sprache von ARGVUS sowie `argvus files`) und `gvfs` (der Papierkorb, die Geräte und die Netzwerkorte).

## Grenzen

- Der Verlauf für Rückgängig hat 100 Schritte und wird nur gespeichert, solange das Fenster offen ist.
- Eine Suche zeigt höchstens 5000 Dateien. Eine Textvorschau zeigt die ersten 128 KiB.
- Ein endgültiges Löschen kann nicht rückgängig gemacht werden.
- Anwendungen, die das Portal nicht nutzen, behalten ihren eigenen Dateidialog.

## Fehlerbehebung

- **Der Papierkorb, die Geräte oder die Netzwerkorte fehlen**: Installieren Sie `gvfs`. Ohne es zeigt der Papierkorb **Der Papierkorb kann nicht gelesen werden**, und diese Orte zeigen **Die Dateien dieses Orts sind ohne den GVfs-Ordner nicht verfügbar**.
- **Beim Verschieben in den Papierkorb erscheint „Dieser Ort hat keinen Papierkorb. Es wurde nichts gelöscht.“**: Installieren Sie `gvfs`.
- **Terminal hier öffnen zeigt „Es konnte kein Terminal geöffnet werden“**: Keines der Terminals in der Liste ist installiert. Installieren Sie eines, etwa `kitty` oder `foot`.
- **Öffnen zeigt „Keine Anwendung öffnet: {name}“**: Für diesen Dateityp ist keine Anwendung festgelegt. Verwenden Sie **Öffnen mit**.
- **Ein Ordner zeigt „Der Ordner dieser Datei existiert nicht“**: Die Datei wurde verschoben oder gelöscht.
- **Eine Änderung zeigt „Sie können hier nicht schreiben“ oder „Der Datenträger ist schreibgeschützt“**: Prüfen Sie die Berechtigungen des Ordners oder des Datenträgers.
- **Eine Anwendung zeigt ihren eigenen Dialog**: Sie nutzt das Portal nicht und daher nicht die Dateiauswahl von ARGVUS. Prüfen Sie, ob `xdg-desktop-portal` läuft.
- **GTK öffnet sich statt der Dateiauswahl von ARGVUS**: Prüfen Sie `~/.config/xdg-desktop-portal/hyprland-portals.conf`. Wenn die Datei existiert, ersetzt sie die Systemeinstellung.
- **Ein Ordner hat seine Farbe verloren, nachdem ein anderes Programm ihn verschoben hat**: Die Farbe bleibt beim alten Pfad. Wählen Sie die Farbe erneut.
