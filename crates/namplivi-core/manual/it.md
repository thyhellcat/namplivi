# Manuale di Namplivi

Namplivi è una pedaliera per chitarra basata su Neural Amp Modeler. Si comanda interamente dalla tastiera, con uno screen reader. L'ultimo capitolo riporta tutte le scorciatoie.

## Prima di iniziare

Namplivi richiede Windows 11 a 64 bit, su un processore che supporta le istruzioni AVX2, un driver ASIO e uno screen reader. Windows 10 dovrebbe funzionare, ma non è stato provato. Il programma di installazione si scarica dalla [pagina delle versioni](https://github.com/thyhellcat/namplivi/releases/latest). Su Mac, scarica dalla stessa pagina l'immagine disco Namplivi.dmg, trascina Namplivi nella cartella Applicazioni, poi aprilo una volta; il capitolo «Namplivi su Mac» dice cosa richiede.

## Il silenziamento di emergenza

Un innesco, o un modello molto più forte del precedente, può uscire molto forte in una cuffia o negli altoparlanti.

Ctrl+Maiusc+Spazio silenzia subito l'audio, senza dissolvenza, anche quando Namplivi non ha il focus. Il silenziamento vale per la scheda locale e per ogni istanza del plugin collegata all'applicazione. Su Mac, il silenziamento è <!-- mute-chord-mac -->.

Una nuova pressione riporta l'audio. Per 1,5 secondi dopo l'ultima pressione, una pressione silenzia soltanto: la ripetizione del tasto non riporta l'audio per errore. Anche F5 riporta l'audio.

Su Mac, da un'altra applicazione, il silenziamento di emergenza può essere annunciato da una voce di sistema invece che da VoiceOver. Perché sia VoiceOver ad annunciarlo, apri Utility VoiceOver, Generali, e seleziona «Consenti il controllo di VoiceOver con AppleScript».

## Primo suono

1. Avvia Namplivi.
2. Al primo avvio, la configurazione audio si apre da sola, già compilata. Controlla il driver ASIO (su Mac, il dispositivo di ingresso), il canale di ingresso della tua chitarra e il dispositivo di uscita, poi scegli «Applica»: l'audio si avvia. Se l'hai chiusa senza applicarla, F5 la riapre; F4 la apre in qualsiasi momento. Un breve messaggio di benvenuto dice poi l'essenziale; Guida, Messaggio di benvenuto lo mostra di nuovo.
3. Suona: la catena di esempio Queen of Clean è già aperta.
4. Per un altro suono, Ctrl+M su un blocco NAM apre la finestra Esplora modelli NAM. Scegli un modello, poi «Carica». Ctrl+B aggiunge un blocco.
5. F5 arresta l'audio. Una nuova pressione di F5 lo riavvia.

Se non esce nulla, Ctrl+I mostra lo stato dell'audio.

Per regolare il guadagno della tua interfaccia audio, scegli Audio, Controlla il livello di ingresso, o il pulsante con lo stesso nome nelle impostazioni globali, mentre il suono è in funzione. Namplivi dice «Suona forte», ascolta alcuni secondi senza contare i silenzi, poi dice se l'ingresso satura prima di Namplivi, o se è troppo alto, corretto o troppo basso, e di quanto il suo picco è sotto la saturazione. Non cambia nessuna impostazione. Esc ferma l'ascolto.

## Orientarsi

### La finestra

La finestra principale contiene l'albero della catena, il riquadro delle impostazioni dell'elemento selezionato, il pulsante «Guida alla tastiera», le schede e le impostazioni globali, sopra l'albero. Tab e Maiusc+Tab passano dall'uno all'altro: dall'albero, Maiusc+Tab raggiunge le impostazioni globali. Invio su un blocco porta alle sue impostazioni, Esc riporta al blocco.

Le impostazioni globali sono, nell'ordine di Tab, i pulsanti «Controlla il livello di ingresso», «Accordatore», «Stato dell'audio e del modello» e «Misuratore numerico NAM», l'elenco «Modalità di ingresso», solo nella scheda di una traccia, poi il volume generale. Ogni pulsante fa ciò che fa il suo comando nei menu. Su Windows la scorciatoia è nel suo nome, come «Accordatore (Ctrl+T)»; su Mac, VoiceOver la dice dopo il nome. Quando il comando non può agire, per esempio il misuratore numerico senza un blocco NAM selezionato, il pulsante non è disponibile, e premendolo ne viene detto il motivo.

Il volume generale, nelle impostazioni globali, agisce su tutta la catena, dopo il suo ultimo blocco, da -60 a +24 dB, 0 all'inizio. Abbassandolo, cessa la saturazione dell'uscita. Non cambia l'accordatore. Digitalo nel suo campo, o spostalo di 1 dB da qualsiasi punto della finestra: su una tastiera italiana, il tasto della u accentata (ù) lo abbassa e il tasto più (+) lo alza; su una tastiera americana, sono la barra rovesciata (\\) e la parentesi quadra chiusa (]). Questi due tasti sono riconosciuti dalla loro posizione: su un'altra tastiera, sono i tasti nella stessa posizione, e l'aiuto li nomina come fa quella tastiera. Si salva con la catena, e Ctrl+Z, Comando+Z su un Mac, lo annulla. Nella scheda di una traccia viene prima del volume di uscita del plugin, che Namplivi non cambia.

Quando l'uscita satura, un tasto la corregge: su una tastiera italiana, il tasto della e accentata (è); su una tastiera americana, la parentesi quadra aperta ([); su un'altra tastiera, è il tasto nella stessa posizione, e l'aiuto lo nomina come fa quella tastiera. Namplivi non abbassa mai il volume da solo: il tasto, o Audio, Correggi la saturazione in uscita, abbassa il volume generale della scheda mostrata di quanto l'uscita è andata oltre dall'ultima correzione, dall'ultimo controllo del livello di uscita o dall'ultima modifica della catena, più 1 dB, e dice di quanto. Se nulla ha saturato, nulla cambia e Namplivi lo dice. Le stesse note non saturano più; alza il volume delle cuffie o degli altoparlanti per recuperare il volume perso. Ctrl+Z, Comando+Z su un Mac, lo annulla. In un campo di testo, questo tasto scrive il suo carattere. Namplivi nomina questo tasto solo quando funziona in quel momento: con Namplivi in primo piano, sulla scheda che satura.

Per conoscere il margine dell'uscita, premi il tasto che lo controlla, mentre il suono è in funzione: su una tastiera italiana, il tasto della a accentata (à); su una tastiera americana, la virgoletta dritta ('); su un'altra tastiera, è il tasto nella stessa posizione, e l'aiuto lo nomina come fa quella tastiera. Audio, Controlla il livello di uscita fa lo stesso. Namplivi dice «Suona forte», ascolta alcuni secondi, poi dice di quanto il picco è sotto la saturazione, o di quanto satura l'uscita e quale tasto la corregge. Non cambia il volume. Dopo una saturazione, il tasto che corregge abbassa il volume di quanto è stato detto, più 1 dB. Esc ferma l'ascolto. In un campo di testo, questo tasto scrive il suo carattere.

Alt apre la barra dei menu. Il tasto Applicazioni o Maiusc+F10 apre il menu contestuale dell'elemento selezionato, con tre sottomenu: Blocco, Modifica e Catena.

Un comando che non può agire dove ti trovi è disattivato nei menu. La sua scorciatoia dice perché si rifiuta.

### L'albero della catena

La catena è un albero. I blocchi sono al primo livello, e il suono li attraversa dall'alto in basso. Le frecce percorrono la catena; Freccia destra e Freccia sinistra aprono e chiudono una sezione parallela.

Ogni blocco ha una casella di controllo: selezionata, il blocco suona; deselezionata, lascia passare il suono senza cambiarlo. Spazio seleziona o deseleziona. Anche le sezioni e i percorsi hanno la loro casella.

### F1

F1 funziona ovunque: nella finestra principale e in ogni finestra di dialogo.

Una pressione legge la guida dell'elemento che ha il focus: per un blocco, il suo tipo e le sue scorciatoie; per un'impostazione, i suoi limiti, la sua unità e i tasti che la cambiano; per un pulsante, ciò che fa.

