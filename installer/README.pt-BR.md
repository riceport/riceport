# Antes de instalar

O **illogical-impulse** (ii) é o shell de desktop do end-4 para o Hyprland no Linux: barra,
painéis laterais, visão geral, lançador, notificações e cores Material You tiradas do papel de
parede. O **Riceport** é um port não oficial dele para o Windows, rodando numa versão do
Quickshell para Windows. **O Riceport é compatível apenas com o Windows 11.**

Esta página lista o que este instalador muda no seu computador e o que o ii muda enquanto
roda. Tudo é instalado só para o seu usuário do Windows; não é preciso permissão de
administrador, a não ser ao instalar o PowerShell 7.

## O que é instalado, e onde

- **O programa** vai para `%LOCALAPPDATA%\ii-windows` (cerca de 195 MB): o Quickshell
  (`qs.exe`, `qsw.exe`), as bibliotecas do Qt, as fontes e os ícones que o ii usa, o
  `matugen.exe` (gera a paleta de cores a partir do papel de parede) e a
  `VirtualDesktopAccessor.dll` (duas versões: uma para o Windows 11 e uma para o Windows 10, em
  `win10`) e as DLLs do runtime do Microsoft Visual C++ de que o programa precisa
  (`msvcp140*.dll`, `vcruntime140*.dll`), só nessa pasta: nada é instalado nas pastas do próprio
  Windows. Também o `songrec.exe` (reconhece músicas, do SongRec) e o `LaTeX.exe` com a pasta
  `res` (desenha fórmulas no chat de IA, do MicroTeX), com as licenças deles em `licenses`. Uma
  cópia deste instalador também fica lá, junto com o
  `install-manifest.json` (o registro de tudo que este instalador mudou, usado para desfazer) e o
  `setup.log`.
- **Os arquivos do próprio ii** vão para `%LOCALAPPDATA%\quickshell\ii`. Eles são substituídos a
  cada instalação, atualização e reparo, então não os edite.
- **As suas configurações** ficam em `%LOCALAPPDATA%\illogical-impulse` (`config.json` e
  outros). O ii cria esses arquivos conforme você muda as coisas; instalar e atualizar nunca
  mexem neles.
- **O estado e o cache do ii** (cores atuais, lista de tarefas, histórico de notificações, logs,
  relatórios de falha) vão para `%LOCALAPPDATA%\quickshell` (`State`, `cache`, `run`), as
  miniaturas dos papéis de parede e as imagens do histórico da área de transferência para
  `%LOCALAPPDATA%\cache` (`thumbnails`, `quickshell`), e os arquivos temporários para
  `%TEMP%\quickshell`. Uma paleta de cores padrão é colocada se ainda não houver nenhuma.
- **Menu Iniciar:** "illogical-impulse" (abre o ii) e "illogical-impulse Settings".
- **Aplicativos instalados:** uma entrada chamada "illogical-impulse (ii-windows)". *Modificar*
  abre este instalador (atualizar, reparar, desinstalar) e *Desinstalar* o abre na página de
  desinstalação.
