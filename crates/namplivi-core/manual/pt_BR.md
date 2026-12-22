# Manual do Namplivi

O Namplivi é uma pedaleira de guitarra para computador. Conecte sua guitarra, escolha um amplificador, adicione seus efeitos e toque. Você faz tudo pelo teclado, com seu leitor de tela.

Está começando? Leia primeiro [Primeiros passos](#bien-demarrer) e depois [Montar sua cadeia](#construire-votre-chaine). Deixe os outros capítulos para quando precisar deles.

Você tem um Mac? Leia antes [Usar o Namplivi no Mac](#utiliser-namplivi-sur-mac). As teclas deste manual são as do Windows.

Algo não funciona? Vá para [Resolver um problema](#resoudre-un-probleme).

## Primeiros passos {#bien-demarrer}

### Verificar seu equipamento {#verifier-votre-materiel}

No Windows, você precisa de:

- **Um computador com Windows 11 de 64 bits.** O processador deve ser compatível com as instruções AVX2. É o caso de quase todos os processadores Intel lançados desde 2013 e AMD desde 2015, exceto alguns Celeron e Pentium. O Windows 10 não foi testado.
- **Uma interface de áudio.** É o aparelho em que você conecta a guitarra. De preferência, use a entrada de instrumento.
- **Um driver ASIO.** É o software que liga a interface ao computador com pouco atraso. Em geral, vem do fabricante da interface.
- **Um leitor de tela.**

Se você não tem interface de áudio, ou se a sua não tem driver ASIO, pode tentar o FlexASIO ou o ASIO4ALL. Esses dois drivers não foram testados com o Namplivi.

Para um Mac, consulte [Verificar seu Mac](#verifier-votre-mac).

### Instalar o Namplivi no Windows {#installer-namplivi-sous-windows}

1. Baixe `namplivi_setup.exe` na [página de versões do Namplivi](https://github.com/thyhellcat/namplivi/releases/latest).
2. Abra o arquivo. Se o Windows o bloquear, escolha **Mais informações** e depois **Executar assim mesmo**.
3. Siga as etapas. Você pode adicionar um atalho à área de trabalho.

A instalação inclui o aplicativo e o [plugin para seu software de música](#utiliser-le-plugin-dans-un-logiciel-de-musique). Se faltar um componente da Microsoft no seu computador, ele também é baixado.

Para um Mac, consulte [Instalar o Namplivi no Mac](#installer-namplivi-sur-mac).

### Tocar seu primeiro som {#jouer-votre-premier-son}

1. Antes de tudo, guarde este atalho: **Ctrl+Shift+Espaço** corta o som na hora, em caso de microfonia ou de som alto demais.
2. Conecte a guitarra e os fones de ouvido, ou as caixas de som, à interface de áudio. Abaixe o volume deles.
3. Abra o Namplivi. A janela __Configuração de áudio__ se abre, já preenchida.
4. Confira __Driver ASIO__, que é a sua interface, __Canal de entrada__, a entrada em que a guitarra está conectada, e __Dispositivo de saída__, o lugar para onde vai o som.
5. Pressione o botão __Aplicar__. O som começa.
6. Uma mensagem de boas-vindas resume os comandos úteis. Pressione __Esc__ para fechá-la.
7. Toque e aumente aos poucos o volume dos fones ou das caixas de som.

Uma cadeia de exemplo, Queen of Clean, já está aberta. Ela contém um amplificador de som limpo e um reverb.

**F5** para o som e o inicia de novo. No menu __Áudio__, esse comando se chama __Iniciar ou parar o áudio__. Se você fechou a configuração de áudio sem aplicá-la, **F5** a abre de novo.

Se você não ouve nada, consulte [Você não ouve nada](#vous-n-entendez-rien).

### Cortar o som em uma emergência {#couper-le-son-en-urgence}

Uma microfonia, ou um amplificador muito mais alto que o anterior, pode machucar os ouvidos.

Pressione **Ctrl+Shift+Espaço**: o som para na hora, mesmo quando outro aplicativo está em primeiro plano. Os plugins Namplivi conectados ao aplicativo também ficam mudos.

Para trazer o som de volta, espere dois segundos e pressione **Ctrl+Shift+Espaço** de novo. Se você pressionar várias vezes seguidas, o som continua cortado. **F5** também o traz de volta.

Se você fechar o Namplivi durante um silenciamento, o som ainda estará cortado quando você o abrir de novo. O Namplivi avisa.

### Ir além {#aller-plus-loin}

- [Ajustar o nível de entrada](#regler-le-niveau-d-entree), para que o amplificador responda bem ao seu toque.
- [Carregar um modelo NAM](#charger-un-modele-nam), para trocar de amplificador.
- [Abrir uma cadeia](#ouvrir-une-chaine), para ouvir os outros exemplos.

## Conhecer a janela {#decouvrir-la-fenetre}

Você passa a maior parte do tempo na *cadeia*: a lista dos seus amplificadores e efeitos. O resto da janela serve para ajustá-los.

### Passar de uma área para outra {#passer-d-une-zone-a-l-autre}

__Tab__ e **Shift+Tab** passam de uma área para outra:

- **A cadeia.** Seus amplificadores e efeitos, na ordem em que o som passa por eles.
- **Os ajustes.** São os do item selecionado na cadeia. Em um bloco, o botão [__Redefinir os ajustes__](#retablir-les-reglages) vem por último.
- **O botão Ajuda do teclado.** Ele abre [a ajuda](#obtenir-de-l-aide).
- **As abas.** A primeira, a aba local, contém a cadeia que você toca no Namplivi. As outras aparecem quando você usa [o plugin](#utiliser-le-plugin-dans-un-logiciel-de-musique).
- **Os ajustes globais.** Ficam logo antes da cadeia. A partir dela, **Shift+Tab** leva até eles.

A partir da cadeia, __Enter__ leva aos ajustes do bloco selecionado. __Esc__ volta à cadeia.

### Percorrer os ajustes globais {#parcourir-les-reglages-globaux}

Os ajustes globais valem para toda a cadeia. Na ordem de __Tab__, você encontra:

- __Verificar o nível de entrada.__ Diz se sua guitarra chega alta demais ou baixa demais. Consulte [Ajustar o nível de entrada](#regler-le-niveau-d-entree).
- __Afinador.__ Abre [o afinador](#vous-accorder).
- __Estado do áudio e do modelo.__ Abre [as informações sobre o som](#lire-l-etat-audio).
- __Medidor numérico NAM.__ Mede [os níveis de um bloco NAM](#mesurer-les-niveaux-d-un-bloc-nam).
- __Modo de entrada.__ Aparece somente na aba de uma faixa. Consulte [Escolher o modo de entrada](#choisir-le-mode-d-entree).
- __Volume geral.__ Ajusta [o volume de toda a cadeia](#regler-le-volume-general).

### Encontrar um comando {#trouver-une-commande}

- **Na barra de menus.** Pressione __Alt__. Todos os comandos estão ali, exceto os que servem para desativar um bloco, trocar de aba, fechar uma aba e mudar o volume geral.
- **No menu de contexto.** Em um item da cadeia, pressione a tecla **Aplicativo** ou **Shift+F10**. Ali estão os menus __Bloco__, __Editar__ e __Cadeia__.
- **Na paleta de pesquisa.** Digite uma palavra para encontrar um comando sem saber em que menu ele está.

Um comando indisponível não pode agir onde você está. Em geral, o atalho dele diz por quê.

### Pesquisar com a paleta {#chercher-avec-la-palette}

1. Pressione **Ctrl+Shift+P**, ou escolha __Paleta de pesquisa…__ no menu __Ajuda__.
2. Digite uma ou mais palavras. Maiúsculas e acentos não contam.
3. Pressione __Seta para baixo__ para ir aos resultados.
4. Pressione __Enter__ para executar o comando, ou **F1** para ouvir o que ele faz.

A paleta também encontra um bloco ou um ajuste. Comece com um destes caracteres:

- `@` procura um bloco da cadeia e o seleciona.
- `#` procura um ajuste do bloco selecionado e leva você até ele.
- `?` mostra a ajuda de um comando sem executá-lo.

### Obter ajuda {#obtenir-de-l-aide}

- **Sobre o item em que você está.** Pressione **F1**, o comando __Ajuda do teclado__. Em um ajuste, você ouve os limites, a unidade e as teclas dele. Em um bloco, ouve o tipo e os atalhos.
- **Sobre todos os comandos.** Pressione **F1** duas vezes seguidas, rapidamente. Uma janela mostra a mesma ajuda e, em seguida, a lista de todos os comandos com seus atalhos. __Esc__ a fecha.
- **Neste manual.** Pressione **Ctrl+F1**, o comando __Manual__. Ele se abre no seu navegador.
- **Para rever o básico.** Escolha __Mensagem de boas-vindas__ no menu __Ajuda__.

**F1** e **Ctrl+F1** também funcionam na maioria das caixas de diálogo.

### Escolher o que o Namplivi anuncia {#choisir-ce-que-namplivi-annonce}

No menu __Opções__, abra __Nível de anúncios__ e escolha um nível:

- __Mínimo.__ Você ouve o essencial: as falhas, os problemas de som, o silenciamento de emergência e o motivo pelo qual um comando não age. É o nível inicial.
- __Normal.__ Você ouve também o que dá certo: um modelo carregado, uma cadeia aberta ou salva, uma ação desfeita, o início do som.

O Namplivi também avisa quando o som *satura*, ou seja, quando fica alto demais e se deforma na entrada ou na saída. Para não ouvir mais esse aviso, desmarque __Anunciar as saturações__ no menu __Opções__. Para resolver o problema, consulte [Corrigir uma saturação na saída](#corriger-une-saturation-en-sortie).

### Reler os anúncios no Diário {#relire-les-annonces-dans-le-journal}

Se você perdeu um anúncio, abra o Diário. Ele guarda os últimos 500 eventos desde que o Namplivi foi aberto, mesmo os que não foram anunciados.

1. Pressione **Ctrl+J**, ou escolha __Diário__ no menu __Ajuda__. Você chega ao evento mais recente.
2. Percorra a lista com as setas.
3. Pressione __Enter__ para ler o texto completo de um evento e para copiá-lo.
4. Pressione __Esc__ para voltar para onde você estava.

## Montar sua cadeia {#construire-votre-chaine}

Você monta seu som como uma pedaleira. Cada *bloco* é um amplificador ou um efeito. A *cadeia* é a sequência dos seus blocos. Sua guitarra entra no primeiro, passa por todos e sai do último.

A ordem muda o som. Um delay depois de um amplificador distorcido repete um som distorcido. Um delay antes desse amplificador manda os ecos para dentro da distorção.

Na cadeia, __Seta para cima__ e __Seta para baixo__ passam de um bloco para outro. O bloco em que você está é o bloco selecionado. Os comandos deste capítulo agem nele.

### Escolher um tipo de bloco {#choisir-un-type-de-bloc}

O Namplivi oferece doze tipos de bloco.

Para o som do amplificador e o timbre:

- __[NAM](#jouer-un-ampli-avec-un-bloc-nam).__ Reproduz um amplificador ou um pedal reais a partir de um arquivo.
- __[Convolução](#convolution).__ Adiciona o som de um gabinete ou de uma sala a partir de um arquivo.
- __[Equalizador](#egaliseur).__ Aumenta ou diminui os graves, os médios e os agudos.

Para o nível e a dinâmica:

- __[Boost](#boost).__ Aumenta o nível, por exemplo para empurrar um amplificador.
- __[Compressor](#compresseur).__ Aproxima as notas fortes das fracas e faz com que durem mais.
- __[Noise gate](#noise-gate).__ Corta o ruído quando você não está tocando.

Para o espaço:

- __[Delay](#delay).__ Repete o que você toca, como um eco.
- __[Reverb](#reverberation).__ Coloca sua guitarra em uma sala pequena ou grande.
- __[Alargador estéreo](#elargisseur-stereo).__ Espalha o som entre a esquerda e a direita.

Para o movimento e a altura:

- __[Modulação](#modulation).__ Adiciona um chorus, um flanger, um phaser, um vibrato ou um tremolo.
- __[Pitch shifter](#pitch-shifter).__ Transpõe o som para o grave ou para o agudo.
- __[Harmonizador](#harmoniseur).__ Adiciona uma segunda voz no tom da música.

### Adicionar um bloco {#ajouter-un-bloc}

1. Na cadeia, selecione o bloco que deve vir antes do novo.
2. Pressione **Ctrl+B**, ou escolha __Adicionar um bloco…__ no menu __Cadeia__.
3. Em __Tipo__, escolha um tipo de bloco.
4. Em __Predefinição__, escolha um som inicial. Mantenha __Personalizado__ para partir dos ajustes padrão.
5. Dê um nome ao bloco ou mantenha o nome sugerido.
6. Pressione __OK__.

O novo bloco fica selecionado. Para colocá-lo no começo da cadeia, pressione **Alt+Seta para cima** até que ele seja o primeiro.

Dois tipos pedem um arquivo:

- __NAM.__ O navegador de modelos se abre em seguida. Nele, escolha [um modelo NAM](#charger-un-modele-nam), por exemplo um amplificador.
- __Convolução.__ Um navegador também se abre, para você escolher o arquivo do gabinete ou da sala.

Quando o som está ligado, você ouve ali cada arquivo no lugar que o bloco terá na cadeia. Pressione __Carregar__: o bloco é adicionado com seu arquivo. Ele recebe o nome do arquivo, a menos que você tenha mudado o nome sugerido. __Esc__ fecha o navegador sem adicionar nenhum bloco.

Para usar de novo um bloco que você já salvou, consulte [Adicionar um bloco a partir de uma predefinição](#ajouter-un-bloc-depuis-un-prereglage).

### Ir aos ajustes de um bloco {#aller-aux-reglages-d-un-bloc}

1. Selecione o bloco e pressione __Enter__.
2. Mude os ajustes. Você ouve o resultado assim que um valor muda.
3. Pressione __Esc__ para voltar ao bloco.

Todas as maneiras de mudar um valor estão em [Ajustar um bloco](#regler-un-bloc).

### Desativar um bloco {#desactiver-un-bloc}

Para comparar seu som com e sem um efeito, selecione o bloco e pressione a **barra de espaço**. A caixa dele fica desmarcada e o som passa por ele sem mudar. Pressione de novo para reativá-lo: os ajustes continuam os mesmos.

Na paleta e nas tabelas de atalhos, esse comando se chama __Bypass / ativar__.

### Mover um bloco {#deplacer-un-bloc}

**Alt+Seta para cima** coloca o bloco antes do anterior, **Alt+Seta para baixo** depois do seguinte. No menu __Bloco__, esses comandos se chamam __Mover para cima__ e __Mover para baixo__.

### Renomear um bloco {#renommer-un-bloc}

1. Selecione o bloco e pressione **F2**, o comando __Renomear…__.
2. Digite um nome de 1 a 120 caracteres e pressione __OK__.

Dois blocos da cadeia não podem ter o mesmo nome, a não ser que estejam em [vias](#jouer-plusieurs-sons-en-parallele) diferentes. Quando você adiciona ou cola um bloco e o nome dele já está em uso, o Namplivi acrescenta um número.

### Copiar um bloco {#copier-un-bloc}

1. Selecione o bloco. Pressione **Ctrl+C** para copiá-lo ou **Ctrl+X** para recortá-lo.
2. Selecione o bloco que deve vir antes dele.
3. Pressione **Ctrl+V** para colá-lo.

A cópia mantém os ajustes e o modelo do bloco. Você também pode colá-la em outra aba.

Cole o bloco antes de abrir outra cadeia: ao abri-la, o Namplivi esquece o que você copiou. Para usar um bloco em outra cadeia, [salve-o como predefinição](#enregistrer-un-bloc-comme-prereglage).

### Excluir um bloco {#supprimer-un-bloc}

Pressione __Del__, o comando __Excluir__. **Ctrl+Z** o traz de volta.

### Desfazer uma alteração {#annuler-une-modification}

**Ctrl+Z** desfaz e **Ctrl+Y** refaz. Pressione **Ctrl+Z** várias vezes para voltar mais.

Você pode desfazer tanto as alterações da cadeia quanto as dos ajustes. Quando você mantém uma tecla pressionada para percorrer os valores, todo o movimento é desfeito de uma vez. Cada aba tem suas próprias etapas.

## Ajustar um bloco {#regler-un-bloc}

Todos os blocos são ajustados da mesma maneira. Em quase todos os efeitos, o primeiro ajuste é a lista __Predefinição__, com sons prontos para tocar.

### Mudar um valor {#changer-une-valeur}

Para um número:

- __Seta para cima__ e __Seta para baixo__ o mudam em um passo pequeno.
- __Page Up__ e __Page Down__ o mudam em um passo grande.
- Você também pode digitar um valor e pressionar __Enter__ ou __Tab__. A unidade é opcional. __Esc__ descarta o que você digitou.

Para uma lista, pressione __Seta para cima__ ou __Seta para baixo__. **Alt+Seta para baixo** a abre.

Para uma caixa de seleção, pressione a **barra de espaço**.

Para saber os limites de um ajuste, pressione **F1**. O Namplivi os diz, com os passos e a unidade.

### Entender as unidades {#lire-les-unites}

- **Decibéis (dB).** Medem um nível. Em 0 dB, nada muda. Um valor positivo aumenta o som, um valor negativo o diminui.
- **Decibéis de escala completa (dBFS).** Medem um nível em relação ao máximo possível, que vale 0. Quanto mais negativo o valor, mais fraco o som. Você os encontra nos limiares do compressor e do noise gate.
- **Milissegundos (ms).** Medem uma duração. 1000 ms são um segundo.
- **Hertz (Hz).** Medem uma frequência, ou seja, a altura de um som, do grave ao agudo. Em uma modulação, medem uma velocidade: 1 Hz é uma ida e volta por segundo.
- **Batidas por minuto.** Medem um andamento, no delay.
- **Por cento (%).** Mede uma parte, como a de um efeito no som.

### Dosar um efeito com Mix {#doser-un-effet-avec-melange}

Muitos blocos têm um ajuste __Mix__. Em 0%, você ouve só o som original. Em 100%, ouve só o efeito.

Na maioria dos blocos, em 50% os dois sons tocam no nível máximo. Abaixo disso, é o efeito que diminui. Acima, é o som original. A [modulação](#modulation) é uma exceção: um diminui à medida que o outro aumenta.

### Entender um ajuste indisponível {#comprendre-un-reglage-grise}

Um ajuste indisponível não se aplica ao modo escolhido. __Tab__ passa direto por ele. O valor fica guardado para quando você mudar de modo. Por exemplo, o tempo de um delay fica indisponível quando os ecos seguem o andamento.

### Redefinir os ajustes {#retablir-les-reglages}

Para recomeçar de um ajuste conhecido, selecione o bloco e escolha __Redefinir os ajustes__ no menu __Bloco__. O botão de mesmo nome fica logo depois do último ajuste do bloco.

O resultado depende da lista __Predefinição__:

- **A lista está em Personalizado, ou o bloco não tem essa lista.** Os ajustes voltam ao valor inicial. Em um equalizador, por exemplo, cada região volta a 0 dB. __Tipo__ também volta: uma modulação vira um chorus de novo.
- **A lista está em uma predefinição.** O bloco mantém os valores dela. Os ajustes que ela não controla voltam ao valor inicial.

A lista passa para __Personalizado__ assim que você muda um valor da predefinição. Para voltar a ela, escolha-a de novo na lista. Para voltar a uma predefinição que você salvou, [carregue-a de novo](#charger-un-prereglage-dans-un-bloc).

O bloco mantém o nome, o modelo ou a resposta ao impulso, e continua ativado ou desativado. Um bloco NAM que tem um modelo também mantém o __Modo de saída do NAM__. **Ctrl+Z** traz seus ajustes de volta.

Em um harmonizador, o Namplivi pode fazer uma pergunta antes: consulte [Redefinir os ajustes do harmonizador](#retablir-les-reglages-de-l-harmoniseur).

### Usar os ajustes compactos {#utiliser-les-reglages-compacts}

Os ajustes compactos substituem todos os campos de um bloco por um único controle. Você passa de um ajuste para outro com as setas, sem __Tab__.

Para mudar de apresentação, pressione **Ctrl+E**, ou marque __Ajustes compactos__ no menu __Opções__. Essa escolha vale para todo o aplicativo.

1. Selecione um bloco e pressione __Tab__ para ir ao controle.
2. Escolha um ajuste com __Seta para a esquerda__ e __Seta para a direita__. Os que não se aplicam ao modo escolhido não aparecem.
3. Mude o valor dele:
   - __Seta para cima__ e __Seta para baixo__ o mudam em um passo pequeno. Em uma lista, mudam a opção. Em uma caixa de seleção, __Seta para cima__ marca e __Seta para baixo__ desmarca.
   - __Page Up__ e __Page Down__ o mudam em um passo grande.
   - __Home__ e __End__ o levam aos limites.
   - Para digitar um número, simplesmente comece a escrevê-lo, ou pressione __Enter__.
4. Pressione __Esc__ para voltar ao bloco.

A partir desse controle, __Tab__ leva ao botão [__Redefinir os ajustes__](#retablir-les-reglages).

## Tocar com um amplificador em um bloco NAM {#jouer-un-ampli-avec-un-bloc-nam}

NAM é a sigla de Neural Amp Modeler. Um *modelo NAM* é um arquivo `.nam` que reproduz o som de um amplificador ou de um pedal reais. Alguém gravou o aparelho com os botões em uma determinada posição, e o modelo reproduz essa posição.

Alguns modelos contêm só o amplificador. Outros contêm também o *gabinete*, ou seja, a caixa com o alto-falante. Um amplificador distorcido sem gabinete soa áspero, como um zumbido: [adicione um gabinete a ele](#ajouter-un-baffle).

### Experimentar os modelos incluídos {#essayer-les-modeles-fournis}

O Namplivi vem com sete modelos:

- Fender Deluxe Reverb
- Marshall JCM800 Clean
- Peavey 5150
- RiffSmith Clean
- RiffSmith Distorted
- RiffSmith Bass Clean
- RiffSmith Bass Distorted

Para passar de um para outro, vá aos ajustes de um bloco que toca um deles e mude __Modelo__. Cada escolha carrega o modelo na hora. Você compara da mesma maneira os modelos de qualquer pasta.

Eles ficam em `Documents\Namplivi\Models\examples`. Cada vez que é aberto, o Namplivi recoloca os que você mudou ou excluiu.

### Carregar um modelo NAM {#charger-un-modele-nam}

Quando você [adiciona um bloco NAM](#ajouter-un-bloc), o navegador de modelos se abre sozinho. Para mudar o modelo de um bloco que já está na cadeia:

1. Selecione o bloco NAM.
2. Pressione **Ctrl+M**, ou escolha __Escolher o modelo NAM do bloco…__ no menu __Bloco__. O navegador de modelos se abre na lista.
3. Percorra os modelos com as setas. Você ouve cada um no lugar do modelo do bloco.
4. Pressione __Enter__ ou o botão __Carregar__. __Esc__ fecha sem mudar nada.

Para encontrar outros modelos, [baixe-os do TONE3000](#telecharger-des-sons-sur-tone3000).

### Encontrar um modelo nas suas pastas {#trouver-un-modele-dans-vos-dossiers}

O navegador mostra os modelos de uma pasta e de suas subpastas. Ele se abre na última pasta usada.

- **Pesquisar por palavra.** Pressione **Ctrl+F** e digite palavras do nome, da pasta ou dos detalhes do modelo. __Seta para baixo__ volta à lista.
- **Mudar de pasta.** Pressione **Ctrl+L**, digite o caminho dela e pressione __Enter__. Você também pode pressionar o botão __Escolher uma pasta…__, ou percorrer __Árvore de pastas__, logo antes da lista, e pressionar __Enter__ na pasta certa. Sair da árvore com __Tab__ faz o mesmo, exceto para um disco inteiro.
- **Ler a pasta de novo.** Se você acabou de adicionar arquivos a ela, pressione **Ctrl+R** ou o botão __Atualizar__.
- **Abrir um único arquivo.** Pressione __Abrir um arquivo…__.

__Detalhes do modelo__ mostra o que o autor informou: o nome, o tipo de equipamento, os níveis. __Desconhecido__ significa que o arquivo não diz.

### Ouvir um modelo antes de carregá-lo {#ecouter-un-modele-avant-de-le-charger}

- __Pré-escuta.__ Toca o modelo selecionado assim que você para nele. Vem marcada.
- __Ouvir sozinho.__ Durante a pré-escuta, toca o bloco sem o resto da cadeia. Você ouve o amplificador sem seus efeitos.

O Namplivi se lembra dessas duas escolhas. Nada muda na sua cadeia enquanto você não carregar o modelo.

### Escolher o tamanho de um modelo {#choisir-la-taille-d-un-modele}

Alguns arquivos contêm um modelo em vários tamanhos. Nesse caso, aparece a lista __Tamanho do modelo a carregar__. O mais completo já vem escolhido. Um tamanho reduzido exige menos cálculo do computador e soa um pouco pior. Use-o se [o som estalar](#le-son-craque).

### Carregar um modelo que não informa sua taxa de amostragem {#charger-un-modele-qui-ne-dit-pas-sa-frequence}

Um modelo é feito para uma taxa de amostragem, ou seja, um número de medições do som por segundo. O Namplivi toca a 48.000 Hz.

- **O modelo informa outra taxa de amostragem.** O Namplivi o recusa: o timbre não seria o certo.
- **O modelo não informa nada.** O Namplivi pede sua autorização e se lembra dela para esse arquivo. Na maioria das vezes, você pode aceitar. Se o som parecer escuro demais ou estridente demais, experimente outro modelo.

Se você estava adicionando um bloco NAM e o modelo é recusado, nenhum bloco é adicionado.

### Ajustar um bloco NAM {#regler-un-bloc-nam}

- __Ganho de entrada.__ Empurra sua guitarra para dentro do amplificador, de -60 a 24 dB. Quanto mais você aumenta, mais ele distorce.
- __Volume de saída.__ Ajusta o nível do bloco, de -40 a 40 dB, sem mudar a distorção.
- __Graves__, __Médios__ e __Agudos.__ Mudam o timbre, de 0 a 10. Em 5, deixam o som como está.
- __Modelo.__ Carrega outro modelo da mesma pasta. Esse ajuste aparece quando o bloco tem um modelo.
- __Modo de saída do NAM.__ Consulte [Escolher entre Bruto e Normalizado](#choisir-entre-brut-et-normalise).
- __Mix entrada / modelo.__ Soma o som que entra no bloco ao do modelo. Em 100%, o valor inicial, você ouve só o modelo. Diminua-o para manter uma parte do som direto, como se faz muito com um baixo.

### Escolher entre Bruto e Normalizado {#choisir-entre-brut-et-normalise}

Nem todos os modelos foram gravados no mesmo nível. __Modo de saída do NAM__ deixa você escolher:

- __Normalizado.__ Leva todos os modelos mais ou menos ao mesmo volume. Assim você compara amplificadores sem que o mais alto pareça o melhor.
- __Bruto.__ Toca o modelo no nível da gravação.

Quando você carrega um modelo, o Namplivi escolhe __Bruto__ para um pedal e __Normalizado__ para o resto. Se você mudar esse ajuste, o bloco mantém sua escolha para os próximos modelos.

__Normalizado__ não está disponível enquanto o bloco não tem modelo, ou quando o Namplivi não consegue medir o volume do modelo.

### Colocar um pedal antes de um amplificador {#placer-une-pedale-devant-un-ampli}

1. [Adicione um bloco](#ajouter-un-bloc) NAM antes do bloco do amplificador. O navegador de modelos se abre.
2. Carregue um modelo de pedal.
3. Confira se __Modo de saída do NAM__ está em __Bruto__. Nem todo arquivo diz que contém um pedal.

Em __Bruto__, o pedal empurra o amplificador como o autor o ajustou. Para níveis ainda mais fiéis, consulte [Informar o nível máximo da sua interface](#indiquer-le-niveau-maximal-de-votre-interface).

### Adicionar um gabinete {#ajouter-un-baffle}

Uma *resposta ao impulso* é um arquivo WAV que contém a assinatura sonora de um gabinete, de uma sala ou de um aparelho. Muitas vezes ela é chamada de IR. Um bloco NAM pode tocar uma logo depois do seu modelo.

1. Selecione o bloco NAM.
2. Pressione **Ctrl+R**, ou escolha __Escolher uma resposta ao impulso…__ no menu __Bloco__.
3. Percorra a lista. Essa janela funciona como [o navegador de modelos](#trouver-un-modele-dans-vos-dossiers). Nela, __Ouvir sozinho__ toca a resposta com o modelo do bloco.
4. Pressione __Carregar__.

Se você não tem gabinetes, [baixe-os do TONE3000](#telecharger-des-sons-sur-tone3000), com o tipo __Respostas ao impulso__.

Pressione **Ctrl+R** de novo para trocar de gabinete. **Ctrl+Shift+I**, o comando __Remover a resposta ao impulso__, deixa de novo só o amplificador.

Não adicione um gabinete a um modelo que já contém um. O tipo de equipamento, nos detalhes do modelo, costuma indicar isso.

Para ajustar o gabinete à parte, ou usar um só para vários amplificadores, prefira adicionar um bloco [__Convolução__](#convolution).

### Usar suas próprias respostas ao impulso {#utiliser-vos-propres-reponses-impulsionnelles}

O Namplivi aceita arquivos WAV mono ou estéreo, de 8 a 192 kHz, em 16, 24 ou 32 bits. Um arquivo não pode passar de 32 MB nem de 20 segundos, sem contar o silêncio do final.

Coloque-os em `Documents\Namplivi\Impulse responses` para encontrá-los com facilidade.

## Adicionar efeitos {#ajouter-des-effets}

Para cada efeito, comece por uma predefinição próxima do que você quer e depois a ajuste. A lista __Predefinição__ mostra __Personalizado__ assim que você muda um valor da predefinição.

Os efeitos ficam na ordem que você quiser. Este é um ponto de partida comum:

1. Noise gate, compressor, pitch shifter
2. Boost ou pedal
3. Amplificador e gabinete
4. Equalizador, modulação, delay, reverb

### Boost {#boost}

O boost aumenta o nível, por exemplo para um solo. Antes de um amplificador, ele o faz distorcer mais. Depois, aumenta sobretudo o volume.

Para adicionar um, pressione **Ctrl+Shift+O** ou escolha __Adicionar um boost…__ no menu __Cadeia__.

#### Predefinições do boost {#prereglages-du-boost}

- __Boost limpo.__ Aumenta todo o som em 5 dB.
- __Boost de agudos.__ Aumenta os agudos em 9 dB e diminui os graves.
- __Boost de médios.__ Aumenta os médios em 7 dB e diminui um pouco os graves e os agudos.

#### Ajustes do boost {#reglages-du-boost}

- __Tipo.__ Muda o caráter do boost. __Limpo__ só aumenta o nível. __Agudos__ corta os graves. __Médios__ reforça os médios. Esses dois últimos distorcem suavemente.
- __Ganho de entrada.__ Aumenta ou diminui o som, de -60 a 24 dB. Um boost novo começa em 6 dB.

#### Substituir um boost pelo modelo de um pedal {#remplacer-un-boost-par-le-modele-d-une-pedale}

Para tocar com um pedal real no lugar do boost, selecione-o, pressione **Ctrl+M** e carregue um modelo. O boost vira um [bloco NAM](#regler-un-bloc-nam) e mantém seu ganho. **Ctrl+Z** traz o boost de volta.

### Compressor {#compresseur}

O compressor abaixa as notas fortes para aproximá-las das fracas. Seu toque fica mais uniforme e as notas duram mais. Costuma ficar no começo da cadeia, antes do amplificador.

Para adicionar um, pressione **Ctrl+Shift+C** ou escolha __Adicionar um compressor…__ no menu __Cadeia__.

#### Predefinições do compressor {#prereglages-du-compresseur}

Para uniformizar o toque:

- __Leve.__ Suaviza um som limpo sem se fazer notar.
- __Base rítmica uniforme.__ Nivela um acompanhamento e deixa passar o ataque da palheta.
- __Baixo estável.__ Mantém uma linha de baixo em um nível constante.

Para transformar o toque:

- __Sustain.__ Faz as notas durarem.
- __Sustain longo.__ Faz com que durem ainda mais, no espírito de um pedal.
- __Squash.__ Esmaga o ataque de verdade, como no funk ou no country.
- __Limitador.__ Segura só os picos mais fortes.

Uma predefinição também escolhe o tipo: __Pedal__ para __Base rítmica uniforme__ e __Sustain longo__, __Estúdio__ para as outras.

#### Escolher o tipo de compressor {#choisir-le-type-de-compresseur}

- __Pedal.__ Quatro ajustes simples. É o tipo inicial.
- __Estúdio.__ Todos os ajustes de um compressor de estúdio.

Os ajustes mostrados mudam com __Tipo__. Cada tipo guarda seus valores quando você passa para o outro.

#### Ajustes do tipo Pedal {#reglages-du-type-pedale}

- __Sustain.__ Define o quanto o som é comprimido, de 0 a 10. Quanto mais você aumenta, mais as notas duram.
- __Ataque.__ __Rápido__ segura o início das notas. __Lento__ deixa passar o ataque da palheta.
- __Mix.__ Mistura o som original com o som comprimido.
- __Nível.__ Aumenta ou diminui o resultado em até 24 dB. Aumente-o se o efeito deixar a guitarra baixa demais.

#### Ajustes do tipo Estúdio {#reglages-du-type-studio}

- __Limiar.__ O nível a partir do qual o compressor age, de -60 a 0 dBFS. Quanto mais baixo, mais vezes o compressor age.
- __Ratio.__ A força da compressão, de 1 a 20. Em 4, um som que passa do limiar em 4 dB fica só 1 dB acima dele. Em 1, nada muda.
- __Ataque.__ O tempo que o compressor leva para reagir, de 0,1 a 100 ms. Um valor mais longo deixa passar o ataque da palheta.
- __Liberação.__ O tempo que ele leva para parar de agir, de 10 a 2000 ms. Com um valor muito curto, dá para ouvir o volume subir entre as notas.
- __Ganho de saída.__ Aumenta ou diminui o resultado em até 24 dB, para compensar o nível perdido.
- __Mix.__ Mistura o som original com o som comprimido. As predefinições não mexem nele.

### Noise gate {#noise-gate}

O noise gate cala o chiado e o zumbido nos silêncios, e se abre assim que você toca. De preferência, coloque-o no começo da cadeia: um amplificador distorcido aumenta o ruído e torna mais difícil separá-lo das notas.

Para adicionar um, pressione **Ctrl+Shift+G** ou escolha __Adicionar um noise gate…__ no menu __Cadeia__.

#### Predefinições do noise gate {#prereglages-du-noise-gate}

- __Noise gate suave.__ Fecha devagar e abaixa o ruído sem eliminá-lo. Combina com um som limpo.
- __Noise gate firme.__ Fecha rápido e corta quase tudo, para paradas secas em um som distorcido.

#### Ajustes do noise gate {#reglages-du-noise-gate}

- __Limiar.__ O nível a partir do qual o som passa, de -100 a 0 dBFS. Aumente-o até o ruído sumir. Se o fim das notas for cortado, abaixe-o.
- __Retenção.__ Mantém o gate aberto por um momento depois da nota, de 0 a 200 ms.
- __Liberação.__ O tempo que o som leva depois para se apagar, de 5 a 500 ms.
- __Faixa.__ O quanto o ruído é abaixado, de 20 a 80 dB. Em 80 dB, ele fica praticamente cortado.

### Equalizador {#egaliseur}

O equalizador serve para corrigir o timbre: tirar um excesso de graves, dar mais clareza, destacar um solo. Depois do amplificador, ele muda o som final. Antes, muda a maneira como o amplificador distorce.

Para adicionar um, pressione **Ctrl+Shift+E** ou escolha __Adicionar um equalizador…__ no menu __Cadeia__.

#### Predefinições do equalizador {#prereglages-de-l-egaliseur}

- __Mais presença.__ Aumenta os agudos e diminui um pouco a região mais grave do som.
- __Graves mais firmes.__ Tira graves e acrescenta um pouco de médios.
- __Médios para solo.__ Destaca a guitarra no meio dos outros instrumentos.

#### Ajustes do equalizador {#reglages-de-l-egaliseur}

O equalizador divide o som em seis regiões, do grave ao agudo: um shelf de graves, as bandas 2 a 5 e um shelf de agudos. O shelf de graves age em tudo o que está abaixo da sua frequência, o shelf de agudos em tudo o que está acima. Uma banda age em torno da sua frequência.

- **Frequência.** Posiciona a região, de 20 a 20000 Hz. No início, as regiões estão em 100, 250, 650, 1600, 3500 e 8000 Hz.
- **Ganho.** Aumenta ou diminui a região em até 15 dB. Em 0 dB, o valor inicial, ela não muda nada.
- __Largura.__ Só para as quatro bandas, de 0,1 a 10. Um valor baixo atinge uma região larga, um valor alto uma região estreita.

Cada campo diz a região dele. Para a banda 2, você encontra __Frequência, banda 2__, __Ganho, banda 250 Hz__ e __Largura, banda 250 Hz__. Esses dois últimos nomes acompanham a frequência que você escolhe.

#### Encontrar uma frequência que incomoda {#trouver-une-frequence-genante}

1. Primeiro, abaixe o volume dos fones ou das caixas de som.
2. Aumente bastante o ganho de uma banda.
3. Toque enquanto move a frequência dela, até o defeito se destacar.
4. Abaixe o ganho dessa banda para menos de 0 dB.

### Modulação {#modulation}

A modulação põe o som em movimento. Um único bloco reúne oito efeitos: dois chorus, um flanger, um phaser, um vibrato e três tremolos.

Para adicionar uma, pressione **Ctrl+Shift+M** ou escolha __Adicionar uma modulação…__ no menu __Cadeia__.

#### Predefinições da modulação {#prereglages-de-la-modulation}

- __Chorus lento.__ Encorpa suavemente um som limpo.
- __Phaser lento.__ Faz o timbre girar aos poucos.
- __Tremolo de amplificador.__ Faz o volume pulsar, como em alguns amplificadores antigos.

#### Escolher o efeito de modulação {#choisir-l-effet-de-modulation}

Em __Tipo__, escolha um efeito:

- __Chorus.__ Acrescenta uma cópia do som um pouco desafinada, como se duas guitarras tocassem juntas.
- __Chorus de três vozes.__ A mesma ideia, com um som mais largo e mais denso.
- __Flanger.__ Varre o som com um efeito de sopro metálico.
- __Phaser.__ Varre o som com um efeito mais suave e giratório.
- __Vibrato.__ Faz a altura das notas ondular.
- __Tremolo óptico.__ Faz o volume variar.
- __Tremolo de polarização.__ Também faz o volume variar, à maneira de um amplificador valvulado que distorce levemente.
- __Tremolo harmônico.__ Faz os graves e os agudos variarem em sentidos opostos.

Os dois chorus são sempre em estéreo.

#### Ajustes comuns a todas as modulações {#reglages-communs-a-toutes-les-modulations}

- __Velocidade.__ O ritmo do movimento, de 0,05 a 10 Hz.
- __Profundidade.__ A amplitude do movimento, de 0 a 100%.
- __Idade.__ Imita o desgaste de um aparelho antigo, de 0 a 100%. Quanto mais você aumenta, mais irregular fica o movimento. Os chorus, o flanger e o vibrato também ficam mais escuros e mais ruidosos. Em 0%, o efeito é limpo.

#### Ajustes próprios de algumas modulações {#reglages-propres-a-certaines-modulations}

Um ajuste que não se aplica ao efeito escolhido fica indisponível.

- __Mix.__ Mistura o som original com o efeito, nos chorus, no flanger e no phaser. Em 50%, o movimento do flanger e do phaser é o mais marcado.
- __Feedback.__ Manda o som de volta para o efeito, de -95 a 95%, no flanger e no phaser. Quanto mais você se afasta de 0, mais o efeito ressoa. Um valor negativo dá outra cor.
- __Manual.__ A região que o flanger varre, de 0,2 a 10 ms. Um valor curto soa agudo e metálico, um valor longo soa mais grave e mais oco.
- __Estágios.__ A espessura do phaser: __4 estágios__, __6 estágios__, __8 estágios__ ou __12 estágios__.
- __Largura.__ Afasta as vozes dos chorus entre a esquerda e a direita. Em 0%, elas ficam no centro. As predefinições não mexem nela.
- __Drive.__ Empurra o som para dentro do efeito para fazê-lo distorcer, mais ou menos no mesmo volume. Age em todos os tipos, exceto __Tremolo óptico__ e __Tremolo harmônico__.
- __Compansor.__ Faz o efeito respirar com seu toque, nos chorus, no flanger e no vibrato. Quanto mais você aumenta, mais o ruído de fundo do efeito sobe e desce com suas notas.

### Delay {#delay}

O delay repete o que você toca: um único eco curto para encorpar o som, um ritmo encaixado na música ou longas camadas atrás de um solo. De preferência, coloque-o depois do amplificador, para que os ecos continuem nítidos.

Para adicionar um, pressione **Ctrl+Shift+D** ou escolha __Adicionar um delay…__ no menu __Cadeia__.

#### Predefinições do delay {#prereglages-du-delay}

Ecos livres:

- __Slapback.__ Um eco curto e quase único, logo depois da nota. Ele encorpa o som, como é comum no rockabilly e no country.
- __Eco de fita.__ Repetições escurecidas, com os médios à frente.
- __Eco de fita antigo.__ A mesma ideia, mais escura e mais espaçada.
- __Analógico.__ As repetições mais escuras da lista. Elas se misturam atrás da guitarra.
- __Ambiente.__ Ecos longos e numerosos, espalhados em estéreo, para criar camadas.
- __Delay discreto para solo.__ Alguns ecos em segundo plano, para dar amplitude a um solo sem sobrecarregá-lo.

Ecos encaixados no andamento. Depois, informe [o andamento da sua música](#caler-les-echos-sur-le-tempo):

- __Semínimas.__ Um eco a cada tempo do compasso.
- __Colcheias pontuadas.__ Um eco a cada três semicolcheias. Toque colcheias regulares: os ecos caem entre suas notas.
- __Colcheias pontuadas amplas.__ O mesmo ritmo, de um lado para o outro.
- __Colcheias em ping-pong.__ Um eco a cada colcheia, de um lado para o outro.

Uma predefinição não muda o andamento, nem os ajustes finos do estéreo, nem os do modelo NAM dos ecos.

#### Ajustar o tempo e o número dos ecos {#regler-la-duree-et-le-nombre-des-echos}

- __Tempo.__ O tempo entre uma nota e seu eco, de 1 a 2000 ms. Por volta de 100 ms, o eco vem logo atrás da nota. A partir de 300 ms, você o ouve bem separado. Um delay novo começa em 400 ms.
- __Feedback.__ A parte de cada eco que volta para criar outro, de 0 a 95%. Em 0%, você ouve um único eco. Quanto mais você aumenta, mais as repetições duram. O valor inicial é 25%.
- __Mix.__ Mistura a guitarra com os ecos. O valor inicial, 25%, deixa a guitarra à frente.

#### Encaixar os ecos no andamento {#caler-les-echos-sur-le-tempo}

1. Marque __Sincronizar ao andamento__. __Tempo__ fica indisponível.
2. Em __Valor de nota__, escolha um ritmo, da semibreve à fusa. Os valores pontuados e as tercinas também estão na lista.
3. Em __Andamento__, digite o andamento da música, de 20 a 300 batidas por minuto.

Em um software de música, o delay segue o andamento do software. O ajuste __Andamento__ só serve quando o software não informa nenhum.

O tempo de um eco nunca passa de 2 segundos. Em um andamento de 60, uma semibreve duraria 4 segundos: por isso ela é encurtada.

#### Distribuir os ecos em estéreo {#placer-les-echos-en-stereo}

__Modo__ diz como os ecos ocupam a esquerda e a direita:

- __Normal.__ Os ecos ficam no lugar do som original.
- __Ping-pong.__ Os ecos passam de um lado para o outro, começando pela esquerda.
- __Deslocamento.__ Cada eco chega de um lado um pouco antes do outro. A esquerda fica adiantada.

Outros ajustes detalham o modo escolhido:

- __Largura.__ Afasta os ecos para os dois lados, em __Ping-pong__ e em __Deslocamento__. Em 100%, eles vão até a ponta. Em 0%, se juntam no centro.
- __Primeiro eco à direita.__ Faz os ecos começarem pela direita, em __Ping-pong__.
- __Defasagem.__ O atraso de um lado em relação ao outro no primeiro eco, de 0 a 1000 ms, em __Deslocamento__. Ele cresce a cada repetição. Um valor pequeno, como os 20 ms iniciais, alarga o eco. Um valor grande o divide em dois.
- __Direita adiantada.__ Faz o eco da direita chegar primeiro, em __Deslocamento__.

#### Mudar o timbre dos ecos {#changer-le-timbre-des-echos}

Estes ajustes agem só nos ecos. O efeito deles aumenta a cada repetição: o terceiro eco é mais transformado que o primeiro.

Comece por estes dois. Muitas vezes, eles bastam para que os ecos se misturem atrás da guitarra:

- __Corte de agudos das repetições.__ Tira os agudos acima da frequência escolhida, de 1000 a 20000 Hz. Experimente 4000 Hz para ecos escuros. Em 20000 Hz, fica desativado.
- __Corte de graves das repetições.__ Tira os graves abaixo da frequência escolhida, de 20 a 1000 Hz. Experimente 150 Hz se os ecos embolam o som. Em 20 Hz, fica desativado.

Para ir além, você pode aumentar ou diminuir três regiões em até 12 dB. Em 0 dB, uma região não muda nada.

- **Os graves.** __Ganho do shelf de graves__ age abaixo de __Frequência do shelf de graves__, de 50 a 500 Hz.
- **Os médios.** __Ganho da banda média__ age em torno de __Frequência da banda média__, de 200 a 5000 Hz. __Largura da banda média (Q)__ vai de 0,3 a 4: um valor baixo atinge uma região larga, um valor alto uma região estreita.
- **Os agudos.** __Ganho do shelf de agudos__ age acima de __Frequência do shelf de agudos__, de 1000 a 10000 Hz.

Cuidado se __Feedback__ já estiver alto: uma região que você aumenta ganha nível a cada repetição, e os ecos podem não se apagar mais. Nesse caso, diminua __Feedback__ ou o ganho dessa região.

#### Passar os ecos por um modelo NAM {#faire-passer-les-echos-dans-un-modele-nam}

Os ecos podem passar por um modelo de amplificador ou de pedal. Eles se deformam um pouco mais a cada repetição. Sua guitarra não passa por ele.

1. Selecione o delay e pressione **Ctrl+M**.
2. Selecione um modelo e pressione __Carregar__.

Dois ajustes ficam então disponíveis, de -24 a 24 dB. O “modelo de loop” é o que você acabou de carregar no delay.

- __Drive do modelo de loop.__ Empurra os ecos para dentro do modelo. Quanto mais você aumenta, mais eles distorcem.
- __Nível do modelo de loop.__ Aumenta ou diminui os ecos na saída do modelo.

Para voltar a ecos sem modelo, escolha __Remover o modelo de loop do delay__ no menu __Bloco__.

### Reverb {#reverberation}

O reverb dá espaço à sua guitarra, de uma sala pequena a um manto sonoro imenso. Costuma ficar por último.

Para adicionar um, pressione **Ctrl+Shift+R** ou escolha __Adicionar um reverb…__ no menu __Cadeia__.

#### Predefinições do reverb {#prereglages-de-la-reverberation}

Para acompanhar com discrição:

- __Sala pequena.__ Uma sala curta e natural.
- __Mola de amplificador.__ Uma mola breve, como a de muitos amplificadores.
- __Placa curta.__ Um reverb breve, para uma base rítmica.

Para um espaço mais presente:

- __Mola surf.__ Uma mola muito marcada, como na surf music.
- __Placa grande.__ Um reverb longo e denso.
- __Sala de concerto.__ O espaço de uma grande sala de concerto.
- __Manto ambiente.__ Um reverb muito longo, tão forte quanto a guitarra.

#### Ajustes do reverb {#reglages-de-la-reverberation}

- __Tipo.__ O espaço ou o aparelho imitado: __Digital__, __Sala__, __Placa__, __Mola__ ou __Sala de concerto__.
- __Decaimento.__ A duração, de 0 a 100%. Para uma duração muito longa, use o tipo __Digital__ ou __Placa__.
- __Amortecimento de agudos.__ A velocidade com que os agudos se apagam, de 0 a 100%. Quanto mais você aumenta, mais escuro fica o reverb.
- __Mix.__ Mistura a guitarra com o reverb. O valor inicial é 25%.
- __Largura.__ Espalha o reverb entre a esquerda e a direita. Em 0%, ele fica no centro. Sua guitarra não sai do lugar.

### Convolução {#convolution}

Um bloco Convolução toca uma [resposta ao impulso](#ajouter-un-baffle), a assinatura sonora de um gabinete, de uma sala ou de um aparelho. Ele serve para colocar e ajustar um gabinete à parte, ou para recriar a acústica de um lugar real. É o único efeito sem predefinições.

#### Adicionar uma convolução {#ajouter-une-convolution}

1. Selecione o bloco que deve vir antes dela. Para um gabinete, é o amplificador.
2. Escolha __Adicionar uma convolução…__ no menu __Cadeia__.
3. Selecione um arquivo e pressione __Carregar__. O bloco recebe o nome do arquivo.

Nessa janela, __Ouvir sozinho__ toca a resposta depois do amplificador que vem antes dela, sem o resto da cadeia. Se não houver amplificador antes dela, essa caixa fica indisponível e você ouve a cadeia inteira.

Para trocar de arquivo, selecione o bloco e pressione **Ctrl+R**.

#### Ajustes da convolução {#reglages-de-la-convolution}

- __Nível.__ Aumenta ou diminui a resposta ao impulso em até 24 dB. O som original não muda.
- __Mix.__ Mistura o som original com a resposta. Para um gabinete, o Namplivi começa em 100%: mantenha esse valor, senão você também ouve o amplificador sem gabinete. Para uma sala, ele começa em 25%.

### Alargador estéreo {#elargisseur-stereo}

O alargador espalha um som mono entre a esquerda e a direita, e mantém os graves no centro. Em geral, coloque-o no fim da cadeia. Um som que já é estéreo mantém seus dois lados.

Para adicionar um, escolha __Adicionar um alargador estéreo…__ no menu __Cadeia__.

#### Predefinições do alargador {#prereglages-de-l-elargisseur}

- __Alargamento leve.__ Abre um pouco o som.
- __Alargamento para fones.__ Abre bastante o som, para tocar com fones de ouvido.

#### Ajustes do alargador {#reglages-de-l-elargisseur}

- __Largura.__ O quanto o som se espalha, de 0 a 100%. Em 0%, ele não muda.
- __Frequência de separação.__ O limite entre os graves, que ficam no centro, e o resto, que se espalha. Vai de 32,5 a 520 Hz.

### Pitch shifter {#pitch-shifter}

O pitch shifter muda a altura de tudo o que você toca, inclusive acordes. Com ele, você toca um semitom abaixo sem afinar de novo, ou dobra sua guitarra na oitava. Em geral, coloque-o no começo da cadeia.

Para adicionar um, escolha __Adicionar um pitch shifter…__ no menu __Cadeia__. Sem predefinição, ele não transpõe nada enquanto você não mudar __Transposição__.

#### Predefinições do pitch shifter {#prereglages-du-pitch-shifter}

Estas predefinições transpõem a guitarra. Você não ouve mais o som original:

- __Um semitom abaixo__
- __Um tom abaixo__
- __Oitava abaixo__
- __Oitava acima__

Estas predefinições mantêm sua guitarra e acrescentam um segundo som, mais discreto:

- __Dobra na oitava__
- __Dobra na oitava grave__, como um pedal de oitava
- __Dobra na quinta__
- __Dobra na quarta__
- __Dobra na terça maior__
- __Dobra na terça menor__

Uma dobra mantém sempre a mesma distância. Por isso, uma terça só soa certa em algumas notas da escala. Para uma voz que segue o tom da música, use o [harmonizador](#harmoniseur).

#### Ajustes do pitch shifter {#reglages-du-pitch-shifter}

- __Transposição.__ A mudança de altura, de -24 a 24 semitons. Doze semitons fazem uma oitava. __Page Up__ e __Page Down__ mudam uma oitava. Você pode digitar uma fração de semitom, como 0,1.
- __Janela de análise.__ O comprimento de som que o bloco examina: 20, 30, 40 ou 60 ms. Um valor longo acompanha melhor as notas graves, mas atrasa mais o som.
- __Mix.__ Mistura a guitarra com o som transposto.
- __Alinhar o ataque para a reprodução.__ Para tocar ao vivo, deixe esta caixa desmarcada: o atraso é menor. Para gravar em um software de música, marque-a: a nota cai no lugar certo quando você ouve a gravação. Esta caixa vem desmarcada no Namplivi e marcada em um software de música.

### Harmonizador {#harmoniseur}

O harmonizador acrescenta uma segunda voz aos seus solos, como duas guitarras que tocam em terças. Você informa a escala da música, e ele escolhe para cada nota a harmonia certa.

Para adicionar um, escolha __Adicionar um harmonizador…__ no menu __Cadeia__.

#### Informar o tom ao harmonizador {#indiquer-la-tonalite-a-l-harmoniseur}

1. Em __Tônica__, escolha a nota que dá nome ao tom: __Mi__ para uma música em mi menor. A lista só contém sustenidos: para si bemol, use __Lá sustenido__. Você também pode [tocar essa nota](#regler-la-tonique-en-jouant-une-note).
2. Em __Escala__, escolha a escala da música:
   - __Maior.__ Para uma música em tom maior.
   - __Menor natural.__ Para a maioria das músicas em tom menor. É a escala inicial.
   - __Dórica.__ Uma escala menor com a sexta nota um semitom acima. Em mi, o dó vira um dó sustenido.
   - __Menor harmônica.__ Uma escala menor com a sétima nota um semitom acima. Em mi, o ré vira um ré sustenido.

Em mi menor natural, com uma terça acima, um mi é acompanhado por um sol e um sol é acompanhado por um si.

#### Definir a tônica tocando uma nota {#regler-la-tonique-en-jouant-une-note}

1. Selecione o harmonizador. Inicie o som com **F5** se ele estiver parado.
2. Escolha __Definir a tônica tocando uma nota__ no menu __Bloco__.
3. Quando você ouvir “Toque uma nota”, toque uma única nota e deixe-a soar.

O Namplivi diz a tônica escolhida, por exemplo “Tônica: Lá”. A escala não muda: escolha-a na lista. **Ctrl+Z** traz a tônica anterior de volta.

__Esc__ interrompe a escuta sem mudar nada. Se o Namplivi não reconhecer nenhuma nota em dez segundos, ele avisa e a tônica continua a mesma.

Na [aba de uma faixa](#utiliser-le-plugin-dans-un-logiciel-de-musique), inicie a reprodução ou o monitoramento da faixa em vez de pressionar **F5**.

O comando fica indisponível quando o som está parado e durante um [silenciamento de emergência](#couper-le-son-en-urgence). O mesmo acontece quando o harmonizador está desativado, ou a via ou a seção que o contém.

#### Predefinições do harmonizador {#prereglages-de-l-harmoniseur}

- __Terça acima__ e __Terça abaixo.__ A harmonia clássica de duas guitarras.
- __Terça discreta acima.__ A mesma, em segundo plano atrás da guitarra.
- __Sexta acima__ e __Sexta abaixo.__ Uma harmonia mais aberta.
- __Quinta acima.__ O intervalo de um power chord.
- __Quarta abaixo.__ A mesma nota que a quinta, uma oitava abaixo.

Uma predefinição muda só o intervalo, a direção e o mix. Ela não mexe nos outros ajustes.

#### Ajustes do harmonizador {#reglages-de-l-harmoniseur}

Para escolher a voz:

- __Intervalo.__ A distância entre sua nota e a voz: __Terça__, __Quarta__, __Quinta__ ou __Sexta__.
- __Direção.__ Coloca a voz __Acima__ ou __Abaixo__.
- __Mix.__ Mistura a guitarra com a voz. Em 100%, você ouve só a voz.
- __Nota mais grave.__ As notas mais graves que esta não recebem voz. Assim, você pode tocar um riff sem harmonia nas cordas graves e depois um solo harmonizado. A lista vai de **Sol sustenido 1** a **Mi 6**. O mi grave de uma guitarra é **Mi 2**. No início, ela está em **Sol sustenido 1**: cada nota reconhecida recebe uma voz. Se __Mix__ estiver em 100%, você não ouve nada abaixo da nota escolhida.

Para afinar a voz com sua guitarra:

- __Intervalos puros.__ Ajusta com muita precisão a distância entre a voz e sua nota, para que as duas se fundam. Sem isso, elas podem ondular levemente quando você sustenta a nota, como duas cordas quase afinadas. Esta caixa vem desmarcada: a voz usa então os mesmos intervalos de uma guitarra afinada.
- __Diapasão do Lá 4.__ A altura do lá em que sua guitarra está afinada, de 392 a 494 Hz. Mantenha 440 Hz, a menos que seu lá esteja em outra frequência, como 432 Hz. Caso contrário, o harmonizador pode errar a nota. Este ajuste é separado do ajuste do [afinador](#personnaliser-l-accordeur).

Para mudar o movimento e o timbre da voz:

- __Deslize.__ O tempo que a voz leva para deslizar de uma nota à seguinte, de 0 a 1000 ms. Em 0, o valor inicial, ela muda de uma vez. Depois de um silêncio, ela começa direto na sua nota.
- __Agudos da voz.__ Diminui ou aumenta esses agudos, de -12 a 12 dB. Um valor negativo deixa a voz mais escura, um valor positivo mais brilhante. Em 0 dB, o valor inicial, ela não muda. Este ajuste não mexe na sua guitarra.
- __Corrigir os formantes.__ Os *formantes* são as regiões de frequência que um instrumento reforça, seja qual for a nota. São eles que lhe dão seu timbre. Uma voz transposta fica mais fina para o agudo e mais abafada para o grave. Marque esta caixa para que ela mantenha o timbre da sua guitarra. Esta caixa vem desmarcada.

Para colocar o harmonizador depois de uma distorção:

- __Detectar no som limpo.__ O harmonizador reconhece então suas notas na guitarra tal como ela entra na cadeia, antes de todos os blocos. Já a voz é sempre feita com o som que chega ao harmonizador. Esta caixa vem desmarcada.

#### Redefinir os ajustes do harmonizador {#retablir-les-reglages-de-l-harmoniseur}

A tônica, a escala, o diapasão e a nota mais grave dependem da música. Se você mudou um deles, [__Redefinir os ajustes__](#retablir-les-reglages) pergunta se deve redefini-los também:

- __Não.__ Mantém esses ajustes e redefine os outros. É a opção padrão.
- __Sim.__ Redefine esses ajustes com os outros: mi, menor natural, 440 Hz e sol sustenido 1.
- __Cancelar.__ Não muda nada. __Esc__ faz o mesmo.

#### Obter uma voz afinada {#obtenir-une-voix-juste}

- Toque uma nota de cada vez. Um acorde dá uma voz errada, ou nenhuma voz.
- Coloque o harmonizador antes da distorção, em um som nítido. Se ele estiver depois, marque __Detectar no som limpo__.
- Espere um atraso muito leve em todo o som, inclusive na guitarra. A voz entra quando o bloco reconhece a nota, um pouco mais tarde nos graves.
- Uma nota fora da escala recebe a mesma distância que a nota da escala logo abaixo dela.

Em um baixo afinado em 440 Hz, as notas mais graves que a da quarta casa da corda mi não são reconhecidas.

## Tocar vários sons em paralelo {#jouer-plusieurs-sons-en-parallele}

Você pode misturar dois amplificadores, ou manter a guitarra intacta ao lado de um efeito. Uma *seção paralela* divide o som entre várias *vias* que tocam ao mesmo tempo e depois as junta de novo.

Na cadeia, uma seção contém suas vias, e cada via contém seus blocos. __Seta para a direita__ abre uma seção ou uma via, __Seta para a esquerda__ a fecha.

### Adicionar um bloco em paralelo {#ajouter-un-bloc-en-parallele}

1. Selecione um bloco da cadeia, por exemplo seu amplificador.
2. Pressione **Ctrl+Shift+B**, ou escolha __Adicionar em paralelo…__ no menu __Cadeia__.
3. Escolha o tipo, a predefinição e o nome do novo bloco e pressione __OK__. Para um bloco NAM ou uma convolução, escolha em seguida o arquivo.

O bloco original agora está em uma via, e o novo em outra.

Para adicionar mais uma via, selecione uma via, um dos seus blocos ou a seção e pressione **Ctrl+Shift+B** de novo. Uma seção contém no máximo oito vias. Uma via não pode conter uma seção.

### Duplicar um bloco em paralelo {#dupliquer-un-bloc-en-parallele}

Para tocar duas versões do mesmo amplificador, uma à esquerda e outra à direita, selecione o bloco e pressione **Ctrl+D**, o comando __Duplicar em paralelo__ do menu __Editar__. A cópia vai para uma nova via e passa a ser o item selecionado. Depois, ajuste o [pan de cada via](#regler-une-voie).

Em uma via, **Ctrl+D** copia a via inteira, com seus blocos e seus ajustes. Para duplicar uma seção, pressione **Ctrl+C** e depois **Ctrl+V**.

### Mover um bloco de uma via para outra {#deplacer-un-bloc-d-une-voie-a-l-autre}

- **Alt+Seta para a esquerda** é o comando __Mover para a via anterior__.
- **Alt+Seta para a direita** é o comando __Mover para a via seguinte__.

O bloco vai para o fim da outra via. Uma via que fica sem blocos desaparece. Quando resta uma só via e você não mudou os ajustes dela, os blocos voltam ao seu lugar na cadeia.

### Mover, copiar e desativar uma via {#deplacer-copier-et-desactiver-une-voie}

Os comandos dos blocos também funcionam em uma via e em uma seção: [mover](#deplacer-un-bloc), [renomear](#renommer-un-bloc), [copiar](#copier-un-bloc), [excluir](#supprimer-un-bloc) e [desativar](#desactiver-un-bloc).

Para colar uma via copiada, selecione antes uma via: a cópia fica depois dela. Assim você pode levar uma via para outra seção. Uma seção só pode ser colada na cadeia principal, fora de qualquer via.

Uma via desativada não fica muda: o som a atravessa sem passar pelos blocos dela. Para silenciá-la, marque __Silenciar esta via__. Uma seção desativada também deixa o som passar, sem tocar suas vias.

### Ajustar uma via {#regler-une-voie}

Selecione a via e pressione __Enter__ para ir aos ajustes dela:

- __Volume da via.__ O nível dela na mistura, de -60 a 24 dB.
- __Pan.__ Coloca a via entre a esquerda e a direita. No centro, os dois lados tocam no volume máximo. Quando você vai para um lado, o outro abaixa até o silêncio.
- __Silenciar esta via.__ Silencia a via sem removê-la.
- __Ouvir só esta via.__ Silencia as outras vias da seção. Marque esta caixa em várias vias para ouvi-las juntas.
- __Inverter a polaridade.__ Inverte o sinal da via. Experimente esta caixa se duas vias juntas soarem ocas, ou mais baixo que uma só.
- __Atraso da via.__ Atrasa a via, de 0 a 250 ms. Alguns milissegundos entre uma via à esquerda e outra à direita alargam o som.

### Mover o pan a partir da cadeia {#deplacer-le-panoramique-depuis-la-chaine}

Em uma via ou em um dos seus blocos, sem abrir os ajustes:

- **Ctrl+Shift+Seta para a esquerda**, o comando __Pan para a esquerda__, move a via 10%.
- **Ctrl+Shift+Seta para a direita**, o comando __Pan para a direita__, a move 10% para o outro lado.
- **Ctrl+Shift+Home**, o comando __Centralizar o pan__, a traz de volta ao centro.

### Deixar as vias no mesmo nível {#donner-le-meme-niveau-aux-voies}

Um som mais alto muitas vezes parece melhor. Para comparar bem duas vias, deixe-as no mesmo nível.

1. Inicie o som com **F5** se ele estiver parado.
2. Selecione uma via da seção.
3. Pressione **Ctrl+Shift+L**, o comando __Igualar os níveis das vias__ do menu __Bloco__. Em uma via, __Tab__ também leva ao botão de mesmo nome.
4. Quando ouvir “Toque”, toque normalmente por alguns segundos. Os silêncios não contam.

O Namplivi ajusta o __Volume da via__ de cada uma e diz os valores. Ele não mexe nas vias silenciadas ou desativadas. __Esc__ interrompe a escuta, e **Ctrl+Z** desfaz o resultado.

### Corrigir duas vias que soam ocas juntas {#corriger-deux-voies-qui-sonnent-creux-ensemble}

Dois modelos podem responder com uma pequena diferença de tempo, ou em sentidos opostos. Misturados, eles perdem corpo.

O ajuste __Compensar diferenças de atraso e de polaridade__ da seção corrige isso, e já vem marcado. O Namplivi mede os modelos, atrasa as vias mais rápidas e corrige as que estão invertidas. Ele também compensa o atraso de um pitch shifter ou de um harmonizador colocado em uma via. Quando a medição de um modelo não é clara, ele não mexe no modelo: experimente então __Inverter a polaridade__ em uma das vias.

## Guardar e reencontrar seus sons {#garder-et-retrouver-vos-sons}

Uma cadeia salva guarda todo o seu som. Uma predefinição guarda um único bloco, para você usá-lo em outras cadeias.

### Salvar e compartilhar uma cadeia {#enregistrer-et-partager-une-chaine}

1. Pressione **Ctrl+S**, ou escolha __Salvar a cadeia__ no menu __Arquivo__.
2. Na primeira vez, dê um nome ao arquivo.

Para guardar outra versão, pressione **Ctrl+Shift+S**, o comando __Salvar como…__.

O arquivo tem a extensão `.namplivi`. Ele contém os blocos, seus ajustes, seus modelos e suas respostas ao impulso. Para compartilhar seu som, envie só esse arquivo: ele abre em qualquer computador que tenha o Namplivi. Antes, confira se a licença dos modelos permite isso.

A configuração de áudio não vai no arquivo, pois depende do seu equipamento.

Quando você salva uma cadeia de novo, a versão anterior fica na mesma pasta, com `.bak` no fim do nome. Para reabri-la, copie esse arquivo para outro lugar e retire `.bak` do nome.

### Abrir uma cadeia {#ouvrir-une-chaine}

1. Pressione **Ctrl+O**, ou escolha __Abrir uma cadeia…__ no menu __Arquivo__.
2. Percorra a lista. __Detalhes da cadeia__ mostra os blocos, os modelos e a data.
3. Pressione __Abrir__.

Esta janela funciona como [o navegador de modelos](#trouver-un-modele-dans-vos-dossiers). A pesquisa também olha nos detalhes: digite o nome de um amplificador para encontrar as cadeias que o usam.

Marque __Pré-escuta__ para ouvir uma cadeia assim que você parar nela. Esta caixa vem desmarcada. __Esc__ traz de volta a cadeia aberta, tal como estava.

### Passar de uma cadeia para outra {#passer-d-une-chaine-a-l-autre}

- **Reabrir uma cadeia recente.** No menu __Arquivo__, abra __Cadeias recentes__. Ali estão as nove últimas.
- **Percorrer uma pasta.** No menu __Arquivo__, escolha __Próxima cadeia__ ou __Cadeia anterior__. O Namplivi segue a ordem alfabética da pasta da cadeia aberta.

O som continua enquanto você muda de cadeia. Para um show, coloque suas cadeias em uma mesma pasta e comece os nomes com 01, 02, 03: elas ficam na ordem das músicas.

O Namplivi não recebe MIDI: você não pode mudar de som com uma pedaleira MIDI.

### Começar uma nova cadeia {#commencer-une-nouvelle-chaine}

Pressione **Ctrl+N**, ou escolha __Nova cadeia__ no menu __Arquivo__. A cadeia fica vazia, e o som atravessa o Namplivi sem mudar.

Se a cadeia anterior tiver alterações não salvas, o Namplivi pergunta se você quer salvá-las. Ele também pergunta quando você abre outra cadeia ou sai do Namplivi.

### Partir das cadeias de exemplo {#partir-des-chaines-d-exemple}

O Namplivi vem com seis cadeias de exemplo, na pasta `Documents\Namplivi\Chains\examples`:

- Classic Riffs In Stereo
- Contemplative 5150 lead
- Hold down the bass end
- Queen of Clean
- The 80s called
- Vintage Nashville Broadway

Modifique-as à vontade. Quando você salva, o Namplivi pede outra pasta, e o exemplo fica intacto.

### Encontrar um arquivo que falta {#retrouver-un-fichier-manquant}

Se um modelo ou uma resposta ao impulso não está mais no lugar, o Namplivi usa a cópia contida na cadeia. Se não houver cópia, ele procura o arquivo ao lado da cadeia e depois nas suas pastas, mesmo com outro nome.

Se não encontrar nada, a cadeia abre mesmo assim, e o Namplivi diz o nome do que falta. Coloque o modelo de volta na sua pasta de modelos, ou a resposta ao impulso na pasta dela, e reabra a cadeia. Você também pode [carregar outro modelo](#charger-un-modele-nam) no bloco.

### Continuar de onde você parou {#reprendre-la-ou-vous-en-etiez}

O Namplivi reabre sua última cadeia toda vez que inicia. Se o som estava ligado quando você saiu, ele volta a tocar. Se você o tinha parado com **F5** ou cortado com o [silenciamento de emergência](#couper-le-son-en-urgence), ele continua mudo.

Se o Namplivi ou o computador parou de repente, sua cadeia volta com as alterações não salvas. Pressione então **F5** para iniciar o som.

### Salvar um bloco como predefinição {#enregistrer-un-bloc-comme-prereglage}

1. Selecione o bloco.
2. Escolha __Salvar o bloco como predefinição…__ no menu __Bloco__.
3. Dê um nome ao arquivo e salve-o.

O Namplivi organiza as predefinições por tipo de bloco. Uma predefinição guarda os ajustes do bloco e o local do seu modelo ou da sua resposta ao impulso, mas não esses arquivos. Para compartilhar um som completo, [salve uma cadeia](#enregistrer-et-partager-une-chaine).

### Carregar uma predefinição em um bloco {#charger-un-prereglage-dans-un-bloc}

1. Selecione um bloco do mesmo tipo da predefinição.
2. Pressione **Ctrl+P**, ou escolha __Carregar uma predefinição…__ no menu __Bloco__.
3. Percorra a lista. Com __Pré-escuta__, você ouve cada predefinição na sua cadeia.
4. Pressione __Carregar__.

O bloco recebe os ajustes da predefinição e mantém seu nome. Se o modelo da predefinição foi movido ou modificado, o Namplivi avisa e carrega o resto.

### Adicionar um bloco a partir de uma predefinição {#ajouter-un-bloc-depuis-un-prereglage}

1. Selecione o bloco que deve ficar antes do novo.
2. Pressione **Ctrl+Shift+A**, ou escolha __Adicionar a partir de uma predefinição…__ no menu __Bloco__.
3. Selecione uma predefinição e pressione __Carregar__.

O novo bloco recebe o nome da predefinição.

### Abrir suas pastas {#ouvrir-vos-dossiers}

Seus arquivos ficam em `Documents\Namplivi`: as cadeias em `Chains`, os modelos em `Models`, as respostas ao impulso em `Impulse responses` e as predefinições em `Presets`.

Para copiá-los, renomeá-los ou excluí-los, use __Abrir uma pasta__, no menu __Arquivo__:

- __Abrir a pasta Namplivi__
- __Abrir a pasta das cadeias__
- __Abrir a pasta dos modelos__
- __Abrir a pasta das respostas ao impulso__
- __Abrir a pasta de predefinições__

Se seus modelos estão em outro lugar, deixe-os onde estão. Escolha a pasta deles no navegador de modelos, que abrirá nela da próxima vez.

## Baixar sons do TONE3000 {#telecharger-des-sons-sur-tone3000}

O TONE3000 é um site gratuito onde guitarristas compartilham modelos NAM e respostas ao impulso. Para usá-lo no Namplivi, você precisa de uma conta, também gratuita. Você pesquisa, ouve e baixa sem sair da sua cadeia.

### Entrar no TONE3000 {#vous-connecter-a-tone3000}

1. Pressione **Ctrl+Shift+T**, ou escolha __Navegar no TONE3000…__ no menu __TONE3000__.
2. Pressione __Entrar no TONE3000__. Seu navegador se abre.
3. Entre na sua conta ou crie uma e volte ao Namplivi.

Você só faz isso uma vez. O Namplivi se lembra da conexão.

Se o navegador não voltar ao Namplivi, use um código:

1. Pressione __Entrar com um código__.
2. Pressione __Abrir a página de acesso__. O código já está preenchido ali. Para digitá-lo em outro aparelho, leia-o na janela ou pressione __Copiar o código__.
3. Confirme no site. O Namplivi então se conecta sozinho.

Para sair da conta, escolha __Sair do TONE3000__ no menu __TONE3000__.

### Pesquisar um som {#chercher-un-son}

1. Na janela TONE3000, vá à aba __Pesquisa__. **Ctrl+Tab** passa de uma aba para outra.
2. Em __Pesquisar__, digite um amplificador, um pedal ou um criador e pressione __Enter__.
3. Percorra a lista __Sons__. __Ficha do som__ mostra o criador, o equipamento, a licença e a descrição do som selecionado.

Para ler a página completa de um som, pressione __Abrir a página do som no TONE3000__.

As outras abas mostram:

- __Favoritos.__ Os sons que você guardou.
- __Em alta.__ Os sons populares no momento.
- __Novidades.__ Os mais recentes.
- __Meus downloads no TONE3000.__ Os que você já baixou com a sua conta.
- __Meus sons.__ Os que você publicou.

### Refinar a pesquisa {#preciser-la-recherche}

Um ajuste indisponível não se aplica à aba aberta. O Namplivi se lembra das suas escolhas.

- __Tipo.__ __Modelos NAM__ (valor inicial), __Respostas ao impulso__ ou __Tudo__.
- __Equipamento.__ Tudo vem marcado. Desmarque __Tudo__ para desmarcar tudo de uma vez e depois marque __Amplificador e gabinete__, __Cabeçote__, __Gabinete__, __Pedal__, __Equipamento de estúdio__, __Espaço acústico__ ou __Experimental__. Pressione __Enter__ para refazer a pesquisa. Se nada estiver marcado, todos os sons são mostrados. Um cabeçote não tem gabinete: será preciso [adicionar um gabinete](#ajouter-un-baffle).
- __Arquitetura.__ A geração dos modelos: __A2__ (valor inicial), __A1__ ou __Personalizada__. Se você não encontrar um som um pouco antigo, experimente __A1__.
- __Ordenar por.__ A ordem dos sons: __Relevância__, __Em alta__, __Mais recentes__ ou __Mais baixados__.
- __Só criadores verificados.__ Mostra só os criadores verificados pelo TONE3000.
- __Só modelos calibrados.__ Mostra só os modelos que informam o nível em que foram gravados. Eles aproveitam o [nível máximo da sua interface](#indiquer-le-niveau-maximal-de-votre-interface).

### Guardar um som nos favoritos {#garder-un-son-en-favori}

Na lista, selecione o som e pressione **Ctrl+D**. Pressione de novo para retirá-lo dos favoritos.

### Ouvir um som na sua cadeia {#ecouter-un-son-dans-votre-chaine}

1. Antes de abrir o TONE3000, selecione na sua cadeia o bloco a substituir, por exemplo seu amplificador.
2. Inicie o som com **F5** se ele estiver parado.
3. No TONE3000, selecione um som e pressione __Ouvir__.
4. Toque. Você ouve o som no lugar do bloco, com seus efeitos.
5. Pressione __Parar de ouvir__, ou passe para outro som.

Se o bloco selecionado não aceita esse tipo de arquivo, por exemplo um gabinete em um compressor, você ouve o som em um novo bloco, logo depois dele.

Sua cadeia não muda, e nada fica guardado no seu computador.

### Colocar um som na sua cadeia {#mettre-un-son-dans-votre-chaine}

Selecione um som na lista e pressione um destes botões:

- __Carregar no bloco selecionado.__ Substitui o modelo ou a resposta ao impulso do bloco.
- __Adicionar como novo bloco.__ Adiciona um bloco depois do que está selecionado.

O Namplivi baixa o som, se for preciso, e fecha a janela.

Um som muitas vezes contém vários modelos, por exemplo um amplificador com ajustes diferentes. A partir da lista, o Namplivi usa o primeiro da arquitetura escolhida. Para escolher outro, pressione __Enter__ no som e selecione o modelo desejado em __Modelos__. __Esc__ volta à lista.

### Baixar para mais tarde {#telecharger-pour-plus-tard}

Selecione um som e pressione __Baixar__. Você recebe todos os modelos dele na arquitetura escolhida.

Para baixar só alguns:

1. Pressione __Enter__ no som. Os modelos que você ainda não tem já estão marcados.
2. Desmarque os que você não quer, com a **barra de espaço**.
3. Pressione o botão __Baixar__, que diz quantos modelos vai baixar.

__Esc__ cancela um download em andamento. Se não foi possível baixar um arquivo, o [__Diário__](#relire-les-annonces-dans-le-journal) diz por quê.

O botão muda se você já tem uma parte do som. __Baixar os modelos que faltam__ completa a coleção. __Baixar novamente__ substitui os arquivos, se você concordar.

Os arquivos vão para suas pastas de modelos e de respostas ao impulso, em uma subpasta com o nome do criador e do som. Você os encontra quando [carrega um modelo](#charger-un-modele-nam) ou [adiciona um gabinete](#ajouter-un-baffle).

### Excluir um download {#supprimer-un-telechargement}

1. Na janela TONE3000, vá à aba __Meus downloads no TONE3000__.
2. Selecione o som e pressione __Del__, ou escolha __Excluir o download__ no menu de contexto.

Os arquivos vão para a Lixeira. Se a sua cadeia usa esse som, o Namplivi avisa antes e diz o nome dos blocos envolvidos. Um bloco Convolução que o usa é excluído.

O som continua na lista: ela mostra tudo o que sua conta já baixou, mesmo o que não está mais no computador.

## Afinar {#vous-accorder}

O afinador diz a nota que você toca e o quanto ela está alta ou baixa demais. Ele também toca um *tom de referência* para você afinar de ouvido. Funciona para guitarra e para baixo, até o si grave de um baixo de cinco cordas.

### Afinar uma corda {#accorder-une-corde}

1. Pressione **Ctrl+T**, ou escolha __Afinador…__ no menu __Áudio__. O som inicia se estava parado. Na primeira vez, aparece uma explicação: __Esc__ a fecha.
2. Toque uma corda. O Namplivi diz a nota mais próxima e o desvio, por exemplo “Lá 2, 4 cents acima”. Um *cent* é um centésimo de semitom.
3. Gire a tarraxa. Quanto mais perto você chega, mais rico fica o tom de referência: entra uma oitava e, quando a corda está afinada, mais uma.
4. Quando ouvir as três notas, passe para a próxima corda.
5. Pressione __Esc__ para fechar o afinador.

No início, você ouve só o tom de referência, sem a sua guitarra. Para ouvi-la também, mude __O que se ouve__.

### Escolher o que o afinador diz {#choisir-ce-que-dit-l-accordeur}

- __Nota ouvida.__ Mostra a última nota e seu desvio.
- __Dizer a nota.__ Este botão repete a última nota.
- __Dizer as notas.__ Diz cada nota que você toca. Desmarque esta caixa para afinar só de ouvido.
- __Dizer o desvio.__ Acrescenta o desvio ao nome da nota e o repete quando ele muda.

__Dizer as notas__ e __Dizer o desvio__ vêm marcadas.

### Personalizar o afinador {#personnaliser-l-accordeur}

- __O que se ouve.__ Você escolhe: __Só o tom de referência__, __Tom de referência e guitarra sem efeitos__ ou __Tom de referência e cadeia__.
- __Forma de onda.__ O timbre do tom de referência: __Quadrada__, __Dente de serra__ (valor inicial), __Senoidal__ (a mais suave) ou __Triangular__.
- __Diapasão do Lá 4.__ A altura de referência, de 400 a 480 Hz. Mantenha 440 Hz, a não ser que os outros músicos usem outro valor.
- __Limiar de afinação.__ O desvio abaixo do qual uma corda é considerada afinada, de 1 a 10 cents. O valor inicial é 3.
- __Duração da nota.__ O tempo que uma nota precisa durar para ser reconhecida, de 50 a 500 ms. Aumente este valor se o afinador mudar de nota rápido demais.

Para ajustar o som do tom de referência:

- __Volume do tom de referência.__ Ajusta o conjunto.
- __Volume da nota base.__ Ajusta a própria nota.
- __Volume da primeira oitava.__ Ajusta a oitava que entra quando você chega perto.
- __Volume da segunda oitava.__ Ajusta a que entra quando a corda está afinada.

O Namplivi guarda esses ajustes para a próxima vez.

### Verificar a afinação ao longo do braço {#verifier-la-justesse-le-long-du-manche}

Afine a corda solta e depois toque-a na 12ª casa. Se o desvio mudar, é preciso ajustar o carrinho da ponte:

- **A nota está alta demais.** Afaste o carrinho do braço.
- **A nota está baixa demais.** Aproxime-o do braço.

Afine a corda de novo depois de cada ajuste.

## Ajustar os níveis {#regler-les-niveaux}

### Ajustar o nível de entrada {#regler-le-niveau-d-entree}

1. Inicie o som com **F5** se ele estiver parado.
2. Escolha __Verificar o nível de entrada__ no menu __Áudio__. Há um botão com o mesmo nome nos [ajustes globais](#parcourir-les-reglages-globaux).
3. Quando ouvir “Toque forte”, toque tão forte quanto no palco.
4. Ouça o resultado e gire o botão de ganho da sua interface se o Namplivi pedir.
5. Repita até ouvir que o nível está correto.

O Namplivi escuta cerca de quatro segundos do que você toca, sem contar os silêncios. Ele não muda nenhum ajuste. __Esc__ interrompe a escuta, e ela para sozinha se você não tocar.

O nível está correto quando suas notas mais fortes ficam entre 3 e 20 dB abaixo da saturação.

### Ajustar o volume geral {#regler-le-volume-general}

__Volume geral__ ajusta o nível da cadeia inteira, depois do último bloco, de -60 a 24 dB. Ele está nos [ajustes globais](#parcourir-les-reglages-globaux) e é salvo com a cadeia.

Duas teclas o mudam em 1 dB, onde quer que você esteja na janela. Em um teclado ABNT2, o **colchete quadrado de fechamento** o abaixa e o **colchete quadrado de abertura** o aumenta. Para outro teclado, consulte [Teclas que dependem do seu teclado](#les-touches-qui-dependent-de-votre-clavier).

### Verificar o nível de saída {#verifier-le-niveau-de-sortie}

1. Inicie o som com **F5** se ele estiver parado.
2. Escolha __Verificar o nível de saída__ no menu __Áudio__. Em um teclado ABNT2, você também pode pressionar o **til**.
3. Quando ouvir “Toque forte”, toque forte.

O Namplivi diz a margem que resta antes da saturação, ou o quanto a saída a ultrapassa. Ele não muda o volume.

### Corrigir uma saturação na saída {#corriger-une-saturation-en-sortie}

Quando a saída satura, o Namplivi avisa, diz de quanto é a saturação e qual tecla a corrige. Em um teclado ABNT2, é o **acento agudo**. Você também pode escolher __Corrigir a saturação na saída__ no menu __Áudio__.

O Namplivi abaixa então o __Volume geral__ só o necessário, mais 1 dB de margem. Se você tocar do mesmo jeito, a saída não satura mais. Aumente o volume dos fones ou das caixas de som para recuperar o volume perdido.

O Namplivi nunca abaixa o volume sem você pedir. **Ctrl+Z** desfaz a correção.

Para uma guitarra menos distorcida, é outra coisa: abaixe o [ganho de entrada do bloco NAM](#regler-un-bloc-nam).

### Informar o nível máximo da sua interface {#indiquer-le-niveau-maximal-de-votre-interface}

Este ajuste é opcional. Com ele, o Namplivi sabe em que nível real sua guitarra toca. Um modelo de amplificador distorce então mais ou menos tanto quanto o amplificador original.

1. Procure na ficha técnica da sua interface o nível de entrada máximo da entrada de instrumento, em dBu.
2. Pressione **F4** para abrir a configuração de áudio.
3. Digite esse valor, de -20 a 40, em __Nível de entrada máximo em dBu__ e pressione __Aplicar__.
4. Coloque o ganho da interface na posição que a ficha indica, em geral no mínimo.

O valor só vale para essa posição do ganho. Se você não o conhece, deixe o campo vazio.

Só os modelos que informam seu nível se beneficiam disso. Se tanto um pedal quanto o amplificador que vem depois dele o informam, o pedal empurra o amplificador como na realidade.

O Namplivi guarda um valor para cada interface.

### Medir os níveis de um bloco NAM {#mesurer-les-niveaux-d-un-bloc-nam}

O medidor numérico mede o nível antes e depois de um modelo. Ele serve sobretudo para entender um som baixo ou alto demais.

1. Selecione um bloco NAM, com o som ligado.
2. Pressione **Ctrl+L**, ou escolha __Medidor numérico NAM…__ no menu __Bloco__.
3. Pressione __Medir dois segundos__ e toque.

Você lê os níveis em três pontos: na entrada do Namplivi, na entrada do modelo e na saída do bloco. O *pico* é o nível mais alto, *RMS* é o nível médio. Os dois estão em [dBFS](#lire-les-unites): quanto mais perto de 0, mais alto é o som.

__Cancelar a medição__ interrompe a medição e mostra os níveis já medidos. **Ctrl+L** passa desta janela para a cadeia e vice-versa.

## Configurar o áudio {#configurer-l-audio}

Pressione **F4**, ou escolha __Configuração de áudio…__ no menu __Áudio__. Nada muda enquanto você não pressionar __Aplicar__.

No Mac, alguns ajustes são diferentes: consulte [Configurar o áudio no Mac](#configurer-l-audio-sur-mac).

### Escolher sua interface de áudio {#choisir-votre-interface-audio}

- __Driver ASIO.__ Sua interface.
- __Painel do driver…__ Abre os ajustes fornecidos pelo fabricante.
- __Canal de entrada.__ A entrada em que a guitarra está conectada.
- __Dispositivo de saída.__ Para onde vai o som. Mantenha __Saídas do driver ASIO__ para tocar com o menor atraso. Um dispositivo do Windows, como um fone Bluetooth ou USB, também funciona, mas aumenta o atraso.
- __Canal de saída esquerdo__ e __Canal de saída direito.__ As saídas usadas. Ficam indisponíveis com um dispositivo do Windows.
- __Som de teste.__ Toca um som à esquerda e depois à direita, para você conferir suas escolhas antes de aplicá-las.
- __Atualizar dispositivos.__ Atualiza as listas quando você acaba de conectar uma interface.

O Namplivi guarda os ajustes de cada interface.

### Reduzir a latência, o atraso entre seus dedos e o som {#reduire-la-latence-le-retard-entre-vos-doigts-et-le-son}

- __Período solicitado em amostras.__ A quantidade de som processada de cada vez. Um valor pequeno reduz a latência, mas exige mais do computador. Diminua-o aos poucos, até que [o som estale](#le-son-craque), e depois volte um passo. Sua interface pode manter um período diferente do solicitado: [o estado do áudio](#lire-l-etat-audio) mostra o que está em uso.
- __Taxa de amostragem em hertz.__ Prefira 48000, a taxa em que o Namplivi toca. Ele converte as outras.

Alguns blocos também acrescentam um atraso: o [pitch shifter](#pitch-shifter), o [harmonizador](#harmoniseur) e, bem menos, um bloco NAM com a [sobreamostragem](#reduire-les-sons-parasites-d-une-forte-distorsion).

### Reduzir os sons indesejados de uma distorção forte {#reduire-les-sons-parasites-d-une-forte-distorsion}

Uma distorção forte pode acrescentar sons que não fazem parte das notas que você toca. A __Sobreamostragem dos modelos NAM__ os reduz, mas exige mais cálculo do computador.

- __Não.__ O ajuste inicial.
- **2×**, **4×** ou **8×.** Quanto maior o valor, menos sons indesejados restam. O cálculo de cada bloco NAM é multiplicado mais ou menos por esse número.

Experimente **2×** primeiro. Volte a um valor menor se o som estalar. Os modelos cujos [detalhes](#trouver-un-modele-dans-vos-dossiers) indicam a arquitetura LSTM não se beneficiam disso.

### Tocar junto com uma música ou se gravar {#jouer-sur-un-morceau-ou-vous-enregistrer}

O Namplivi não reproduz músicas e não grava o que você toca.

- **Para tocar junto com uma música.** Reproduza-a em outro aplicativo. Se você não ouvir os dois juntos, escolha um dispositivo do Windows em __Dispositivo de saída__.
- **Para se gravar.** Use [o plugin em um software de música](#utiliser-le-plugin-dans-un-logiciel-de-musique).

### Desconectar e reconectar sua interface {#debrancher-et-rebrancher-votre-interface}

Você pode desconectar sua interface sem fechar o Namplivi. O som para e volta sozinho quando você a reconecta, exceto durante um [silenciamento de emergência](#couper-le-son-en-urgence).

### Ler o estado do áudio {#lire-l-etat-audio}

Pressione **Ctrl+I**, ou escolha __Estado do áudio e do modelo…__ no menu __Áudio__. A janela mostra:

- A interface, a taxa de amostragem e o período em uso, e se o Namplivi converte a taxa.
- A latência total, em milissegundos.
- O nível na entrada no momento em que você abre a janela, e o nível mais alto na saída.
- A carga do computador e depois a de cada bloco, do mais pesado ao mais leve. Perto de 100%, o som pode estalar.
- O número de erros.
- O modelo do bloco selecionado.

Os valores não mudam enquanto você lê. Para atualizá-los, feche a janela com __Esc__ e abra-a de novo.

## Usar o plugin em um software de música {#utiliser-le-plugin-dans-un-logiciel-de-musique}

Com o plugin Namplivi, você grava sua guitarra em um software de música. Você monta o som no Namplivi, com os mesmos comandos.

O plugin foi testado com o REAPER e, no Mac, com o GarageBand.

### Adicionar o plugin a uma faixa {#ajouter-le-plugin-a-une-piste}

1. No seu software de música, adicione o efeito **Namplivi** à faixa da sua guitarra. No Windows, é um plugin VST3.
2. Abra a janela do plugin.
3. Pressione __Editar no Namplivi__.

O Namplivi se abre em uma nova aba, que tem o nome da faixa, ou “Instância 1” se ela não tiver nome. Ali você monta a cadeia como de costume. Cada plugin tem sua própria aba.

A janela do plugin também contém um campo __Estado__, que mostra o nome da cadeia e diz se o plugin está conectado ao Namplivi. Um campo __Erros__ aparece em caso de problema.

### Passar de uma aba para outra {#passer-d-un-onglet-a-l-autre}

- **Ctrl+Tab** passa para a __Próxima aba__ e **Ctrl+Shift+Tab** para a __Aba anterior__.
- **Ctrl+1** a **Ctrl+9** vão direto para uma aba, de __Aba 1__ a __Aba 9__. A primeira é a aba local.
- **Ctrl+F4**, o comando __Fechar aba__, fecha a aba de uma faixa. O plugin continua tocando. Para reabrir a aba dele, pressione de novo __Editar no Namplivi__.

A aba local não pode ser fechada.

### Escolher o modo de entrada {#choisir-le-mode-d-entree}

Uma faixa pode ser estéreo. Nos [ajustes globais](#parcourir-les-reglages-globaux) da aba dela, __Modo de entrada__ define o que a cadeia recebe:

- __Média dos dois canais.__ Mistura a esquerda e a direita.
- __Somente esquerdo__ ou __Somente direito.__ Usa um único lado. Escolha o da guitarra quando o outro está vazio.
- __Mono duplo.__ Processa a esquerda e a direita separadamente, com a mesma cadeia. Use-o se a faixa contém dois sons diferentes.

### Salvar seu som com a música {#enregistrer-votre-son-avec-le-morceau}

Seu software de música salva a cadeia junto com a música. Para usá-la em outro lugar, pressione **Ctrl+S** na aba da faixa: você guarda uma cópia em um arquivo.

Nessa aba, **Ctrl+N** e **Ctrl+O** substituem a cadeia sem perguntar se você quer salvar. **Ctrl+Z** traz a anterior de volta.

### Automatizar o plugin {#automatiser-le-plugin}

Seu software de música pode variar dois ajustes do plugin ao longo da música, cada um de -60 a 24 dB:

- __Ganho de entrada.__ O nível da guitarra antes da cadeia.
- __Volume de saída.__ O nível depois da cadeia.

### Entender o que muda na aba de uma faixa {#comprendre-ce-qui-change-dans-l-onglet-d-une-piste}

- **Início do som.** Seu software de música cuida disso, e **F5** não serve aqui. Para trazer o som de volta depois de um silenciamento de emergência, pressione **Ctrl+Shift+Espaço** de novo.
- __Configuração de áudio.__ **F4** ajusta só o nível de entrada máximo e a sobreamostragem. Esses dois ajustes também valem para a aba local.
- __Afinador.__ Ele ouve a faixa e toca seu tom de referência na faixa.
- __Delay.__ Ele segue [o andamento da música](#caler-les-echos-sur-le-tempo).
- **Verificação dos níveis.** Antes, inicie a reprodução ou o monitoramento da faixa se o Namplivi pedir. Os [dois ajustes do plugin](#automatiser-le-plugin) não contam: a entrada é medida antes de __Ganho de entrada__, a saída antes de __Volume de saída__.
- **Saturação.** Corrija-a como de costume, ou abaixe o volume da faixa no seu software: o som deixa de saturar.
- **Atraso dos blocos.** Na reprodução, seu software compensa o atraso do pitch shifter e do harmonizador.

### Usar o plugin sem o aplicativo {#utiliser-le-plugin-sans-l-application}

O plugin toca sua cadeia mesmo com o Namplivi fechado. Você só abre o Namplivi para modificar o som.

Nesse caso, o [silenciamento de emergência](#couper-le-son-en-urgence) não age no plugin. Corte o som no seu software de música.

## Personalizar e atualizar o Namplivi {#personnaliser-et-mettre-a-jour-namplivi}

### Mudar de idioma {#changer-de-langue}

No menu __Opções__, abra __Idioma__ e escolha um idioma. A mudança é imediata.

O Namplivi fala sete idiomas: **Deutsch**, **English**, **Español**, **Français**, **Italiano**, **Português (Brasil)** e **日本語** (japonês). Na primeira vez, ele usa o do Windows, ou o inglês se não falar esse idioma.

### Atualizar o Namplivi {#mettre-a-jour-namplivi}

Feche antes seu software de música: o aplicativo e o plugin precisam ter a mesma versão.

O Namplivi procura uma nova versão toda vez que inicia. Você pode ler as novidades e escolher __Sim__ para instalá-la. O Namplivi se fecha, se atualiza e reinicia. Suas alterações não salvas são conservadas.

O Namplivi oferece cada versão uma única vez, e nunca enquanto o som está ligado. Para instalá-la mais tarde, escolha __Procurar atualizações…__ no menu __Ajuda__.

### Saber qual é a sua versão {#connaitre-votre-version}

Escolha __Sobre o Namplivi__ no menu __Ajuda__. Ali estão a versão, a licença e os componentes usados.

### Relatar um problema {#signaler-un-probleme}

1. No menu __Ajuda__, marque __Diário detalhado__.
2. Reproduza o problema.
3. No menu __Ajuda__, escolha __Abrir a pasta do registro de diagnóstico__. O arquivo `namplivi.log` está selecionado.
4. Descreva o problema, em inglês ou em francês, na [página de problemas do Namplivi](https://github.com/thyhellcat/namplivi/issues). Anexe o arquivo.

Esse arquivo pode conter nomes de pastas e de arquivos do seu computador. Leia-o antes de publicá-lo.

### Desinstalar o Namplivi {#desinstaller-namplivi}

Desinstale o Namplivi pelas configurações do Windows, como qualquer outro aplicativo. O desinstalador pergunta se você quer apagar também os ajustes dele. __Sim__ apaga ainda o backup da sua última cadeia, e os modelos e respostas ao impulso que o Namplivi copiou das cadeias abertas. Nos dois casos, seus arquivos da pasta `Documents\Namplivi` são conservados. Seu acesso ao TONE3000 continua salvo no computador: para apagá-lo, [saia do TONE3000](#vous-connecter-a-tone3000) antes de desinstalar.

Para um Mac, consulte [Desinstalar o Namplivi do Mac](#desinstaller-namplivi-du-mac).

## Usar o Namplivi no Mac {#utiliser-namplivi-sur-mac}

O Namplivi funciona do mesmo modo no Mac e no Windows. Este capítulo reúne tudo o que é diferente.

### Verificar seu Mac {#verifier-votre-mac}

Você precisa de:

- **Um Mac com chip da Apple.** Os Macs com processador Intel não são compatíveis.
- **macOS 11 ou uma versão mais recente.**
- **Uma interface de áudio.** Ela não precisa de driver ASIO.
- **VoiceOver.**

### Instalar o Namplivi no Mac {#installer-namplivi-sur-mac}

1. Baixe `Namplivi.dmg` na [página de versões do Namplivi](https://github.com/thyhellcat/namplivi/releases/latest) e abra-o.
2. Copie o Namplivi para a pasta **Aplicativos**.
3. Abra o Namplivi a partir dessa pasta, não da imagem de disco. Essa primeira abertura também instala o plugin.
4. Quando o macOS pedir acesso ao microfone, aceite. Sua guitarra depende dessa autorização, mesmo com uma interface de áudio.

Siga agora [Tocar seu primeiro som](#jouer-votre-premier-son), com duas diferenças. Na configuração de áudio, você escolhe sua interface em __Dispositivo de entrada__, e não em __Driver ASIO__. E o atalho do silenciamento de emergência é <!-- mute-chord-mac -->.

### Usar as teclas do Mac {#utiliser-les-touches-du-mac}

Neste manual, substitua:

- __Ctrl__ por __Comando__.
- __Alt__ por __Option__.

Alguns atalhos usam a tecla __Control__, porque o macOS já reserva a versão com __Comando__:

- Silenciamento de emergência: <!-- mute-chord-mac -->.
- Escolher o modelo NAM de um bloco: **Control + M**.
- Mudar de aba: **Control + Tab**.

Outros atalhos são diferentes:

- Configuração de áudio: <!-- settings-chord-mac -->, como os ajustes dos outros aplicativos do Mac. **F4** também funciona.
- Refazer: **Shift + Comando + Z**.
- Excluir: a tecla de apagar, sozinha ou com __Comando__.
- Centralizar o pan: também **Shift + Comando + Seta para baixo**.
- Fechar uma aba: **Comando + W**.
- Sair: **Comando + Q**.

A lista completa está em [Atalhos no Mac](#raccourcis-sur-mac).

### Abrir os menus com o VoiceOver {#ouvrir-les-menus-avec-voiceover}

As teclas do VoiceOver, escritas VO, são por padrão **Control + Option**.

- **A barra de menus.** Pressione **VO + M**.
- **O menu de contexto.** Pressione **VO + Shift + M** em um item da cadeia.

### Usar as teclas de função {#utiliser-les-touches-de-fonction}

Na maioria dos teclados de Mac, as teclas **F1** a **F12** ajustam primeiro o brilho ou o volume. Segure a tecla **Fn**, ou globo, para usá-las no Namplivi: **Fn+F5** inicia o som.

Para não precisar mais segurar **Fn**:

1. Abra **Ajustes do Sistema** e depois **Teclado**.
2. Pressione **Atalhos de Teclado…** e escolha **Teclas de Função**.
3. Ative **Usar as teclas F1, F2, etc. como teclas de função padrão**.

### Configurar o áudio no Mac {#configurer-l-audio-sur-mac}

No menu **Namplivi**, escolha __Ajustes…__. A janela é a mesma do Windows, com três diferenças:

- __Dispositivo de entrada.__ Substitui o driver ASIO. Escolha sua interface de áudio.
- __Dispositivo de saída.__ Passa sozinho para a sua interface quando você a escolhe na entrada. Você pode escolher outro, mas ele aumenta o atraso.
- __Painel do driver…__ Não existe no Mac.

Os outros ajustes estão descritos em [Configurar o áudio](#configurer-l-audio).

### Evitar uma microfonia com o microfone do Mac {#eviter-un-larsen-avec-le-micro-du-mac}

Quando a entrada é o microfone do Mac e a saída são os alto-falantes dele, o Namplivi pede confirmação antes de iniciar o som. Uma microfonia forte é provável. Prefira conectar um fone de ouvido ou uma interface de áudio.

### Manter a voz do VoiceOver nos outros aplicativos {#garder-la-voix-de-voiceover-dans-les-autres-applications}

Quando outro aplicativo está em primeiro plano, uma voz do sistema pode dizer os anúncios do Namplivi no lugar do VoiceOver. Para manter o VoiceOver:

1. Abra **Utilitário do VoiceOver** e depois **Geral**.
2. Marque **Permitir que o VoiceOver seja controlado com AppleScript**.
3. Se o macOS perguntar se o Namplivi pode controlar o VoiceOver, aceite.

### Usar o plugin no Mac {#utiliser-le-plugin-sur-mac}

O Namplivi instala duas versões do plugin:

- **Audio Unit.** Para o Logic, o GarageBand e os outros softwares que usam esse formato.
- **VST3.** Para o REAPER e os outros softwares que usam esse formato.

O plugin é atualizado quando você abre o aplicativo. Se o seu software de música não o encontrar, abra o Namplivi uma vez e reinicie o software.

### Encontrar seus arquivos no Mac {#trouver-vos-fichiers-sur-mac}

Suas pastas ficam em `~/Documents/Namplivi`, com os mesmos nomes do Windows: `Chains`, `Models`, `Impulse responses` e `Presets`.

### Desinstalar o Namplivi do Mac {#desinstaller-namplivi-du-mac}

1. Mova o Namplivi da pasta **Aplicativos** para o Lixo. A versão Audio Unit do plugin vai junto.
2. Para remover também a versão VST3, apague `~/Library/Audio/Plug-Ins/VST3/Namplivi.vst3`.
3. Para apagar também os ajustes, apague a pasta `~/Library/Application Support/Namplivi`. Ela contém ainda o backup da sua última cadeia, e os modelos e respostas ao impulso copiados das cadeias abertas.

Suas cadeias e seus modelos continuam em `~/Documents/Namplivi`. Seu acesso ao TONE3000 continua salvo no Mac: para apagá-lo, [saia do TONE3000](#vous-connecter-a-tone3000) antes de desinstalar.

## Resolver um problema {#resoudre-un-probleme}

### Você não ouve nada {#vous-n-entendez-rien}

Verifique nesta ordem:

1. **O som está ligado.** Pressione **Ctrl+I**. Se o estado indicar __silenciado ou parado__, feche a janela com __Esc__ e pressione **F5**. Essa tecla também traz o som de volta depois de um [silenciamento de emergência](#couper-le-son-en-urgence). Se o estado disser que o Namplivi aguarda a volta do driver ou do dispositivo de áudio, reconecte sua interface em vez de pressionar **F5**: o som volta sozinho. Se o som não iniciar, o [__Diário__](#relire-les-annonces-dans-le-journal) muitas vezes diz por quê.
2. **O som sai do seu equipamento.** Verifique o volume dos fones, das caixas de som e da interface.
3. **A saída é a certa.** Pressione **F4** e depois o botão __Som de teste__.
4. **O som da guitarra chega.** Verifique o volume da guitarra e o cabo e depois [verifique o nível de entrada](#regler-le-niveau-d-entree). Se nada for medido, mude __Canal de entrada__.
5. **A cadeia deixa o som passar.** Confira o __Volume geral__ e o volume de cada bloco. Um noise gate com o limiar alto demais também corta a guitarra.

No Mac, verifique se o Namplivi tem acesso ao microfone. Se você recusou, o Namplivi avisa e oferece __Abrir ajustes__.

### O plugin continua mudo {#le-plugin-reste-muet}

Se o Namplivi foi fechado durante um [silenciamento de emergência](#couper-le-son-en-urgence), o plugin pode continuar silenciado. Pressione __Editar no Namplivi__ na janela do plugin. Se o som não voltar, pressione **Ctrl+Shift+Espaço**.

### Você ouve sua guitarra duas vezes {#vous-entendez-votre-guitare-deux-fois}

Talvez sua interface também envie o som direto da guitarra para os fones. Procure na interface ou no software dela um ajuste de monitoramento direto, muitas vezes chamado Direct Monitor, e desative-o.

### O som estala {#le-son-craque}

O computador não tem tempo de calcular tudo. Experimente nesta ordem:

1. Aumente o [__Período solicitado em amostras__](#reduire-la-latence-le-retard-entre-vos-doigts-et-le-son).
2. Coloque a [__Sobreamostragem dos modelos NAM__](#reduire-les-sons-parasites-d-une-forte-distorsion) em __Não__.
3. Feche os outros aplicativos.
4. Pressione **Ctrl+I** para encontrar o bloco mais pesado. Desative-o para conferir se o som melhora e depois exclua-o ou [use um tamanho de modelo menor](#choisir-la-taille-d-un-modele).

### O Namplivi anuncia uma falha de áudio {#namplivi-annonce-un-defaut-audio}

O Namplivi encontrou um erro e cortou a saída. Pressione **F5** para trazer o som de volta. Se a falha voltar, desative seus blocos um por um para encontrar o que a provoca e depois [relate o problema](#signaler-un-probleme).

### O som está deformado {#le-son-est-deforme}

- **Na entrada.** [Verifique o nível de entrada](#regler-le-niveau-d-entree) e abaixe o ganho da interface se o Namplivi pedir.
- **Na saída.** [Corrija a saturação na saída](#corriger-une-saturation-en-sortie).
- **Em um amplificador.** Abaixe o __Ganho de entrada__ dele. Se o som for sobretudo áspero, como um zumbido, [adicione um gabinete](#ajouter-un-baffle).

### Você sente um atraso ao tocar {#vous-sentez-un-retard-en-jouant}

- [Reduza a latência](#reduire-la-latence-le-retard-entre-vos-doigts-et-le-son).
- Ouça pelas saídas da sua interface em vez de um fone sem fio.
- Se você usa um [pitch shifter](#pitch-shifter), desmarque __Alinhar o ataque para a reprodução__.

### Há ruído quando você não está tocando {#il-y-a-du-bruit-quand-vous-ne-jouez-pas}

Adicione um [noise gate](#noise-gate) no começo da cadeia. Abaixe também o ganho do amplificador, que aumenta o ruído.

### Sua interface de áudio não está na lista {#votre-interface-audio-n-est-pas-dans-la-liste}

1. Verifique se ela está conectada e ligada.
2. No Windows, instale o driver ASIO do fabricante.
3. Na configuração de áudio, pressione __Atualizar dispositivos__.

Se ela está na lista mas não inicia, feche os outros aplicativos que a usam.

### Um modelo não carrega {#un-modele-ne-se-charge-pas}

- **Ele informa outra taxa de amostragem.** O Namplivi só toca modelos feitos para 48.000 Hz. Procure outra versão do mesmo som.
- **O arquivo não pode ser lido.** Os detalhes do navegador dizem por quê. Baixe-o de novo.

### Uma cadeia não abre {#une-chaine-ne-s-ouvre-pas}

O Namplivi diz o motivo e mantém sua cadeia aberta.

- **Ela vem de uma versão mais recente.** [Atualize o Namplivi](#mettre-a-jour-namplivi).
- **O arquivo está danificado.** Experimente a cópia `.bak`, como explica [Salvar e compartilhar uma cadeia](#enregistrer-et-partager-une-chaine).
- **Um modelo não informa sua taxa de amostragem.** Aceite tocá-lo a 48.000 Hz. Se você não aceitar, a cadeia não abre.

### Sua cadeia é longa demais {#votre-chaine-est-trop-longue}

O Namplivi pode tocar no máximo 32 itens, contando os blocos, as seções e as vias. Exclua os blocos que você não usa.

Uma cadeia pode conter no máximo oito respostas ao impulso, incluindo as dos blocos desativados.

### O plugin não se conecta ao Namplivi {#le-plugin-ne-se-relie-pas-a-namplivi}

O aplicativo e o plugin precisam ter a mesma versão. Feche seu software de música, [atualize o Namplivi](#mettre-a-jour-namplivi) e reabra o software. Se isso não bastar, reinstale o Namplivi com o software de música fechado.

### O TONE3000 não responde {#tone3000-ne-repond-pas}

Verifique sua conexão com a Internet e a hora do seu computador. Se a sessão terminou, [entre de novo no TONE3000](#vous-connecter-a-tone3000). Se o TONE3000 estiver recebendo pedidos demais, espere um minuto.

### Um atalho não faz nada {#un-raccourci-ne-fait-rien}

- **O comando não age nesse lugar.** Ouça o motivo que o Namplivi dá e selecione o item certo.
- **Você está em um campo de pesquisa.** Em um navegador de arquivos e na janela TONE3000, as teclas do volume geral e da saída digitam seu caractere nesse campo. Vá para a lista e tente de novo.
- **Outro aplicativo usa o atalho do silenciamento de emergência.** O [__Diário__](#relire-les-annonces-dans-le-journal) avisa. Escolha então __Silenciamento de emergência__ no menu __Áudio__, ou feche o outro aplicativo.

## Teclas que dependem do seu teclado {#les-touches-qui-dependent-de-votre-clavier}

Quatro comandos usam teclas cujo caractere muda conforme o teclado. Em um teclado ABNT2, elas ficam à direita do **P** e do **Ç**.

Em um teclado ABNT2:

- __Abaixar o volume geral__: colchete quadrado de fechamento (`]`)
- __Aumentar o volume geral__: colchete quadrado de abertura (`[`)
- __Corrigir a saturação na saída__: acento agudo (`´`)
- __Verificar o nível de saída__: til (`~`)

Em um teclado francês de PC:

- __Abaixar o volume geral__: asterisco (`*`)
- __Aumentar o volume geral__: dólar (`$`)
- __Corrigir a saturação na saída__: acento circunflexo (`^`)
- __Verificar o nível de saída__: ù

Em um teclado Apple francês ou belga:

- __Abaixar o volume geral__: acento grave (`` ` ``)
- __Aumentar o volume geral__: dólar (`$`)
- __Corrigir a saturação na saída__: acento circunflexo (`^`)
- __Verificar o nível de saída__: ù

Em um teclado americano:

- __Abaixar o volume geral__: barra inversa (`\`)
- __Aumentar o volume geral__: colchete quadrado de fechamento (`]`)
- __Corrigir a saturação na saída__: colchete quadrado de abertura (`[`)
- __Verificar o nível de saída__: apóstrofo (`'`)

Em outro teclado, são as teclas que ficam no mesmo lugar. O Namplivi diz o nome que elas têm no seu: pressione **F1** em __Volume geral__.

## Atalhos no Windows {#raccourcis-sous-windows}

Estas tabelas seguem a ordem dos menus. Elas contêm só os comandos que têm atalho. As teclas do volume geral e da saída mudam conforme o teclado: consulte [Teclas que dependem do seu teclado](#les-touches-qui-dependent-de-votre-clavier).

<!-- shortcuts-windows -->

## Atalhos no Mac {#raccourcis-sur-mac}

Quando um comando tem vários atalhos, uma barra os separa. Aqui também, [as teclas do volume geral e da saída](#les-touches-qui-dependent-de-votre-clavier) mudam conforme o teclado.

<!-- shortcuts-mac -->

## Glossário {#lexique}

- **ASIO.** Uma tecnologia que liga uma interface de áudio ao Windows com pouco atraso.
- **Gabinete.** A caixa de alto-falantes de um amplificador. Consulte [Adicionar um gabinete](#ajouter-un-baffle).
- **Bloco.** Um amplificador ou um efeito da sua cadeia. Consulte [Montar sua cadeia](#construire-votre-chaine).
- **Cent.** Um centésimo de semitom. Consulte [Afinar uma corda](#accorder-une-corde).
- **Cadeia.** A sequência dos seus blocos, na ordem em que o som os atravessa.
- **Bypass.** Desativar um bloco: o som o atravessa sem mudar. Consulte [Desativar um bloco](#desactiver-un-bloc).
- **Decibel (dB).** A unidade do nível de um som. Consulte [Entender as unidades](#lire-les-unites).
- **Ganho.** O quanto um sinal é aumentado ou abaixado. Na entrada de um amplificador, mais ganho dá mais distorção.
- **Interface de áudio.** O aparelho que liga a guitarra ao computador.
- **Latência.** O atraso entre a corda e o som. Consulte [Reduzir a latência](#reduire-la-latence-le-retard-entre-vos-doigts-et-le-son).
- **Software de música.** Um software para gravar e mixar, como o REAPER.
- **Modelo NAM.** Um arquivo que reproduz um amplificador ou um pedal. Consulte [Tocar com um amplificador em um bloco NAM](#jouer-un-ampli-avec-un-bloc-nam).
- **Aba local.** A aba da cadeia que você toca no Namplivi, sem software de música.
- **Plugin.** A versão do Namplivi que se adiciona a uma faixa. Consulte [Usar o plugin em um software de música](#utiliser-le-plugin-dans-un-logiciel-de-musique).
- **Predefinição.** Ajustes de um bloco, prontos para tocar.
- **Resposta ao impulso.** A assinatura sonora de um gabinete, de uma sala ou de um aparelho.
- **Saturação.** A deformação de um som alto demais. Em um amplificador, essa distorção é desejada. Na entrada ou na saída do computador, a saturação deve ser evitada.
- **Seção paralela.** Um grupo de vias que tocam ao mesmo tempo. Consulte [Tocar vários sons em paralelo](#jouer-plusieurs-sons-en-parallele).
- **Sobreamostragem.** Um cálculo mais fino dos modelos. Consulte [Reduzir os sons indesejados de uma distorção forte](#reduire-les-sons-parasites-d-une-forte-distorsion).
- **Via.** Um dos ramos de uma seção paralela.