Due pressioni rapide aprono questa guida in una finestra, seguita dall'elenco di tutti i comandi, con le loro scorciatoie e se sono disponibili dove ti trovi. Esc chiude la finestra.

Ctrl+F1 apre questo manuale nel tuo browser web, dalla finestra principale e da ogni finestra di dialogo.

### La palette di ricerca

Ctrl+Maiusc+P, o Guida, Palette di ricerca, apre la palette di ricerca. Digita qualche parola: trova i comandi il cui nome o la cui guida la contiene. Tutte le parole devono essere trovate; maiuscole e accenti non contano. Freccia giù o Tab porta ai risultati, Invio esegue il comando scelto, F1 legge la sua guida, Esc chiude la palette.

Un primo carattere cambia ciò che cerca:

- `@`: un blocco della catena, che la palette seleziona;
- `#`: un'impostazione del blocco selezionato, su cui la palette mette il focus;
- `?`: la guida di un comando, senza eseguirlo;
- `>`, o niente: i comandi.

### Gli annunci e il Registro

Al livello Minimo, quello iniziale, Namplivi annuncia gli errori, gli incidenti audio, il silenziamento di emergenza e il motivo per cui un comando rifiuta di agire. Il livello Normale annuncia anche il modello o la risposta all'impulso scelti, l'apertura e il salvataggio di una catena, l'annullamento e il ripristino, l'avvio e l'arresto dell'audio. Il sottomenu Opzioni, Livello degli annunci sceglie il livello. A entrambi i livelli, Namplivi dice quando l'ingresso o l'uscita della scheda locale o di un'istanza collegata satura, con il nome della scheda. Per l'ingresso, lo dice al massimo una volta ogni cinque secondi. Per l'uscita, dice di quanto e nomina il tasto che corregge quando funziona in quel momento, poi lo ripete solo se l'eccesso supera di almeno 1 dB l'ultimo numero detto, o se è il primo dopo una correzione o una modifica della catena. Opzioni, Annuncia le saturazioni fa tacere questo annuncio; il Registro lo conserva. Fa tacere anche il plugin non collegato a nessuna applicazione.

Ctrl+J, o Guida, Registro, apre il Registro: l'elenco degli ultimi 500 eventi dall'avvio di Namplivi. Invio apre il testo di un evento. Esc riporta dove eri.

## Costruire una catena

### Aggiungere un blocco

Ctrl+B apre la finestra di dialogo «Aggiungi un blocco». Scegli il tipo, se vuoi uno dei preset forniti di quel tipo nell'elenco «Preset», poi il nome, che segue il tipo, poi il preset scelto, finché non lo cambi. Il blocco arriva dopo l'elemento selezionato, alla fine del percorso selezionato, o alla fine della catena se non è selezionato nulla.

Un blocco NAM apre poi la finestra Esplora modelli NAM, dove il blocco, ancora vuoto, si sente dove arriverà. Il blocco viene aggiunto con il modello che carichi, con il nome del file se hai tenuto il nome proposto. Esc non aggiunge nulla. Lo stesso vale per un blocco NAM aggiunto in parallelo.

Ogni effetto ha anche la sua scorciatoia diretta, che apre la stessa finestra di dialogo con il tipo già scelto: Ctrl+Maiusc+O per un boost, Ctrl+Maiusc+D per un delay, Ctrl+Maiusc+R per un riverbero, Ctrl+Maiusc+M per una modulazione, Ctrl+Maiusc+C per un compressore, Ctrl+Maiusc+G per un noise gate, Ctrl+Maiusc+E per un equalizzatore. «Aggiungi una convoluzione…», nel menu Catena, apre direttamente la finestra Esplora risposte all'impulso. «Aggiungi un allargatore stereo…», «Aggiungi un pitch shifter…» e «Aggiungi un armonizzatore…», nello stesso menu, non hanno scorciatoia.

### Rinominare e spostare

F2 rinomina l'elemento selezionato. Due elementi vicini non possono avere lo stesso nome. Quando un nome è già in uso, l'aggiunta, l'incolla e la duplicazione di un percorso aggiungono «(2)», «(3)».

Alt+Freccia su e Alt+Freccia giù spostano l'elemento prima o dopo il suo vicino. All'estremità, Namplivi dice che non va oltre.

### Eliminare, copiare, incollare

Canc elimina l'elemento selezionato, senza chiedere: Ctrl+Z lo ripristina. Il focus va all'elemento successivo, altrimenti al precedente, altrimenti al genitore.

Ctrl+X taglia, Ctrl+C copia, Ctrl+V incolla. Questi appunti sono quelli della catena, non quelli del sistema.

Con il focus su un percorso, questi tasti agiscono sul percorso, con i suoi blocchi e le sue impostazioni. Un percorso copiato si incolla dopo il percorso selezionato, e in nessun altro punto. Alt+Freccia su e Alt+Freccia giù spostano un percorso all'interno della sua sezione; per portarlo in un'altra sezione, taglialo e incollalo lì. Una sezione si incolla solo al primo livello.

### Annullare e rifare

Ctrl+Z annulla, Ctrl+Y rifà. Ogni modifica della catena e ogni cambio di impostazione è un passo. Un tasto tenuto premuto fa un solo passo. Ogni scheda ha la sua cronologia.

## I modelli NAM

Un modello NAM è un file `.nam` che riproduce il suono di un amplificatore o di un pedale reali.

Namplivi comprende sette modelli di amplificatore, nella sottocartella `examples` di `Documents\Namplivi\Models` (`~/Documents/Namplivi/Models` su Mac). L'impostazione Modello di un blocco che ne usa uno propone gli altri. A ogni avvio, Namplivi rimette a posto quelli che mancano o sono cambiati; non tocca nessuno dei tuoi file.

### Scegliere un modello

Ctrl+M, su un blocco NAM, apre la finestra Esplora modelli NAM. Mostra i modelli della cartella e delle sue sottocartelle. Si apre nell'ultima cartella letta, altrimenti nella cartella dei modelli. Il focus è sull'elenco, sul modello del blocco se è presente, altrimenti sul primo. Se la lettura di una cartella richiede tempo, viene annunciato.

La finestra contiene, in ordine:

- la cartella, che puoi digitare e confermare con Invio, e i pulsanti «Scegli una cartella…» e «Aggiorna»;
- la ricerca, che cerca tutte le parole digitate nei nomi dei file e delle cartelle e nei dettagli dei modelli, senza tenere conto di maiuscole né accenti;
- l'albero delle cartelle del computer, a partire dai suoi dischi, per scegliere la cartella senza digitarla: le frecce non leggono nulla; uscire dall'albero su un'altra cartella la legge, e Invio la legge e va all'elenco. Un disco intero viene letto solo con Invio;
- l'elenco dei modelli, in cui «/» separa le cartelle;
- i dettagli del modello selezionato: il suo nome, il suo autore, la sua architettura, la frequenza attesa, i livelli che dichiara. Ciò che il file non dice è «Sconosciuto»;
- la dimensione da caricare, solo per un modello che ne propone diverse; la più potente è scelta in anticipo;
- le caselle «Preascolto» e «Ascolta da solo»;
- i pulsanti «Apri un file…», «Carica» e «Annulla».

Ctrl+L va alla cartella, Ctrl+F alla ricerca, Ctrl+R rilegge la cartella. Freccia giù, dalla ricerca, porta all'elenco. Le frecce percorrono i modelli senza caricarli. Invio o «Carica» carica il modello selezionato, Esc chiude la finestra senza cambiare nulla.

Ctrl+M su un blocco Boost lo trasforma in un blocco NAM, che mantiene il suo guadagno.

### Il preascolto

«Preascolto» è selezionata all'inizio: il modello selezionato nell'elenco suona subito al posto di quello del blocco. «Ascolta da solo» fa suonare il blocco senza il resto della catena. Namplivi ricorda queste due scelte. Un preascolto non entra né nell'annullamento né nella catena salvata.

### La frequenza di un modello

La catena funziona a 48 kHz. Un modello che dichiara un'altra frequenza viene rifiutato.

