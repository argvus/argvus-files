---
title: ARGVUS Files
description: Navegue, abra e altere arquivos e pastas, escolha arquivos para aplicativos e dê cores próprias às pastas.
---

# ARGVUS Files

O ARGVUS Files é o gerenciador de arquivos do desktop ARGVUS. Ele também oferece o seletor de arquivos, a janela que os aplicativos mostram quando abrem ou salvam um arquivo. Os dois funcionam somente no seu computador.

O ARGVUS Files é um projeto independente. Ele funciona sem o desktop ARGVUS. Com o pacote `argvus`, ele usa o tema e o idioma do ARGVUS, e `argvus files` o inicia.

O pacote tem dois programas:

- **O gerenciador de arquivos**, `argvus-files`. Cada início abre sua própria janela.
- **O seletor de arquivos**, `xdg-desktop-portal-argvus`. Você não o inicia. Um aplicativo o inicia quando pede um arquivo.

## Iniciar o gerenciador de arquivos

Abra **ARGVUS Files** no menu de aplicativos, ou execute um destes comandos em um terminal:

```bash
argvus-files                      # a pasta pessoal
argvus files                      # o mesmo, com o pacote argvus
```

Outras opções estão em [Linha de comando](#linha-de-comando).

## A janela

- **Lista lateral**: nesta ordem, **Recentes**, **Pasta pessoal**, as pastas comuns que existirem (**Desktop**, **Documents**, **Downloads**, **Pictures**, **Music**, **Videos**), **Lixeira**, depois o título **Favoritos** e o título **Dispositivos**. **Sistema de arquivos** é a primeira entrada em **Dispositivos**, seguida dos volumes montados. Pressione `F9` (**Lista lateral**) para mostrar ou ocultar a lista.
- **Favoritos**: `Ctrl+D` (**Adicionar ou remover dos favoritos**) age sobre a pasta selecionada, ou sobre a pasta aberta quando não há uma única pasta selecionada. Os favoritos são compartilhados com aplicativos GTK.
- **Barra de caminho**: `Alt+Left` e `Alt+Right` voltam e avançam, `Alt+Up` vai para a **Pasta acima**, e `Alt+Home` vai para a pasta pessoal.
- **Abas**: `Ctrl+T` (**Nova aba**), `Ctrl+W` (**Fechar a aba**), `Ctrl+Shift+T` (**Reabrir a aba fechada**). `Ctrl+Tab` e `Ctrl+Page_Down` vão para a próxima aba, `Ctrl+Shift+Tab` e `Ctrl+Page_Up` para a anterior.
- **Dois painéis**: `F3` (**Dois painéis**) divide a janela, e `F6` (**Outro painel**) alterna entre os painéis. `Shift+F5` e `Shift+F6` copiam ou movem os arquivos selecionados para o outro painel.
- **Linha de status**: mostra **Itens: {count}**, **Selecionados: {count}** e o espaço livre do disco.

### Lista, grade, ordenação e zoom

- `Ctrl+G` alterna entre a lista e a grade.
- A lista tem as colunas **Nome**, **Tamanho**, **Tipo** e **Modificado**. Uma busca acrescenta **Local**. Clique no título de uma coluna para ordenar por ela.
- A visão tem cinco tamanhos de zoom. `Ctrl+Plus` (**Maior**), `Ctrl+Minus` (**Menor**) e `Ctrl+0` (**Tamanho normal**) mudam o tamanho.
- `Ctrl+H` (**Arquivos ocultos**) mostra ou oculta os arquivos ocultos. **Pastas primeiro** é uma chave no menu da janela.

### Menu da janela, menu de contexto e lista de comandos

O menu da janela tem **Nova aba**, **Nova janela**, **Nova pasta**, **Novo arquivo**, **Desfazer**, **Refazer**, as alternâncias de visão, os itens de zoom, **Cor de todas as pastas**, **Abrir um terminal aqui**, **Comandos e atalhos** e **Sobre**. A chave **Reabrir as últimas abas** também está ali.

Clique com o botão direito em um arquivo ou pasta, ou pressione `Menu` ou `Shift+F10`, para abrir o menu de contexto. Ele mostra os comandos que servem para a seleção. Uma pasta mostra **Abrir em nova aba**, **Abrir em nova janela** e **Cor desta pasta**. Um item da lixeira mostra **Restaurar**, **Excluir permanentemente** e **Propriedades**.

Pressione `F1` ou `Ctrl+Shift+P` para a lista de comandos. Digite para filtrar, `Enter` executa o comando selecionado, e `Down` vai da busca para a lista.

## Abrir, visualizar e inspecionar

- **Abrir**: `Enter` abre os itens selecionados. `Ctrl+Enter` abre uma pasta em nova aba, e `Shift+Enter` em nova janela.
- **Abrir com**: `Ctrl+O`. Escolha um aplicativo na lista de aplicativos para este tipo de arquivo.
- **Abrir um terminal aqui**: `F4`. O ARGVUS Files usa o primeiro terminal que encontrar, nesta ordem: `argvus terminal`, `xdg-terminal-exec`, `kitty`, `foot`, `alacritty`, `ghostty`, `wezterm`, `gnome-terminal`, `konsole` e `xterm`.
- **Pré-visualizar**: selecione um arquivo e pressione `Space`. Um arquivo de texto mostra seus primeiros 128 KiB. Uma pasta mostra a quantidade de arquivos, a quantidade de pastas e o tamanho.
- **Propriedades**: pressione `Alt+Enter`. A página mostra os dados e as datas do item. Para um arquivo, mostra também **Dono e grupo** e **Permissões**, divididas em **Ler**, **Gravar** e **Executar** para **Dono**, **Grupo** e **Outros**. Pressione **Calcular** para obter a soma **SHA-256**.

### Busca e caminho digitado

- `Ctrl+F` busca na pasta aberta. `Ctrl+Shift+F` busca na pasta e nas subpastas.
- Uma busca mostra no máximo 5000 arquivos. Digite mais do nome quando ela informar resultados demais.
- `Ctrl+L` digita um caminho. Com a lista em foco, `/` ou `~` também iniciam um caminho.

## Criar, renomear e copiar

- **Nova pasta**: `Ctrl+Shift+N`, depois o **Nome da pasta:**. **Novo arquivo**: `Ctrl+Alt+N`, depois o **Nome do arquivo:**.
- Um nome que não pode ser usado mostra **Este nome não pode ser usado**. Um nome já existente mostra **Este nome já está em uso**.
- **Renomear**: `F2`. Para um arquivo, digite o **Novo nome:**.

### Renomear vários arquivos

Selecione vários arquivos e pressione `F2`. A página tem três campos:

- **Localizar**: o texto a procurar em cada nome.
- **Substituir por**: o texto que o substitui.
- **Novo nome**: um modelo. `{name}` é o nome antigo sem a extensão, e `{n}` é o número do arquivo, a partir de 1. Repita o `n` para completar com zeros: `{nnn}` gera `001`.

A extensão permanece. A página mostra o novo nome de cada arquivo antes de aplicar. Um nome que não pode ser usado, ou que dois arquivos teriam em comum, é recusado e não é aplicado.

### Copiar, recortar, colar e links

- **Copiar** `Ctrl+C`, **Recortar** `Ctrl+X`, **Colar** `Ctrl+V`.
- **Colar como link**: `Ctrl+Shift+V`. **Duplicar**: `Ctrl+Shift+D`. **Copiar o caminho**: `Ctrl+Shift+C`.
- A área de transferência usa os formatos dos gerenciadores de arquivos GNOME e KDE.

### Conflitos de nome

Quando a pasta de destino já tem um arquivo com o mesmo nome, a página **“{name}” já existe nesta pasta** oferece **Substituir**, **Pular**, **Manter os dois** (o novo arquivo recebe um nome como `name (1)`) e **Cancelar**. Quando uma pasta tem o mesmo nome, a escolha é **Juntar**, que une as duas. Marque **Fazer o mesmo com os próximos** para usar a resposta nos demais.

## Operações, erros e a fila

Cópias, movimentos, exclusões e trabalhos semelhantes são executados um após o outro em uma fila. Cada um tem uma linha com seu progresso e um botão para cancelá-lo.

Ao fechar uma janela com trabalho não concluído, primeiro aparece a pergunta **Operações em andamento: {count}. Parar e fechar a janela?**.

Um arquivo que falha mostra uma mensagem curta com o motivo, como **Não há espaço suficiente** ou **Você não tem permissão**. Vários arquivos com falha abrem a página **Arquivos com problemas**, que lista cada arquivo e o seu motivo.

## Lixeira

- **Mover para a lixeira**: `Delete`. Os arquivos ficam na lixeira até você esvaziá-la.
- **Lixeira** na lista lateral mostra a lixeira. Selecione um item e escolha **Restaurar** para devolvê-lo ao seu lugar.
- **Esvaziar a lixeira** pergunta antes: **Excluir permanentemente os itens da lixeira ({count})? Não é possível desfazer.**
- **Excluir permanentemente**: `Shift+Delete`. Antes, pergunta **Excluir “{name}” permanentemente? Não é possível desfazer.**.

## Desfazer e refazer

- `Ctrl+Z` (**Desfazer**) e `Ctrl+Shift+Z` ou `Ctrl+Y` (**Refazer**). O histórico guarda 100 passos enquanto a janela estiver aberta.
- Desfazer um movimento ou uma renomeação devolve os arquivos ao lugar anterior. Desfazer uma cópia, um link, uma compactação ou uma extração move os arquivos novos para a lixeira. Desfazer um envio à lixeira os restaura.
- Uma exclusão permanente e **Esvaziar a lixeira** não podem ser desfeitas.

## Compactar e extrair

- **Compactar**: `Ctrl+Alt+C`, para arquivos de uma mesma pasta. Digite o **Nome do arquivo compactado:**. O nome deve terminar com `zip`, `tar.zst`, `tar.gz`, `tar.xz` ou `7z`. Não está disponível em uma busca nas subpastas.
- **Extrair aqui**: `Ctrl+Alt+E`. Fica disponível quando todos os arquivos selecionados são arquivos compactados. O ARGVUS Files lê os arquivos compactados com `bsdtar` (da `libarchive`). Um arquivo compactado com um único item coloca esse item na pasta. Os demais são extraídos para uma pasta com o nome do arquivo compactado. Um nome já usado recebe um número, como `name (1)`.

## Ícones

O ARGVUS Files tem desenhos próprios, guardados em `/usr/share/argvus/files/icons/` em três conjuntos:

- Desenhos coloridos **dark** e **light**. Um fundo de tema claro usa o conjunto light, e um fundo de tema escuro usa o conjunto dark.
- Desenhos **symbolic** para a lista lateral e os botões. A lista lateral os desenha na cor de destaque do tema, e os botões na cor do texto. Ambos seguem o tema.

As pastas recebem um desenho pelo nome:

- Sua pasta pessoal tem desenho próprio, e também **Desktop**, **Documents**, **Downloads**, **Pictures**, **Music**, **Videos**, **Templates** e **Public**, no idioma do seu sistema.
- Nomes comuns têm desenho próprio. `Projects` mostra `folder-projects`, `.git` mostra `folder-git`, `Scripts` ou `bin` mostram `folder-scripts`, `Notes` mostra `folder-notes`, e `Backups` mostra `folder-backup`.
- Uma pasta que você não pode ler mostra um cadeado. Um link simbólico para uma pasta e uma pasta oculta têm desenhos próprios. Qualquer outra pasta mostra o desenho simples de pasta.

Os arquivos recebem o desenho do seu tipo. Um PDF, um arquivo compactado, um arquivo de código-fonte ou uma fonte tem desenho próprio, e também um link simbólico quebrado.

Quando falta um desenho, o ARGVUS Files usa o ícone do tema de ícones do sistema. Imagens mostram uma miniatura.

## Cores das pastas

A cor de uma pasta muda somente o desenho da pasta. Outros programas não a veem.

### Dar cor a uma ou mais pastas

1. Selecione as pastas. Clique com o botão direito nelas, ou pressione `F1` e busque o comando. Escolha **Cor desta pasta**.
2. Na página de cores, a cor atual fica selecionada. Escolha uma cor, e as pastas mudam de imediato.

### Dar cor a todas as pastas

Abra o menu da janela e escolha **Cor de todas as pastas**, ou encontre-o com `F1`. A página é a mesma. Ela se aplica a cada pasta que não tem cor própria.

### A página de cores

A página oferece **Padrão**, **Cor do tema** (o destaque do seu tema ARGVUS), **Azul**, **Ciano**, **Verde**, **Amarelo**, **Laranja**, **Vermelho**, **Rosa**, **Roxo**, **Marrom** e **Cinza**. **Padrão** remove a escolha.

Mova entre as cores com as setas e pressione `Enter`, ou clique em uma cor. A página fecha ao escolher.

A dica de **Cor desta pasta** diz **Só para as pastas selecionadas. Padrão segue a cor de todas as pastas.** A dica de **Cor de todas as pastas** diz **Para todas as pastas sem cor própria. Padrão dá a cada tipo de pasta a sua cor.**

### Qual cor prevalece

Uma pasta mostra a primeira destas que estiver definida:

1. A cor própria dela.
2. A cor de todas as pastas.
3. A cor do desenho dela.

### O que acontece com a cor

- **Renomear ou mover** no ARGVUS Files: a cor vai junto com a pasta e com as pastas dentro dela.
- **Desfazer** um renomear ou um movimento: a cor também volta.
- **Mover para a lixeira**: a cor é mantida, e volta quando a pasta é restaurada.
- **Excluir permanentemente**: a cor é removida.
- **Copiar**: a cópia não recebe a cor.
- **Outro programa** move ou renomeia a pasta: a cor fica com o caminho antigo, e a pasta mostra a cor de todas as pastas ou a cor do seu desenho.

As cores são salvas em `$XDG_STATE_HOME/argvus/files/folder-colors.toml` (por padrão, `~/.local/state/argvus/files/folder-colors.toml`). Outras janelas abertas mostram a mudança quando forem abertas de novo. O seletor de arquivos usa as mesmas cores.

## Seletor de arquivos

Os aplicativos abrem o seletor quando pedem um arquivo pelo portal. Você não o inicia manualmente.

- **Abrir** um ou vários arquivos ou uma pasta, ou **salvar** um arquivo com o **Nome:**, ou vários arquivos de uma vez.
- A lista **Mostrar:** tem os filtros, por padrão ou por tipo. O aplicativo pode acrescentar caixas de seleção e menus abaixo da lista.
- **Abrir somente para leitura** aparece quando você abre arquivos.
- Salvar por cima de um nome já usado pergunta **“{name}” já existe. Substituir?** com **Substituir** e **Cancelar**. Salvar vários arquivos dá um número a um nome já usado, como `name (1)`.
- O seletor mostra os locais do gerenciador de arquivos, exceto a **Lixeira** e os volumes que não estão montados. Ele tem a mesma busca, as mesmas visões, os mesmos arquivos ocultos, a mesma ordenação, os mesmos ícones e as mesmas cores de pasta.

| Tecla | Ação |
|---|---|
| `Ctrl+Enter` | Escolher os arquivos selecionados |
| `Escape` | Fechar a pergunta ou o caminho primeiro, depois limpar a busca, depois fechar o seletor |
| `Ctrl+L` | Digitar um caminho |
| `Ctrl+F` | Buscar na pasta |
| `Ctrl+H` | Mostrar ou ocultar os arquivos ocultos |
| `Ctrl+G` | Alternar entre lista e grade |
| `Ctrl+Shift+N` | Nova pasta |
| `Alt+Up`, `Alt+Left`, `Alt+Right`, `Alt+Home` | Pasta acima, voltar, avançar, pasta pessoal |
| `Backspace` | Pasta acima, com a lista em foco |
| `/`, `~` | Digitar um caminho, com a lista em foco |
| `F5` | Ler a pasta de novo |
| `Down` | Sair da busca para a lista de arquivos |

### Fazer do seletor ARGVUS o que os aplicativos usam

O desktop ARGVUS prefere este seletor, com o GTK como alternativa:

```text
org.freedesktop.impl.portal.FileChooser=argvus;gtk
```

Para voltar ao seletor GTK, crie `~/.config/xdg-desktop-portal/hyprland-portals.conf`. Ele substitui o arquivo do sistema, então deve conter a configuração completa:

```ini
[preferred]
default=hyprland;gtk
org.freedesktop.impl.portal.FileChooser=gtk
```

Depois execute `systemctl --user restart xdg-desktop-portal`.

## Gerenciador de arquivos padrão

1. Abra a **Central de Controle**, depois **Aplicativos padrão**.
2. Escolha a categoria **Gerenciador de arquivos**.
3. Selecione **ARGVUS Files**.

A categoria lista **superfile** primeiro. O ARGVUS Files não registra `org.freedesktop.FileManager1`, então os aplicativos não podem pedir a ele para mostrar um arquivo. Para isso, use `argvus-files --select FILE`.

## Linha de comando

```bash
argvus-files [PATH]...
argvus-files --select FILE
argvus-files --split DIR1 DIR2
argvus-files --completions zsh
```

| Opção | Ação |
|---|---|
| `PATH` | Uma pasta, um arquivo ou um endereço como `trash:///` ou `sftp://host/`. Cada um abre em uma aba |
| `-s`, `--select` | Abre a pasta de cada caminho com o arquivo escolhido |
| `--split` | Abre as duas primeiras pastas lado a lado |
| `--completions SHELL` | Mostra o script de complemento de um shell |
| `-h`, `--help` | Mostra a ajuda |
| `-V`, `--version` | Mostra a versão |

Sem caminho, abre a pasta pessoal ou, quando **Reabrir as últimas abas** está ativa, as pastas da última janela que ainda existem. Um caminho que não é um arquivo existente abre como pasta.

O programa do seletor aceita somente `-h` e `-V`: `/usr/lib/xdg-desktop-portal-argvus --help`.

## Atalhos de teclado

A primeira tecla de cada linha é a que os menus mostram. Teclas que agem sobre arquivos não fazem nada enquanto um campo de texto tem o teclado.

### Abrir e visualizar

| Tecla | Ação |
|---|---|
| `Enter` | Abrir os itens selecionados |
| `Ctrl+Enter` | Abrir em nova aba |
| `Shift+Enter` | Abrir em nova janela |
| `Ctrl+O` | Abrir com |
| `Space` | Pré-visualizar |
| `Alt+Enter` | Propriedades |
| `F4` | Abrir um terminal aqui |
| `F1`, `Ctrl+Shift+P` | Comandos e atalhos |
| `Ctrl+H` | Arquivos ocultos |
| `Ctrl+G` | Lista ou grade |
| `Ctrl+Plus`, `Ctrl+=`, `Ctrl+KP_Add` | Maior |
| `Ctrl+Minus`, `Ctrl+KP_Subtract` | Menor |
| `Ctrl+0`, `Ctrl+KP_0` | Tamanho normal |
| `F9` | Lista lateral |
| `F5`, `Ctrl+R` | Atualizar |

### Movimentar-se

| Tecla | Ação |
|---|---|
| `Alt+Left`, `Alt+Right` | Voltar, avançar |
| `Alt+Up` | Pasta acima |
| `Alt+Home` | Pasta pessoal |
| `Ctrl+L` | Escrever o caminho |
| `Ctrl+F` | Buscar na pasta |
| `Ctrl+Shift+F` | Buscar nas subpastas |
| `Backspace` | Pasta acima, com a lista em foco |
| `/`, `~` | Iniciar um caminho, com a lista em foco |

### Abas, janelas e painéis

| Tecla | Ação |
|---|---|
| `Ctrl+T` | Nova aba |
| `Ctrl+W` | Fechar a aba |
| `Ctrl+Shift+T` | Reabrir a aba fechada |
| `Ctrl+Tab`, `Ctrl+Page_Down` | Próxima aba |
| `Ctrl+Shift+Tab`, `Ctrl+Page_Up` | Aba anterior |
| `Ctrl+N` | Nova janela |
| `F3` | Dois painéis |
| `F6` | Outro painel |
| `Shift+F5` | Copiar para o outro painel |
| `Shift+F6` | Mover para o outro painel |
| `Ctrl+Q` | Fechar a janela |

### Criar e alterar arquivos

| Tecla | Ação |
|---|---|
| `Ctrl+Shift+N` | Nova pasta |
| `Ctrl+Alt+N` | Novo arquivo |
| `F2` | Renomear |
| `Ctrl+X`, `Ctrl+C`, `Ctrl+V` | Recortar, copiar, colar |
| `Ctrl+Shift+V` | Colar como link |
| `Ctrl+Shift+D` | Duplicar |
| `Ctrl+Shift+C` | Copiar o caminho |
| `Ctrl+D` | Adicionar ou remover dos favoritos |
| `Delete`, `KP_Delete` | Mover para a lixeira |
| `Shift+Delete`, `Shift+KP_Delete` | Excluir permanentemente |
| `Ctrl+Alt+C` | Compactar |
| `Ctrl+Alt+E` | Extrair aqui |
| `Ctrl+Z` | Desfazer |
| `Ctrl+Shift+Z`, `Ctrl+Y` | Refazer |
| `Ctrl+A`, `Ctrl+Shift+A`, `Ctrl+I` | Selecionar tudo, limpar a seleção, inverter a seleção |
| `Menu`, `Shift+F10` | Menu de contexto |

`Escape` fecha o que estiver aberto, nesta ordem: uma pergunta, uma página, o caminho ou a busca, a mensagem e, por fim, a seleção. Ele nunca fecha a janela.

## Onde os dados são salvos

```text
$XDG_STATE_HOME/argvus/files/manager.toml        (padrão: ~/.local/state/argvus/files/manager.toml)
$XDG_STATE_HOME/argvus/files/chooser.toml        (padrão: ~/.local/state/argvus/files/chooser.toml)
$XDG_STATE_HOME/argvus/files/folder-colors.toml  (padrão: ~/.local/state/argvus/files/folder-colors.toml)
$XDG_CONFIG_HOME/gtk-3.0/bookmarks               (padrão: ~/.config/gtk-3.0/bookmarks)
```

- `manager.toml` guarda a visão, os arquivos ocultos, as pastas primeiro, o zoom, a lista lateral, a ordenação, as pastas das últimas abas e **Reabrir as últimas abas**.
- `chooser.toml` guarda a visão, os arquivos ocultos, a ordenação e a última pasta do seletor.
- `folder-colors.toml` guarda as cores das pastas.
- `gtk-3.0/bookmarks` guarda os favoritos.

O tamanho da janela não é salvo, porque o compositor decide esse tamanho.

## Dependências

Obrigatórias: `gcc-libs`, `gdk-pixbuf2`, `glib2`, `glibc`, `gtk4`, `hicolor-icon-theme`, `libarchive`, `pango` e `xdg-desktop-portal`.

Opcionais: `argvus` (o tema e o idioma do ARGVUS, e `argvus files`) e `gvfs` (a lixeira, os dispositivos e os locais de rede).

## Limites

- O histórico de desfazer tem 100 passos e é mantido somente enquanto a janela estiver aberta.
- Uma busca mostra no máximo 5000 arquivos. Uma pré-visualização de texto mostra os primeiros 128 KiB.
- Uma exclusão permanente não pode ser desfeita.
- Aplicativos que não usam o portal mantêm a própria caixa de diálogo de arquivos.

## Solução de problemas

- **A lixeira, os dispositivos ou os locais de rede estão faltando**: instale `gvfs`. Sem ele, a lixeira mostra **Não foi possível ler a lixeira**, e esses locais mostram **Os arquivos deste local não estão disponíveis sem a pasta do GVfs**.
- **Mover para a lixeira mostra "Este local não tem lixeira. Nada foi excluído."**: instale `gvfs`.
- **Abrir um terminal aqui mostra "Não foi possível abrir um terminal"**: nenhum terminal da lista está instalado. Instale um, como `kitty` ou `foot`.
- **Abrir mostra "Nenhum aplicativo abre: {name}"**: nenhum aplicativo está definido para este tipo de arquivo. Use **Abrir com**.
- **Uma pasta mostra "A pasta deste arquivo não existe"**: o arquivo foi movido ou excluído.
- **Uma alteração mostra "Você não pode gravar aqui" ou "O disco é somente leitura"**: verifique as permissões da pasta, ou do disco.
- **Um aplicativo mostra a própria caixa de diálogo**: ele não usa o portal, então não usa o seletor ARGVUS. Verifique se o `xdg-desktop-portal` está em execução.
- **O GTK abre no lugar do seletor ARGVUS**: verifique `~/.config/xdg-desktop-portal/hyprland-portals.conf`. Quando ele existe, substitui a configuração do sistema.
- **Uma pasta perdeu a cor depois que outro programa a moveu**: a cor fica com o caminho antigo. Escolha a cor de novo.
