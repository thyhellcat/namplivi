# Manual do Namplivi

O Namplivi é uma pedaleira de guitarra construída sobre o Neural Amp Modeler. Você o controla inteiramente pelo teclado, com um leitor de tela. O último capítulo traz todos os atalhos.

## Antes de começar

O Namplivi requer o Windows 11 de 64 bits, em um processador compatível com as instruções AVX2, um driver ASIO e um leitor de tela. O Windows 10 deve funcionar, mas não foi testado. O instalador pode ser baixado na [página de versões](https://github.com/thyhellcat/namplivi/releases/latest). No Mac, baixe na mesma página a imagem de disco Namplivi.dmg, arraste o Namplivi para a pasta Aplicativos e abra-o uma vez; o capítulo “O Namplivi no Mac” diz o que ele requer.

## O silenciamento de emergência

Uma microfonia, ou um modelo muito mais alto que o anterior, pode sair muito alto em um fone de ouvido ou em caixas de som.

Ctrl+Shift+Espaço silencia o som na hora, sem fade, mesmo quando o Namplivi não está com o foco. O silenciamento vale para a aba local e para cada instância do plugin vinculada ao aplicativo. No Mac, o silenciamento é <!-- mute-chord-mac -->.

Pressionar de novo devolve o som. Durante 1,5 segundo após o último pressionamento, pressionar apenas silencia: a repetição da tecla não devolve o som por engano. F5 também devolve o som.

No Mac, a partir de outro aplicativo, o silenciamento de emergência pode ser anunciado por uma voz do sistema em vez do VoiceOver. Para que seja o VoiceOver, abra Utilitário do VoiceOver, Geral, e marque “Permitir que o VoiceOver seja controlado com AppleScript”.

## Primeiro som

1. Inicie o Namplivi.
2. Na primeira inicialização, a configuração de áudio abre sozinha, já preenchida. Confira o driver ASIO (no Mac, o dispositivo de entrada), o canal de entrada da sua guitarra e o dispositivo de saída, depois escolha “Aplicar”: o som começa. Se você a fechou sem aplicar, F5 a abre de novo; F4 a abre a qualquer momento. Uma breve mensagem de boas-vindas diz depois o essencial; Ajuda, Mensagem de boas-vindas a mostra de novo.
3. Toque: a cadeia de exemplo Queen of Clean já está aberta.
4. Para outro som, Ctrl+M em um bloco NAM abre o navegador de modelos NAM. Escolha um modelo, depois “Carregar”. Ctrl+B adiciona um bloco.
5. F5 interrompe o som. Pressionar F5 de novo o inicia.

Se nada sair, Ctrl+I mostra o estado do áudio.

Para ajustar o ganho da sua interface de áudio, escolha Áudio, Verificar o nível de entrada, ou o botão de mesmo nome nos ajustes globais, enquanto o som está ativo. O Namplivi diz “Toque forte”, escuta alguns segundos sem contar os silêncios e depois diz se a entrada satura antes do Namplivi, ou se está alta demais, correta ou baixa demais, e quanto o seu pico está abaixo da saturação. Ele não muda nenhum ajuste. Esc interrompe a escuta.

## Orientar-se

### A janela

A janela principal contém a árvore da cadeia, o painel de ajustes do elemento selecionado, o botão “Ajuda do teclado”, as abas e os ajustes globais, acima da árvore. Tab e Shift+Tab passam de um para o outro: a partir da árvore, Shift+Tab chega aos ajustes globais. Enter em um bloco leva aos seus ajustes, Esc volta ao bloco.

Os ajustes globais são, na ordem de Tab, os botões “Verificar o nível de entrada”, “Afinador”, “Estado do áudio e do modelo” e “Medidor numérico NAM”, a lista “Modo de entrada”, somente na aba de uma faixa, e depois o volume geral. Cada botão faz o que seu comando faz nos menus. No Windows, seu atalho está em seu nome, como em “Afinador (Ctrl+T)”; no Mac, o VoiceOver o diz depois do nome. Quando o comando não pode agir, por exemplo o medidor numérico sem um bloco NAM selecionado, o botão fica indisponível, e pressioná-lo diz por quê.

O volume geral, nos ajustes globais, age em toda a cadeia, depois do seu último bloco, de -60 a +24 dB, 0 no início. Ao baixá-lo, a saturação da saída cessa. Ele não muda o afinador. Digite-o no seu campo, ou mova-o em 1 dB de qualquer lugar da janela: num teclado ABNT2, a tecla do colchete quadrado de fechamento (]) o abaixa e a tecla do colchete quadrado de abertura ([) o aumenta; num teclado americano, são a barra inversa (\\) e o colchete quadrado de fechamento (]). Essas duas teclas são reconhecidas pelo seu lugar: em outro teclado, são as teclas no mesmo lugar, e a ajuda as nomeia como esse teclado faz. Ele é salvo com a cadeia, e Ctrl+Z, Command+Z no Mac, o desfaz. Na aba de uma faixa, ele vem antes do volume de saída do plugin, que o Namplivi não muda.