Un modello che non dichiara la sua frequenza chiede il tuo consenso prima di essere caricato a 48 kHz. Namplivi ricorda il tuo consenso per quel file. Nella finestra Esplora, il preascolto lo riproduce senza chiedere; è il caricamento che chiede.

### Grezzo o Normalizzato

L'impostazione «Modalità di uscita NAM» di un blocco NAM ha due valori. Grezzo riproduce il modello al livello a cui è stato registrato. Normalizzato porta il suo volume percepito a un livello comune, per confrontare i modelli.

Quando carichi un modello, il blocco parte in Grezzo se il file del modello dice che è un pedale, in Normalizzato negli altri casi. Una volta scelto Grezzo o Normalizzato a mano su quel blocco, il blocco mantiene quella modalità con qualsiasi modello carichi dopo. Normalizzato funziona anche con un modello che non dichiara il suo volume percepito: Namplivi lo misura riproducendo una registrazione di chitarra attraverso il modello. Non è disponibile quando il blocco non ha un modello, quando la misura non riesce, o quando la correzione supererebbe 60 dB.

### Un pedale prima dell'amplificatore

Un modello di pedale parte da solo in Grezzo: in Normalizzato, il suo livello di uscita cambierebbe, e l'amplificatore che lo segue non verrebbe più pilotato come dal pedale vero. Non tutti i file dicono quale attrezzatura catturano: se un pedale parte in Normalizzato, passa il suo blocco a Grezzo. I dettagli del browser dei modelli indicano il tipo di attrezzatura.

## Le risposte all'impulso

Una risposta all'impulso è un file WAV che dà al suono il colore di una cassa o di una stanza.

Ctrl+R, su un blocco NAM, apre la finestra Esplora risposte all'impulso. Si percorre come quella dei modelli. La risposta scelta suona dopo il modello del blocco: di solito è una cassa. «Ascolta da solo» fa sentire la risposta dietro il modello del blocco, senza il resto della catena; è disattivata quando nessun modello è caricato prima della risposta.

Ctrl+R di nuovo sullo stesso blocco sostituisce la sua risposta; Ctrl+Z rimette la precedente. Ctrl+Maiusc+I toglie la risposta da un blocco NAM.

Un blocco Convoluzione riproduce solo una risposta all'impulso, per esempio una stanza o un riverbero. «Aggiungi una convoluzione…», nel menu Catena, apre la finestra Esplora, poi aggiunge il blocco con il nome del file. Ctrl+R sostituisce la sua risposta; ne mantiene sempre una. Il suo Mix parte dal 100% per una cassa e dal 25% per una stanza: Namplivi riconosce una cassa dal fatto che quasi tutta la sua energia arriva nei primi 100 millisecondi.

Namplivi accetta file WAV PCM a 16, 24 o 32 bit o in virgola mobile a 32 bit, mono o stereo, da 8 a 192 kHz, di 32 MiB al massimo e di 20 secondi al massimo una volta tolto il silenzio finale.

## Le impostazioni dei blocchi

### Cambiare un'impostazione

Il riquadro delle impostazioni mostra un campo per ogni numero, una casella per ogni interruttore e un elenco per ogni scelta.

In un campo, Freccia su e Freccia giù cambiano il valore di un passo piccolo, PagSu e PagGiù di un passo grande. Puoi anche digitare un valore, con l'unità facoltativa, poi Invio. Spazio seleziona una casella. Alt+Freccia giù apre un elenco. Esc riporta al blocco.

Un'impostazione che non agisce nella modalità scelta è disattivata e mantiene il suo valore.

Dopo l'ultima impostazione, il pulsante «Ripristina le impostazioni» rimette i valori del preset scelto nell'elenco Preset del blocco, oppure, su Personalizzato e per un blocco senza quell'elenco, i valori con cui il blocco parte: 0 dB su ogni banda di un equalizzatore, per esempio. Il nome del blocco, il suo modello o la sua risposta all'impulso e la sua casella non cambiano, e Ctrl+Z restituisce le impostazioni. Lo stesso comando è nel menu Blocco, nel menu contestuale del blocco e nella palette di ricerca; non è disponibile quando le impostazioni sono già quelle che rimetterebbe. Su un armonizzatore la cui tonica, scala, diapason o nota più grave non è più al valore di partenza, il comando chiede prima se ripristinare anche queste impostazioni del brano: Sì le ripristina con le altre, No, la scelta predefinita, le conserva, e Annulla o Esc non cambia nulla.

### Le impostazioni compatte

Le impostazioni compatte mostrano le impostazioni del blocco su una sola riga, al posto del riquadro. Ctrl+E, o la casella «Impostazioni compatte» del menu Opzioni, passa da una vista all'altra per tutta l'applicazione.

Tab, dalla catena, porta alla riga. Freccia sinistra e Freccia destra scelgono l'impostazione. Freccia su e Freccia giù cambiano il valore di un passo piccolo, PagSu e PagGiù di un passo grande, Home e Fine lo portano ai suoi limiti. Su un numero, Invio apre un campo per digitare il valore. Digitare una cifra, il segno meno o il separatore decimale lo apre anche, con quel carattere già scritto. Esc riporta al blocco. Tab, dalla riga, porta al pulsante «Ripristina le impostazioni».

### Il blocco NAM

- Guadagno di ingresso: la forza con cui il segnale pilota il modello; più guadagno dà più saturazione.
- Volume di uscita: il livello del blocco dopo il modello e la sua risposta all'impulso, per accordarlo agli altri blocchi.
- Bassi, Medi, Alti: l'equalizzatore del blocco, sempre attivo e senza casella. A 5, lasciano il suono così com'è.
- Modello, quando il blocco ne ha uno: i modelli della stessa cartella, in ordine alfabetico. Sceglierne uno lo carica subito, e Ctrl+Z restituisce il precedente. È il modo più rapido per confrontare le catture di un tone.
- Modalità di uscita NAM: Grezzo o Normalizzato.
- Mix ingresso / modello: quanto del suono che entra nel blocco, com'è prima del guadagno di ingresso, si sente accanto a quello del modello. Al 100 %, il valore iniziale, il modello suona da solo; al 50 %, entrambi suonano per intero; allo 0 %, il blocco restituisce il suo ingresso invariato.

### Boost

- Preset: Boost pulito, Boost di alti o Boost di medi impostano in una volta il tipo e il guadagno; cambiarne uno lo riporta a Personalizzato.
- Tipo: Pulito alza solo il livello; Alti taglia i bassi e Medi accentua i medi, entrambi saturando dolcemente.
- Guadagno di ingresso: di quanto il boost alza il livello, per spingere ciò che lo segue.

### Delay

- Modalità: Normale lascia il suono dov'è; Ping-pong manda gli echi da un lato all'altro; Sfasamento ritarda un lato un po' più dell'altro.
- Tempo: il tempo tra una nota e la sua eco.
- Feedback: la parte di ogni eco che ritorna come nuova eco; più è grande, più le ripetizioni durano.
- Mix: l'equilibrio tra il suono originale e gli echi.
- Larghezza, in Ping-pong e in Sfasamento: la separazione degli echi tra i due lati.
- Primo eco a destra, in Ping-pong: gli echi partono da destra.
- Scarto, in Sfasamento: di quanto l'eco di un lato arriva dopo quella dell'altro; poco allarga l'eco, di più la sdoppia.
- Destra in anticipo, in Sfasamento: l'eco di destra arriva per prima.
- Preset: imposta in una volta modalità, tempo, feedback ed equalizzatore per un suono noto, come Slapback o Eco a nastro; cambiarne uno lo riporta a Personalizzato.
- Sincronizza all'andamento: il tempo diventa un valore di nota, scelto in Valore di nota. In un software musicale il plugin segue il suo andamento; altrove il delay segue il proprio Andamento.
- Taglio basso e taglio alto delle ripetizioni: tolgono bassi e alti dagli echi, un po' di più a ogni ripetizione, come un nastro o un delay analogico.
- Shelf basso, banda media e shelf alto: alzano o abbassano bassi, medi e alti degli echi, ciascuno con la sua frequenza; la banda media ha anche la sua larghezza (Q). A 0 dB una banda è spenta.
- Un modello NAM su un delay: Ctrl+M, la stessa scorciatoia di un blocco NAM, mette un modello nel loop del delay. Il primo eco e ogni ripetizione lo attraversano, come una macchina a nastro o un circuito analogico; il suono originale mai, e un delay in bypass non suona alcun modello. «Rimuovi il modello di loop del delay», nel menu Blocco, lo toglie.
- Spinta e livello del modello di loop: quanto gli echi spingono il modello, poi il loro livello dopo di esso. Il modello restituisce gli echi al livello di ciò che vi entra, seguito mentre suona: non sono mai più forti della tua chitarra.

