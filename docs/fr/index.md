---
title: ARGVUS Files
description: Parcourez, ouvrez et modifiez fichiers et dossiers, choisissez des fichiers pour les applications et donnez une couleur propre aux dossiers.
---

# ARGVUS Files

ARGVUS Files est le gestionnaire de fichiers du bureau ARGVUS. Il fournit aussi le sélecteur de fichiers, la fenêtre que les applications affichent lorsqu’elles ouvrent ou enregistrent un fichier. Les deux fonctionnent uniquement sur votre ordinateur.

ARGVUS Files est un projet indépendant. Il fonctionne sans le bureau ARGVUS. Avec le paquet `argvus`, il utilise le thème et la langue de ARGVUS, et `argvus files` le lance.

Le paquet contient deux programmes :

- **Le gestionnaire de fichiers**, `argvus-files`. Chaque lancement ouvre sa propre fenêtre.
- **Le sélecteur de fichiers**, `xdg-desktop-portal-argvus`. Vous ne le lancez pas. Une application le lance lorsqu’elle demande un fichier.

## Lancer le gestionnaire de fichiers

Ouvrez **ARGVUS Files** depuis le menu des applications, ou exécutez l’une de ces commandes dans un terminal :

```bash
argvus-files                      # le dossier personnel
argvus files                      # la même chose, avec le paquet argvus
```

