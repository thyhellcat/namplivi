# Handbuch zu Namplivi

Namplivi ist ein Gitarren-Pedalboard auf der Grundlage von Neural Amp Modeler. Sie bedienen es vollständig über die Tastatur, mit einem Screenreader. Das letzte Kapitel nennt alle Tastenkombinationen.

## Bevor Sie beginnen

Namplivi benötigt Windows 11 in 64 Bit, auf einem Prozessor mit AVX2-Befehlen, einen ASIO-Treiber und einen Screenreader. Windows 10 sollte funktionieren, wurde aber nicht ausprobiert. Das Installationsprogramm laden Sie von der [Seite der Versionen](https://github.com/thyhellcat/namplivi/releases/latest) herunter. Auf dem Mac laden Sie von derselben Seite das Festplattenimage Namplivi.dmg herunter, ziehen Namplivi in den Ordner Programme und starten es einmal; das Kapitel „Namplivi auf dem Mac“ nennt, was es benötigt.

## Die Not-Stummschaltung

Eine Rückkopplung oder ein Modell, das viel lauter ist als das vorherige, kann sehr laut aus Kopfhörern oder Lautsprechern kommen.

Strg+Umschalt+Leertaste schaltet den Ton sofort stumm, ohne Ausblenden, auch wenn Namplivi nicht den Fokus hat. Die Stummschaltung gilt für den lokalen Tab und für jede mit der Anwendung verbundene Instanz des Plugins. Auf dem Mac ist die Stummschaltung <!-- mute-chord-mac -->.

Ein erneuter Druck bringt den Ton zurück. In den 1,5 Sekunden nach dem letzten Druck schaltet ein Druck nur stumm: Die Tastenwiederholung bringt den Ton nicht versehentlich zurück. F5 bringt den Ton ebenfalls zurück.

Auf dem Mac kann die Not-Stummschaltung aus einer anderen Anwendung heraus von einer Systemstimme statt von VoiceOver angesagt werden. Damit VoiceOver sie ansagt, öffnen Sie VoiceOver-Dienstprogramm, Allgemein, und aktivieren Sie „Steuerung von VoiceOver mit AppleScript erlauben“.

## Der erste Ton

1. Starten Sie Namplivi.
2. Beim ersten Start öffnet sich die Audiokonfiguration von selbst, bereits ausgefüllt. Prüfen Sie den ASIO-Treiber (auf dem Mac das Eingangsgerät), den Eingangskanal Ihrer Gitarre und das Ausgangsgerät und wählen Sie dann „Übernehmen“: Der Ton startet. Haben Sie sie geschlossen, ohne sie zu übernehmen, öffnet F5 sie wieder; F4 öffnet sie jederzeit. Eine kurze Willkommensnachricht nennt danach das Wichtigste; Hilfe, Willkommensnachricht zeigt sie erneut.
3. Spielen Sie: Die Beispielkette Queen of Clean ist bereits geöffnet.
4. Für einen anderen Klang öffnet Strg+M auf einem NAM-Block den NAM-Modellbrowser. Wählen Sie ein Modell, dann „Laden“. Strg+B fügt einen Block hinzu.
5. F5 stoppt den Ton. Ein erneuter Druck auf F5 startet ihn wieder.

Wenn nichts herauskommt, zeigt Strg+I den Audiostatus.

Um den Gain Ihres Audiointerface einzustellen, wählen Sie Audio, Eingangspegel prüfen, oder die gleichnamige Schaltfläche in den globalen Einstellungen, während der Ton läuft. Namplivi sagt „Spielen Sie kräftig“, hört einige Sekunden Spiel an, ohne die Pausen zu zählen, und sagt dann, ob der Eingang vor Namplivi übersteuert oder ob er zu laut, richtig oder zu leise ist, und wie weit seine Spitze unter der Übersteuerung liegt. Es ändert keine Einstellung. Esc beendet das Zuhören.

## Sich zurechtfinden

### Das Fenster

Das Hauptfenster enthält den Baum der Kette, den Einstellungsbereich des ausgewählten Elements, die Schaltfläche „Tastaturhilfe“, die Tabs und die globalen Einstellungen über dem Baum. Tab und Umschalt+Tab wechseln von einem zum anderen: Vom Baum aus erreicht Umschalt+Tab die globalen Einstellungen. Eingabe auf einem Block führt zu seinen Einstellungen, Esc führt zum Block zurück.

Die globalen Einstellungen sind, in der Reihenfolge von Tab, die Schaltflächen „Eingangspegel prüfen“, „Stimmgerät“, „Audio- und Modellstatus“ und „Numerische NAM-Messanzeige“, die Liste „Eingangsmodus“, nur im Tab einer Spur, und dann die Gesamtlautstärke. Jede Schaltfläche tut dasselbe wie ihr Befehl in den Menüs. Unter Windows steht ihr Tastenkürzel in ihrem Namen, etwa „Stimmgerät (Strg+T)“; auf dem Mac sagt VoiceOver es nach dem Namen. Kann der Befehl nichts tun, etwa die numerische Messanzeige, wenn kein NAM-Block ausgewählt ist, ist die Schaltfläche nicht verfügbar, und beim Drücken wird der Grund gesagt.

Die Gesamtlautstärke in den globalen Einstellungen wirkt auf die ganze Kette, nach ihrem letzten Block, von -60 bis +24 dB, anfangs 0. Verringert man sie, hört das Übersteuern des Ausgangs auf. Das Stimmgerät ändert sie nicht. Geben Sie sie in ihr Feld ein, oder verstellen Sie sie um 1 dB von überall im Fenster aus: Auf einer deutschen Tastatur senkt die Taste Doppelkreuz (#) sie und die Plustaste (+) hebt sie an; auf einer amerikanischen Tastatur sind es der umgekehrte Schrägstrich (\\) und die schließende eckige Klammer (]). Diese beiden Tasten werden an ihrem Platz erkannt: Auf einer anderen Tastatur sind es die Tasten am selben Platz, und die Hilfe nennt sie so, wie diese Tastatur es tut. Sie wird mit der Kette gespeichert, und Strg+Z, auf dem Mac Befehl+Z, macht sie rückgängig. Im Tab einer Spur kommt sie vor der Ausgangslautstärke des Plugins, die Namplivi nicht ändert.

Wenn der Ausgang übersteuert, behebt es eine Taste: auf einer deutschen Tastatur die Taste Ü, auf einer amerikanischen die öffnende eckige Klammer ([); auf einer anderen Tastatur ist es die Taste am selben Platz, und die Hilfe nennt sie so, wie diese Tastatur es tut. Namplivi senkt die Lautstärke nie von selbst: Die Taste, oder Audio, Übersteuerung am Ausgang korrigieren, senkt die Gesamtlautstärke des angezeigten Tabs um so viel, wie der Ausgang seit der letzten Korrektur, der letzten Prüfung des Ausgangspegels oder der letzten Änderung an der Kette übersteuert hat, und um 1 dB mehr, und sagt, um wie viel. Hat nichts übersteuert, ändert sich nichts, und Namplivi sagt es. Dasselbe Spiel übersteuert dann nicht mehr; drehen Sie Ihren Kopfhörer oder Ihre Lautsprecher lauter, um die verlorene Lautstärke zurückzubekommen. Strg+Z, auf dem Mac Befehl+Z, macht es rückgängig. In einem Textfeld schreibt diese Taste ihr Zeichen. Namplivi nennt diese Taste nur, wenn sie in diesem Moment wirkt: Namplivi im Vordergrund, auf dem Tab, der übersteuert.

Um die Reserve des Ausgangs zu erfahren, drücken Sie, während der Ton läuft, die Taste, die ihn prüft: auf einer deutschen Tastatur die Taste Ä, auf einer amerikanischen der Apostroph ('); auf einer anderen Tastatur ist es die Taste am selben Platz, und die Hilfe nennt sie so, wie diese Tastatur es tut. Audio, Ausgangspegel prüfen tut dasselbe. Namplivi sagt „Spielen Sie kräftig“, hört einige Sekunden Spiel an und sagt dann, wie weit die Spitze unter der Übersteuerung liegt, oder um wie viel der Ausgang übersteuert und welche Taste es korrigiert. Es ändert die Lautstärke nicht. Nach einer Übersteuerung senkt die Taste, die korrigiert, die Lautstärke um die genannte Übersteuerung und um 1 dB mehr. Esc beendet das Zuhören. In einem Textfeld schreibt diese Taste ihr Zeichen.

Alt öffnet die Menüleiste. Die Anwendungstaste oder Umschalt+F10 öffnet das Kontextmenü des ausgewählten Elements, mit drei Untermenüs: Block, Bearbeiten und Kette.

Ein Befehl, der dort, wo Sie sind, nicht wirken kann, ist in den Menüs ausgegraut. Seine Tastenkombination sagt, warum er ablehnt.

### Der Baum der Kette

Die Kette ist ein Baum. Die Blöcke liegen auf der ersten Ebene, und der Ton durchläuft sie von oben nach unten. Die Pfeiltasten bewegen sich durch die Kette; Nach-rechts und Nach-links klappen einen parallelen Abschnitt auf und zu.

Jeder Block hat ein Kontrollkästchen: aktiviert, spielt der Block; deaktiviert, lässt er den Ton unverändert durch. Leertaste aktiviert oder deaktiviert es. Abschnitte und Pfade haben ebenfalls ein Kontrollkästchen.

### F1

F1 funktioniert überall: im Hauptfenster und in jedem Dialogfeld.

Ein Druck spricht die Hilfe zum Element, das den Fokus hat: für einen Block seinen Typ und seine Tastenkombinationen; für eine Einstellung ihre Grenzen, ihre Einheit und die Tasten, die sie ändern; für eine Schaltfläche, was sie tut.

Zwei schnelle Drücke öffnen diese Hilfe in einem Fenster, gefolgt von der Liste aller Befehle, mit ihren Tastenkombinationen und der Angabe, ob sie dort, wo Sie sind, verfügbar sind. Esc schließt das Fenster.

Strg+F1 öffnet dieses Handbuch in Ihrem Webbrowser, aus dem Hauptfenster und aus jedem Dialogfeld.

### Die Suchpalette

Strg+Umschalt+P oder Hilfe, Suchpalette öffnet die Suchpalette. Tippen Sie einige Wörter: Sie findet die Befehle, deren Name oder Hilfe sie enthält. Alle Wörter müssen gefunden werden; Groß- und Kleinschreibung und Akzente spielen keine Rolle. Nach-unten oder Tab führt zu den Ergebnissen, Eingabe führt den gewählten Befehl aus, F1 spricht seine Hilfe, Esc schließt die Palette.

Ein erstes Zeichen ändert, wonach sie sucht:

- `@`: ein Block der Kette, den die Palette auswählt;
- `#`: eine Einstellung des ausgewählten Blocks, auf die die Palette den Fokus setzt;
- `?`: die Hilfe eines Befehls, ohne ihn auszuführen;
- `>` oder nichts: die Befehle.

### Die Ansagen und das Protokoll

Auf der Ebene Minimal, der anfänglichen, sagt Namplivi Fehlschläge, Audiostörungen, die Not-Stummschaltung und den Grund an, aus dem ein Befehl nicht ausgeführt wird. Die Ebene Normal sagt außerdem das gewählte Modell oder die gewählte Impulsantwort an, das Öffnen und Speichern einer Kette, Rückgängig und Wiederherstellen, das Starten und Stoppen des Audios. Das Untermenü Optionen, Ebene der Ansagen wählt die Ebene. Auf beiden Ebenen sagt Namplivi mit dem Namen des Tabs, wenn der Eingang oder der Ausgang des lokalen Tabs oder einer verbundenen Instanz übersteuert. Beim Eingang sagt es das höchstens einmal alle fünf Sekunden. Beim Ausgang sagt es, um wie viel, und nennt die Taste, die es korrigiert, wenn sie in diesem Moment wirkt; danach sagt es das nur erneut, wenn die Überschreitung mindestens 1 dB über der zuletzt angesagten Zahl liegt oder wenn sie die erste nach einer Korrektur oder einer Änderung der Kette ist. Optionen, Übersteuerungen ansagen schaltet diese Ansage ab; das Protokoll behält sie. Sie schaltet auch das Plugin stumm, das mit keiner Anwendung verbunden ist.

Strg+J oder Hilfe, Protokoll öffnet das Protokoll: die Liste der letzten 500 Ereignisse seit dem Start von Namplivi. Eingabe öffnet den Text eines Ereignisses. Esc führt dorthin zurück, wo Sie waren.

## Eine Kette aufbauen

### Einen Block hinzufügen

Strg+B öffnet das Dialogfeld „Block hinzufügen“. Wählen Sie den Typ, bei Bedarf eine der mitgelieferten Voreinstellungen dieses Typs in der Liste „Voreinstellung“, dann den Namen, der dem Typ und dann der gewählten Voreinstellung folgt, solange Sie ihn nicht ändern. Der Block kommt nach dem ausgewählten Element, an das Ende des ausgewählten Pfads oder an das Ende der Kette, wenn nichts ausgewählt ist.

Ein NAM-Block öffnet danach den NAM-Modellbrowser, in dem der noch leere Block an der Stelle zu hören ist, an die er kommt. Der Block wird mit dem Modell hinzugefügt, das Sie laden, unter dem Namen der Datei, wenn Sie den vorgeschlagenen Namen behalten haben. Esc fügt nichts hinzu. Dasselbe gilt für einen parallel hinzugefügten NAM-Block.

Jeder Effekt hat auch eine eigene direkte Tastenkombination, die dasselbe Dialogfeld mit bereits gewähltem Typ öffnet: Strg+Umschalt+O für einen Boost, Strg+Umschalt+D für ein Delay, Strg+Umschalt+R für einen Hall, Strg+Umschalt+M für eine Modulation, Strg+Umschalt+C für einen Kompressor, Strg+Umschalt+G für ein Noise-Gate, Strg+Umschalt+E für einen Equalizer. „Faltung hinzufügen…“ im Menü Kette öffnet direkt den Impulsantwort-Browser. „Stereo-Verbreiterer hinzufügen…“, „Pitch-Shifter hinzufügen…“ und „Harmonizer hinzufügen…“ im selben Menü haben keine Tastenkombination.

### Umbenennen und verschieben

F2 benennt das ausgewählte Element um. Zwei benachbarte Elemente können nicht denselben Namen tragen. Ist ein Name schon vergeben, hängen Hinzufügen, Einfügen und das Duplizieren eines Pfads „(2)“, „(3)“ an.

Alt+Nach-oben und Alt+Nach-unten verschieben das Element vor oder hinter seinen Nachbarn. Am Ende sagt Namplivi, dass es nicht weiter geht.

### Löschen, kopieren, einfügen

Entf löscht das ausgewählte Element, ohne Rückfrage: Strg+Z bringt es zurück. Der Fokus geht zum nächsten Element, sonst zum vorherigen, sonst zum übergeordneten.

Strg+X schneidet aus, Strg+C kopiert, Strg+V fügt ein. Diese Zwischenablage gehört der Kette, nicht dem System.

Liegt der Fokus auf einem Pfad, wirken diese Tasten auf den Pfad, mit seinen Blöcken und Einstellungen. Ein kopierter Pfad wird hinter dem ausgewählten Pfad eingefügt, und nirgendwo sonst. Alt+Nach-oben und Alt+Nach-unten verschieben einen Pfad innerhalb seines Abschnitts; um ihn in einen anderen Abschnitt zu bringen, schneiden Sie ihn aus und fügen ihn dort ein. Ein Abschnitt lässt sich nur auf der ersten Ebene einfügen.

### Rückgängig und wiederherstellen

Strg+Z macht rückgängig, Strg+Y stellt wieder her. Jede Änderung der Kette und jede Änderung einer Einstellung ist ein Schritt. Eine gedrückt gehaltene Taste ergibt einen einzigen Schritt. Jeder Tab hat seinen eigenen Verlauf.

## Die NAM-Modelle

Ein NAM-Modell ist eine `.nam`-Datei, die den Klang eines echten Verstärkers oder Pedals nachbildet.

Namplivi bringt sieben Verstärkermodelle mit, im Unterordner `examples` von `Documents\Namplivi\Models` (auf dem Mac `~/Documents/Namplivi/Models`). Die Einstellung Modell eines Blocks, der eines davon spielt, bietet die anderen an. Bei jedem Start stellt Namplivi fehlende oder geänderte wieder her; Ihre eigenen Dateien rührt es nicht an.

### Ein Modell wählen

Strg+M öffnet auf einem NAM-Block den NAM-Modellbrowser. Er zeigt die Modelle des Ordners und seiner Unterordner. Er öffnet sich im zuletzt gelesenen Ordner, sonst im Modellordner. Der Fokus ist auf der Liste, auf dem Modell des Blocks, wenn es vorhanden ist, sonst auf dem ersten. Dauert das Einlesen eines Ordners länger, wird das angesagt.

Der Browser enthält der Reihe nach:

- den Ordner, den Sie eintippen und mit Eingabe bestätigen können, und die Schaltflächen „Ordner auswählen…“ und „Aktualisieren“;
- die Suche, die alle eingetippten Wörter in den Namen der Dateien und Ordner und in den Details der Modelle sucht, ohne Groß- und Kleinschreibung oder Akzente zu beachten;
- der Baum der Ordner des Computers, von seinen Laufwerken an, um den Ordner ohne Tippen zu wählen: Die Pfeiltasten lesen nichts ein; wer den Baum auf einem anderen Ordner verlässt, liest diesen ein, und Eingabe liest ihn ein und geht zur Liste. Ein ganzes Laufwerk wird nur mit Eingabe eingelesen;
- die Liste der Modelle, in der „/“ die Ordner trennt;
- die Details des ausgewählten Modells: sein Name, sein Autor, seine Architektur, die erwartete Abtastrate, die Pegel, die es angibt. Was die Datei nicht sagt, ist „Unbekannt“;
- die zu ladende Größe, nur für ein Modell, das mehrere anbietet; die leistungsstärkste ist vorausgewählt;
- die Kontrollkästchen „Vorhören“ und „Allein abhören“;
- die Schaltflächen „Datei öffnen…“, „Laden“ und „Abbrechen“.

Strg+L geht zum Ordner, Strg+F zur Suche, Strg+R liest den Ordner neu. Nach-unten führt von der Suche zur Liste. Die Pfeiltasten bewegen sich durch die Modelle, ohne sie zu laden. Eingabe oder „Laden“ lädt das ausgewählte Modell, Esc schließt den Browser, ohne etwas zu ändern.

Strg+M auf einem Boost-Block macht daraus einen NAM-Block, der seinen Gain behält.

### Das Vorhören

„Vorhören“ ist anfangs aktiviert: Das in der Liste ausgewählte Modell spielt sofort anstelle des Modells des Blocks. „Allein abhören“ lässt den Block ohne den Rest der Kette spielen. Namplivi merkt sich beide Einstellungen. Ein Vorhören geht weder in das Rückgängigmachen noch in die gespeicherte Kette ein.

### Die Abtastrate eines Modells

Die Kette läuft mit 48 kHz. Ein Modell, das eine andere Abtastrate angibt, wird abgelehnt.

Ein Modell, das seine Abtastrate nicht angibt, fragt nach Ihrer Zustimmung, bevor es mit 48 kHz geladen wird. Namplivi merkt sich Ihre Zustimmung für diese Datei. Im Browser spielt das Vorhören es ohne Rückfrage; erst das Laden fragt.

### Roh oder Normalisiert

Die Einstellung „NAM-Ausgangsmodus“ eines NAM-Blocks hat zwei Werte. Roh spielt das Modell mit dem Pegel, mit dem es aufgenommen wurde. Normalisiert bringt seine wahrgenommene Lautheit auf einen gemeinsamen Pegel, um Modelle zu vergleichen.

Wenn Sie ein Modell laden, startet der Block in Roh, wenn die Datei des Modells angibt, dass es ein Pedal ist, sonst in Normalisiert. Haben Sie auf diesem Block von Hand Roh oder Normalisiert gewählt, behält er diesen Modus bei jedem weiteren Modell. Normalisiert funktioniert auch bei einem Modell, das seine wahrgenommene Lautheit nicht angibt: Namplivi misst sie, indem es eine Gitarrenaufnahme durch das Modell spielt. Es ist nicht verfügbar, wenn der Block kein Modell hat, wenn die Messung fehlschlägt oder wenn die Korrektur 60 dB überschreiten würde.

### Ein Pedal vor dem Verstärker

Ein Pedalmodell startet von selbst in Roh: In Normalisiert würde sich sein Ausgangspegel ändern, und der Verstärker dahinter würde nicht mehr so angesteuert wie vom echten Pedal. Nicht jede Datei sagt, welches Gerät sie erfasst: Startet ein Pedal in Normalisiert, stellen Sie seinen Block auf Roh. Die Details des Modellbrowsers nennen den Gerätetyp.

## Die Impulsantworten

Eine Impulsantwort ist eine WAV-Datei, die dem Klang die Färbung einer Box oder eines Raums gibt.

Strg+R öffnet auf einem NAM-Block den Impulsantwort-Browser. Er wird wie der Modellbrowser bedient. Die gewählte Antwort spielt nach dem Modell des Blocks: Meist ist es eine Box. „Allein abhören“ lässt die Antwort hinter dem Modell des Blocks hören, ohne den Rest der Kette; es ist ausgegraut, wenn vor der Antwort kein Modell geladen ist.

Strg+R erneut auf demselben Block ersetzt seine Antwort; Strg+Z stellt die alte wieder her. Strg+Umschalt+I entfernt die Antwort aus einem NAM-Block.

Ein Block vom Typ Faltung spielt nur eine Impulsantwort, zum Beispiel einen Raum oder einen Hall. „Faltung hinzufügen…“ im Menü Kette öffnet den Browser und fügt dann den Block unter dem Namen der Datei hinzu. Strg+R ersetzt seine Antwort; er behält immer eine. Sein Mix beginnt bei 100 % für eine Box und bei 25 % für einen Raum: Namplivi erkennt eine Box daran, dass fast ihre gesamte Energie in den ersten 100 Millisekunden ankommt.

Namplivi akzeptiert WAV-Dateien in PCM mit 16, 24 oder 32 Bit oder als 32-Bit-Gleitkomma, mono oder stereo, von 8 bis 192 kHz, von höchstens 32 MiB und höchstens 20 Sekunden, sobald die Stille am Ende entfernt ist.

## Die Einstellungen der Blöcke

### Eine Einstellung ändern

Der Einstellungsbereich zeigt ein Feld für jede Zahl, ein Kontrollkästchen für jeden Schalter und eine Liste für jede Auswahl.

In einem Feld ändern Nach-oben und Nach-unten den Wert um einen kleinen Schritt, Bild-auf und Bild-ab um einen großen Schritt. Sie können auch einen Wert eintippen, die Einheit optional, dann Eingabe. Leertaste aktiviert ein Kontrollkästchen. Alt+Nach-unten öffnet eine Liste. Esc führt zum Block zurück.

Eine Einstellung, die im gewählten Modus nicht wirkt, ist ausgegraut und behält ihren Wert.

Nach der letzten Einstellung setzt die Schaltfläche „Einstellungen zurücksetzen“ die Werte der Voreinstellung zurück, die in der Liste Voreinstellung des Blocks gewählt ist, oder, bei Eigene Werte und für einen Block ohne diese Liste, die Startwerte des Blocks: zum Beispiel 0 dB auf jedem Band eines Equalizers. Name, Modell oder Impulsantwort des Blocks und sein Kontrollkästchen ändern sich nicht, und Strg+Z gibt die Einstellungen zurück. Derselbe Befehl steht im Menü Block, im Kontextmenü des Blocks und in der Suchpalette; er ist nicht verfügbar, wenn die Einstellungen bereits die sind, die er zurücksetzen würde. Bei einem Harmonizer, dessen Grundton, Tonleiter, Kammerton oder tiefster Ton nicht mehr auf dem Startwert steht, fragt der Befehl zuerst, ob auch diese Einstellungen des Stücks zurückgesetzt werden: Ja setzt sie mit den anderen zurück, Nein, die Vorgabe, behält sie, und Abbrechen oder Esc ändert nichts.

### Die kompakten Einstellungen

Die kompakten Einstellungen zeigen die Einstellungen des Blocks in einer einzigen Reihe, anstelle des Einstellungsbereichs. Strg+E oder das Kontrollkästchen „Kompakte Einstellungen“ im Menü Optionen wechselt für die ganze Anwendung zwischen beiden Ansichten.

Tab führt von der Kette zur Reihe. Nach-links und Nach-rechts wählen die Einstellung. Nach-oben und Nach-unten ändern den Wert um einen kleinen Schritt, Bild-auf und Bild-ab um einen großen Schritt, Pos1 und Ende setzen ihn auf seine Grenzen. Auf einer Zahl öffnet Eingabe ein Feld, um den Wert einzutippen. Eine Ziffer, ein Minuszeichen oder das Dezimaltrennzeichen öffnet es ebenfalls, mit diesem Zeichen bereits geschrieben. Esc führt zum Block zurück. Tab führt von der Reihe zur Schaltfläche „Einstellungen zurücksetzen“.

### Der NAM-Block

- Eingangs-Gain: wie stark das Signal das Modell ansteuert; mehr Gain ergibt mehr Sättigung.
- Ausgangslautstärke: der Pegel des Blocks nach dem Modell und seiner Impulsantwort, um ihn an die anderen Blöcke anzupassen.
- Bass, Mitten, Höhen: der Equalizer des Blocks, immer aktiv und ohne Kontrollkästchen. Bei 5 lassen sie den Klang unverändert.
- Modell, wenn der Block eines hat: die Modelle desselben Ordners in alphabetischer Reihenfolge. Die Auswahl lädt es sofort, und Strg+Z gibt das vorherige zurück. So vergleicht man die Aufnahmen eines Tones am schnellsten.
- NAM-Ausgangsmodus: Roh oder Normalisiert.
- Mischung Eingang / Modell: wie viel vom Klang, der in den Block eintritt, so wie er vor dem Eingangs-Gain ist, neben dem Klang des Modells zu hören ist. Bei 100 %, dem Anfangswert, spielt das Modell allein; bei 50 % spielen beide voll; bei 0 % gibt der Block seinen Eingang unverändert weiter.

### Boost

- Voreinstellung: Cleaner Boost, Höhen-Boost oder Mitten-Boost setzen Typ und Gain auf einmal; wird einer davon geändert, wird es wieder zu Eigene Werte.
- Typ: Clean hebt nur den Pegel an; Höhen senkt die Bässe und Mitten betont die Mitten, beide mit sanfter Sättigung.
- Eingangs-Gain: wie stark der Boost den Pegel anhebt, um das Folgende anzutreiben.

### Delay

- Modus: Normal lässt den Ton, wo er ist; Ping-Pong schickt die Echos von einer Seite zur anderen; Versatz verzögert eine Seite etwas mehr als die andere.
- Zeit: die Zeit zwischen einer Note und ihrem Echo.
- Feedback: der Anteil jedes Echos, der als neues Echo zurückkommt; je größer er ist, desto länger dauern die Wiederholungen.
- Mix: das Verhältnis zwischen dem Originalklang und den Echos.
- Breite, in Ping-Pong und Versatz: die Trennung der Echos zwischen den beiden Seiten.
- Erstes Echo rechts, in Ping-Pong: Die Echos beginnen rechts.
- Abstand, in Versatz: um wie viel später das Echo der einen Seite nach dem der anderen ankommt; ein wenig verbreitert das Echo, mehr verdoppelt es.
- Rechts voraus, in Versatz: Das rechte Echo kommt zuerst an.
- Voreinstellung: setzt Modus, Zeit, Feedback und EQ auf einmal für einen bekannten Klang, etwa Slapback oder Bandecho; wird einer davon geändert, wird es wieder zu Eigene Werte.
- Mit Tempo synchronisieren: Die Zeit wird zu einem Notenwert, gewählt unter Notenwert. In einer Musiksoftware folgt das Plugin deren Tempo; sonst folgt das Delay seinem eigenen Tempo.
- Low-Cut und High-Cut der Wiederholungen: entfernen Tiefen und Höhen aus den Echos, bei jeder Wiederholung etwas mehr, wie ein Band oder ein analoges Delay.
- Bass-Kuhfilter, Mittenband und Höhen-Kuhfilter: heben oder senken Tiefen, Mitten und Höhen der Echos, jeweils mit ihrer Frequenz; das Mittenband hat auch seine Breite (Q). Bei 0 dB ist ein Band aus.
- Ein NAM-Modell auf einem Delay: Strg+M, dasselbe Tastenkürzel wie für einen NAM-Block, setzt ein Modell in die Schleife des Delays. Das erste Echo und jede Wiederholung durchlaufen es, wie eine Bandmaschine oder eine analoge Schaltung; der Originalklang nie, und ein Delay im Bypass spielt kein Modell. „Loop-Modell des Delays entfernen“ im Menü Block nimmt es weg.
- Drive und Pegel des Loop-Modells: wie stark die Echos das Modell antreiben, dann ihr Pegel danach. Das Modell gibt die Echos mit dem Pegel dessen wieder, was hineingeht, verfolgt während des Spiels: Sie sind nie lauter als Ihre Gitarre.

Mit einem Loop-Modell ist die kürzeste Zeit ein Audioblock.

### Hall

- Voreinstellung: setzt Typ, Abklingzeit, Dämpfung, Mix und Breite auf einmal für einen bekannten Klang, etwa Kleiner Raum oder Surf-Feder; wird einer davon geändert, wird es wieder zu Eigene Werte.
- Typ: Digital, Raum, Platte, Feder oder Konzertsaal.
- Abklingzeit: die Dauer des Halls.
- Höhendämpfung: Je stärker sie ist, desto dunkler klingt der Hall.
- Mix: das Verhältnis zwischen dem Originalklang und dem Hall.
- Breite: die Ausbreitung des Halls nach links und rechts; der Originalklang bewegt sich nicht.

### Modulation

Strg+Umschalt+M fügt eine hinzu. Ihr Typ wählt den Effekt; die Einstellungen, die er nicht nutzt, bleiben nicht verfügbar und behalten ihre Werte. Beide Chorus-Typen, Flanger und Vibrato ahmen eine analoge Eimerketten-Verzögerung nach, mit ihrem Kompander, ihrer begrenzten Bandbreite und ihrem Rauschen; der Phaser ahmt eine Kette von Allpass-Stufen nach; die Tremolos ahmen eine Lampe mit Fotowiderstand (optisch), eine Endstufe mit schwankendem Bias (Bias) oder eine Frequenzweiche nach, deren Tiefen und Höhen gegeneinander schwanken (harmonisch). Beide Chorus-Typen spielen immer in Stereo.

- Voreinstellung: Langsamer Chorus, Langsamer Phaser oder Verstärker-Tremolo setzen den Typ und alle Einstellungen außer der Breite auf einmal; wird eine davon geändert, wird es wieder zu Eigene Werte.
- Typ: Chorus, Dreistimmiger Chorus, Flanger, Phaser, Vibrato, Optisches Tremolo, Bias-Tremolo oder Harmonisches Tremolo.
- Rate: wie schnell der Effekt schwingt, in Hertz.
- Tiefe: wie weit er schwingt; bei 0 steht er still.
- Mix, für beide Chorus-Typen, Flanger und Phaser: das Verhältnis zwischen dem Originalklang und dem des Effekts.
- Feedback, für Flanger und Phaser: wie viel vom Klang des Effekts in ihn zurückkehrt; unter 0 kehrt er umgepolt zurück.
- Manual, für den Flanger: seine Verzögerung in der Mitte der Bewegung.
- Stufen, für den Phaser: 4, 6, 8 oder 12.
- Breite, für beide Chorus-Typen: wie weit die Stimmen links und rechts auseinanderliegen.
- Alter: die Abnutzung der Schaltung, je höher, desto dunkler, rauschender und unsteter; bei 0 ist sie sauber.
- Drive: wie stark der Klang die Schaltung in die Sättigung treibt, bei etwa gleichem Pegel.
- Kompander, für beide Chorus-Typen, Flanger und Vibrato: wie stark die Schaltung den Klang vor ihrer Verzögerung staucht und danach dehnt, sodass der Effekt mit dem Spiel atmet.

### Kompressor

Der Typ wählt zwischen einem Kompressor Pedal, mit wenigen einfachen Einstellungen, und einem Kompressor Studio. Jeder Typ behält seine Werte, wenn Sie zum anderen wechseln.

- Voreinstellung: setzt den Typ und seine Einstellungen auf einmal. Leicht, Sustain, Squash, Limiter und Gleichmäßiger Bass sind vom Typ Studio und lassen dessen Mix, wie er ist; Gleichmäßiger Rhythmus und Langes Sustain sind vom Typ Pedal. Der andere Typ erhält wieder seine Standardwerte. Wird eine dieser Einstellungen oder der Typ geändert, wird es wieder zu Eigene Werte.

In Pedal:

- Sustain: wie stark der Kompressor den Pegel ausgleicht und die Noten hält.
- Attack: Schnell erfasst den Anfang jeder Note; Langsam lässt den Anschlag des Plektrums durch.
- Mix: das Verhältnis zwischen dem Originalklang und dem komprimierten Klang.
- Pegel: der Ausgangspegel, um auszugleichen, was die Kompression wegnimmt.

In Studio:

- Schwelle: der Pegel, oberhalb dessen der Kompressor den Ton absenkt.
- Ratio: die Stärke der Absenkung; bei 4 kommen 4 dB über der Schwelle als 1 dB heraus.
- Attack: wie schnell der Kompressor reagiert.
- Release: wie schnell er wieder loslässt.
- Ausgangs-Gain: der Pegel nach der Kompression.
- Mix: das Verhältnis zwischen dem Originalklang und dem komprimierten Klang.

### Noise-Gate

- Voreinstellung: Sanftes Noise-Gate oder Straffes Noise-Gate setzen Schwelle, Release, Haltezeit und Bereich auf einmal; wird eine dieser Einstellungen geändert, wird es wieder zu Eigene Werte.
- Schwelle: der Pegel, den das Signal erreichen muss, damit sich das Gate öffnet; darunter schließt es sich und bringt das Rauschen zum Schweigen.
- Release: wie schnell sich das Gate schließt.
- Haltezeit: wie lange das Gate offen bleibt, um das Ende der Noten nicht abzuschneiden.
- Bereich: wie stark das Gate den Ton absenkt, wenn es geschlossen ist.

### Faltung

- Pegel: der Pegel der Impulsantwort allein.
- Mix: das Verhältnis zwischen dem Originalklang und der Antwort.

### Equalizer

Sechs Bänder, anfangs alle neutral: Ein neutraler Equalizer verändert den Klang nicht. Das erste ist das Bass-Kuhfilter, das alles unter seiner Frequenz anhebt oder absenkt, das letzte das Höhen-Kuhfilter, alles darüber; die vier Bänder dazwischen das, was um ihre Frequenz liegt. Die Einstellungen eines Bands oder eines Kuhfilters tragen seine aktuelle Frequenz im Namen: „Gain, Band 850 Hz“, „Gain, Bass-Kuhfilter 120 Hz“.

- Voreinstellung: Mehr Präsenz, Straffere Bässe oder Solo-Mitten setzen alle Bänder auf einmal; wird eines davon geändert, wird es wieder zu Eigene Werte.
- Frequenz, Bass-Kuhfilter, Band 2 bis 5 und Höhen-Kuhfilter: von 20 bis 20000 Hz.
- Gain: von -15 bis +15 dB; bei 0 dB ist das Band oder das Kuhfilter aus.
- Breite, für die vier mittleren Bänder: niedrig ist das Band breit und sanft, hoch schmal.

### Stereo-Verbreiterer

Er macht einen Monoklang breit: Was über seiner Trennfrequenz liegt, kommt rechts etwas später an, mit einer Verzögerung, die langsam schwankt, und die Tiefen bleiben in der Mitte. Meist steht er am Ende der Kette. Ein Klang, der schon stereo ist, behält seine beiden Seiten.

- Voreinstellung: Leichte Verbreiterung oder Verbreiterung für Kopfhörer setzen Breite und Trennfrequenz auf einmal; wird eine davon geändert, wird es wieder zu Eigene Werte.
- Breite: von 0 bis 100 %; bei 0 % geht der Klang unverändert durch.
- Trennfrequenz: von 32,5 bis 520 Hz; darunter bleibt der Klang in der Mitte.

### Pitch-Shifter

Er transponiert den Klang um bis zu zwei Oktaven nach unten oder oben. Meist steht er am Anfang der Kette. Er verzögert den Klang, wie ein Harmonizer und, viel weniger, ein NAM-Block bei eingeschaltetem Oversampling der NAM-Modelle: Ihre Musiksoftware erfährt seine Verzögerung und gleicht sie aus, und ein paralleler Abschnitt wartet auf ihn.

- Voreinstellung: setzt Transposition, Analysefenster und Mix auf einmal für ein bekanntes Intervall, etwa Oktave darunter oder Dopplung mit Quinte; wird einer davon geändert, wird es wieder zu Eigene Werte. Eine Transposition spielt allein; eine Dopplung behält die Gitarre und fügt jeder Note ihr Intervall hinzu, darüber, außer der Dopplung mit tiefer Oktave, die wie ein Oktavpedal die Oktave darunter hinzufügt: ein festes Intervall, das keiner Tonart folgt, sodass eine Terz nur auf einigen Noten einer Tonleiter stimmt.
- Transposition: von -24 bis 24 Halbtöne; Auf und Ab ändern um einen Halbton, Bild auf und Bild ab um eine Oktave, und ein Dezimalwert kann eingetippt werden.
- Analysefenster: 20, 30, 40 oder 60 ms; länger folgt es tiefen Noten besser und verzögert den Klang mehr.
- Mix: das Verhältnis zwischen dem Originalklang und dem transponierten.
- Anschlag für die Wiedergabe ausrichten: Deaktiviert kommt eine Note so früh wie möglich unter den Fingern; aktiviert liegt sie genau in der Zeit, wenn Sie eine Aufnahme abspielen, kommt beim Spielen aber später. Musiksoftware nimmt meist die unbearbeitete Gitarre auf und schickt die Aufnahme bei jeder Wiedergabe erneut durch das Plugin, wobei sie die Spur um die Verzögerung vorzieht, die der Block angibt: Eine Note, die früher als diese Verzögerung käme, läge dann vor den anderen Spuren. Das Kontrollkästchen ist im Plugin anfangs aktiviert und im lokalen Tab deaktiviert, wo nichts die Verzögerung ausgleicht. Sobald Sie es ändern, wird Ihre Wahl mit der Kette gespeichert und folgt ihr überallhin.

### Harmonizer

Er fügt Ihrem Spiel eine zweite Stimme hinzu, in einem Intervall, das der Tonart des Stücks folgt: In e-Moll ist die Terz über E ein G, drei Halbtöne höher, die über Fis ein A, ebenfalls drei Halbtöne höher, die über G aber ein H, vier Halbtöne höher. Er verzögert den Klang so stark wie ein neuer Pitch-Shifter; Ihre Musiksoftware erfährt seine Verzögerung und gleicht sie aus, und ein paralleler Abschnitt wartet auf ihn.

- Voreinstellung: setzt Intervall, Richtung und Mix auf einmal, etwa Terz darüber für Zwillingsgitarren oder Quinte darüber für einen Powerchord; wird einer davon geändert, wird es wieder zu Eigene Werte. Leise Terz darüber hält die Stimme hinter der Gitarre. Grundton und Tonleiter bleiben die des Stücks.
- Grundton: die Note, nach der die Tonart benannt ist, anfangs E.
- Tonleiter: Dur, Natürliches Moll, Dorisch oder Harmonisches Moll, anfangs natürliches Moll.
- Intervall: Terz, Quarte, Quinte oder Sexte, in Tönen der Tonleiter gezählt.
- Richtung: die Stimme Darüber oder Darunter, von der gespielten Note aus.
- Mix: das Verhältnis zwischen dem Originalklang und der zusätzlichen Stimme. Bei 100 % ist nur die Stimme zu hören.
- Tiefster Ton: darunter erhält ein Ton keine Stimme, und der Originalklang spielt allein, sodass ein Riff auf den tiefen Saiten ohne Harmonie bleibt; bei 100 % Mischung ist nichts zu hören. Zu Beginn Gis 1, der tiefste, den er bei einem Kammerton von 440 Hz erkennt: jeder Ton erhält eine Stimme.
- Reine Intervalle: aktiviert nimmt die Stimme das reine Verhältnis ihres Intervalls an, 5/4 für eine große Terz, 3/2 für eine Quinte, und verschmilzt ohne Schwebungen mit dem gespielten Ton; anfangs deaktiviert, nimmt sie die Intervalle einer gestimmten Gitarre an.
- Kammerton A4: die Frequenz des A, auf das Ihre Gitarre gestimmt ist, von 392 bis 494 Hz, anfangs 440 Hz. Stellen Sie ihn auf Ihre Stimmung ein, etwa 432 oder 415 Hz, und der Harmonizer erkennt Ihre Töne.
- Gleiten: von 0 bis 1000 ms, die Zeit, in der die Stimme von einer Note zur nächsten gleitet; bei 0, dem Anfangswert, springt sie sofort. Eine Note nach einer Pause beginnt auf ihrer eigenen Stimme.
- Klang der Stimme: von -12 bis 12 dB, macht die Stimme unter 0, dem Anfangswert, dunkler und darüber heller, indem ihre Höhen abgesenkt oder angehoben werden; die Gitarre bleibt unverändert.
- Formanten korrigieren: angekreuzt behält die Stimme den Klang der Gitarre, statt nach oben dünner oder nach unten dumpfer zu werden; zu Beginn nicht angekreuzt.
- Auf dem cleanen Klang erkennen: angekreuzt erkennt der Harmonizer den Ton an der Gitarre, wie sie in die Kette kommt, vor jedem Block, und transponiert weiterhin den Klang, der bei ihm ankommt; hinter einer Verzerrung wird der Ton so schnell erkannt wie ohne sie. Ein Block davor, der den Klang verzögert, etwa ein Pitch-Shifter, verschiebt den erkannten Ton nicht; auch in einer parallelen Spur ist es der Ton am Eingang der Kette. Zu Beginn nicht angekreuzt.

„Grundton durch Spielen eines Tons festlegen“ im Menü Block gibt dem ausgewählten Harmonizer den Grundton des Tons, den Sie spielen, statt ihn in der Liste zu wählen: Spielen Sie einen Ton und lassen Sie ihn klingen, der Harmonizer sagt den gewählten Grundton an. Strg+Z stellt den vorherigen wieder her; Escape beendet das Zuhören, ohne etwas zu ändern. Wird binnen zehn Sekunden kein Ton erkannt, ändert sich nichts. Der Befehl braucht laufenden Ton und ist nicht verfügbar bei einem Harmonizer im Bypass, während der Not-Stummschaltung und während eine Datei probegehört wird.

Er folgt jeweils einer einzelnen Note: Ein Akkord bekommt keine oder eine falsche Stimme. Die Stimme setzt kurz nach dem Anschlag ein, sobald die Note erkannt ist, bei tiefen Noten etwas später. Er erkennt Noten oberhalb von 50 Hz: bei einem Kammerton von 440 Hz ist die tiefste Gis 1, mit 52 Hz, weit unter dem tiefen E einer Gitarre; darunter, und solange keine Note erkannt ist, erklingt nur das Original, und bei 100 % Mix ist nichts zu hören. Eine Note außerhalb der Tonleiter bekommt das Intervall des nächsttieferen Tons der Tonleiter.

## Parallel spielen

Ein paralleler Abschnitt teilt den Ton auf mehrere Pfade auf, die gleichzeitig spielen. Seine Pfade liegen auf der zweiten Ebene des Baums, und ihre Blöcke auf der dritten.

Strg+Umschalt+B öffnet das Dialogfeld „Block parallel hinzufügen“. Auf einem Block der ersten Ebene erstellt es einen Abschnitt „Parallel“ mit zwei Pfaden: den ursprünglichen Block im ersten, den neuen im zweiten. Auf einem Pfad oder einem Block in einem Pfad fügt es nach diesem einen Pfad hinzu; auf einem Abschnitt einen letzten Pfad. Ein Abschnitt hat höchstens acht Pfade, und ein Pfad enthält keinen Abschnitt.

Strg+D, auf dem Mac Befehl+D, dupliziert parallel: Die Kopie des ausgewählten Blocks kommt in einen neuen Pfad neben seinem eigenen und erhält den Fokus. Auf einem Block der ersten Ebene bilden der Block und seine Kopie einen Abschnitt „Parallel“, jeder in seinem eigenen Pfad. Auf einem Pfad ist die Kopie der ganze Pfad, mit seinen Blöcken und seinen Einstellungen. Ein Abschnitt wird nicht parallel dupliziert: Kopieren Sie ihn und fügen Sie ihn dann ein. Strg+Z macht alles in einem Schritt rückgängig.

Alt+Nach-links und Alt+Nach-rechts verschieben einen Block an das Ende des vorherigen oder nächsten Pfads. Ein geleerter Pfad verschwindet. Ein Abschnitt, der auf einen Pfad geschrumpft ist, gibt seine Blöcke an die Kette zurück, wenn weder der Abschnitt noch dieser Pfad im Bypass oder eingestellt ist. All das wird in einem Schritt rückgängig gemacht.

Die Einstellungen eines Pfads:

- Lautstärke des Pfads: sein Pegel in der Mischung des Abschnitts.
- Panorama: In der Mitte spielen beide Seiten mit voller Lautstärke; zu einer Seite hin wird die andere leiser, bis zur Stille bei 100 %. Von der Kette aus verschieben Strg+Umschalt+Nach-links und Strg+Umschalt+Nach-rechts es, Strg+Umschalt+Pos1 setzt es auf die Mitte zurück.
- Polarität umkehren: kehrt die Wellenform des Pfads um.
- Diesen Pfad stummschalten: bringt ihn zum Schweigen, ohne ihn zu entfernen.
- Diesen Pfad solo schalten: bringt die anderen Pfade des Abschnitts zum Schweigen.
- Verzögerung des Pfads: verschiebt seinen Ton zeitlich gegenüber den anderen Pfaden.

Die Einstellung des Abschnitts, „Verzögerungs- und Polaritätsunterschiede ausgleichen“, anfangs aktiviert, verzögert die schnellsten Pfade und dreht die invertierten zurück, nach der Messung ihrer Modelle, damit sie sich nicht gegenseitig auslöschen. Ein Modell, dessen Verzögerung oder Polarität nicht eindeutig ist, bleibt, wie es ist. „Polarität umkehren“ eines Pfads kommt zu dieser Korrektur hinzu.

Strg+Umschalt+L gibt den Pfaden eines Abschnitts den gleichen Pegel: Namplivi sagt „Spielen Sie“, hört einige Sekunden Spiel an, stellt dann die Lautstärke jedes Pfads so ein, dass alle auf ihrem mittleren Pegel liegen, und sagt die Lautstärken. Stummgeschaltete Pfade und solche im Bypass bleiben, wie sie sind. Der Befehl wirkt auf den Abschnitt, der die Auswahl enthält; auf einem Pfad erreicht Tab zuerst seine Schaltfläche „Pfade angleichen“. Der Ton muss laufen. Esc beendet das Zuhören, und Strg+Z macht das Ergebnis in einem Schritt rückgängig.

## Das Stimmgerät

Strg+T, auf dem Mac Befehl+T, öffnet das Stimmgerät in einem Dialog; das Stimmgerät läuft, bis der Dialog geschlossen wird, und das Audio startet, falls es gestoppt war. Das Stimmgerät hört die Gitarre immer vor der Kette. Es hört auch einen Bass, bis hinunter zum tiefen H eines Fünfsaiters. Standardmäßig hören Sie nur den Referenzton, ohne Ihre Gitarre.

Schlagen Sie eine Saite an. Das Stimmgerät sagt die nächstgelegene Note und spielt sie, solange die Saite klingt: Das ist der Referenzton. Drehen Sie den Stimmwirbel, bis Ihre Saite wie er klingt. Je näher Sie kommen, desto voller wird der Klang: Eine Note eine Oktave höher setzt ein, wenn Sie nah dran sind, dann eine zweite, zwei Oktaven höher, sobald die Saite gestimmt ist. Wenn Sie alle drei hören, ist die Saite gestimmt.

Diese Erklärung öffnet sich von selbst, wenn Sie das Stimmgerät zum ersten Mal öffnen. Zweimal F1 in seinem Dialog öffnet sie wieder.

Der Dialog enthält:

- Gehörte Note: die Note und wie weit die Gitarre davon entfernt ist, zum Beispiel „A 2, 4 Cent zu hoch“;
- Note ansagen: sagt sie sofort an;
- Noten ansagen, anfangs aktiviert: Jede gespielte Note wird angesagt, sobald ihre Tonhöhe stabil ist, danach ihre Abweichung erneut, wenn sie sich ändert;
- Abweichung ansagen, anfangs aktiviert: deaktiviert, wird nur der Name der Note angesagt;
- Was zu hören ist: nur der Referenzton (anfangs), der Referenzton und die trockene Gitarre oder der Referenzton und die Kette;
- die Wellenform des Referenztons: Rechteck, Sägezahn (anfangs), Sinus oder Dreieck;
- der Kammerton A4, von 400 bis 480 Hz, anfangs 440 Hz;
- die Stimm-Schwelle, von 1 bis 10 Cent, anfangs 3;
- die Notenhaltezeit, von 50 bis 500 ms, anfangs 100: wie lange eine neue Note anhalten muss, bevor das Stimmgerät sie übernimmt;
- die Lautstärken des Referenztons, seines Grundtons und seiner zwei Oktaven.

Jede Einstellung gilt sofort und bleibt für das nächste Mal erhalten. Um die Bundreinheit einzustellen, stimmen Sie die leere Saite und spielen Sie sie dann im 12. Bund: Die Abweichung sagt, in welche Richtung der Saitenreiter zu verschieben ist.

## Eine Kette speichern und öffnen

Strg+S speichert die Kette; beim ersten Mal fragt Namplivi, wohin. Strg+Umschalt+S speichert sie in einer anderen Datei. Strg+O öffnet eine gespeicherte Kette. Strg+N leert die Kette. Kettendateien haben die Endung `.namplivi` und kommen standardmäßig nach `Documents\Namplivi\Chains`, auf dem Mac nach `~/Documents/Namplivi/Chains`.

Namplivi bringt Beispielketten als Ausgangspunkt mit, im Unterordner `examples` des Kettenordners. Sie spielen die Beispielmodelle. Namplivi stellt sie bei jedem Start wieder her und speichert nie etwas in diesem Unterordner: Strg+S bei einem Beispiel oder die Frage nach seinen Änderungen fragt, wo Ihre Version unter Ihren Ketten gespeichert werden soll.

Strg+O öffnet die Kettenauswahl, mit dem Fokus auf der Liste. Sie wird bedient wie der Modellbrowser: Ordner, Suche, Ordnerstruktur, Liste, Details. Die Details der ausgewählten Kette nennen ihre Blöcke in Reihenfolge, mit den Pfaden der parallelen Abschnitte, die Modelle und Impulsantworten, die sie spielt, die nicht gefundenen und das Änderungsdatum der Datei. Die Suche durchsucht auch diese Details: Der Name eines Modells findet die Ketten, die es spielen. Eingabe öffnet die ausgewählte Kette, Esc lässt Ihre, wie sie ist. Eine beschädigte Datei steht mit dem Grund in der Liste; sie lässt sich nicht öffnen. „Datei öffnen…“ geht über den Dialog des Systems. Das Kontrollkästchen „Vorhören“, anfangs nicht angehakt, spielt die ausgewählte Kette anstelle Ihrer, sobald die Pfeiltasten auf ihr anhalten; Esc gibt Ihre zurück. Eine Kette, die nicht spielen kann, nennt den Grund in ihren Details.

Datei, Zuletzt geöffnete Projekte führt die neun zuletzt geöffneten oder gespeicherten Ketten auf, die neueste zuerst; eine Ziffer öffnet eine davon. Datei, Nächstes Projekt und Vorheriges Projekt gehen die Ketten im Ordner der geöffneten Kette in alphabetischer Reihenfolge durch und halten an den Enden an.

Die Datei speichert die Kette, ihre Namen und ihre Einstellungen sowie eine Kopie ihrer Modelle und Impulsantworten: Sie öffnet sich auf jedem Computer, auch wenn Sie diese Dateien verschieben oder löschen. Ist ein Modell oder eine Impulsantwort beim Speichern nicht zu finden, speichert Namplivi den Rest und nennt, was fehlt; beim nächsten Speichern kommt es hinzu, wenn es wieder da ist. Die Datei speichert nicht die Audiokonfiguration, die zum Computer gehört. Wenn ein Speichern die Datei ändert, wird die vorherige Version zu einer `.bak`-Datei. Ist von der gespeicherten Kette nichts mehr übrig, fragt Strg+S nach dem Speicherort, um sie nicht zu ersetzen.

Beim Öffnen einer Kette wird eine Datei, die noch an ihrem Platz ist, von dort gespielt; sonst legt Namplivi die Kopie der Kette in einen eigenen Ordner. Enthält die Kette keine Kopie, sucht Namplivi die Datei neben der Kette, dann in Ihrem Ordner für Modelle oder für Impulsantworten, auch unter einem anderen Namen. Es nennt, was es nicht findet, mit den betroffenen Blöcken; der Rest der Kette öffnet sich. Gibt ein Modell seine Abtastrate nicht an, fragt Namplivi nach Ihrer Zustimmung, auch wenn der Autor der Kette seine gegeben hat; ohne sie wird die Kette nicht geöffnet.

Eine beschädigte Datei wird abgelehnt, und die geöffnete Kette ändert sich nicht. Frühere Versionen von Namplivi öffnen die Ketten nicht, die diese Version speichert; diese Version öffnet deren Ketten.

Vor Strg+N, Strg+O oder dem Schließen von Namplivi fragt Namplivi, ob die Änderungen gespeichert werden sollen, wenn die Kette ungespeicherte Änderungen hat. Im Tab einer Spur fragen Strg+N und Strg+O nichts: Strg+Z macht rückgängig. Während eines Updates fragt Namplivi nichts: Es legt die Änderungen beiseite und gibt sie beim nächsten Start zurück.

Beim Start öffnet Namplivi die Kette wieder, die beim Schließen geöffnet war. War der Ton an, startet er von selbst wieder; mit F5 gestoppt, bleibt er gestoppt; unter der Not-Stummschaltung kommt er stumm zurück. Nach einem unerwarteten Ende stellt Namplivi Ihre Kette mit ihren nicht gespeicherten Änderungen wieder her und sagt es; der Ton wartet dann auf F5. Gibt es keine Kette zum Wiederöffnen, öffnet es wie beim ersten Start die Beispielkette Queen of Clean.

## Blockvoreinstellungen

Eine Voreinstellung bewahrt den Klang eines Blocks: seine Einstellungen und sein Modell oder seine Impulsantwort. Im Menü Block öffnet „Block als Voreinstellung speichern…“ den Speicherdialog des Systems, im Ordner des Blocktyps und mit dem Namen des Blocks: Ändern Sie beides nach Belieben; er fragt nach, bevor eine Datei ersetzt wird. „Voreinstellung laden…“ (Strg+P) öffnet denselben Browser wie die NAM-Modelle, bei den Voreinstellungen vom Typ des ausgewählten Blocks, danach im letzten Ordner, aus dem eine Voreinstellung geladen wurde. Die Details nennen den Blocktyp jeder Voreinstellung und das Modell oder die Impulsantwort, die sie lädt; Vorhören lässt sie in der Kette hören. Die gewählte Voreinstellung ersetzt die Einstellungen des Blocks: Er behält seinen Namen und bleibt aktiv oder im Bypass. Eine Voreinstellung für einen anderen Blocktyp wird abgelehnt. „Aus Voreinstellung hinzufügen…“ (Strg+Umschalt+A) öffnet den Browser im Ordner der Voreinstellungen, dessen Unterordner die Blocktypen sind, und fügt die gewählte als neuen aktiven Block mit ihrem Namen dort hinzu, wo Strg+B einen Block hinzufügen würde. Strg+Z macht ein Laden oder Hinzufügen in einem Schritt rückgängig.

Eine Voreinstellung enthält weder ihr Modell noch ihre Impulsantwort, nur deren Ort und Fingerabdruck. Wurde eine davon verschoben oder geändert, gilt der Rest der Voreinstellung, und Namplivi sagt, welche Datei übergangen wurde.

Namplivi bringt eigene Voreinstellungen mit. Die der Effekte stehen in der Liste Voreinstellung jedes Blocks, der ersten seiner Einstellungen; wird ein Block als Voreinstellung gespeichert, bleibt darin die gewählte erhalten.

Voreinstellungen liegen in `Documents\Namplivi\Presets` (auf dem Mac `~/Documents/Namplivi/Presets`), ein Ordner pro Blocktyp. Im Menü Datei, Ordner öffnen, öffnet „Ordner der Voreinstellungen öffnen“ ihn, um Voreinstellungen umzubenennen, zu löschen oder zu kopieren.

## TONE3000

TONE3000 ist eine kostenlose Website mit Modellen und Impulsantworten. Sie verlangt ein Konto, ebenfalls kostenlos. Strg+Umschalt+T öffnet das TONE3000-Fenster von Namplivi.

### Anmelden

„Bei TONE3000 anmelden“ öffnet Ihren Browser; sobald Sie angemeldet sind, schickt er Sie zu Namplivi zurück. Wenn das nicht funktioniert, zeigt „Mit einem Code anmelden“ einen Code, den Sie auf der Anmeldeseite von TONE3000 eintippen: „Code kopieren“ kopiert ihn, „Anmeldeseite öffnen“ kopiert ihn und öffnet die Seite, in der der Code bereits eingetragen ist. Namplivi bewahrt die Anmeldung in der Windows-Anmeldeinformationsverwaltung auf, auf dem Mac in Ihrem Anmeldeschlüsselbund. TONE3000, Von TONE3000 abmelden vergisst sie.

### Suchen

- Tabs, je eine Liste: Suche, Favoriten, Im Trend, Neu, Meine Downloads bei TONE3000 oder Meine Sounds, die Sie dort veröffentlicht haben. Links und Rechts wechseln auf den Tabs von einem zum anderen, Strg+Tab und Strg+Umschalt+Tab von überall im Fenster.
- Typ: NAM-Modelle, Impulsantworten oder Alle.
- Gerät: Kontrollkästchen für Alle, das alle anderen an- oder abwählt, Verstärker und Box, Verstärkertopteil, Box, Pedal, Studiogerät, Akustischer Raum, Experimentell. Leertaste aktiviert, Eingabe lädt die Liste neu. Ist kein Kästchen aktiviert, gilt das wie alle.
- Architektur: A2, A1 oder Eigene.
- Filtern, in Suche, Favoriten, Meine Downloads und Meine Sounds: einige Wörter, dann Eingabe.
- Sortieren nach, nur in Suche: Relevanz, Im Trend, Neueste oder Am häufigsten heruntergeladen.
- Nur verifizierte Ersteller: die Sounds der Ersteller, die TONE3000 verifiziert hat.
- Nur kalibrierte Modelle, bei einer Suche nach Modellen: die Sounds mit einem Modell, das den Pegel seiner Aufnahme angibt.

Die Liste „Sounds“ zeigt die Ergebnisse, und „Sound-Details“ die Details des ausgewählten Sounds: Ersteller, Marken, Tags, Lizenz, Anzahl der Modelle, Beschreibung. „Seite des Sounds auf TONE3000 öffnen“ öffnet seine Seite im Browser. Strg+D fügt den Sound Ihren Favoriten hinzu oder entfernt ihn daraus.

### Herunterladen

Aus der Liste lädt die Schaltfläche nach den Sounddetails den ausgewählten Sound herunter, ohne ihn zu öffnen. „Herunterladen“ holt den ganzen Sound, „Die fehlenden Modelle herunterladen“ nur, was nicht auf Ihrer Festplatte ist, und „Erneut herunterladen“ ersetzt alles, wenn Sie zustimmen.

Eingabe öffnet einen Sound. Aktivieren Sie mit Leertaste die Modelle, die Sie möchten, und wählen Sie dann die Download-Schaltfläche, die sagt, was sie holen wird. Ein bereits heruntergeladenes Modell trägt den Vermerk „bereits heruntergeladen“. Ein bereits heruntergeladenes Modell wird nur mit Ihrer Zustimmung ersetzt. Esc bricht einen laufenden Download ab, geht dann zurück und schließt dann das Fenster.

Die Modelle kommen in Ihren Modellordner, die Impulsantworten in Ihren Impulsantwortordner, jeder Sound in einen eigenen Ordner mit dem Namen „Ersteller - Titel“.

### Anhören und laden

„Anhören“ spielt den ausgewählten Sound anstelle des ausgewählten Blocks Ihrer Kette. Die Kette ändert sich nicht, und nichts bleibt auf Ihrer Festplatte. Die Schaltfläche heißt dann „Anhören beenden“; auch ein anderer gewählter Sound oder das Schließen des Fensters beendet es.

„In den ausgewählten Block laden“ und „Als neuen Block hinzufügen“ setzen den Sound in Ihre Kette, laden ihn zuvor herunter, falls er nicht auf Ihrer Festplatte ist, und schließen dann das Fenster. Aus der Liste nehmen diese drei Schaltflächen das erste Modell der gewählten Architektur; in einem geöffneten Sound das Modell, auf dem Sie stehen.

### Einen Download löschen

In Meine Downloads bei TONE3000 schickt Entf, oder das Kontextmenü, die Dateien des ausgewählten Sounds in den Papierkorb. Wenn Ihre Kette sie noch verwendet, fragt Namplivi zuerst und nennt die Blöcke: Sie verlieren ihre Datei, und ein Faltungsblock wird gelöscht. Der Sound bleibt in dieser Liste, die Ihrem Konto gehört.

## Das Plugin in einer Musiksoftware

Unter Windows legt das Installationsprogramm das VST3-Plugin in den VST3-Ordner von Windows. Auf dem Mac installiert die Anwendung das VST3-Plugin bei jedem Start in Ihren VST3-Ordner, wenn es fehlt oder von ihrem eigenen abweicht, und trägt eine Audio Unit Version 3 in sich, die macOS in ihr findet: Logic und GarageBand laden nur die Audio Unit. Fügen Sie den Effekt Namplivi auf einer Spur Ihrer Musiksoftware ein.

Das Fenster des Plugins hat eine Schaltfläche „In Namplivi bearbeiten“. Sie startet die Anwendung, wenn sie nicht geöffnet ist, und öffnet darin einen Tab für diese Spur. Der Tab trägt den Namen der Spur, gefolgt vom Namen der Musiksoftware, wenn sie ihn angibt; benennt die Software die Spur nicht, heißt er „Instanz 1“, „Instanz 2“. In diesem Tab bauen Sie die Kette wie im lokalen Tab auf.

Strg+Tab und Strg+Umschalt+Tab wechseln von einem Tab zum anderen, Strg+1 bis Strg+9 gehen zu einem Tab nach seiner Position. Strg+F4 schließt den Tab einer Spur; der lokale Tab wird nicht geschlossen.

Der Tab einer Spur hat unter den globalen Einstellungen eine Einstellung „Eingangsmodus“: Mittelwert beider Kanäle, Nur links, Nur rechts oder Dual-Mono.

Die Musiksoftware startet das Audio und verwaltet die Geräte: F5 hat in diesem Tab keine Funktion, und F4 stellt dort nur den maximalen Eingangspegel Ihres Interfaces und das Oversampling der NAM-Modelle ein. Sie kann zwei Einstellungen des Plugins automatisieren, Eingangs-Gain und Ausgangslautstärke. Die Kette wird mit dem Projekt der Musiksoftware gespeichert; in diesem Tab speichert Strg+S eine Kopie davon in einer Datei.

Im Tab einer Spur öffnet Strg+T dasselbe Stimmgerät, das im Plugin läuft: Es hört den Eingang der Spur und spielt seinen Referenzton in der Spur. Es stoppt, wenn der Dialog geschlossen wird oder die Verbindung zur Anwendung endet, und spielt bei einem Offline-Export keinen Referenzton.

Eine Instanz, die mit keiner Anwendung verbunden ist, hat keine Not-Stummschaltung: Verwenden Sie dann die Befehle Ihrer Musiksoftware.

Wenn der Ausgang den maximalen Pegel überschreitet, begrenzt das Plugin den Klang nicht: Senken Sie die Spur in Ihrer Musiksoftware ab, und der Klang ist unversehrt. Ist die Instanz mit keiner Anwendung verbunden, sagt das Plugin über Ihren Screenreader, um wie viel der Ausgang darüber liegt, und wiederholt es nur, wenn die Überschreitung um mindestens 1 dB zunimmt; sein Fenster behält es im Feld „Fehler“. Optionen, Übersteuerungen ansagen in Namplivi schaltet auch diese Ansage ab, sofort auch in den bereits geöffneten Instanzen. Auf dem Mac fragt macOS einmal, ob Namplivi VoiceOver steuern darf: Die Audio Unit braucht das, um zu sprechen. Das VST3-Plugin spricht im Namen Ihrer Musiksoftware: Hinter einer anderen Anwendung hören Sie es nur, wenn diese Software die Berechtigung hat.

Die Anwendung und das Plugin müssen dieselbe Version haben. Unter Windows richtet das Installationsprogramm beide zusammen ein und bittet Sie, Ihre Musiksoftware zu schließen, wenn sie das Plugin verwendet; auf dem Mac bringt die Anwendung ihre Plugins beim Start auf den neuesten Stand.

## Die Einstellungen der Anwendung

### Audio

F4 öffnet die Audiokonfiguration:

- ASIO-Treiber, und die Schaltfläche „Treiber-Bedienfeld…“, die die Einstellungen des Treibers öffnet;
- Maximaler Eingangspegel in dBu, optional: siehe unten;
- Abtastrate in Hertz; die Kette läuft immer mit 48 kHz, und Namplivi wandelt die anderen Abtastraten um;
- Angeforderte Periode in Samples;
- Eingangskanal;
- Ausgangsgerät: die Ausgänge des ASIO-Treibers oder ein Windows-Gerät, das Latenz hinzufügt;
- Linker Ausgangskanal und Rechter Ausgangskanal;
- die Schaltfläche „Testton“, die einen kurzen Ton links, dann rechts spielt, mit den angezeigten Einstellungen, angewendet oder nicht;
- Oversampling der NAM-Modelle: siehe unten;
- die Schaltflächen „Geräte aktualisieren“, „Übernehmen“ und „Abbrechen“.

Namplivi behält diese Konfiguration für die nächsten Starts. Verschwindet der Treiber, zum Beispiel wenn das Interface ausgesteckt wird, öffnet Namplivi ihn von selbst wieder, sobald er zurückkommt. Es merkt sich auch die Abtastrate, die Periode und die Kanäle, die zuletzt mit jedem Gerät verwendet wurden, und stellt sie wieder ein, wenn Sie das Gerät erneut wählen.

Mit dem maximalen Eingangspegel steuert Namplivi ein NAM-Modell so an wie bei seiner Aufnahme. Das Datenblatt Ihres Interfaces gibt ihn für den Instrumenteneingang an, meist mit dem Gain auf Minimum; er gilt nur für diese Stellung des Gain-Reglers. Namplivi stellt dann den Pegel vor jedem Modell ein, das seinen eigenen angibt; folgen mehrere NAM-Blöcke aufeinander, wird nur der erste so eingestellt, außer wenn der vorige seinen echten Pegel weitergibt. Das tut ein NAM-Block, auf den ein weiterer folgt, im Modus Roh wie im Modus Normalisiert, wenn sein Modell seinen Ausgangspegel und das nächste Modell seinen Eingangspegel angibt: Er spielt dann mit diesem echten Pegel statt mit dem seines Modus, und das nächste Modell wird wie in Wirklichkeit angesteuert. Sonst spielt ein Block im Modus Roh mit dem Pegel, mit dem er aufgenommen wurde. Der letzte NAM-Block behält seinen Modus. Dieser Pegel wird für jedes Interface gemerkt, und auch die Instanzen des Plugins verwenden ihn. Wenn Sie ihn nicht kennen, lassen Sie das Feld leer und stellen Sie Ihren Pegel mit dem Gain-Regler Ihres Interfaces ein.

Das Oversampling der NAM-Modelle berechnet sie mit der 2-, 4- oder 8-fachen Abtastrate der Kette. Eine starke Verzerrung erzeugt sehr hohe Frequenzen, die die normale Rate nicht fassen kann: Sie kommen tiefer zurück, als falsche Töne. Je höher die Zahl, desto weniger bleiben davon, aber der Prozessor arbeitet für jeden NAM-Block etwa um dieses Vielfache mehr; wenn der Ton knackt, wählen Sie eine kleinere Zahl. Modelle vom Typ LSTM bleiben bei der normalen Rate. Die Instanzen des Plugins verwenden diese Einstellung ebenfalls. Zu Beginn steht sie auf „Nein“.

Strg+I öffnet das Fenster „Audio- und Modellstatus“: den tatsächlichen Treiber, die tatsächliche Abtastrate und Periode, die Gesamtlatenz, die Spitze des Eingangs, die des Ausgangs unter oder über der Übersteuerung, die Last, die jedes Blocks von der höchsten zur niedrigsten, die Fehler und das Modell des ausgewählten Blocks. Esc schließt es.

Strg+L öffnet die numerische Messanzeige des ausgewählten NAM-Blocks. „Zwei Sekunden messen“ misst die Pegel am Eingang von Namplivi, am Eingang des Modells und am Ausgang des Blocks. Im lokalen Tab muss das Audio gestartet sein; im Tab einer Spur muss die Wiedergabe Ihrer Musiksoftware laufen.

### Sprache

Namplivi spricht Deutsch, Englisch, Spanisch, Französisch, Italienisch, Japanisch und brasilianisches Portugiesisch. Unter Windows übernimmt es die Sprache von Windows, oder Englisch, wenn Windows eine andere spricht. Auf dem Mac übernimmt es die erste der in macOS eingestellten bevorzugten Sprachen, die es spricht, oder Englisch, wenn es keine davon spricht. Das Untermenü Optionen, Sprache wechselt sie sofort, und Namplivi merkt sich Ihre Wahl.

### Ordner

Namplivi legt Ihre Dateien im Namplivi-Ordner Ihrer Dokumente ab: Ketten in `Documents\Namplivi\Chains`, Modelle in `Documents\Namplivi\Models`, Impulsantworten in `Documents\Namplivi\Impulse responses` und Blockvoreinstellungen in `Documents\Namplivi\Presets`; auf dem Mac in denselben Ordnern unter `~/Documents/Namplivi`. Auch die Downloads von TONE3000 kommen dorthin. Für Dateien, die anderswo liegen, wählen Sie einen anderen Ordner im Browser, der sie lädt: Beim nächsten Mal öffnet er sich dort. Das Untermenü Datei, Ordner öffnen öffnet im Explorer oder im Finder den Namplivi-Ordner, dann die Ordner der Ketten, der Modelle, der Impulsantworten und der Voreinstellungen; ein fehlender Ordner wird zuerst angelegt.

### Updates

Beim Start sucht Namplivi nach einer neueren Version und bietet sie Ihnen an, wenn es eine findet. Hilfe, Nach Updates suchen… führt dieselbe Suche jederzeit aus. Wenn Sie zustimmen, lädt Namplivi die Version herunter, prüft ihre Signatur, schließt sich, installiert sie und startet neu.

### Ein Problem melden

Melden Sie ein Problem in den [Issues](https://github.com/thyhellcat/namplivi/issues) von Namplivi. Hängen Sie die Datei `namplivi.log` an: Hilfe, Protokollordner öffnen öffnet ihren Ordner, mit der Datei ausgewählt. Bevor Sie das Problem nachstellen, aktivieren Sie Hilfe, Detailliertes Protokoll: Die Datei sagt dann mehr.

## Namplivi auf dem Mac

Namplivi läuft auch unter macOS 11 oder neuer, auf einem Mac mit Apple-Silicon-Prozessor. Macs mit Intel-Prozessor werden nicht unterstützt. Der Ton läuft über Core Audio, die Sprache über VoiceOver.

An anderen Stellen dieses Handbuchs sind die Tasten die von Windows. Auf dem Mac ersetzt Befehl die Strg-Taste und Wahl die Alt-Taste; wo Befehl eine Tastenkombination von macOS belegen würde, nimmt Namplivi die Taste Control. Das nächste Kapitel nennt die Tasten des Mac.

### Die Audiokonfiguration auf dem Mac

„Einstellungen…“ im Menü Namplivi öffnet die Audiokonfiguration, ebenso <!-- settings-chord-mac --> und F4:

- Eingangsgerät: das Gerät, über das die Gitarre hereinkommt, zum Beispiel Ihr Audio-Interface. Die Liste zeigt nur die Geräte, die aufnehmen;
- Maximaler Eingangspegel in dBu, optional, wie unter Windows;
- Ausgangsgerät: das Gerät, zu dem der Ton geht. Die Wahl des Eingangs stellt hier dasselbe Gerät ein, wenn es wiedergibt; Sie können danach ein anderes wählen;
- Abtastrate in Hertz und Angeforderte Periode in Samples, wie unter Windows;
- Eingangskanal, unter den Kanälen des Eingangsgeräts;
- Linker Ausgangskanal und Rechter Ausgangskanal, unter den Kanälen des Ausgangsgeräts;
- die Schaltfläche „Testton“, die einen kurzen Ton links, dann rechts spielt, mit den angezeigten Einstellungen, angewendet oder nicht;
- Oversampling der NAM-Modelle, wie unter Windows;
- die Schaltflächen „Geräte aktualisieren“, „Übernehmen“ und „Abbrechen“.

Ein anderes Ausgangsgerät als das Eingangsgerät fügt Latenz hinzu; Namplivi hält beide im Gleichschritt. Ein einziges Interface für Eingang und Ausgang gibt die kürzeste Latenz.

Wenn Namplivi zum ersten Mal ein Eingangsgerät öffnet, fragt macOS nach dem Zugriff auf das Mikrofon. Erlauben Sie ihn: ohne diesen Zugriff kommt der Ton der Gitarre nicht an. Wenn Sie ihn verweigert haben, startet der Ton nicht: Namplivi nennt den Grund, und „Einstellungen öffnen“ öffnet die Datenschutzseite der Systemeinstellungen. Erlauben Sie Namplivi dort den Zugriff; macOS bietet dann möglicherweise an, Namplivi zu beenden, was nicht nötig ist. Starten Sie danach den Ton erneut.

Wenn der Eingang das Mikrofon des Mac und der Ausgang seine eigenen Lautsprecher sind, fragt Namplivi vor dem Start des Tons nach, denn eine laute Rückkopplung ist wahrscheinlich. Mit einem Kopfhörer an der Buchse des Mac oder einem Audio-Interface fragt es nichts.

### Die Funktionstasten

Namplivi verwendet die Funktionstasten: F1 für die Hilfe, F2 zum Umbenennen, F4 für die Audiokonfiguration, F5 zum Starten des Tons. Auf den meisten Mac-Tastaturen stellen diese Tasten zuerst die Helligkeit, die Lautstärke oder die Wiedergabe ein. Halten Sie die Taste Fn, oder Globus, und drücken Sie F1, um F1 zu erhalten.

Um Fn nicht mehr zu halten, öffnen Sie Systemeinstellungen, Tastatur, Tastaturkurzbefehle …, Funktionstasten, und schalten Sie „Die Tasten F1, F2 usw. als Standard-Funktionstasten verwenden“ ein. Fn gibt dann die Helligkeit und die Lautstärke.

## Die Tastenkombinationen auf dem Mac

Die Tasten des Mac, Menü für Menü:

<!-- shortcuts-mac -->

## Die Tastenkombinationen

<!-- shortcuts -->