Con un modello di loop, il tempo più breve è un blocco audio.

### Riverbero

- Preset: imposta in una volta tipo, decadimento, smorzamento, mix e larghezza per un suono noto, come Stanza piccola o Molla surf; cambiarne uno lo riporta a Personalizzato.
- Tipo: Digitale, Stanza, Piastra, Molla o Sala da concerto.
- Decadimento: la durata del riverbero.
- Smorzamento delle alte frequenze: più è forte, più il riverbero suona scuro.
- Mix: l'equilibrio tra il suono originale e il riverbero.
- Larghezza: l'estensione del riverbero a sinistra e a destra; il suono originale non si sposta.

### Modulazione

Ctrl+Maiusc+M ne aggiunge una. Il suo tipo sceglie l’effetto; le impostazioni che non usa restano non disponibili e mantengono il loro valore. I due chorus, il flanger e il vibrato imitano una linea di ritardo analogica, con il suo compander, la sua banda limitata e il suo fruscio; il phaser imita una catena di stadi passa-tutto; i tremolo imitano una lampada e una fotoresistenza (ottico), uno stadio di potenza la cui polarizzazione oscilla (polarizzazione), o un crossover i cui bassi e acuti oscillano l’uno contro l’altro (armonico). I due chorus suonano sempre in stereo.

- Preset: Chorus lento, Phaser lento o Tremolo da amplificatore impostano in una volta il tipo e tutte le impostazioni tranne la larghezza; cambiarne una lo riporta a Personalizzato.
- Tipo: Chorus, Chorus a tre voci, Flanger, Phaser, Vibrato, Tremolo ottico, Tremolo a polarizzazione o Tremolo armonico.
- Velocità: la velocità dell’oscillazione dell’effetto, in hertz.
- Profondità: l’ampiezza dell’oscillazione; a 0 resta fermo.
- Mix, per i due chorus, il flanger e il phaser: l’equilibrio tra il suono originale e quello dell’effetto.
- Feedback, per flanger e phaser: quanto del suono dell’effetto rientra in esso; sotto 0 rientra invertito.
- Manual, per il flanger: il suo ritardo al centro dell’oscillazione.
- Stadi, per il phaser: 4, 6, 8 o 12.
- Larghezza, per i due chorus: la distanza tra le voci a sinistra e a destra.
- Età: l’usura del circuito, più scuro, più rumoroso e più instabile man mano che sale; a 0 è pulito.
- Drive: quanto forte il suono spinge il circuito a saturare, a un livello simile.
- Compander, per i due chorus, il flanger e il vibrato: quanto il circuito comprime il suono prima del suo ritardo e lo espande dopo, perché l’effetto respiri con l’esecuzione.

### Compressore

Il Tipo sceglie tra un compressore Pedale, con pochi controlli semplici, e un compressore Studio. Ogni tipo mantiene i suoi valori quando passi all'altro.

- Preset: imposta in una volta il tipo e le sue impostazioni. Leggero, Sustain, Squash, Limiter e Basso stabile sono del tipo Studio e non toccano il suo mix; Ritmica uniforme e Sustain lungo sono del tipo Pedale. L'altro tipo riprende i suoi valori predefiniti. Cambiare una di queste impostazioni, o il tipo, lo riporta a Personalizzato.

In Pedale:

- Sustain: quanto il compressore uniforma il livello e sostiene le note.
- Attacco: Veloce afferra l'inizio di ogni nota; Lento lascia passare l'attacco del plettro.
- Mix: l'equilibrio tra il suono originale e il suono compresso.
- Livello: il livello di uscita, per compensare ciò che la compressione toglie.

In Studio:

- Soglia: il livello sopra il quale il compressore abbassa il suono.
- Rapporto: la forza della riduzione; a 4, 4 dB sopra la soglia escono come 1 dB.
- Attacco: la velocità con cui il compressore reagisce.
- Rilascio: la velocità con cui rilascia.
- Guadagno di uscita: il livello dopo la compressione.
- Mix: l'equilibrio tra il suono originale e il suono compresso.

### Noise gate

- Preset: Noise gate dolce o Noise gate serrato impostano in una volta la soglia, il rilascio, il mantenimento e l'escursione; cambiarne uno lo riporta a Personalizzato.
- Soglia: il livello che il segnale deve raggiungere perché il gate si apra; al di sotto, si chiude e fa tacere il rumore.
- Rilascio: la velocità con cui il gate si chiude.
- Mantenimento: quanto tempo il gate resta aperto, per non tagliare la fine delle note.
- Escursione: di quanto il gate abbassa il suono quando è chiuso.

### Convoluzione

- Livello: il livello della sola risposta all'impulso.
- Mix: l'equilibrio tra il suono originale e la risposta.

### Equalizzatore

Sei bande, tutte piatte all'inizio: un equalizzatore lasciato piatto non cambia il suono. La prima è lo shelf basso, che alza o abbassa tutto ciò che sta sotto la sua frequenza; l'ultima è lo shelf alto, tutto ciò che sta sopra la sua; le quattro bande tra di loro, ciò che sta intorno alla loro. Le impostazioni di una banda o di uno shelf portano la sua frequenza attuale: «Guadagno, banda 850 Hz», «Guadagno, shelf basso 120 Hz».

- Preset: Più presenza, Bassi più serrati o Medi per assolo impostano in una volta tutte le bande; cambiarne una lo riporta a Personalizzato.
- Frequenza, shelf basso, banda da 2 a 5 e shelf alto: da 20 a 20000 Hz.
- Guadagno: da -15 a +15 dB; a 0 dB la banda o lo shelf non ha effetto.
- Larghezza, per le quattro bande centrali: basso, la banda è larga e dolce; alto, stretta.

### Allargatore stereo

Allarga un suono mono: ciò che sta sopra la sua frequenza di separazione arriva un po' più tardi a destra, con un ritardo che varia lentamente, e i bassi restano al centro. Di solito sta alla fine della catena. Un suono già stereo conserva i suoi due lati.

- Preset: Leggero allargamento o Allargamento per cuffie impostano in una volta la larghezza e la frequenza di separazione; cambiarne una lo riporta a Personalizzato.
- Larghezza: da 0 a 100%; allo 0% il suono passa così com'è arrivato.
- Frequenza di separazione: da 32,5 a 520 Hz; sotto, il suono resta al centro.

### Pitch shifter

Traspone il suono fino a due ottave, verso il basso o verso l'alto. Di solito sta all'inizio della catena. Ritarda il suono, come un armonizzatore e, molto meno, un blocco NAM quando il sovracampionamento dei modelli NAM è attivo: il suo software musicale ne conosce il ritardo e lo compensa, e una sezione parallela lo aspetta.