- **O download:** o pacote vem da última versão publicada de
  [nunreasonable/ii-windows](https://github.com/nunreasonable/ii-windows) no GitHub e é conferido
  com o checksum SHA-256 publicado junto antes de qualquer coisa ser instalada.

Antes da primeira instalação, o instalador também anota como o Windows está agora, para que a
desinstalação possa voltar a isso: o papel de parede (uma cópia da imagem fica em
`%LOCALAPPDATA%\ii-windows\restore`), o modo claro ou escuro, a cor de destaque e se a barra de
tarefas se oculta automaticamente.

## Escolhas da instalação

Escolha illogical-impulse ou end4-pC e um layout de mosaico. O Riceport guarda essas escolhas
em `%LOCALAPPDATA%\Riceport\global.json`.

## O que o instalador configura

- O Riceport inicia após a instalação e ao entrar no Windows por uma tarefa agendada chamada
  `Riceport-<SID da conta>`.
- O instalador adiciona a fonte JetBrainsMono Nerd Font e o bloco do Riceport aos perfis do
  PowerShell do usuário. Os arquivos de perfil existentes são copiados antes da edição.
- O instalador adiciona Windows Terminal, Oh My Posh, Starship, eza, PowerShell 7 e FFmpeg
  quando estão ausentes. Ele usa o winget e pode instalar o Instalador de Aplicativo se necessário.
  A instalação do PowerShell 7 para todos os usuários pode pedir permissão de administrador.
  A desinstalação registra os pacotes que o instalador adicionou.
- O instalador aplica `RemoteSigned` ao Windows PowerShell 5.1 no escopo `CurrentUser` se for
  preciso para carregar o perfil. Ele respeita a Política de Grupo e registra o valor anterior
  para a desinstalação.

## O que o ii muda enquanto roda

- **Teclado e mouse:** o ii registra atalhos globais e instala um hook de baixo nível de teclado
  e um de mouse. Ele assume vários atalhos do Windows: a tecla Windows sozinha abre a busca
  Spotlight do ii em vez do menu Iniciar (Configurações > Services > Search volta para a visão
  geral original do ii), e Win+Tab, Win+V, Win+A, Win+N, Win+1...0, Win+Q (fecha a janela
  ativa) e Win+D (maximiza) fazem coisas do ii. Win+/ mostra todos; você pode mudá-los em
  `%LOCALAPPDATA%\illogical-impulse\keybinds.json`. Segurando a tecla Windows, arrastar com o
  botão esquerdo move a janela sob o ponteiro e com o direito redimensiona (Configurações >
  Interface > Windows tiling desliga isso); esse clique não chega ao app. Tudo isso para quando
  o ii fecha. Enquanto uma janela de um app aberto como administrador está em foco, o Windows
  não deixa o ii ver o teclado: os atalhos do ii não funcionam ali e o Win+Q abre a pesquisa do
  Windows. Feche essas janelas com Alt+F4.
- **Barra de tarefas:** por padrão a barra de tarefas do Windows fica escondida e aparece quando
  o ponteiro encosta na borda de baixo da tela. Para isso, o ii liga a ocultação automática da
  barra (se ela estava desligada) e a deixa ligada entre uma sessão e outra, para a tela não
  pular toda vez que o ii abre ou fecha. Ela volta a ser desligada quando você desliga a barra
  que só aparece com o ponteiro nas configurações do ii, e a desinstalação devolve o que você
  tinha.
- **Bandeja do sistema:** a barra do ii mostra os ícones que os apps põem na área de
  notificação. Para isso, enquanto roda, o ii põe uma janela escondida na frente da bandeja do
  Explorer: os apps falam com ela, e ela repassa tudo ao Explorer, cuja bandeja continua
  funcionando. Quando o ii fecha ou trava, os apps voltam a falar direto com o Explorer. Enquanto
  o ii roda, ferramentas que ajustam a barra de tarefas procurando-a pela classe da janela podem
  não encontrá-la.
- **Fundo da área de trabalho:** o Windows continua desenhando o papel de parede. Os widgets do
  ii (relógio, clima, CPU/RAM/disco) ficam dentro da área de trabalho do Windows, acima dos ícones, e dá para
  arrastá-los; fora deles, os cliques vão para os ícones. Em Configurações > Fundo dá para o ii
  desenhar o próprio papel de parede ali, atrás dos ícones (*Draw ii's own wallpaper*, com
  parallax entre os workspaces), ou deixar o fundo do ii fora da área de trabalho, numa janela
  própria. A pasta e os ícones da sua área de trabalho não mudam.
- **Papel de parede e cores:** na primeira vez que abre, o ii usa o papel de parede atual do
  Windows sem mudá-lo. Quando você escolhe um papel de parede ou alterna entre claro e escuro no
  ii, ele aplica o mesmo no Windows: o papel de parede da área de trabalho e o modo claro/escuro
  do Windows. A **cor de destaque** do Windows o ii muda sempre que carrega a paleta dele,
  inclusive toda vez que abre: ela passa a ser a cor principal da paleta do ii. Se você trocar o
  papel de parede nas configurações do próprio Windows, o ii acompanha e tira as cores dele.
- **Windows Terminal:** o ii grava um esquema de cores igual ao tema dele, mais ajustes de fonte,
  cursor, margem e transparência para os perfis do PowerShell e do Prompt de Comando, como um
  *fragmento* do Windows Terminal em
  `%LOCALAPPDATA%\Microsoft\Windows Terminal\Fragments\illogical-impulse`. Ele não edita o
  `settings.json` do Windows Terminal; só atualiza a data desse arquivo para as janelas abertas
  recarregarem. Desligar o tema do terminal nas configurações do ii remove o fragmento.
- **Área de transferência:** o ii guarda um histórico do que você copia (até 200 itens), aberto
  com Win+V no lugar do histórico do Windows. O texto fica só na memória e some quando o ii fecha;
  as imagens copiadas são salvas em `%LOCALAPPDATA%\cache\quickshell\clipboard` e apagadas
  quando o ii fecha. O que os apps marcam para ficar fora do histórico (como senhas de
  gerenciadores de senha) não entra.
- **Gravação de tela:** o ii grava com a captura de tela e o codificador de vídeo do próprio
  Windows (Media Foundation), na sua pasta Vídeos ou no caminho que você escolher; nenhum programa
  extra é necessário. "Com som" grava o que sai nos alto-falantes, não o microfone. No Windows 10,
  o Windows desenha uma borda amarela em volta do que está sendo capturado.
- **Tradução:** o tradutor da barra lateral esquerda do ii (desligado até você ligar nas
  Configurações) e o tradutor de tela mandam o texto a traduzir para o serviço gratuito de tradução
  do Google (translate.googleapis.com). O tradutor de tela primeiro lê o texto da tela com o
  reconhecimento de texto do próprio Windows, no computador.
- **Busca de arquivos:** o modo Arquivos da busca Spotlight guarda na memória uma lista com os
  nomes dos arquivos e pastas da sua pasta de usuário (sem AppData, ocultos ou de sistema),
  refeita no máximo uma vez por minuto enquanto você usa. Nada é gravado em disco nem enviado.
- **Informações do sistema:** a aba System do cheatsheet (Win+/) lê dados de CPU, GPU, memória e
  discos do Windows (e do driver da NVIDIA, se houver) só enquanto a aba está aberta. Nada sai do
  seu PC.
- **Visualizador de mídia:** enquanto o controle de mídia está aberto, o ii lê o que sai nos
  alto-falantes (um loopback da saída padrão) para desenhar as barras. Fica só na memória; nada é
  gravado nem enviado.
- **Clima** (desligado até você ligar nas Configurações): o ii pede ao wttr.in o clima da cidade
  que você definir, ou de onde o wttr.in localiza o seu endereço IP. Ele não usa a localização do
  Windows.
- **Reconhecimento de música:** quando você liga, o ii grava alguns segundos do que sai nos
  alto-falantes (ou do microfone, se você escolher) e manda uma impressão digital do áudio para os
  servidores do Shazam para identificar a música, como o SongRec faz no Linux.
- **Chaves de API:** se você salvar uma chave de API no painel de IA do ii, ela fica no
  Gerenciador de Credenciais do Windows, numa credencial chamada `illogical-impulse`.
- **Notificações:** o ii lê as notificações que o Windows mostra (pelo acesso a notificações que
  o Windows dá aos apps) para mostrá-las no painel dele. O Windows continua mostrando os próprios
  avisos também.
- **Áreas de trabalho virtuais:** os workspaces do ii são as áreas de trabalho virtuais do
  Windows. Ir para um workspace que ainda não existe cria uma nova área de trabalho.
- **Tiling** (desligado até você ligar em Configurações > Interface > Windows tiling): o ii
  organiza as janelas de cada área de trabalho virtual e monitor como o layout dwindle do
  Hyprland, movendo e redimensionando as janelas, e os atalhos dele (Win+Alt+Espaço solta uma
  janela, Win+\ inverte uma divisão, Win+; e Win+' mudam o tamanho de uma divisão) valem para
  elas. Diálogos, janelas de tamanho fixo, janelas de apps rodando como administrador e os apps
  que você listar lá ficam soltos. Desligar devolve cada janela para onde estava antes.
- O que você muda pelos painéis do ii (volume e dispositivo de som, modo de energia, Bluetooth,
  Wi-Fi) são configurações comuns do Windows, mudadas pelas APIs do próprio Windows. O **brilho**
  é o da tela do notebook pelo Windows; num monitor externo, o ii muda o brilho do próprio
  monitor (por DDC/CI), e ele fica assim. Num monitor que não aceita DDC/CI (desligado no menu
  do monitor, ou a tela de uma máquina virtual), o ii escurece a tela pela gama dela, até mais ou
  menos a metade, e isso volta ao normal quando o ii fecha. A **luz noturna** do ii não é a do
  Windows: ela também ajusta a gama da tela e tudo volta ao normal quando o ii fecha.

## Desinstalar

A desinstalação lê o `install-manifest.json` e desfaz o que está nele:

- fecha o ii; remove a tarefa agendada ou a entrada "Run", os atalhos do menu Iniciar e a
  entrada de Aplicativos instalados;
- tira o bloco marcado dos seus perfis do PowerShell (uma cópia de cada perfil de antes é salva
  em `%TEMP%`, e a desinstalação diz onde);
- volta a política de execução do PowerShell, se este instalador a mudou;
- desinstala com o winget as ferramentas de terminal que este instalador instalou (uma opção,
  ligada por padrão; o PowerShell 7 e o FFmpeg também, cada um como sua própria opção, se foi
  este instalador que os instalou), depois remove o próprio winget (pelo `PackageManager` do
  Windows, como o `Remove-AppxPackage`) se foi este instalador que o instalou no Windows 10, e
  remove as fontes que ele instalou;
- apaga a pasta do fragmento do Windows Terminal, `%LOCALAPPDATA%\ii-windows`, as pastas do ii em
  `%LOCALAPPDATA%\quickshell` (`ii`, `State`, `cache`, `run`, mas não `State\user`),
  `%LOCALAPPDATA%\cache\quickshell` e `%TEMP%\quickshell`, e também
  `%LOCALAPPDATA%\cache\thumbnails` se essa pasta não existia antes da instalação;
- mantém as suas configurações e presets em `%LOCALAPPDATA%\illogical-impulse` (com os backups
  dos reparos), as suas notas, tarefas e conversas da IA em `%LOCALAPPDATA%\quickshell\State\user`
  e a credencial `illogical-impulse` (as chaves de API), para uma instalação futura encontrar
  tudo. Ligue *Também apagar minhas configurações e dados* para apagar isso também; o botão passa
  a dizer *Desinstalar e apagar dados*;
- volta o papel de parede, o modo claro/escuro, a cor de destaque e a ocultação automática da
  barra de tarefas anotados antes da primeira instalação, e garante que a barra de tarefas fique
  visível (uma opção, ligada por padrão).

Ela não consegue desfazer: áreas de trabalho virtuais que você ou o ii criaram; arquivos que
você fez (capturas de tela, gravações, papéis de parede baixados); mudanças que você fez pelo ii
em configurações comuns do Windows (volume, dispositivo de som, pareamentos Bluetooth, Wi-Fi,
modo de energia) e no brilho de monitores externos; um fundo em apresentação de slides ou Destaque do Windows (a imagem volta, a
apresentação não). Ferramentas e fontes que você já tinha antes de instalar continuam
instaladas.

## Reparar e atualizar

**Reparar** volta o ii para uma configuração básica de fábrica. Ele move as suas configurações
(`%LOCALAPPDATA%\illogical-impulse\*.json`) para uma pasta de backup com data,
`%LOCALAPPDATA%\illogical-impulse\backups\repair-<data>`, para o ii abrir com os padrões.
Depois reinstala os arquivos do programa da versão instalada (baixando-os se preciso), volta a
paleta de cores para a padrão, limpa o cache de QML do Quickshell, aplica de novo as opções com
que você instalou e abre o ii outra vez. O jeito como o ii inicia com o Windows fica como está
agora, inclusive se você mudou nas Configurações do ii.

**Atualizar** procura uma versão mais nova no GitHub. Se houver, baixa e confere, substitui os
arquivos do programa e os arquivos do próprio ii, mantém as suas configurações e reabre o ii.
Também mantém o jeito como o ii inicia com o Windows, só que uma instalação que ainda abre pela
lista "Run" (o que as versões de antes da tarefa agendada faziam) passa para a tarefa agendada.

## Bom saber

- Este instalador e os programas do ii **não são assinados**. O SmartScreen do Windows pode dizer
  "O Windows protegeu o computador"; *Mais informações → Executar assim mesmo* abre. Faça isso só
  se você o baixou do link abaixo.
- O Riceport é compatível apenas com o Windows 11. O winget (Instalador de Aplicativo) é necessário
  para as ferramentas de terminal e para o FFmpeg.
- Toda vez que abre, o instalador procura o último release no GitHub. Se ele mesmo for mais
  velho, baixa o instalador mais novo desse release, confere com o SHA-256 que o GitHub publica
  para ele e reabre com ele (não quando aberto com `--package`). Isso só acontece na primeira
  tela, antes de qualquer coisa começar, e nunca na desinstalação: enquanto o instalador novo
  baixa, os botões esperam, e se der errado ele segue com ele mesmo. Um pacote ao lado do instalador
  mais velho que o último release é deixado de lado pelo mais novo. Sem internet, ele segue com o
  que tem.
- O log do instalador é `%LOCALAPPDATA%\ii-windows\setup.log`. Enquanto roda, o instalador
  guarda os arquivos temporários dele (o download, os dados de navegador da janela) em
  `%TEMP%\ii-windows-setup-...` e os apaga alguns segundos depois de fechar.
- A página de opções verifica se as suas pastas Documentos, Área de Trabalho, Imagens e Vídeos
  realmente podem ser abertas, não só se o Windows informa um caminho para elas. Se alguma foi
  redirecionada para dentro do OneDrive e o OneDrive foi removido depois, o Windows continua
  apontando a pasta para lá, mas todo acesso falha; o instalador mostra um aviso explicando qual
  pasta foi afetada e como voltar a apontá-la para o local padrão.

## Código-fonte e licenças

- ii-windows (empacotamento e este instalador):
  [github.com/nunreasonable/ii-windows](https://github.com/nunreasonable/ii-windows)
- Quickshell para Windows, branch `windows`:
  [github.com/nunreasonable/quickshell](https://github.com/nunreasonable/quickshell). O
  Quickshell é licenciado sob a LGPL-3.0.
- illogical-impulse para Windows, branch `ii-windows`:
  [github.com/nunreasonable/dots-hyprland](https://github.com/nunreasonable/dots-hyprland). O
  dots-hyprland do end-4 é licenciado sob a GPL-3.0. O estilo end4-pC (a janela de configurações e
  os padrões dele) é portado do fork end4-pC do ii, do pctrade
  ([github.com/pctrade/end4-pC](https://github.com/pctrade/end4-pC)), também GPL-3.0. O estilo
  NabyScape recria o visual do NabyScape do BillyNabil
  ([github.com/BillyNabil/nabyscape](https://github.com/BillyNabil/nabyscape), MIT) com o código do
  próprio ii; nenhum código ou imagem dele vem junto. O estilo SekaiPop recria o desenho em blocos do
  SekaiPop do Blapples ([github.com/Blapples/SekaiPop](https://github.com/Blapples/SekaiPop), GPL-3.0)
  com o código do próprio ii, com autorização do autor, e os temas usam as cores das paletas dele;
  nenhum código ou imagem dele vem junto.
- Também incluídos, entre outros: Qt 6 (LGPL-3.0), matugen (GPL-2.0), VirtualDesktopAccessor
  (MIT), o runtime do Microsoft Visual C++ (arquivos redistribuíveis, sob os termos de licença da
  Microsoft), as fontes JetBrainsMono Nerd Font, Readex Pro, Space Grotesk, Google Sans Flex,
  Literata, Atkinson Hyperlegible Next, Bricolage Grotesque, Dela Gothic One, Zen Kaku Gothic New,
  M PLUS Rounded 1c e Archivo (SIL Open Font License), Material Symbols (Apache-2.0) e os ícones
  Adwaita (CC-BY-SA 3.0 / LGPL-3.0). A Departure Mono
  ([github.com/rektdeckard/departure-mono](https://github.com/rektdeckard/departure-mono)) e as
  DSEG7/DSEG14 Classic ([github.com/keshikan/DSEG](https://github.com/keshikan/DSEG)) também são
  SIL Open Font License, só que vêm dos próprios projetos, não do Google Fonts. Material Symbols,
  Google Sans Flex, Dela Gothic One, Zen Kaku Gothic New e M PLUS Rounded 1c vão modificadas: as
  duas primeiras têm o eixo GRAD, que não é usado, fixado no valor padrão, e as três fontes CJK
  são reduzidas a latim, kana e pontuação CJK; os dois ajustes com o fontTools, pra deixar os
  arquivos menores.
- `songrec.exe`: o reconhecedor do SongRec (GPL-3.0 ou posterior). O código-fonte é o SongRec
  0.7.5 ([github.com/marin-m/SongRec](https://github.com/marin-m/SongRec)) mais a interface de
  linha de comando para Windows em `tools/songrec` deste projeto.
- `LaTeX.exe`: MicroTeX (MIT), com o tinyxml2 (zlib) e as fontes em `res` sob as licenças delas
  (algumas GPL-3.0), todas em `licenses\microtex`.
- Este instalador é feito com o Tauri (MIT / Apache-2.0) e mostra o texto na fonte Rubik (SIL
  Open Font License).