Les autres options se trouvent dans [Ligne de commande](#ligne-de-commande).

## La fenêtre

- **Liste latérale** : dans cet ordre, **Récents**, **Dossier personnel**, les dossiers habituels qui existent (**Desktop**, **Documents**, **Downloads**, **Pictures**, **Music**, **Videos**), **Corbeille**, puis le titre **Favoris** et le titre **Périphériques**. **Système de fichiers** est la première entrée sous **Périphériques**, suivie des volumes montés. Appuyez sur `F9` (**Liste latérale**) pour afficher ou masquer la liste.
- **Favoris** : `Ctrl+D` (**Ajouter aux favoris ou les retirer**) agit sur le dossier sélectionné, ou sur le dossier ouvert lorsqu’aucun dossier unique n’est sélectionné. Les favoris sont partagés avec les applications GTK.
- **Barre de chemin** : `Alt+Left` et `Alt+Right` reculent et avancent, `Alt+Up` va au **Dossier parent**, et `Alt+Home` va au dossier personnel.
- **Onglets** : `Ctrl+T` (**Nouvel onglet**), `Ctrl+W` (**Fermer l’onglet**), `Ctrl+Shift+T` (**Rouvrir l’onglet fermé**). `Ctrl+Tab` et `Ctrl+Page_Down` vont à l’onglet suivant, `Ctrl+Shift+Tab` et `Ctrl+Page_Up` à l’onglet précédent.
- **Deux volets** : `F3` (**Deux volets**) partage la fenêtre, et `F6` (**Autre volet**) passe d’un volet à l’autre. `Shift+F5` et `Shift+F6` copient ou déplacent les fichiers sélectionnés vers l’autre volet.
- **Ligne d’état** : affiche **Éléments : {count}**, **Sélectionnés : {count}** et l’espace libre du disque.

### Liste, grille, tri et zoom

- `Ctrl+G` bascule entre la liste et la grille.
- La liste comporte les colonnes **Nom**, **Taille**, **Type** et **Modifié**. Une recherche ajoute **Emplacement**. Cliquez sur l’en-tête d’une colonne pour trier selon elle.
- L’affichage propose cinq tailles de zoom. `Ctrl+Plus` (**Plus grand**), `Ctrl+Minus` (**Plus petit**) et `Ctrl+0` (**Taille normale**) le modifient.
- `Ctrl+H` (**Fichiers cachés**) affiche ou masque les fichiers cachés. **Dossiers en premier** est un interrupteur du menu de la fenêtre.

### Menu de la fenêtre, menu contextuel et liste des commandes

Le menu de la fenêtre contient **Nouvel onglet**, **Nouvelle fenêtre**, **Nouveau dossier**, **Nouveau fichier**, **Annuler l’action**, **Rétablir**, les changements d’affichage, les éléments de zoom, **Couleur de tous les dossiers**, **Ouvrir un terminal ici**, **Commandes et raccourcis** et **À propos**. L’interrupteur **Rouvrir les derniers onglets** s’y trouve aussi.

Faites un clic droit sur un fichier ou un dossier, ou appuyez sur `Menu` ou `Shift+F10`, pour ouvrir le menu contextuel. Il affiche les commandes adaptées à la sélection. Un dossier affiche **Ouvrir dans un nouvel onglet**, **Ouvrir dans une nouvelle fenêtre** et **Couleur de ce dossier**. Un élément de la corbeille affiche **Restaurer**, **Supprimer définitivement** et **Propriétés**.

Appuyez sur `F1` ou `Ctrl+Shift+P` pour la liste des commandes. Saisissez du texte pour filtrer la liste, `Enter` exécute la commande sélectionnée, et `Down` passe de la recherche à la liste.

## Ouvrir, prévisualiser et inspecter

- **Ouvrir** : `Enter` ouvre les éléments sélectionnés. `Ctrl+Enter` ouvre un dossier dans un nouvel onglet, et `Shift+Enter` dans une nouvelle fenêtre.
- **Ouvrir avec** : `Ctrl+O`. Choisissez une application dans la liste des applications pour ce type de fichier.
- **Ouvrir un terminal ici** : `F4`. ARGVUS Files utilise le premier terminal trouvé, dans cet ordre : `argvus terminal`, `xdg-terminal-exec`, `kitty`, `foot`, `alacritty`, `ghostty`, `wezterm`, `gnome-terminal`, `konsole` et `xterm`.
- **Aperçu** : sélectionnez un fichier et appuyez sur `Space`. Un fichier texte affiche ses 128 premiers KiB. Un dossier affiche son nombre de fichiers, son nombre de dossiers et sa taille.
- **Propriétés** : appuyez sur `Alt+Enter`. La page affiche les informations et les dates de l’élément. Pour un fichier, elle affiche aussi **Propriétaire et groupe** et **Autorisations**, réparties en **Lire**, **Écrire** et **Exécuter** pour **Propriétaire**, **Groupe** et **Autres**. Appuyez sur **Calculer** pour obtenir la somme **SHA-256**.

### Recherche et chemin saisi

- `Ctrl+F` recherche dans le dossier ouvert. `Ctrl+Shift+F` recherche dans le dossier et ses sous-dossiers.
- Une recherche affiche au maximum 5000 fichiers. Saisissez davantage du nom lorsqu’elle indique trop de résultats.
- `Ctrl+L` saisit un chemin. Lorsque la liste a le focus, `/` ou `~` lancent aussi la saisie d’un chemin.

## Créer, renommer et copier

- **Nouveau dossier** : `Ctrl+Shift+N`, puis le **Nom du dossier :**. **Nouveau fichier** : `Ctrl+Alt+N`, puis le **Nom du fichier :**.
- Un nom qui ne peut pas être utilisé affiche **Ce nom ne peut pas être utilisé**. Un nom déjà pris affiche **Ce nom est déjà utilisé**.
- **Renommer** : `F2`. Pour un seul fichier, saisissez le **Nouveau nom :**.

### Renommer plusieurs fichiers

Sélectionnez plusieurs fichiers et appuyez sur `F2`. La page comporte trois champs :

- **Rechercher** : le texte à chercher dans chaque nom.
- **Remplacer par** : le texte qui le remplace.
- **Nouveau nom** : un modèle. `{name}` est l’ancien nom sans l’extension, et `{n}` est le numéro du fichier, à partir de 1. Répétez le `n` pour compléter par des zéros : `{nnn}` donne `001`.

L’extension reste. La page affiche le nouveau nom de chaque fichier avant de l’appliquer. Un nom qui ne peut pas être utilisé, ou que deux fichiers partageraient, est refusé et n’est pas appliqué.

### Copier, couper, coller et liens

- **Copier** `Ctrl+C`, **Couper** `Ctrl+X`, **Coller** `Ctrl+V`.
- **Coller comme lien** : `Ctrl+Shift+V`. **Dupliquer** : `Ctrl+Shift+D`. **Copier le chemin** : `Ctrl+Shift+C`.
- Le presse-papiers utilise les formats des gestionnaires de fichiers GNOME et KDE.

### Conflits de noms

Lorsque le dossier de destination contient déjà un fichier portant le même nom, la page **« {name} » existe déjà dans ce dossier** propose **Remplacer**, **Ignorer**, **Garder les deux** (le nouveau fichier reçoit un nom comme `name (1)`) et **Annuler**. Lorsqu’un dossier porte le même nom, le choix est **Réunir**, qui fusionne les deux. Cochez **Faire de même pour les suivants** pour appliquer la réponse aux autres.

## Opérations, erreurs et file d’attente

Les copies, les déplacements, les suppressions et les travaux similaires s’exécutent l’un après l’autre dans une file d’attente. Chacun a une ligne avec sa progression et un bouton pour l’annuler.

Lorsque vous fermez une fenêtre dont le travail n’est pas terminé, la question **Opérations en cours : {count}. Les arrêter et fermer la fenêtre ?** s’affiche d’abord.

Un fichier en échec affiche un court message avec la raison, comme **L’espace est insuffisant** ou **Vous n’avez pas l’autorisation**. Plusieurs fichiers en échec ouvrent la page **Fichiers avec des problèmes**, qui liste chaque fichier et sa raison.

## Corbeille

- **Mettre à la corbeille** : `Delete`. Les fichiers restent dans la corbeille jusqu’à ce que vous la vidiez.
- **Corbeille** dans la liste latérale affiche la corbeille. Sélectionnez un élément et choisissez **Restaurer** pour le remettre à sa place.
- **Vider la corbeille** demande d’abord : **Supprimer définitivement les éléments de la corbeille ({count}) ? Cette action est irréversible.**
- **Supprimer définitivement** : `Shift+Delete`. Il demande d’abord **Supprimer « {name} » définitivement ? Cette action est irréversible.**.

## Annuler et rétablir

- `Ctrl+Z` (**Annuler l’action**) et `Ctrl+Shift+Z` ou `Ctrl+Y` (**Rétablir**). L’historique conserve 100 étapes tant que la fenêtre est ouverte.
- Annuler un déplacement ou un renommage remet les fichiers à leur place. Annuler une copie, un lien, une compression ou une extraction envoie les nouveaux fichiers à la corbeille. Annuler un envoi à la corbeille les restaure.
- Une suppression définitive et **Vider la corbeille** ne peuvent pas être annulées.

## Compresser et extraire

- **Compresser** : `Ctrl+Alt+C`, pour des fichiers d’un même dossier. Saisissez le **Nom de l’archive :**. Le nom doit se terminer par `zip`, `tar.zst`, `tar.gz`, `tar.xz` ou `7z`. L’action n’est pas disponible dans une recherche sur les sous-dossiers.
- **Extraire ici** : `Ctrl+Alt+E`. Elle est disponible lorsque tous les fichiers sélectionnés sont des archives. ARGVUS Files lit les archives avec `bsdtar` (de `libarchive`). Une archive ne contenant qu’un élément place cet élément dans le dossier. Les autres archives sont extraites dans un dossier portant le nom de l’archive. Un nom déjà pris reçoit un numéro, comme `name (1)`.

## Icônes

ARGVUS Files dispose de ses propres dessins, stockés dans `/usr/share/argvus/files/icons/` en trois jeux :

- Des dessins en couleur **dark** et **light**. Un fond de thème clair utilise le jeu light, et un fond de thème sombre utilise le jeu dark.
- Des dessins **symbolic** pour la liste latérale et les boutons. La liste latérale les dessine dans la couleur d’accent du thème, et les boutons dans la couleur du texte. Les deux suivent le thème.

Les dossiers reçoivent un dessin selon leur nom :

- Votre dossier personnel a son propre dessin, et il en va de même pour **Desktop**, **Documents**, **Downloads**, **Pictures**, **Music**, **Videos**, **Templates** et **Public**, dans la langue de votre système.
- Les noms courants ont leur propre dessin. `Projects` affiche `folder-projects`, `.git` affiche `folder-git`, `Scripts` ou `bin` affichent `folder-scripts`, `Notes` affiche `folder-notes`, et `Backups` affiche `folder-backup`.
- Un dossier que vous ne pouvez pas lire affiche un cadenas. Un lien symbolique vers un dossier et un dossier caché ont leur propre dessin. Tout autre dossier affiche le dessin simple de dossier.

Les fichiers reçoivent le dessin de leur type. Un PDF, une archive, un fichier source ou une police a son propre dessin, de même qu’un lien symbolique cassé.

Lorsqu’un dessin manque, ARGVUS Files utilise l’icône du thème d’icônes du système. Les images affichent une miniature.

## Couleurs des dossiers

Une couleur de dossier ne modifie que le dessin du dossier. Les autres programmes ne la voient pas.

### Donner une couleur à un ou plusieurs dossiers

1. Sélectionnez les dossiers. Faites un clic droit dessus, ou appuyez sur `F1` et recherchez la commande. Choisissez **Couleur de ce dossier**.
2. Sur la page des couleurs, la couleur actuelle est sélectionnée. Choisissez une couleur, et les dossiers changent aussitôt.

### Donner une couleur à tous les dossiers

Ouvrez le menu de la fenêtre et choisissez **Couleur de tous les dossiers**, ou trouvez-le avec `F1`. La page est la même. Elle s’applique à chaque dossier qui n’a pas de couleur propre.

### La page des couleurs

La page propose **Par défaut**, **Couleur du thème** (l’accent de votre thème ARGVUS), **Bleu**, **Cyan**, **Vert**, **Jaune**, **Orange**, **Rouge**, **Rose**, **Violet**, **Marron** et **Gris**. **Par défaut** supprime le choix.

Déplacez-vous entre les couleurs avec les flèches et appuyez sur `Enter`, ou cliquez sur une couleur. La page se ferme lorsque vous choisissez.

L’indication de **Couleur de ce dossier** dit **Seulement pour les dossiers sélectionnés. Par défaut suit la couleur de tous les dossiers.** L’indication de **Couleur de tous les dossiers** dit **Pour tous les dossiers sans couleur propre. Par défaut donne à chaque type de dossier sa couleur.**

### Quelle couleur l’emporte

Un dossier affiche la première de ces couleurs qui est définie :

1. Sa couleur propre.
2. La couleur de tous les dossiers.
3. Sa couleur dessinée.

### Ce qui arrive à une couleur

- **Renommer ou déplacer** dans ARGVUS Files : la couleur suit le dossier et les dossiers qu’il contient.
- **Annuler** un renommage ou un déplacement : la couleur revient aussi.
- **Mettre à la corbeille** : la couleur est conservée, et revient lorsque le dossier est restauré.
- **Supprimer définitivement** : la couleur est supprimée.
- **Copier** : la copie ne reçoit pas la couleur.
- **Un autre programme** déplace ou renomme le dossier : la couleur reste associée à l’ancien chemin, et le dossier affiche la couleur de tous les dossiers ou sa couleur dessinée.

Les couleurs sont enregistrées dans `$XDG_STATE_HOME/argvus/files/folder-colors.toml` (par défaut, `~/.local/state/argvus/files/folder-colors.toml`). Les autres fenêtres ouvertes affichent une modification lorsqu’elles sont rouvertes. Le sélecteur de fichiers utilise les mêmes couleurs.

## Sélecteur de fichiers

Les applications ouvrent le sélecteur lorsqu’elles demandent un fichier par le portail. Vous ne le lancez pas à la main.

- **Ouvrir** un ou plusieurs fichiers ou un dossier, ou **enregistrer** un fichier avec un **Nom :**, ou plusieurs fichiers à la fois.
- La liste **Afficher :** contient les filtres, par motif ou par type. L’application peut ajouter des cases à cocher et des menus sous la liste.
- **Ouvrir en lecture seule** apparaît lorsque vous ouvrez des fichiers.
- Enregistrer par-dessus un nom déjà pris demande **« {name} » existe déjà. Le remplacer ?** avec **Remplacer** et **Annuler**. Enregistrer plusieurs fichiers donne un numéro à un nom déjà pris, comme `name (1)`.
- Le sélecteur affiche les emplacements du gestionnaire de fichiers, sauf la **Corbeille** et les volumes non montés. Il offre la même recherche, les mêmes affichages, les mêmes fichiers cachés, le même tri, les mêmes icônes et les mêmes couleurs de dossier.

| Touche | Action |
|---|---|
| `Ctrl+Enter` | Choisir les fichiers sélectionnés |
| `Escape` | Fermer d’abord la question ou le chemin, puis effacer la recherche, puis fermer le sélecteur |
| `Ctrl+L` | Saisir un chemin |
| `Ctrl+F` | Rechercher dans le dossier |
| `Ctrl+H` | Afficher ou masquer les fichiers cachés |
| `Ctrl+G` | Basculer entre liste et grille |
| `Ctrl+Shift+N` | Nouveau dossier |
| `Alt+Up`, `Alt+Left`, `Alt+Right`, `Alt+Home` | Dossier parent, retour, avance, dossier personnel |
| `Backspace` | Dossier parent, lorsque la liste a le focus |
| `/`, `~` | Saisir un chemin, lorsque la liste a le focus |
| `F5` | Relire le dossier |
| `Down` | Quitter la recherche pour la liste des fichiers |

### Faire du sélecteur ARGVUS celui que les applications utilisent

Le bureau ARGVUS préfère ce sélecteur, GTK servant de solution de repli :

```text
org.freedesktop.impl.portal.FileChooser=argvus;gtk
```

Pour revenir au sélecteur GTK, créez `~/.config/xdg-desktop-portal/hyprland-portals.conf`. Il remplace le fichier du système, il doit donc contenir toute la configuration :

```ini
[preferred]
default=hyprland;gtk
org.freedesktop.impl.portal.FileChooser=gtk
```

Exécutez ensuite `systemctl --user restart xdg-desktop-portal`.

## Gestionnaire de fichiers par défaut

1. Ouvrez le **Centre de contrôle**, puis **Applications par défaut**.
2. Choisissez la catégorie **Gestionnaire de fichiers**.
3. Sélectionnez **ARGVUS Files**.

La catégorie liste d’abord **superfile**. ARGVUS Files n’enregistre pas `org.freedesktop.FileManager1`, donc les applications ne peuvent pas lui demander d’afficher un fichier. Pour cela, utilisez `argvus-files --select FILE`.

## Ligne de commande

```bash
argvus-files [PATH]...
argvus-files --select FILE
argvus-files --split DIR1 DIR2
argvus-files --completions zsh
```

| Option | Action |
|---|---|
| `PATH` | Un dossier, un fichier ou une adresse comme `trash:///` ou `sftp://host/`. Chacun s’ouvre dans un onglet |
| `-s`, `--select` | Ouvre le dossier de chaque chemin avec le fichier choisi |
| `--split` | Ouvre les deux premiers dossiers côte à côte |
| `--completions SHELL` | Affiche le script de complétion d’un shell |
| `-h`, `--help` | Affiche l’aide |
| `-V`, `--version` | Affiche la version |

Sans chemin, le dossier personnel s’ouvre ou, lorsque **Rouvrir les derniers onglets** est activé, les dossiers de la dernière fenêtre encore existants. Un chemin qui n’est pas un fichier existant s’ouvre comme un dossier.

Le programme du sélecteur accepte uniquement `-h` et `-V` : `/usr/lib/xdg-desktop-portal-argvus --help`.

## Raccourcis clavier

La première touche de chaque ligne est celle qu’affichent les menus. Les touches qui agissent sur les fichiers ne font rien tant qu’un champ de texte a le clavier.

### Ouvrir et afficher

| Touche | Action |
|---|---|
| `Enter` | Ouvrir les éléments sélectionnés |
| `Ctrl+Enter` | Ouvrir dans un nouvel onglet |
| `Shift+Enter` | Ouvrir dans une nouvelle fenêtre |
| `Ctrl+O` | Ouvrir avec |
| `Space` | Aperçu |
| `Alt+Enter` | Propriétés |
| `F4` | Ouvrir un terminal ici |
| `F1`, `Ctrl+Shift+P` | Commandes et raccourcis |
| `Ctrl+H` | Fichiers cachés |
| `Ctrl+G` | Liste ou grille |
| `Ctrl+Plus`, `Ctrl+=`, `Ctrl+KP_Add` | Plus grand |
| `Ctrl+Minus`, `Ctrl+KP_Subtract` | Plus petit |
| `Ctrl+0`, `Ctrl+KP_0` | Taille normale |
| `F9` | Liste latérale |
| `F5`, `Ctrl+R` | Actualiser |

### Se déplacer

| Touche | Action |
|---|---|
| `Alt+Left`, `Alt+Right` | Retour, avance |
| `Alt+Up` | Dossier parent |
| `Alt+Home` | Dossier personnel |
| `Ctrl+L` | Écrire le chemin |
| `Ctrl+F` | Rechercher dans le dossier |
| `Ctrl+Shift+F` | Rechercher dans les sous-dossiers |
| `Backspace` | Dossier parent, lorsque la liste a le focus |
| `/`, `~` | Commencer un chemin, lorsque la liste a le focus |

### Onglets, fenêtres et volets

| Touche | Action |
|---|---|
| `Ctrl+T` | Nouvel onglet |
| `Ctrl+W` | Fermer l’onglet |
| `Ctrl+Shift+T` | Rouvrir l’onglet fermé |
| `Ctrl+Tab`, `Ctrl+Page_Down` | Onglet suivant |
| `Ctrl+Shift+Tab`, `Ctrl+Page_Up` | Onglet précédent |
| `Ctrl+N` | Nouvelle fenêtre |
| `F3` | Deux volets |
| `F6` | Autre volet |
| `Shift+F5` | Copier vers l’autre volet |
| `Shift+F6` | Déplacer vers l’autre volet |
| `Ctrl+Q` | Fermer la fenêtre |

### Créer et modifier des fichiers

| Touche | Action |
|---|---|
| `Ctrl+Shift+N` | Nouveau dossier |
| `Ctrl+Alt+N` | Nouveau fichier |
| `F2` | Renommer |
| `Ctrl+X`, `Ctrl+C`, `Ctrl+V` | Couper, copier, coller |
| `Ctrl+Shift+V` | Coller comme lien |
| `Ctrl+Shift+D` | Dupliquer |
| `Ctrl+Shift+C` | Copier le chemin |
| `Ctrl+D` | Ajouter aux favoris ou les retirer |
| `Delete`, `KP_Delete` | Mettre à la corbeille |
| `Shift+Delete`, `Shift+KP_Delete` | Supprimer définitivement |
| `Ctrl+Alt+C` | Compresser |
| `Ctrl+Alt+E` | Extraire ici |
| `Ctrl+Z` | Annuler l’action |
| `Ctrl+Shift+Z`, `Ctrl+Y` | Rétablir |
| `Ctrl+A`, `Ctrl+Shift+A`, `Ctrl+I` | Tout sélectionner, effacer la sélection, inverser la sélection |
| `Menu`, `Shift+F10` | Menu contextuel |

`Escape` ferme ce qui est ouvert, dans cet ordre : une question, une page, le chemin ou la recherche, le message, puis la sélection. Il ne ferme jamais la fenêtre.

## Où les données sont enregistrées

```text
$XDG_STATE_HOME/argvus/files/manager.toml        (par défaut : ~/.local/state/argvus/files/manager.toml)
$XDG_STATE_HOME/argvus/files/chooser.toml        (par défaut : ~/.local/state/argvus/files/chooser.toml)
$XDG_STATE_HOME/argvus/files/folder-colors.toml  (par défaut : ~/.local/state/argvus/files/folder-colors.toml)
$XDG_CONFIG_HOME/gtk-3.0/bookmarks               (par défaut : ~/.config/gtk-3.0/bookmarks)
```

- `manager.toml` conserve l’affichage, les fichiers cachés, les dossiers en premier, le zoom, la liste latérale, le tri, les dossiers des derniers onglets et **Rouvrir les derniers onglets**.
- `chooser.toml` conserve l’affichage du sélecteur, les fichiers cachés, le tri et le dernier dossier.
- `folder-colors.toml` conserve les couleurs des dossiers.
- `gtk-3.0/bookmarks` conserve les favoris.

La taille de la fenêtre n’est pas enregistrée, car c’est le compositeur qui la définit.

## Dépendances

Obligatoires : `gcc-libs`, `gdk-pixbuf2`, `glib2`, `glibc`, `gtk4`, `hicolor-icon-theme`, `libarchive`, `pango` et `xdg-desktop-portal`.

Facultatives : `argvus` (le thème et la langue de ARGVUS, et `argvus files`) et `gvfs` (la corbeille, les périphériques et les emplacements réseau).

## Limites

- L’historique d’annulation compte 100 étapes et n’est conservé que tant que la fenêtre est ouverte.
- Une recherche affiche au maximum 5000 fichiers. Un aperçu de texte affiche les 128 premiers KiB.
- Une suppression définitive ne peut pas être annulée.
- Les applications qui n’utilisent pas le portail conservent leur propre boîte de dialogue de fichiers.

## Dépannage

- **La corbeille, les périphériques ou les emplacements réseau sont absents** : installez `gvfs`. Sans lui, la corbeille affiche **Impossible de lire la corbeille**, et ces emplacements affichent **Les fichiers de cet emplacement ne sont pas disponibles sans le dossier GVfs**.
- **Mettre à la corbeille affiche « Cet emplacement n’a pas de corbeille. Rien n’a été supprimé. »** : installez `gvfs`.
- **Ouvrir un terminal ici affiche « Impossible d’ouvrir un terminal »** : aucun des terminaux de la liste n’est installé. Installez-en un, comme `kitty` ou `foot`.
- **Ouvrir affiche « Aucune application n’ouvre : {name} »** : aucune application n’est définie pour ce type de fichier. Utilisez **Ouvrir avec**.
- **Un dossier affiche « Le dossier de ce fichier n’existe pas »** : le fichier a été déplacé ou supprimé.
- **Une modification affiche « Vous ne pouvez pas écrire ici » ou « Le disque est en lecture seule »** : vérifiez les autorisations du dossier, ou du disque.
- **Une application affiche sa propre boîte de dialogue** : elle n’utilise pas le portail, donc pas le sélecteur ARGVUS. Vérifiez que `xdg-desktop-portal` est lancé.
- **GTK s’ouvre à la place du sélecteur ARGVUS** : vérifiez `~/.config/xdg-desktop-portal/hyprland-portals.conf`. Lorsqu’il existe, il remplace le réglage du système.
- **Un dossier a perdu sa couleur après qu’un autre programme l’a déplacé** : la couleur reste associée à l’ancien chemin. Choisissez à nouveau la couleur.