- Preset: imposta in una volta trasposizione, finestra di analisi e mix per un intervallo noto, come Ottava sotto o Raddoppio alla quinta; cambiarne uno lo riporta a Personalizzato. Una trasposizione suona da sola; un raddoppio mantiene la chitarra e aggiunge il suo intervallo a ogni nota, sopra di essa tranne il Raddoppio all’ottava bassa, che aggiunge l'ottava sotto come un pedale d'ottava: un intervallo fisso che non segue la tonalità, quindi una terza è giusta solo su alcune note di una scala.
- Trasposizione: da -24 a 24 semitoni; Su e Giù cambiano di un semitono, Pag su e Pag giù di un'ottava, e si può digitare un valore decimale.
- Finestra di analisi: 20, 30, 40 o 60 ms; più lunga, segue meglio le note gravi e ritarda di più il suono.
- Mix: l'equilibrio tra il suono originale e quello trasposto.
- Allinea l'attacco per il riascolto: deselezionata, la nota arriva sotto le dita il prima possibile; selezionata, cade a tempo quando riascolti una ripresa, ma arriva più tardi mentre suoni. Un software musicale di solito registra la chitarra pulita, senza effetti, e fa ripassare la ripresa nel plugin a ogni riproduzione, anticipando la traccia del ritardo che il blocco dichiara: una nota arrivata prima di quel ritardo sarebbe allora in anticipo sulle altre tracce. La casella parte selezionata nel plugin e deselezionata nella scheda locale, dove nulla compensa il ritardo. Appena la cambi, la tua scelta viene salvata con la catena e la segue ovunque.

### Armonizzatore

Aggiunge a ciò che suona una seconda voce, a un intervallo che segue la tonalità del brano: in mi minore, la terza sopra il mi è il sol, tre semitoni più in alto, quella sopra il fa diesis è il la, ancora tre semitoni, ma quella sopra il sol è il si, quattro semitoni più in alto. Ritarda il suono quanto un pitch shifter nuovo; il suo software musicale ne conosce il ritardo e lo compensa, e una sezione parallela lo aspetta.

- Preset: imposta in una volta intervallo, direzione e mix, come Terza sopra per le chitarre gemelle o Quinta sopra per un power chord; cambiarne uno lo riporta a Personalizzato. Terza discreta sopra tiene la voce dietro la chitarra. La tonica e la scala restano quelle del brano.
- Tonica: la nota che dà il nome alla tonalità, all'inizio mi.
- Scala: Maggiore, Minore naturale, Dorica o Minore armonica, all'inizio minore naturale.
- Intervallo: Terza, Quarta, Quinta o Sesta, contate in note della scala.
- Direzione: la voce Sopra o Sotto la nota suonata.
- Mix: l'equilibrio tra il suono originale e la voce aggiunta. Al 100 % si sente solo la voce.
- Nota più grave: sotto di essa una nota non riceve voce e il suono originale suona da solo, così un riff sulle corde gravi resta senza armonia; al 100 % di mix non si sente nulla. Sol diesis 1 all'inizio, la più grave che riconosce con il diapason a 440 Hz: ogni nota riceve una voce.
- Intervalli naturali: selezionata, la voce prende il rapporto puro del suo intervallo, 5/4 per una terza maggiore, 3/2 per una quinta, e si fonde con la nota suonata senza battimenti; deselezionata all'inizio, prende gli intervalli di una chitarra accordata.
- Diapason del La 4: la frequenza del la su cui è accordata la chitarra, da 392 a 494 Hz, 440 Hz all'inizio. Impostalo sulla tua accordatura, 432 o 415 Hz per esempio, e l'armonizzatore riconosce le tue note.
- Glissato: da 0 a 1000 ms, il tempo che la voce impiega per scivolare da una nota alla successiva; a 0, il valore iniziale, salta di colpo. Una nota suonata dopo una pausa parte dalla sua voce.
- Tono della voce: da -12 a 12 dB, scurisce la voce sotto 0, il valore iniziale, e la schiarisce sopra, abbassandone o alzandone gli acuti; la chitarra non cambia.
- Correggi le formanti: selezionata, la voce mantiene il timbro della chitarra invece di diventare più sottile salendo o più sorda scendendo; deselezionata all'inizio.
- Rileva sul suono pulito: selezionata, l'armonizzatore riconosce la nota sulla chitarra così come entra nella catena, prima di ogni blocco, e continua a trasporre il suono che gli arriva; dietro una distorsione la nota è riconosciuta con la stessa rapidità che senza di essa. Un blocco precedente che ritarda il suono, come un pitch shifter, non sposta la nota riconosciuta; anche in una via parallela la nota è quella dell'ingresso della catena. Deselezionata all'inizio.

«Rileva la tonica da una nota suonata», nel menu Blocco, dà all'armonizzatore selezionato la tonica della nota che suoni, invece di sceglierla nell'elenco: suona una nota e lasciala suonare, l'armonizzatore annuncia la tonica scelta. Ctrl+Z riporta quella di prima; Esc ferma l'ascolto senza cambiare nulla. Se nessuna nota viene riconosciuta entro dieci secondi, nulla cambia. Il comando richiede che l'audio sia attivo, e non è disponibile su un armonizzatore in bypass, durante il silenziamento di emergenza e mentre si prova un file.

Segue una nota alla volta: un accordo non ha voce, o ne ha una sbagliata. La voce arriva un istante dopo l'attacco, il tempo di riconoscere la nota, un po' più tardi per le note gravi. Riconosce le note sopra i 50 Hz: con il diapason a 440 Hz, la più grave è il sol diesis 1, a 52 Hz, ben al di sotto del mi grave di una chitarra; più in basso, e finché nessuna nota è riconosciuta, suona solo l'originale, e con il mix al 100 % non si sente nulla. Una nota fuori dalla scala prende l'intervallo della nota della scala subito sotto.

## Suonare in parallelo

Una sezione parallela divide il suono tra più percorsi, che suonano contemporaneamente. I suoi percorsi sono al secondo livello dell'albero, e i loro blocchi al terzo.

Ctrl+Maiusc+B apre la finestra di dialogo «Aggiungi un blocco in parallelo». Su un blocco del primo livello, crea una sezione «Parallelo» a due percorsi: il blocco originale nel primo, il nuovo nel secondo. Su un percorso o un blocco di un percorso, aggiunge un percorso dopo quello; su una sezione, un ultimo percorso. Una sezione ha al massimo otto percorsi, e un percorso non contiene sezioni.

Ctrl+D, Comando+D su un Mac, duplica in parallelo: la copia del blocco selezionato va in un nuovo percorso accanto al suo, e prende il focus. Su un blocco del primo livello, il blocco e la sua copia formano una sezione «Parallelo», ciascuno nel suo percorso. Su un percorso, la copia è il percorso intero, con i suoi blocchi e le sue impostazioni. Una sezione non si duplica in parallelo: copiala, poi incollala. Ctrl+Z annulla tutto in un solo passo.

Alt+Freccia sinistra e Alt+Freccia destra spostano un blocco alla fine del percorso precedente o successivo. Un percorso svuotato scompare. Una sezione ridotta a un percorso restituisce i suoi blocchi alla catena, se né la sezione né quel percorso sono in bypass o regolati. Tutto questo si annulla in un passo.

Le impostazioni di un percorso:

- Volume del percorso: il suo livello nel mix della sezione.
- Panorama: al centro, i due lati suonano a pieno volume; verso un lato, l'altro si abbassa, fino al silenzio al 100%. Dalla catena, Ctrl+Maiusc+Freccia sinistra e Ctrl+Maiusc+Freccia destra lo spostano, Ctrl+Maiusc+Home lo riporta al centro.
- Inverti polarità: capovolge la forma d'onda del percorso.
- Silenzia questo percorso: lo fa tacere senza toglierlo.
- Metti in solo questo percorso: fa tacere gli altri percorsi della sezione.
- Ritardo del percorso: sposta il suo suono rispetto agli altri percorsi.

L'impostazione della sezione, «Compensa le differenze di ritardo e di polarità», selezionata all'inizio, ritarda i percorsi più veloci e raddrizza quelli invertiti, secondo la misura dei loro modelli, perché non si annullino a vicenda. Un modello il cui ritardo o la cui polarità non è chiara resta com'è. «Inverti polarità» di un percorso si aggiunge a questa correzione.

Ctrl+Maiusc+L dà lo stesso livello ai percorsi di una sezione: Namplivi dice «Suona», ascolta alcuni secondi, poi imposta il volume di ogni percorso per portarli tutti al loro livello medio, e dice i volumi. I percorsi silenziati o in bypass restano come sono. Il comando agisce sulla sezione che contiene la selezione; su un percorso, Tab raggiunge per primo il suo pulsante, «Uniforma i percorsi». Il suono deve essere in funzione. Esc ferma l'ascolto, e Ctrl+Z annulla il risultato in un solo passo.