Quando a saída satura, uma tecla corrige: num teclado ABNT2, a tecla do acento agudo (´); num teclado americano, o colchete quadrado de abertura ([); em outro teclado, é a tecla no mesmo lugar, e a ajuda a nomeia como esse teclado faz. O Namplivi nunca abaixa o volume sozinho: a tecla, ou Áudio, Corrigir a saturação na saída, abaixa o volume geral da aba mostrada tanto quanto a saída passou do limite desde a última correção, a última verificação do nível de saída ou a última mudança na cadeia, mais 1 dB, e diz quanto. Se nada saturou, nada muda e o Namplivi diz isso. A mesma execução não satura mais; aumente o volume dos seus fones ou alto-falantes para recuperar o volume perdido. Ctrl+Z, Command+Z no Mac, desfaz. Num campo de texto, esta tecla digita o seu caractere. O Namplivi nomeia esta tecla somente quando ela funciona naquele momento: com o Namplivi na frente, na aba que satura.

Para saber a margem da saída, pressione a tecla que a verifica, enquanto o som está ativo: num teclado ABNT2, a tecla do til (~); num teclado americano, o apóstrofo ('); em outro teclado, é a tecla no mesmo lugar, e a ajuda a nomeia como esse teclado faz. Áudio, Verificar o nível de saída faz o mesmo. O Namplivi diz “Toque forte”, escuta alguns segundos e depois diz quanto o pico está abaixo da saturação, ou quanto a saída satura e qual tecla corrige. Ele não muda o volume. Depois de uma saturação, a tecla que corrige abaixa o volume tanto quanto foi dito, mais 1 dB. Esc interrompe a escuta. Num campo de texto, esta tecla digita o seu caractere.

Alt abre a barra de menus. A tecla Aplicativos ou Shift+F10 abre o menu de contexto do elemento selecionado, com três submenus: Bloco, Editar e Cadeia.

Um comando que não pode agir onde você está aparece esmaecido nos menus. Seu atalho diz por que ele recusa.

### A árvore da cadeia

A cadeia é uma árvore. Os blocos ficam no primeiro nível, e o som passa por eles de cima para baixo. As setas percorrem a cadeia; Seta para a direita e Seta para a esquerda abrem e fecham uma seção paralela.

Cada bloco tem uma caixa de seleção: marcada, o bloco toca; desmarcada, ele deixa o som passar sem alterá-lo. Espaço marca ou desmarca. As seções e as vias também têm sua caixa.

### F1

F1 funciona em todo lugar: na janela principal e em cada caixa de diálogo.

Pressionar uma vez diz a ajuda do elemento que está com o foco: para um bloco, seu tipo e seus atalhos; para um ajuste, seus limites, sua unidade e as teclas que o alteram; para um botão, o que ele faz.

Pressionar duas vezes rapidamente abre essa ajuda em uma janela, seguida da lista de todos os comandos, com seus atalhos e se estão disponíveis onde você está. Esc fecha a janela.

Ctrl+F1 abre este manual no seu navegador web, a partir da janela principal e de cada caixa de diálogo.

### A paleta de pesquisa

Ctrl+Shift+P, ou Ajuda, Paleta de pesquisa, abre a paleta de pesquisa. Digite algumas palavras: ela encontra os comandos cujo nome ou ajuda as contém. Todas as palavras precisam ser encontradas; maiúsculas e acentos não contam. Seta para baixo ou Tab leva aos resultados, Enter executa o comando escolhido, F1 diz sua ajuda, Esc fecha a paleta.

Um primeiro caractere muda o que ela procura:

- `@`: um bloco da cadeia, que a paleta seleciona;
- `#`: um ajuste do bloco selecionado, onde a paleta coloca o foco;
- `?`: a ajuda de um comando, sem executá-lo;
- `>`, ou nada: os comandos.

### Os anúncios e o Diário

No nível Mínimo, o inicial, o Namplivi anuncia as falhas, os incidentes de áudio, o silenciamento de emergência e o motivo pelo qual um comando se recusa a agir. O nível Normal anuncia também o modelo ou a resposta ao impulso escolhidos, a abertura e o salvamento de uma cadeia, o desfazer e o refazer, o início e a parada do áudio. O submenu Opções, Nível de anúncios escolhe o nível. Nos dois níveis, o Namplivi diz quando a entrada ou a saída da aba local ou de uma instância vinculada satura, com o nome da aba. Para a entrada, ele o diz no máximo uma vez a cada cinco segundos. Para a saída, diz de quanto é o excesso e nomeia a tecla que o corrige quando ela funciona naquele momento, e só repete se o excesso superar em pelo menos 1 dB o último número dito, ou se for o primeiro depois de uma correção ou de uma mudança na cadeia. Opções, Anunciar as saturações silencia esse anúncio; o Diário o conserva. Também silencia o plugin não vinculado a nenhum aplicativo.

Ctrl+J, ou Ajuda, Diário, abre o Diário: a lista dos últimos 500 eventos desde que o Namplivi foi iniciado. Enter abre o texto de um evento. Esc volta para onde você estava.

## Montar uma cadeia

### Adicionar um bloco

Ctrl+B abre a caixa de diálogo “Adicionar um bloco”. Escolha o tipo, se quiser uma das predefinições incluídas desse tipo na lista “Predefinição”, depois o nome, que acompanha o tipo, e depois a predefinição escolhida, enquanto você não o alterar. O bloco entra após o elemento selecionado, no fim da via selecionada, ou no fim da cadeia se nada estiver selecionado.

Um bloco NAM abre em seguida o navegador de modelos NAM, onde o bloco, ainda vazio, é ouvido onde vai entrar. O bloco é adicionado com o modelo que você carregar, com o nome do arquivo se você manteve o nome proposto. Esc não adiciona nada. O mesmo vale para um bloco NAM adicionado em paralelo.

Cada efeito também tem seu atalho direto, que abre a mesma caixa de diálogo com o tipo já escolhido: Ctrl+Shift+O para um boost, Ctrl+Shift+D para um delay, Ctrl+Shift+R para um reverb, Ctrl+Shift+M para uma modulação, Ctrl+Shift+C para um compressor, Ctrl+Shift+G para um noise gate, Ctrl+Shift+E para um equalizador. “Adicionar uma convolução…”, no menu Cadeia, abre diretamente o navegador de respostas ao impulso. “Adicionar um alargador estéreo…”, “Adicionar um pitch shifter…” e “Adicionar um harmonizador…”, no mesmo menu, não têm atalho.

### Renomear e mover

F2 renomeia o elemento selecionado. Dois elementos vizinhos não podem ter o mesmo nome. Quando um nome já está em uso, adicionar, colar e duplicar uma via acrescentam “(2)”, “(3)”.

Alt+Seta para cima e Alt+Seta para baixo movem o elemento para antes ou depois do seu vizinho. Na ponta, o Namplivi diz que ele não vai mais longe.

### Excluir, copiar, colar

Del exclui o elemento selecionado, sem perguntar: Ctrl+Z o devolve. O foco vai para o elemento seguinte, senão para o anterior, senão para o pai.

Ctrl+X recorta, Ctrl+C copia, Ctrl+V cola. Esta área de transferência é a da cadeia, não a do sistema.

Com o foco em uma via, estas teclas agem sobre a via, com seus blocos e seus ajustes. Uma via copiada é colada depois da via selecionada, e em nenhum outro lugar. Alt+Seta para cima e Alt+Seta para baixo movem uma via dentro da sua seção; para levá-la a outra seção, recorte-a e cole-a lá. Uma seção só pode ser colada no primeiro nível.

### Desfazer e refazer

Ctrl+Z desfaz, Ctrl+Y refaz. Cada modificação da cadeia e cada alteração de ajuste é uma etapa. Uma tecla mantida pressionada faz uma única etapa. Cada aba tem seu próprio histórico.

## Os modelos NAM

Um modelo NAM é um arquivo `.nam` que reproduz o som de um amplificador ou de um pedal reais.

O Namplivi vem com sete modelos de amplificador, na subpasta `examples` de `Documents\Namplivi\Models` (`~/Documents/Namplivi/Models` no Mac). O ajuste Modelo de um bloco que usa um deles oferece os outros. A cada início, o Namplivi repõe os que faltam ou mudaram; não toca em nenhum dos seus próprios arquivos.

### Escolher um modelo

Ctrl+M, em um bloco NAM, abre o navegador de modelos NAM. Ele mostra os modelos da pasta e de suas subpastas. Ele abre na última pasta lida, senão na pasta dos modelos. O foco fica na lista, no modelo do bloco, se ele estiver nela, senão no primeiro. Quando uma pasta demora para ser lida, isso é anunciado.

O navegador contém, nesta ordem:

- a pasta, que você pode digitar e confirmar com Enter, e os botões “Escolher uma pasta…” e “Atualizar”;
- a pesquisa, que procura todas as palavras digitadas nos nomes dos arquivos e das pastas e nos detalhes dos modelos, sem considerar maiúsculas nem acentos;
- a árvore de pastas do computador, a partir de suas unidades, para escolher a pasta sem digitá-la: as setas não leem nada; sair da árvore em outra pasta a lê, e Enter a lê e vai para a lista. Uma unidade inteira só é lida com Enter;
- a lista dos modelos, onde “/” separa as pastas;
- os detalhes do modelo selecionado: seu nome, seu autor, sua arquitetura, a taxa de amostragem esperada, os níveis que ele declara. O que o arquivo não diz aparece como “Desconhecido”;
- o tamanho a carregar, apenas para um modelo que oferece vários; o mais potente vem escolhido;
- as caixas “Pré-escuta” e “Ouvir sozinho”;
- os botões “Abrir um arquivo…”, “Carregar” e “Cancelar”.

Ctrl+L vai para a pasta, Ctrl+F para a pesquisa, Ctrl+R lê a pasta de novo. Seta para baixo, a partir da pesquisa, leva à lista. As setas percorrem os modelos sem carregá-los. Enter ou “Carregar” carrega o modelo selecionado, Esc fecha o navegador sem mudar nada.

Ctrl+M em um bloco Boost o transforma em um bloco NAM, que mantém seu ganho.

### A pré-escuta

“Pré-escuta” vem marcada: o modelo selecionado na lista toca na hora, no lugar do modelo do bloco. “Ouvir sozinho” faz o bloco tocar sem o resto da cadeia. O Namplivi lembra essas duas escolhas. Uma pré-escuta não entra no desfazer nem na cadeia salva.

### A taxa de amostragem de um modelo

A cadeia funciona a 48 kHz. Um modelo que declara outra taxa de amostragem é recusado.

Um modelo que não declara sua taxa de amostragem pede sua concordância antes de ser carregado a 48 kHz. O Namplivi lembra sua concordância para esse arquivo. No navegador, a pré-escuta o toca sem perguntar; é o carregamento que pergunta.

### Bruto ou Normalizado

O ajuste “Modo de saída do NAM” de um bloco NAM tem dois valores. Bruto toca o modelo no nível em que foi gravado. Normalizado leva seu volume percebido a um nível comum, para comparar os modelos.

Quando você carrega um modelo, o bloco começa em Bruto se o arquivo do modelo diz que é um pedal, e em Normalizado nos outros casos. Depois que você escolhe Bruto ou Normalizado manualmente nesse bloco, ele mantém esse modo com qualquer modelo que você carregar em seguida. Normalizado funciona até com um modelo que não declara seu volume percebido: o Namplivi o mede tocando uma gravação de guitarra através do modelo. Fica indisponível quando o bloco não tem modelo, quando a medição falha, ou quando a correção passaria de 60 dB.

### Um pedal antes do amplificador

Um modelo de pedal começa sozinho em Bruto: em Normalizado, seu nível de saída mudaria, e o amplificador que vem depois deixaria de ser atacado como pelo pedal real. Nem todo arquivo diz que equipamento ele captura: se um pedal começar em Normalizado, passe o bloco dele para Bruto. Os detalhes do navegador de modelos informam o tipo de equipamento.

## As respostas ao impulso

Uma resposta ao impulso é um arquivo WAV que dá ao som a cor de um gabinete ou de uma sala.

Ctrl+R, em um bloco NAM, abre o navegador de respostas ao impulso. Ele é percorrido como o dos modelos. A resposta escolhida toca depois do modelo do bloco: normalmente é um gabinete. “Ouvir sozinho” faz ouvir a resposta atrás do modelo do bloco, sem o resto da cadeia; ele fica esmaecido quando nenhum modelo está carregado antes da resposta.

Ctrl+R de novo no mesmo bloco substitui sua resposta; Ctrl+Z devolve a anterior. Ctrl+Shift+I remove a resposta de um bloco NAM.

Um bloco Convolução toca apenas uma resposta ao impulso, por exemplo uma sala ou um reverb. “Adicionar uma convolução…”, no menu Cadeia, abre o navegador e depois adiciona o bloco com o nome do arquivo. Ctrl+R substitui sua resposta; ele sempre mantém uma. Seu Mix começa em 100% para um gabinete e em 25% para uma sala: o Namplivi reconhece um gabinete quando quase toda a sua energia chega nos primeiros 100 milissegundos.

O Namplivi aceita arquivos WAV PCM de 16, 24 ou 32 bits ou de ponto flutuante de 32 bits, mono ou estéreo, de 8 a 192 kHz, com no máximo 32 MiB e no máximo 20 segundos depois de retirado o silêncio do fim.

## Os ajustes dos blocos

### Alterar um ajuste

O painel de ajustes mostra um campo para cada número, uma caixa para cada interruptor e uma lista para cada escolha.

Em um campo, Seta para cima e Seta para baixo alteram o valor em um passo pequeno, Page Up e Page Down em um passo grande. Você também pode digitar um valor, com a unidade opcional, e depois Enter. Espaço marca uma caixa. Alt+Seta para baixo abre uma lista. Esc volta ao bloco.

Um ajuste que não age no modo escolhido fica esmaecido e mantém seu valor.

Depois do último ajuste, o botão “Redefinir as configurações” devolve os valores da predefinição escolhida na lista Predefinição do bloco, ou, em Personalizado e para um bloco sem essa lista, os valores com que o bloco começa: 0 dB em cada banda de um equalizador, por exemplo. O nome do bloco, seu modelo ou sua resposta ao impulso e sua caixa não mudam, e Ctrl+Z devolve os ajustes. O mesmo comando está no menu Bloco, no menu de contexto do bloco e na paleta de pesquisa; ele fica indisponível quando os ajustes já são os que ele devolveria. Em um harmonizador cuja tônica, escala, diapasão ou nota mais grave não está mais no valor inicial, o comando pergunta primeiro se as configurações da música também devem ser redefinidas: Sim as redefine com as outras, Não, a opção padrão, as mantém, e Cancelar ou Esc não muda nada.

### Os ajustes compactos

Os ajustes compactos mostram os ajustes do bloco em uma única linha, no lugar do painel. Ctrl+E, ou a caixa “Ajustes compactos” do menu Opções, passa de uma visualização para a outra em todo o aplicativo.

Tab, a partir da cadeia, leva à linha. Seta para a esquerda e Seta para a direita escolhem o ajuste. Seta para cima e Seta para baixo alteram o valor em um passo pequeno, Page Up e Page Down em um passo grande, Home e End o levam aos seus limites. Em um número, Enter abre um campo para digitar o valor. Digitar um algarismo, o sinal de menos ou o separador decimal também o abre, com esse caractere já escrito. Esc volta ao bloco. Tab, a partir da linha, leva ao botão “Redefinir as configurações”.

### O bloco NAM

- Ganho de entrada: a força com que o sinal ataca o modelo; mais ganho dá mais saturação.
- Volume de saída: o nível do bloco depois do modelo e da sua resposta ao impulso, para equilibrá-lo com os outros blocos.
- Graves, Médios, Agudos: o equalizador do bloco, sempre ativo e sem caixa. Em 5, eles deixam o som como está.
- Modelo, quando o bloco tem um: os modelos da mesma pasta, em ordem alfabética. Escolher um o carrega na hora, e Ctrl+Z devolve o anterior. É a maneira mais rápida de comparar as capturas de um tone.
- Modo de saída do NAM: Bruto ou Normalizado.
- Mix entrada / modelo: quanto do som que entra no bloco, como ele é antes do ganho de entrada, se ouve ao lado do som do modelo. Em 100 %, o valor inicial, o modelo toca sozinho; em 50 %, os dois tocam por inteiro; em 0 %, o bloco devolve a sua entrada sem mudança.

### Boost

- Predefinição: Boost limpo, Boost de agudos ou Boost de médios ajustam de uma vez o tipo e o ganho; mudar um deles volta para Personalizado.
- Tipo: Limpo apenas aumenta o nível; Agudos corta os graves e Médios realça os médios, os dois saturando suavemente.
- Ganho de entrada: quanto o boost aumenta o nível, para empurrar o que vem depois dele.

### Delay

- Modo: Normal deixa o som onde está; Ping-pong envia os ecos de um lado para o outro; Deslocamento atrasa um lado um pouco mais que o outro.
- Tempo: o tempo entre uma nota e seu eco.
- Feedback: a parte de cada eco que volta como um novo eco; quanto maior, mais as repetições duram.
- Mix: o equilíbrio entre o som original e os ecos.
- Largura, em Ping-pong e em Deslocamento: a separação dos ecos entre os dois lados.
- Primeiro eco à direita, em Ping-pong: os ecos começam pela direita.
- Defasagem, em Deslocamento: quanto o eco de um lado chega depois do eco do outro; um pouco alarga o eco, mais o desdobra.
- Direita adiantada, em Deslocamento: o eco da direita chega primeiro.
- Predefinição: ajusta de uma vez o modo, o tempo, o feedback e o equalizador para um som conhecido, como Slapback ou Eco de fita; mudar um deles volta para Personalizado.
- Sincronizar ao andamento: o tempo vira um valor de nota, escolhido em Valor de nota. Em um software de música, o plugin segue o andamento dele; fora dele, o delay segue o próprio Andamento.
- Corte de graves e corte de agudos das repetições: tiram os graves e os agudos dos ecos, um pouco mais a cada repetição, como uma fita ou um delay analógico.
- Prateleira grave, banda média e prateleira aguda: aumentam ou diminuem os graves, os médios e os agudos dos ecos, cada um com sua frequência; a banda média tem também sua largura (Q). Em 0 dB uma banda está desligada.
- Um modelo NAM em um delay: Ctrl+M, o mesmo atalho de um bloco NAM, coloca um modelo no loop do delay. O primeiro eco e cada repetição o atravessam, como uma máquina de fita ou um circuito analógico; o som original nunca, e um delay em bypass não toca nenhum modelo. “Remover o modelo de loop do delay”, no menu Bloco, o tira.
- Empurrão e nível do modelo de loop: o quanto os ecos empurram o modelo, e depois o nível deles após ele. O modelo devolve os ecos no nível do que entra nele, acompanhado enquanto toca: eles nunca ficam mais altos que sua guitarra.

Com um modelo de loop, o tempo mais curto é um bloco de áudio.

### Reverb

- Predefinição: ajusta de uma vez o tipo, o decaimento, o amortecimento, o mix e a largura para um som conhecido, como Sala pequena ou Mola surf; mudar um deles volta para Personalizado.
- Tipo: Digital, Sala, Placa, Mola ou Sala de concerto.
- Decaimento: a duração do reverb.
- Amortecimento de agudos: quanto mais forte, mais escuro soa o reverb.
- Mix: o equilíbrio entre o som original e o reverb.
- Largura: a abertura do reverb à esquerda e à direita; o som original não se move.

### Modulação

Ctrl+Shift+M adiciona uma. O tipo escolhe o efeito; os ajustes que ele não usa ficam indisponíveis e mantêm o valor. Os dois chorus, o flanger e o vibrato imitam uma linha de atraso analógica, com seu compansor, sua banda limitada e seu chiado; o phaser imita uma cadeia de estágios passa-tudo; os tremolos imitam uma lâmpada e um fotorresistor (óptico), um estágio de potência cuja polarização oscila (polarização), ou um divisor cujos graves e agudos oscilam um contra o outro (harmônico). Os dois chorus tocam sempre em estéreo.

- Predefinição: Chorus lento, Phaser lento ou Tremolo de amplificador ajustam de uma vez o tipo e todos os ajustes, exceto a largura; mudar um deles volta para Personalizado.
- Tipo: Chorus, Chorus de três vozes, Flanger, Phaser, Vibrato, Tremolo óptico, Tremolo de polarização ou Tremolo harmônico.
- Velocidade: a velocidade da varredura do efeito, em hertz.
- Profundidade: a amplitude da varredura; em 0 ele fica parado.
- Mix, para os dois chorus, o flanger e o phaser: o equilíbrio entre o som original e o do efeito.
- Feedback, para o flanger e o phaser: quanto do som do efeito volta para ele; abaixo de 0 volta invertido.
- Manual, para o flanger: seu atraso no meio da varredura.
- Estágios, para o phaser: 4, 6, 8 ou 12.
- Largura, para os dois chorus: a distância entre as vozes à esquerda e à direita.
- Idade: o desgaste do circuito, mais escuro, mais ruidoso e mais instável à medida que sobe; em 0 ele é limpo.
- Drive: com que força o som leva o circuito a saturar, com nível parecido.
- Compansor, para os dois chorus, o flanger e o vibrato: quanto o circuito comprime o som antes do seu atraso e o expande depois, para que o efeito respire com o toque.

### Compressor

O Tipo escolhe entre um compressor Pedal, com poucos ajustes simples, e um compressor Estúdio. Cada tipo mantém seus valores quando você passa para o outro.

- Predefinição: ajusta de uma vez o tipo e os ajustes dele. Leve, Sustain, Squash, Limitador e Baixo estável são do tipo Estúdio e não mexem no mix dele; Base rítmica uniforme e Sustain longo são do tipo Pedal. O outro tipo volta aos valores padrão. Mudar um desses ajustes, ou o tipo, volta para Personalizado.

Em Pedal:

- Sustain: quanto o compressor iguala o nível e sustenta as notas.
- Ataque: Rápido pega o início de cada nota; Lento deixa passar o ataque da palheta.
- Mix: o equilíbrio entre o som original e o som comprimido.
- Nível: o nível de saída, para compensar o que a compressão retira.

Em Estúdio:

- Limiar: o nível acima do qual o compressor abaixa o som.
- Ratio: a força da redução; em 4, 4 dB acima do limiar saem como 1 dB.
- Ataque: a velocidade com que o compressor reage.
- Liberação: a velocidade com que ele solta.
- Ganho de saída: o nível depois da compressão.
- Mix: o equilíbrio entre o som original e o som comprimido.

### Noise gate

- Predefinição: Noise gate suave ou Noise gate firme ajustam de uma vez o limiar, a liberação, a retenção e a faixa; mudar um deles volta para Personalizado.
- Limiar: o nível que o sinal precisa atingir para o gate abrir; abaixo dele, o gate fecha e cala o ruído.
- Liberação: a velocidade com que o gate fecha.
- Retenção: quanto tempo o gate fica aberto, para não cortar o fim das notas.
- Faixa: quanto o gate abaixa o som quando está fechado.

### Convolução

- Nível: o nível da resposta ao impulso sozinha.
- Mix: o equilíbrio entre o som original e a resposta.

### Equalizador

Seis bandas, todas planas no início: um equalizador deixado plano não muda o som. A primeira é a prateleira grave, que aumenta ou reduz tudo o que está abaixo da sua frequência; a última é a prateleira aguda, tudo o que está acima da sua; as quatro bandas entre elas, o que está em torno da sua. Os ajustes de uma banda ou de uma prateleira trazem a sua frequência atual: “Ganho, banda 850 Hz”, “Ganho, prateleira grave 120 Hz”.

- Predefinição: Mais presença, Graves mais firmes ou Médios para solo ajustam de uma vez todas as bandas; mudar uma delas volta para Personalizado.
- Frequência, prateleira grave, banda 2 a 5 e prateleira aguda: de 20 a 20000 Hz.
- Ganho: de -15 a +15 dB; em 0 dB a banda ou a prateleira fica desligada.
- Largura, para as quatro bandas do meio: baixo, a banda é larga e suave; alto, estreita.

### Alargador estéreo

Ele alarga um som mono: o que está acima da sua frequência de separação chega um pouco depois à direita, com um atraso que varia lentamente, e os graves ficam no centro. Costuma ficar no fim da cadeia. Um som que já é estéreo mantém os seus dois lados.

- Predefinição: Alargamento leve ou Alargamento para fones ajustam de uma vez a largura e a frequência de separação; mudar uma delas volta para Personalizado.
- Largura: de 0 a 100%; em 0% o som passa como chegou.
- Frequência de separação: de 32,5 a 520 Hz; abaixo dela, o som fica no centro.

### Pitch shifter

Ele transpõe o som em até duas oitavas, para baixo ou para cima. Costuma ficar no início da cadeia. Ele atrasa o som, assim como um harmonizador e, muito menos, um bloco NAM quando a sobreamostragem dos modelos NAM está ligada: seu software de música é informado do atraso e o compensa, e uma seção paralela espera por ele.

- Predefinição: ajusta de uma vez a transposição, a janela de análise e o mix para um intervalo conhecido, como Oitava abaixo ou Dobra na quinta; mudar um deles volta para Personalizado. Uma transposição toca sozinha; uma dobra mantém a guitarra e acrescenta o seu intervalo a cada nota, acima dela, exceto a Dobra na oitava grave, que acrescenta a oitava abaixo como um pedal de oitava: um intervalo fixo que não segue a tonalidade, então uma terça só fica certa em algumas notas de uma escala.
- Transposição: de -24 a 24 semitons; Para cima e Para baixo mudam um semitom, Page Up e Page Down uma oitava, e um valor decimal pode ser digitado.
- Janela de análise: 20, 30, 40 ou 60 ms; mais longa, ela acompanha melhor as notas graves e atrasa mais o som.
- Mix: o equilíbrio entre o som original e o transposto.
- Alinhar o ataque para a reprodução: desmarcada, a nota vem sob os dedos o mais cedo possível; marcada, ela cai no tempo quando você ouve de novo uma gravação, mas vem mais tarde ao tocar. Um software de música costuma gravar a guitarra sem processamento e passar a gravação de novo pelo plugin a cada reprodução, adiantando a faixa pelo atraso que o bloco informa: uma nota que viesse antes desse atraso ficaria então adiantada em relação às outras faixas. A caixa começa marcada no plugin e desmarcada na aba local, onde nada compensa o atraso. Assim que você a muda, sua escolha é salva com a cadeia e a acompanha em todo lugar.

### Harmonizador

Ele acrescenta ao que você toca uma segunda voz, em um intervalo que segue a tonalidade da música: em mi menor, a terça acima de mi é sol, três semitons acima, a de fá sustenido é lá, também três semitons, mas a de sol é si, quatro semitons acima. Ele atrasa o som tanto quanto um pitch shifter novo; seu software de música é informado do atraso e o compensa, e uma seção paralela espera por ele.

- Predefinição: ajusta de uma vez o intervalo, a direção e o mix, como Terça acima para guitarras gêmeas ou Quinta acima para um power chord; mudar um deles volta para Personalizado. Terça discreta acima mantém a voz atrás da guitarra. A tônica e a escala continuam as da música.
- Tônica: a nota que dá nome à tonalidade, mi no início.
- Escala: Maior, Menor natural, Dórica ou Menor harmônica, menor natural no início.
- Intervalo: Terça, Quarta, Quinta ou Sexta, contadas em notas da escala.
- Direção: a voz Acima ou Abaixo da nota tocada.
- Mix: o equilíbrio entre o som original e a voz acrescentada. Em 100 % só se ouve a voz.
- Nota mais grave: abaixo dela, uma nota não recebe voz e o som original toca sozinho, de modo que um riff nas cordas graves fica sem harmonia; em 100 % de mix nada se ouve. Sol sustenido 1 no início, a mais grave que ele reconhece com o diapasão em 440 Hz: cada nota recebe uma voz.
- Intervalos justos: marcada, a voz toma a razão pura do seu intervalo, 5/4 para uma terça maior, 3/2 para uma quinta, e se funde com a nota tocada sem batimentos; desmarcada no início, toma os intervalos de uma guitarra afinada.
- Diapasão do Lá 4: a frequência do lá em que sua guitarra está afinada, de 392 a 494 Hz, 440 Hz no início. Ajuste-o à sua afinação, 432 ou 415 Hz por exemplo, e o harmonizador reconhece suas notas.
- Deslize: de 0 a 1000 ms, o tempo que a voz leva para deslizar de uma nota à seguinte; em 0, o valor inicial, ela salta de uma vez. Uma nota tocada depois de uma pausa começa na própria voz.
- Timbre da voz: de -12 a 12 dB, escurece a voz abaixo de 0, o valor inicial, e a clareia acima, baixando ou subindo seus agudos; a guitarra não muda.
- Corrigir os formantes: marcada, a voz mantém o timbre da guitarra em vez de ficar mais fina ao subir ou mais abafada ao descer; desmarcada no início.
- Detectar no som limpo: marcada, o harmonizador reconhece a nota na guitarra tal como ela entra na cadeia, antes de qualquer bloco, e continua transpondo o som que chega a ele; depois de uma distorção, a nota é reconhecida tão rápido quanto sem ela. Um bloco antes dele que atrasa o som, como um pitch shifter, não desloca a nota reconhecida; também numa via paralela a nota é a da entrada da cadeia. Desmarcada no início.

“Definir a tônica tocando uma nota”, no menu Bloco, dá ao harmonizador selecionado a tônica da nota que você toca, em vez de escolhê-la na lista: toque uma nota e deixe-a soar, o harmonizador anuncia a tônica escolhida. Ctrl+Z traz de volta a anterior; Esc para a escuta sem mudar nada. Sem nota reconhecida em dez segundos, nada muda. O comando precisa do som em execução, e fica indisponível num harmonizador em bypass, durante o silenciamento de emergência e enquanto um arquivo é testado.

Ele segue uma nota por vez: um acorde não tem voz, ou tem uma voz errada. A voz chega um instante depois do ataque, o tempo de reconhecer a nota, um pouco mais tarde nas notas graves. Ele reconhece as notas acima de 50 Hz: com o diapasão em 440 Hz, a mais grave é o sol sustenido 1, a 52 Hz, bem abaixo do mi grave de uma guitarra; mais abaixo, e enquanto nenhuma nota é reconhecida, só o som original toca, e com o mix em 100 % não se ouve nada. Uma nota fora da escala recebe o intervalo da nota da escala logo abaixo dela.

## Tocar em paralelo

Uma seção paralela divide o som entre várias vias, que tocam ao mesmo tempo. Suas vias ficam no segundo nível da árvore, e os blocos delas no terceiro.

Ctrl+Shift+B abre a caixa de diálogo “Adicionar um bloco em paralelo”. Em um bloco do primeiro nível, ela cria uma seção “Paralelo” com duas vias: o bloco original na primeira, o novo na segunda. Em uma via ou em um bloco de uma via, ela adiciona uma via depois dessa; em uma seção, uma última via. Uma seção tem no máximo oito vias, e uma via não contém seção.

Ctrl+D, Command+D no Mac, duplica em paralelo: a cópia do bloco selecionado vai para uma nova via ao lado da sua, e recebe o foco. Em um bloco do primeiro nível, o bloco e sua cópia formam uma seção “Paralelo”, cada um na sua via. Em uma via, a cópia é a via inteira, com seus blocos e seus ajustes. Uma seção não é duplicada em paralelo: copie-a e depois cole-a. Ctrl+Z desfaz tudo em uma etapa.

Alt+Seta para a esquerda e Alt+Seta para a direita passam um bloco para o fim da via anterior ou seguinte. Uma via esvaziada desaparece. Uma seção reduzida a uma via devolve seus blocos à cadeia, se nem a seção nem essa via estiverem em bypass ou ajustadas. Tudo isso se desfaz em uma etapa.

Os ajustes de uma via:

- Volume da via: seu nível na mistura da seção.
- Pan: no centro, os dois lados tocam com volume total; para um lado, o outro abaixa, até o silêncio em 100%. A partir da cadeia, Ctrl+Shift+Seta para a esquerda e Ctrl+Shift+Seta para a direita o movem, Ctrl+Shift+Home o devolve ao centro.
- Inverter a polaridade: inverte a forma de onda da via.
- Silenciar esta via: cala a via sem removê-la.
- Ouvir só esta via: cala as outras vias da seção.
- Atraso da via: desloca o som dela em relação às outras vias.

O ajuste da seção, “Compensar diferenças de atraso e de polaridade”, marcado de início, atrasa as vias mais rápidas e endireita as invertidas, conforme a medição dos seus modelos, para que não se anulem entre si. Um modelo cujo atraso ou polaridade não está claro fica como está. “Inverter a polaridade” de uma via se soma a essa correção.

Ctrl+Shift+L dá o mesmo nível às vias de uma seção: o Namplivi diz “Toque”, escuta alguns segundos, depois ajusta o volume de cada via para levar todas ao seu nível médio, e diz os volumes. As vias silenciadas ou em bypass ficam como estão. O comando age na seção que contém a seleção; em uma via, Tab chega primeiro ao seu botão, “Igualar as vias”. O som precisa estar ativo. Esc interrompe a escuta, e Ctrl+Z desfaz o resultado em um passo.

## O afinador

Ctrl+T, Command+T no Mac, abre o afinador em um diálogo; o afinador funciona até o diálogo fechar, e o áudio inicia se estava parado. O afinador sempre ouve a guitarra antes da cadeia. Ele também ouve um baixo, até o si grave de um de cinco cordas. Por padrão você ouve só o tom de referência, sem a sua guitarra.

Toque uma corda. O afinador diz a nota mais próxima e a toca enquanto a corda soa: é o tom de referência. Gire a tarraxa até que a sua corda soe como ele. Quanto mais perto você chega, mais rico fica o som: uma nota uma oitava acima entra quando você está perto, depois uma segunda, duas oitavas acima, quando a corda está afinada. Quando ouvir as três, a corda está afinada.

Esta explicação se abre sozinha na primeira vez que você abre o afinador. F1 pressionado duas vezes no diálogo a abre de novo.

O diálogo contém:

- Nota ouvida: a nota e o quanto a guitarra está longe dela, por exemplo “Lá 2, 4 cents acima”;
- Dizer a nota: diz na hora;
- Dizer as notas, marcada no início: cada nota tocada é dita assim que a altura se estabiliza, e depois o desvio quando muda;
- Dizer o desvio, marcada no início: desmarcada, só o nome da nota é dito;
- O que se ouve: só o tom de referência (no início), o tom de referência e a guitarra sem efeitos, ou o tom de referência e a cadeia;
- a forma de onda do tom de referência: quadrada, dente de serra (no início), senoidal ou triangular;
- o diapasão do Lá 4, de 400 a 480 Hz, 440 Hz no início;
- o limiar de afinação, de 1 a 10 cents, 3 no início;
- a duração da nota, de 50 a 500 ms, 100 no início: quanto tempo uma nota nova deve durar antes de o afinador adotá-la;
- os volumes do tom de referência, da sua nota base e das suas duas oitavas.

Cada configuração é aplicada na hora e guardada para a próxima vez. Para ajustar a oitava, afine a corda solta e depois toque-a na 12ª casa: o desvio diz para que lado mover o rastilho.

## Salvar e abrir uma cadeia

Ctrl+S salva a cadeia; na primeira vez, o Namplivi pergunta onde. Ctrl+Shift+S a salva em outro arquivo. Ctrl+O abre uma cadeia salva. Ctrl+N esvazia a cadeia. Os arquivos de cadeia têm a extensão `.namplivi` e vão por padrão para `Documents\Namplivi\Chains`, no Mac para `~/Documents/Namplivi/Chains`.

O Namplivi vem com cadeias de exemplo como ponto de partida, na subpasta `examples` da pasta das cadeias. Elas usam os modelos de exemplo. O Namplivi as repõe a cada início e nunca salva nada nessa subpasta: Ctrl+S em um exemplo, ou a pergunta sobre suas mudanças, pergunta onde salvar a sua versão, entre as suas cadeias.

Ctrl+O abre o seletor de cadeias, com o foco na lista. Ele é percorrido como o navegador de modelos: pasta, pesquisa, árvore, lista, detalhes. Os detalhes da cadeia selecionada dão seus blocos em ordem, com as vias das seções paralelas, os modelos e respostas ao impulso que ela toca, os que não são encontrados e a data de modificação do arquivo. A pesquisa também procura nesses detalhes: o nome de um modelo encontra as cadeias que o tocam. Enter abre a cadeia selecionada, Esc deixa a sua como está. Um arquivo danificado aparece na lista com o motivo; ele não abre. “Abrir um arquivo…” passa pela caixa de diálogo do sistema. A caixa “Pré-escuta”, desmarcada no início, faz ouvir a cadeia selecionada no lugar da sua assim que as setas param nela; Esc devolve a sua. Uma cadeia que não pode tocar diz o motivo nos detalhes.

Arquivo, Projetos recentes lista as nove últimas cadeias abertas ou salvas, a mais recente primeiro; um algarismo abre uma delas. Arquivo, Próximo projeto e Projeto anterior percorrem as cadeias da pasta da cadeia aberta, em ordem alfabética, e param nas pontas.

O arquivo guarda a cadeia, seus nomes e seus ajustes, e uma cópia de seus modelos e de suas respostas ao impulso: ele abre em qualquer computador, mesmo que você mova ou apague esses arquivos. Se um modelo ou uma resposta ao impulso não for encontrado ao salvar, o Namplivi salva o resto e nomeia o que falta; ele entra no próximo salvamento se tiver voltado. O arquivo não guarda a configuração de áudio, que pertence ao computador. Quando um salvamento muda o arquivo, a versão anterior se torna um arquivo `.bak`. Se não restar nada da cadeia salva, Ctrl+S pergunta onde salvar, para não substituí-la.

Ao abrir uma cadeia, um arquivo que ainda está no lugar toca de lá; senão, o Namplivi põe a cópia da cadeia em uma pasta própria. Se a cadeia não tiver uma cópia, o Namplivi procura o arquivo ao lado dela, depois na sua pasta de modelos ou de respostas ao impulso, mesmo com outro nome. Ele nomeia o que não encontra, com os blocos envolvidos; o resto da cadeia abre. Se um modelo não declara sua taxa de amostragem, o Namplivi pede seu consentimento, mesmo que o autor da cadeia tenha dado o dele; sem ele, a cadeia não é aberta.

Um arquivo danificado é recusado, e a cadeia aberta não muda. As versões anteriores do Namplivi não abrem as cadeias que esta salva; esta abre as delas.

Antes de Ctrl+N, de Ctrl+O ou do fechamento do Namplivi, se a cadeia tiver alterações não salvas, o Namplivi pergunta se deve salvá-las. Na aba de uma faixa, Ctrl+N e Ctrl+O não perguntam nada: Ctrl+Z desfaz. Durante uma atualização, o Namplivi não pergunta nada: ele guarda as alterações e as devolve na próxima inicialização.

Ao iniciar, o Namplivi reabre a cadeia que estava aberta quando você o fechou. Se o som estava ligado, ele recomeça sozinho; parado com F5, continua parado; sob o silenciamento de emergência, volta silenciado. Depois de um encerramento inesperado, o Namplivi restaura sua cadeia com as alterações não salvas, e avisa; o som então espera por F5. Se não houver cadeia para reabrir, ele abre a cadeia de exemplo Queen of Clean, como na primeira inicialização.

## As predefinições de bloco

Uma predefinição guarda o som de um bloco: suas configurações, e seu modelo ou sua resposta ao impulso. No menu Bloco, “Salvar o bloco como predefinição…” abre a caixa de diálogo de salvamento do sistema, na pasta do tipo do bloco e com o nome do bloco: mude-os como quiser; ela pergunta antes de substituir um arquivo. “Carregar uma predefinição…” (Ctrl+P) abre o mesmo navegador dos modelos NAM, nas predefinições do tipo do bloco selecionado e, depois, na última pasta de onde uma predefinição foi carregada. Os detalhes dão o tipo de bloco de cada predefinição, e o modelo ou a resposta ao impulso que ela carrega; Pré-escuta permite ouvi-la na cadeia. A predefinição escolhida substitui as configurações do bloco, que mantém o nome e continua ativo ou em bypass. Uma predefinição de outro tipo de bloco é recusada. “Adicionar a partir de uma predefinição…” (Ctrl+Shift+A) abre o navegador na pasta das predefinições, cujas subpastas são os tipos de bloco, e adiciona a que você escolher como novo bloco ativo, com o nome dela, onde Ctrl+B adicionaria um bloco. Ctrl+Z desfaz um carregamento ou uma adição em um passo.

Uma predefinição não contém seu modelo nem sua resposta ao impulso, só onde estão e sua impressão digital. Se um deles foi movido ou mudou, o resto da predefinição se aplica, e o Namplivi diz qual arquivo foi descartado.

O Namplivi vem com predefinições próprias. As dos efeitos estão na lista Predefinição de cada bloco, o primeiro dos seus ajustes; salvar um bloco como predefinição guarda a que está escolhida.

As predefinições vão para `Documents\Namplivi\Presets` (`~/Documents/Namplivi/Presets` no Mac), uma pasta por tipo de bloco. No menu Arquivo, Abrir uma pasta, “Abrir a pasta de predefinições” a abre, para renomear, excluir ou copiar predefinições.

## TONE3000

O TONE3000 é um site gratuito de modelos e respostas ao impulso. Ele exige uma conta, também gratuita. Ctrl+Shift+T abre a janela TONE3000 do Namplivi.

### Entrar

“Entrar no TONE3000” abre o seu navegador; depois de entrar, ele leva você de volta ao Namplivi. Se isso não funcionar, “Entrar com um código” mostra um código para digitar na página de acesso do TONE3000: “Copiar o código” o copia, “Abrir a página de acesso” o copia e abre a página, com o código já preenchido. O Namplivi guarda o acesso no Gerenciador de Credenciais do Windows, ou no Mac nas suas chaves de início de sessão. TONE3000, Sair do TONE3000 o esquece.

### Pesquisar

- Abas, uma lista cada: Pesquisa, Favoritos, Em alta, Novidades, Meus downloads no TONE3000 ou Meus sons, os que você publicou lá. Seta para a esquerda e Seta para a direita nas abas, ou Ctrl+Tab e Ctrl+Shift+Tab de qualquer lugar da janela, passam de uma para outra.
- Tipo: Modelos NAM, Respostas ao impulso ou Tudo.
- Equipamento: caixas para Tudo, que marca ou desmarca todas as outras, Amplificador e gabinete, Cabeçote, Gabinete, Pedal, Equipamento de estúdio, Espaço acústico, Experimental. Espaço marca, Enter pede a lista de novo. Nenhuma caixa marcada equivale a todas.
- Arquitetura: A2, A1 ou Personalizada.
- Filtrar, em Pesquisa, Favoritos, Meus downloads e Meus sons: palavras, depois Enter.
- Ordenar por, apenas em Pesquisa: Relevância, Em alta, Mais recentes ou Mais baixados.
- Só criadores verificados: os sons dos criadores que o TONE3000 verificou.
- Só modelos calibrados, em uma pesquisa de modelos: os sons com um modelo que informa o nível em que foi capturado.

A lista “Sons” traz os resultados, e a “Ficha do som” os detalhes do som selecionado: criador, marcas, tags, licença, número de modelos, descrição. “Abrir a página do som no TONE3000” abre a página dele no navegador. Ctrl+D adiciona o som aos seus favoritos ou o remove deles.

### Baixar

Na lista, o botão depois dos detalhes do som baixa o som selecionado sem abri-lo. “Baixar” pega o som inteiro, “Baixar os modelos que faltam” só o que não está no seu disco, e “Baixar novamente” substitui tudo, com a sua concordância.

Enter abre um som. Marque com Espaço os modelos que você quer, depois escolha o botão de download, que diz o que ele vai baixar. Um modelo já baixado traz a indicação “já baixado”. Um modelo já baixado só é substituído com a sua concordância. Esc cancela um download em andamento, depois volta, depois fecha a janela.

Os modelos vão para a sua pasta de modelos, as respostas ao impulso para a sua pasta de respostas ao impulso, cada som em sua própria pasta chamada “Criador - Título”.

### Ouvir e carregar

“Ouvir” toca o som selecionado no lugar do bloco selecionado da sua cadeia. A cadeia não muda e nada fica no seu disco. O botão passa a ser “Parar de ouvir”; escolher outro som ou fechar a janela também o interrompe.

“Carregar no bloco selecionado” e “Adicionar como novo bloco” colocam o som na sua cadeia, baixando-o antes se não estiver no seu disco, e depois fecham a janela. Na lista, esses três botões usam o primeiro modelo da arquitetura escolhida; em um som aberto, o modelo em que você está.

### Excluir um download

Em Meus downloads no TONE3000, Del, ou o menu de contexto, envia os arquivos do som selecionado para a Lixeira. Se a sua cadeia ainda os usa, o Namplivi pergunta antes e diz o nome dos blocos: eles perdem seu arquivo, e um bloco de convolução é excluído. O som permanece nesta lista, que é a da sua conta.

## O plugin em um software de música

No Windows, o instalador coloca o plugin VST3 na pasta VST3 do Windows. No Mac, o aplicativo instala o plugin VST3 na sua pasta VST3 cada vez que é iniciado, se ele faltar ou for diferente do seu, e traz uma Audio Unit versão 3, que o macOS encontra nele: o Logic e o GarageBand carregam apenas a Audio Unit. Adicione o efeito Namplivi em uma faixa do seu software de música.

A janela do plugin tem um botão “Editar no Namplivi”. Ele inicia o aplicativo se ele não estiver aberto, e abre nele uma aba para essa faixa. A aba tem o nome da faixa, seguido do nome do software de música se ele o informar; se o software não der nome à faixa, ela se chama “Instância 1”, “Instância 2”. Nessa aba, você monta a cadeia como na aba local.

Ctrl+Tab e Ctrl+Shift+Tab passam de uma aba para outra, Ctrl+1 a Ctrl+9 vão para uma aba pela sua posição. Ctrl+F4 fecha a aba de uma faixa; a aba local não se fecha.

A aba de uma faixa tem um ajuste “Modo de entrada”, entre os ajustes globais: Média dos dois canais, Somente esquerdo, Somente direito ou Mono duplo.

O software de música inicia o áudio e gerencia os dispositivos: F5 não serve nessa aba, e F4 ajusta nela apenas o nível de entrada máximo da sua interface e a sobreamostragem dos modelos NAM. Ele pode automatizar dois ajustes do plugin, Ganho de entrada e Volume de saída. A cadeia é salva com o projeto do software de música; nessa aba, Ctrl+S salva uma cópia dela em um arquivo.

Na aba de uma faixa, Ctrl+T abre o mesmo afinador, que funciona no plugin: ele ouve a entrada da faixa e toca o seu tom de referência na faixa. Ele para quando o diálogo fecha ou o vínculo com o aplicativo termina, e não toca nenhum tom de referência em uma exportação offline.

Uma instância que não está vinculada a nenhum aplicativo não tem silenciamento de emergência: use então os comandos do seu software de música.

Quando a saída ultrapassa o nível máximo, o plugin não corta o som: abaixe a faixa no seu software de música, e o som fica intacto. Se a instância não está vinculada a nenhum aplicativo, o plugin diz pelo seu leitor de tela em quanto a saída ultrapassa, e só repete se o excesso piorar pelo menos 1 dB; a janela dele mantém isso no campo “Erros”. Opções, Anunciar as saturações, no Namplivi, silencia também esse anúncio, de imediato nas instâncias já abertas. No Mac, o macOS pergunta uma vez se o Namplivi pode controlar o VoiceOver: a Audio Unit precisa disso para falar. O plugin VST3 fala em nome do seu software de música: atrás de outro aplicativo, você só o ouve se esse software tiver essa permissão.

O aplicativo e o plugin precisam ser da mesma versão. No Windows, o instalador instala os dois juntos e pede que você feche seu software de música se ele estiver usando o plugin; no Mac, o aplicativo atualiza seus plugins ao ser iniciado.

## Os ajustes do aplicativo

### Áudio

F4 abre a configuração de áudio:

- Driver ASIO, e o botão “Painel do driver…”, que abre os ajustes do driver;
- Nível de entrada máximo em dBu, opcional: veja mais abaixo;
- Taxa de amostragem em hertz; a cadeia sempre funciona a 48 kHz e o Namplivi converte as outras taxas;
- Período solicitado em amostras;
- Canal de entrada;
- Dispositivo de saída: as saídas do driver ASIO, ou um dispositivo do Windows, que acrescenta latência;
- Canal de saída esquerdo e Canal de saída direito;
- o botão “Som de teste”, que toca um som curto à esquerda, depois à direita, com as opções mostradas, aplicadas ou não;
- Sobreamostragem dos modelos NAM: veja mais abaixo;
- os botões “Atualizar dispositivos”, “Aplicar” e “Cancelar”.

O Namplivi guarda essa configuração para as próximas inicializações. Se o driver desaparecer, por exemplo quando a interface é desconectada, o Namplivi o reabre sozinho quando ele volta. Ele também lembra a taxa de amostragem, o período e os canais usados da última vez com cada dispositivo, e os restaura quando você escolhe esse dispositivo de novo.

O nível de entrada máximo serve para tocar um modelo NAM como em sua captura. A ficha técnica da sua interface o informa para a entrada de instrumento, em geral com o ganho no mínimo; ele só vale para essa posição do botão de ganho. O Namplivi então ajusta o nível antes de cada modelo que declara o seu; quando vários blocos NAM se seguem, só o primeiro é ajustado assim, a não ser que o anterior transmita seu nível real. É o que faz um bloco NAM seguido de outro, no modo Bruto como no modo Normalizado, se seu modelo declara seu nível de saída e o modelo seguinte seu nível de entrada: ele então toca nesse nível real em vez do nível do seu modo, e o modelo seguinte é atacado como na realidade. Caso contrário, um bloco no modo Bruto toca no nível em que foi gravado. O último bloco NAM mantém seu modo. Esse nível é lembrado para cada interface, e as instâncias do plugin também o usam. Se você não o conhece, deixe o campo vazio e ajuste seu nível com o botão de ganho da sua interface.

A sobreamostragem dos modelos NAM os calcula a 2, 4 ou 8 vezes a taxa da cadeia. Uma distorção forte cria frequências muito agudas que a taxa normal não consegue conter: elas voltam mais graves, como notas falsas. Quanto maior o número, menos restam, mas o processador trabalha cerca do mesmo número de vezes mais para cada bloco NAM; se o som estalar, escolha um número menor. Os modelos do tipo LSTM ficam na taxa normal. As instâncias do plugin também usam este ajuste. No início, ele está em “Não”.

Ctrl+I abre a janela “Estado do áudio e do modelo”: o driver, a taxa de amostragem e o período efetivos, a latência total, o pico da entrada, o da saída abaixo ou acima da saturação, a carga, a de cada bloco da maior para a menor, os erros e o modelo do bloco selecionado. Esc a fecha.

Ctrl+L abre o medidor numérico do bloco NAM selecionado. “Medir dois segundos” mede os níveis na entrada do Namplivi, na entrada do modelo e na saída do bloco. Na aba local, o áudio precisa estar iniciado; na aba de uma faixa, o seu software de música precisa estar reproduzindo.

### Idioma

O Namplivi fala alemão, inglês, espanhol, francês, italiano, japonês e português do Brasil. No Windows, ele usa o idioma do Windows, ou o inglês se o Windows usar outro. No Mac, ele usa o primeiro dos idiomas preferidos definidos no macOS que ele fala, ou o inglês se não falar nenhum deles. O submenu Opções, Idioma o muda na hora, e o Namplivi lembra sua escolha.

### Pastas

O Namplivi guarda seus arquivos na pasta Namplivi dos seus documentos: as cadeias em `Documents\Namplivi\Chains`, os modelos em `Documents\Namplivi\Models`, as respostas ao impulso em `Documents\Namplivi\Impulse responses` e as predefinições de bloco em `Documents\Namplivi\Presets`; no Mac, nas mesmas pastas em `~/Documents/Namplivi`. Os downloads do TONE3000 também vão para lá. Para arquivos guardados em outro lugar, escolha outra pasta no navegador que os carrega: na próxima vez, ele se abrirá nela. O submenu Arquivo, Abrir uma pasta abre, no Explorador de Arquivos ou no Finder, a pasta Namplivi e depois as pastas das cadeias, dos modelos, das respostas ao impulso e das predefinições; uma pasta que falta é criada antes.

### Atualizações

Na inicialização, o Namplivi procura uma versão mais recente e a oferece a você se encontrar uma. Ajuda, Procurar atualizações… faz a mesma busca a qualquer momento. Se você aceitar, o Namplivi baixa a versão, verifica sua assinatura, fecha, a instala e reinicia.

### Relatar um problema

Relate um problema nas [Issues](https://github.com/thyhellcat/namplivi/issues) do Namplivi. Anexe o arquivo `namplivi.log`: Ajuda, Abrir a pasta do registro abre a pasta dele, com o arquivo selecionado. Antes de reproduzir o problema, marque Ajuda, Diário detalhado: o arquivo dirá mais.

## O Namplivi no Mac

O Namplivi também funciona no macOS 11 ou posterior, em um Mac com processador Apple Silicon. Os Macs com processador Intel não são suportados. O som passa pelo Core Audio, a fala pelo VoiceOver.

No resto deste manual, as teclas são as do Windows. No Mac, Command substitui Ctrl e Option substitui Alt; quando Command tomaria um atalho do macOS, o Namplivi usa a tecla Control. O próximo capítulo traz as teclas do Mac.

### A configuração de áudio no Mac

“Ajustes…”, no menu Namplivi, abre a configuração de áudio, assim como <!-- settings-chord-mac --> e F4:

- Dispositivo de entrada: aquele por onde entra a guitarra, por exemplo sua interface de áudio. A lista mostra apenas os dispositivos que gravam;
- Nível de entrada máximo em dBu, opcional, como no Windows;
- Dispositivo de saída: aquele para onde vai o som. Escolher a entrada coloca aqui o mesmo dispositivo quando ele reproduz; depois você pode escolher outro;
- Taxa de amostragem em hertz e Período solicitado em amostras, como no Windows;
- Canal de entrada, entre os canais do dispositivo de entrada;
- Canal de saída esquerdo e Canal de saída direito, entre os canais do dispositivo de saída;
- o botão “Som de teste”, que toca um som curto à esquerda, depois à direita, com as opções mostradas, aplicadas ou não;
- Sobreamostragem dos modelos NAM, como no Windows;
- os botões “Atualizar dispositivos”, “Aplicar” e “Cancelar”.

Um dispositivo de saída diferente do de entrada acrescenta latência; o Namplivi mantém os dois em sincronia. Uma única interface para entrada e saída dá a menor latência.

Na primeira vez que o Namplivi abre um dispositivo de entrada, o macOS pede acesso ao microfone. Permita: sem esse acesso, o som da guitarra não entra. Se você recusou, o som não inicia: o Namplivi diz por quê, e “Abrir ajustes” abre a página de privacidade dos Ajustes do Sistema. Autorize o Namplivi ali; o macOS pode então propor encerrar o Namplivi, o que não é necessário. Depois, inicie o som de novo.

Se a entrada é o microfone do Mac e a saída são os próprios alto-falantes dele, o Namplivi pergunta antes de iniciar o som, pois é provável uma microfonia alta. Com um fone de ouvido na tomada do Mac, ou uma interface de áudio, ele não pergunta nada.

### As teclas de função

O Namplivi usa as teclas de função: F1 para a ajuda, F2 para renomear, F4 para a configuração de áudio, F5 para iniciar o som. Na maioria dos teclados de Mac, essas teclas ajustam primeiro o brilho, o volume ou a reprodução. Segure a tecla Fn, ou globo, ao pressionar F1 para obter F1.

Para não precisar mais segurar Fn, abra Ajustes do Sistema, Teclado, Atalhos de Teclado…, Teclas de Função, e ative “Usar as teclas F1, F2, etc. como teclas de função padrão”. Fn passa então a dar o brilho e o volume.

## Os atalhos no Mac

As teclas do Mac, menu por menu:

<!-- shortcuts-mac -->

## Os atalhos

<!-- shortcuts -->
