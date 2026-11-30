# Antes de instalar o Riceport

O Riceport traz ambientes de desktop do Linux para o Windows 11 por meio de um port nativo do Quickshell. Inclui illogical-impulse, do end-4, e end4-pC, do pctrade, com gerenciamento de janelas inspirado no Hyprland. É um fork independente do Illogical Windows (ii-windows), não uma versão oficial dos projetos de origem.

## Compatibilidade e segurança

O Riceport é compatível com o Windows 11. O instalador seleciona um pacote compatível com a arquitetura do computador entre os arquivos da versão publicada. A disponibilidade de pacotes ARM64 nativos depende da versão; consulte as notas da release.

O Riceport altera o comportamento nativo da área de trabalho e das janelas. A integração inclui hooks, um componente auxiliar para janelas e, quando compatível, modificações nativas no Desktop Window Manager (DWM). O instalador pode solicitar permissão de administrador para instalar componentes privilegiados em `%ProgramFiles%\Riceport`. Sem esse componente, alguns recursos relacionados a janelas elevadas ficam indisponíveis.

Os binários podem não ter assinatura digital. As proteções do Windows podem sinalizá-los ou bloqueá-los. Não ignore nem desative proteções de segurança para instalar o Riceport. Baixe apenas das releases oficiais, consulte as informações de segurança e relate detecções inesperadas. A verificação SHA-256 confirma a integridade do pacote, não a segurança do binário.

## O que é instalado

A pasta principal é `%LOCALAPPDATA%\Riceport`.

| Caminho relativo a essa pasta | Conteúdo |
| --- | --- |
| `app` | Shell nativo, Qt, componentes auxiliares, fontes, ferramentas, instalador, manifesto e log |
| `shell` | Ambientes QML e recursos distribuídos; substituídos durante atualização ou reparo |
| `rices` | Configurações e presets de cada ambiente |
| `global.json` | Configurações compartilhadas, incluindo ambiente e layout |
| `user` | Configurações do usuário, incluindo atalhos personalizados |
| `state` | Estado persistente, incluindo notas, tarefas e cores geradas |
| `cache` e `logs` | Cache, mídia temporária e diagnósticos |

O instalador cria entradas no menu Iniciar e em Aplicativos instalados, e pode configurar uma tarefa agendada do Riceport para iniciar ao entrar no Windows. Registra o papel de parede, modo claro/escuro, cor de destaque e ocultação automática da barra de tarefas anteriores à instalação.

O pacote inclui Quickshell, Qt, matugen, VirtualDesktopAccessor, bibliotecas redistribuíveis do Microsoft Visual C++, SongRec, MicroTeX e fontes. O conteúdo varia por arquitetura. As licenças acompanham o pacote.

## Opções de instalação

Escolha o ambiente e o layout de janelas. O instalador pode configurar o perfil do PowerShell, fontes, ferramentas de terminal e dependências opcionais como PowerShell 7 ou FFmpeg. Os perfis existentes recebem backup antes de serem editados. As ferramentas usam winget quando aplicável; o instalador pode obter o Instalador de Aplicativo se necessário. Instalações para todos os usuários podem exigir permissão de administrador.

O instalador pode configurar a política de execução RemoteSigned do Windows PowerShell no escopo CurrentUser, respeitando a Política de Grupo e registrando o valor anterior. Também verifica o acesso às pastas Documentos, Área de Trabalho, Imagens e Vídeos.

O instalador baixa o pacote compatível do GitHub oficial do Riceport e verifica seu SHA-256. Um ZIP local correspondente também pode ser usado, inclusive por seleção explícita com `--package`. O instalador pode procurar uma versão mais recente de si mesmo antes de começar; não faz isso durante a desinstalação.

## O que o Riceport muda enquanto roda

- **Janelas e entrada:** atalhos globais de teclado e mouse, mosaico, janelas flutuantes, animações, áreas de trabalho, bordas e recorte. Os controles disponíveis dependem das configurações e da compatibilidade. Consulte a lista de atalhos dentro do aplicativo.
- **Barra de tarefas e bandeja:** integra-se à barra de tarefas e à área de notificações do Windows e pode alterar a visibilidade da barra. Outras ferramentas de personalização podem entrar em conflito.
- **Área de trabalho e aparência:** pode desenhar seu próprio papel de parede e widgets, gerar cores a partir da imagem e sincronizar a aparência do Windows. Os arquivos e ícones da área de trabalho continuam sendo seus.
- **Terminal:** a personalização opcional usa um fragmento do Windows Terminal em `%LOCALAPPDATA%\Microsoft\Windows Terminal\Fragments\illogical-impulse`. A configuração de perfis do PowerShell é registrada pelo instalador.
- **Área de transferência, arquivos e notificações:** o shell pode guardar histórico da área de transferência, inclusive conteúdo grande no cache, indexar nomes de arquivos locais e exibir notificações do Windows. Use as configurações correspondentes para controlar esses recursos.
- **Mídia e tela:** os controles e visualizadores de mídia podem ler informações de reprodução ou a saída de áudio. Capturas, gravações e OCR usam recursos do Windows. Alterar brilho, áudio, Bluetooth, Wi-Fi ou modo de energia pode modificar configurações normais do Windows.

Alguns recursos opcionais se comunicam com serviços externos: chat de IA, clima, tradução, busca de papéis de parede, reconhecimento musical, letras e busca por imagem. A busca por imagem pode enviar a captura selecionada a um serviço externo. As credenciais de API ficam no Gerenciador de Credenciais do Windows. Consulte a documentação de privacidade antes de usar esses recursos.

## Atualizar, reparar e desinstalar

A atualização substitui os arquivos do programa e do shell distribuído, mantendo as configurações do usuário. O reparo reinstala a versão instalada e pode restaurar configurações padrão, mantendo backups. Guarde cópias das configurações e arquivos importantes.

A desinstalação encerra o Riceport e remove os arquivos instalados, entradas de inicialização e integrações registradas. Tenta restaurar as configurações anteriores de aparência do Windows e dos perfis. As configurações e dados persistentes são mantidos por padrão, salvo se você selecionar a opção de apagá-los. O instalador pode remover dependências opcionais que ele mesmo instalou; revise as opções.

Alguns arquivos compartilhados podem permanecer em uso até sair da sessão. Nesse caso, o instalador pode agendar a limpeza para a próxima entrada no Windows. A desinstalação não desfaz todas as ações realizadas através do desktop, incluindo áreas de trabalho criadas, arquivos exportados, papéis de parede baixados, dispositivos pareados ou mudanças nas configurações normais do Windows.

O log do instalador fica em `%LOCALAPPDATA%\Riceport\app\setup.log`. O relatório de problemas cria um arquivo local; revise seu conteúdo antes de compartilhar.

## Código-fonte e licenças

- Instalador e empacotamento do Riceport (GPL-3.0): https://github.com/riceport/riceport
- Quickshell do Riceport (LGPL-3.0): https://github.com/riceport/quickshell
- Dots do Riceport (GPL-3.0): https://github.com/riceport/dots
- Port original para Windows: https://github.com/nunreasonable/ii-windows
- illogical-impulse: https://github.com/end-4/dots-hyprland
- end4-pC: https://github.com/pctrade/end4-pC

A release inclui avisos e licenças de terceiros. Consulte https://github.com/riceport/riceport/blob/main/THIRD-PARTY.md para a lista de componentes e https://github.com/riceport/riceport/blob/main/PRIVACY.md para o tratamento de dados e conexões externas.

Releases oficiais: https://github.com/riceport/riceport/releases