## L'accordatore

Ctrl+T, Comando+T su un Mac, apre l'accordatore in un dialogo; l'accordatore funziona finché il dialogo non si chiude, e l'audio parte se era fermo. L'accordatore ascolta sempre la chitarra prima della catena. Sente anche un basso, fino al si grave di un cinque corde. Per impostazione predefinita senti solo il tono di riferimento, senza la chitarra.

Suona una corda. L'accordatore dice la nota più vicina e la suona finché la corda vibra: è il tono di riferimento. Gira la meccanica finché la tua corda non suona come lui. Più ti avvicini, più il suono si arricchisce: una nota un'ottava sopra entra quando sei vicino, poi una seconda, due ottave sopra, quando la corda è intonata. Quando le senti tutte e tre, la corda è accordata.

Questa spiegazione si apre da sola la prima volta che apri l'accordatore. F1 premuto due volte nel suo dialogo la riapre.

Il dialogo contiene:

- Nota sentita: la nota e quanto la chitarra se ne discosta, per esempio «La 2, 4 cent crescente»;
- Pronuncia la nota: la pronuncia subito;
- Pronuncia le note, selezionata all'inizio: ogni nota suonata viene pronunciata quando la sua altezza è stabile, poi il suo scostamento quando cambia;
- Pronuncia lo scostamento, selezionata all'inizio: non selezionata, viene pronunciato solo il nome della nota;
- Cosa si sente: solo il tono di riferimento (all'inizio), il tono di riferimento e la chitarra senza effetti, oppure il tono di riferimento e la catena;
- la forma d'onda del tono di riferimento: quadra, dente di sega (all'inizio), sinusoidale o triangolare;
- il diapason del La 4, da 400 a 480 Hz, 440 Hz all'inizio;
- la soglia di intonazione, da 1 a 10 cent, 3 all'inizio;
- la tenuta della nota, da 50 a 500 ms, 100 all'inizio: quanto a lungo una nuova nota deve durare prima che l'accordatore la prenda;
- i volumi del tono di riferimento, della sua nota di base e delle sue due ottave.

Ogni impostazione si applica subito e viene conservata per la volta successiva. Per regolare l'intonazione, accorda la corda a vuoto, poi suonala al 12° tasto: lo scostamento dice in che direzione spostare la sellina.

## Salvare e aprire una catena

Ctrl+S salva la catena; la prima volta, Namplivi chiede dove. Ctrl+Maiusc+S la salva in un altro file. Ctrl+O apre una catena salvata. Ctrl+N svuota la catena. I file di catena hanno l'estensione `.namplivi` e vanno per impostazione predefinita in `Documents\Namplivi\Chains`, su Mac in `~/Documents/Namplivi/Chains`.

Namplivi comprende catene di esempio da cui partire, nella sottocartella `examples` della cartella delle catene. Usano i modelli di esempio. Namplivi le rimette a posto a ogni avvio e non salva mai nulla in questa sottocartella: Ctrl+S su un esempio, o la domanda sulle sue modifiche, chiede dove salvare la tua versione, tra le tue catene.

Ctrl+O apre il selettore di catene, con il focus sull'elenco. Si percorre come la finestra Esplora modelli: cartella, ricerca, albero, elenco, dettagli. I dettagli della catena selezionata danno i suoi blocchi in ordine, con i percorsi delle sezioni parallele, i modelli e le risposte all'impulso che suona, quelli non trovati e la data di modifica del file. La ricerca guarda anche in questi dettagli: il nome di un modello trova le catene che lo suonano. Invio apre la catena selezionata, Esc lascia la tua com'è. Un file danneggiato è nell'elenco con il motivo; non si apre. «Apri un file…» passa dalla finestra di dialogo del sistema. La casella «Preascolto», deselezionata all'inizio, fa sentire la catena selezionata al posto della tua appena le frecce si fermano su di essa; Esc restituisce la tua. Una catena che non può suonare dice perché nei suoi dettagli.

File, Progetti recenti elenca le ultime nove catene aperte o salvate, la più recente per prima; una cifra ne apre una. File, Progetto successivo e Progetto precedente scorrono le catene della cartella della catena aperta, in ordine alfabetico, e si fermano alle estremità.

Il file conserva la catena, i suoi nomi e le sue impostazioni, e una copia dei suoi modelli e delle sue risposte all'impulso: si apre su qualsiasi computer, anche se sposti o cancelli quei file. Se al salvataggio un modello o una risposta all'impulso non si trova, Namplivi salva il resto e nomina ciò che manca; entra al salvataggio successivo se è tornato. Il file non conserva la configurazione audio, che appartiene al computer. Quando un salvataggio modifica il file, la versione precedente diventa un file `.bak`. Se della catena salvata non resta nulla, Ctrl+S chiede dove salvare, per non sostituirla.

All'apertura di una catena, un file ancora al suo posto suona da lì; altrimenti Namplivi mette la copia della catena in una cartella propria. Se la catena non contiene una copia, Namplivi cerca il file accanto a essa, poi nella tua cartella dei modelli o delle risposte all'impulso, anche con un altro nome. Nomina ciò che non trova, con i blocchi interessati; il resto della catena si apre. Se un modello non dichiara la sua frequenza di campionamento, Namplivi chiede il tuo consenso, anche se l'autore della catena ha dato il suo; senza, la catena non viene aperta.

Un file danneggiato viene rifiutato, e la catena aperta non cambia. Le versioni precedenti di Namplivi non aprono le catene che questa salva; questa apre le loro.

Prima di Ctrl+N, Ctrl+O o della chiusura di Namplivi, se la catena ha modifiche non salvate, Namplivi chiede se salvarle. Nella scheda di una traccia, Ctrl+N e Ctrl+O non chiedono nulla: Ctrl+Z annulla. Durante un aggiornamento, Namplivi non chiede nulla: mette da parte le modifiche e le restituisce all'avvio successivo.

All'avvio, Namplivi riapre la catena che era aperta alla chiusura. Se il suono era attivo, riparte da solo; fermato con F5, resta fermo; sotto il silenziamento di emergenza, torna silenziato. Dopo un arresto imprevisto, Namplivi ripristina la tua catena con le modifiche non salvate, e lo dice; il suono aspetta allora F5. Se non c'è una catena da riaprire, apre la catena di esempio Queen of Clean, come al primo avvio.

## I preset dei blocchi

Un preset conserva il suono di un blocco: le sue impostazioni, e il suo modello o la sua risposta all'impulso. Nel menu Blocco, «Salva il blocco come preset…» apre la finestra di salvataggio del sistema, nella cartella del tipo del blocco e con il nome del blocco: cambiali come vuoi; chiede prima di sostituire un file. «Carica un preset…» (Ctrl+P) apre lo stesso browser dei modelli NAM, sui preset del tipo del blocco selezionato, poi sull'ultima cartella da cui è stato caricato un preset. I dettagli danno il tipo di blocco di ogni preset, e il modello o la risposta all'impulso che carica; Preascolto lo fa sentire nella catena. Il preset scelto sostituisce le impostazioni del blocco, che mantiene il nome e resta attivo o bypassato. Un preset per un altro tipo di blocco viene rifiutato. «Aggiungi da un preset…» (Ctrl+Maiusc+A) apre il browser sulla cartella dei preset, le cui sottocartelle sono i tipi di blocco, e aggiunge quello che scegli come nuovo blocco attivo, con il suo nome, dove Ctrl+B aggiungerebbe un blocco. Ctrl+Z annulla un caricamento o un'aggiunta in un solo passo.

Un preset non contiene il suo modello né la sua risposta all'impulso, solo dove si trovano e la loro impronta. Se uno di essi è stato spostato o è cambiato, il resto del preset si applica, e Namplivi dice quale file è stato scartato.

Namplivi comprende preset propri. Quelli degli effetti sono nell'elenco Preset di ogni blocco, la prima delle sue impostazioni; salvare un blocco come preset conserva quello scelto.

