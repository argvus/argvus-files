---
title: ARGVUS Files
description: Navegue, abra e altere ficheiros e pastas, escolha ficheiros para as aplicações e dê cores próprias às pastas.
---

# ARGVUS Files

O ARGVUS Files é o gestor de ficheiros do ambiente de trabalho ARGVUS. Também oferece o seletor de ficheiros, a janela que as aplicações mostram quando abrem ou guardam um ficheiro. Os dois funcionam apenas no seu computador.

O ARGVUS Files é um projeto independente. Funciona sem o ambiente de trabalho ARGVUS. Com o pacote `argvus`, usa o tema e o idioma do ARGVUS, e `argvus files` inicia-o.

O pacote tem dois programas:

- **O gestor de ficheiros**, `argvus-files`. Cada arranque abre a sua própria janela.
- **O seletor de ficheiros**, `xdg-desktop-portal-argvus`. Não o inicia. Uma aplicação inicia-o quando pede um ficheiro.

## Iniciar o gestor de ficheiros

Abra **ARGVUS Files** no menu de aplicações, ou execute um destes comandos num terminal:

```bash
argvus-files                      # a pasta pessoal
argvus files                      # o mesmo, com o pacote argvus
```

Outras opções estão em [Linha de comandos](#linha-de-comandos).

## A janela

- **Lista lateral**: por esta ordem, **Recentes**, **Pasta pessoal**, as pastas comuns que existirem (**Desktop**, **Documents**, **Downloads**, **Pictures**, **Music**, **Videos**), **Lixo**, depois o título **Favoritos** e o título **Dispositivos**. **Sistema de ficheiros** é a primeira entrada em **Dispositivos**, seguida dos volumes montados. Prima `F9` (**Lista lateral**) para mostrar ou ocultar a lista.
- **Favoritos**: `Ctrl+D` (**Adicionar ou remover dos favoritos**) atua sobre a pasta selecionada, ou sobre a pasta aberta quando não há uma única pasta selecionada. Os favoritos são partilhados com aplicações GTK.
- **Barra de caminho**: `Alt+Left` e `Alt+Right` recuam e avançam, `Alt+Up` vai para a **Pasta acima**, e `Alt+Home` vai para a pasta pessoal.
- **Separadores**: `Ctrl+T` (**Novo separador**), `Ctrl+W` (**Fechar o separador**), `Ctrl+Shift+T` (**Reabrir o separador fechado**). `Ctrl+Tab` e `Ctrl+Page_Down` vão para o separador seguinte, `Ctrl+Shift+Tab` e `Ctrl+Page_Up` para o anterior.
- **Dois painéis**: `F3` (**Dois painéis**) divide a janela, e `F6` (**Outro painel**) alterna entre os painéis. `Shift+F5` e `Shift+F6` copiam ou movem os ficheiros selecionados para o outro painel.
- **Linha de estado**: mostra **Itens: {count}**, **Selecionados: {count}** e o espaço livre do disco.

### Lista, grelha, ordenação e zoom

- `Ctrl+G` alterna entre a lista e a grelha.
- A lista tem as colunas **Nome**, **Tamanho**, **Tipo** e **Modificado**. Uma pesquisa acrescenta **Localização**. Clique no título de uma coluna para ordenar por ela.
- A vista tem cinco tamanhos de zoom. `Ctrl+Plus` (**Maior**), `Ctrl+Minus` (**Menor**) e `Ctrl+0` (**Tamanho normal**) alteram-no.
- `Ctrl+H` (**Ficheiros ocultos**) mostra ou oculta os ficheiros ocultos. **Pastas primeiro** é um interruptor no menu da janela.

### Menu da janela, menu de contexto e lista de comandos

O menu da janela tem **Novo separador**, **Nova janela**, **Nova pasta**, **Novo ficheiro**, **Anular**, **Refazer**, as mudanças de vista, os itens de zoom, **Cor de todas as pastas**, **Abrir um terminal aqui**, **Comandos e atalhos** e **Acerca**. O interruptor **Reabrir os últimos separadores** também está lá.

Clique com o botão direito num ficheiro ou pasta, ou prima `Menu` ou `Shift+F10`, para abrir o menu de contexto. Mostra os comandos que servem para a seleção. Uma pasta mostra **Abrir num novo separador**, **Abrir numa nova janela** e **Cor desta pasta**. Um item do lixo mostra **Restaurar**, **Eliminar permanentemente** e **Propriedades**.

Prima `F1` ou `Ctrl+Shift+P` para a lista de comandos. Escreva para filtrar, `Enter` executa o comando selecionado, e `Down` passa da pesquisa para a lista.

## Abrir, pré-visualizar e inspecionar

- **Abrir**: `Enter` abre os itens selecionados. `Ctrl+Enter` abre uma pasta num novo separador, e `Shift+Enter` numa nova janela.
- **Abrir com**: `Ctrl+O`. Escolha uma aplicação da lista de aplicações para este tipo de ficheiro.
- **Abrir um terminal aqui**: `F4`. O ARGVUS Files usa o primeiro terminal que encontrar, por esta ordem: `argvus terminal`, `xdg-terminal-exec`, `kitty`, `foot`, `alacritty`, `ghostty`, `wezterm`, `gnome-terminal`, `konsole` e `xterm`.
- **Pré-visualizar**: selecione um ficheiro e prima `Space`. Um ficheiro de texto mostra os primeiros 128 KiB. Uma pasta mostra o número de ficheiros, o número de pastas e o tamanho.
- **Propriedades**: prima `Alt+Enter`. A página mostra os dados e as datas do item. Para um ficheiro mostra também **Dono e grupo** e **Permissões**, divididas em **Ler**, **Escrever** e **Executar** para **Dono**, **Grupo** e **Outros**. Prima **Calcular** para obter a soma **SHA-256**.

### Pesquisa e caminho escrito

- `Ctrl+F` pesquisa na pasta aberta. `Ctrl+Shift+F` pesquisa na pasta e nas subpastas.
- Uma pesquisa mostra no máximo 5000 ficheiros. Escreva mais do nome quando ela indicar resultados em excesso.
- `Ctrl+L` escreve um caminho. Com a lista em foco, `/` ou `~` também iniciam um caminho.

## Criar, mudar o nome e copiar

- **Nova pasta**: `Ctrl+Shift+N`, depois o **Nome da pasta:**. **Novo ficheiro**: `Ctrl+Alt+N`, depois o **Nome do ficheiro:**.
- Um nome que não pode ser usado mostra **Este nome não pode ser usado**. Um nome já ocupado mostra **Este nome já está a ser usado**.
- **Mudar o nome**: `F2`. Para um ficheiro, escreva o **Novo nome:**.

### Mudar o nome de vários ficheiros

Selecione vários ficheiros e prima `F2`. A página tem três campos:

- **Localizar**: o texto a procurar em cada nome.
- **Substituir por**: o texto que o substitui.
- **Novo nome**: um modelo. `{name}` é o nome antigo sem a extensão, e `{n}` é o número do ficheiro, a partir de 1. Repita o `n` para acrescentar zeros: `{nnn}` dá `001`.

A extensão mantém-se. A página mostra o novo nome de cada ficheiro antes de o aplicar. Um nome que não pode ser usado, ou que dois ficheiros teriam em comum, é recusado e não é aplicado.

### Copiar, recortar, colar e ligações

- **Copiar** `Ctrl+C`, **Cortar** `Ctrl+X`, **Colar** `Ctrl+V`.
- **Colar como ligação**: `Ctrl+Shift+V`. **Duplicar**: `Ctrl+Shift+D`. **Copiar o caminho**: `Ctrl+Shift+C`.
- A área de transferência usa os formatos gestores de ficheiros GNOME e KDE.

### Conflitos de nomes

Quando a pasta de destino já tem um ficheiro com o mesmo nome, a página **“{name}” já existe nesta pasta** oferece **Substituir**, **Ignorar**, **Manter ambos** (o novo ficheiro recebe um nome como `name (1)`) e **Cancelar**. Quando uma pasta tem o mesmo nome, a escolha é **Juntar**, que funde as duas. Marque **Fazer o mesmo com os seguintes** para usar a resposta nos restantes.

## Operações, erros e a fila

As cópias, as movimentações, as eliminações e trabalhos semelhantes são executados um a seguir ao outro numa fila. Cada um tem uma linha com o seu progresso e um botão para o cancelar.

Ao fechar uma janela com trabalho por terminar, primeiro pergunta **Operações por terminar: {count}. Parar e fechar a janela?**.

Um ficheiro que falha mostra uma mensagem curta com o motivo, como **Não há espaço suficiente** ou **Não tem permissão**. Vários ficheiros com falhas abrem a página **Ficheiros com problemas**, que lista cada ficheiro e o seu motivo.

## Lixo

- **Mover para o lixo**: `Delete`. Os ficheiros ficam no lixo até o esvaziar.
- **Lixo** na lista lateral mostra o lixo. Selecione um item e escolha **Restaurar** para o repor no seu lugar.
- **Esvaziar o lixo** pergunta primeiro: **Eliminar permanentemente os itens do lixo ({count})? Não é possível anular.**
- **Eliminar permanentemente**: `Shift+Delete`. Pergunta primeiro **Eliminar “{name}” permanentemente? Não é possível anular.**.

## Anular e refazer

- `Ctrl+Z` (**Anular**) e `Ctrl+Shift+Z` ou `Ctrl+Y` (**Refazer**). O histórico guarda 100 passos enquanto a janela estiver aberta.
- Anular uma movimentação ou uma mudança de nome repõe os ficheiros. Anular uma cópia, uma ligação, uma compressão ou uma extração move os ficheiros novos para o lixo. Anular uma ida para o lixo restaura-os.
- Uma eliminação permanente e **Esvaziar o lixo** não podem ser anuladas.

## Comprimir e extrair

- **Comprimir**: `Ctrl+Alt+C`, para ficheiros de uma pasta. Escreva o **Nome do arquivo comprimido:**. O nome deve terminar em `zip`, `tar.zst`, `tar.gz`, `tar.xz` ou `7z`. Não está disponível numa pesquisa pelas subpastas.
- **Extrair aqui**: `Ctrl+Alt+E`. Fica disponível quando todos os ficheiros selecionados são arquivos. O ARGVUS Files lê os arquivos com `bsdtar` (da `libarchive`). Um arquivo com um único item coloca esse item na pasta. Os outros são extraídos para uma pasta com o nome do arquivo. Um nome já ocupado recebe um número, como `name (1)`.

## Ícones

O ARGVUS Files tem desenhos próprios, guardados em `/usr/share/argvus/files/icons/` em três conjuntos:

- Desenhos a cores **dark** e **light**. Um fundo de tema claro usa o conjunto light, e um fundo de tema escuro usa o conjunto dark.
- Desenhos **symbolic** para a lista lateral e os botões. A lista lateral desenha-os na cor de destaque do tema, e os botões na cor do texto. Ambos seguem o tema.

As pastas recebem um desenho pelo nome:

- A sua pasta pessoal tem desenho próprio, e também **Desktop**, **Documents**, **Downloads**, **Pictures**, **Music**, **Videos**, **Templates** e **Public**, no idioma do seu sistema.
- Nomes comuns têm desenho próprio. `Projects` mostra `folder-projects`, `.git` mostra `folder-git`, `Scripts` ou `bin` mostram `folder-scripts`, `Notes` mostra `folder-notes`, e `Backups` mostra `folder-backup`.
- Uma pasta que não pode ler mostra um cadeado. Uma ligação simbólica para uma pasta e uma pasta oculta têm desenhos próprios. Qualquer outra pasta mostra o desenho simples de pasta.

Os ficheiros recebem o desenho do seu tipo. Um PDF, um arquivo, um ficheiro de código-fonte ou um tipo de letra tem desenho próprio, e também uma ligação simbólica partida.

Quando falta um desenho, o ARGVUS Files usa o ícone do tema de ícones do sistema. As imagens mostram uma miniatura.

## Cores das pastas

Uma cor de pasta muda apenas o desenho da pasta. Outros programas não a veem.

### Dar cor a uma ou mais pastas

1. Selecione as pastas. Clique com o botão direito nelas, ou prima `F1` e pesquise o comando. Escolha **Cor desta pasta**.
2. Na página de cores, a cor atual fica selecionada. Escolha uma cor, e as pastas mudam de imediato.

### Dar cor a todas as pastas

Abra o menu da janela e escolha **Cor de todas as pastas**, ou encontre-o com `F1`. A página é a mesma. Aplica-se a cada pasta que não tenha cor própria.

### A página de cores

A página oferece **Predefinição**, **Cor do tema** (o destaque do seu tema ARGVUS), **Azul**, **Ciano**, **Verde**, **Amarelo**, **Laranja**, **Vermelho**, **Cor-de-rosa**, **Roxo**, **Castanho** e **Cinzento**. **Predefinição** remove a escolha.

Mova-se entre as cores com as setas e prima `Enter`, ou clique numa cor. A página fecha ao escolher.

A indicação de **Cor desta pasta** diz **Só para as pastas selecionadas. Predefinição segue a cor de todas as pastas.** A indicação de **Cor de todas as pastas** diz **Para todas as pastas sem cor própria. Predefinição dá a cada tipo de pasta a sua cor.**

### Qual cor prevalece

Uma pasta mostra a primeira destas que estiver definida:

1. A cor própria.
2. A cor de todas as pastas.
3. A cor do seu desenho.

### O que acontece a uma cor

- **Mudar o nome ou mover** no ARGVUS Files: a cor segue a pasta e as pastas dentro dela.
- **Anular** uma mudança de nome ou uma movimentação: a cor também volta.
- **Mover para o lixo**: a cor é mantida, e volta quando a pasta é restaurada.
- **Eliminar permanentemente**: a cor é removida.
- **Copiar**: a cópia não recebe a cor.
- **Outro programa** move ou muda o nome da pasta: a cor fica com o caminho antigo, e a pasta mostra a cor de todas as pastas ou a cor do seu desenho.

As cores são guardadas em `$XDG_STATE_HOME/argvus/files/folder-colors.toml` (por omissão, `~/.local/state/argvus/files/folder-colors.toml`). As outras janelas abertas mostram uma alteração quando forem abertas de novo. O seletor de ficheiros usa as mesmas cores.

## Seletor de ficheiros

As aplicações abrem o seletor quando pedem um ficheiro através do portal. Não o inicia manualmente.

- **Abrir** um ou vários ficheiros ou uma pasta, ou **guardar** um ficheiro com um **Nome:**, ou vários ficheiros de uma vez.
- A lista **Mostrar:** tem os filtros, por padrão ou por tipo. A aplicação pode acrescentar caixas de verificação e menus abaixo da lista.
- **Abrir só para leitura** aparece quando abre ficheiros.
- Guardar por cima de um nome já ocupado pergunta **“{name}” já existe. Substituir?** com **Substituir** e **Cancelar**. Guardar vários ficheiros dá um número a um nome já ocupado, como `name (1)`.
- O seletor mostra os locais do gestor de ficheiros, exceto o **Lixo** e os volumes que não estão montados. Tem a mesma pesquisa, as mesmas vistas, os mesmos ficheiros ocultos, a mesma ordenação, os mesmos ícones e as mesmas cores de pasta.

| Tecla | Ação |
|---|---|
| `Ctrl+Enter` | Escolher os ficheiros selecionados |
| `Escape` | Fechar primeiro a pergunta ou o caminho, depois limpar a pesquisa, depois fechar o seletor |
| `Ctrl+L` | Escrever um caminho |
| `Ctrl+F` | Pesquisar na pasta |
| `Ctrl+H` | Mostrar ou ocultar os ficheiros ocultos |
| `Ctrl+G` | Alternar entre lista e grelha |
| `Ctrl+Shift+N` | Nova pasta |
| `Alt+Up`, `Alt+Left`, `Alt+Right`, `Alt+Home` | Pasta acima, recuar, avançar, pasta pessoal |
| `Backspace` | Pasta acima, com a lista em foco |
| `/`, `~` | Escrever um caminho, com a lista em foco |
| `F5` | Ler a pasta de novo |
| `Down` | Sair da pesquisa para a lista de ficheiros |

### Tornar o seletor ARGVUS o que as aplicações usam

O ambiente de trabalho ARGVUS prefere este seletor, com o GTK como alternativa:

```text
org.freedesktop.impl.portal.FileChooser=argvus;gtk
```

Para voltar ao seletor GTK, crie `~/.config/xdg-desktop-portal/hyprland-portals.conf`. Ele substitui o ficheiro do sistema, por isso deve conter a configuração completa:

```ini
[preferred]
default=hyprland;gtk
org.freedesktop.impl.portal.FileChooser=gtk
```

Depois execute `systemctl --user restart xdg-desktop-portal`.

## Gestor de ficheiros predefinido

1. Abra o **Centro de Controlo** e depois **Aplicações Predefinidas**.
2. Escolha a categoria **Gestor de Ficheiros**.
3. Selecione **ARGVUS Files**.

A categoria lista primeiro o **superfile**. O ARGVUS Files não regista `org.freedesktop.FileManager1`, por isso as aplicações não lhe podem pedir para mostrar um ficheiro. Para isso, use `argvus-files --select FILE`.

## Linha de comandos

```bash
argvus-files [PATH]...
argvus-files --select FILE
argvus-files --split DIR1 DIR2
argvus-files --completions zsh
```

| Opção | Ação |
|---|---|
| `PATH` | Uma pasta, um ficheiro ou um endereço como `trash:///` ou `sftp://host/`. Cada um abre num separador |
| `-s`, `--select` | Abre a pasta de cada caminho com o ficheiro escolhido |
| `--split` | Abre as duas primeiras pastas lado a lado |
| `--completions SHELL` | Imprime o script de completação de uma shell |
| `-h`, `--help` | Mostra a ajuda |
| `-V`, `--version` | Mostra a versão |

Sem caminho, abre a pasta pessoal ou, quando **Reabrir os últimos separadores** está ativo, as pastas da última janela que ainda existam. Um caminho que não seja um ficheiro existente abre como pasta.

O programa do seletor aceita apenas `-h` e `-V`: `/usr/lib/xdg-desktop-portal-argvus --help`.

## Atalhos de teclado

A primeira tecla de cada linha é a que os menus mostram. As teclas que atuam sobre ficheiros não fazem nada enquanto um campo de texto tiver o teclado.

### Abrir e visualizar

| Tecla | Ação |
|---|---|
| `Enter` | Abrir os itens selecionados |
| `Ctrl+Enter` | Abrir num novo separador |
| `Shift+Enter` | Abrir numa nova janela |
| `Ctrl+O` | Abrir com |
| `Space` | Pré-visualizar |
| `Alt+Enter` | Propriedades |
| `F4` | Abrir um terminal aqui |
| `F1`, `Ctrl+Shift+P` | Comandos e atalhos |
| `Ctrl+H` | Ficheiros ocultos |
| `Ctrl+G` | Lista ou grelha |
| `Ctrl+Plus`, `Ctrl+=`, `Ctrl+KP_Add` | Maior |
| `Ctrl+Minus`, `Ctrl+KP_Subtract` | Menor |
| `Ctrl+0`, `Ctrl+KP_0` | Tamanho normal |
| `F9` | Lista lateral |
| `F5`, `Ctrl+R` | Atualizar |

### Movimentar-se

| Tecla | Ação |
|---|---|
| `Alt+Left`, `Alt+Right` | Recuar, avançar |
| `Alt+Up` | Pasta acima |
| `Alt+Home` | Pasta pessoal |
| `Ctrl+L` | Escrever o caminho |
| `Ctrl+F` | Pesquisar na pasta |
| `Ctrl+Shift+F` | Procurar nas subpastas |
| `Backspace` | Pasta acima, com a lista em foco |
| `/`, `~` | Iniciar um caminho, com a lista em foco |

### Separadores, janelas e painéis

| Tecla | Ação |
|---|---|
| `Ctrl+T` | Novo separador |
| `Ctrl+W` | Fechar o separador |
| `Ctrl+Shift+T` | Reabrir o separador fechado |
| `Ctrl+Tab`, `Ctrl+Page_Down` | Separador seguinte |
| `Ctrl+Shift+Tab`, `Ctrl+Page_Up` | Separador anterior |
| `Ctrl+N` | Nova janela |
| `F3` | Dois painéis |
| `F6` | Outro painel |
| `Shift+F5` | Copiar para o outro painel |
| `Shift+F6` | Mover para o outro painel |
| `Ctrl+Q` | Fechar a janela |

### Criar e alterar ficheiros

| Tecla | Ação |
|---|---|
| `Ctrl+Shift+N` | Nova pasta |
| `Ctrl+Alt+N` | Novo ficheiro |
| `F2` | Mudar o nome |
| `Ctrl+X`, `Ctrl+C`, `Ctrl+V` | Cortar, copiar, colar |
| `Ctrl+Shift+V` | Colar como ligação |
| `Ctrl+Shift+D` | Duplicar |
| `Ctrl+Shift+C` | Copiar o caminho |
| `Ctrl+D` | Adicionar ou remover dos favoritos |
| `Delete`, `KP_Delete` | Mover para o lixo |
| `Shift+Delete`, `Shift+KP_Delete` | Eliminar permanentemente |
| `Ctrl+Alt+C` | Comprimir |
| `Ctrl+Alt+E` | Extrair aqui |
| `Ctrl+Z` | Anular |
| `Ctrl+Shift+Z`, `Ctrl+Y` | Refazer |
| `Ctrl+A`, `Ctrl+Shift+A`, `Ctrl+I` | Selecionar tudo, limpar a seleção, inverter a seleção |
| `Menu`, `Shift+F10` | Menu de contexto |

`Escape` fecha o que estiver aberto, por esta ordem: uma pergunta, uma página, o caminho ou a pesquisa, a mensagem e, por fim, a seleção. Nunca fecha a janela.

## Onde os dados são guardados

```text
$XDG_STATE_HOME/argvus/files/manager.toml        (por omissão: ~/.local/state/argvus/files/manager.toml)
$XDG_STATE_HOME/argvus/files/chooser.toml        (por omissão: ~/.local/state/argvus/files/chooser.toml)
$XDG_STATE_HOME/argvus/files/folder-colors.toml  (por omissão: ~/.local/state/argvus/files/folder-colors.toml)
$XDG_CONFIG_HOME/gtk-3.0/bookmarks               (por omissão: ~/.config/gtk-3.0/bookmarks)
```

- `manager.toml` guarda a vista, os ficheiros ocultos, as pastas primeiro, o zoom, a lista lateral, a ordenação, as pastas dos últimos separadores e **Reabrir os últimos separadores**.
- `chooser.toml` guarda a vista do seletor, os ficheiros ocultos, a ordenação e a última pasta.
- `folder-colors.toml` guarda as cores das pastas.
- `gtk-3.0/bookmarks` guarda os favoritos.

O tamanho da janela não é guardado, porque é o compositor que o decide.

## Dependências

Obrigatórias: `gcc-libs`, `gdk-pixbuf2`, `glib2`, `glibc`, `gtk4`, `hicolor-icon-theme`, `libarchive`, `pango` e `xdg-desktop-portal`.

Opcionais: `argvus` (o tema e o idioma do ARGVUS, e `argvus files`) e `gvfs` (o lixo, os dispositivos e os locais de rede).

## Limites

- O histórico de anulação tem 100 passos e é guardado apenas enquanto a janela estiver aberta.
- Uma pesquisa mostra no máximo 5000 ficheiros. Uma pré-visualização de texto mostra os primeiros 128 KiB.
- Uma eliminação permanente não pode ser anulada.
- As aplicações que não usam o portal mantêm a sua própria janela de ficheiros.

## Resolução de problemas

- **O lixo, os dispositivos ou os locais de rede estão em falta**: instale `gvfs`. Sem ele, o lixo mostra **Não foi possível ler o lixo**, e estes locais mostram **Os ficheiros deste local não estão disponíveis sem a pasta do GVfs**.
- **Mover para o lixo mostra "Este local não tem lixo. Nada foi eliminado."**: instale `gvfs`.
- **Abrir um terminal aqui mostra "Não foi possível abrir um terminal"**: nenhum dos terminais da lista está instalado. Instale um, como `kitty` ou `foot`.
- **Abrir mostra "Nenhuma aplicação abre: {name}"**: não há aplicação definida para este tipo de ficheiro. Use **Abrir com**.
- **Uma pasta mostra "A pasta deste ficheiro não existe"**: o ficheiro foi movido ou eliminado.
- **Uma alteração mostra "Não pode gravar aqui" ou "O disco é só de leitura"**: verifique as permissões da pasta, ou do disco.
- **Uma aplicação mostra a sua própria janela**: não usa o portal, por isso não usa o seletor ARGVUS. Verifique se o `xdg-desktop-portal` está em execução.
- **O GTK abre em vez do seletor ARGVUS**: verifique `~/.config/xdg-desktop-portal/hyprland-portals.conf`. Quando existe, substitui a definição do sistema.
- **Uma pasta perdeu a cor depois de outro programa a mover**: a cor fica com o caminho antigo. Escolha a cor de novo.
