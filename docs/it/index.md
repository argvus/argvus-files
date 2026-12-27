---
title: ARGVUS Files
description: Sfoglia, apri e modifica file e cartelle, scegli file per le applicazioni e assegna colori propri alle cartelle.
---

# ARGVUS Files

ARGVUS Files è il gestore di file del desktop ARGVUS. Offre anche il selettore di file, la finestra che le applicazioni mostrano quando aprono o salvano un file. Entrambi funzionano solo sul tuo computer.

ARGVUS Files è un progetto indipendente. Funziona senza il desktop ARGVUS. Con il pacchetto `argvus`, usa il tema e la lingua di ARGVUS, e `argvus files` lo avvia.

Il pacchetto contiene due programmi:

- **Il gestore di file**, `argvus-files`. Ogni avvio apre una propria finestra.
- **Il selettore di file**, `xdg-desktop-portal-argvus`. Non lo avvii tu. Lo avvia un’applicazione quando chiede un file.

## Avviare il gestore di file

Apri **ARGVUS Files** dal menu delle applicazioni, oppure esegui uno di questi comandi in un terminale:

```bash
argvus-files                      # la cartella personale
argvus files                      # lo stesso, con il pacchetto argvus
```

Le altre opzioni sono in [Riga di comando](#riga-di-comando).

## La finestra

- **Elenco laterale**: in quest’ordine, **Recenti**, **Cartella personale**, le cartelle comuni che esistono (**Desktop**, **Documents**, **Downloads**, **Pictures**, **Music**, **Videos**), **Cestino**, poi il titolo **Preferiti** e il titolo **Dispositivi**. **File system** è la prima voce sotto **Dispositivi**, seguita dai volumi montati. Premi `F9` (**Elenco laterale**) per mostrare o nascondere l’elenco.
- **Preferiti**: `Ctrl+D` (**Aggiungi o rimuovi dai preferiti**) agisce sulla cartella selezionata, o sulla cartella aperta quando non è selezionata una sola cartella. I preferiti sono condivisi con le applicazioni GTK.
- **Barra del percorso**: `Alt+Left` e `Alt+Right` vanno indietro e avanti, `Alt+Up` va alla **Cartella superiore**, e `Alt+Home` va alla cartella personale.
- **Schede**: `Ctrl+T` (**Nuova scheda**), `Ctrl+W` (**Chiudi la scheda**), `Ctrl+Shift+T` (**Riapri la scheda chiusa**). `Ctrl+Tab` e `Ctrl+Page_Down` vanno alla scheda successiva, `Ctrl+Shift+Tab` e `Ctrl+Page_Up` a quella precedente.
- **Due riquadri**: `F3` (**Due riquadri**) divide la finestra, e `F6` (**Altro riquadro**) passa da un riquadro all’altro. `Shift+F5` e `Shift+F6` copiano o spostano i file selezionati nell’altro riquadro.
- **Riga di stato**: mostra **Elementi: {count}**, **Selezionati: {count}** e lo spazio libero del disco.

### Elenco, griglia, ordinamento e zoom

- `Ctrl+G` alterna tra elenco e griglia.
- L’elenco ha le colonne **Nome**, **Dimensione**, **Tipo** e **Modificato**. Una ricerca aggiunge **Posizione**. Clicca sull’intestazione di una colonna per ordinare in base a essa.
- La vista ha cinque dimensioni di zoom. `Ctrl+Plus` (**Più grande**), `Ctrl+Minus` (**Più piccolo**) e `Ctrl+0` (**Dimensione normale**) lo cambiano.
- `Ctrl+H` (**File nascosti**) mostra o nasconde i file nascosti. **Prima le cartelle** è un interruttore nel menu della finestra.

### Menu della finestra, menu contestuale ed elenco comandi

Il menu della finestra contiene **Nuova scheda**, **Nuova finestra**, **Nuova cartella**, **Nuovo file**, **Annulla l’operazione**, **Ripeti**, i cambi di vista, le voci di zoom, **Colore di tutte le cartelle**, **Apri un terminale qui**, **Comandi e scorciatoie** e **Informazioni**. Anche l’interruttore **Riapri le ultime schede** è lì.

Fai clic destro su un file o una cartella, oppure premi `Menu` o `Shift+F10`, per aprire il menu contestuale. Mostra i comandi adatti alla selezione. Una cartella mostra **Apri in una nuova scheda**, **Apri in una nuova finestra** e **Colore di questa cartella**. Un elemento del cestino mostra **Ripristina**, **Elimina definitivamente** e **Proprietà**.

Premi `F1` o `Ctrl+Shift+P` per l’elenco dei comandi. Scrivi per filtrarlo, `Enter` esegue il comando selezionato, e `Down` passa dalla ricerca all’elenco.

## Aprire, visualizzare in anteprima e ispezionare

- **Apri**: `Enter` apre gli elementi selezionati. `Ctrl+Enter` apre una cartella in una nuova scheda, e `Shift+Enter` in una nuova finestra.
- **Apri con**: `Ctrl+O`. Scegli un’applicazione dall’elenco delle applicazioni per questo tipo di file.
- **Apri un terminale qui**: `F4`. ARGVUS Files usa il primo terminale che trova, in quest’ordine: `argvus terminal`, `xdg-terminal-exec`, `kitty`, `foot`, `alacritty`, `ghostty`, `wezterm`, `gnome-terminal`, `konsole` e `xterm`.
- **Anteprima**: seleziona un file e premi `Space`. Un file di testo mostra i primi 128 KiB. Una cartella mostra il numero di file, il numero di cartelle e la dimensione.
- **Proprietà**: premi `Alt+Enter`. La pagina mostra i dati e le date dell’elemento. Per un file mostra anche **Proprietario e gruppo** e **Permessi**, divisi in **Lettura**, **Scrittura** ed **Esecuzione** per **Proprietario**, **Gruppo** e **Altri**. Premi **Calcola** per ottenere la somma **SHA-256**.

### Ricerca e percorso digitato

- `Ctrl+F` cerca nella cartella aperta. `Ctrl+Shift+F` cerca nella cartella e nelle sottocartelle.
- Una ricerca mostra al massimo 5000 file. Scrivi altre lettere del nome quando segnala troppi risultati.
- `Ctrl+L` digita un percorso. Con l’elenco attivo, anche `/` o `~` avviano un percorso.

## Creare, rinominare e copiare

- **Nuova cartella**: `Ctrl+Shift+N`, poi il **Nome della cartella:**. **Nuovo file**: `Ctrl+Alt+N`, poi il **Nome del file:**.
- Un nome che non può essere usato mostra **Questo nome non può essere usato**. Un nome già in uso mostra **Questo nome è già in uso**.
- **Rinomina**: `F2`. Per un solo file, scrivi il **Nuovo nome:**.

### Rinominare più file

Seleziona più file e premi `F2`. La pagina ha tre campi:

- **Trova**: il testo da cercare in ogni nome.
- **Sostituisci con**: il testo che lo sostituisce.
- **Nuovo nome**: un modello. `{name}` è il vecchio nome senza estensione, e `{n}` è il numero del file, a partire da 1. Ripeti la `n` per completare con zeri: `{nnn}` dà `001`.

L’estensione resta. La pagina mostra il nuovo nome di ogni file prima di applicarlo. Un nome che non può essere usato, o che due file avrebbero in comune, viene rifiutato e non applicato.

### Copiare, tagliare, incollare e collegamenti

- **Copia** `Ctrl+C`, **Taglia** `Ctrl+X`, **Incolla** `Ctrl+V`.
- **Incolla come collegamento**: `Ctrl+Shift+V`. **Duplica**: `Ctrl+Shift+D`. **Copia il percorso**: `Ctrl+Shift+C`.
- Gli appunti usano i formati dei gestori di file GNOME e KDE.

### Conflitti di nomi

Quando la cartella di destinazione ha già un file con lo stesso nome, la pagina **“{name}” esiste già in questa cartella** offre **Sostituisci**, **Salta**, **Mantieni entrambi** (il nuovo file riceve un nome come `name (1)`) e **Annulla**. Quando una cartella ha lo stesso nome, la scelta è **Unisci**, che fonde le due. Seleziona **Fai lo stesso per i prossimi** per usare la risposta anche per gli altri.

## Operazioni, errori e coda

Copie, spostamenti, eliminazioni e lavori simili vengono eseguiti uno dopo l’altro in una coda. Ognuno ha una riga con il suo avanzamento e un pulsante per annullarlo.

Chiudendo una finestra con lavori non terminati, appare prima la domanda **Operazioni non terminate: {count}. Fermarle e chiudere la finestra?**.

Un file che fallisce mostra un breve messaggio con il motivo, come **Non c’è spazio sufficiente** o **Non hai il permesso**. Più file con errori aprono la pagina **File con problemi**, che elenca ogni file e il suo motivo.

## Cestino

- **Sposta nel cestino**: `Delete`. I file restano nel cestino finché non lo svuoti.
- **Cestino** nell’elenco laterale mostra il cestino. Seleziona un elemento e scegli **Ripristina** per rimetterlo al suo posto.
- **Svuota il cestino** chiede prima: **Eliminare definitivamente gli elementi del cestino ({count})? Non si può annullare.**
- **Elimina definitivamente**: `Shift+Delete`. Chiede prima **Eliminare “{name}” definitivamente? Non si può annullare.**.

## Annullare e ripetere

- `Ctrl+Z` (**Annulla l’operazione**) e `Ctrl+Shift+Z` o `Ctrl+Y` (**Ripeti**). La cronologia conserva 100 passi finché la finestra è aperta.
- Annullare uno spostamento o una rinomina rimette a posto i file. Annullare una copia, un collegamento, una compressione o un’estrazione sposta i nuovi file nel cestino. Annullare lo spostamento nel cestino li ripristina.
- Un’eliminazione definitiva e **Svuota il cestino** non si possono annullare.

## Comprimere ed estrarre

- **Comprimi**: `Ctrl+Alt+C`, per i file di una stessa cartella. Scrivi il **Nome dell’archivio:**. Il nome deve terminare con `zip`, `tar.zst`, `tar.gz`, `tar.xz` o `7z`. Non è disponibile in una ricerca nelle sottocartelle.
- **Estrai qui**: `Ctrl+Alt+E`. È disponibile quando tutti i file selezionati sono archivi. ARGVUS Files legge gli archivi con `bsdtar` (da `libarchive`). Un archivio con un solo elemento mette quell’elemento nella cartella. Gli altri archivi vengono estratti in una cartella con il nome dell’archivio. Un nome già in uso riceve un numero, come `name (1)`.

## Icone

ARGVUS Files ha disegni propri, salvati in `/usr/share/argvus/files/icons/` in tre set:

- Disegni a colori **dark** e **light**. Uno sfondo di tema chiaro usa il set light, e uno sfondo di tema scuro usa il set dark.
- Disegni **symbolic** per l’elenco laterale e i pulsanti. L’elenco laterale li disegna nel colore di accento del tema, e i pulsanti nel colore del testo. Entrambi seguono il tema.

Le cartelle ricevono un disegno in base al nome:

- La tua cartella personale ha un disegno proprio, e così anche **Desktop**, **Documents**, **Downloads**, **Pictures**, **Music**, **Videos**, **Templates** e **Public**, nella lingua del tuo sistema.
- I nomi comuni hanno un disegno proprio. `Projects` mostra `folder-projects`, `.git` mostra `folder-git`, `Scripts` o `bin` mostrano `folder-scripts`, `Notes` mostra `folder-notes`, e `Backups` mostra `folder-backup`.
- Una cartella che non puoi leggere mostra un lucchetto. Un collegamento simbolico a una cartella e una cartella nascosta hanno disegni propri. Ogni altra cartella mostra il disegno semplice di cartella.

I file ricevono il disegno del loro tipo. Un PDF, un archivio, un file sorgente o un font ha un disegno proprio, e così anche un collegamento simbolico rotto.

Quando manca un disegno, ARGVUS Files usa l’icona del tema di icone del sistema. Le immagini mostrano una miniatura.

## Colori delle cartelle

Un colore di cartella cambia solo il disegno della cartella. Gli altri programmi non lo vedono.

### Assegnare un colore a una o più cartelle

1. Seleziona le cartelle. Fai clic destro su di esse, oppure premi `F1` e cerca il comando. Scegli **Colore di questa cartella**.
2. Nella pagina dei colori, il colore attuale è selezionato. Scegli un colore, e le cartelle cambiano subito.

### Assegnare un colore a tutte le cartelle

Apri il menu della finestra e scegli **Colore di tutte le cartelle**, oppure trovalo con `F1`. La pagina è la stessa. Si applica a ogni cartella che non ha un colore proprio.

### La pagina dei colori

La pagina offre **Predefinito**, **Colore del tema** (l’accento del tuo tema ARGVUS), **Blu**, **Ciano**, **Verde**, **Giallo**, **Arancione**, **Rosso**, **Rosa**, **Viola**, **Marrone** e **Grigio**. **Predefinito** rimuove la scelta.

Spostati tra i colori con le frecce e premi `Enter`, oppure fai clic su un colore. La pagina si chiude quando scegli.

Il suggerimento di **Colore di questa cartella** dice **Solo per le cartelle selezionate. Predefinito segue il colore di tutte le cartelle.** Il suggerimento di **Colore di tutte le cartelle** dice **Per tutte le cartelle senza un colore proprio. Predefinito dà a ogni tipo di cartella il suo colore.**

### Quale colore prevale

Una cartella mostra il primo di questi che è impostato:

1. Il suo colore proprio.
2. Il colore di tutte le cartelle.
3. Il suo colore disegnato.

### Cosa succede a un colore

- **Rinomina o sposta** in ARGVUS Files: il colore segue la cartella e le cartelle al suo interno.
- **Annulla** una rinomina o uno spostamento: anche il colore torna indietro.
- **Sposta nel cestino**: il colore viene mantenuto, e torna quando la cartella viene ripristinata.
- **Elimina definitivamente**: il colore viene rimosso.
- **Copia**: la copia non riceve il colore.
- **Un altro programma** sposta o rinomina la cartella: il colore resta con il vecchio percorso, e la cartella mostra il colore di tutte le cartelle o il suo colore disegnato.

I colori sono salvati in `$XDG_STATE_HOME/argvus/files/folder-colors.toml` (per impostazione predefinita, `~/.local/state/argvus/files/folder-colors.toml`). Le altre finestre aperte mostrano una modifica quando vengono riaperte. Il selettore di file usa gli stessi colori.

## Selettore di file

Le applicazioni aprono il selettore quando chiedono un file tramite il portale. Non lo avvii a mano.

- **Apri** uno o più file o una cartella, oppure **salva** un file con un **Nome:**, o più file insieme.
- L’elenco **Mostra:** contiene i filtri, per modello o per tipo. L’applicazione può aggiungere caselle e menu sotto l’elenco.
- **Apri in sola lettura** appare quando apri dei file.
- Salvare sopra un nome già in uso chiede **“{name}” esiste già. Sostituirlo?** con **Sostituisci** e **Annulla**. Salvare più file dà un numero a un nome già in uso, come `name (1)`.
- Il selettore mostra i luoghi del gestore di file, tranne il **Cestino** e i volumi non montati. Ha la stessa ricerca, le stesse viste, gli stessi file nascosti, lo stesso ordinamento, le stesse icone e gli stessi colori di cartella.

| Tasto | Azione |
|---|---|
| `Ctrl+Enter` | Scegli i file selezionati |
| `Escape` | Chiudi prima la domanda o il percorso, poi cancella la ricerca, poi chiudi il selettore |
| `Ctrl+L` | Digita un percorso |
| `Ctrl+F` | Cerca nella cartella |
| `Ctrl+H` | Mostra o nascondi i file nascosti |
| `Ctrl+G` | Alterna tra elenco e griglia |
| `Ctrl+Shift+N` | Nuova cartella |
| `Alt+Up`, `Alt+Left`, `Alt+Right`, `Alt+Home` | Cartella superiore, indietro, avanti, cartella personale |
| `Backspace` | Cartella superiore, con l’elenco attivo |
| `/`, `~` | Digita un percorso, con l’elenco attivo |
| `F5` | Rileggi la cartella |
| `Down` | Esci dalla ricerca verso l’elenco dei file |

### Usare il selettore ARGVUS per le applicazioni

Il desktop ARGVUS preferisce questo selettore, con GTK come alternativa:

```text
org.freedesktop.impl.portal.FileChooser=argvus;gtk
```

Per tornare al selettore GTK, crea `~/.config/xdg-desktop-portal/hyprland-portals.conf`. Sostituisce il file di sistema, quindi deve contenere la configurazione completa:

```ini
[preferred]
default=hyprland;gtk
org.freedesktop.impl.portal.FileChooser=gtk
```

Poi esegui `systemctl --user restart xdg-desktop-portal`.

## Gestore di file predefinito

1. Apri il **Centro di controllo**, poi **App predefinite**.
2. Scegli la categoria **Gestore file**.
3. Seleziona **ARGVUS Files**.

La categoria elenca per prima **superfile**. ARGVUS Files non registra `org.freedesktop.FileManager1`, quindi le applicazioni non possono chiedergli di mostrare un file. Per questo usa `argvus-files --select FILE`.

## Riga di comando

```bash
argvus-files [PATH]...
argvus-files --select FILE
argvus-files --split DIR1 DIR2
argvus-files --completions zsh
```

| Opzione | Azione |
|---|---|
| `PATH` | Una cartella, un file o un indirizzo come `trash:///` o `sftp://host/`. Ognuno si apre in una scheda |
| `-s`, `--select` | Apre la cartella di ogni percorso con il file scelto |
| `--split` | Apre le prime due cartelle affiancate |
| `--completions SHELL` | Stampa lo script di completamento di una shell |
| `-h`, `--help` | Mostra l’aiuto |
| `-V`, `--version` | Mostra la versione |

Senza percorso, si apre la cartella personale oppure, quando **Riapri le ultime schede** è attivo, le cartelle dell’ultima finestra che esistono ancora. Un percorso che non è un file esistente si apre come cartella.

Il programma del selettore accetta solo `-h` e `-V`: `/usr/lib/xdg-desktop-portal-argvus --help`.

## Scorciatoie da tastiera

Il primo tasto di ogni riga è quello che mostrano i menu. I tasti che agiscono sui file non fanno nulla mentre un campo di testo ha la tastiera.

### Apertura e visualizzazione

| Tasto | Azione |
|---|---|
| `Enter` | Apri gli elementi selezionati |
| `Ctrl+Enter` | Apri in una nuova scheda |
| `Shift+Enter` | Apri in una nuova finestra |
| `Ctrl+O` | Apri con |
| `Space` | Anteprima |
| `Alt+Enter` | Proprietà |
| `F4` | Apri un terminale qui |
| `F1`, `Ctrl+Shift+P` | Comandi e scorciatoie |
| `Ctrl+H` | File nascosti |
| `Ctrl+G` | Elenco o griglia |
| `Ctrl+Plus`, `Ctrl+=`, `Ctrl+KP_Add` | Più grande |
| `Ctrl+Minus`, `Ctrl+KP_Subtract` | Più piccolo |
| `Ctrl+0`, `Ctrl+KP_0` | Dimensione normale |
| `F9` | Elenco laterale |
| `F5`, `Ctrl+R` | Aggiorna |

### Spostarsi

| Tasto | Azione |
|---|---|
| `Alt+Left`, `Alt+Right` | Indietro, avanti |
| `Alt+Up` | Cartella superiore |
| `Alt+Home` | Cartella personale |
| `Ctrl+L` | Scrivi il percorso |
| `Ctrl+F` | Cerca nella cartella |
| `Ctrl+Shift+F` | Cerca nelle sottocartelle |
| `Backspace` | Cartella superiore, con l’elenco attivo |
| `/`, `~` | Avvia un percorso, con l’elenco attivo |

### Schede, finestre e riquadri

| Tasto | Azione |
|---|---|
| `Ctrl+T` | Nuova scheda |
| `Ctrl+W` | Chiudi la scheda |
| `Ctrl+Shift+T` | Riapri la scheda chiusa |
| `Ctrl+Tab`, `Ctrl+Page_Down` | Scheda successiva |
| `Ctrl+Shift+Tab`, `Ctrl+Page_Up` | Scheda precedente |
| `Ctrl+N` | Nuova finestra |
| `F3` | Due riquadri |
| `F6` | Altro riquadro |
| `Shift+F5` | Copia nell’altro riquadro |
| `Shift+F6` | Sposta nell’altro riquadro |
| `Ctrl+Q` | Chiudi la finestra |

### Creare e modificare file

| Tasto | Azione |
|---|---|
| `Ctrl+Shift+N` | Nuova cartella |
| `Ctrl+Alt+N` | Nuovo file |
| `F2` | Rinomina |
| `Ctrl+X`, `Ctrl+C`, `Ctrl+V` | Taglia, copia, incolla |
| `Ctrl+Shift+V` | Incolla come collegamento |
| `Ctrl+Shift+D` | Duplica |
| `Ctrl+Shift+C` | Copia il percorso |
| `Ctrl+D` | Aggiungi o rimuovi dai preferiti |
| `Delete`, `KP_Delete` | Sposta nel cestino |
| `Shift+Delete`, `Shift+KP_Delete` | Elimina definitivamente |
| `Ctrl+Alt+C` | Comprimi |
| `Ctrl+Alt+E` | Estrai qui |
| `Ctrl+Z` | Annulla l’operazione |
| `Ctrl+Shift+Z`, `Ctrl+Y` | Ripeti |
| `Ctrl+A`, `Ctrl+Shift+A`, `Ctrl+I` | Seleziona tutto, annulla la selezione, inverti la selezione |
| `Menu`, `Shift+F10` | Menu contestuale |

`Escape` chiude ciò che è aperto, in quest’ordine: una domanda, una pagina, il percorso o la ricerca, il messaggio e infine la selezione. Non chiude mai la finestra.

## Dove vengono salvati i dati

```text
$XDG_STATE_HOME/argvus/files/manager.toml        (predefinito: ~/.local/state/argvus/files/manager.toml)
$XDG_STATE_HOME/argvus/files/chooser.toml        (predefinito: ~/.local/state/argvus/files/chooser.toml)
$XDG_STATE_HOME/argvus/files/folder-colors.toml  (predefinito: ~/.local/state/argvus/files/folder-colors.toml)
$XDG_CONFIG_HOME/gtk-3.0/bookmarks               (predefinito: ~/.config/gtk-3.0/bookmarks)
```

- `manager.toml` salva la vista, i file nascosti, le cartelle prima, lo zoom, l’elenco laterale, l’ordinamento, le cartelle delle ultime schede e **Riapri le ultime schede**.
- `chooser.toml` salva la vista del selettore, i file nascosti, l’ordinamento e l’ultima cartella.
- `folder-colors.toml` salva i colori delle cartelle.
- `gtk-3.0/bookmarks` salva i preferiti.

Le dimensioni della finestra non vengono salvate, perché decide il compositore.

## Dipendenze

Obbligatorie: `gcc-libs`, `gdk-pixbuf2`, `glib2`, `glibc`, `gtk4`, `hicolor-icon-theme`, `libarchive`, `pango` e `xdg-desktop-portal`.

Opzionali: `argvus` (il tema e la lingua di ARGVUS, e `argvus files`) e `gvfs` (il cestino, i dispositivi e i luoghi di rete).

## Limiti

- La cronologia di annullamento conta 100 passi ed è mantenuta solo finché la finestra è aperta.
- Una ricerca mostra al massimo 5000 file. Un’anteprima di testo mostra i primi 128 KiB.
- Un’eliminazione definitiva non si può annullare.
- Le applicazioni che non usano il portale mantengono la propria finestra di dialogo per i file.

## Risoluzione dei problemi

- **Mancano il cestino, i dispositivi o i luoghi di rete**: installa `gvfs`. Senza di esso, il cestino mostra **Impossibile leggere il cestino**, e questi luoghi mostrano **I file di questa posizione non sono disponibili senza la cartella GVfs**.
- **Spostare nel cestino mostra "Questa posizione non ha un cestino. Nulla è stato eliminato."**: installa `gvfs`.
- **Apri un terminale qui mostra "Impossibile aprire un terminale"**: nessuno dei terminali nell’elenco è installato. Installane uno, come `kitty` o `foot`.
- **Apri mostra "Nessuna applicazione apre: {name}"**: non c’è un’applicazione impostata per questo tipo di file. Usa **Apri con**.
- **Una cartella mostra "La cartella di questo file non esiste"**: il file è stato spostato o eliminato.
- **Una modifica mostra "Non puoi scrivere qui" o "Il disco è in sola lettura"**: controlla i permessi della cartella, o del disco.
- **Un’applicazione mostra la propria finestra di dialogo**: non usa il portale, quindi non usa il selettore ARGVUS. Verifica che `xdg-desktop-portal` sia in esecuzione.
- **GTK si apre al posto del selettore ARGVUS**: controlla `~/.config/xdg-desktop-portal/hyprland-portals.conf`. Quando esiste, sostituisce l’impostazione di sistema.
- **Una cartella ha perso il colore dopo che un altro programma l’ha spostata**: il colore resta con il vecchio percorso. Scegli di nuovo il colore.