I preset vanno in `Documents\Namplivi\Presets` (`~/Documents/Namplivi/Presets` su Mac), una cartella per tipo di blocco. Nel menu File, Apri una cartella, «Apri la cartella dei preset» la apre, per rinominare, eliminare o copiare i preset.

## TONE3000

TONE3000 è un sito gratuito di modelli e di risposte all'impulso. Richiede un account, anch'esso gratuito. Ctrl+Maiusc+T apre la finestra TONE3000 di Namplivi.

### Accedere

«Accedi a TONE3000» apre il tuo browser; una volta effettuato l'accesso, ti riporta a Namplivi. Se non funziona, «Accedi con un codice» mostra un codice da digitare nella pagina di accesso di TONE3000: «Copia il codice» lo copia, «Apri la pagina di accesso» lo copia e apre la pagina, con il codice già inserito. Namplivi conserva l'accesso in Gestione credenziali di Windows, o su Mac nel tuo portachiavi login. TONE3000, Disconnetti da TONE3000 lo dimentica.

### Cercare

- Schede, un elenco ciascuna: Ricerca, Preferiti, Di tendenza, Novità, I miei download su TONE3000 o I miei suoni, quelli che hai pubblicato lì. Freccia sinistra e Freccia destra sulle schede, o Ctrl+Tab e Ctrl+Maiusc+Tab da qualsiasi punto della finestra, passano dall'una all'altra.
- Tipo: Modelli NAM, Risposte all'impulso o Tutto.
- Attrezzatura: caselle per Tutto, che seleziona o deseleziona tutte le altre, Amplificatore e cassa, Testata, Cassa, Pedale, Outboard da studio, Spazio acustico, Sperimentale. Spazio seleziona, Invio ricarica l'elenco. Nessuna casella selezionata vale tutte.
- Architettura: A2, A1 o Personalizzata.
- Filtra, in Ricerca, Preferiti, I miei download su TONE3000 e I miei suoni: qualche parola, poi Invio.
- Ordina per, solo in Ricerca: Pertinenza, Di tendenza, Più recenti o Più scaricati.
- Solo autori verificati: i suoni degli autori che TONE3000 ha verificato.
- Solo modelli calibrati, in una ricerca di modelli: i suoni con un modello che indica il livello a cui è stato catturato.

L'elenco «Suoni» dà i risultati, e la «Scheda del suono» i dettagli del suono selezionato: autore, marche, tag, licenza, numero di modelli, descrizione. «Apri la pagina del suono su TONE3000» apre la sua pagina nel browser. Ctrl+D aggiunge il suono ai tuoi preferiti o lo toglie.

### Scaricare

Dall'elenco, il pulsante dopo la scheda del suono scarica il suono selezionato senza aprirlo. «Scarica» prende tutto il suono, «Scarica i modelli mancanti» solo ciò che non è sul tuo disco, e «Scarica di nuovo» sostituisce tutto, con il tuo consenso.

Invio apre un suono. Seleziona con Spazio i modelli che vuoi, poi scegli il pulsante di download, che dice cosa prenderà. Un modello già scaricato porta la dicitura «già scaricato». Un modello già scaricato viene sostituito solo con il tuo consenso. Esc annulla un download in corso, poi torna indietro, poi chiude la finestra.

I modelli vanno nella tua cartella dei modelli, le risposte all'impulso nella tua cartella delle risposte all'impulso, ogni suono nella sua cartella chiamata «Autore - Titolo».

### Ascoltare e caricare

«Ascolta» riproduce il suono selezionato al posto del blocco selezionato della tua catena. La catena non cambia e nulla resta sul tuo disco. Il pulsante diventa «Interrompi l'ascolto»; anche scegliere un altro suono o chiudere la finestra lo interrompe.

«Carica nel blocco selezionato» e «Aggiungi come nuovo blocco» mettono il suono nella tua catena, scaricandolo prima se non è sul tuo disco, poi chiudono la finestra. Dall'elenco, questi tre pulsanti prendono il primo modello dell'architettura scelta; in un suono aperto, il modello su cui sei.

### Eliminare un download

In I miei download su TONE3000, Canc, o il menu contestuale, manda i file del suono selezionato nel Cestino. Se la tua catena li usa ancora, Namplivi chiede prima e nomina i blocchi: perdono il loro file, e un blocco di convoluzione viene eliminato. Il suono resta in questo elenco, che è quello del tuo account.

## Il plugin in un software musicale

Su Windows, il programma di installazione mette il plugin VST3 nella cartella VST3 di Windows. Su Mac, l'applicazione installa il plugin VST3 nella tua cartella VST3 a ogni avvio, se manca o è diverso dal suo, e porta con sé una Audio Unit versione 3, che macOS trova al suo interno: Logic e GarageBand caricano solo la Audio Unit. Aggiungi l'effetto Namplivi su una traccia del tuo software musicale.

La finestra del plugin ha un pulsante «Modifica in Namplivi». Avvia l'applicazione se non è aperta, e le apre una scheda per quella traccia. La scheda porta il nome della traccia, seguito dal nome del software musicale se lo fornisce; se il software non dà un nome alla traccia, si chiama «Istanza 1», «Istanza 2». In questa scheda, costruisci la catena come nella scheda locale.

Ctrl+Tab e Ctrl+Maiusc+Tab passano da una scheda all'altra, da Ctrl+1 a Ctrl+9 vanno a una scheda in base alla sua posizione. Ctrl+F4 chiude la scheda di una traccia; la scheda locale non si chiude.

La scheda di una traccia ha un'impostazione «Modalità di ingresso», tra le impostazioni globali: Media dei due canali, Solo sinistro, Solo destro o Doppio mono.

Il software musicale avvia l'audio e gestisce i dispositivi: F5 non serve in questa scheda, e F4 vi imposta solo il livello di ingresso massimo della tua interfaccia e il sovracampionamento dei modelli NAM. Può automatizzare due impostazioni del plugin, Guadagno di ingresso e Volume di uscita. La catena si salva con il progetto del software musicale; in questa scheda, Ctrl+S ne salva una copia in un file.

Nella scheda di una traccia, Ctrl+T apre lo stesso accordatore, che funziona nel plugin: ascolta l'ingresso della traccia e suona il suo tono di riferimento nella traccia. Si ferma quando il dialogo si chiude o il collegamento con l'applicazione finisce, e non suona alcun tono di riferimento in un'esportazione offline.

Un'istanza che non è collegata a nessuna applicazione non ha silenziamento di emergenza: usa allora i comandi del tuo software musicale.

Quando la sua uscita supera il livello massimo, il plugin non taglia il suono: abbassa la traccia nel tuo software musicale e il suono resta intatto. Se l'istanza non è collegata a nessuna applicazione, il plugin dice tramite il tuo screen reader di quanto l'uscita supera il limite, poi lo ripete solo se il superamento peggiora di almeno 1 dB; la sua finestra lo conserva nel campo «Errori». Opzioni, Annuncia le saturazioni, in Namplivi, fa tacere anche questo annuncio, subito nelle istanze già aperte. Su Mac, macOS chiede una volta se Namplivi può controllare VoiceOver: l'Audio Unit ne ha bisogno per parlare. Il plugin VST3 parla a nome del tuo software musicale: dietro un'altra applicazione, lo senti solo se quel software ha questo permesso.

L'applicazione e il plugin devono essere della stessa versione. Su Windows, il programma di installazione li installa insieme e chiede di chiudere il tuo software musicale se usa il plugin; su Mac, l'applicazione aggiorna i suoi plugin all'avvio.

## Le impostazioni dell'applicazione

### Audio

F4 apre la configurazione audio:

- Driver ASIO, e il pulsante «Pannello del driver…» che apre le impostazioni del driver;
- Livello di ingresso massimo in dBu, facoltativo: vedi più sotto;
- Frequenza di campionamento in hertz; la catena funziona sempre a 48 kHz e Namplivi converte le altre frequenze;
- Periodo richiesto in campioni;
- Canale di ingresso;
- Dispositivo di uscita: le uscite del driver ASIO, o un dispositivo di Windows, che aggiunge latenza;
- Canale di uscita sinistro e Canale di uscita destro;
- il pulsante «Suono di prova», che riproduce un suono breve a sinistra, poi a destra, con le scelte mostrate, applicate o no;
- Sovracampionamento dei modelli NAM: vedi più sotto;
- i pulsanti «Aggiorna dispositivi», «Applica» e «Annulla».

