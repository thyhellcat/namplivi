# Manuale di Namplivi

Namplivi è una pedaliera per chitarra sul tuo computer. Collega la chitarra, scegli un amplificatore, aggiungi i tuoi effetti e suona. Si fa tutto dalla tastiera, con il tuo screen reader.

Sei alle prime armi? Comincia da [Per iniziare](#bien-demarrer), poi leggi [Costruire la tua catena](#construire-votre-chaine). Lascia gli altri capitoli per quando ti serviranno.

Hai un Mac? Leggi prima [Usare Namplivi su Mac](#utiliser-namplivi-sur-mac). I tasti indicati in questo manuale sono quelli di Windows.

Qualcosa non va? Vai a [Risolvere un problema](#resoudre-un-probleme).

## Per iniziare {#bien-demarrer}

### Controllare l’attrezzatura {#verifier-votre-materiel}

Su Windows ti servono:

- **Un computer con Windows 11 a 64 bit.** Il processore deve supportare le istruzioni AVX2. È così per quasi tutti i processori Intel usciti dal 2013 e AMD dal 2015, tranne alcuni Celeron e Pentium. Windows 10 non è stato provato.
- **Un’interfaccia audio.** È l’apparecchio a cui colleghi la chitarra. Usa preferibilmente il suo ingresso strumento.
- **Un driver ASIO.** È il software che collega l’interfaccia al computer con poco ritardo. Di solito lo fornisce il produttore dell’interfaccia.
- **Uno screen reader.**

Se non hai un’interfaccia audio, o se la tua non ha un driver ASIO, puoi tentare con FlexASIO o ASIO4ALL. Questi due driver non sono stati provati con Namplivi.

Per un Mac, vedi [Controllare il tuo Mac](#verifier-votre-mac).

### Installare Namplivi su Windows {#installer-namplivi-sous-windows}

1. Scarica `namplivi_setup.exe` dalla [pagina delle versioni di Namplivi](https://github.com/thyhellcat/namplivi/releases/latest).
2. Apri il file. Se Windows lo blocca, scegli **Ulteriori informazioni**, poi **Esegui comunque**.
3. Segui i passaggi. Puoi aggiungere un collegamento sul desktop.

L’installazione comprende l’applicazione e il [plugin per il tuo software musicale](#utiliser-le-plugin-dans-un-logiciel-de-musique). Se al computer manca un componente di Microsoft, lo scarica.

Per un Mac, vedi [Installare Namplivi su Mac](#installer-namplivi-sur-mac).

### Suonare per la prima volta {#jouer-votre-premier-son}

1. Prima di tutto, ricorda questa scorciatoia: **Ctrl+Maiusc+Spazio** silenzia subito l’audio, in caso di effetto Larsen o di volume troppo alto.
2. Collega all’interfaccia audio la chitarra e le cuffie, o gli altoparlanti. Abbassane il volume.
3. Apri Namplivi. Si apre la finestra __Configurazione audio__, già compilata.
4. Controlla __Driver ASIO__, cioè la tua interfaccia, __Canale di ingresso__, la presa della chitarra, e __Dispositivo di uscita__, il punto in cui esce il suono.
5. Premi il pulsante __Applica__. L’audio si avvia.
6. Un messaggio di benvenuto riassume i comandi utili. Premi __Esc__ per chiuderlo.
7. Suona, poi alza piano piano il volume delle cuffie o degli altoparlanti.

È già aperta una catena di esempio, Queen of Clean. Contiene un amplificatore dal suono pulito e un riverbero.

**F5** arresta l’audio e lo riavvia. Nel menu __Audio__, questo comando si chiama __Avvia o arresta l’audio__. Se hai chiuso la configurazione audio senza applicarla, **F5** la riapre.

Se non senti nulla, vedi [Non senti nulla](#vous-n-entendez-rien).

### Silenziare l’audio in caso di emergenza {#couper-le-son-en-urgence}

Un effetto Larsen, o un amplificatore molto più forte del precedente, può fare molto male alle orecchie.

Premi **Ctrl+Maiusc+Spazio**: l’audio tace subito, anche quando è in primo piano un’altra applicazione. Tacciono anche i plugin di Namplivi collegati all’applicazione.

Per riattivare l’audio, aspetta due secondi, poi premi di nuovo **Ctrl+Maiusc+Spazio**. Se premi più volte di seguito, l’audio resta silenziato. Anche **F5** lo riattiva.

Se chiudi Namplivi durante un silenziamento, all’apertura successiva l’audio è ancora silenziato. Namplivi te lo dice.

### Andare oltre {#aller-plus-loin}

- [Regolare il livello di ingresso](#regler-le-niveau-d-entree), perché l’amplificatore risponda bene al tuo tocco.
- [Caricare un modello NAM](#charger-un-modele-nam), per cambiare amplificatore.
- [Aprire una catena](#ouvrir-une-chaine), per ascoltare gli altri esempi.

## Conoscere la finestra {#decouvrir-la-fenetre}

Passerai quasi tutto il tempo nella *catena*: l’elenco dei tuoi amplificatori e dei tuoi effetti. Il resto della finestra serve a regolarli.

### Passare da una zona all’altra {#passer-d-une-zone-a-l-autre}

__Tab__ e **Maiusc+Tab** passano da una zona all’altra:

- **La catena.** I tuoi amplificatori e i tuoi effetti, nell’ordine in cui il suono li attraversa.
- **Le impostazioni.** Quelle dell’elemento selezionato nella catena. Per un blocco, il pulsante [__Ripristina le impostazioni__](#retablir-les-reglages) è l’ultimo.
- **Il pulsante Guida alla tastiera.** Apre [la guida](#obtenir-de-l-aide).
- **Le schede.** La prima, la scheda locale, contiene la catena che suoni in Namplivi. Le altre compaiono quando usi [il plugin](#utiliser-le-plugin-dans-un-logiciel-de-musique).
- **Le impostazioni globali.** Si trovano subito prima della catena. Dalla catena, le raggiungi con **Maiusc+Tab**.

Dalla catena, __Invio__ porta alle impostazioni del blocco selezionato. __Esc__ riporta alla catena.

### Scorrere le impostazioni globali {#parcourir-les-reglages-globaux}

Le impostazioni globali valgono per tutta la catena. Con __Tab__ trovi, nell’ordine:

- __Controlla il livello di ingresso.__ Dice se la chitarra arriva troppo forte o troppo debole. Vedi [Regolare il livello di ingresso](#regler-le-niveau-d-entree).
- __Accordatore.__ Apre [l’accordatore](#vous-accorder).
- __Stato dell’audio e del modello.__ Apre [le informazioni sull’audio](#lire-l-etat-audio).
- __Misuratore numerico NAM.__ Misura [i livelli di un blocco NAM](#mesurer-les-niveaux-d-un-bloc-nam).
- __Modalità di ingresso.__ C’è solo nella scheda di una traccia. Vedi [Scegliere la modalità di ingresso](#choisir-le-mode-d-entree).
- __Volume generale.__ Regola [il volume di tutta la catena](#regler-le-volume-general).

### Trovare un comando {#trouver-une-commande}

- **Nella barra dei menu.** Premi __Alt__. Ci sono tutti i comandi, tranne quelli per disattivare un blocco, cambiare scheda, chiudere una scheda e spostare il volume generale.
- **Nel menu contestuale.** Su un elemento della catena, premi il tasto **Applicazione** o **Maiusc+F10**. Ci trovi i menu __Blocco__, __Modifica__ e __Catena__.
- **Nella palette di ricerca.** Digita una parola per trovare un comando senza sapere in quale menu si trova.

Se un comando non è disponibile, non può agire nel punto in cui ti trovi. Di solito la sua scorciatoia ti dice perché.

### Cercare con la palette {#chercher-avec-la-palette}

1. Premi **Ctrl+Maiusc+P**, oppure scegli __Palette di ricerca…__ nel menu __Guida__.
2. Digita una o più parole. Maiuscole e accenti non contano.
3. Premi __Freccia giù__ per andare ai risultati.
4. Premi __Invio__ per eseguire il comando, o **F1** per sentire che cosa fa.

La palette trova anche un blocco o un’impostazione. Comincia con uno di questi caratteri:

- `@` cerca un blocco della catena e lo seleziona.
- `#` cerca un’impostazione del blocco selezionato e ti ci porta.
- `?` mostra la guida di un comando senza eseguirlo.

### Ottenere aiuto {#obtenir-de-l-aide}

- **Sull’elemento in cui ti trovi.** Premi **F1**, il comando __Guida alla tastiera__. Per un’impostazione, senti i suoi limiti, la sua unità e i suoi tasti. Per un blocco, senti il suo tipo e le sue scorciatoie.
- **Su tutti i comandi.** Premi **F1** due volte di seguito, rapidamente. Una finestra mostra la stessa guida, poi l’elenco di tutti i comandi con la loro scorciatoia. __Esc__ la chiude.
- **In questo manuale.** Premi **Ctrl+F1**, il comando __Manuale__. Si apre nel tuo browser.
- **Per rivedere le basi.** Scegli __Messaggio di benvenuto__ nel menu __Guida__.

**F1** e **Ctrl+F1** funzionano anche nella maggior parte delle finestre di dialogo.

### Scegliere che cosa annuncia Namplivi {#choisir-ce-que-namplivi-annonce}

Nel menu __Opzioni__, apri __Livello degli annunci__ e scegli un livello:

- __Minimo.__ Senti l’essenziale: le operazioni non riuscite, i problemi audio, il silenziamento di emergenza e il motivo per cui un comando non agisce. È il livello iniziale.
- __Normale.__ Senti anche ciò che riesce: un modello caricato, una catena aperta o salvata, un annullamento, l’avvio dell’audio.

Namplivi ti avvisa anche quando il suono *satura*, cioè quando è troppo forte e si deforma in ingresso o in uscita. Per non sentire più questo avviso, togli la spunta da __Annuncia le saturazioni__ nel menu __Opzioni__. Per rimediare, vedi [Correggere una saturazione in uscita](#corriger-une-saturation-en-sortie).

### Rileggere gli annunci nel registro {#relire-les-annonces-dans-le-journal}

Se ti è sfuggito un annuncio, apri il registro. Conserva gli ultimi 500 eventi dall’apertura di Namplivi, anche quelli che non sono stati annunciati.

1. Premi **Ctrl+J**, oppure scegli __Registro__ nel menu __Guida__. Ti trovi sull’evento più recente.
2. Scorri l’elenco con le frecce.
3. Premi __Invio__ per leggere il testo completo di un evento, e per copiarlo.
4. Premi __Esc__ per tornare dov’eri.

## Costruire la tua catena {#construire-votre-chaine}

Il tuo suono si costruisce come una pedaliera. Ogni *blocco* è un amplificatore o un effetto. La *catena* è la sequenza dei tuoi blocchi. La chitarra entra nel primo, li attraversa uno dopo l’altro ed esce dall’ultimo.

L’ordine cambia il suono. Un delay dopo un amplificatore saturo ripete un suono saturo. Un delay prima di quell’amplificatore manda i suoi echi nella saturazione.

Nella catena, __Freccia su__ e __Freccia giù__ passano da un blocco all’altro. Il blocco in cui ti trovi è il blocco selezionato. I comandi di questo capitolo agiscono su quello.

### Scegliere un tipo di blocco {#choisir-un-type-de-bloc}

Namplivi offre dodici tipi di blocchi.

Per il suono dell’amplificatore e il timbro:

- __[NAM](#jouer-un-ampli-avec-un-bloc-nam).__ Riproduce un amplificatore o un pedale reale a partire da un file.
- __[Convoluzione](#convolution).__ Aggiunge il suono di una cassa o di una stanza a partire da un file.
- __[Equalizzatore](#egaliseur).__ Alza o abbassa i bassi, i medi e gli alti.

Per il livello e la dinamica:

- __[Boost](#boost).__ Alza il livello, per esempio per spingere un amplificatore.
- __[Compressore](#compresseur).__ Avvicina le note forti a quelle deboli e le fa durare di più.
- __[Noise gate](#noise-gate).__ Elimina il rumore quando non suoni.

Per lo spazio:

- __[Delay](#delay).__ Ripete quello che suoni, come un eco.
- __[Riverbero](#reverberation).__ Colloca la chitarra in una stanza o in una sala.
- __[Allargatore stereo](#elargisseur-stereo).__ Allarga il suono tra sinistra e destra.

Per il movimento e l’altezza:

- __[Modulazione](#modulation).__ Aggiunge un chorus, un flanger, un phaser, un vibrato o un tremolo.
- __[Pitch shifter](#pitch-shifter).__ Traspone il suono verso il grave o verso l’acuto.
- __[Armonizzatore](#harmoniseur).__ Aggiunge una seconda voce nella tonalità del brano.

### Aggiungere un blocco {#ajouter-un-bloc}

1. Nella catena, seleziona il blocco che deve precedere quello nuovo.
2. Premi **Ctrl+B**, oppure scegli __Aggiungi un blocco…__ nel menu __Catena__.
3. In __Tipo__, scegli un tipo di blocco.
4. In __Preset__, scegli un suono di partenza. Lascia __Personalizzato__ per partire dalle impostazioni predefinite.
5. Dai un nome al blocco o lascia il nome proposto.
6. Premi __OK__.

Il nuovo blocco è selezionato. Per metterlo in testa alla catena, premi **Alt+Freccia su** finché non è il primo.

Due tipi richiedono un file:

- __NAM.__ Si apre subito la finestra Esplora modelli. Scegli lì [un modello NAM](#charger-un-modele-nam), per esempio un amplificatore.
- __Convoluzione.__ Si apre una finestra simile, per scegliere il file della cassa o della stanza.

Quando l’audio è attivo, senti ogni file nel punto della catena in cui si troverà il blocco. Premi __Carica__: il blocco viene aggiunto con il suo file. Ne prende il nome, a meno che tu non abbia cambiato quello proposto. __Esc__ chiude la finestra senza aggiungere nessun blocco.

Per riprendere un blocco che hai già salvato, vedi [Aggiungere un blocco da un preset](#ajouter-un-bloc-depuis-un-prereglage).

### Andare alle impostazioni di un blocco {#aller-aux-reglages-d-un-bloc}

1. Seleziona il blocco e premi __Invio__.
2. Cambia le impostazioni. Senti il risultato appena cambia un valore.
3. Premi __Esc__ per tornare al blocco.

Tutti i modi per cambiare un valore sono in [Regolare un blocco](#regler-un-bloc).

### Disattivare un blocco {#desactiver-un-bloc}

Per confrontare il tuo suono con e senza un effetto, seleziona il blocco e premi la **barra spaziatrice**. La sua casella perde la spunta e il suono lo attraversa senza cambiare. Premi di nuovo per riattivarlo: ha conservato le sue impostazioni.

Nella palette e nelle tabelle delle scorciatoie, questo comando si chiama __Bypass / attiva__.

### Spostare un blocco {#deplacer-un-bloc}

**Alt+Freccia su** mette il blocco prima del precedente, **Alt+Freccia giù** dopo il successivo. Nel menu __Blocco__, questi comandi si chiamano __Sposta su__ e __Sposta giù__.

### Rinominare un blocco {#renommer-un-bloc}

1. Seleziona il blocco e premi **F2**, il comando __Rinomina…__.
2. Digita un nome da 1 a 120 caratteri, poi premi __OK__.

Due blocchi della catena non possono avere lo stesso nome, a meno che non siano in [percorsi](#jouer-plusieurs-sons-en-parallele) diversi. Quando aggiungi o incolli un blocco e il suo nome è già in uso, Namplivi gli aggiunge un numero.

### Copiare un blocco {#copier-un-bloc}

1. Seleziona il blocco. Premi **Ctrl+C** per copiarlo o **Ctrl+X** per tagliarlo.
2. Seleziona il blocco che deve precederlo.
3. Premi **Ctrl+V** per incollarlo.

La copia conserva le impostazioni e il modello del blocco. Puoi anche incollarla in un’altra scheda.

Incolla il blocco prima di aprire un’altra catena, perché in quel momento Namplivi dimentica quello che hai copiato. Per riprendere un blocco in un’altra catena, [salvalo come preset](#enregistrer-un-bloc-comme-prereglage).

### Eliminare un blocco {#supprimer-un-bloc}

Premi __Canc__, il comando __Elimina__. **Ctrl+Z** ti restituisce il blocco.

### Annullare una modifica {#annuler-une-modification}

**Ctrl+Z** annulla e **Ctrl+Y** rifà. Premi più volte **Ctrl+Z** per tornare più indietro.

Puoi annullare sia le modifiche della catena sia quelle delle impostazioni. Quando tieni premuto un tasto per far scorrere un valore, tutto il movimento si annulla in una volta. Ogni scheda ha i suoi passaggi.

## Regolare un blocco {#regler-un-bloc}

Tutti i blocchi si regolano allo stesso modo. In quasi tutti gli effetti, la prima impostazione è l’elenco __Preset__, con suoni già pronti.

### Cambiare un valore {#changer-une-valeur}

Per un numero:

- __Freccia su__ e __Freccia giù__ lo cambiano di un passo piccolo.
- __PagSu__ e __PagGiù__ lo cambiano di un passo grande.
- Puoi anche digitare un valore, poi premere __Invio__ o __Tab__. L’unità è facoltativa. __Esc__ scarta quello che hai digitato.

Per un elenco, premi __Freccia su__ o __Freccia giù__. **Alt+Freccia giù** lo apre.

Per una casella, premi la **barra spaziatrice**.

Per conoscere i limiti di un’impostazione, premi **F1**. Namplivi li dice, insieme ai passi e all’unità.

### Leggere le unità {#lire-les-unites}

- **Decibel (dB).** Misurano un livello. A 0 dB non cambia nulla. Un valore positivo alza il suono, un valore negativo lo abbassa.
- **Decibel a fondo scala (dBFS).** Misurano un livello rispetto al massimo possibile, che vale 0. Più il valore è negativo, più il suono è debole. Li trovi nelle soglie del compressore e del noise gate.
- **Millisecondi (ms).** Misurano una durata. 1000 ms fanno un secondo.
- **Hertz (Hz).** Misurano una frequenza, cioè l’altezza di un suono, dal grave all’acuto. In una modulazione misurano una velocità: 1 Hz fa un’andata e ritorno al secondo.
- **Battiti al minuto.** Misurano l’andamento, nel delay.
- **Percentuale (%).** Misura una parte, come quella di un effetto nel suono.

### Dosare un effetto con Mix {#doser-un-effet-avec-melange}

Molti blocchi hanno un’impostazione __Mix__. Allo 0% senti solo il suono originale. Al 100% senti solo l’effetto.

Nella maggior parte dei blocchi, al 50% i due suoni sono entrambi a pieno livello. Al di sotto si abbassa l’effetto. Al di sopra si abbassa il suono originale. La [modulazione](#modulation) fa eccezione: uno si abbassa man mano che l’altro si alza.

### Capire un’impostazione non disponibile {#comprendre-un-reglage-grise}

Se un’impostazione non è disponibile, è perché non serve nella modalità scelta. __Tab__ la salta. Il suo valore resta in memoria per quando cambierai modalità. Per esempio, il tempo di un delay non è disponibile quando i suoi echi seguono l’andamento.

### Ripristina le impostazioni {#retablir-les-reglages}

Per ripartire da impostazioni conosciute, seleziona il blocco e scegli __Ripristina le impostazioni__ nel menu __Blocco__. Il pulsante con lo stesso nome si trova subito dopo l’ultima impostazione del blocco.

Il risultato dipende dall’elenco __Preset__:

- **L’elenco è su Personalizzato, o il blocco non ha questo elenco.** Le impostazioni tornano al loro valore iniziale. In un equalizzatore, per esempio, ogni zona torna a 0 dB. Anche __Tipo__ torna a quello iniziale: una modulazione ridiventa un chorus.
- **L’elenco è su un preset.** Il blocco mantiene i valori di quel preset. Le impostazioni che il preset non riguarda tornano al loro valore iniziale.

L’elenco passa a __Personalizzato__ appena cambi un valore del preset. Per ritrovare quel preset, sceglilo di nuovo nell’elenco. Per ritrovare un preset che hai salvato tu, [caricalo di nuovo](#charger-un-prereglage-dans-un-bloc).

Il blocco conserva il suo nome, il suo modello o la sua risposta all’impulso, e resta attivo o disattivato com’era. Un blocco NAM che ha un modello conserva anche la sua __Modalità di uscita NAM__. **Ctrl+Z** ti restituisce le tue impostazioni.

Per un armonizzatore, Namplivi può prima farti una domanda: vedi [Ripristinare le impostazioni dell’armonizzatore](#retablir-les-reglages-de-l-harmoniseur).

### Usare le impostazioni compatte {#utiliser-les-reglages-compacts}

Le impostazioni compatte sostituiscono tutti i campi di un blocco con un solo controllo. Passi da un’impostazione all’altra con le frecce, senza __Tab__.

Per cambiare presentazione, premi **Ctrl+E**, oppure spunta __Impostazioni compatte__ nel menu __Opzioni__. Questa scelta vale per tutta l’applicazione.

1. Seleziona un blocco e premi __Tab__ per andare al controllo.
2. Scegli un’impostazione con __Freccia sinistra__ e __Freccia destra__. Quelle che non servono nella modalità scelta non compaiono.
3. Cambia il suo valore:
   - __Freccia su__ e __Freccia giù__ lo cambiano di un passo piccolo. In un elenco, cambiano la scelta. Per una casella, __Freccia su__ mette la spunta e __Freccia giù__ la toglie.
   - __PagSu__ e __PagGiù__ lo cambiano di un passo grande.
   - __Home__ e __Fine__ lo portano ai suoi limiti.
   - Per digitare un numero, comincia semplicemente a scriverlo, o premi __Invio__.
4. Premi __Esc__ per tornare al blocco.

Da questo controllo, __Tab__ porta al pulsante [__Ripristina le impostazioni__](#retablir-les-reglages).

## Suonare un amplificatore con un blocco NAM {#jouer-un-ampli-avec-un-bloc-nam}

NAM è l’abbreviazione di Neural Amp Modeler. Un *modello NAM* è un file `.nam` che riproduce il suono di un amplificatore o di un pedale reale. Qualcuno ha registrato l’apparecchio con le manopole in una certa posizione, e il modello riproduce quella posizione.

Alcuni modelli contengono solo l’amplificatore. Altri contengono anche la sua *cassa*, cioè il mobile con l’altoparlante. Un amplificatore saturo senza cassa ha un suono duro e ronzante: [aggiungigli una cassa](#ajouter-un-baffle).

### Provare i modelli forniti {#essayer-les-modeles-fournis}

Namplivi comprende sette modelli:

- Fender Deluxe Reverb
- Marshall JCM800 Clean
- Peavey 5150
- RiffSmith Clean
- RiffSmith Distorted
- RiffSmith Bass Clean
- RiffSmith Bass Distorted

Per passare dall’uno all’altro, vai alle impostazioni di un blocco che ne suona uno e cambia __Modello__. Ogni scelta carica subito il modello. Allo stesso modo puoi confrontare i modelli di qualsiasi cartella.

Si trovano in `Documents\Namplivi\Models\examples`. A ogni avvio, Namplivi rimette a posto quelli che hai modificato o eliminato.

### Caricare un modello NAM {#charger-un-modele-nam}

Quando [aggiungi un blocco NAM](#ajouter-un-bloc), la finestra Esplora modelli si apre da sola. Per cambiare il modello di un blocco che è già nella catena:

1. Seleziona il blocco NAM.
2. Premi **Ctrl+M**, oppure scegli __Scegli il modello NAM del blocco…__ nel menu __Blocco__. La finestra Esplora modelli si apre sull’elenco.
3. Scorri i modelli con le frecce. Senti ognuno al posto di quello del blocco.
4. Premi __Invio__ o il pulsante __Carica__. __Esc__ chiude senza cambiare nulla.

Per trovare altri modelli, [scaricali da TONE3000](#telecharger-des-sons-sur-tone3000).

### Trovare un modello nelle tue cartelle {#trouver-un-modele-dans-vos-dossiers}

La finestra Esplora modelli mostra i modelli di una cartella e delle sue sottocartelle. Riapre l’ultima cartella usata.

- **Cercare per parola.** Premi **Ctrl+F**, poi digita parole del nome, della cartella o dei dettagli del modello. __Freccia giù__ riporta all’elenco.
- **Cambiare cartella.** Premi **Ctrl+L**, digita il percorso della cartella, poi premi __Invio__. Puoi anche premere __Scegli una cartella…__, oppure scorrere __Albero delle cartelle__, subito prima dell’elenco, e premere __Invio__ sulla cartella giusta. Uscire dall’albero con __Tab__ fa lo stesso, tranne che per un disco intero.
- **Rileggere la cartella.** Se ci hai appena aggiunto dei file, premi **Ctrl+R** o il pulsante __Aggiorna__.
- **Aprire un solo file.** Premi __Apri un file…__.

__Dettagli del modello__ mostra ciò che ha indicato il suo autore: il nome, il tipo di attrezzatura, i livelli. __Sconosciuto__ significa che il file non lo dice.

### Ascoltare un modello prima di caricarlo {#ecouter-un-modele-avant-de-le-charger}

- __Preascolto.__ Riproduce il modello selezionato appena ti fermi su di esso. All’inizio la casella è spuntata.
- __Ascolta da solo.__ Durante il preascolto, riproduce il blocco senza il resto della catena. Senti l’amplificatore senza i tuoi effetti.

Namplivi ricorda queste due scelte. Nella tua catena non cambia nulla finché non carichi il modello.

### Scegliere la dimensione di un modello {#choisir-la-taille-d-un-modele}

Alcuni file contengono un modello in più dimensioni. In quel caso compare l’elenco __Dimensione del modello da caricare__. All’inizio è scelta la più completa. Una dimensione ridotta affatica meno il computer e suona un po’ meno bene. Sceglila se [l’audio gracchia](#le-son-craque).

### Caricare un modello che non dice la sua frequenza {#charger-un-modele-qui-ne-dit-pas-sa-frequence}

Un modello è fatto per una frequenza di campionamento, cioè un numero di misure del suono al secondo. Namplivi funziona a 48000 Hz.

- **Il modello indica un’altra frequenza.** Namplivi lo rifiuta: il timbro non sarebbe quello giusto.
- **Il modello non indica nulla.** Namplivi chiede il tuo consenso e lo ricorda per quel file. Il più delle volte puoi accettare. Se il suono ti sembra troppo scuro o troppo stridente, prova un altro modello.

Se stavi aggiungendo un blocco NAM, un modello rifiutato non aggiunge nessun blocco.

### Regolare un blocco NAM {#regler-un-bloc-nam}

- __Guadagno di ingresso.__ Spinge la chitarra nell’amplificatore, da -60 a 24 dB. Più lo alzi, più l’amplificatore satura.
- __Volume di uscita.__ Regola il livello del blocco, da -40 a 40 dB, senza cambiarne la saturazione.
- __Bassi__, __Medi__ e __Alti.__ Cambiano il timbro, da 0 a 10. A 5 lasciano il suono così com’è.
- __Modello.__ Carica un altro modello della stessa cartella. Questa impostazione compare quando il blocco ha un modello.
- __Modalità di uscita NAM.__ Vedi [Scegliere tra Grezzo e Normalizzato](#choisir-entre-brut-et-normalise).
- __Mix ingresso / modello.__ Aggiunge il suono che entra nel blocco a quello del modello. Al 100%, il valore iniziale, senti solo il modello. Abbassalo per conservare una parte del suono diretto, come si fa spesso con un basso.

### Scegliere tra Grezzo e Normalizzato {#choisir-entre-brut-et-normalise}

Non tutti i modelli sono stati registrati allo stesso livello. __Modalità di uscita NAM__ ti lascia la scelta:

- __Normalizzato.__ Porta tutti i modelli più o meno allo stesso volume. Puoi confrontare gli amplificatori senza che il più forte sembri il migliore.
- __Grezzo.__ Riproduce il modello al livello della registrazione.

Quando carichi un modello, Namplivi sceglie __Grezzo__ per un pedale e __Normalizzato__ per il resto. Se cambi questa impostazione, il blocco mantiene la tua scelta per i modelli successivi.

__Normalizzato__ non è disponibile finché il blocco non ha un modello, o quando Namplivi non riesce a misurare il volume del modello.

### Mettere un pedale davanti a un amplificatore {#placer-une-pedale-devant-un-ampli}

1. [Aggiungi un blocco](#ajouter-un-bloc) NAM prima di quello dell’amplificatore. Si apre la finestra Esplora modelli.
2. Carica un modello di pedale.
3. Controlla che __Modalità di uscita NAM__ sia su __Grezzo__. Non tutti i file dicono che contengono un pedale.

Con __Grezzo__, il pedale spinge l’amplificatore così come l’ha regolato il suo autore. Per livelli ancora più fedeli, vedi [Indicare il livello massimo della tua interfaccia](#indiquer-le-niveau-maximal-de-votre-interface).

### Aggiungere una cassa {#ajouter-un-baffle}

Una *risposta all’impulso* è un file WAV che contiene l’impronta sonora di una cassa, di una stanza o di un apparecchio. Spesso la si chiama IR. Un blocco NAM può usarne una subito dopo il suo modello.

1. Seleziona il blocco NAM.
2. Premi **Ctrl+R**, oppure scegli __Scegli una risposta all’impulso…__ nel menu __Blocco__.
3. Scorri l’elenco. Questa finestra si usa come [la finestra Esplora modelli](#trouver-un-modele-dans-vos-dossiers). Qui __Ascolta da solo__ riproduce la risposta con il modello del blocco.
4. Premi __Carica__.

Se non hai una cassa, [scaricane una da TONE3000](#telecharger-des-sons-sur-tone3000), con il tipo __Risposte all’impulso__.

Premi di nuovo **Ctrl+R** per cambiare cassa. **Ctrl+Maiusc+I**, il comando __Rimuovi la risposta all’impulso__, ti restituisce l’amplificatore da solo.

Non aggiungere una cassa a un modello che ne contiene già una. Spesso lo indica il tipo di attrezzatura, nei dettagli del modello.

Per regolare la cassa a parte, o per usarne una con più amplificatori, aggiungi invece un blocco [__Convoluzione__](#convolution).

### Usare le tue risposte all’impulso {#utiliser-vos-propres-reponses-impulsionnelles}

Namplivi accetta file WAV mono o stereo, da 8 a 192 kHz, a 16, 24 o 32 bit. Un file non deve superare 32 MB né 20 secondi, senza contare il silenzio finale.

Mettili in `Documents\Namplivi\Impulse responses` per ritrovarli facilmente.

## Aggiungere effetti {#ajouter-des-effets}

Per ogni effetto, parti da un preset vicino alla tua idea, poi ritoccalo. L’elenco __Preset__ mostra __Personalizzato__ appena cambi un valore del preset.

Puoi mettere gli effetti nell’ordine che vuoi. Ecco un punto di partenza comune:

1. Noise gate, compressore, pitch shifter
2. Boost o pedale
3. Amplificatore e cassa
4. Equalizzatore, modulazione, delay, riverbero

### Boost {#boost}

Il boost alza il livello, per esempio per un assolo. Messo prima di un amplificatore, lo fa saturare di più. Messo dopo, alza soprattutto il volume.

Per aggiungerne uno, premi **Ctrl+Maiusc+O** o scegli __Aggiungi un boost…__ nel menu __Catena__.

#### Preset del boost {#prereglages-du-boost}

- __Boost pulito.__ Alza tutto il suono di 5 dB.
- __Boost di alti.__ Abbassa i bassi e alza gli alti di 9 dB.
- __Boost di medi.__ Alza i medi di 7 dB e abbassa un po’ i bassi e gli alti.

#### Impostazioni del boost {#reglages-du-boost}

- __Tipo.__ Cambia il carattere del boost. __Pulito__ alza solo il livello. __Alti__ taglia i bassi. __Medi__ rinforza i medi. Questi ultimi due saturano dolcemente.
- __Guadagno di ingresso.__ Alza o abbassa il suono, da -60 a 24 dB. Un nuovo boost parte da 6 dB.

#### Sostituire un boost con il modello di un pedale {#remplacer-un-boost-par-le-modele-d-une-pedale}

Per suonare con un pedale reale al posto del boost, selezionalo, premi **Ctrl+M** e carica un modello. Il boost diventa un [blocco NAM](#regler-un-bloc-nam) e conserva il suo guadagno. **Ctrl+Z** ti restituisce il boost.

### Compressore {#compresseur}

Il compressore abbassa le note forti per avvicinarle a quelle deboli. Il tuo modo di suonare diventa più uniforme e le note durano di più. Spesso lo si mette all’inizio della catena, prima dell’amplificatore.

Per aggiungerne uno, premi **Ctrl+Maiusc+C** o scegli __Aggiungi un compressore…__ nel menu __Catena__.

#### Preset del compressore {#prereglages-du-compresseur}

Per uniformare le note:

- __Leggero.__ Addolcisce un suono pulito senza farsi notare.
- __Ritmica uniforme.__ Livella un accompagnamento e lascia passare l’attacco del plettro.
- __Basso stabile.__ Tiene una linea di basso a un livello costante.

Per trasformare le note:

- __Sustain.__ Fa durare le note.
- __Sustain lungo.__ Le fa durare ancora di più, nello spirito di un pedale.
- __Squash.__ Schiaccia decisamente l’attacco, come nel funk o nel country.
- __Limiter.__ Trattiene solo i picchi più forti.

Un preset sceglie anche il tipo: __Pedale__ per __Ritmica uniforme__ e __Sustain lungo__, __Studio__ per gli altri.

#### Scegliere il tipo di compressore {#choisir-le-type-de-compresseur}

- __Pedale.__ Quattro impostazioni semplici. È il tipo iniziale.
- __Studio.__ Tutte le impostazioni di un compressore da studio.

Le impostazioni mostrate cambiano con __Tipo__. Ogni tipo conserva i suoi valori quando passi all’altro.

#### Impostazioni del tipo Pedale {#reglages-du-type-pedale}

- __Sustain.__ Regola quanto viene compresso il suono, da 0 a 10. Più lo alzi, più le note durano.
- __Attacco.__ __Veloce__ trattiene l’inizio delle note. __Lento__ lascia passare il colpo di plettro.
- __Mix.__ Miscela il suono originale con quello compresso.
- __Livello.__ Alza o abbassa il risultato, al massimo di 24 dB. Alzalo se l’effetto rende la chitarra troppo debole.

#### Impostazioni del tipo Studio {#reglages-du-type-studio}

- __Soglia.__ Il livello a partire dal quale il compressore agisce, da -60 a 0 dBFS. Più è basso, più spesso agisce il compressore.
- __Rapporto.__ La forza della compressione, da 1 a 20. A 4, un suono che supererebbe la soglia di 4 dB la supera solo di 1 dB. A 1 non cambia nulla.
- __Attacco.__ Il tempo che il compressore impiega a reagire, da 0,1 a 100 ms. Un valore più lungo lascia passare il colpo di plettro.
- __Rilascio.__ Il tempo che impiega a smettere, da 10 a 2000 ms. Con un valore molto breve, puoi sentire il volume risalire tra una nota e l’altra.
- __Guadagno di uscita.__ Alza o abbassa il risultato, al massimo di 24 dB, per compensare il livello perso.
- __Mix.__ Miscela il suono originale con quello compresso. I preset non lo toccano.

### Noise gate {#noise-gate}

Il noise gate fa tacere il fruscio e il ronzio nei silenzi, e si apre appena suoni. Mettilo preferibilmente all’inizio della catena: un amplificatore saturo alza il rumore e lo rende più difficile da distinguere dalle note.

Per aggiungerne uno, premi **Ctrl+Maiusc+G** o scegli __Aggiungi un noise gate…__ nel menu __Catena__.

#### Preset del noise gate {#prereglages-du-noise-gate}

- __Noise gate morbido.__ Si chiude lentamente e abbassa il rumore senza eliminarlo. È adatto a un suono pulito.
- __Noise gate serrato.__ Si chiude in fretta e taglia quasi tutto, per stop netti con un suono saturo.

#### Impostazioni del noise gate {#reglages-du-noise-gate}

- __Soglia.__ Il livello a partire dal quale il suono passa, da -100 a 0 dBFS. Alzala finché il rumore non sparisce. Se la fine delle note viene tagliata, abbassala.
- __Mantenimento.__ Tiene il gate aperto ancora un momento dopo la nota, da 0 a 200 ms.
- __Rilascio.__ Il tempo che il suono impiega poi a spegnersi, da 5 a 500 ms.
- __Escursione.__ Di quanto viene abbassato il rumore, da 20 a 80 dB. A 80 dB, in pratica non si sente più.

### Equalizzatore {#egaliseur}

L’equalizzatore corregge il timbro: toglie un eccesso di bassi, aggiunge chiarezza, fa risaltare un assolo. Messo dopo l’amplificatore, cambia il suono finale. Messo prima, cambia il modo in cui l’amplificatore satura.

Per aggiungerne uno, premi **Ctrl+Maiusc+E** o scegli __Aggiungi un equalizzatore…__ nel menu __Catena__.

#### Preset dell’equalizzatore {#prereglages-de-l-egaliseur}

- __Più presenza.__ Alza gli alti e abbassa un po’ la parte bassa del suono.
- __Bassi più serrati.__ Toglie bassi e aggiunge un po’ di medi.
- __Medi per assolo.__ Fa risaltare la chitarra in mezzo agli altri strumenti.

#### Impostazioni dell’equalizzatore {#reglages-de-l-egaliseur}

L’equalizzatore divide il suono in sei zone, dal grave all’acuto: uno shelf basso, le bande da 2 a 5 e uno shelf alto. Lo shelf basso agisce su tutto ciò che sta sotto la sua frequenza, lo shelf alto su tutto ciò che sta sopra. Una banda agisce intorno alla sua frequenza.

- **Frequenza.** Colloca la zona, da 20 a 20000 Hz. All’inizio le zone sono a 100, 250, 650, 1600, 3500 e 8000 Hz.
- **Guadagno.** Alza o abbassa la zona, al massimo di 15 dB. A 0 dB, il valore iniziale, non cambia nulla.
- __Larghezza.__ Solo per le quattro bande, da 0,1 a 10. Un valore basso tocca una zona larga, un valore alto una zona stretta.

Ogni campo dice la sua zona. Per la banda 2 trovi __Frequenza, banda 2__, __Guadagno, banda 250 Hz__ e __Larghezza, banda 250 Hz__. Questi ultimi due nomi seguono la frequenza che scegli.

#### Trovare una frequenza fastidiosa {#trouver-une-frequence-genante}

1. Prima abbassa il volume delle cuffie o degli altoparlanti.
2. Alza decisamente il guadagno di una banda.
3. Suona e intanto sposta la sua frequenza, finché il difetto non risalta.
4. Abbassa il guadagno di quella banda sotto 0 dB.

### Modulazione {#modulation}

La modulazione mette in movimento il suono. Un solo blocco riunisce otto effetti: due chorus, un flanger, un phaser, un vibrato e tre tremolo.

Per aggiungerne una, premi **Ctrl+Maiusc+M** o scegli __Aggiungi una modulazione…__ nel menu __Catena__.

#### Preset della modulazione {#prereglages-de-la-modulation}

- __Chorus lento.__ Ispessisce dolcemente un suono pulito.
- __Phaser lento.__ Fa ruotare il timbro a poco a poco.
- __Tremolo da amplificatore.__ Fa pulsare il volume, come in certi vecchi amplificatori.

#### Scegliere l’effetto di modulazione {#choisir-l-effet-de-modulation}

In __Tipo__, scegli un effetto:

- __Chorus.__ Aggiunge una copia del suono un po’ scordata, come se due chitarre suonassero insieme.
- __Chorus a tre voci.__ La stessa idea, con un suono più largo e più denso.
- __Flanger.__ Attraversa il suono con un soffio metallico.
- __Phaser.__ Attraversa il suono con un effetto più dolce e rotante.
- __Vibrato.__ Fa ondeggiare l’altezza delle note.
- __Tremolo ottico.__ Fa variare il volume.
- __Tremolo a polarizzazione.__ Fa variare anch’esso il volume, alla maniera di un amplificatore a valvole che satura leggermente.
- __Tremolo armonico.__ Fa variare i bassi e gli alti in senso opposto.

I due chorus sono sempre in stereo.

#### Impostazioni comuni a tutte le modulazioni {#reglages-communs-a-toutes-les-modulations}

- __Velocità.__ Il ritmo del movimento, da 0,05 a 10 Hz.
- __Profondità.__ L’ampiezza del movimento, da 0 a 100%.
- __Età.__ Imita l’usura di un vecchio apparecchio, da 0 a 100%. Più la alzi, più il movimento diventa irregolare. I chorus, il flanger e il vibrato diventano anche più scuri e più rumorosi. Allo 0% l’effetto è pulito.

#### Impostazioni proprie di alcune modulazioni {#reglages-propres-a-certaines-modulations}

Un’impostazione che non serve all’effetto scelto non è disponibile.

- __Mix.__ Miscela il suono originale con l’effetto, per i chorus, il flanger e il phaser. Al 50% il movimento del flanger e del phaser è marcato al massimo.
- __Feedback.__ Rimanda il suono nell’effetto, da -95 a 95%, per il flanger e il phaser. Più ti allontani da 0, più l’effetto risuona. Un valore negativo dà un altro colore.
- __Manual.__ La zona che il flanger percorre, da 0,2 a 10 ms. Un valore breve suona acuto e metallico, un valore lungo più grave e più vuoto.
- __Stadi.__ Lo spessore del phaser: __4 stadi__, __6 stadi__, __8 stadi__ o __12 stadi__.
- __Larghezza.__ Allontana le voci dei chorus tra sinistra e destra. Allo 0% restano al centro. I preset non la toccano.
- __Drive.__ Spinge il suono nell’effetto per farlo saturare, più o meno allo stesso volume. Agisce su tutti i tipi, tranne __Tremolo ottico__ e __Tremolo armonico__.
- __Compander.__ Fa respirare l’effetto insieme alle tue note, per i chorus, il flanger e il vibrato. Più lo alzi, più il rumore di fondo dell’effetto sale e scende con quello che suoni.

### Delay {#delay}

Il delay ripete quello che suoni: un solo eco breve per ispessire il suono, un ritmo a tempo con il brano o lunghi tappeti sonori dietro un assolo. Mettilo preferibilmente dopo l’amplificatore, perché gli echi restino nitidi.

Per aggiungerne uno, premi **Ctrl+Maiusc+D** o scegli __Aggiungi un delay…__ nel menu __Catena__.

#### Preset del delay {#prereglages-du-delay}

Echi liberi:

- __Slapback.__ Un eco breve e quasi unico, subito dopo la nota. Ispessisce il suono, come spesso nel rockabilly e nel country.
- __Eco a nastro.__ Ripetizioni più scure, con i medi in primo piano.
- __Vecchio eco a nastro.__ La stessa idea, più scura e più distanziata.
- __Analogico.__ Le ripetizioni più scure dell’elenco. Si fondono dietro la chitarra.
- __Ambient.__ Echi lunghi e numerosi, allargati in stereo, per creare tappeti sonori.
- __Delay discreto per assolo.__ Qualche eco in secondo piano, per dare ampiezza a un assolo senza appesantirlo.

Echi sincronizzati all’andamento. Indica poi [l’andamento del tuo brano](#caler-les-echos-sur-le-tempo):

- __Semiminime.__ Un eco a ogni battito.
- __Crome puntate.__ Un eco ogni tre semicrome. Suona crome regolari: gli echi cadono tra le tue note.
- __Crome puntate larghe.__ Lo stesso ritmo, da un lato all’altro.
- __Crome in ping-pong.__ Un eco a ogni croma, da un lato all’altro.

Un preset non cambia né l’andamento, né le impostazioni fini dello stereo, né quelle del modello NAM degli echi.

#### Regolare il tempo e il numero degli echi {#regler-la-duree-et-le-nombre-des-echos}

- __Tempo.__ Il tempo tra una nota e il suo eco, da 1 a 2000 ms. Intorno a 100 ms, l’eco segue la nota molto da vicino. A partire da 300 ms, lo senti ben separato. Un nuovo delay parte da 400 ms.
- __Feedback.__ La parte di ogni eco che riparte per crearne un altro, da 0 a 95%. Allo 0% senti un solo eco. Più lo alzi, più le ripetizioni durano. Il valore iniziale è il 25%.
- __Mix.__ Miscela la chitarra con gli echi. Il valore iniziale, il 25%, lascia la chitarra in primo piano.

#### Sincronizzare gli echi all’andamento {#caler-les-echos-sur-le-tempo}

1. Spunta __Sincronizza all’andamento__. __Tempo__ non è più disponibile.
2. In __Valore di nota__, scegli un ritmo, dalla semibreve alla biscroma. Nell’elenco ci sono anche i valori puntati e le terzine.
3. In __Andamento__, digita l’andamento del brano, da 20 a 300 battiti al minuto.

In un software musicale, il delay segue l’andamento del software. L’impostazione __Andamento__ serve solo quando il software non ne fornisce uno.

Il tempo di un eco non supera mai 2 secondi. Con un andamento di 60, una semibreve durerebbe 4 secondi: viene quindi accorciata.

#### Disporre gli echi in stereo {#placer-les-echos-en-stereo}

__Modalità__ dice come gli echi occupano la sinistra e la destra:

- __Normale.__ Gli echi restano dove si trova il suono originale.
- __Ping-pong.__ Gli echi passano da un lato all’altro, a partire da sinistra.
- __Sfasamento.__ Ogni eco arriva da un lato un po’ prima che dall’altro. La sinistra è in anticipo.

Altre impostazioni precisano la modalità scelta:

- __Larghezza.__ Allontana gli echi verso i due lati, in __Ping-pong__ e in __Sfasamento__. Al 100% arrivano fino in fondo. Allo 0% si incontrano al centro.
- __Primo eco a destra.__ Fa partire gli echi da destra, in __Ping-pong__.
- __Scarto.__ Il ritardo di un lato sull’altro al primo eco, da 0 a 1000 ms, in __Sfasamento__. Cresce a ogni ripetizione. Un valore piccolo, come i 20 ms iniziali, allarga l’eco. Un valore grande lo sdoppia.
- __Destra in anticipo.__ Fa arrivare per primo l’eco di destra, in __Sfasamento__.

#### Cambiare il timbro degli echi {#changer-le-timbre-des-echos}

Queste impostazioni agiscono solo sugli echi. Il loro effetto si rafforza a ogni ripetizione: il terzo eco è più trasformato del primo.

Comincia da queste due. Spesso bastano perché gli echi si fondano dietro la chitarra:

- __Taglio degli alti delle ripetizioni.__ Toglie gli alti sopra la frequenza scelta, da 1000 a 20000 Hz. Prova 4000 Hz per echi scuri. A 20000 Hz è disattivato.
- __Taglio dei bassi delle ripetizioni.__ Toglie i bassi sotto la frequenza scelta, da 20 a 1000 Hz. Prova 150 Hz se gli echi impastano il suono. A 20 Hz è disattivato.

Per andare oltre, puoi alzare o abbassare tre zone, al massimo di 12 dB. A 0 dB, una zona non cambia nulla.

- **I bassi.** __Guadagno dello shelf basso__ agisce sotto __Frequenza dello shelf basso__, da 50 a 500 Hz.
- **I medi.** __Guadagno della banda media__ agisce intorno a __Frequenza della banda media__, da 200 a 5000 Hz. __Larghezza della banda media (Q)__ va da 0,3 a 4: un valore basso tocca una zona larga, un valore alto una zona stretta.
- **Gli alti.** __Guadagno dello shelf alto__ agisce sopra __Frequenza dello shelf alto__, da 1000 a 10000 Hz.

Attenzione se __Feedback__ è già alto: una zona che alzi riprende livello a ogni ripetizione, e gli echi possono non spegnersi più. In quel caso abbassa __Feedback__ o il guadagno di quella zona.

#### Far passare gli echi in un modello NAM {#faire-passer-les-echos-dans-un-modele-nam}

Gli echi possono passare in un modello di amplificatore o di pedale. Si deformano un po’ di più a ogni ripetizione. La tua chitarra non ci passa.

1. Seleziona il delay e premi **Ctrl+M**.
2. Seleziona un modello, poi premi __Carica__.

Diventano allora disponibili due impostazioni, da -24 a 24 dB. Il «modello di loop» è quello che hai appena caricato nel delay.

- __Drive del modello di loop.__ Spinge gli echi nel modello. Più lo alzi, più saturano.
- __Livello del modello di loop.__ Alza o abbassa gli echi all’uscita del modello.

Per tornare a echi senza modello, scegli __Rimuovi il modello di loop del delay__ nel menu __Blocco__.

### Riverbero {#reverberation}

Il riverbero dà spazio alla chitarra, da una piccola stanza a un immenso tappeto sonoro. Spesso lo si mette per ultimo.

Per aggiungerne uno, premi **Ctrl+Maiusc+R** o scegli __Aggiungi un riverbero…__ nel menu __Catena__.

#### Preset del riverbero {#prereglages-de-la-reverberation}

Per accompagnare con discrezione:

- __Stanza piccola.__ Il suono breve e naturale di una stanza.
- __Molla da amplificatore.__ Un riverbero a molla breve, come quello di molti amplificatori.
- __Piastra corta.__ Un riverbero breve, per una ritmica.

Per uno spazio più presente:

- __Molla surf.__ Un riverbero a molla molto marcato, come nella musica surf.
- __Piastra grande.__ Un riverbero lungo e denso.
- __Sala da concerto.__ Il suono di una grande sala.
- __Tappeto ambient.__ Un riverbero lunghissimo, forte quanto la chitarra.

#### Impostazioni del riverbero {#reglages-de-la-reverberation}

- __Tipo.__ Lo spazio o l’apparecchio imitato: __Digitale__, __Stanza__, __Piastra__, __Molla__ o __Sala da concerto__.
- __Decadimento.__ La durata, da 0 a 100%. Per una durata molto lunga, scegli il tipo __Digitale__ o __Piastra__.
- __Smorzamento delle alte frequenze.__ La velocità con cui si spengono gli alti, da 0 a 100%. Più lo alzi, più il riverbero diventa scuro.
- __Mix.__ Miscela la chitarra con il riverbero. Il valore iniziale è il 25%.
- __Larghezza.__ Allarga il riverbero tra sinistra e destra. Allo 0% resta al centro. La tua chitarra non si sposta.

### Convoluzione {#convolution}

Un blocco Convoluzione applica una [risposta all’impulso](#ajouter-un-baffle), l’impronta sonora di una cassa, di una stanza o di un apparecchio. Serve a collocare e regolare una cassa a parte, o a ritrovare l’acustica di un luogo reale. È l’unico effetto senza preset.

#### Aggiungere una convoluzione {#ajouter-une-convolution}

1. Seleziona il blocco che deve precederla. Per una cassa, è l’amplificatore.
2. Scegli __Aggiungi una convoluzione…__ nel menu __Catena__.
3. Seleziona un file, poi premi __Carica__. Il blocco prende il nome del file.

In questa finestra, __Ascolta da solo__ riproduce la risposta dopo l’amplificatore che la precede, senza il resto della catena. Se prima non c’è un amplificatore, questa casella non è disponibile e senti la catena intera.

Per cambiare file, seleziona il blocco e premi **Ctrl+R**.

#### Impostazioni della convoluzione {#reglages-de-la-convolution}

- __Livello.__ Alza o abbassa la risposta all’impulso, al massimo di 24 dB. Il suono originale non cambia.
- __Mix.__ Miscela il suono originale con la risposta. Per una cassa, Namplivi parte dal 100%: mantieni questo valore, altrimenti senti anche l’amplificatore senza cassa. Per una stanza, parte dal 25%.

### Allargatore stereo {#elargisseur-stereo}

L’allargatore apre un suono mono tra sinistra e destra, e tiene i bassi al centro. Di solito va alla fine della catena. Un suono già stereo conserva i suoi due lati.

Per aggiungerne uno, scegli __Aggiungi un allargatore stereo…__ nel menu __Catena__.

#### Preset dell’allargatore {#prereglages-de-l-elargisseur}

- __Leggero allargamento.__ Apre un po’ il suono.
- __Allargamento per cuffie.__ Lo apre decisamente, per suonare in cuffia.

#### Impostazioni dell’allargatore {#reglages-de-l-elargisseur}

- __Larghezza.__ L’ampiezza del suono tra i due lati, da 0 a 100%. Allo 0% non cambia nulla.
- __Frequenza di separazione.__ Il limite tra i bassi, che restano al centro, e il resto, che si allarga. Va da 32,5 a 520 Hz.

### Pitch shifter {#pitch-shifter}

Il pitch shifter cambia l’altezza di tutto quello che suoni, accordi compresi. Permette di suonare un semitono sotto senza riaccordare la chitarra, o di raddoppiarla all’ottava. Di solito va all’inizio della catena.

Per aggiungerne uno, scegli __Aggiungi un pitch shifter…__ nel menu __Catena__. Senza preset, non traspone nulla finché non cambi __Trasposizione__.

#### Preset del pitch shifter {#prereglages-du-pitch-shifter}

Questi preset traspongono la chitarra. Non senti più il suono originale:

- __Un semitono sotto__
- __Un tono sotto__
- __Ottava sotto__
- __Ottava sopra__

Questi preset mantengono il suono della tua chitarra e ne aggiungono un secondo, più discreto:

- __Raddoppio all’ottava__
- __Raddoppio all’ottava bassa__, come un pedale octaver
- __Raddoppio alla quinta__
- __Raddoppio alla quarta__
- __Raddoppio alla terza maggiore__
- __Raddoppio alla terza minore__

Un raddoppio mantiene sempre la stessa distanza. Una terza è quindi giusta solo su alcune note della scala. Per una voce che segue la tonalità, usa l’[armonizzatore](#harmoniseur).

#### Impostazioni del pitch shifter {#reglages-du-pitch-shifter}

- __Trasposizione.__ Il cambio di altezza, da -24 a 24 semitoni. Dodici semitoni fanno un’ottava. __PagSu__ e __PagGiù__ spostano di un’ottava. Puoi digitare una frazione di semitono, come 0,1.
- __Finestra di analisi.__ La lunghezza di suono che il blocco esamina: 20, 30, 40 o 60 ms. Un valore lungo segue meglio le note gravi, ma ritarda di più il suono.
- __Mix.__ Miscela la chitarra con il suono trasposto.
- __Allinea l’attacco per il riascolto.__ Per suonare dal vivo, lascia questa casella senza spunta: il ritardo è più breve. Per registrare in un software musicale, spuntala: la nota cade a tempo quando riascolti. All’inizio è senza spunta in Namplivi, e spuntata in un software musicale.

### Armonizzatore {#harmoniseur}

L’armonizzatore aggiunge una seconda voce ai tuoi assoli, come due chitarre che suonano per terze. Gli indichi la scala del brano e, per ogni nota, sceglie l’armonia giusta.

Per aggiungerne uno, scegli __Aggiungi un armonizzatore…__ nel menu __Catena__.

#### Indicare la tonalità all’armonizzatore {#indiquer-la-tonalite-a-l-harmoniseur}

1. In __Tonica__, scegli la nota che dà il nome alla tonalità: __Mi__ per un brano in mi minore. L’elenco contiene solo diesis: per il si bemolle, scegli __La diesis__. Puoi anche [suonare questa nota](#regler-la-tonique-en-jouant-une-note).
2. In __Scala__, scegli la scala del brano:
   - __Maggiore.__ Per un brano in maggiore.
   - __Minore naturale.__ Per la maggior parte dei brani in minore. È la scala iniziale.
   - __Dorica.__ Una scala minore con la sesta nota più alta di un semitono. In mi, il do diventa un do diesis.
   - __Minore armonica.__ Una scala minore con la settima nota più alta di un semitono. In mi, il re diventa un re diesis.

In mi minore naturale, con una terza sopra, un mi è accompagnato da un sol e un sol è accompagnato da un si.

#### Rileva la tonica da una nota suonata {#regler-la-tonique-en-jouant-une-note}

1. Seleziona l’armonizzatore. Avvia l’audio con **F5** se è arrestato.
2. Scegli __Rileva la tonica da una nota suonata__ nel menu __Blocco__.
3. Quando senti «Suona una nota», suona una sola nota e lasciala risuonare.

Namplivi dice la tonica rilevata, per esempio «Tonica: La». La scala non cambia: sceglila nell’elenco. **Ctrl+Z** ti restituisce la tonica precedente.

__Esc__ ferma l’ascolto senza cambiare nulla. Se Namplivi non riconosce nessuna nota entro dieci secondi, lo dice e la tonica resta la stessa.

Nella [scheda di una traccia](#utiliser-le-plugin-dans-un-logiciel-de-musique), avvia la riproduzione o il monitoraggio della traccia invece di premere **F5**.

Il comando non è disponibile quando l’audio è arrestato e durante un [silenziamento di emergenza](#couper-le-son-en-urgence). Non lo è nemmeno quando l’armonizzatore è disattivato, o quando lo è il percorso o la sezione che lo contiene.

#### Preset dell’armonizzatore {#prereglages-de-l-harmoniseur}

- __Terza sopra__ e __Terza sotto.__ L’armonia classica a due chitarre.
- __Terza discreta sopra.__ La stessa, in secondo piano dietro la chitarra.
- __Sesta sopra__ e __Sesta sotto.__ Un’armonia più distanziata.
- __Quinta sopra.__ L’intervallo di un power chord.
- __Quarta sotto.__ La stessa nota della quinta, un’ottava più in basso.

Un preset cambia solo l’intervallo, la direzione e il mix. Non tocca le altre impostazioni.

#### Impostazioni dell’armonizzatore {#reglages-de-l-harmoniseur}

Per scegliere la voce:

- __Intervallo.__ La distanza tra la tua nota e la voce: __Terza__, __Quarta__, __Quinta__ o __Sesta__.
- __Direzione.__ Colloca la voce __Sopra__ o __Sotto__.
- __Mix.__ Miscela la chitarra con la voce. Al 100% senti solo la voce.
- __Nota più grave.__ Le note più gravi di questa non ricevono una voce. Così puoi suonare un riff senza armonia sulle corde gravi, poi un assolo armonizzato. L’elenco va da **Sol diesis 1** a **Mi 6**. Il mi grave di una chitarra è **Mi 2**. All’inizio è su **Sol diesis 1**: ogni nota riconosciuta riceve una voce. Se __Mix__ è al 100%, sotto la nota scelta non senti nulla.

Per accordarla con la tua chitarra:

- __Intervalli naturali.__ Ritocca con grande precisione la distanza tra la voce e la tua nota, perché le due si fondano. Altrimenti possono ondeggiare leggermente quando tieni la nota, come due corde quasi accordate. All’inizio questa casella è senza spunta: la voce prende allora gli stessi intervalli di una chitarra accordata.
- __Diapason del La 4.__ L’altezza del la su cui è accordata la tua chitarra, da 392 a 494 Hz. Lascia 440 Hz, a meno che il tuo la non sia a un’altra frequenza, come 432 Hz. Altrimenti l’armonizzatore può sbagliare nota. Questa impostazione è separata da quella dell’[accordatore](#personnaliser-l-accordeur).

Per cambiare il movimento e il timbro della voce:

- __Glissato.__ Il tempo che la voce impiega a scivolare da una nota alla successiva, da 0 a 1000 ms. A 0, il valore iniziale, cambia di colpo. Dopo un silenzio, parte direttamente sulla sua nota.
- __Alti della voce.__ Li abbassa o li alza, da -12 a 12 dB. Un valore negativo rende la voce più scura, un valore positivo più brillante. A 0 dB, il valore iniziale, non cambia. Questa impostazione non tocca la tua chitarra.
- __Correggi le formanti.__ Le *formanti* sono le zone di frequenze che uno strumento rinforza, qualunque sia la nota. Gli danno il suo timbro. Una voce trasposta diventa più sottile verso l’acuto e più sorda verso il grave. Spunta questa casella perché conservi il timbro della tua chitarra. All’inizio è senza spunta.

Per mettere l’armonizzatore dopo una distorsione:

- __Rileva sul suono pulito.__ L’armonizzatore riconosce allora le tue note sulla chitarra così come entra nella catena, prima di tutti i blocchi. La voce, invece, è sempre creata con il suono che arriva all’armonizzatore. All’inizio questa casella è senza spunta.

#### Ripristinare le impostazioni dell’armonizzatore {#retablir-les-reglages-de-l-harmoniseur}

La tonica, la scala, il diapason e la nota più grave dipendono dal brano. Se ne hai cambiato uno, [__Ripristina le impostazioni__](#retablir-les-reglages) ti chiede se ripristinare anche questi:

- __No.__ Li conserva e ripristina le altre impostazioni. È la scelta predefinita.
- __Sì.__ Li ripristina insieme alle altre: mi, minore naturale, 440 Hz e sol diesis 1.
- __Annulla.__ Non cambia nulla. __Esc__ fa lo stesso.

#### Ottenere una voce intonata {#obtenir-une-voix-juste}

- Suona una nota alla volta. Un accordo dà una voce stonata, o nessuna voce.
- Metti l’armonizzatore prima della saturazione, su un suono nitido. Se è dopo, spunta __Rileva sul suono pulito__.
- Aspettati un ritardo leggerissimo su tutto il suono, chitarra compresa. La voce entra quando il blocco ha riconosciuto la nota, un po’ più tardi sulle note gravi.
- Una nota fuori dalla scala prende la stessa distanza della nota della scala subito sotto.

Su un basso accordato a 440 Hz, le note più gravi del quarto tasto della corda di mi non vengono riconosciute.

## Suonare più suoni in parallelo {#jouer-plusieurs-sons-en-parallele}

Puoi mescolare due amplificatori, o tenere la chitarra intatta accanto a un effetto. Una *sezione parallela* divide il suono tra più *percorsi* che suonano insieme, poi li riunisce.

Nella catena, una sezione contiene i suoi percorsi e ogni percorso contiene i suoi blocchi. __Freccia destra__ apre una sezione o un percorso, __Freccia sinistra__ li chiude.

### Aggiungere un blocco in parallelo {#ajouter-un-bloc-en-parallele}

1. Seleziona un blocco della catena, per esempio il tuo amplificatore.
2. Premi **Ctrl+Maiusc+B**, oppure scegli __Aggiungi in parallelo…__ nel menu __Catena__.
3. Scegli il tipo, il preset e il nome del nuovo blocco, poi premi __OK__. Per un blocco NAM o una convoluzione, scegli poi il file.

Ora il blocco di partenza è in un percorso e quello nuovo in un altro.

Per aggiungere un altro percorso, seleziona un percorso, uno dei suoi blocchi o la sezione, poi premi di nuovo **Ctrl+Maiusc+B**. Una sezione contiene al massimo otto percorsi. Un percorso non può contenere una sezione.

### Duplicare un blocco in parallelo {#dupliquer-un-bloc-en-parallele}

Per suonare due versioni dello stesso amplificatore, una a sinistra e una a destra, seleziona il blocco e premi **Ctrl+D**, il comando __Duplica in parallelo__ del menu __Modifica__. La copia arriva in un nuovo percorso e diventa l’elemento selezionato. Regola poi il [panorama di ogni percorso](#regler-une-voie).

Su un percorso, **Ctrl+D** copia l’intero percorso, con i suoi blocchi e le sue impostazioni. Per duplicare una sezione, premi **Ctrl+C**, poi **Ctrl+V**.

### Spostare un blocco da un percorso all’altro {#deplacer-un-bloc-d-une-voie-a-l-autre}

- **Alt+Freccia sinistra** è il comando __Sposta al percorso precedente__.
- **Alt+Freccia destra** è il comando __Sposta al percorso successivo__.

Il blocco arriva alla fine dell’altro percorso. Un percorso rimasto senza blocchi scompare. Quando resta un solo percorso e non ne hai cambiato le impostazioni, i suoi blocchi riprendono il loro posto nella catena.

### Spostare, copiare e disattivare un percorso {#deplacer-copier-et-desactiver-une-voie}

I comandi dei blocchi funzionano anche su un percorso e su una sezione: [spostare](#deplacer-un-bloc), [rinominare](#renommer-un-bloc), [copiare](#copier-un-bloc), [eliminare](#supprimer-un-bloc) e [disattivare](#desactiver-un-bloc).

Per incollare un percorso copiato, seleziona prima un percorso: la copia arriva subito dopo. Puoi così mettere un percorso in un’altra sezione. Una sezione si incolla solo nella catena principale, fuori da ogni percorso.

Un percorso disattivato non tace: il suono lo attraversa senza passare per i suoi blocchi. Per farlo tacere, spunta la casella __Silenzia questo percorso__. Anche una sezione disattivata lascia passare il suono, ma i suoi percorsi non suonano.

### Regolare un percorso {#regler-une-voie}

Seleziona il percorso e premi __Invio__ per andare alle sue impostazioni:

- __Volume del percorso.__ Il suo livello nel mix, da -60 a 24 dB.
- __Panorama.__ Colloca il percorso tra sinistra e destra. Al centro, i due lati suonano a pieno volume. Se ti sposti verso un lato, l’altro si abbassa fino al silenzio.
- __Silenzia questo percorso.__ Lo fa tacere senza toglierlo.
- __Metti in solo questo percorso.__ Fa tacere gli altri percorsi della sezione. Spunta questa casella su più percorsi per ascoltarli insieme.
- __Inverti polarità.__ Capovolge il segnale del percorso. Prova questa casella se due percorsi insieme suonano vuoti, o più piano di uno solo.
- __Ritardo del percorso.__ Ritarda il percorso, da 0 a 250 ms. Pochi millisecondi tra un percorso a sinistra e uno a destra allargano il suono.

### Spostare il panorama dalla catena {#deplacer-le-panoramique-depuis-la-chaine}

Su un percorso o su uno dei suoi blocchi, senza aprire le impostazioni:

- **Ctrl+Maiusc+Freccia sinistra**, il comando __Panorama a sinistra__, sposta il percorso del 10%.
- **Ctrl+Maiusc+Freccia destra**, il comando __Panorama a destra__, lo sposta del 10% verso l’altro lato.
- **Ctrl+Maiusc+Home**, il comando __Centra il panorama__, lo riporta al centro.

### Dare lo stesso livello ai percorsi {#donner-le-meme-niveau-aux-voies}

Un suono più forte sembra spesso migliore. Per confrontare bene due percorsi, mettili allo stesso livello.

1. Avvia l’audio con **F5** se è arrestato.
2. Seleziona un percorso della sezione.
3. Premi **Ctrl+Maiusc+L**, il comando __Uniforma i livelli dei percorsi__ del menu __Blocco__. Su un percorso, anche __Tab__ porta al pulsante con lo stesso nome.
4. Quando senti «Suona», suona normalmente per qualche secondo. I silenzi non contano.

Namplivi regola __Volume del percorso__ per ciascuno e ti dice i valori. Tralascia i percorsi silenziati o disattivati. __Esc__ ferma l’ascolto, e **Ctrl+Z** annulla il risultato.

### Correggere due percorsi che insieme suonano vuoti {#corriger-deux-voies-qui-sonnent-creux-ensemble}

Due modelli possono rispondere con un leggero scarto di tempo, o in senso opposto. Mescolati, perdono allora corpo.

L’impostazione __Compensa le differenze di ritardo e di polarità__ della sezione lo corregge, ed è spuntata all’inizio. Namplivi misura i modelli, ritarda i percorsi più veloci e corregge quelli invertiti. Recupera anche il ritardo di un pitch shifter o di un armonizzatore messo in un percorso. Quando la misura di un modello non è chiara, Namplivi non lo tocca: prova allora __Inverti polarità__ su uno dei percorsi.

## Salvare e ritrovare i tuoi suoni {#garder-et-retrouver-vos-sons}

Una catena salvata conserva tutto il tuo suono. Un preset conserva un solo blocco, da riutilizzare in altre catene.

### Salvare e condividere una catena {#enregistrer-et-partager-une-chaine}

1. Premi **Ctrl+S**, oppure scegli __Salva la catena__ nel menu __File__.
2. La prima volta, dai un nome al file.

Per conservarne un’altra versione, premi **Ctrl+Maiusc+S**, il comando __Salva con nome…__.

Il file ha l’estensione `.namplivi`. Contiene i blocchi, le loro impostazioni, i loro modelli e le loro risposte all’impulso. Per condividere il tuo suono, invia solo questo file: si apre su qualsiasi computer con Namplivi. Controlla prima che la licenza dei modelli lo permetta.

La configurazione audio non è nel file, perché dipende dalla tua attrezzatura.

Quando salvi di nuovo una catena, la versione precedente resta nella stessa cartella, con `.bak` alla fine del nome. Per riaprirla, copia quel file altrove e togli `.bak` dal suo nome.

### Aprire una catena {#ouvrir-une-chaine}

1. Premi **Ctrl+O**, oppure scegli __Apri una catena…__ nel menu __File__.
2. Scorri l’elenco. __Dettagli della catena__ ne mostra i blocchi, i modelli e la data.
3. Premi __Apri__.

Questa finestra si usa come [la finestra Esplora modelli](#trouver-un-modele-dans-vos-dossiers). La ricerca guarda anche nei dettagli: digita il nome di un amplificatore per trovare le catene che lo usano.

Spunta la casella __Preascolto__ per sentire una catena appena ti fermi su di essa. All’inizio questa casella non è spuntata. __Esc__ ti restituisce la catena aperta, com’era.

### Passare da una catena all’altra {#passer-d-une-chaine-a-l-autre}

- **Riaprire una catena recente.** Nel menu __File__, apri __Catene recenti__. Ci trovi le ultime nove.
- **Scorrere una cartella.** Nel menu __File__, scegli __Catena successiva__ o __Catena precedente__. Namplivi segue l’ordine alfabetico della cartella in cui si trova la catena aperta.

L’audio continua mentre cambi catena. Per un concerto, metti le tue catene in una stessa cartella e fai iniziare i loro nomi con 01, 02, 03: si susseguono nell’ordine dei brani.

Namplivi non riceve il MIDI: non puoi cambiare suono con una pedaliera MIDI.

### Iniziare una nuova catena {#commencer-une-nouvelle-chaine}

Premi **Ctrl+N**, oppure scegli __Nuova catena__ nel menu __File__. La catena è vuota e il suono attraversa Namplivi senza cambiare.

Se la catena precedente ha modifiche non salvate, Namplivi ti propone di salvarle. Lo propone anche quando apri un’altra catena o esci da Namplivi.

### Partire dalle catene di esempio {#partir-des-chaines-d-exemple}

Namplivi comprende sei catene di esempio, nella cartella `Documents\Namplivi\Chains\examples`:

- Classic Riffs In Stereo
- Contemplative 5150 lead
- Hold down the bass end
- Queen of Clean
- The 80s called
- Vintage Nashville Broadway

Modificale liberamente. Quando salvi, Namplivi ti chiede un’altra cartella e l’esempio resta intatto.

### Ritrovare un file mancante {#retrouver-un-fichier-manquant}

Se un modello o una risposta all’impulso non è più al suo posto, Namplivi usa la copia contenuta nella catena. Se non c’è, cerca il file accanto alla catena, poi nelle tue cartelle, anche con un altro nome.

Se non trova nulla, la catena si apre lo stesso e Namplivi ti dice che cosa manca. Rimetti il modello nella tua cartella dei modelli, o la risposta all’impulso nella sua, poi riapri la catena. Puoi anche [caricare un altro modello](#charger-un-modele-nam) nel blocco.

### Riprendere da dove eri rimasto {#reprendre-la-ou-vous-en-etiez}

Namplivi riapre la tua ultima catena a ogni avvio. Se l’audio era attivo quando sei uscito, riparte. Se lo avevi arrestato con **F5** o silenziato con il [silenziamento di emergenza](#couper-le-son-en-urgence), resta muto.

Se Namplivi o il computer si è arrestato all’improvviso, la tua catena torna con le modifiche non salvate. Premi allora **F5** per avviare l’audio.

### Salvare un blocco come preset {#enregistrer-un-bloc-comme-prereglage}

1. Seleziona il blocco.
2. Scegli __Salva il blocco come preset…__ nel menu __Blocco__.
3. Dai un nome al file e salvalo.

Namplivi ordina i preset per tipo di blocco. Un preset conserva le impostazioni del blocco e la posizione del suo modello o della sua risposta all’impulso, ma non questi file. Per condividere un suono completo, [salva invece una catena](#enregistrer-et-partager-une-chaine).

### Caricare un preset in un blocco {#charger-un-prereglage-dans-un-bloc}

1. Seleziona un blocco dello stesso tipo del preset.
2. Premi **Ctrl+P**, oppure scegli __Carica un preset…__ nel menu __Blocco__.
3. Scorri l’elenco. Con __Preascolto__, senti ogni preset nella tua catena.
4. Premi __Carica__.

Il blocco prende le impostazioni del preset e mantiene il suo nome. Se il modello del preset è stato spostato o modificato, Namplivi lo dice e carica il resto.

### Aggiungere un blocco da un preset {#ajouter-un-bloc-depuis-un-prereglage}

1. Seleziona il blocco che deve precedere quello nuovo.
2. Premi **Ctrl+Maiusc+A**, oppure scegli __Aggiungi da un preset…__ nel menu __Blocco__.
3. Seleziona un preset, poi premi __Carica__.

Il nuovo blocco porta il nome del preset.

### Aprire le tue cartelle {#ouvrir-vos-dossiers}

I tuoi file sono in `Documents\Namplivi`: le catene in `Chains`, i modelli in `Models`, le risposte all’impulso in `Impulse responses` e i preset in `Presets`.

Per copiarli, rinominarli o eliminarli, usa __Apri una cartella__, nel menu __File__:

- __Apri la cartella Namplivi__
- __Apri la cartella delle catene__
- __Apri la cartella dei modelli__
- __Apri la cartella delle risposte all’impulso__
- __Apri la cartella dei preset__

Se i tuoi modelli sono altrove, lasciali dove sono. Scegli la loro cartella nella finestra Esplora modelli: la volta successiva si aprirà lì.

## Scaricare suoni da TONE3000 {#telecharger-des-sons-sur-tone3000}

TONE3000 è un sito gratuito dove i chitarristi condividono modelli NAM e risposte all’impulso. Per usarlo da Namplivi serve un account, anch’esso gratuito. Cerchi, ascolti e scarichi senza lasciare la tua catena.

### Accedere a TONE3000 {#vous-connecter-a-tone3000}

1. Premi **Ctrl+Maiusc+T**, oppure scegli __Sfoglia TONE3000…__ nel menu __TONE3000__.
2. Premi __Accedi a TONE3000__. Si apre il tuo browser.
3. Accedi o crea un account, poi torna a Namplivi.

Lo fai una volta sola. Namplivi ricorda l’accesso.

Se il browser non ti riporta a Namplivi, usa un codice:

1. Premi __Accedi con un codice__.
2. Premi __Apri la pagina di accesso__. Il codice è già inserito. Per digitarlo su un altro dispositivo, leggilo nella finestra o premi __Copia il codice__.
3. Conferma sul sito. Poi Namplivi accede da solo.

Per disconnetterti, scegli __Disconnetti da TONE3000__ nel menu __TONE3000__.

### Cercare un suono {#chercher-un-son}

1. Nella finestra TONE3000, vai alla scheda __Ricerca__. **Ctrl+Tab** passa da una scheda all’altra.
2. Nel campo __Ricerca__, digita un amplificatore, un pedale o un autore, poi premi __Invio__.
3. Scorri l’elenco __Suoni__. __Dettagli del suono__ mostra l’autore, l’attrezzatura, la licenza e la descrizione del suono selezionato.

Per leggere la pagina completa di un suono, premi __Apri la pagina del suono su TONE3000__.

Le altre schede mostrano:

- __Preferiti.__ I suoni che hai messo da parte.
- __Di tendenza.__ I suoni più popolari del momento.
- __Novità.__ I più recenti.
- __I miei download su TONE3000.__ Quelli che hai già scaricato con il tuo account.
- __I miei suoni.__ Quelli che hai pubblicato.

### Precisare la ricerca {#preciser-la-recherche}

Se un’impostazione non è disponibile, è perché non serve nella scheda aperta. Namplivi ricorda le tue scelte.

- __Tipo.__ __Modelli NAM__ all’inizio, __Risposte all’impulso__ o __Tutto__.
- __Attrezzatura.__ All’inizio è tutto spuntato. Togli la spunta da __Tutto__ per togliere tutte le spunte in un colpo solo, poi spunta __Amplificatore e cassa__, __Testata__, __Cassa__, __Pedale__, __Outboard da studio__, __Spazio acustico__ o __Sperimentale__. Premi __Invio__ per ripetere la ricerca. Se nulla è spuntato, vengono mostrati tutti i suoni. Una testata non ha la cassa: dovrai [aggiungere una cassa](#ajouter-un-baffle).
- __Architettura.__ La generazione dei modelli: __A2__ all’inizio, __A1__ o __Personalizzata__. Se non trovi un suono un po’ vecchio, prova __A1__.
- __Ordina per.__ L’ordine dei suoni: __Pertinenza__, __Di tendenza__, __Più recenti__ o __Più scaricati__.
- __Solo autori verificati.__ Mostra solo gli autori verificati da TONE3000.
- __Solo modelli calibrati.__ Mostra solo i modelli che indicano il livello a cui sono stati registrati. Questi modelli traggono vantaggio dal [livello massimo della tua interfaccia](#indiquer-le-niveau-maximal-de-votre-interface).

### Mettere un suono tra i preferiti {#garder-un-son-en-favori}

Nell’elenco, seleziona il suono e premi **Ctrl+D**. Premi di nuovo per toglierlo dai preferiti.

### Ascoltare un suono nella tua catena {#ecouter-un-son-dans-votre-chaine}

1. Prima di aprire TONE3000, seleziona nella tua catena il blocco da sostituire, per esempio il tuo amplificatore.
2. Avvia l’audio con **F5** se è arrestato.
3. In TONE3000, seleziona un suono, poi premi __Ascolta__.
4. Suona. Senti il suono al posto del blocco, con i tuoi effetti.
5. Premi __Interrompi l’ascolto__, o passa a un altro suono.

Se il blocco selezionato non accetta quel tipo di file, per esempio una cassa su un compressore, senti il suono in un nuovo blocco, subito dopo.

La tua catena non cambia e nulla resta sul tuo computer.

### Mettere un suono nella tua catena {#mettre-un-son-dans-votre-chaine}

Seleziona un suono nell’elenco, poi premi uno di questi pulsanti:

- __Carica nel blocco selezionato.__ Sostituisce il modello o la risposta all’impulso del blocco.
- __Aggiungi come nuovo blocco.__ Aggiunge un blocco dopo quello selezionato.

Se serve, Namplivi scarica il suono, poi chiude la finestra.

Un suono contiene spesso più modelli, per esempio un amplificatore con regolazioni diverse. Dall’elenco, Namplivi prende il primo dell’architettura scelta. Per sceglierne un altro, premi __Invio__ sul suono, poi seleziona il modello che vuoi in __Modelli__. __Esc__ riporta all’elenco.

### Scaricare per dopo {#telecharger-pour-plus-tard}

Seleziona un suono, poi premi __Scarica__. Ottieni tutti i suoi modelli dell’architettura scelta.

Per prenderne solo alcuni:

1. Premi __Invio__ sul suono. I modelli che non hai ancora sono già spuntati.
2. Togli la spunta da quelli che non vuoi, con la **barra spaziatrice**.
3. Premi il pulsante __Scarica__, che indica quanti modelli scarica.

__Esc__ annulla un download in corso. Se non è stato possibile scaricare un file, il [__Registro__](#relire-les-annonces-dans-le-journal) dice perché.

Il pulsante cambia se hai già una parte del suono. __Scarica i modelli mancanti__ completa la raccolta. __Scarica di nuovo__ sostituisce i file, con il tuo consenso.

I file vanno nelle tue cartelle dei modelli e delle risposte all’impulso, in una sottocartella con il nome dell’autore e del suono. Li ritrovi quando [carichi un modello](#charger-un-modele-nam) o [aggiungi una cassa](#ajouter-un-baffle).

### Eliminare un download {#supprimer-un-telechargement}

1. Nella finestra TONE3000, vai alla scheda __I miei download su TONE3000__.
2. Seleziona il suono e premi __Canc__, oppure scegli __Elimina il download__ nel menu contestuale.

I file vanno nel Cestino. Se la tua catena usa questo suono, Namplivi prima ti avvisa e ti dice quali blocchi sono interessati. Un blocco Convoluzione che lo usa viene eliminato.

Il suono resta visibile: questo elenco mostra tutto ciò che il tuo account ha scaricato, anche quello che non è più sul computer.

## Accordarti {#vous-accorder}

L’accordatore dice la nota che suoni e di quanto è crescente, cioè troppo acuta, o calante, cioè troppo grave. Riproduce anche un *tono di riferimento* per accordarti a orecchio. Funziona per la chitarra e per il basso, fino al si grave di un cinque corde.

### Accordare una corda {#accorder-une-corde}

1. Premi **Ctrl+T**, oppure scegli __Accordatore…__ nel menu __Audio__. L’audio si avvia se era arrestato. La prima volta compare una spiegazione: __Esc__ la chiude.
2. Suona una corda. Namplivi dice la nota più vicina e lo scostamento, per esempio «La 2, 4 cent crescente». Un *cent* è un centesimo di semitono.
3. Gira la meccanica. Più ti avvicini, più il tono di riferimento si arricchisce: compare un’ottava, poi una seconda ottava quando la corda è intonata.
4. Quando senti le tre note, passa alla corda successiva.
5. Premi __Esc__ per chiudere l’accordatore.

All’inizio senti solo il tono di riferimento, senza la chitarra. Per sentire anche quella, cambia __Cosa si sente__.

### Scegliere che cosa dice l’accordatore {#choisir-ce-que-dit-l-accordeur}

- __Nota sentita.__ Mostra l’ultima nota e il suo scostamento.
- __Pronuncia la nota.__ Questo pulsante ripete l’ultima nota.
- __Pronuncia le note.__ Dice ogni nota che suoni. Togli la spunta da questa casella per accordarti solo a orecchio.
- __Pronuncia lo scostamento.__ Aggiunge lo scostamento al nome della nota, e lo ripete quando cambia.

__Pronuncia le note__ e __Pronuncia lo scostamento__ sono spuntate all’inizio.

### Personalizzare l’accordatore {#personnaliser-l-accordeur}

- __Cosa si sente.__ A scelta: __Solo il tono di riferimento__, __Tono di riferimento e chitarra senza effetti__ o __Tono di riferimento e catena__.
- __Forma d’onda.__ Il timbro del tono di riferimento: __Quadra__, __Dente di sega__, all’inizio, __Sinusoide__, la più dolce, o __Triangolare__.
- __Diapason del La 4.__ L’altezza di riferimento, da 400 a 480 Hz. Lascia 440 Hz, a meno che gli altri musicisti non usino un altro valore.
- __Soglia di intonazione.__ Lo scostamento sotto il quale una corda è detta intonata, da 1 a 10 cent. Il valore iniziale è 3.
- __Tenuta della nota.__ Il tempo che una nota deve durare perché l’accordatore ne tenga conto, da 50 a 500 ms. Alza questo valore se l’accordatore cambia nota troppo in fretta.

Per regolare il suono del tono di riferimento:

- __Volume del tono di riferimento.__ Regola l’insieme.
- __Volume della nota di base.__ Regola la nota stessa.
- __Volume della prima ottava.__ Regola l’ottava che compare quando ti avvicini.
- __Volume della seconda ottava.__ Regola quella che compare quando la corda è intonata.

Namplivi conserva queste impostazioni per la volta successiva.

### Controllare l’intonazione lungo il manico {#verifier-la-justesse-le-long-du-manche}

Accorda la corda a vuoto, poi suonala al dodicesimo tasto. Se lo scostamento cambia, la selletta è da regolare:

- **La nota è crescente.** Allontana la selletta dal manico.
- **La nota è calante.** Avvicinala al manico.

Riaccorda la corda dopo ogni regolazione.

## Regolare i livelli {#regler-les-niveaux}

### Regolare il livello di ingresso {#regler-le-niveau-d-entree}

1. Avvia l’audio con **F5** se è arrestato.
2. Scegli __Controlla il livello di ingresso__ nel menu __Audio__. Un pulsante con lo stesso nome si trova nelle [impostazioni globali](#parcourir-les-reglages-globaux).
3. Quando senti «Suona forte», suona forte come sul palco.
4. Ascolta il risultato, poi gira la manopola del guadagno della tua interfaccia se Namplivi te lo chiede.
5. Ripeti finché non senti che il livello è giusto.

Namplivi ascolta circa quattro secondi mentre suoni, senza contare i silenzi. Non cambia nessuna impostazione. __Esc__ lo ferma, e si ferma da solo se non suoni.

Il livello è giusto quando le tue note più forti restano tra 3 e 20 dB sotto la saturazione.

### Regolare il volume generale {#regler-le-volume-general}

__Volume generale__ regola il livello di tutta la catena, dopo l’ultimo blocco, da -60 a 24 dB. Lo trovi nelle [impostazioni globali](#parcourir-les-reglages-globaux). Si salva con la catena.

Due tasti lo cambiano di 1 dB, da qualsiasi punto della finestra. Su una tastiera italiana per PC, la **u accentata** (ù) lo abbassa e il **segno più** lo alza. Per un’altra tastiera, vedi [I tasti che dipendono dalla tua tastiera](#les-touches-qui-dependent-de-votre-clavier).

### Controllare il livello di uscita {#verifier-le-niveau-de-sortie}

1. Avvia l’audio con **F5** se è arrestato.
2. Scegli __Controlla il livello di uscita__ nel menu __Audio__. Su una tastiera italiana, puoi anche premere la **a accentata** (à).
3. Quando senti «Suona forte», suona forte.

Namplivi dice quanto margine resta prima della saturazione, o di quanto l’uscita la supera. Non cambia il volume.

### Correggere una saturazione in uscita {#corriger-une-saturation-en-sortie}

Quando l’uscita satura, Namplivi ti avvisa, ti dice di quanto e quale tasto la corregge. Su una tastiera italiana è la **e accentata** (è). Puoi anche scegliere __Correggi la saturazione in uscita__ nel menu __Audio__.

Namplivi abbassa allora __Volume generale__ quanto basta, più 1 dB di margine. Suonando allo stesso modo, l’uscita non satura più. Alza il volume delle cuffie o degli altoparlanti per recuperare il volume perso.

Namplivi non abbassa mai il volume se non glielo chiedi. **Ctrl+Z** annulla la correzione.

Per una chitarra meno satura è un’altra cosa: abbassa il [guadagno di ingresso del blocco NAM](#regler-un-bloc-nam).

### Indicare il livello massimo della tua interfaccia {#indiquer-le-niveau-maximal-de-votre-interface}

Questa impostazione è facoltativa. Permette a Namplivi di sapere a quale livello reale suona la tua chitarra. Un modello di amplificatore satura allora più o meno come l’amplificatore originale.

1. Cerca nella scheda tecnica della tua interfaccia il livello di ingresso massimo dell’ingresso strumento, in dBu.
2. Premi **F4** per aprire la configurazione audio.
3. Digita questo valore, da -20 a 40, in __Livello di ingresso massimo in dBu__, poi premi __Applica__.
4. Metti il guadagno dell’interfaccia nella posizione indicata dalla scheda tecnica, di solito il minimo.

Il valore è giusto solo per quella posizione del guadagno. Se non lo conosci, lascia vuoto il campo.

Ne traggono vantaggio solo i modelli che indicano il proprio livello. Se lo indicano sia un pedale sia l’amplificatore che lo segue, il pedale spinge l’amplificatore come nella realtà.

Namplivi ricorda un valore per ogni interfaccia.

### Misurare i livelli di un blocco NAM {#mesurer-les-niveaux-d-un-bloc-nam}

Il misuratore numerico misura il livello prima e dopo un modello. Serve soprattutto a capire un suono troppo debole o troppo forte.

1. Seleziona un blocco NAM, con l’audio attivo.
2. Premi **Ctrl+L**, oppure scegli __Misuratore numerico NAM…__ nel menu __Blocco__.
3. Premi __Misura due secondi__, poi suona.

Leggi i livelli in tre punti: all’ingresso di Namplivi, all’ingresso del modello e all’uscita del blocco. Il *picco* è il livello più alto, *RMS* il livello medio. Tutti e due sono in [dBFS](#lire-les-unites): più il numero si avvicina a 0, più il suono è forte.

__Annulla la misurazione__ ferma la misura e mostra i livelli già misurati. **Ctrl+L** passa da questa finestra alla catena e viceversa.

## Configurare l’audio {#configurer-l-audio}

Premi **F4**, oppure scegli __Configurazione audio…__ nel menu __Audio__. Nulla cambia finché non premi __Applica__.

Su un Mac, alcune impostazioni sono diverse: vedi [Configurare l’audio su Mac](#configurer-l-audio-sur-mac).

### Scegliere la tua interfaccia audio {#choisir-votre-interface-audio}

- __Driver ASIO.__ La tua interfaccia.
- __Pannello del driver…__ Apre le impostazioni fornite dal produttore.
- __Canale di ingresso.__ L’ingresso a cui è collegata la chitarra.
- __Dispositivo di uscita.__ Dove va il suono. Lascia __Uscite del driver ASIO__ per suonare con il minor ritardo. Funziona anche un dispositivo di Windows, come un paio di cuffie Bluetooth o USB, ma aggiunge ritardo.
- __Canale di uscita sinistro__ e __Canale di uscita destro.__ Le uscite usate. Non sono disponibili con un dispositivo di Windows.
- __Suono di prova.__ Riproduce un suono a sinistra, poi a destra, per controllare le tue scelte prima di applicarle.
- __Aggiorna dispositivi.__ Aggiorna gli elenchi quando hai appena collegato un’interfaccia.

Namplivi ricorda le impostazioni di ogni interfaccia.

### Ridurre la latenza, il ritardo tra le tue dita e il suono {#reduire-la-latence-le-retard-entre-vos-doigts-et-le-son}

- __Periodo richiesto in campioni.__ Quanto suono viene elaborato alla volta. Un valore piccolo riduce la latenza, ma affatica di più il computer. Abbassalo a poco a poco, finché [l’audio non gracchia](#le-son-craque), poi risali di un passo. La tua interfaccia può mantenere un periodo diverso da quello richiesto: [lo stato dell’audio](#lire-l-etat-audio) indica quello usato.
- __Frequenza di campionamento in hertz.__ Scegli preferibilmente 48000, la frequenza a cui funziona Namplivi. Le altre vengono convertite.

Anche alcuni blocchi aggiungono un ritardo: il [pitch shifter](#pitch-shifter), l’[armonizzatore](#harmoniseur) e, molto meno, un blocco NAM con il [sovracampionamento](#reduire-les-sons-parasites-d-une-forte-distorsion).

### Ridurre i suoni parassiti di una forte distorsione {#reduire-les-sons-parasites-d-une-forte-distorsion}

Una forte distorsione può aggiungere suoni estranei alle note che suoni. __Sovracampionamento dei modelli NAM__ li riduce, ma fa lavorare di più il computer.

- __No.__ L’impostazione iniziale.
- **2×**, **4×** o **8×.** Più il valore è alto, meno suoni parassiti restano. Il calcolo di ogni blocco NAM si moltiplica più o meno per lo stesso numero.

Prova prima **2×**. Torna a un valore più piccolo se l’audio gracchia. I modelli i cui [dettagli](#trouver-un-modele-dans-vos-dossiers) indicano l’architettura LSTM non ne traggono vantaggio.

### Suonare su un brano o registrarti {#jouer-sur-un-morceau-ou-vous-enregistrer}

Namplivi non riproduce brani e non registra quello che suoni.

- **Per suonare su un brano.** Avvialo in un’altra applicazione. Se non senti le due cose insieme, scegli un dispositivo di Windows in __Dispositivo di uscita__.
- **Per registrarti.** Usa [il plugin in un software musicale](#utiliser-le-plugin-dans-un-logiciel-de-musique).

### Scollegare e ricollegare la tua interfaccia {#debrancher-et-rebrancher-votre-interface}

Puoi scollegare la tua interfaccia senza chiudere Namplivi. L’audio si ferma, poi torna da solo quando la ricolleghi, tranne durante un [silenziamento di emergenza](#couper-le-son-en-urgence).

### Leggere lo stato dell’audio {#lire-l-etat-audio}

Premi **Ctrl+I**, oppure scegli __Stato dell’audio e del modello…__ nel menu __Audio__. La finestra indica:

- L’interfaccia, la frequenza e il periodo usati, e se Namplivi converte la frequenza.
- La latenza totale, in millisecondi.
- Il livello all’ingresso nel momento in cui apri la finestra, e il livello più alto all’uscita.
- Il carico del computer, poi quello di ogni blocco, dal più pesante al più leggero. Vicino al 100%, l’audio rischia di gracchiare.
- Il numero di errori.
- Il modello del blocco selezionato.

I valori non cambiano mentre leggi. Per aggiornarli, chiudi la finestra con __Esc__, poi riaprila.

## Usare il plugin in un software musicale {#utiliser-le-plugin-dans-un-logiciel-de-musique}

Con il plugin Namplivi registri la tua chitarra in un software musicale. Costruisci il suono in Namplivi, con gli stessi comandi.

Il plugin è stato provato con REAPER, e con GarageBand su Mac.

### Aggiungere il plugin a una traccia {#ajouter-le-plugin-a-une-piste}

1. Nel tuo software musicale, aggiungi l’effetto **Namplivi** alla traccia della tua chitarra. Su Windows è un plugin VST3.
2. Apri la finestra del plugin.
3. Premi __Modifica in Namplivi__.

Namplivi si apre su una nuova scheda, che porta il nome della traccia, o «Istanza 1» se non ne ha uno. Lì costruisci la catena come al solito. Ogni plugin ha la propria scheda.

La finestra del plugin contiene anche un campo __Stato__, che indica il nome della catena e dice se il plugin è collegato a Namplivi. In caso di problema compare un campo __Errori__.

### Passare da una scheda all’altra {#passer-d-un-onglet-a-l-autre}

- **Ctrl+Tab** passa alla __Scheda successiva__ e **Ctrl+Maiusc+Tab** alla __Scheda precedente__.
- Da **Ctrl+1** a **Ctrl+9** vai direttamente a una scheda, da __Scheda 1__ a __Scheda 9__. La prima è la scheda locale.
- **Ctrl+F4**, il comando __Chiudi scheda__, chiude la scheda di una traccia. Il plugin continua a suonare. Per riaprire la sua scheda, premi di nuovo __Modifica in Namplivi__.

La scheda locale non si chiude.

### Scegliere la modalità di ingresso {#choisir-le-mode-d-entree}

Una traccia può essere in stereo. Nelle [impostazioni globali](#parcourir-les-reglages-globaux) della sua scheda, __Modalità di ingresso__ dice che cosa riceve la catena:

- __Media dei due canali.__ Mescola la sinistra e la destra.
- __Solo sinistro__ o __Solo destro.__ Prende un solo lato. Scegli quello della chitarra quando l’altro è vuoto.
- __Doppio mono.__ Elabora la sinistra e la destra separatamente, con la stessa catena. Sceglilo se la traccia contiene due suoni diversi.

### Salvare il tuo suono con il brano {#enregistrer-votre-son-avec-le-morceau}

Il tuo software musicale salva la catena con il brano. Per riutilizzarla altrove, premi **Ctrl+S** nella scheda della traccia: ne conservi una copia in un file.

In questa scheda, **Ctrl+N** e **Ctrl+O** sostituiscono la catena senza proporti di salvare. **Ctrl+Z** ti restituisce quella precedente.

### Automatizzare il plugin {#automatiser-le-plugin}

Il tuo software musicale può far variare due impostazioni del plugin nel corso del brano, ciascuna da -60 a 24 dB:

- __Guadagno di ingresso.__ Il livello della chitarra prima della catena.
- __Volume di uscita.__ Il livello dopo la catena.

### Capire che cosa cambia nella scheda di una traccia {#comprendre-ce-qui-change-dans-l-onglet-d-une-piste}

- **Avvio dell’audio.** Se ne occupa il tuo software musicale, e **F5** qui non serve. Per riattivare l’audio dopo un silenziamento di emergenza, premi di nuovo **Ctrl+Maiusc+Spazio**.
- __Configurazione audio.__ **F4** regola solo il livello di ingresso massimo e il sovracampionamento. Queste due impostazioni valgono anche per la scheda locale.
- __Accordatore.__ Ascolta la traccia e riproduce il suo tono di riferimento nella traccia.
- __Delay.__ Segue [l’andamento del brano](#caler-les-echos-sur-le-tempo).
- **Controllo dei livelli.** Avvia prima la riproduzione o il monitoraggio della traccia se Namplivi te lo chiede. Le [due impostazioni del plugin](#automatiser-le-plugin) non contano: l’ingresso è misurato prima di __Guadagno di ingresso__, l’uscita prima di __Volume di uscita__.
- **Saturazione.** Correggila come al solito, o abbassa la traccia nel tuo software: il suono torna pulito.
- **Ritardo dei blocchi.** Al riascolto, il tuo software compensa il ritardo del pitch shifter e dell’armonizzatore.

### Usare il plugin senza l’applicazione {#utiliser-le-plugin-sans-l-application}

Il plugin riproduce la tua catena anche quando Namplivi è chiuso. Apri Namplivi solo per modificare il suono.

In questo caso, il [silenziamento di emergenza](#couper-le-son-en-urgence) non agisce sul plugin. Silenzia l’audio dal tuo software musicale.

## Personalizzare e aggiornare Namplivi {#personnaliser-et-mettre-a-jour-namplivi}

### Cambiare lingua {#changer-de-langue}

Nel menu __Opzioni__, apri __Lingua__ e scegli una lingua. Il cambiamento è immediato.

Namplivi parla sette lingue: **Deutsch**, **English**, **Español**, **Français**, **Italiano**, **Português (Brasil)** e **日本語** (giapponese). La prima volta prende quella di Windows, o l’inglese se non la parla.

### Aggiornare Namplivi {#mettre-a-jour-namplivi}

Chiudi prima il tuo software musicale: l’applicazione e il plugin devono avere la stessa versione.

Namplivi cerca una nuova versione a ogni avvio. Puoi leggerne le novità, poi scegliere __Sì__ per installarla. Namplivi si chiude, si aggiorna e si riavvia. Le tue modifiche non salvate vengono conservate.

Namplivi propone ogni versione una volta sola, e mai mentre l’audio è attivo. Per installarla più tardi, scegli __Cerca aggiornamenti…__ nel menu __Guida__.

### Conoscere la tua versione {#connaitre-votre-version}

Scegli __Informazioni su Namplivi__ nel menu __Guida__. Ci trovi la versione, la licenza e i componenti usati.

### Segnalare un problema {#signaler-un-probleme}

1. Nel menu __Guida__, spunta __Registro dettagliato__.
2. Riproduci il problema.
3. Nel menu __Guida__, scegli __Apri la cartella del registro diagnostico__. Il file `namplivi.log` è selezionato.
4. Descrivi il problema, in inglese o in francese, nella [pagina dei problemi di Namplivi](https://github.com/thyhellcat/namplivi/issues). Allega il file.

Questo file può contenere nomi di cartelle e di file del tuo computer. Rileggilo prima di pubblicarlo.

### Disinstallare Namplivi {#desinstaller-namplivi}

Disinstalla Namplivi dalle impostazioni di Windows, come qualsiasi altra applicazione. Ti viene chiesto se vuoi cancellare anche le sue impostazioni. __Sì__ cancella inoltre la copia di sicurezza della tua ultima catena, e i modelli e le risposte all’impulso che Namplivi ha copiato dalle catene aperte. In entrambi i casi, i tuoi file nella cartella `Documents\Namplivi` vengono conservati. Il tuo accesso a TONE3000 resta salvato sul computer: per cancellarlo, [disconnettiti da TONE3000](#vous-connecter-a-tone3000) prima di disinstallare.

Per un Mac, vedi [Disinstallare Namplivi dal Mac](#desinstaller-namplivi-du-mac).

## Usare Namplivi su Mac {#utiliser-namplivi-sur-mac}

Namplivi funziona allo stesso modo su Mac e su Windows. Questo capitolo raccoglie tutte le differenze.

### Controllare il tuo Mac {#verifier-votre-mac}

Ti servono:

- **Un Mac con chip Apple.** I Mac con processore Intel non sono supportati.
- **macOS 11 o una versione più recente.**
- **Un’interfaccia audio.** Non ha bisogno di un driver ASIO.
- **VoiceOver.**

### Installare Namplivi su Mac {#installer-namplivi-sur-mac}

1. Scarica `Namplivi.dmg` dalla [pagina delle versioni di Namplivi](https://github.com/thyhellcat/namplivi/releases/latest), poi aprilo.
2. Copia Namplivi nella cartella **Applicazioni**.
3. Apri Namplivi da questa cartella, non dall’immagine disco. Questo primo avvio installa anche il plugin.
4. Quando macOS chiede l’accesso al microfono, accetta. La tua chitarra passa da questa autorizzazione, anche con un’interfaccia audio.

Ora segui [Suonare per la prima volta](#jouer-votre-premier-son), con due differenze. Nella configurazione audio, la tua interfaccia si sceglie in __Dispositivo di ingresso__ invece che in __Driver ASIO__. E la scorciatoia che silenzia l’audio in caso di emergenza è <!-- mute-chord-mac -->.

### Usare i tasti del Mac {#utiliser-les-touches-du-mac}

In questo manuale, sostituisci:

- __Ctrl__ con __Comando__.
- __Alt__ con __Opzione__.

Alcune scorciatoie usano il tasto __Control__, perché macOS riserva già la versione con __Comando__:

- Silenziamento di emergenza: <!-- mute-chord-mac -->.
- Scegliere il modello NAM di un blocco: **Control-M**.
- Cambiare scheda: **Control-Tab**.

Altre scorciatoie sono diverse:

- Configurazione audio: <!-- settings-chord-mac -->, come le impostazioni delle altre applicazioni per Mac. Funziona anche **F4**.
- Rifare: **Maiusc-Comando-Z**.
- Eliminare: il tasto di cancellazione, da solo o con __Comando__.
- Centrare il panorama: anche **Maiusc-Comando-Freccia giù**.
- Chiudere una scheda: **Comando-W**.
- Uscire: **Comando-Q**.

L’elenco completo si trova in [Scorciatoie su Mac](#raccourcis-sur-mac).

### Aprire i menu con VoiceOver {#ouvrir-les-menus-avec-voiceover}

I tasti di VoiceOver, indicati con VO, sono per impostazione predefinita **Control-Opzione**.

- **La barra dei menu.** Premi **VO-M**.
- **Il menu contestuale.** Premi **VO-Maiusc-M** su un elemento della catena.

### Usare i tasti funzione {#utiliser-les-touches-de-fonction}

Sulla maggior parte delle tastiere Mac, i tasti da **F1** a **F12** regolano prima di tutto la luminosità o il volume. Tieni premuto il tasto **Fn**, quello con il globo, per usarli in Namplivi: **Fn-F5** avvia l’audio.

Per non dover più tenere premuto **Fn**:

1. Apri **Impostazioni di Sistema**, poi **Tastiera**.
2. Premi **Scorciatoie da tastiera…**, poi scegli **Tasti funzione**.
3. Attiva **Utilizza i tasti F1, F2, ecc. come tasti funzione standard**.

### Configurare l’audio su Mac {#configurer-l-audio-sur-mac}

Nel menu **Namplivi**, scegli __Impostazioni…__. La finestra è quella di Windows, con tre differenze:

- __Dispositivo di ingresso.__ Sostituisce il driver ASIO. Scegli la tua interfaccia audio.
- __Dispositivo di uscita.__ Si imposta da solo sulla tua interfaccia quando la scegli in ingresso. Puoi sceglierne un altro, ma aggiunge ritardo.
- __Pannello del driver…__ Non esiste su Mac.

Le altre impostazioni sono descritte in [Configurare l’audio](#configurer-l-audio).

### Evitare un effetto Larsen con il microfono del Mac {#eviter-un-larsen-avec-le-micro-du-mac}

Quando l’ingresso è il microfono del Mac e l’uscita i suoi altoparlanti, Namplivi chiede conferma prima di avviare l’audio. È probabile un forte effetto Larsen. Collega invece delle cuffie o un’interfaccia audio.

### Mantenere la voce di VoiceOver nelle altre applicazioni {#garder-la-voix-de-voiceover-dans-les-autres-applications}

Quando un’altra applicazione è in primo piano, una voce di sistema può leggere gli annunci di Namplivi al posto di VoiceOver. Per mantenere VoiceOver:

1. Apri **Utility VoiceOver**, poi **Generali**.
2. Spunta **Consenti il controllo di VoiceOver con AppleScript**.
3. Se macOS chiede se Namplivi può controllare VoiceOver, accetta.

### Usare il plugin su Mac {#utiliser-le-plugin-sur-mac}

Namplivi installa due versioni del plugin:

- **Audio Unit.** Per Logic, GarageBand e gli altri software che usano questo formato.
- **VST3.** Per REAPER e gli altri software che usano questo formato.

Il plugin si aggiorna quando apri l’applicazione. Se il tuo software musicale non lo trova, apri Namplivi una volta, poi riavvia il tuo software.

### Trovare i tuoi file su Mac {#trouver-vos-fichiers-sur-mac}

Le tue cartelle sono in `~/Documents/Namplivi`, con gli stessi nomi che hanno su Windows: `Chains`, `Models`, `Impulse responses` e `Presets`.

### Disinstallare Namplivi dal Mac {#desinstaller-namplivi-du-mac}

1. Sposta Namplivi nel Cestino dalla cartella **Applicazioni**. La versione Audio Unit del plugin viene rimossa insieme all’applicazione.
2. Per togliere anche la versione VST3, elimina `~/Library/Audio/Plug-Ins/VST3/Namplivi.vst3`.
3. Per cancellare anche le impostazioni, elimina la cartella `~/Library/Application Support/Namplivi`. Contiene inoltre la copia di sicurezza della tua ultima catena, e i modelli e le risposte all’impulso copiati dalle catene aperte.

Le tue catene e i tuoi modelli restano in `~/Documents/Namplivi`. Il tuo accesso a TONE3000 resta salvato sul Mac: per cancellarlo, [disconnettiti da TONE3000](#vous-connecter-a-tone3000) prima di disinstallare.

## Risolvere un problema {#resoudre-un-probleme}

### Non senti nulla {#vous-n-entendez-rien}

Controlla nell’ordine:

1. **L’audio è attivo.** Premi **Ctrl+I**. Se lo stato indica __silenziato o arrestato__, chiudi la finestra con __Esc__, poi premi **F5**. Questo tasto riattiva l’audio anche dopo un [silenziamento di emergenza](#couper-le-son-en-urgence). Se lo stato dice che Namplivi attende il ritorno del driver o del dispositivo audio, ricollega la tua interfaccia invece di premere **F5**: l’audio torna da solo. Se l’audio non si avvia, il [__Registro__](#relire-les-annonces-dans-le-journal) dice spesso perché.
2. **Il suono esce dalla tua attrezzatura.** Controlla il volume delle cuffie, degli altoparlanti e dell’interfaccia.
3. **L’uscita è quella giusta.** Premi **F4**, poi __Suono di prova__.
4. **La chitarra arriva.** Controlla il volume della chitarra e il cavo, poi [controlla il livello di ingresso](#regler-le-niveau-d-entree). Se non viene misurato nulla, cambia __Canale di ingresso__.
5. **La catena lascia passare il suono.** Guarda __Volume generale__ e il volume di ogni blocco. Anche un noise gate con la soglia troppo alta silenzia la chitarra.

Su un Mac, controlla che Namplivi abbia accesso al microfono. Se lo hai negato, Namplivi lo dice e ti propone __Apri impostazioni__.

### Il plugin resta muto {#le-plugin-reste-muet}

Se Namplivi si è chiuso durante un [silenziamento di emergenza](#couper-le-son-en-urgence), il plugin può restare silenziato. Premi __Modifica in Namplivi__ nella finestra del plugin. Se l’audio non torna, premi **Ctrl+Maiusc+Spazio**.

### Senti la tua chitarra due volte {#vous-entendez-votre-guitare-deux-fois}

Forse la tua interfaccia invia alle cuffie anche il suono diretto della chitarra. Cerca sull’interfaccia o nel suo software un’impostazione di monitoraggio diretto, spesso chiamata Direct Monitor, e disattivala.

### L’audio gracchia {#le-son-craque}

Il computer non fa in tempo a calcolare tutto. Prova nell’ordine:

1. Aumenta [__Periodo richiesto in campioni__](#reduire-la-latence-le-retard-entre-vos-doigts-et-le-son).
2. Metti [__Sovracampionamento dei modelli NAM__](#reduire-les-sons-parasites-d-une-forte-distorsion) su __No__.
3. Chiudi le altre applicazioni.
4. Premi **Ctrl+I** per trovare il blocco più pesante. Disattivalo per controllare che l’audio migliori, poi eliminalo o [scegli una dimensione del modello più piccola](#choisir-la-taille-d-un-modele).

### Namplivi annuncia un guasto audio {#namplivi-annonce-un-defaut-audio}

Namplivi ha incontrato un errore e ha silenziato l’uscita. Premi **F5** per riattivare l’audio. Se il guasto si ripresenta, disattiva i tuoi blocchi uno alla volta per trovare quello che lo provoca, poi [segnala il problema](#signaler-un-probleme).

### Il suono è distorto {#le-son-est-deforme}

- **In ingresso.** [Controlla il livello di ingresso](#regler-le-niveau-d-entree) e abbassa il guadagno dell’interfaccia se ti viene chiesto.
- **In uscita.** [Correggi la saturazione in uscita](#corriger-une-saturation-en-sortie).
- **In un amplificatore.** Abbassa il suo __Guadagno di ingresso__. Se il suono è soprattutto duro e ronzante, [aggiungi una cassa](#ajouter-un-baffle).

### Senti un ritardo mentre suoni {#vous-sentez-un-retard-en-jouant}

- [Riduci la latenza](#reduire-la-latence-le-retard-entre-vos-doigts-et-le-son).
- Ascolta dalle uscite della tua interfaccia piuttosto che con cuffie senza fili.
- Se usi un [pitch shifter](#pitch-shifter), togli la spunta da __Allinea l’attacco per il riascolto__.

### C’è rumore quando non suoni {#il-y-a-du-bruit-quand-vous-ne-jouez-pas}

Aggiungi un [noise gate](#noise-gate) all’inizio della catena. Abbassa anche il guadagno dell’amplificatore, che fa salire il rumore.

### La tua interfaccia audio non è nell’elenco {#votre-interface-audio-n-est-pas-dans-la-liste}

1. Controlla che sia collegata e accesa.
2. Su Windows, installa il driver ASIO del suo produttore.
3. Nella configurazione audio, premi __Aggiorna dispositivi__.

Se è nell’elenco ma non si avvia, chiudi le altre applicazioni che la usano.

### Un modello non si carica {#un-modele-ne-se-charge-pas}

- **Indica un’altra frequenza.** Namplivi riproduce solo modelli fatti per 48000 Hz. Cerca un’altra versione dello stesso suono.
- **Il file è illeggibile.** I dettagli nella finestra Esplora modelli spiegano perché. Scaricalo di nuovo.

### Una catena non si apre {#une-chaine-ne-s-ouvre-pas}

Namplivi ti dice perché e lascia aperta la tua catena.

- **Viene da una versione più recente.** [Aggiorna Namplivi](#mettre-a-jour-namplivi).
- **Il file è danneggiato.** Prova la sua copia `.bak`, come spiega [Salvare e condividere una catena](#enregistrer-et-partager-une-chaine).
- **Un modello non dice la sua frequenza.** Accetta di riprodurlo a 48000 Hz. Senza il tuo consenso, la catena non si apre.

### La tua catena è troppo lunga {#votre-chaine-est-trop-longue}

Namplivi può riprodurre al massimo 32 elementi, contando i blocchi, le sezioni e i percorsi. Elimina i blocchi che non usi.

Una catena può contenere al massimo otto risposte all’impulso, comprese quelle dei blocchi disattivati.

### Il plugin non si collega a Namplivi {#le-plugin-ne-se-relie-pas-a-namplivi}

L’applicazione e il plugin devono avere la stessa versione. Chiudi il tuo software musicale, [aggiorna Namplivi](#mettre-a-jour-namplivi), poi riapri il tuo software. Se non basta, reinstalla Namplivi con il software musicale chiuso.

### TONE3000 non risponde {#tone3000-ne-repond-pas}

Controlla la tua connessione a Internet e l’ora del computer. Se la sessione è scaduta, [accedi di nuovo a TONE3000](#vous-connecter-a-tone3000). Se TONE3000 riceve troppe richieste, aspetta un minuto.

### Una scorciatoia non fa nulla {#un-raccourci-ne-fait-rien}

- **Il comando non agisce in quel punto.** Ascolta il motivo che ti dice Namplivi, poi seleziona l’elemento giusto.
- **Sei in un campo di ricerca.** Nelle finestre per sfogliare i file e nella finestra TONE3000, i tasti del volume generale e dell’uscita scrivono il loro carattere nel campo. Vai all’elenco, poi riprova.
- **Un’altra applicazione usa la scorciatoia del silenziamento di emergenza.** Il [__Registro__](#relire-les-annonces-dans-le-journal) lo indica. Scegli allora __Silenziamento di emergenza__ nel menu __Audio__, o chiudi l’altra applicazione.

## I tasti che dipendono dalla tua tastiera {#les-touches-qui-dependent-de-votre-clavier}

Quattro comandi usano tasti il cui carattere cambia a seconda della tastiera. Su una tastiera italiana, sono a destra di **P** e di **Ò**.

Su una tastiera italiana per PC:

- __Abbassa il volume generale__: u accentata (`ù`)
- __Alza il volume generale__: segno più (`+`)
- __Correggi la saturazione in uscita__: e accentata (`è`)
- __Controlla il livello di uscita__: a accentata (`à`)

Su una tastiera francese per PC:

- __Abbassa il volume generale__: simbolo dell’asterisco (`*`)
- __Alza il volume generale__: simbolo del dollaro (`$`)
- __Correggi la saturazione in uscita__: accento circonflesso (`^`)
- __Controlla il livello di uscita__: u accentata (`ù`)

Su una tastiera Apple francese o belga:

- __Abbassa il volume generale__: accento grave (`` ` ``)
- __Alza il volume generale__: simbolo del dollaro (`$`)
- __Correggi la saturazione in uscita__: accento circonflesso (`^`)
- __Controlla il livello di uscita__: u accentata (`ù`)

Su una tastiera americana:

- __Abbassa il volume generale__: barra rovesciata (`\`)
- __Alza il volume generale__: parentesi quadra chiusa (`]`)
- __Correggi la saturazione in uscita__: parentesi quadra aperta (`[`)
- __Controlla il livello di uscita__: virgoletta dritta (`'`)

Su un’altra tastiera, sono i tasti nella stessa posizione. Namplivi ti dice quali sono sulla tua: premi **F1** su __Volume generale__.

## Scorciatoie su Windows {#raccourcis-sous-windows}

Queste tabelle seguono l’ordine dei menu. Contengono solo i comandi che hanno una scorciatoia. I tasti del volume generale e dell’uscita cambiano a seconda della tastiera: vedi [I tasti che dipendono dalla tua tastiera](#les-touches-qui-dependent-de-votre-clavier).

<!-- shortcuts-windows -->

## Scorciatoie su Mac {#raccourcis-sur-mac}

Quando un comando ha più scorciatoie, una barra obliqua le separa. Anche qui, [i tasti del volume generale e dell’uscita](#les-touches-qui-dependent-de-votre-clavier) cambiano a seconda della tastiera.

<!-- shortcuts-mac -->

## Glossario {#lexique}

- **ASIO.** Una tecnologia che collega un’interfaccia audio a Windows con poco ritardo.
- **Cassa.** Il mobile con l’altoparlante di un amplificatore. Vedi [Aggiungere una cassa](#ajouter-un-baffle).
- **Blocco.** Un amplificatore o un effetto della tua catena. Vedi [Costruire la tua catena](#construire-votre-chaine).
- **Cent.** Un centesimo di semitono. Vedi [Accordare una corda](#accorder-une-corde).
- **Catena.** La sequenza dei tuoi blocchi, nell’ordine in cui il suono li attraversa.
- **Bypass.** Disattivare un blocco: il suono lo attraversa senza cambiare. Vedi [Disattivare un blocco](#desactiver-un-bloc).
- **Decibel (dB).** L’unità del livello di un suono. Vedi [Leggere le unità](#lire-les-unites).
- **Guadagno.** Di quanto un segnale è alzato o abbassato. All’ingresso di un amplificatore, più guadagno dà più saturazione.
- **Interfaccia audio.** L’apparecchio che collega la chitarra al computer.
- **Latenza.** Il ritardo tra la corda e il suono. Vedi [Ridurre la latenza](#reduire-la-latence-le-retard-entre-vos-doigts-et-le-son).
- **Software musicale.** Un programma per registrare e mixare, come REAPER.
- **Modello NAM.** Un file che riproduce un amplificatore o un pedale. Vedi [Suonare un amplificatore con un blocco NAM](#jouer-un-ampli-avec-un-bloc-nam).
- **Scheda locale.** La scheda della catena che suoni in Namplivi, senza software musicale.
- **Plugin.** La versione di Namplivi che si aggiunge a una traccia. Vedi [Usare il plugin in un software musicale](#utiliser-le-plugin-dans-un-logiciel-de-musique).
- **Preset.** Impostazioni già pronte per un blocco.
- **Risposta all’impulso.** L’impronta sonora di una cassa, di una stanza o di un apparecchio.
- **Saturazione.** La deformazione di un suono troppo forte. In un amplificatore è voluta. All’ingresso o all’uscita del computer è da evitare.
- **Sezione parallela.** Un gruppo di percorsi che suonano insieme. Vedi [Suonare più suoni in parallelo](#jouer-plusieurs-sons-en-parallele).
- **Sovracampionamento.** Un calcolo più fine dei modelli. Vedi [Ridurre i suoni parassiti di una forte distorsione](#reduire-les-sons-parasites-d-une-forte-distorsion).
- **Percorso.** Uno dei rami di una sezione parallela.