Namplivi conserva questa configurazione per i prossimi avvii. Se il driver scompare, per esempio quando l'interfaccia viene scollegata, Namplivi lo riapre da solo quando ritorna. Ricorda anche la frequenza di campionamento, il periodo e i canali usati l'ultima volta con ogni dispositivo, e li ripristina quando lo scegli di nuovo.

Il livello di ingresso massimo serve a pilotare un modello NAM come durante la sua cattura. La scheda tecnica della tua interfaccia lo indica per l'ingresso strumento, di solito con il guadagno al minimo; vale solo per quella posizione della manopola del guadagno. Namplivi regola allora il livello davanti a ogni modello che dichiara il proprio; quando più blocchi NAM si susseguono, solo il primo è regolato così, a meno che quello precedente non trasmetta il suo livello reale. Lo fa un blocco NAM seguito da un altro, in modalità Grezzo come in modalità Normalizzato, se il suo modello dichiara il livello di uscita e il modello successivo il livello di ingresso: in quel caso suona a quel livello reale invece che a quello della sua modalità, e il modello successivo è pilotato come nella realtà. Altrimenti un blocco in modalità Grezzo suona al livello a cui è stato registrato. L'ultimo blocco NAM mantiene la sua modalità. Questo livello è ricordato per ogni interfaccia, e anche le istanze del plugin lo usano. Se non lo conosci, lascia vuoto il campo e regola il livello con la manopola del guadagno della tua interfaccia.

Il sovracampionamento dei modelli NAM li calcola a 2, 4 o 8 volte la frequenza della catena. Una forte distorsione crea frequenze molto acute che la frequenza normale non può contenere: tornano più in basso, come note sbagliate. Più il numero è alto, meno ne restano, ma il processore lavora circa altrettante volte di più per ogni blocco NAM; se il suono gracchia, scegli un numero più basso. I modelli di tipo LSTM restano alla frequenza normale. Anche le istanze del plugin usano questa impostazione. All'inizio è su «No».

Ctrl+I apre la finestra «Stato dell'audio e del modello»: il driver, la frequenza e il periodo effettivi, la latenza totale, il picco dell'ingresso, quello dell'uscita sotto o sopra la saturazione, il carico, quello di ogni blocco dal più alto al più basso, gli errori e il modello del blocco selezionato. Esc la chiude.

Ctrl+L apre il Misuratore numerico NAM del blocco NAM selezionato. «Misura due secondi» misura i livelli all'ingresso di Namplivi, all'ingresso del modello e all'uscita del blocco. Nella scheda locale, l'audio deve essere avviato; nella scheda di una traccia, il tuo software musicale deve essere in riproduzione.

### Lingua

Namplivi parla francese, giapponese, inglese, italiano, portoghese del Brasile, spagnolo e tedesco. Su Windows, prende la lingua di Windows, o l'inglese se Windows ne parla un'altra. Su Mac, prende la prima delle lingue preferite impostate in macOS che parla, o l'inglese se non ne parla nessuna. Il sottomenu Opzioni, Lingua la cambia subito, e Namplivi ricorda la tua scelta.

### Cartelle

Namplivi tiene i tuoi file nella cartella Namplivi dei tuoi documenti: le catene in `Documents\Namplivi\Chains`, i modelli in `Documents\Namplivi\Models`, le risposte all'impulso in `Documents\Namplivi\Impulse responses` e i preset di blocco in `Documents\Namplivi\Presets`; su Mac, nelle stesse cartelle sotto `~/Documents/Namplivi`. Anche i download da TONE3000 vanno lì. Per i file che si trovano altrove, scegli un'altra cartella nel browser che li carica: la volta successiva si aprirà lì. Il sottomenu File, Apri una cartella apre, in Esplora file o nel Finder, la cartella Namplivi, poi le cartelle delle catene, dei modelli, delle risposte all'impulso e dei preset; una cartella mancante viene creata prima.

### Aggiornamenti

All'avvio, Namplivi cerca una versione più recente e te la propone se ne trova una. Guida, Cerca aggiornamenti… fa la stessa ricerca in qualsiasi momento. Se accetti, Namplivi scarica la versione, verifica la sua firma, si chiude, la installa e si riavvia.

### Segnalare un problema

Segnala un problema nelle [Issues](https://github.com/thyhellcat/namplivi/issues) di Namplivi. Allega il file `namplivi.log`: Guida, Apri la cartella del registro apre la sua cartella, con il file selezionato. Prima di riprodurre il problema, seleziona Guida, Registro dettagliato: il file dirà di più.

## Namplivi su Mac

Namplivi funziona anche su macOS 11 o successivo, su un Mac con processore Apple Silicon. I Mac con processore Intel non sono supportati. Il suono passa per Core Audio, la voce per VoiceOver.

Nel resto di questo manuale, i tasti sono quelli di Windows. Su Mac, Comando sostituisce Ctrl e Opzione sostituisce Alt; quando Comando prenderebbe una scorciatoia di macOS, Namplivi usa il tasto Control. Il capitolo seguente riporta i tasti del Mac.

### La configurazione audio su Mac

«Impostazioni…», nel menu Namplivi, apre la configurazione audio, come <!-- settings-chord-mac --> e F4:

- Dispositivo di ingresso: quello da cui entra la chitarra, per esempio la tua interfaccia audio. L'elenco mostra solo i dispositivi che registrano;
- Livello di ingresso massimo in dBu, facoltativo, come su Windows;
- Dispositivo di uscita: quello a cui va il suono. Scegliere l'ingresso vi imposta lo stesso dispositivo quando riproduce; puoi sceglierne un altro in seguito;
- Frequenza di campionamento in hertz e Periodo richiesto in campioni, come su Windows;
- Canale di ingresso, tra i canali del dispositivo di ingresso;
- Canale di uscita sinistro e Canale di uscita destro, tra i canali del dispositivo di uscita;
- il pulsante «Suono di prova», che riproduce un suono breve a sinistra, poi a destra, con le scelte mostrate, applicate o no;
- Sovracampionamento dei modelli NAM, come su Windows;
- i pulsanti «Aggiorna dispositivi», «Applica» e «Annulla».

Un dispositivo di uscita diverso da quello di ingresso aggiunge latenza; Namplivi tiene i due allineati. Un'unica interfaccia per ingresso e uscita dà la latenza più breve.

La prima volta che Namplivi apre un dispositivo di ingresso, macOS chiede l'accesso al microfono. Consentilo: senza questo accesso, il suono della chitarra non entra. Se lo hai negato, il suono non parte: Namplivi dice perché e «Apri impostazioni» apre la pagina della privacy di Impostazioni di Sistema. Autorizza lì Namplivi; macOS può allora proporre di uscire da Namplivi, il che non è necessario. Poi riavvia il suono.

Se l'ingresso è il microfono del Mac e l'uscita i suoi altoparlanti, Namplivi chiede conferma prima di avviare il suono, perché è probabile un forte effetto Larsen. Con le cuffie nella presa del Mac, o con un'interfaccia audio, non chiede nulla.

### I tasti funzione

Namplivi usa i tasti funzione: F1 per l'aiuto, F2 per rinominare, F4 per la configurazione audio, F5 per avviare il suono. Sulla maggior parte delle tastiere Mac, questi tasti regolano prima la luminosità, il volume o la riproduzione. Tieni premuto il tasto Fn, o globo, mentre premi F1 per ottenere F1.

Per non dover più tenere Fn, apri Impostazioni di Sistema, Tastiera, Scorciatoie da tastiera…, Tasti funzione, e attiva «Utilizza i tasti F1, F2, ecc. come tasti funzione standard». Fn dà allora la luminosità e il volume.

## Le scorciatoie su Mac

I tasti del Mac, menu per menu:

<!-- shortcuts-mac -->

## Le scorciatoie

<!-- shortcuts -->
