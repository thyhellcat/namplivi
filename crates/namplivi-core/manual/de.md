# Handbuch zu Namplivi

Namplivi ist ein Gitarren-Pedalboard für den Computer. Schließen Sie Ihre Gitarre an, wählen Sie einen Verstärker, fügen Sie Ihre Effekte hinzu und spielen Sie. Alles geht über die Tastatur, mit Ihrem Screenreader.

Sie fangen gerade erst an? Beginnen Sie mit [Erste Schritte](#bien-demarrer) und lesen Sie dann [Ihre Kette aufbauen](#construire-votre-chaine). Die anderen Kapitel können warten, bis Sie sie brauchen.

Sie haben einen Mac? Lesen Sie zuerst [Namplivi auf dem Mac verwenden](#utiliser-namplivi-sur-mac). Die Tasten in diesem Handbuch gelten für Windows.

Etwas klappt nicht? Gehen Sie zu [Ein Problem lösen](#resoudre-un-probleme).

## Erste Schritte {#bien-demarrer}

### Ihre Ausrüstung prüfen {#verifier-votre-materiel}

Unter Windows brauchen Sie:

- **Einen Computer mit Windows 11 in 64 Bit.** Sein Prozessor muss AVX2-Befehle beherrschen. Das gilt für fast alle Prozessoren von Intel ab 2013 und von AMD ab 2015, außer für manche Celeron und Pentium. Windows 10 wurde nicht getestet.
- **Ein Audiointerface.** Das ist das Gerät, an das Sie die Gitarre anschließen. Nehmen Sie möglichst seinen Instrumenteneingang.
- **Einen ASIO-Treiber.** Das ist die Software, die das Interface mit geringer Verzögerung mit dem Computer verbindet. Meist liefert sie der Hersteller des Interfaces.
- **Einen Screenreader.**

Wenn Sie kein Audiointerface haben oder es für Ihres keinen ASIO-Treiber gibt, können Sie es mit FlexASIO oder ASIO4ALL versuchen. Diese beiden Treiber wurden mit Namplivi nicht getestet.

Für einen Mac lesen Sie [Ihren Mac prüfen](#verifier-votre-mac).

### Namplivi unter Windows installieren {#installer-namplivi-sous-windows}

1. Laden Sie `namplivi_setup.exe` von der [Seite mit den Versionen von Namplivi](https://github.com/thyhellcat/namplivi/releases/latest) herunter.
2. Öffnen Sie die Datei. Wenn Windows sie blockiert, wählen Sie **Weitere Informationen** und dann **Trotzdem ausführen**.
3. Folgen Sie den Schritten. Sie können eine Verknüpfung auf dem Desktop anlegen lassen.

Installiert werden die Anwendung und das [Plugin für Ihre Musiksoftware](#utiliser-le-plugin-dans-un-logiciel-de-musique). Fehlt auf Ihrem Computer eine Komponente von Microsoft, wird sie bei der Installation heruntergeladen.

Für einen Mac lesen Sie [Namplivi auf dem Mac installieren](#installer-namplivi-sur-mac).

### Die ersten Töne spielen {#jouer-votre-premier-son}

1. Merken Sie sich zuerst diese Tasten: **Strg+Umschalt+Leertaste** schaltet den Ton sofort stumm, falls es eine Rückkopplung gibt oder der Ton zu laut ist.
2. Schließen Sie die Gitarre und den Kopfhörer oder die Lautsprecher an das Audiointerface an. Drehen Sie die Lautstärke herunter.
3. Öffnen Sie Namplivi. Das Fenster __Audiokonfiguration__ öffnet sich, bereits ausgefüllt.
4. Prüfen Sie __ASIO-Treiber__, das ist Ihr Interface, __Eingangskanal__, das ist der Anschluss der Gitarre, und __Ausgangsgerät__, dorthin geht der Ton.
5. Wählen Sie die Schaltfläche __Übernehmen__. Der Ton startet.
6. Eine Willkommensnachricht fasst die nützlichsten Befehle zusammen. Drücken Sie __Esc__, um sie zu schließen.
7. Spielen Sie und drehen Sie dann Ihren Kopfhörer oder Ihre Lautsprecher langsam lauter.

Eine Beispielkette, Queen of Clean, ist bereits geöffnet. Sie enthält einen Verstärker mit cleanem Klang und einen Hall.

**F5** stoppt den Ton und startet ihn wieder. Im Menü __Audio__ heißt dieser Befehl __Audio starten oder beenden__. Wenn Sie die Audiokonfiguration geschlossen haben, ohne sie zu übernehmen, öffnet **F5** sie wieder.

Wenn Sie nichts hören, lesen Sie [Sie hören nichts](#vous-n-entendez-rien).

### Den Ton im Notfall stummschalten {#couper-le-son-en-urgence}

Eine Rückkopplung oder ein Verstärker, der viel lauter ist als der vorige, kann in den Ohren sehr wehtun.

Drücken Sie **Strg+Umschalt+Leertaste**: Der Ton verstummt sofort, auch wenn eine andere Anwendung im Vordergrund ist. Die Namplivi-Plugins, die mit der Anwendung verbunden sind, verstummen ebenfalls.

Um den Ton wieder einzuschalten, warten Sie zwei Sekunden und drücken Sie dann erneut **Strg+Umschalt+Leertaste**. Wenn Sie mehrmals hintereinander drücken, bleibt der Ton stumm. Auch **F5** schaltet ihn wieder ein.

Wenn Sie Namplivi schließen, während der Ton stummgeschaltet ist, ist er auch beim nächsten Öffnen noch stumm. Namplivi sagt es Ihnen.

### Wie es weitergeht {#aller-plus-loin}

- [Den Eingangspegel einstellen](#regler-le-niveau-d-entree), damit der Verstärker gut auf Ihr Spiel reagiert.
- [Ein NAM-Modell laden](#charger-un-modele-nam), um den Verstärker zu wechseln.
- [Eine Kette öffnen](#ouvrir-une-chaine), um die anderen Beispiele anzuhören.

## Das Fenster kennenlernen {#decouvrir-la-fenetre}

Die meiste Zeit verbringen Sie in der *Kette*: der Liste Ihrer Verstärker und Effekte. Der Rest des Fensters dient dazu, sie einzustellen.

### Von einem Bereich zum anderen wechseln {#passer-d-une-zone-a-l-autre}

__Tab__ und **Umschalt+Tab** wechseln von einem Bereich zum anderen:

- **Die Kette.** Ihre Verstärker und Effekte, in der Reihenfolge, in der der Ton sie durchläuft.
- **Die Einstellungen.** Sie gehören zu dem Element, das in der Kette ausgewählt ist. Bei einem Block kommt die Schaltfläche [__Einstellungen zurücksetzen__](#retablir-les-reglages) zuletzt.
- **Die Schaltfläche Tastaturhilfe.** Sie öffnet [die Hilfe](#obtenir-de-l-aide).
- **Die Tabs.** Der erste, der lokale Tab, enthält die Kette, die Sie in Namplivi spielen. Die anderen erscheinen, wenn Sie [das Plugin](#utiliser-le-plugin-dans-un-logiciel-de-musique) verwenden.
- **Die globalen Einstellungen.** Sie liegen direkt vor der Kette. Von der Kette aus führt **Umschalt+Tab** dorthin.

Von der Kette aus führt __Eingabe__ zu den Einstellungen des ausgewählten Blocks. __Esc__ führt zur Kette zurück.

### Die globalen Einstellungen durchgehen {#parcourir-les-reglages-globaux}

Die globalen Einstellungen gelten für die ganze Kette. In der Reihenfolge von __Tab__ finden Sie:

- __Eingangspegel prüfen.__ Sagt, ob Ihre Gitarre zu laut oder zu leise ankommt. Lesen Sie [Den Eingangspegel einstellen](#regler-le-niveau-d-entree).
- __Stimmgerät.__ Öffnet [das Stimmgerät](#vous-accorder).
- __Audio- und Modellstatus.__ Öffnet [die Informationen zum Ton](#lire-l-etat-audio).
- __Numerische NAM-Messanzeige.__ Misst [die Pegel eines NAM-Blocks](#mesurer-les-niveaux-d-un-bloc-nam).
- __Eingangsmodus.__ Nur im Tab einer Spur vorhanden. Lesen Sie [Den Eingangsmodus wählen](#choisir-le-mode-d-entree).
- __Gesamtlautstärke.__ Regelt [die Lautstärke der ganzen Kette](#regler-le-volume-general).

### Einen Befehl finden {#trouver-une-commande}

- **In der Menüleiste.** Drücken Sie __Alt__. Dort stehen alle Befehle außer denen, die einen Block ausschalten, den Tab wechseln, einen Tab schließen oder die Gesamtlautstärke verstellen.
- **Im Kontextmenü.** Drücken Sie auf einem Element der Kette die **Anwendungstaste** oder **Umschalt+F10**. Dort finden Sie die Menüs __Block__, __Bearbeiten__ und __Kette__ wieder.
- **In der Suchpalette.** Tippen Sie ein Wort, um einen Befehl zu finden, ohne sein Menü zu kennen.

Ein nicht verfügbarer Befehl kann an dieser Stelle nichts bewirken. Wenn Sie sein Tastenkürzel drücken, erfahren Sie meist, warum.

### Mit der Palette suchen {#chercher-avec-la-palette}

1. Drücken Sie **Strg+Umschalt+P** oder wählen Sie __Suchpalette…__ im Menü __Hilfe__.
2. Tippen Sie ein oder mehrere Wörter. Groß- und Kleinschreibung und Akzente spielen keine Rolle.
3. Drücken Sie __Nach-unten__, um zu den Ergebnissen zu gehen.
4. Drücken Sie __Eingabe__, um den Befehl auszuführen, oder **F1**, um zu hören, was er tut.

Die Palette findet auch einen Block oder eine Einstellung. Beginnen Sie dafür mit einem dieser Zeichen:

- `@` sucht einen Block der Kette und wählt ihn aus.
- `#` sucht eine Einstellung des ausgewählten Blocks und bringt Sie dorthin.
- `?` zeigt die Hilfe zu einem Befehl, ohne ihn auszuführen.

### Hilfe bekommen {#obtenir-de-l-aide}

- **Zum Element, auf dem Sie sind.** Drücken Sie **F1**, den Befehl __Tastaturhilfe__. Bei einer Einstellung hören Sie ihre Grenzen, ihre Einheit und ihre Tasten. Bei einem Block hören Sie seinen Typ und seine Tastenkürzel.
- **Zu allen Befehlen.** Drücken Sie zweimal schnell hintereinander **F1**. Ein Fenster zeigt dieselbe Hilfe und danach die Liste aller Befehle mit ihren Tastenkürzeln. __Esc__ schließt es.
- **In diesem Handbuch.** Drücken Sie **Strg+F1**, den Befehl __Handbuch__. Es öffnet sich in Ihrem Browser.
- **Um die Grundlagen aufzufrischen.** Wählen Sie __Willkommensnachricht__ im Menü __Hilfe__.

**F1** und **Strg+F1** funktionieren auch in den meisten Dialogfeldern.

### Wählen, was Namplivi ansagt {#choisir-ce-que-namplivi-annonce}

Öffnen Sie im Menü __Optionen__ das Untermenü __Ansagestufe__ und wählen Sie eine Stufe:

- __Minimal.__ Sie hören das Wesentliche: was fehlschlägt, Probleme mit dem Ton, die Not-Stummschaltung und den Grund, warum ein Befehl nichts bewirkt. Diese Stufe ist anfangs eingestellt.
- __Normal.__ Sie hören auch, was gelingt: ein geladenes Modell, eine geöffnete oder gespeicherte Kette, eine rückgängig gemachte Änderung, den Start des Tons.

Namplivi warnt Sie auch, wenn der Ton *übersteuert*, also am Eingang oder am Ausgang zu laut ist und verzerrt. Wenn Sie das nicht mehr hören möchten, entfernen Sie im Menü __Optionen__ das Häkchen bei __Übersteuerungen ansagen__. Wie Sie es beheben, steht in [Eine Übersteuerung am Ausgang korrigieren](#corriger-une-saturation-en-sortie).

### Die Ansagen im Protokoll nachlesen {#relire-les-annonces-dans-le-journal}

Wenn Ihnen eine Ansage entgangen ist, öffnen Sie das Protokoll. Es bewahrt die letzten 500 Ereignisse seit dem Öffnen von Namplivi auf, auch die nicht angesagten.

1. Drücken Sie **Strg+J** oder wählen Sie __Protokoll__ im Menü __Hilfe__. Sie landen auf dem neuesten Ereignis.
2. Gehen Sie die Liste mit den Pfeiltasten durch.
3. Drücken Sie __Eingabe__, um den vollständigen Text eines Ereignisses zu lesen und ihn zu kopieren.
4. Drücken Sie __Esc__, um dorthin zurückzukehren, wo Sie waren.

## Ihre Kette aufbauen {#construire-votre-chaine}

Ihren Klang bauen Sie auf wie ein Pedalboard. Jeder *Block* ist ein Verstärker oder ein Effekt. Die *Kette* ist die Folge Ihrer Blöcke. Ihre Gitarre geht in den ersten hinein, durchläuft jeden und kommt aus dem letzten heraus.

Die Reihenfolge verändert den Klang. Ein Delay nach einem verzerrten Verstärker wiederholt einen verzerrten Klang. Ein Delay vor diesem Verstärker schickt seine Echos in die Verzerrung.

In der Kette wechseln Sie mit __Nach-oben__ und __Nach-unten__ von einem Block zum anderen. Der Block, auf dem Sie sind, ist der ausgewählte Block. Auf ihn wirken die Befehle dieses Kapitels.

### Einen Blocktyp wählen {#choisir-un-type-de-bloc}

Namplivi bietet zwölf Blocktypen.

Für den Verstärkerklang und die Klangfarbe:

- __[NAM](#jouer-un-ampli-avec-un-bloc-nam).__ Bildet anhand einer Datei einen echten Verstärker oder ein echtes Pedal nach.
- __[Faltung](#convolution).__ Fügt anhand einer Datei den Klang einer Box oder eines Raums hinzu.
- __[Equalizer](#egaliseur).__ Hebt Bässe, Mitten und Höhen an oder senkt sie ab.

Für Pegel und Dynamik:

- __[Boost](#boost).__ Hebt den Pegel an, zum Beispiel um einen Verstärker stärker anzusteuern.
- __[Kompressor](#compresseur).__ Gleicht laute und leise Noten einander an und lässt sie länger klingen.
- __[Noise-Gate](#noise-gate).__ Unterdrückt das Rauschen, wenn Sie nicht spielen.

Für den Raumklang:

- __[Delay](#delay).__ Wiederholt, was Sie spielen, wie ein Echo.
- __[Hall](#reverberation).__ Stellt Ihre Gitarre in ein Zimmer oder einen Saal.
- __[Stereo-Verbreiterer](#elargisseur-stereo).__ Verteilt den Klang zwischen links und rechts.

Für Bewegung und Tonhöhe:

- __[Modulation](#modulation).__ Fügt Chorus, Flanger, Phaser, Vibrato oder Tremolo hinzu.
- __[Pitch-Shifter](#pitch-shifter).__ Transponiert den Ton nach unten oder nach oben.
- __[Harmonizer](#harmoniseur).__ Fügt eine zweite Stimme in der Tonart des Stücks hinzu.

### Einen Block hinzufügen {#ajouter-un-bloc}

1. Wählen Sie in der Kette den Block aus, hinter dem der neue stehen soll.
2. Drücken Sie **Strg+B** oder wählen Sie __Block hinzufügen…__ im Menü __Kette__.
3. Wählen Sie unter __Typ__ einen Blocktyp.
4. Wählen Sie unter __Voreinstellung__ einen Klang als Ausgangspunkt. Lassen Sie __Eigene Werte__ stehen, um mit den Standardwerten zu beginnen.
5. Geben Sie dem Block einen Namen oder behalten Sie den vorgeschlagenen.
6. Wählen Sie __OK__.

Der neue Block ist ausgewählt. Um ihn an den Anfang der Kette zu setzen, drücken Sie **Alt+Nach-oben**, bis er der erste ist.

Zwei Typen brauchen eine Datei:

- __NAM.__ Der Modellbrowser öffnet sich sofort. Wählen Sie dort [ein NAM-Modell](#charger-un-modele-nam), zum Beispiel einen Verstärker.
- __Faltung.__ Auch hier öffnet sich ein Browser, in dem Sie die Datei der Box oder des Raums wählen.

Wenn der Ton läuft, hören Sie dort jede Datei an der Stelle, die der Block in der Kette haben wird. Wählen Sie __Laden__: Der Block wird mit seiner Datei hinzugefügt. Er übernimmt ihren Namen, außer Sie haben den vorgeschlagenen Namen geändert. __Esc__ schließt den Browser, ohne einen Block hinzuzufügen.

Wie Sie einen Block wiederverwenden, den Sie schon gespeichert haben, steht in [Einen Block aus einer Voreinstellung hinzufügen](#ajouter-un-bloc-depuis-un-prereglage).

### Zu den Einstellungen eines Blocks gehen {#aller-aux-reglages-d-un-bloc}

1. Wählen Sie den Block aus und drücken Sie __Eingabe__.
2. Ändern Sie die Einstellungen. Sie hören das Ergebnis, sobald sich ein Wert ändert.
3. Drücken Sie __Esc__, um zum Block zurückzukehren.

Alle Möglichkeiten, einen Wert zu ändern, stehen in [Einen Block einstellen](#regler-un-bloc).

### Einen Block ausschalten {#desactiver-un-bloc}

Um Ihren Klang mit und ohne einen Effekt zu vergleichen, wählen Sie den Block aus und drücken Sie die **Leertaste**. Das Häkchen verschwindet, und der Ton geht unverändert hindurch. Drücken Sie erneut, um den Block wieder einzuschalten: Er hat seine Einstellungen behalten.

In der Palette und in den Tabellen der Tastenkürzel heißt dieser Befehl __Bypass / aktivieren__.

### Einen Block verschieben {#deplacer-un-bloc}

**Alt+Nach-oben** setzt den Block vor den vorigen, **Alt+Nach-unten** hinter den nächsten. Im Menü __Block__ heißen diese Befehle __Nach oben verschieben__ und __Nach unten verschieben__.

### Einen Block umbenennen {#renommer-un-bloc}

1. Wählen Sie den Block aus und drücken Sie **F2**, den Befehl __Umbenennen…__.
2. Tippen Sie einen Namen mit 1 bis 120 Zeichen und wählen Sie dann __OK__.

Zwei Blöcke der Kette können nicht denselben Namen tragen, außer sie liegen in verschiedenen [Pfaden](#jouer-plusieurs-sons-en-parallele). Wenn Sie einen Block hinzufügen oder einfügen und sein Name schon vergeben ist, hängt Namplivi eine Nummer an.

### Einen Block kopieren {#copier-un-bloc}

1. Wählen Sie den Block aus. Drücken Sie **Strg+C**, um ihn zu kopieren, oder **Strg+X**, um ihn auszuschneiden.
2. Wählen Sie den Block aus, hinter dem er stehen soll.
3. Drücken Sie **Strg+V**, um ihn einzufügen.

Die Kopie behält die Einstellungen und das Modell des Blocks. Sie können sie auch in einen anderen Tab einfügen.

Fügen Sie den Block ein, bevor Sie eine andere Kette öffnen: Danach hat Namplivi vergessen, was Sie kopiert haben. Um einen Block in einer anderen Kette wiederzuverwenden, [speichern Sie ihn als Voreinstellung](#enregistrer-un-bloc-comme-prereglage).

### Einen Block löschen {#supprimer-un-bloc}

Drücken Sie __Entf__, den Befehl __Löschen__. **Strg+Z** holt den Block zurück.

### Eine Änderung rückgängig machen {#annuler-une-modification}

**Strg+Z** macht rückgängig, **Strg+Y** stellt wieder her. Drücken Sie mehrmals **Strg+Z**, um weiter zurückzugehen.

Sie können Änderungen an der Kette ebenso rückgängig machen wie Änderungen an den Einstellungen. Wenn Sie eine Taste gedrückt halten, um einen Wert durchlaufen zu lassen, wird die ganze Bewegung auf einmal rückgängig gemacht. Jeder Tab hat seine eigenen Schritte.

## Einen Block einstellen {#regler-un-bloc}

Alle Blöcke werden auf dieselbe Weise eingestellt. Bei fast allen Effekten ist die erste Einstellung die Liste __Voreinstellung__, mit spielfertigen Klängen.

### Einen Wert ändern {#changer-une-valeur}

Bei einer Zahl:

- __Nach-oben__ und __Nach-unten__ ändern sie um einen kleinen Schritt.
- __Bild-auf__ und __Bild-ab__ ändern sie um einen großen Schritt.
- Sie können auch einen Wert eintippen und dann __Eingabe__ oder __Tab__ drücken. Die Einheit können Sie weglassen. __Esc__ verwirft, was Sie getippt haben.

Bei einer Liste drücken Sie __Nach-oben__ oder __Nach-unten__. **Alt+Nach-unten** öffnet sie.

Bei einem Kontrollkästchen drücken Sie die **Leertaste**.

Um die Grenzen einer Einstellung zu erfahren, drücken Sie **F1**. Namplivi nennt sie, mit den Schritten und der Einheit.

### Die Einheiten verstehen {#lire-les-unites}

- **Dezibel (dB).** Messen einen Pegel. Bei 0 dB ändert sich nichts. Ein positiver Wert macht den Ton lauter, ein negativer leiser.
- **Dezibel Full Scale (dBFS).** Messen einen Pegel im Verhältnis zum möglichen Höchstwert, der 0 beträgt. Je negativer der Wert, desto leiser der Ton. Sie finden sie bei den Schwellen des Kompressors und des Noise-Gates.
- **Millisekunden (ms).** Messen eine Dauer. 1000 ms sind eine Sekunde.
- **Hertz (Hz).** Messen eine Frequenz, also die Höhe eines Tons, von tief bis hoch. Bei einer Modulation messen sie eine Geschwindigkeit: 1 Hz ist ein Hin und Her pro Sekunde.
- **Schläge pro Minute.** Messen ein Tempo, im Delay.
- **Prozent (%).** Messen einen Anteil, etwa den eines Effekts am Klang.

### Einen Effekt mit Mix dosieren {#doser-un-effet-avec-melange}

Viele Blöcke haben eine Einstellung __Mix__. Bei 0 % hören Sie nur den Originalklang. Bei 100 % hören Sie nur den Effekt.

Bei den meisten Blöcken haben Originalklang und Effekt bei 50 % beide den vollen Pegel. Darunter wird der Effekt leiser, darüber der Originalklang. Die [Modulation](#modulation) ist eine Ausnahme: Dort wird das eine leiser, während das andere lauter wird.

### Nicht verfügbare Einstellungen verstehen {#comprendre-un-reglage-grise}

Eine nicht verfügbare Einstellung wird im gewählten Modus nicht gebraucht. __Tab__ überspringt sie. Ihr Wert bleibt erhalten, bis Sie den Modus wechseln. So ist zum Beispiel die Zeit eines Delays nicht verfügbar, wenn seine Echos dem Tempo folgen.

### Einstellungen zurücksetzen {#retablir-les-reglages}

Um wieder von einem bekannten Stand auszugehen, wählen Sie den Block aus und dann __Einstellungen zurücksetzen__ im Menü __Block__. Die gleichnamige Schaltfläche liegt direkt hinter der letzten Einstellung des Blocks.

Das Ergebnis hängt von der Liste __Voreinstellung__ ab:

- **Die Liste steht auf Eigene Werte, oder der Block hat diese Liste nicht.** Die Einstellungen kehren zu ihrem Anfangswert zurück. Bei einem Equalizer etwa steht jeder Bereich wieder auf 0 dB. Auch __Typ__ kehrt dorthin zurück: Eine Modulation wird wieder zu einem Chorus.
- **Die Liste steht auf einer Voreinstellung.** Der Block behält die Werte dieser Voreinstellung. Einstellungen, die sie nicht betrifft, kehren zu ihrem Anfangswert zurück.

Die Liste springt auf __Eigene Werte__, sobald Sie einen Wert der Voreinstellung ändern. Um zu dieser Voreinstellung zurückzukehren, wählen Sie sie erneut in der Liste. Eine Voreinstellung, die Sie selbst gespeichert haben, [laden Sie erneut](#charger-un-prereglage-dans-un-bloc).

Der Block behält seinen Namen, sein Modell oder seine Impulsantwort, und er bleibt ein- oder ausgeschaltet. Ein NAM-Block mit einem Modell behält auch seinen __NAM-Ausgangsmodus__. **Strg+Z** gibt Ihnen Ihre Einstellungen zurück.

Bei einem Harmonizer stellt Ihnen Namplivi eventuell zuerst eine Frage: Lesen Sie [Die Einstellungen des Harmonizers zurücksetzen](#retablir-les-reglages-de-l-harmoniseur).

### Die kompakten Einstellungen verwenden {#utiliser-les-reglages-compacts}

Die kompakten Einstellungen ersetzen alle Felder eines Blocks durch ein einziges Steuerelement. Sie gehen mit den Pfeiltasten von einer Einstellung zur anderen, ohne __Tab__.

Um die Ansicht zu wechseln, drücken Sie **Strg+E** oder setzen Sie im Menü __Optionen__ das Häkchen bei __Kompakte Einstellungen__. Das gilt für die ganze Anwendung.

1. Wählen Sie einen Block aus und drücken Sie __Tab__, um zum Steuerelement zu gehen.
2. Wählen Sie mit __Nach-links__ und __Nach-rechts__ eine Einstellung. Einstellungen, die im gewählten Modus nicht gebraucht werden, erscheinen nicht.
3. Ändern Sie ihren Wert:
   - __Nach-oben__ und __Nach-unten__ ändern ihn um einen kleinen Schritt. In einer Liste wechseln sie die Auswahl. Bei einem Kontrollkästchen setzt __Nach-oben__ das Häkchen und __Nach-unten__ entfernt es.
   - __Bild-auf__ und __Bild-ab__ ändern ihn um einen großen Schritt.
   - __Pos1__ und __Ende__ setzen ihn auf seine Grenzen.
   - Um eine Zahl einzugeben, tippen Sie sie einfach oder drücken Sie __Eingabe__.
4. Drücken Sie __Esc__, um zum Block zurückzukehren.

Von diesem Steuerelement aus führt __Tab__ zur Schaltfläche [__Einstellungen zurücksetzen__](#retablir-les-reglages).

## Einen Verstärker mit einem NAM-Block spielen {#jouer-un-ampli-avec-un-bloc-nam}

NAM ist die Abkürzung für Neural Amp Modeler. Ein *NAM-Modell* ist eine `.nam`-Datei, die den Klang eines echten Verstärkers oder Pedals nachbildet. Jemand hat das Gerät mit einer bestimmten Stellung seiner Regler aufgenommen, und das Modell gibt diese Stellung wieder.

Manche Modelle enthalten nur den Verstärker. Andere enthalten auch seine *Box*, also den Lautsprecher. Ein verzerrter Verstärker ohne Box klingt hart und kratzig: [Geben Sie ihm eine Box](#ajouter-un-baffle).

### Die mitgelieferten Modelle ausprobieren {#essayer-les-modeles-fournis}

Namplivi bringt sieben Modelle mit:

- Fender Deluxe Reverb
- Marshall JCM800 Clean
- Peavey 5150
- RiffSmith Clean
- RiffSmith Distorted
- RiffSmith Bass Clean
- RiffSmith Bass Distorted

Um zwischen ihnen zu wechseln, gehen Sie zu den Einstellungen eines Blocks, der eines davon spielt, und ändern Sie __Modell__. Jede Auswahl lädt das Modell sofort. Auf dieselbe Weise vergleichen Sie die Modelle jedes beliebigen Ordners.

Sie liegen in `Documents\Namplivi\Models\examples`. Bei jedem Start stellt Namplivi diejenigen wieder her, die Sie geändert oder gelöscht haben.

### Ein NAM-Modell laden {#charger-un-modele-nam}

Wenn Sie [einen NAM-Block hinzufügen](#ajouter-un-bloc), öffnet sich der Modellbrowser von selbst. So wechseln Sie das Modell eines Blocks, der schon in der Kette ist:

1. Wählen Sie den NAM-Block aus.
2. Drücken Sie **Strg+M** oder wählen Sie __NAM-Modell des Blocks auswählen…__ im Menü __Block__. Der Modellbrowser öffnet sich, und Sie sind in der Liste.
3. Gehen Sie die Modelle mit den Pfeiltasten durch. Sie hören jedes anstelle des Modells im Block.
4. Drücken Sie __Eingabe__ oder wählen Sie __Laden__. __Esc__ schließt, ohne etwas zu ändern.

Weitere Modelle können Sie [von TONE3000 herunterladen](#telecharger-des-sons-sur-tone3000).

### Ein Modell in Ihren Ordnern finden {#trouver-un-modele-dans-vos-dossiers}

Der Browser zeigt die Modelle eines Ordners und seiner Unterordner. Er öffnet wieder den zuletzt verwendeten Ordner.

- **Nach Wörtern suchen.** Drücken Sie **Strg+F** und tippen Sie dann Wörter aus dem Namen, dem Ordner oder den Details des Modells. __Nach-unten__ führt zur Liste zurück.
- **Den Ordner wechseln.** Drücken Sie **Strg+L**, tippen Sie seinen Pfad und drücken Sie dann __Eingabe__. Sie können auch __Ordner auswählen…__ wählen oder die __Ordnerstruktur__ direkt vor der Liste durchgehen und auf dem richtigen Ordner __Eingabe__ drücken. Verlassen Sie die Ordnerstruktur mit __Tab__, geschieht dasselbe, außer bei einem ganzen Laufwerk.
- **Den Ordner neu einlesen.** Wenn Sie gerade Dateien hineingelegt haben, drücken Sie **Strg+R** oder wählen Sie __Aktualisieren__.
- **Eine einzelne Datei öffnen.** Wählen Sie __Datei öffnen…__.

__Details zum Modell__ zeigt, was der Autor angegeben hat: den Namen, die Art des Geräts, die Pegel. __Unbekannt__ bedeutet, dass die Datei nichts dazu sagt.

### Ein Modell vor dem Laden anhören {#ecouter-un-modele-avant-de-le-charger}

- __Vorhören.__ Spielt das ausgewählte Modell, sobald Sie darauf stehen bleiben. Das Häkchen ist anfangs gesetzt.
- __Allein abhören.__ Spielt beim Vorhören den Block ohne den Rest der Kette. Sie hören den Verstärker ohne Ihre Effekte.

Namplivi merkt sich beides. An Ihrer Kette ändert sich nichts, solange Sie das Modell nicht geladen haben.

### Die Größe eines Modells wählen {#choisir-la-taille-d-un-modele}

Manche Dateien enthalten ein Modell in mehreren Größen. Dann erscheint die Liste __Modellgröße zum Laden__. Anfangs ist die vollständigste gewählt. Eine kleinere Größe verlangt dem Computer weniger Rechenleistung ab und klingt etwas weniger gut. Nehmen Sie sie, wenn [der Ton knackt](#le-son-craque).

### Ein Modell laden, das seine Abtastrate nicht nennt {#charger-un-modele-qui-ne-dit-pas-sa-frequence}

Ein Modell ist für eine bestimmte Abtastrate gemacht, also für eine bestimmte Zahl von Messungen des Tons pro Sekunde. Namplivi spielt mit 48.000 Hz.

- **Das Modell nennt eine andere Abtastrate.** Namplivi lehnt es ab: Seine Klangfarbe würde nicht stimmen.
- **Das Modell nennt keine.** Namplivi bittet um Ihre Zustimmung und merkt sie sich für diese Datei. Meistens können Sie zustimmen. Wenn Ihnen der Klang zu dumpf oder zu schrill vorkommt, probieren Sie ein anderes Modell.

Wenn Sie gerade dabei waren, einen NAM-Block hinzuzufügen, kommt bei einem abgelehnten Modell kein Block hinzu.

### Einen NAM-Block einstellen {#regler-un-bloc-nam}

- __Eingangs-Gain.__ Bestimmt, wie stark Ihre Gitarre den Verstärker ansteuert, von -60 bis 24 dB. Je höher der Wert, desto stärker verzerrt er.
- __Ausgangslautstärke.__ Regelt den Pegel des Blocks, von -40 bis 40 dB, ohne seine Verzerrung zu ändern.
- __Bass__, __Mitten__ und __Höhen.__ Verändern die Klangfarbe, von 0 bis 10. Bei 5 lassen sie den Klang, wie er ist.
- __Modell.__ Lädt ein anderes Modell aus demselben Ordner. Diese Einstellung erscheint, wenn der Block ein Modell hat.
- __NAM-Ausgangsmodus.__ Lesen Sie [Zwischen Roh und Normalisiert wählen](#choisir-entre-brut-et-normalise).
- __Mischung Eingang / Modell.__ Mischt den Ton, der in den Block hineingeht, zu dem des Modells. Bei 100 %, dem Anfangswert, hören Sie nur das Modell. Senken Sie den Wert, um einen Teil des direkten Tons zu behalten, wie man es beim Bass oft macht.

### Zwischen Roh und Normalisiert wählen {#choisir-entre-brut-et-normalise}

Nicht alle Modelle wurden mit demselben Pegel aufgenommen. Mit __NAM-Ausgangsmodus__ haben Sie die Wahl:

- __Normalisiert.__ Bringt alle Modelle auf ungefähr dieselbe Lautstärke. So vergleichen Sie Verstärker, ohne dass der lauteste als der beste erscheint.
- __Roh.__ Spielt das Modell mit dem Pegel der Aufnahme.

Wenn Sie ein Modell laden, wählt Namplivi __Roh__ für ein Pedal und __Normalisiert__ für alles andere. Wenn Sie diese Einstellung ändern, behält der Block Ihre Wahl für die nächsten Modelle.

__Normalisiert__ ist nicht verfügbar, solange der Block kein Modell hat oder wenn Namplivi die Lautstärke des Modells nicht messen kann.

### Ein Pedal vor einen Verstärker setzen {#placer-une-pedale-devant-un-ampli}

1. [Fügen Sie einen NAM-Block](#ajouter-un-bloc) vor dem des Verstärkers hinzu. Der Modellbrowser öffnet sich.
2. Laden Sie das Modell eines Pedals.
3. Prüfen Sie, ob __NAM-Ausgangsmodus__ auf __Roh__ steht. Nicht alle Dateien geben an, dass sie ein Pedal enthalten.

Mit __Roh__ steuert das Pedal den Verstärker so an, wie sein Autor es eingestellt hat. Für noch getreuere Pegel lesen Sie [Den maximalen Pegel Ihres Interfaces angeben](#indiquer-le-niveau-maximal-de-votre-interface).

### Eine Box hinzufügen {#ajouter-un-baffle}

Eine *Impulsantwort* ist eine WAV-Datei mit dem klanglichen Fingerabdruck einer Box, eines Raums oder eines Geräts. Oft nennt man sie IR. Ein NAM-Block kann eine direkt nach seinem Modell spielen.

1. Wählen Sie den NAM-Block aus.
2. Drücken Sie **Strg+R** oder wählen Sie __Impulsantwort auswählen…__ im Menü __Block__.
3. Gehen Sie die Liste durch. Dieses Fenster bedienen Sie wie [den Modellbrowser](#trouver-un-modele-dans-vos-dossiers). __Allein abhören__ spielt hier die Impulsantwort zusammen mit dem Modell des Blocks.
4. Wählen Sie __Laden__.

Wenn Sie keine Box haben, [laden Sie welche von TONE3000 herunter](#telecharger-des-sons-sur-tone3000), mit dem Typ __Impulsantworten__.

Drücken Sie erneut **Strg+R**, um die Box zu wechseln. **Strg+Umschalt+I**, der Befehl __Impulsantwort entfernen__, lässt wieder den Verstärker allein spielen.

Geben Sie einem Modell, das schon eine Box enthält, keine weitere. Oft verrät es die Art des Geräts in den Details zum Modell.

Um die Box getrennt einzustellen oder eine für mehrere Verstärker zu verwenden, fügen Sie stattdessen einen Block [__Faltung__](#convolution) hinzu.

### Eigene Impulsantworten verwenden {#utiliser-vos-propres-reponses-impulsionnelles}

Namplivi akzeptiert WAV-Dateien in Mono oder Stereo, von 8 bis 192 kHz, mit 16, 24 oder 32 Bit. Eine Datei darf höchstens 32 MB groß und 20 Sekunden lang sein, ohne die Stille am Ende.

Legen Sie sie in `Documents\Namplivi\Impulse responses` ab, damit Sie sie leicht wiederfinden.

## Effekte hinzufügen {#ajouter-des-effets}

Gehen Sie bei jedem Effekt von einer Voreinstellung aus, die Ihrer Vorstellung nahekommt, und passen Sie sie dann an. Die Liste __Voreinstellung__ zeigt __Eigene Werte__, sobald Sie einen Wert der Voreinstellung ändern.

Die Reihenfolge der Effekte bestimmen Sie. Ein üblicher Ausgangspunkt ist:

1. Noise-Gate, Kompressor, Pitch-Shifter
2. Boost oder Pedal
3. Verstärker und Box
4. Equalizer, Modulation, Delay, Hall

### Boost {#boost}

Der Boost hebt den Pegel an, zum Beispiel für ein Solo. Vor einem Verstärker lässt er ihn stärker verzerren. Dahinter macht er vor allem lauter.

Um einen hinzuzufügen, drücken Sie **Strg+Umschalt+O** oder wählen Sie __Boost hinzufügen…__ im Menü __Kette__.

#### Voreinstellungen des Boosts {#prereglages-du-boost}

- __Clean-Boost.__ Hebt den ganzen Klang um 5 dB an.
- __Höhen-Boost.__ Senkt die Bässe ab und hebt die Höhen um 9 dB an.
- __Mitten-Boost.__ Hebt die Mitten um 7 dB an und senkt Bässe und Höhen etwas ab.

#### Einstellungen des Boosts {#reglages-du-boost}

- __Typ.__ Ändert den Charakter des Boosts. __Clean__ hebt nur den Pegel an. __Höhen__ nimmt die Bässe weg. __Mitten__ betont die Mitten. Die letzten beiden verzerren leicht.
- __Eingangs-Gain.__ Macht den Ton lauter oder leiser, von -60 bis 24 dB. Ein neuer Boost beginnt bei 6 dB.

#### Einen Boost durch das Modell eines Pedals ersetzen {#remplacer-un-boost-par-le-modele-d-une-pedale}

Um statt des Boosts ein echtes Pedal zu spielen, wählen Sie ihn aus, drücken Sie **Strg+M** und laden Sie ein Modell. Der Boost wird zu einem [NAM-Block](#regler-un-bloc-nam) und behält seinen Gain. **Strg+Z** gibt Ihnen den Boost zurück.

### Kompressor {#compresseur}

Der Kompressor macht laute Noten leiser und nähert sie so den leisen an. Ihr Spiel wird gleichmäßiger, und die Noten klingen länger. Man setzt ihn oft an den Anfang der Kette, vor den Verstärker.

Um einen hinzuzufügen, drücken Sie **Strg+Umschalt+C** oder wählen Sie __Kompressor hinzufügen…__ im Menü __Kette__.

#### Voreinstellungen des Kompressors {#prereglages-du-compresseur}

Um das Spiel zu glätten:

- __Leicht.__ Macht einen cleanen Klang weicher, ohne aufzufallen.
- __Gleichmäßiger Rhythmus.__ Gleicht eine Begleitung aus und lässt den Anschlag des Plektrums durch.
- __Gleichmäßiger Bass.__ Hält eine Basslinie auf konstantem Pegel.

Um das Spiel zu verwandeln:

- __Sustain.__ Lässt die Noten länger klingen.
- __Langes Sustain.__ Lässt sie noch länger klingen, nach Art eines Pedals.
- __Squash.__ Drückt den Anschlag kräftig zusammen, wie im Funk oder Country.
- __Limiter.__ Bremst nur die lautesten Spitzen.

Eine Voreinstellung wählt auch den Typ: __Pedal__ für __Gleichmäßiger Rhythmus__ und __Langes Sustain__, __Studio__ für die anderen.

#### Den Kompressortyp wählen {#choisir-le-type-de-compresseur}

- __Pedal.__ Vier einfache Einstellungen. Dieser Typ ist anfangs eingestellt.
- __Studio.__ Alle Einstellungen eines Studiokompressors.

Welche Einstellungen angezeigt werden, hängt von __Typ__ ab. Jeder Typ behält seine Werte, wenn Sie zum anderen wechseln.

#### Einstellungen des Typs Pedal {#reglages-du-type-pedale}

- __Sustain.__ Bestimmt, wie stark der Ton komprimiert wird, von 0 bis 10. Je höher der Wert, desto länger klingen die Noten.
- __Attack.__ __Schnell__ bremst den Beginn der Noten. __Langsam__ lässt den Anschlag des Plektrums durch.
- __Mix.__ Mischt den Originalklang und den komprimierten Klang.
- __Pegel.__ Macht das Ergebnis um höchstens 24 dB lauter oder leiser. Heben Sie ihn an, wenn die Gitarre durch den Effekt zu leise wird.

#### Einstellungen des Typs Studio {#reglages-du-type-studio}

- __Schwelle.__ Der Pegel, ab dem der Kompressor eingreift, von -60 bis 0 dBFS. Je niedriger, desto öfter greift er ein.
- __Ratio.__ Die Stärke der Kompression, von 1 bis 20. Bei 4 überschreitet ein Ton, der 4 dB über der Schwelle lag, sie nur noch um 1 dB. Bei 1 ändert sich nichts.
- __Attack.__ Die Zeit, die der Kompressor zum Reagieren braucht, von 0,1 bis 100 ms. Ein längerer Wert lässt den Anschlag des Plektrums durch.
- __Release.__ Die Zeit, die er zum Aufhören braucht, von 10 bis 2000 ms. Bei einem sehr kurzen Wert hören Sie vielleicht, wie die Lautstärke zwischen den Noten wieder ansteigt.
- __Ausgangs-Gain.__ Macht das Ergebnis um höchstens 24 dB lauter oder leiser, um den verlorenen Pegel auszugleichen.
- __Mix.__ Mischt den Originalklang und den komprimierten Klang. Die Voreinstellungen ändern ihn nicht.

### Noise-Gate {#noise-gate}

Das Noise-Gate lässt Rauschen und Brummen in den Pausen verstummen und öffnet sich, sobald Sie spielen. Setzen Sie es möglichst an den Anfang der Kette: Ein verzerrter Verstärker hebt das Rauschen an, und es lässt sich dann schwerer vom Spiel trennen.

Um eines hinzuzufügen, drücken Sie **Strg+Umschalt+G** oder wählen Sie __Noise-Gate hinzufügen…__ im Menü __Kette__.

#### Voreinstellungen des Noise-Gates {#prereglages-du-noise-gate}

- __Sanftes Noise-Gate.__ Schließt sich langsam und senkt das Rauschen ab, ohne es ganz zu beseitigen. Es passt zu einem cleanen Klang.
- __Straffes Noise-Gate.__ Schließt sich schnell und unterdrückt fast alles, für scharfe Stopps bei einem verzerrten Klang.

#### Einstellungen des Noise-Gates {#reglages-du-noise-gate}

- __Schwelle.__ Der Pegel, ab dem der Ton durchkommt, von -100 bis 0 dBFS. Heben Sie sie an, bis das Rauschen verschwindet. Wird das Ende Ihrer Noten abgeschnitten, senken Sie sie.
- __Haltezeit.__ Hält das Gate nach der Note noch einen Moment offen, von 0 bis 200 ms.
- __Release.__ Die Zeit, in der der Ton danach verklingt, von 5 bis 500 ms.
- __Bereich.__ Um wie viel das Rauschen abgesenkt wird, von 20 bis 80 dB. Bei 80 dB ist es praktisch stumm.

### Equalizer {#egaliseur}

Der Equalizer korrigiert die Klangfarbe: Er nimmt zu viel Bass weg, bringt Klarheit oder hebt ein Solo hervor. Nach dem Verstärker verändert er den fertigen Klang. Davor verändert er, wie der Verstärker verzerrt.

Um einen hinzuzufügen, drücken Sie **Strg+Umschalt+E** oder wählen Sie __Equalizer hinzufügen…__ im Menü __Kette__.

#### Voreinstellungen des Equalizers {#prereglages-de-l-egaliseur}

- __Mehr Präsenz.__ Hebt die Höhen an und senkt den unteren Teil des Klangs etwas ab.
- __Straffere Bässe.__ Nimmt Bässe weg und fügt etwas Mitten hinzu.
- __Solo-Mitten.__ Hebt die Gitarre zwischen den anderen Instrumenten hervor.

#### Einstellungen des Equalizers {#reglages-de-l-egaliseur}

Der Equalizer teilt den Klang von tief bis hoch in sechs Bereiche: ein Low-Shelf, die Bänder 2 bis 5 und ein High-Shelf. Das Low-Shelf wirkt auf alles unter seiner Frequenz, das High-Shelf auf alles darüber. Ein Band wirkt rund um seine Frequenz.

- **Frequenz.** Legt die Lage des Bereichs fest, von 20 bis 20000 Hz. Anfangs liegen die Bereiche bei 100, 250, 650, 1600, 3500 und 8000 Hz.
- **Gain.** Hebt den Bereich um höchstens 15 dB an oder senkt ihn ab. Bei 0 dB, dem Anfangswert, ändert er nichts.
- __Breite.__ Nur für die vier Bänder, von 0,1 bis 10. Ein niedriger Wert erfasst einen breiten Bereich, ein hoher Wert einen schmalen.

Jedes Feld nennt seinen Bereich. Für Band 2 finden Sie __Frequenz, Band 2__, __Gain, Band 250 Hz__ und __Breite, Band 250 Hz__. Die letzten beiden Namen richten sich nach der Frequenz, die Sie wählen.

#### Eine störende Frequenz finden {#trouver-une-frequence-genante}

1. Drehen Sie zuerst Ihren Kopfhörer oder Ihre Lautsprecher leiser.
2. Heben Sie den Gain eines Bandes deutlich an.
3. Spielen Sie und verschieben Sie dabei seine Frequenz, bis das Störende hervortritt.
4. Senken Sie den Gain dieses Bandes unter 0 dB.

### Modulation {#modulation}

Die Modulation bringt Bewegung in den Klang. Ein einziger Block vereint acht Effekte: zwei Chorus-Effekte, einen Flanger, einen Phaser, ein Vibrato und drei Tremolos.

Um eine hinzuzufügen, drücken Sie **Strg+Umschalt+M** oder wählen Sie __Modulation hinzufügen…__ im Menü __Kette__.

#### Voreinstellungen der Modulation {#prereglages-de-la-modulation}

- __Langsamer Chorus.__ Macht einen cleanen Klang sanft voller.
- __Langsamer Phaser.__ Lässt die Klangfarbe allmählich kreisen.
- __Verstärker-Tremolo.__ Lässt die Lautstärke pulsieren, wie bei manchen alten Verstärkern.

#### Den Modulationseffekt wählen {#choisir-l-effet-de-modulation}

Wählen Sie unter __Typ__ einen Effekt:

- __Chorus.__ Fügt eine leicht verstimmte Kopie des Klangs hinzu, als würden zwei Gitarren zusammen spielen.
- __Dreistimmiger Chorus.__ Dieselbe Idee, mit einem breiteren und dichteren Klang.
- __Flanger.__ Zieht mit einem metallischen Rauschen durch den Klang.
- __Phaser.__ Zieht weicher und kreisend durch den Klang.
- __Vibrato.__ Lässt die Tonhöhe der Noten schwanken.
- __Optisches Tremolo.__ Lässt die Lautstärke schwanken.
- __Bias-Tremolo.__ Lässt ebenfalls die Lautstärke schwanken, nach Art eines Röhrenverstärkers, der leicht verzerrt.
- __Harmonisches Tremolo.__ Lässt Bässe und Höhen gegenläufig schwanken.

Die beiden Chorus-Effekte sind immer stereo.

#### Gemeinsame Einstellungen aller Modulationen {#reglages-communs-a-toutes-les-modulations}

- __Rate.__ Die Geschwindigkeit der Bewegung, von 0,05 bis 10 Hz.
- __Tiefe.__ Wie weit die Bewegung geht, von 0 bis 100 %.
- __Alter.__ Ahmt die Abnutzung eines alten Geräts nach, von 0 bis 100 %. Je höher der Wert, desto unregelmäßiger die Bewegung. Die Chorus-Effekte, der Flanger und das Vibrato werden auch dunkler und rauschen mehr. Bei 0 % ist der Effekt sauber.

#### Einstellungen einzelner Modulationen {#reglages-propres-a-certaines-modulations}

Eine Einstellung, die der gewählte Effekt nicht braucht, ist nicht verfügbar.

- __Mix.__ Mischt den Originalklang und den Effekt, bei den Chorus-Effekten, dem Flanger und dem Phaser. Bei 50 % ist die Bewegung von Flanger und Phaser am deutlichsten.
- __Feedback.__ Schickt den Ton in den Effekt zurück, von -95 bis 95 %, beim Flanger und beim Phaser. Je weiter Sie sich von 0 entfernen, desto stärker resoniert der Effekt. Ein negativer Wert gibt eine andere Färbung.
- __Manual.__ Der Bereich, durch den der Flanger zieht, von 0,2 bis 10 ms. Ein kurzer Wert klingt hoch und metallisch, ein langer tiefer und hohler.
- __Stufen.__ Wie dicht der Phaser klingt: __4 Stufen__, __6 Stufen__, __8 Stufen__ oder __12 Stufen__.
- __Breite.__ Zieht die Stimmen der Chorus-Effekte nach links und rechts auseinander. Bei 0 % bleiben sie in der Mitte. Die Voreinstellungen ändern sie nicht.
- __Drive.__ Treibt den Ton in den Effekt, um ihn zu verzerren, bei etwa gleicher Lautstärke. Er wirkt bei allen Typen außer __Optisches Tremolo__ und __Harmonisches Tremolo__.
- __Kompander.__ Lässt den Effekt mit Ihrem Spiel atmen, bei den Chorus-Effekten, dem Flanger und dem Vibrato. Je höher der Wert, desto stärker steigt und fällt das Grundrauschen des Effekts mit Ihren Noten.

### Delay {#delay}

Das Delay wiederholt, was Sie spielen: ein einzelnes kurzes Echo für mehr Fülle, ein Rhythmus im Takt des Stücks oder lange Klangflächen hinter einem Solo. Setzen Sie es möglichst nach den Verstärker, damit die Echos klar bleiben.

Um eines hinzuzufügen, drücken Sie **Strg+Umschalt+D** oder wählen Sie __Delay hinzufügen…__ im Menü __Kette__.

#### Voreinstellungen des Delays {#prereglages-du-delay}

Freie Echos:

- __Slapback.__ Ein kurzes, fast einzelnes Echo direkt nach der Note. Es macht den Klang voller, wie oft im Rockabilly und Country.
- __Bandecho.__ Abgedunkelte Wiederholungen, mit betonten Mitten.
- __Altes Bandecho.__ Dieselbe Idee, dunkler und mit größeren Abständen.
- __Analog.__ Die dunkelsten Wiederholungen der Liste. Sie treten hinter die Gitarre zurück.
- __Ambient.__ Lange, zahlreiche Echos, im Stereobild verteilt, für Klangflächen.
- __Dezentes Solo-Delay.__ Einige Echos im Hintergrund, die einem Solo Größe geben, ohne es zu überladen.

Echos im Tempo. Geben Sie danach [das Tempo Ihres Stücks](#caler-les-echos-sur-le-tempo) an:

- __Echo in Vierteln.__ Ein Echo auf jedem Schlag.
- __Echo in punktierten Achteln.__ Ein Echo alle drei Sechzehntel. Spielen Sie gleichmäßige Achtel: Die Echos fallen zwischen Ihre Noten.
- __Breite punktierte Achtel.__ Derselbe Rhythmus, von einer Seite zur anderen.
- __Ping-Pong-Achtel.__ Ein Echo auf jeder Achtel, von einer Seite zur anderen.

Eine Voreinstellung ändert weder das Tempo noch die Feineinstellungen des Stereobilds noch die des NAM-Modells für die Echos.

#### Dauer und Anzahl der Echos einstellen {#regler-la-duree-et-le-nombre-des-echos}

- __Zeit.__ Die Zeit zwischen einer Note und ihrem Echo, von 1 bis 2000 ms. Bei etwa 100 ms folgt das Echo der Note sehr dicht. Ab 300 ms hören Sie es deutlich getrennt. Ein neues Delay beginnt bei 400 ms.
- __Feedback.__ Der Anteil jedes Echos, der zurückgeht und ein weiteres erzeugt, von 0 bis 95 %. Bei 0 % hören Sie ein einziges Echo. Je höher der Wert, desto länger dauern die Wiederholungen. Der Anfangswert ist 25 %.
- __Mix.__ Mischt die Gitarre und die Echos. Der Anfangswert, 25 %, lässt die Gitarre im Vordergrund.

#### Die Echos an das Tempo anpassen {#caler-les-echos-sur-le-tempo}

1. Setzen Sie das Häkchen bei __Mit Tempo synchronisieren__. __Zeit__ ist dann nicht mehr verfügbar.
2. Wählen Sie unter __Notenwert__ einen Rhythmus, von der ganzen Note bis zur Zweiunddreißigstel. Auch punktierte Werte und Triolen stehen in der Liste.
3. Tippen Sie unter __Tempo__ das Tempo des Stücks, von 20 bis 300 Schlägen pro Minute.

In einer Musiksoftware folgt das Delay dem Tempo der Software. Die Einstellung __Tempo__ wird nur gebraucht, wenn die Software keines vorgibt.

Die Zeit eines Echos beträgt nie mehr als 2 Sekunden. Bei Tempo 60 würde eine ganze Note 4 Sekunden dauern: Sie wird also verkürzt.

#### Die Echos im Stereobild verteilen {#placer-les-echos-en-stereo}

__Modus__ bestimmt, wie sich die Echos auf links und rechts verteilen:

- __Normal.__ Die Echos bleiben an der Stelle des Originalklangs.
- __Ping-Pong.__ Die Echos wandern von einer Seite zur anderen und beginnen links.
- __Versatz.__ Jedes Echo kommt auf einer Seite etwas früher an als auf der anderen. Links ist voraus.

Weitere Einstellungen verfeinern den gewählten Modus:

- __Breite.__ Zieht die Echos nach beiden Seiten auseinander, bei __Ping-Pong__ und __Versatz__. Bei 100 % gehen sie bis ganz nach außen. Bei 0 % treffen sie sich in der Mitte.
- __Erstes Echo rechts.__ Lässt die Echos rechts beginnen, bei __Ping-Pong__.
- __Abstand.__ Die Verzögerung einer Seite gegenüber der anderen beim ersten Echo, von 0 bis 1000 ms, bei __Versatz__. Sie wächst mit jeder Wiederholung. Ein kleiner Wert, wie die anfänglichen 20 ms, macht das Echo breiter. Ein großer Wert macht zwei daraus.
- __Rechts voraus.__ Lässt das rechte Echo zuerst ankommen, bei __Versatz__.

#### Die Klangfarbe der Echos ändern {#changer-le-timbre-des-echos}

Diese Einstellungen wirken nur auf die Echos. Ihre Wirkung nimmt mit jeder Wiederholung zu: Das dritte Echo ist stärker verändert als das erste.

Beginnen Sie mit diesen beiden. Oft genügen sie, damit die Echos hinter die Gitarre zurücktreten:

- __High-Cut der Wiederholungen.__ Nimmt die Höhen über der gewählten Frequenz weg, von 1000 bis 20000 Hz. Probieren Sie 4000 Hz für dunkle Echos. Bei 20000 Hz ist er ausgeschaltet.
- __Low-Cut der Wiederholungen.__ Nimmt die Bässe unter der gewählten Frequenz weg, von 20 bis 1000 Hz. Probieren Sie 150 Hz, wenn die Echos den Klang verwaschen. Bei 20 Hz ist er ausgeschaltet.

Wenn Sie mehr möchten: Drei Bereiche lassen sich um höchstens 12 dB anheben oder absenken. Bei 0 dB ändert ein Bereich nichts.

- **Die Bässe.** __Gain des Low-Shelf-Filters__ wirkt unter __Frequenz des Low-Shelf-Filters__, von 50 bis 500 Hz.
- **Die Mitten.** __Gain des Mittenbands__ wirkt rund um __Frequenz des Mittenbands__, von 200 bis 5000 Hz. __Breite des Mittenbands (Q)__ reicht von 0,3 bis 4: Ein niedriger Wert erfasst einen breiten Bereich, ein hoher Wert einen schmalen.
- **Die Höhen.** __Gain des High-Shelf-Filters__ wirkt über __Frequenz des High-Shelf-Filters__, von 1000 bis 10000 Hz.

Vorsicht, wenn __Feedback__ schon hoch ist: Ein Bereich, den Sie anheben, gewinnt mit jeder Wiederholung an Pegel, und die Echos klingen womöglich nicht mehr aus. Senken Sie dann __Feedback__ oder den Gain dieses Bereichs.

#### Die Echos durch ein NAM-Modell schicken {#faire-passer-les-echos-dans-un-modele-nam}

Die Echos können durch das Modell eines Verstärkers oder Pedals laufen. Mit jeder Wiederholung verzerren sie etwas mehr. Ihre Gitarre läuft nicht hindurch.

1. Wählen Sie das Delay aus und drücken Sie **Strg+M**.
2. Wählen Sie ein Modell aus und dann __Laden__.

Danach sind zwei Einstellungen verfügbar, von -24 bis 24 dB. Das „Loop-Modell“ ist das Modell, das Sie gerade in das Delay geladen haben.

- __Drive des Loop-Modells.__ Treibt die Echos in das Modell. Je höher der Wert, desto stärker verzerren sie.
- __Pegel des Loop-Modells.__ Macht die Echos am Ausgang des Modells lauter oder leiser.

Um zu Echos ohne Modell zurückzukehren, wählen Sie __Loop-Modell des Delays entfernen__ im Menü __Block__.

### Hall {#reverberation}

Der Hall gibt Ihrer Gitarre Raum, vom kleinen Zimmer bis zur riesigen Klangfläche. Man setzt ihn oft ans Ende.

Um einen hinzuzufügen, drücken Sie **Strg+Umschalt+R** oder wählen Sie __Hall hinzufügen…__ im Menü __Kette__.

#### Voreinstellungen des Halls {#prereglages-de-la-reverberation}

Für eine dezente Begleitung:

- __Kleiner Raum.__ Ein kurzer, natürlicher Raum.
- __Verstärker-Feder.__ Ein kurzer Federhall, wie ihn viele Verstärker haben.
- __Kurze Platte.__ Ein kurzer Hall für eine Rhythmusgitarre.

Für einen deutlicheren Raum:

- __Surf-Feder.__ Ein sehr ausgeprägter Federhall, wie in der Surfmusik.
- __Große Platte.__ Ein langer, dichter Hall.
- __Konzertsaal.__ Der Klang eines großen Saals.
- __Ambient-Fläche.__ Ein sehr langer Hall, so laut wie die Gitarre.

#### Einstellungen des Halls {#reglages-de-la-reverberation}

- __Typ.__ Der nachgeahmte Raum oder das nachgeahmte Gerät: __Digital__, __Raum__, __Platte__, __Feder__ oder __Konzertsaal__.
- __Abklingzeit.__ Die Dauer, von 0 bis 100 %. Für eine sehr lange Dauer nehmen Sie den Typ __Digital__ oder __Platte__.
- __Höhendämpfung.__ Wie schnell die Höhen verklingen, von 0 bis 100 %. Je höher der Wert, desto dunkler wird der Hall.
- __Mix.__ Mischt die Gitarre und den Hall. Der Anfangswert ist 25 %.
- __Breite.__ Verteilt den Hall zwischen links und rechts. Bei 0 % bleibt er in der Mitte. Ihre Gitarre bewegt sich nicht.

### Faltung {#convolution}

Ein Faltungsblock spielt eine [Impulsantwort](#ajouter-un-baffle), den klanglichen Fingerabdruck einer Box, eines Raums oder eines Geräts. Mit ihm setzen Sie eine Box an eine eigene Stelle und stellen sie getrennt ein, oder Sie holen sich die Akustik eines echten Ortes. Er ist der einzige Effekt ohne Voreinstellungen.

#### Eine Faltung hinzufügen {#ajouter-une-convolution}

1. Wählen Sie den Block aus, hinter dem sie stehen soll. Bei einer Box ist das der Verstärker.
2. Wählen Sie __Faltung hinzufügen…__ im Menü __Kette__.
3. Wählen Sie eine Datei aus und dann __Laden__. Der Block bekommt den Namen der Datei.

In diesem Fenster spielt __Allein abhören__ die Impulsantwort hinter dem Verstärker, der vor ihr liegt, ohne den Rest der Kette. Liegt kein Verstärker vor ihr, ist dieses Kontrollkästchen nicht verfügbar, und Sie hören die ganze Kette.

Um die Datei zu wechseln, wählen Sie den Block aus und drücken Sie **Strg+R**.

#### Einstellungen der Faltung {#reglages-de-la-convolution}

- __Pegel.__ Macht die Impulsantwort um höchstens 24 dB lauter oder leiser. Der Originalklang ändert sich nicht.
- __Mix.__ Mischt den Originalklang und die Impulsantwort. Bei einer Box beginnt Namplivi mit 100 %: Behalten Sie diesen Wert, sonst hören Sie auch den Verstärker ohne Box. Bei einem Raum beginnt es mit 25 %.

### Stereo-Verbreiterer {#elargisseur-stereo}

Der Stereo-Verbreiterer verteilt einen Monoklang zwischen links und rechts und hält die Bässe in der Mitte. Setzen Sie ihn in der Regel ans Ende der Kette. Ein Klang, der schon stereo ist, behält seine beiden Seiten.

Um einen hinzuzufügen, wählen Sie __Stereo-Verbreiterer hinzufügen…__ im Menü __Kette__.

#### Voreinstellungen des Stereo-Verbreiterers {#prereglages-de-l-elargisseur}

- __Leichte Verbreiterung.__ Öffnet den Klang ein wenig.
- __Verbreiterung für Kopfhörer.__ Öffnet ihn deutlich, zum Spielen mit Kopfhörer.

#### Einstellungen des Stereo-Verbreiterers {#reglages-de-l-elargisseur}

- __Breite.__ Wie weit der Klang verteilt wird, von 0 bis 100 %. Bei 0 % ändert er sich nicht.
- __Trennfrequenz.__ Die Grenze zwischen den Bässen, die in der Mitte bleiben, und dem Rest, der verteilt wird. Sie reicht von 32,5 bis 520 Hz.

### Pitch-Shifter {#pitch-shifter}

Der Pitch-Shifter ändert die Tonhöhe von allem, was Sie spielen, auch von Akkorden. So können Sie einen Halbton tiefer spielen, ohne umzustimmen, oder Ihre Gitarre mit der Oktave verdoppeln. Setzen Sie ihn in der Regel an den Anfang der Kette.

Um einen hinzuzufügen, wählen Sie __Pitch-Shifter hinzufügen…__ im Menü __Kette__. Ohne Voreinstellung transponiert er nichts, solange Sie __Transposition__ nicht geändert haben.

#### Voreinstellungen des Pitch-Shifters {#prereglages-du-pitch-shifter}

Diese Voreinstellungen transponieren die Gitarre. Den Originalklang hören Sie nicht mehr:

- __Einen Halbton tiefer__
- __Einen Ganzton tiefer__
- __Oktave darunter__
- __Oktave darüber__

Diese Voreinstellungen behalten Ihre Gitarre bei und fügen einen zweiten, leiseren Ton hinzu:

- __Dopplung mit Oktave__
- __Dopplung mit tiefer Oktave__, wie ein Oktavpedal
- __Dopplung mit Quinte__
- __Dopplung mit Quarte__
- __Dopplung mit großer Terz__
- __Dopplung mit kleiner Terz__

Eine Dopplung behält immer denselben Abstand. Eine Terz passt daher nur zu manchen Noten der Tonleiter. Für eine Stimme, die der Tonart folgt, nehmen Sie den [Harmonizer](#harmoniseur).

#### Einstellungen des Pitch-Shifters {#reglages-du-pitch-shifter}

- __Transposition.__ Die Änderung der Tonhöhe, von -24 bis 24 Halbtönen. Zwölf Halbtöne sind eine Oktave. __Bild-auf__ und __Bild-ab__ ändern sie um eine Oktave. Sie können auch einen Bruchteil eines Halbtons eintippen, etwa 0,1.
- __Analysefenster.__ Die Länge des Tonabschnitts, den der Block untersucht: 20, 30, 40 oder 60 ms. Ein langer Wert folgt tiefen Noten besser, verzögert den Ton aber stärker.
- __Mix.__ Mischt die Gitarre und den transponierten Ton.
- __Anschlag für die Wiedergabe ausrichten.__ Um live zu spielen, lassen Sie dieses Kontrollkästchen ohne Häkchen: Die Verzögerung ist kürzer. Um in einer Musiksoftware aufzunehmen, setzen Sie das Häkchen: Beim Abspielen sitzt die Note an der richtigen Stelle. Anfangs ist es in Namplivi nicht gesetzt, in einer Musiksoftware schon.

### Harmonizer {#harmoniseur}

Der Harmonizer fügt Ihren Soli eine zweite Stimme hinzu, wie zwei Gitarren, die in Terzen spielen. Sie nennen ihm die Tonleiter des Stücks, und er wählt zu jeder Note die passende Harmonie.

Um einen hinzuzufügen, wählen Sie __Harmonizer hinzufügen…__ im Menü __Kette__.

#### Dem Harmonizer die Tonart angeben {#indiquer-la-tonalite-a-l-harmoniseur}

1. Wählen Sie unter __Grundton__ die Note, nach der die Tonart benannt ist: __E__ für ein Stück in e-Moll. Die Liste nennt Halbtöne nur mit Kreuz: Für B nehmen Sie __Ais__. Sie können [diese Note auch spielen](#regler-la-tonique-en-jouant-une-note).
2. Wählen Sie unter __Tonleiter__ die Tonleiter des Stücks:
   - __Dur.__ Für ein Stück in Dur.
   - __Natürliches Moll.__ Für die meisten Stücke in Moll. Diese Tonleiter ist anfangs eingestellt.
   - __Dorisch.__ Eine Molltonleiter, deren sechste Note einen Halbton höher ist. In E wird aus dem C ein Cis.
   - __Harmonisches Moll.__ Eine Molltonleiter, deren siebte Note einen Halbton höher ist. In E wird aus dem D ein Dis.

In natürlichem e-Moll, mit einer Terz darüber, kommt zu einem E ein G und zu einem G ein H.

#### Den Grundton durch Spielen einer Note festlegen {#regler-la-tonique-en-jouant-une-note}

1. Wählen Sie den Harmonizer aus. Starten Sie den Ton mit **F5**, falls er gestoppt ist.
2. Wählen Sie __Grundton durch Spielen einer Note festlegen__ im Menü __Block__.
3. Wenn Sie „Spielen Sie eine Note“ hören, spielen Sie eine einzelne Note und lassen Sie sie klingen.

Namplivi nennt den erkannten Grundton, zum Beispiel „Grundton: A“. Die Tonleiter ändert sich nicht: Wählen Sie sie in der Liste. **Strg+Z** gibt Ihnen den vorigen Grundton zurück.

__Esc__ beendet das Zuhören, ohne etwas zu ändern. Wenn Namplivi zehn Sekunden lang keine Note erkennt, sagt es das, und der Grundton bleibt derselbe.

Im [Tab einer Spur](#utiliser-le-plugin-dans-un-logiciel-de-musique) starten Sie die Wiedergabe oder das Mithören der Spur, statt **F5** zu drücken.

Der Befehl ist nicht verfügbar, wenn der Ton gestoppt ist, und während einer [Not-Stummschaltung](#couper-le-son-en-urgence). Das gilt auch, wenn der Harmonizer oder der Pfad oder Abschnitt, in dem er liegt, ausgeschaltet ist.

#### Voreinstellungen des Harmonizers {#prereglages-de-l-harmoniseur}

- __Terz darüber__ und __Terz darunter.__ Die klassische Harmonie mit zwei Gitarren.
- __Leise Terz darüber.__ Dieselbe, im Hintergrund hinter der Gitarre.
- __Sexte darüber__ und __Sexte darunter.__ Eine Harmonie mit größerem Abstand.
- __Quinte darüber.__ Das Intervall eines Powerchords.
- __Quarte darunter.__ Dieselbe Note wie die Quinte, eine Oktave tiefer.

Eine Voreinstellung ändert nur das Intervall, die Richtung und den Mix. Die anderen Einstellungen lässt sie, wie sie sind.

#### Einstellungen des Harmonizers {#reglages-de-l-harmoniseur}

Um die Stimme zu wählen:

- __Intervall.__ Der Abstand zwischen Ihrer Note und der Stimme: __Terz__, __Quarte__, __Quinte__ oder __Sexte__.
- __Richtung.__ Legt die Stimme __Darüber__ oder __Darunter__.
- __Mix.__ Mischt die Gitarre und die Stimme. Bei 100 % hören Sie nur die Stimme.
- __Tiefster Ton.__ Noten, die tiefer sind als dieser Ton, bekommen keine Stimme. So können Sie auf den tiefen Saiten ein Riff ohne Harmonie spielen und danach ein harmonisiertes Solo. Die Liste reicht von **Gis 1** bis **E 6**. Die tiefe E-Saite einer Gitarre ist **E 2**. Anfangs steht die Liste auf **Gis 1**: Jede erkannte Note bekommt eine Stimme. Steht __Mix__ auf 100 %, hören Sie unterhalb des gewählten Tons nichts.

Um sie auf Ihre Gitarre abzustimmen:

- __Reine Intervalle.__ Passt den Abstand zwischen der Stimme und Ihrer Note ganz fein an, damit beide verschmelzen. Sonst können sie leicht schweben, wenn Sie die Note halten, wie zwei Saiten, die fast gestimmt sind. Dieses Kontrollkästchen ist anfangs ohne Häkchen: Die Stimme nimmt dann dieselben Intervalle wie eine gestimmte Gitarre.
- __Kammerton A4.__ Die Höhe des A, auf das Ihre Gitarre gestimmt ist, von 392 bis 494 Hz. Behalten Sie 440 Hz, außer Ihr A liegt auf einer anderen Frequenz, etwa 432 Hz. Sonst kann sich der Harmonizer in der Note irren. Diese Einstellung ist unabhängig von der des [Stimmgeräts](#personnaliser-l-accordeur).

Um die Bewegung und die Klangfarbe der Stimme zu ändern:

- __Gleiten.__ Die Zeit, in der die Stimme von einer Note zur nächsten gleitet, von 0 bis 1000 ms. Bei 0, dem Anfangswert, wechselt sie auf einen Schlag. Nach einer Pause setzt sie direkt auf ihrer Note ein.
- __Höhen der Stimme.__ Senkt sie ab oder hebt sie an, von -12 bis 12 dB. Ein negativer Wert macht die Stimme dunkler, ein positiver heller. Bei 0 dB, dem Anfangswert, ändert sie sich nicht. Ihre Gitarre bleibt von dieser Einstellung unberührt.
- __Formanten korrigieren.__ *Formanten* sind die Frequenzbereiche, die ein Instrument verstärkt, egal bei welcher Note. Sie geben ihm seine Klangfarbe. Eine transponierte Stimme wird nach oben hin dünner und nach unten hin dumpfer. Setzen Sie dieses Häkchen, damit sie die Klangfarbe Ihrer Gitarre behält. Anfangs ist es nicht gesetzt.

Um den Harmonizer nach einer Verzerrung einzusetzen:

- __Noten am cleanen Klang erkennen.__ Der Harmonizer erkennt Ihre Noten dann an der Gitarre, wie sie in die Kette hineingeht, vor allen Blöcken. Die Stimme selbst entsteht immer aus dem Ton, der beim Harmonizer ankommt. Dieses Kontrollkästchen ist anfangs ohne Häkchen.

#### Die Einstellungen des Harmonizers zurücksetzen {#retablir-les-reglages-de-l-harmoniseur}

Der Grundton, die Tonleiter, der Kammerton und der tiefste Ton hängen vom Stück ab. Wenn Sie davon etwas geändert haben, fragt [__Einstellungen zurücksetzen__](#retablir-les-reglages), ob auch das zurückgesetzt werden soll:

- __Nein.__ Behält diese Werte und setzt die anderen Einstellungen zurück. Das ist die Standardauswahl.
- __Ja.__ Setzt sie mit den anderen zurück: E, natürliches Moll, 440 Hz und Gis 1.
- __Abbrechen.__ Ändert nichts. __Esc__ bewirkt dasselbe.

#### Eine saubere Stimme erhalten {#obtenir-une-voix-juste}

- Spielen Sie immer nur eine Note auf einmal. Ein Akkord ergibt eine falsche oder gar keine Stimme.
- Setzen Sie den Harmonizer vor die Verzerrung, wo der Klang noch klar ist. Liegt er dahinter, setzen Sie das Häkchen bei __Noten am cleanen Klang erkennen__.
- Rechnen Sie mit einer ganz leichten Verzögerung des gesamten Tons, auch der Gitarre. Die Stimme setzt ein, wenn der Block die Note erkannt hat, bei tiefen Noten etwas später.
- Eine Note außerhalb der Tonleiter bekommt denselben Abstand wie die nächsttiefere Note der Tonleiter.

Auf einem Bass, der auf 440 Hz gestimmt ist, werden Noten unterhalb des vierten Bunds der E-Saite nicht erkannt.

## Mehrere Klänge parallel spielen {#jouer-plusieurs-sons-en-parallele}

Sie können zwei Verstärker mischen oder den reinen Klang Ihrer Gitarre neben einem Effekt behalten. Ein *paralleler Abschnitt* teilt den Ton auf mehrere *Pfade* auf, die gleichzeitig spielen, und führt sie danach wieder zusammen.

In der Kette enthält ein Abschnitt seine Pfade, und jeder Pfad enthält seine Blöcke. __Nach-rechts__ klappt einen Abschnitt oder einen Pfad auf, __Nach-links__ klappt ihn zu.

### Einen Block parallel hinzufügen {#ajouter-un-bloc-en-parallele}

1. Wählen Sie einen Block der Kette aus, zum Beispiel Ihren Verstärker.
2. Drücken Sie **Strg+Umschalt+B** oder wählen Sie __Parallel hinzufügen…__ im Menü __Kette__.
3. Wählen Sie Typ, Voreinstellung und Namen des neuen Blocks und dann __OK__. Bei einem NAM-Block oder einer Faltung wählen Sie anschließend die Datei.

Der ursprüngliche Block liegt jetzt in einem Pfad und der neue in einem anderen.

Um einen weiteren Pfad hinzuzufügen, wählen Sie einen Pfad, einen seiner Blöcke oder den Abschnitt aus und drücken Sie noch einmal **Strg+Umschalt+B**. Ein Abschnitt enthält höchstens acht Pfade. Ein Pfad kann keinen Abschnitt enthalten.

### Einen Block parallel duplizieren {#dupliquer-un-bloc-en-parallele}

Um zwei Versionen desselben Verstärkers zu spielen, eine links und eine rechts, wählen Sie den Block aus und drücken Sie **Strg+D**, den Befehl __Parallel duplizieren__ im Menü __Bearbeiten__. Die Kopie kommt in einen neuen Pfad und ist danach ausgewählt. Stellen Sie dann das [Panorama jedes Pfads](#regler-une-voie) ein.

Auf einem Pfad kopiert **Strg+D** den ganzen Pfad, mit seinen Blöcken und Einstellungen. Um einen Abschnitt zu duplizieren, drücken Sie **Strg+C** und dann **Strg+V**.

### Einen Block in einen anderen Pfad verschieben {#deplacer-un-bloc-d-une-voie-a-l-autre}

- **Alt+Nach-links** ist der Befehl __In vorherigen Pfad verschieben__.
- **Alt+Nach-rechts** ist der Befehl __In nächsten Pfad verschieben__.

Der Block kommt an das Ende des anderen Pfads. Ein Pfad ohne Blöcke verschwindet. Wenn nur noch ein Pfad übrig ist und Sie seine Einstellungen nicht geändert haben, kehren seine Blöcke an ihren Platz in der Kette zurück.

### Einen Pfad verschieben, kopieren und ausschalten {#deplacer-copier-et-desactiver-une-voie}

Die Befehle für Blöcke funktionieren auch auf einem Pfad und auf einem Abschnitt: [verschieben](#deplacer-un-bloc), [umbenennen](#renommer-un-bloc), [kopieren](#copier-un-bloc), [löschen](#supprimer-un-bloc) und [ausschalten](#desactiver-un-bloc).

Um einen kopierten Pfad einzufügen, wählen Sie zuerst einen Pfad aus: Die Kopie kommt dahinter. So können Sie einen Pfad auch in einen anderen Abschnitt setzen. Ein Abschnitt lässt sich nur in die Hauptkette einfügen, außerhalb aller Pfade.

Ein ausgeschalteter Pfad ist nicht stumm: Der Ton läuft durch ihn hindurch, aber nicht durch seine Blöcke. Um ihn stummzuschalten, setzen Sie das Häkchen bei __Diesen Pfad stummschalten__. Auch ein ausgeschalteter Abschnitt lässt den Ton durch, ohne seine Pfade zu spielen.

### Einen Pfad einstellen {#regler-une-voie}

Wählen Sie den Pfad aus und drücken Sie __Eingabe__, um zu seinen Einstellungen zu gelangen:

- __Lautstärke des Pfads.__ Wie laut er in der Mischung ist, von -60 bis 24 dB.
- __Panorama.__ Setzt den Pfad zwischen links und rechts. In der Mitte spielen beide Seiten mit voller Lautstärke. Wenn Sie zu einer Seite gehen, wird die andere leiser, bis sie verstummt.
- __Diesen Pfad stummschalten.__ Bringt ihn zum Schweigen, ohne ihn zu entfernen.
- __Diesen Pfad solo schalten.__ Bringt die anderen Pfade des Abschnitts zum Schweigen. Setzen Sie dieses Häkchen bei mehreren Pfaden, um sie zusammen zu hören.
- __Polarität umkehren.__ Dreht das Signal des Pfads um. Probieren Sie dieses Häkchen, wenn zwei Pfade zusammen hohl klingen oder leiser als einer allein.
- __Verzögerung des Pfads.__ Verschiebt den Pfad zeitlich, von 0 bis 250 ms. Einige Millisekunden zwischen einem Pfad links und einem Pfad rechts machen den Klang breiter.

### Das Panorama von der Kette aus verschieben {#deplacer-le-panoramique-depuis-la-chaine}

Auf einem Pfad oder einem seiner Blöcke, ohne die Einstellungen zu öffnen:

- **Strg+Umschalt+Nach-links**, der Befehl __Panorama nach links__, verschiebt den Pfad um 10 %.
- **Strg+Umschalt+Nach-rechts**, der Befehl __Panorama nach rechts__, verschiebt ihn um 10 % zur anderen Seite.
- **Strg+Umschalt+Pos1**, der Befehl __Panorama zentrieren__, setzt ihn zurück in die Mitte.

### Die Pfade auf den gleichen Pegel bringen {#donner-le-meme-niveau-aux-voies}

Ein lauterer Klang wirkt oft besser. Um zwei Pfade richtig zu vergleichen, bringen Sie sie auf den gleichen Pegel.

1. Starten Sie den Ton mit **F5**, falls er gestoppt ist.
2. Wählen Sie einen Pfad des Abschnitts aus.
3. Drücken Sie **Strg+Umschalt+L**, den Befehl __Pegel der Pfade angleichen__ im Menü __Block__. Auf einem Pfad führt __Tab__ auch zur gleichnamigen Schaltfläche.
4. Wenn Sie „Spielen Sie“ hören, spielen Sie einige Sekunden lang normal. Pausen zählen nicht.

Namplivi stellt __Lautstärke des Pfads__ für jeden Pfad ein und sagt Ihnen die Werte. Stummgeschaltete oder ausgeschaltete Pfade lässt es aus. __Esc__ beendet das Zuhören, und **Strg+Z** macht das Ergebnis rückgängig.

### Zwei Pfade korrigieren, die zusammen hohl klingen {#corriger-deux-voies-qui-sonnent-creux-ensemble}

Zwei Modelle können leicht zeitversetzt oder mit umgekehrter Polarität reagieren. Mischt man sie, verliert der Klang an Fülle.

Die Einstellung __Verzögerungs- und Polaritätsunterschiede ausgleichen__ des Abschnitts behebt das, und ihr Häkchen ist anfangs gesetzt. Namplivi misst die Modelle, verzögert die schnellsten Pfade und dreht die umgekehrten zurück. Es gleicht auch die Verzögerung eines Pitch-Shifters oder eines Harmonizers in einem Pfad aus. Wenn die Messung eines Modells nicht eindeutig ist, lässt Namplivi es unverändert: Probieren Sie dann __Polarität umkehren__ bei einem der Pfade.

## Ihre Klänge speichern und wiederfinden {#garder-et-retrouver-vos-sons}

Eine gespeicherte Kette bewahrt Ihren ganzen Klang. Eine Voreinstellung bewahrt einen einzelnen Block, damit Sie ihn in anderen Ketten wiederverwenden können.

### Eine Kette speichern und weitergeben {#enregistrer-et-partager-une-chaine}

1. Drücken Sie **Strg+S** oder wählen Sie __Kette speichern__ im Menü __Datei__.
2. Beim ersten Mal geben Sie der Datei einen Namen.

Um eine weitere Version zu behalten, drücken Sie **Strg+Umschalt+S**, den Befehl __Speichern unter…__.

Die Datei hat die Endung `.namplivi`. Sie enthält die Blöcke, ihre Einstellungen, ihre Modelle und ihre Impulsantworten. Um Ihren Klang weiterzugeben, schicken Sie nur diese eine Datei: Sie lässt sich auf jedem Computer mit Namplivi öffnen. Prüfen Sie vorher, ob die Lizenz der Modelle das erlaubt.

Die Audiokonfiguration ist nicht enthalten, denn sie hängt von Ihrer Hardware ab.

Wenn Sie eine Kette erneut speichern, bleibt die vorherige Version im selben Ordner, mit `.bak` am Ende ihres Namens. Um sie wieder zu öffnen, kopieren Sie diese Datei an einen anderen Ort und entfernen Sie `.bak` aus ihrem Namen.

### Eine Kette öffnen {#ouvrir-une-chaine}

1. Drücken Sie **Strg+O** oder wählen Sie __Kette öffnen…__ im Menü __Datei__.
2. Gehen Sie die Liste durch. __Details zur Kette__ nennt die Blöcke, die Modelle und das Datum.
3. Wählen Sie __Öffnen__.

Dieses Fenster bedienen Sie wie [den Modellbrowser](#trouver-un-modele-dans-vos-dossiers). Die Suche durchsucht auch die Details: Tippen Sie den Namen eines Verstärkers ein, um die Ketten zu finden, die ihn verwenden.

Setzen Sie das Häkchen bei __Vorhören__, um eine Kette zu hören, sobald Sie darauf stehen bleiben. Anfangs ist es nicht gesetzt. __Esc__ bringt Ihnen die geöffnete Kette zurück, so wie sie war.

### Von einer Kette zur anderen wechseln {#passer-d-une-chaine-a-l-autre}

- **Eine der letzten Ketten wieder öffnen.** Öffnen Sie im Menü __Datei__ das Untermenü __Zuletzt geöffnete Ketten__. Dort finden Sie die letzten neun.
- **Einen Ordner durchgehen.** Wählen Sie im Menü __Datei__ den Befehl __Nächste Kette__ oder __Vorherige Kette__. Namplivi folgt der alphabetischen Reihenfolge im Ordner der geöffneten Kette.

Der Ton läuft weiter, während Sie die Kette wechseln. Für einen Auftritt legen Sie Ihre Ketten in einen gemeinsamen Ordner und beginnen ihre Namen mit 01, 02, 03: Dann folgen sie in der Reihenfolge der Stücke aufeinander.

Namplivi empfängt kein MIDI: Sie können den Klang nicht mit einem MIDI-Fußcontroller wechseln.

### Eine neue Kette beginnen {#commencer-une-nouvelle-chaine}

Drücken Sie **Strg+N** oder wählen Sie __Neue Kette__ im Menü __Datei__. Die Kette ist leer, und der Ton läuft unverändert durch Namplivi.

Wenn die vorherige Kette nicht gespeicherte Änderungen hat, bietet Namplivi an, sie zu speichern. Das tut es auch, wenn Sie eine andere Kette öffnen oder Namplivi beenden.

### Mit den Beispielketten beginnen {#partir-des-chaines-d-exemple}

Namplivi bringt sechs Beispielketten mit, im Ordner `Documents\Namplivi\Chains\examples`:

- Classic Riffs In Stereo
- Contemplative 5150 lead
- Hold down the bass end
- Queen of Clean
- The 80s called
- Vintage Nashville Broadway

Ändern Sie sie nach Belieben. Beim Speichern fragt Namplivi nach einem anderen Ordner, und das Beispiel bleibt unverändert.

### Eine fehlende Datei wiederfinden {#retrouver-un-fichier-manquant}

Wenn ein Modell oder eine Impulsantwort nicht mehr an ihrem Platz ist, verwendet Namplivi die Kopie in der Kette. Gibt es keine, sucht es die Datei neben der Kette und dann in Ihren Ordnern, auch unter einem anderen Namen.

Findet es nichts, öffnet sich die Kette trotzdem, und Namplivi nennt, was fehlt. Legen Sie das Modell zurück in Ihren Modellordner oder die Impulsantwort in den Ordner der Impulsantworten und öffnen Sie die Kette erneut. Sie können auch [ein anderes Modell](#charger-un-modele-nam) in den Block laden.

### Dort weitermachen, wo Sie aufgehört haben {#reprendre-la-ou-vous-en-etiez}

Namplivi öffnet bei jedem Start Ihre letzte Kette. Lief der Ton, als Sie Namplivi beendet haben, startet er wieder. Hatten Sie ihn mit **F5** gestoppt oder mit der [Not-Stummschaltung](#couper-le-son-en-urgence) stummgeschaltet, bleibt er stumm.

Wenn Namplivi oder der Computer abgestürzt ist, kommt Ihre Kette mit ihren nicht gespeicherten Änderungen zurück. Drücken Sie dann **F5**, um den Ton zu starten.

### Einen Block als Voreinstellung speichern {#enregistrer-un-bloc-comme-prereglage}

1. Wählen Sie den Block aus.
2. Wählen Sie __Block als Voreinstellung speichern…__ im Menü __Block__.
3. Geben Sie der Datei einen Namen und speichern Sie sie.

Namplivi ordnet die Voreinstellungen nach Blocktyp. Eine Voreinstellung bewahrt die Einstellungen des Blocks und den Speicherort seines Modells oder seiner Impulsantwort, aber nicht diese Dateien selbst. Um einen vollständigen Klang weiterzugeben, [speichern Sie besser eine Kette](#enregistrer-et-partager-une-chaine).

### Eine Voreinstellung in einen Block laden {#charger-un-prereglage-dans-un-bloc}

1. Wählen Sie einen Block vom selben Typ wie die Voreinstellung aus.
2. Drücken Sie **Strg+P** oder wählen Sie __Voreinstellung laden…__ im Menü __Block__.
3. Gehen Sie die Liste durch. Mit __Vorhören__ hören Sie jede Voreinstellung in Ihrer Kette.
4. Wählen Sie __Laden__.

Der Block übernimmt die Einstellungen der Voreinstellung und behält seinen Namen. Wurde das Modell der Voreinstellung verschoben oder geändert, sagt Namplivi es und lädt den Rest.

### Einen Block aus einer Voreinstellung hinzufügen {#ajouter-un-bloc-depuis-un-prereglage}

1. Wählen Sie den Block aus, hinter dem der neue stehen soll.
2. Drücken Sie **Strg+Umschalt+A** oder wählen Sie __Aus Voreinstellung hinzufügen…__ im Menü __Block__.
3. Wählen Sie eine Voreinstellung aus und dann __Laden__.

Der neue Block trägt den Namen der Voreinstellung.

### Ihre Ordner öffnen {#ouvrir-vos-dossiers}

Ihre Dateien liegen in `Documents\Namplivi`: die Ketten in `Chains`, die Modelle in `Models`, die Impulsantworten in `Impulse responses` und die Voreinstellungen in `Presets`.

Um sie zu kopieren, umzubenennen oder zu löschen, gehen Sie über __Ordner öffnen__ im Menü __Datei__:

- __Namplivi-Ordner öffnen__
- __Ordner der Ketten öffnen__
- __Modellordner öffnen__
- __Ordner der Impulsantworten öffnen__
- __Ordner der Voreinstellungen öffnen__

Wenn Ihre Modelle woanders liegen, lassen Sie sie dort. Wählen Sie ihren Ordner im Modellbrowser: Beim nächsten Mal öffnet er sich dort.

## Sounds von TONE3000 herunterladen {#telecharger-des-sons-sur-tone3000}

TONE3000 ist eine kostenlose Website, auf der Gitarristen NAM-Modelle und Impulsantworten teilen. Um sie in Namplivi zu nutzen, brauchen Sie ein Konto, das ebenfalls kostenlos ist. Sie suchen, hören und laden herunter, ohne Ihre Kette zu verlassen.

### Sich bei TONE3000 anmelden {#vous-connecter-a-tone3000}

1. Drücken Sie **Strg+Umschalt+T** oder wählen Sie __TONE3000 durchsuchen…__ im Menü __TONE3000__.
2. Wählen Sie __Bei TONE3000 anmelden__. Ihr Browser öffnet sich.
3. Melden Sie sich an oder erstellen Sie ein Konto und kehren Sie dann zu Namplivi zurück.

Das machen Sie nur einmal. Namplivi merkt sich die Anmeldung.

Wenn der Browser nicht zu Namplivi zurückführt, verwenden Sie einen Code:

1. Wählen Sie __Mit einem Code anmelden__.
2. Wählen Sie __Anmeldeseite öffnen__. Der Code ist dort schon eingetragen. Um ihn auf einem anderen Gerät einzutippen, lesen Sie ihn im Fenster oder wählen Sie __Code kopieren__.
3. Bestätigen Sie auf der Website. Danach meldet sich Namplivi von selbst an.

Um sich abzumelden, wählen Sie __Von TONE3000 abmelden__ im Menü __TONE3000__.

### Einen Sound suchen {#chercher-un-son}

1. Gehen Sie im TONE3000-Fenster zum Tab __Suche__. **Strg+Tab** wechselt von einem Tab zum anderen.
2. Tippen Sie unter __Suchen__ einen Verstärker, ein Pedal oder einen Ersteller ein und drücken Sie __Eingabe__.
3. Gehen Sie die Liste __Sounds__ durch. __Sound-Details__ nennt den Ersteller, das Gerät, die Lizenz und die Beschreibung des ausgewählten Sounds.

Um die vollständige Seite eines Sounds zu lesen, wählen Sie __Seite des Sounds auf TONE3000 öffnen__.

Die anderen Tabs zeigen:

- __Favoriten.__ Die Sounds, die Sie sich gemerkt haben.
- __Im Trend.__ Die Sounds, die gerade beliebt sind.
- __Neu.__ Die neuesten.
- __Meine Downloads bei TONE3000.__ Die Sounds, die Sie mit Ihrem Konto schon heruntergeladen haben.
- __Meine Sounds.__ Die Sounds, die Sie veröffentlicht haben.

### Die Suche eingrenzen {#preciser-la-recherche}

Eine nicht verfügbare Einstellung gilt im geöffneten Tab nicht. Namplivi merkt sich Ihre Auswahl.

- __Typ.__ __NAM-Modelle__, anfangs eingestellt, __Impulsantworten__ oder __Alle__.
- __Gerät.__ Anfangs sind alle Häkchen gesetzt. Entfernen Sie das Häkchen bei __Alle__, um alle auf einmal zu entfernen, und setzen Sie es dann bei __Verstärker und Box__, __Verstärkertopteil__, __Box__, __Pedal__, __Studiogerät__, __Akustischer Raum__ oder __Experimentell__. Drücken Sie __Eingabe__, um die Suche neu zu starten. Ist kein Häkchen gesetzt, werden alle Sounds angezeigt. Ein Topteil hat keine Box: Sie müssen dann [eine Box hinzufügen](#ajouter-un-baffle).
- __Architektur.__ Die Generation der Modelle: __A2__, anfangs eingestellt, __A1__ oder __Eigene__. Wenn Sie einen etwas älteren Sound nicht finden, versuchen Sie es mit __A1__.
- __Sortieren nach.__ Die Reihenfolge der Sounds: __Relevanz__, __Im Trend__, __Neueste__ oder __Am häufigsten heruntergeladen__.
- __Nur verifizierte Ersteller.__ Zeigt nur Ersteller, die TONE3000 verifiziert hat.
- __Nur kalibrierte Modelle.__ Zeigt nur Modelle, die den Pegel ihrer Aufnahme angeben. Sie profitieren vom [maximalen Pegel Ihres Interfaces](#indiquer-le-niveau-maximal-de-votre-interface).

### Einen Sound als Favoriten merken {#garder-un-son-en-favori}

Wählen Sie den Sound in der Liste aus und drücken Sie **Strg+D**. Drücken Sie noch einmal, um ihn aus Ihren Favoriten zu entfernen.

### Einen Sound in Ihrer Kette anhören {#ecouter-un-son-dans-votre-chaine}

1. Bevor Sie TONE3000 öffnen, wählen Sie in Ihrer Kette den Block aus, den Sie ersetzen möchten, zum Beispiel Ihren Verstärker.
2. Starten Sie den Ton mit **F5**, falls er gestoppt ist.
3. Wählen Sie in TONE3000 einen Sound aus und dann __Anhören__.
4. Spielen Sie. Sie hören den Sound anstelle des Blocks, mit Ihren Effekten.
5. Wählen Sie __Anhören beenden__ oder gehen Sie zu einem anderen Sound.

Wenn der ausgewählte Block diese Art von Datei nicht aufnimmt, zum Beispiel ein Kompressor eine Box, hören Sie den Sound in einem neuen Block direkt dahinter.

Ihre Kette ändert sich nicht, und auf Ihrem Computer bleibt nichts zurück.

### Einen Sound in Ihre Kette setzen {#mettre-un-son-dans-votre-chaine}

Wählen Sie einen Sound in der Liste aus und dann eine dieser Schaltflächen:

- __In den ausgewählten Block laden.__ Ersetzt das Modell oder die Impulsantwort des Blocks.
- __Als neuen Block hinzufügen.__ Fügt einen Block hinter dem ausgewählten hinzu.

Namplivi lädt den Sound bei Bedarf herunter und schließt dann das Fenster.

Ein Sound enthält oft mehrere Modelle, zum Beispiel einen Verstärker in verschiedenen Einstellungen. Aus der Liste nimmt Namplivi das erste in der gewählten Architektur. Um ein anderes zu wählen, drücken Sie __Eingabe__ auf dem Sound und wählen Sie dann das gewünschte Modell unter __Modelle__ aus. __Esc__ führt zur Liste zurück.

### Für später herunterladen {#telecharger-pour-plus-tard}

Wählen Sie einen Sound aus und dann __Herunterladen__. Sie erhalten alle seine Modelle in der gewählten Architektur.

Um nur einige davon zu nehmen:

1. Drücken Sie __Eingabe__ auf dem Sound. Bei den Modellen, die Sie noch nicht haben, ist das Häkchen schon gesetzt.
2. Entfernen Sie mit der **Leertaste** das Häkchen bei denen, die Sie nicht möchten.
3. Wählen Sie die Schaltfläche __Herunterladen__. Sie sagt, wie viele Modelle sie holt.

__Esc__ bricht einen laufenden Download ab. Wenn eine Datei nicht heruntergeladen werden konnte, nennt das [__Protokoll__](#relire-les-annonces-dans-le-journal) den Grund.

Die Schaltfläche ändert sich, wenn Sie einen Teil des Sounds schon haben. __Die fehlenden Modelle herunterladen__ vervollständigt die Sammlung. __Erneut herunterladen__ ersetzt die Dateien, wenn Sie zustimmen.

Die Dateien kommen in Ihre Ordner für Modelle und für Impulsantworten, in einen Unterordner mit dem Namen des Erstellers und des Sounds. Sie finden sie wieder, wenn Sie [ein Modell laden](#charger-un-modele-nam) oder [eine Box hinzufügen](#ajouter-un-baffle).

### Einen Download löschen {#supprimer-un-telechargement}

1. Gehen Sie im TONE3000-Fenster zum Tab __Meine Downloads bei TONE3000__.
2. Wählen Sie den Sound aus und drücken Sie __Entf__ oder wählen Sie __Download löschen__ im Kontextmenü.

Die Dateien kommen in den Papierkorb. Wenn Ihre Kette diesen Sound verwendet, warnt Namplivi Sie vorher und nennt die betroffenen Blöcke. Ein Faltungsblock, der ihn verwendet, wird gelöscht.

Der Sound bleibt in der Liste: Sie zeigt alles, was Ihr Konto heruntergeladen hat, auch was nicht mehr auf dem Computer ist.

## Stimmen {#vous-accorder}

Das Stimmgerät sagt Ihnen, welche Note Sie spielen und um wie viel sie zu hoch oder zu tief ist. Es spielt auch einen *Referenzton*, damit Sie nach Gehör stimmen können. Es funktioniert für Gitarre und Bass, bis hinunter zum tiefen H eines Fünfsaiters.

### Eine Saite stimmen {#accorder-une-corde}

1. Drücken Sie **Strg+T** oder wählen Sie __Stimmgerät…__ im Menü __Audio__. Der Ton startet, falls er gestoppt war. Beim ersten Mal erscheint eine Erklärung: __Esc__ schließt sie.
2. Spielen Sie eine Saite. Namplivi sagt die nächstgelegene Note und die Abweichung an, zum Beispiel „A 2, 4 Cent zu hoch“. Ein *Cent* ist ein Hundertstel eines Halbtons.
3. Drehen Sie am Stimmwirbel. Je näher Sie kommen, desto voller wird der Referenzton: Eine Oktave kommt hinzu, dann eine zweite, sobald die Saite gestimmt ist.
4. Wenn Sie alle drei Töne hören, gehen Sie zur nächsten Saite.
5. Drücken Sie __Esc__, um das Stimmgerät zu schließen.

Anfangs hören Sie nur den Referenzton, ohne Ihre Gitarre. Um sie ebenfalls zu hören, ändern Sie __Was zu hören ist__.

### Wählen, was das Stimmgerät ansagt {#choisir-ce-que-dit-l-accordeur}

- __Gehörte Note.__ Zeigt die letzte Note und ihre Abweichung.
- __Note ansagen.__ Diese Schaltfläche wiederholt die letzte Note.
- __Noten ansagen.__ Sagt jede Note an, die Sie spielen. Entfernen Sie dieses Häkchen, um nur nach Gehör zu stimmen.
- __Abweichung ansagen.__ Sagt nach dem Namen der Note auch die Abweichung an und wiederholt sie, wenn sie sich ändert.

Bei __Noten ansagen__ und __Abweichung ansagen__ ist das Häkchen anfangs gesetzt.

### Das Stimmgerät anpassen {#personnaliser-l-accordeur}

- __Was zu hören ist.__ Zur Auswahl stehen __Nur Referenzton__, __Referenzton und Gitarre ohne Effekte__ oder __Referenzton und Kette__.
- __Wellenform.__ Die Klangfarbe des Referenztons: __Rechteck__, __Sägezahn__, anfangs eingestellt, __Sinus__, die weichste, oder __Dreieck__.
- __Kammerton A4.__ Die Referenztonhöhe, von 400 bis 480 Hz. Bleiben Sie bei 440 Hz, außer wenn die anderen Musiker einen anderen Wert verwenden.
- __Stimm-Schwelle.__ Die Abweichung, unter der eine Saite als gestimmt gilt, von 1 bis 10 Cent. Der Anfangswert ist 3.
- __Notenhaltezeit.__ Wie lange eine Note klingen muss, damit sie zählt, von 50 bis 500 ms. Erhöhen Sie diesen Wert, wenn das Stimmgerät zu schnell die Note wechselt.

Um den Klang des Referenztons einzustellen:

- __Lautstärke des Referenztons.__ Regelt das Ganze.
- __Lautstärke des Grundtons.__ Regelt den Ton selbst.
- __Lautstärke der ersten Oktave.__ Regelt die Oktave, die hinzukommt, wenn Sie sich nähern.
- __Lautstärke der zweiten Oktave.__ Regelt die Oktave, die hinzukommt, wenn die Saite gestimmt ist.

Namplivi behält diese Einstellungen für das nächste Mal.

### Die Bundreinheit prüfen {#verifier-la-justesse-le-long-du-manche}

Stimmen Sie die leere Saite und spielen Sie sie dann im zwölften Bund. Wenn sich die Abweichung ändert, muss der Saitenreiter eingestellt werden:

- **Die Note ist zu hoch.** Schieben Sie den Saitenreiter vom Hals weg.
- **Die Note ist zu tief.** Schieben Sie ihn zum Hals hin.

Stimmen Sie die Saite nach jeder Einstellung neu.

## Die Pegel einstellen {#regler-les-niveaux}

### Den Eingangspegel einstellen {#regler-le-niveau-d-entree}

1. Starten Sie den Ton mit **F5**, falls er gestoppt ist.
2. Wählen Sie __Eingangspegel prüfen__ im Menü __Audio__. Eine gleichnamige Schaltfläche finden Sie in den [globalen Einstellungen](#parcourir-les-reglages-globaux).
3. Wenn Sie „Spielen Sie kräftig“ hören, spielen Sie so kräftig wie auf der Bühne.
4. Hören Sie sich das Ergebnis an und drehen Sie dann am Gain-Regler Ihres Interfaces, wenn Namplivi Sie dazu auffordert.
5. Wiederholen Sie das, bis Sie hören, dass der Pegel stimmt.

Namplivi hört etwa vier Sekunden Spiel an, Pausen nicht mitgezählt. Es ändert keine Einstellung. __Esc__ bricht die Prüfung ab, und sie endet von selbst, wenn Sie nicht spielen.

Der Pegel stimmt, wenn Ihre lautesten Noten zwischen 3 und 20 dB unter der Übersteuerung bleiben.

### Die Gesamtlautstärke einstellen {#regler-le-volume-general}

__Gesamtlautstärke__ regelt die ganze Kette, nach dem letzten Block, von -60 bis 24 dB. Sie finden sie in den [globalen Einstellungen](#parcourir-les-reglages-globaux). Sie wird mit der Kette gespeichert.

Zwei Tasten ändern sie um 1 dB, wo immer Sie im Fenster sind. Auf einer deutschen PC-Tastatur senkt das **Doppelkreuz** sie, und das **Pluszeichen** hebt sie an. Für eine andere Tastatur lesen Sie [Tasten, die von Ihrer Tastatur abhängen](#les-touches-qui-dependent-de-votre-clavier).

### Den Ausgangspegel prüfen {#verifier-le-niveau-de-sortie}

1. Starten Sie den Ton mit **F5**, falls er gestoppt ist.
2. Wählen Sie __Ausgangspegel prüfen__ im Menü __Audio__. Auf einer deutschen Tastatur können Sie auch **Ä** drücken.
3. Wenn Sie „Spielen Sie kräftig“ hören, spielen Sie kräftig.

Namplivi sagt, wie viel Abstand bis zur Übersteuerung bleibt oder um wie viel der Ausgang übersteuert. Es ändert die Lautstärke nicht.

### Eine Übersteuerung am Ausgang korrigieren {#corriger-une-saturation-en-sortie}

Wenn der Ausgang übersteuert, warnt Namplivi Sie, sagt, um wie viel, und nennt die Taste, die es behebt. Auf einer deutschen Tastatur ist es **Ü**. Sie können auch __Übersteuerung am Ausgang korrigieren__ im Menü __Audio__ wählen.

Namplivi senkt dann __Gesamtlautstärke__ genau so weit wie nötig, plus 1 dB Reserve. Wenn Sie genauso spielen, übersteuert der Ausgang nicht mehr. Drehen Sie Ihren Kopfhörer oder Ihre Lautsprecher lauter, um die verlorene Lautstärke auszugleichen.

Namplivi senkt die Lautstärke nie, ohne dass Sie es verlangen. **Strg+Z** macht die Korrektur rückgängig.

Wenn Ihre Gitarre weniger verzerrt klingen soll, ist das etwas anderes: Senken Sie den [Eingangs-Gain des NAM-Blocks](#regler-un-bloc-nam).

### Den maximalen Pegel Ihres Interfaces angeben {#indiquer-le-niveau-maximal-de-votre-interface}

Diese Einstellung ist optional. Durch sie weiß Namplivi, mit welchem tatsächlichen Pegel Ihre Gitarre spielt. Das Modell eines Verstärkers verzerrt dann ungefähr so stark wie der Verstärker selbst.

1. Suchen Sie im Datenblatt Ihres Interfaces den maximalen Eingangspegel des Instrumenteneingangs, in dBu.
2. Drücken Sie **F4**, um die Audiokonfiguration zu öffnen.
3. Tippen Sie diesen Wert, von -20 bis 40, unter __Maximaler Eingangspegel in dBu__ ein und wählen Sie dann __Übernehmen__.
4. Stellen Sie den Gain des Interfaces auf die Position, die das Datenblatt nennt, meist das Minimum.

Der Wert stimmt nur für diese Position des Gain-Reglers. Wenn Sie ihn nicht kennen, lassen Sie das Feld leer.

Nur Modelle, die ihren Pegel angeben, profitieren davon. Wenn ein Pedal und der Verstärker dahinter ihn beide angeben, steuert das Pedal den Verstärker so an wie in Wirklichkeit.

Namplivi merkt sich für jedes Audiointerface einen Wert.

### Die Pegel eines NAM-Blocks messen {#mesurer-les-niveaux-d-un-bloc-nam}

Die numerische Messanzeige misst den Pegel vor und nach einem Modell. Sie hilft vor allem zu verstehen, warum ein Klang zu leise oder zu laut ist.

1. Wählen Sie bei laufendem Ton einen NAM-Block aus.
2. Drücken Sie **Strg+L** oder wählen Sie __Numerische NAM-Messanzeige…__ im Menü __Block__.
3. Wählen Sie __Zwei Sekunden messen__ und spielen Sie dann.

Sie lesen die Pegel an drei Stellen: am Eingang von Namplivi, am Eingang des Modells und am Ausgang des Blocks. Der *Spitzenwert* ist der höchste Pegel, *RMS* der mittlere. Beide werden in [dBFS](#lire-les-unites) angegeben: Je näher die Zahl an 0 liegt, desto lauter ist der Ton.

__Messung abbrechen__ beendet die Messung und zeigt die schon gemessenen Pegel. **Strg+L** wechselt von diesem Fenster zur Kette und zurück.

## Audio konfigurieren {#configurer-l-audio}

Drücken Sie **F4** oder wählen Sie __Audiokonfiguration…__ im Menü __Audio__. Nichts ändert sich, solange Sie nicht __Übernehmen__ wählen.

Auf einem Mac sind manche Einstellungen anders: Lesen Sie [Audio auf dem Mac konfigurieren](#configurer-l-audio-sur-mac).

### Ihr Audiointerface wählen {#choisir-votre-interface-audio}

- __ASIO-Treiber.__ Ihr Audiointerface.
- __Treiber-Bedienfeld…__ Öffnet die Einstellungen des Herstellers.
- __Eingangskanal.__ Der Eingang, an den die Gitarre angeschlossen ist.
- __Ausgangsgerät.__ Wohin der Ton geht. Behalten Sie __Ausgänge des ASIO-Treibers__, um mit der geringsten Verzögerung zu spielen. Ein Windows-Gerät, zum Beispiel ein Bluetooth- oder USB-Kopfhörer, funktioniert auch, bringt aber mehr Verzögerung.
- __Linker Ausgangskanal__ und __Rechter Ausgangskanal.__ Die verwendeten Ausgänge. Mit einem Windows-Gerät sind sie nicht verfügbar.
- __Testton.__ Spielt einen Ton links und dann rechts, damit Sie Ihre Wahl prüfen können, bevor Sie sie übernehmen.
- __Geräte aktualisieren.__ Bringt die Listen auf den neuesten Stand, wenn Sie gerade ein Audiointerface angeschlossen haben.

Namplivi merkt sich die Einstellungen jedes Interfaces.

### Die Latenz verringern, die Verzögerung zwischen Fingern und Ton {#reduire-la-latence-le-retard-entre-vos-doigts-et-le-son}

- __Angeforderte Periode in Samples.__ Wie viel Ton auf einmal verarbeitet wird. Ein kleiner Wert verringert die Latenz, verlangt dem Computer aber mehr ab. Senken Sie ihn nach und nach, bis [der Ton knackt](#le-son-craque), und gehen Sie dann eine Stufe zurück. Ihr Audiointerface kann bei einer anderen Periode bleiben als der angeforderten: [Der Audiostatus](#lire-l-etat-audio) nennt die tatsächlich verwendete.
- __Abtastrate in Hertz.__ Wählen Sie am besten 48000, die Abtastrate, mit der Namplivi spielt. Die anderen rechnet es um.

Auch manche Blöcke bringen eine Verzögerung mit sich: der [Pitch-Shifter](#pitch-shifter), der [Harmonizer](#harmoniseur) und, viel weniger, ein NAM-Block mit [Oversampling](#reduire-les-sons-parasites-d-une-forte-distorsion).

### Störgeräusche bei starker Verzerrung verringern {#reduire-les-sons-parasites-d-une-forte-distorsion}

Eine starke Verzerrung kann Töne hinzufügen, die nicht zu Ihren Noten gehören. __Oversampling der NAM-Modelle__ verringert sie, verlangt dem Computer aber mehr Rechenleistung ab.

- __Nein.__ Anfangs eingestellt.
- **2×**, **4×** oder **8×.** Je höher der Wert, desto weniger Störgeräusche bleiben. Jeder NAM-Block braucht etwa um diesen Faktor mehr Rechenleistung.

Versuchen Sie zuerst **2×**. Gehen Sie auf einen kleineren Wert zurück, wenn der Ton knackt. Modelle, deren [Details](#trouver-un-modele-dans-vos-dossiers) die Architektur LSTM nennen, profitieren nicht davon.

### Zu einem Stück spielen oder sich aufnehmen {#jouer-sur-un-morceau-ou-vous-enregistrer}

Namplivi spielt keine Stücke ab und nimmt nicht auf, was Sie spielen.

- **Um zu einem Stück zu spielen.** Starten Sie es in einer anderen Anwendung. Wenn Sie nicht beides zusammen hören, wählen Sie unter __Ausgangsgerät__ ein Windows-Gerät.
- **Um sich aufzunehmen.** Verwenden Sie [das Plugin in einer Musiksoftware](#utiliser-le-plugin-dans-un-logiciel-de-musique).

### Ihr Audiointerface abziehen und wieder anschließen {#debrancher-et-rebrancher-votre-interface}

Sie können Ihr Audiointerface abziehen, ohne Namplivi zu schließen. Der Ton stoppt und kommt von selbst zurück, wenn Sie es wieder anschließen, außer während einer [Not-Stummschaltung](#couper-le-son-en-urgence).

### Den Audiostatus lesen {#lire-l-etat-audio}

Drücken Sie **Strg+I** oder wählen Sie __Audio- und Modellstatus…__ im Menü __Audio__. Das Fenster nennt:

- Das Audiointerface, die Abtastrate und die Periode, die verwendet werden, und ob Namplivi die Abtastrate umrechnet.
- Die gesamte Latenz, in Millisekunden.
- Den Pegel am Eingang in dem Moment, in dem Sie das Fenster öffnen, und den höchsten Pegel am Ausgang.
- Die Auslastung des Computers, dann die jedes Blocks, vom höchsten bis zum geringsten Bedarf. Nahe 100 % kann der Ton knacken.
- Die Anzahl der Fehler.
- Das Modell des ausgewählten Blocks.

Die Werte ändern sich nicht, während Sie lesen. Um sie zu aktualisieren, schließen Sie das Fenster mit __Esc__ und öffnen Sie es wieder.

## Das Plugin in einer Musiksoftware verwenden {#utiliser-le-plugin-dans-un-logiciel-de-musique}

Mit dem Namplivi-Plugin nehmen Sie Ihre Gitarre in einer Musiksoftware auf. Den Klang bauen Sie in Namplivi auf, mit denselben Befehlen.

Das Plugin wurde mit REAPER getestet, und auf dem Mac mit GarageBand.

### Das Plugin zu einer Spur hinzufügen {#ajouter-le-plugin-a-une-piste}

1. Fügen Sie in Ihrer Musiksoftware den Effekt **Namplivi** zur Spur Ihrer Gitarre hinzu. Unter Windows ist er ein VST3-Plugin.
2. Öffnen Sie das Fenster des Plugins.
3. Wählen Sie __In Namplivi bearbeiten__.

Namplivi öffnet sich mit einem neuen Tab. Er trägt den Namen der Spur oder „Instanz 1“, wenn sie keinen hat. Dort bauen Sie die Kette auf wie gewohnt. Jedes Plugin hat seinen eigenen Tab.

Das Fenster des Plugins enthält auch ein Feld __Status__. Es nennt den Namen der Kette und sagt, ob das Plugin mit Namplivi verbunden ist. Bei einem Problem erscheint ein Feld __Fehler__.

### Von einem Tab zum anderen wechseln {#passer-d-un-onglet-a-l-autre}

- **Strg+Tab** ist der Befehl __Nächster Tab__ und **Strg+Umschalt+Tab** der Befehl __Vorheriger Tab__.
- **Strg+1** bis **Strg+9** führen direkt zu einem Tab, von __Tab 1__ bis __Tab 9__. Der erste ist der lokale Tab.
- **Strg+F4**, der Befehl __Tab schließen__, schließt den Tab einer Spur. Das Plugin spielt weiter. Um seinen Tab wieder zu öffnen, wählen Sie erneut __In Namplivi bearbeiten__.

Der lokale Tab lässt sich nicht schließen.

### Den Eingangsmodus wählen {#choisir-le-mode-d-entree}

Eine Spur kann stereo sein. In den [globalen Einstellungen](#parcourir-les-reglages-globaux) ihres Tabs bestimmt __Eingangsmodus__, was die Kette erhält:

- __Mittelwert beider Kanäle.__ Mischt links und rechts.
- __Nur links__ oder __Nur rechts.__ Nimmt nur eine Seite. Wählen Sie die Seite der Gitarre, wenn die andere leer ist.
- __Dual-Mono.__ Verarbeitet links und rechts getrennt, mit derselben Kette. Wählen Sie das, wenn die Spur zwei verschiedene Klänge enthält.

### Ihren Klang mit dem Stück speichern {#enregistrer-votre-son-avec-le-morceau}

Ihre Musiksoftware speichert die Kette zusammen mit dem Stück. Um sie anderswo wiederzuverwenden, drücken Sie **Strg+S** im Tab der Spur: So behalten Sie eine Kopie davon in einer Datei.

In diesem Tab ersetzen **Strg+N** und **Strg+O** die Kette, ohne Ihnen das Speichern anzubieten. **Strg+Z** bringt Ihnen die vorherige zurück.

### Das Plugin automatisieren {#automatiser-le-plugin}

Ihre Musiksoftware kann zwei Einstellungen des Plugins im Verlauf des Stücks verändern, jede von -60 bis 24 dB:

- __Eingangs-Gain.__ Der Pegel der Gitarre vor der Kette.
- __Ausgangslautstärke.__ Der Pegel nach der Kette.

### Verstehen, was im Tab einer Spur anders ist {#comprendre-ce-qui-change-dans-l-onglet-d-une-piste}

- **Starten des Tons.** Das übernimmt Ihre Musiksoftware, und **F5** hat hier keine Funktion. Um den Ton nach einer Not-Stummschaltung wieder einzuschalten, drücken Sie erneut **Strg+Umschalt+Leertaste**.
- __Audiokonfiguration.__ **F4** regelt nur den maximalen Eingangspegel und das Oversampling. Diese beiden Einstellungen gelten auch für den lokalen Tab.
- __Stimmgerät.__ Es hört die Spur und spielt seinen Referenzton in der Spur.
- __Delay.__ Es folgt [dem Tempo des Stücks](#caler-les-echos-sur-le-tempo).
- **Prüfen der Pegel.** Starten Sie zuerst die Wiedergabe oder das Mithören der Spur, wenn Namplivi Sie dazu auffordert. Die [beiden Einstellungen des Plugins](#automatiser-le-plugin) zählen nicht mit: Der Eingang wird vor __Eingangs-Gain__ gemessen, der Ausgang vor __Ausgangslautstärke__.
- **Übersteuerung.** Korrigieren Sie sie wie gewohnt oder machen Sie die Spur in Ihrer Musiksoftware leiser: Der Ton wird wieder sauber.
- **Verzögerung der Blöcke.** Ihre Musiksoftware gleicht die Verzögerung des Pitch-Shifters und des Harmonizers bei der Wiedergabe aus.

### Das Plugin ohne die Anwendung verwenden {#utiliser-le-plugin-sans-l-application}

Das Plugin spielt Ihre Kette auch, wenn Namplivi geschlossen ist. Sie öffnen Namplivi nur, um den Klang zu ändern.

In diesem Fall wirkt die [Not-Stummschaltung](#couper-le-son-en-urgence) nicht auf das Plugin. Schalten Sie den Ton in Ihrer Musiksoftware stumm.

## Namplivi anpassen und aktualisieren {#personnaliser-et-mettre-a-jour-namplivi}

### Die Sprache wechseln {#changer-de-langue}

Öffnen Sie im Menü __Optionen__ das Untermenü __Sprache__ und wählen Sie eine Sprache. Die Änderung gilt sofort.

Namplivi spricht sieben Sprachen: **Deutsch**, **English**, **Español**, **Français**, **Italiano**, **Português (Brasil)** und **日本語** (Japanisch). Beim ersten Mal übernimmt es die Sprache von Windows, oder Englisch, wenn es sie nicht spricht.

### Namplivi aktualisieren {#mettre-a-jour-namplivi}

Schließen Sie zuerst Ihre Musiksoftware: Die Anwendung und das Plugin müssen dieselbe Version haben.

Namplivi sucht bei jedem Start nach einer neuen Version. Sie können lesen, was neu ist, und dann __Ja__ wählen, um sie zu installieren. Namplivi schließt sich, aktualisiert sich und startet neu. Ihre nicht gespeicherten Änderungen bleiben erhalten.

Namplivi bietet jede Version nur einmal an, und nie, während der Ton läuft. Um sie später zu installieren, wählen Sie __Nach Updates suchen…__ im Menü __Hilfe__.

### Ihre Version herausfinden {#connaitre-votre-version}

Wählen Sie __Über Namplivi__ im Menü __Hilfe__. Dort finden Sie die Version, die Lizenz und die verwendeten Komponenten.

### Ein Problem melden {#signaler-un-probleme}

1. Setzen Sie im Menü __Hilfe__ das Häkchen bei __Detailliertes Protokoll__.
2. Lassen Sie das Problem noch einmal auftreten.
3. Wählen Sie im Menü __Hilfe__ den Befehl __Ordner des Diagnoseprotokolls öffnen__. Die Datei `namplivi.log` ist ausgewählt.
4. Beschreiben Sie das Problem, auf Englisch oder Französisch, auf der [Problemseite von Namplivi](https://github.com/thyhellcat/namplivi/issues). Fügen Sie die Datei bei.

Diese Datei kann Namen von Ordnern und Dateien Ihres Computers enthalten. Lesen Sie sie durch, bevor Sie sie veröffentlichen.

### Namplivi deinstallieren {#desinstaller-namplivi}

Deinstallieren Sie Namplivi über die Einstellungen von Windows, wie jede andere Anwendung. Sie werden gefragt, ob Sie auch seine Einstellungen löschen möchten. __Ja__ löscht außerdem die Sicherungskopie Ihrer letzten Kette sowie die Modelle und Impulsantworten, die Namplivi aus den geöffneten Ketten kopiert hat. In beiden Fällen bleiben Ihre Dateien im Ordner `Documents\Namplivi` erhalten. Ihre Anmeldung bei TONE3000 bleibt auf dem Computer gespeichert: Um sie zu löschen, [melden Sie sich von TONE3000 ab](#vous-connecter-a-tone3000), bevor Sie Namplivi deinstallieren.

Für einen Mac lesen Sie [Namplivi vom Mac deinstallieren](#desinstaller-namplivi-du-mac).

## Namplivi auf dem Mac verwenden {#utiliser-namplivi-sur-mac}

Namplivi funktioniert auf dem Mac genauso wie unter Windows. Dieses Kapitel fasst zusammen, was anders ist.

### Ihren Mac prüfen {#verifier-votre-mac}

Sie brauchen:

- **Einen Mac mit Apple-Chip.** Macs mit Intel-Prozessor werden nicht unterstützt.
- **macOS 11 oder eine neuere Version.**
- **Ein Audiointerface.** Es braucht keinen ASIO-Treiber.
- **VoiceOver.**

### Namplivi auf dem Mac installieren {#installer-namplivi-sur-mac}

1. Laden Sie `Namplivi.dmg` von der [Seite mit den Versionen von Namplivi](https://github.com/thyhellcat/namplivi/releases/latest) herunter und öffnen Sie die Datei.
2. Kopieren Sie Namplivi in den Ordner **Programme**.
3. Öffnen Sie Namplivi aus diesem Ordner, nicht aus dem Image. Dieser erste Start installiert auch das Plugin.
4. Wenn macOS nach dem Zugriff auf das Mikrofon fragt, stimmen Sie zu. Ohne diese Erlaubnis kommt der Ton Ihrer Gitarre nicht an, auch nicht über ein Audiointerface.

Folgen Sie jetzt [Die ersten Töne spielen](#jouer-votre-premier-son), mit zwei Unterschieden. In der Audiokonfiguration wählen Sie Ihr Audiointerface unter __Eingangsgerät__ statt unter __ASIO-Treiber__. Und das Tastenkürzel für die Not-Stummschaltung ist <!-- mute-chord-mac -->.

### Die Tasten des Mac verwenden {#utiliser-les-touches-du-mac}

Ersetzen Sie in diesem Handbuch:

- __Strg__ durch __Befehl__.
- __Alt__ durch __Wahltaste__.

Einige Tastenkürzel verwenden die Taste __Control__, weil macOS die Variante mit __Befehl__ schon belegt:

- Not-Stummschaltung: <!-- mute-chord-mac -->.
- Das NAM-Modell eines Blocks wählen: **Control-M**.
- Den Tab wechseln: **Control-Tab**.

Auch diese Tastenkürzel weichen ab:

- Audiokonfiguration: <!-- settings-chord-mac -->, wie die Einstellungen anderer Mac-Anwendungen. **F4** funktioniert auch.
- Wiederherstellen: **Umschalt-Befehl-Z**.
- Löschen: die Rücktaste, allein oder mit __Befehl__.
- Das Panorama zentrieren: auch **Umschalt-Befehl-Pfeil nach unten**.
- Einen Tab schließen: **Befehl-W**.
- Beenden: **Befehl-Q**.

Die vollständige Liste finden Sie in [Tastenkürzel auf dem Mac](#raccourcis-sur-mac).

### Die Menüs mit VoiceOver öffnen {#ouvrir-les-menus-avec-voiceover}

Die VoiceOver-Tasten, kurz VO, sind standardmäßig **Control-Wahltaste**.

- **Die Menüleiste.** Drücken Sie **VO-M**.
- **Das Kontextmenü.** Drücken Sie **VO-Umschalt-M** auf einem Element der Kette.

### Die Funktionstasten verwenden {#utiliser-les-touches-de-fonction}

Auf den meisten Mac-Tastaturen regeln die Tasten **F1** bis **F12** zunächst die Helligkeit oder die Lautstärke. Halten Sie die Taste **Fn**, auch Globustaste genannt, gedrückt, um sie in Namplivi zu benutzen: **Fn-F5** startet den Ton.

Damit Sie **Fn** nicht mehr halten müssen:

1. Öffnen Sie **Systemeinstellungen** und dann **Tastatur**.
2. Wählen Sie **Tastaturkurzbefehle …** und dann **Funktionstasten**.
3. Schalten Sie **Die Tasten F1, F2 usw. als Standard-Funktionstasten verwenden** ein.

### Audio auf dem Mac konfigurieren {#configurer-l-audio-sur-mac}

Wählen Sie __Einstellungen…__ im Menü **Namplivi**. Das Fenster ist dasselbe wie unter Windows, bis auf drei Unterschiede:

- __Eingangsgerät.__ Ersetzt den ASIO-Treiber. Wählen Sie Ihr Audiointerface.
- __Ausgangsgerät.__ Stellt sich von selbst auf Ihr Audiointerface ein, wenn Sie es am Eingang wählen. Sie können ein anderes wählen, aber das bringt mehr Verzögerung.
- __Treiber-Bedienfeld…__ Gibt es auf dem Mac nicht.

Die anderen Einstellungen sind in [Audio konfigurieren](#configurer-l-audio) beschrieben.

### Eine Rückkopplung mit dem Mikrofon des Mac vermeiden {#eviter-un-larsen-avec-le-micro-du-mac}

Wenn der Eingang das Mikrofon des Mac ist und der Ausgang seine Lautsprecher, fragt Namplivi nach, bevor es den Ton startet. Eine laute Rückkopplung ist wahrscheinlich. Schließen Sie besser einen Kopfhörer oder ein Audiointerface an.

### Die Stimme von VoiceOver in anderen Anwendungen behalten {#garder-la-voix-de-voiceover-dans-les-autres-applications}

Wenn eine andere Anwendung im Vordergrund ist, kann eine Systemstimme die Ansagen von Namplivi sprechen statt VoiceOver. Um VoiceOver zu behalten:

1. Öffnen Sie **VoiceOver-Dienstprogramm** und dann **Allgemein**.
2. Setzen Sie das Häkchen bei **Steuerung von VoiceOver mit AppleScript erlauben**.
3. Wenn macOS fragt, ob Namplivi VoiceOver steuern darf, stimmen Sie zu.

### Das Plugin auf dem Mac verwenden {#utiliser-le-plugin-sur-mac}

Namplivi installiert zwei Versionen des Plugins:

- **Audio Unit.** Für Logic, GarageBand und andere Software, die dieses Format verwendet.
- **VST3.** Für REAPER und andere Software, die dieses Format verwendet.

Das Plugin wird aktualisiert, wenn Sie die Anwendung öffnen. Wenn Ihre Musiksoftware es nicht findet, öffnen Sie Namplivi einmal und starten Sie dann Ihre Musiksoftware neu.

### Ihre Dateien auf dem Mac finden {#trouver-vos-fichiers-sur-mac}

Ihre Ordner liegen in `~/Documents/Namplivi`, mit denselben Namen wie unter Windows: `Chains`, `Models`, `Impulse responses` und `Presets`.

### Namplivi vom Mac deinstallieren {#desinstaller-namplivi-du-mac}

1. Legen Sie Namplivi aus dem Ordner **Programme** in den Papierkorb. Die Audio-Unit-Version des Plugins verschwindet mit.
2. Um auch die VST3-Version zu entfernen, löschen Sie `~/Library/Audio/Plug-Ins/VST3/Namplivi.vst3`.
3. Um auch die Einstellungen zu löschen, löschen Sie den Ordner `~/Library/Application Support/Namplivi`. Er enthält außerdem die Sicherungskopie Ihrer letzten Kette sowie die Modelle und Impulsantworten, die aus den geöffneten Ketten kopiert wurden.

Ihre Ketten und Ihre Modelle bleiben in `~/Documents/Namplivi`. Ihre Anmeldung bei TONE3000 bleibt auf dem Mac gespeichert: Um sie zu löschen, [melden Sie sich von TONE3000 ab](#vous-connecter-a-tone3000), bevor Sie Namplivi deinstallieren.

## Ein Problem lösen {#resoudre-un-probleme}

### Sie hören nichts {#vous-n-entendez-rien}

Prüfen Sie der Reihe nach:

1. **Der Ton läuft.** Drücken Sie **Strg+I**. Wenn der Status __stummgeschaltet oder beendet__ lautet, schließen Sie das Fenster mit __Esc__ und drücken Sie dann **F5**. Diese Taste schaltet den Ton auch nach einer [Not-Stummschaltung](#couper-le-son-en-urgence) wieder ein. Wenn der Status sagt, dass Namplivi auf die Rückkehr des Audiotreibers oder des Audiogeräts wartet, schließen Sie Ihr Interface wieder an, statt **F5** zu drücken: Der Ton kommt von selbst zurück. Wenn der Ton nicht startet, nennt das [__Protokoll__](#relire-les-annonces-dans-le-journal) oft den Grund.
2. **Der Ton kommt aus Ihren Geräten.** Prüfen Sie die Lautstärke des Kopfhörers, der Lautsprecher und des Interfaces.
3. **Der Ausgang ist der richtige.** Drücken Sie **F4** und wählen Sie dann __Testton__.
4. **Die Gitarre kommt an.** Prüfen Sie den Lautstärkeregler der Gitarre und das Kabel und [prüfen Sie dann den Eingangspegel](#regler-le-niveau-d-entree). Wenn nichts gemessen wird, ändern Sie __Eingangskanal__.
5. **Die Kette lässt den Ton durch.** Prüfen Sie __Gesamtlautstärke__ und die Lautstärke jedes Blocks. Auch ein Noise-Gate mit zu hoher Schwelle schneidet die Gitarre ab.

Prüfen Sie auf einem Mac, ob Namplivi Zugriff auf das Mikrofon hat. Wenn Sie ihn verweigert haben, sagt Namplivi es und bietet Ihnen __Einstellungen öffnen__ an.

### Das Plugin bleibt stumm {#le-plugin-reste-muet}

Wenn Namplivi während einer [Not-Stummschaltung](#couper-le-son-en-urgence) geschlossen wurde, kann das Plugin stumm bleiben. Wählen Sie __In Namplivi bearbeiten__ im Fenster des Plugins. Wenn der Ton nicht zurückkommt, drücken Sie **Strg+Umschalt+Leertaste**.

### Sie hören Ihre Gitarre doppelt {#vous-entendez-votre-guitare-deux-fois}

Vielleicht schickt Ihr Audiointerface auch den direkten Ton der Gitarre an den Kopfhörer. Suchen Sie am Gerät oder in seiner Software eine Einstellung zum direkten Mithören, oft Direct Monitor genannt, und schalten Sie sie aus.

### Der Ton knackt {#le-son-craque}

Der Computer schafft es nicht, alles rechtzeitig zu berechnen. Versuchen Sie der Reihe nach:

1. Erhöhen Sie [__Angeforderte Periode in Samples__](#reduire-la-latence-le-retard-entre-vos-doigts-et-le-son).
2. Stellen Sie [__Oversampling der NAM-Modelle__](#reduire-les-sons-parasites-d-une-forte-distorsion) auf __Nein__.
3. Schließen Sie die anderen Anwendungen.
4. Drücken Sie **Strg+I**, um den Block zu finden, der den Computer am stärksten auslastet. Schalten Sie ihn aus, um zu prüfen, ob der Ton besser wird, und löschen Sie ihn dann oder [nehmen Sie eine kleinere Modellgröße](#choisir-la-taille-d-un-modele).

### Namplivi meldet eine Audiostörung {#namplivi-annonce-un-defaut-audio}

Namplivi ist auf einen Fehler gestoßen und hat den Ausgang stummgeschaltet. Drücken Sie **F5**, um den Ton wieder einzuschalten. Wenn die Störung wiederkommt, schalten Sie Ihre Blöcke einen nach dem anderen aus, um den zu finden, der sie auslöst, und [melden Sie dann das Problem](#signaler-un-probleme).

### Der Ton ist verzerrt {#le-son-est-deforme}

- **Am Eingang.** [Prüfen Sie den Eingangspegel](#regler-le-niveau-d-entree) und senken Sie den Gain des Interfaces, wenn Sie dazu aufgefordert werden.
- **Am Ausgang.** [Korrigieren Sie die Übersteuerung am Ausgang](#corriger-une-saturation-en-sortie).
- **In einem Verstärker.** Senken Sie seinen __Eingangs-Gain__. Wenn der Klang vor allem hart und kratzig ist, [fügen Sie eine Box hinzu](#ajouter-un-baffle).

### Sie spüren beim Spielen eine Verzögerung {#vous-sentez-un-retard-en-jouant}

- [Verringern Sie die Latenz](#reduire-la-latence-le-retard-entre-vos-doigts-et-le-son).
- Hören Sie über die Ausgänge Ihres Interfaces statt über einen kabellosen Kopfhörer.
- Wenn Sie einen [Pitch-Shifter](#pitch-shifter) verwenden, entfernen Sie das Häkchen bei __Anschlag für die Wiedergabe ausrichten__.

### Es rauscht, wenn Sie nicht spielen {#il-y-a-du-bruit-quand-vous-ne-jouez-pas}

Fügen Sie am Anfang der Kette ein [Noise-Gate](#noise-gate) hinzu. Senken Sie auch den Gain des Verstärkers, denn er hebt das Rauschen an.

### Ihr Audiointerface steht nicht in der Liste {#votre-interface-audio-n-est-pas-dans-la-liste}

1. Prüfen Sie, ob es angeschlossen und eingeschaltet ist.
2. Installieren Sie unter Windows den ASIO-Treiber des Herstellers.
3. Wählen Sie in der Audiokonfiguration __Geräte aktualisieren__.

Wenn es in der Liste steht, aber nicht startet, schließen Sie die anderen Anwendungen, die es verwenden.

### Ein Modell lässt sich nicht laden {#un-modele-ne-se-charge-pas}

- **Es gibt eine andere Abtastrate an.** Namplivi spielt nur Modelle, die für 48.000 Hz gemacht sind. Suchen Sie eine andere Version desselben Sounds.
- **Die Datei ist nicht lesbar.** Die Details im Browser nennen den Grund. Laden Sie sie erneut herunter.

### Eine Kette lässt sich nicht öffnen {#une-chaine-ne-s-ouvre-pas}

Namplivi nennt den Grund und lässt Ihre Kette geöffnet.

- **Sie stammt aus einer neueren Version.** [Aktualisieren Sie Namplivi](#mettre-a-jour-namplivi).
- **Die Datei ist beschädigt.** Versuchen Sie es mit ihrer `.bak`-Kopie, wie in [Eine Kette speichern und weitergeben](#enregistrer-et-partager-une-chaine) erklärt.
- **Ein Modell nennt seine Abtastrate nicht.** Stimmen Sie zu, es mit 48.000 Hz zu spielen. Ohne Ihre Zustimmung öffnet sich die Kette nicht.

### Ihre Kette ist zu lang {#votre-chaine-est-trop-longue}

Namplivi kann höchstens 32 Elemente spielen. Blöcke, Abschnitte und Pfade zählen mit. Löschen Sie die Blöcke, die Sie nicht brauchen.

Eine Kette kann höchstens acht Impulsantworten enthalten, ausgeschaltete Blöcke mitgezählt.

### Das Plugin verbindet sich nicht mit Namplivi {#le-plugin-ne-se-relie-pas-a-namplivi}

Die Anwendung und das Plugin müssen dieselbe Version haben. Schließen Sie Ihre Musiksoftware, [aktualisieren Sie Namplivi](#mettre-a-jour-namplivi) und öffnen Sie Ihre Musiksoftware wieder. Wenn das nicht reicht, installieren Sie Namplivi neu, während die Musiksoftware geschlossen ist.

### TONE3000 antwortet nicht {#tone3000-ne-repond-pas}

Prüfen Sie Ihre Internetverbindung und die Uhrzeit Ihres Computers. Wenn die Sitzung beendet ist, [melden Sie sich wieder bei TONE3000 an](#vous-connecter-a-tone3000). Wenn TONE3000 zu viele Anfragen erhält, warten Sie eine Minute.

### Ein Tastenkürzel bewirkt nichts {#un-raccourci-ne-fait-rien}

- **Der Befehl wirkt an dieser Stelle nicht.** Hören Sie sich den Grund an, den Namplivi nennt, und wählen Sie dann das gewünschte Element aus.
- **Sie sind in einem Suchfeld.** In einem Dateibrowser und im TONE3000-Fenster schreiben die Tasten für die Gesamtlautstärke und den Ausgang dann ihr Zeichen in das Feld. Gehen Sie zur Liste und versuchen Sie es erneut.
- **Eine andere Anwendung verwendet das Tastenkürzel der Not-Stummschaltung.** Das [__Protokoll__](#relire-les-annonces-dans-le-journal) weist darauf hin. Wählen Sie dann __Not-Stummschaltung__ im Menü __Audio__ oder schließen Sie die andere Anwendung.

## Tasten, die von Ihrer Tastatur abhängen {#les-touches-qui-dependent-de-votre-clavier}

Vier Befehle verwenden Tasten, deren Zeichen sich je nach Tastatur ändert. Auf einer deutschen Tastatur liegen sie rechts von **P** und von **Ö**.

Auf einer deutschen PC-Tastatur:

- __Gesamtlautstärke senken__: Doppelkreuz (`#`)
- __Gesamtlautstärke anheben__: Pluszeichen (`+`)
- __Übersteuerung am Ausgang korrigieren__: Ü
- __Ausgangspegel prüfen__: Ä

Auf einer französischen PC-Tastatur:

- __Gesamtlautstärke senken__: Sternchen (`*`)
- __Gesamtlautstärke anheben__: Dollar (`$`)
- __Übersteuerung am Ausgang korrigieren__: Zirkumflex (`^`)
- __Ausgangspegel prüfen__: ù

Auf einer französischen oder belgischen Apple-Tastatur:

- __Gesamtlautstärke senken__: Gravis (`` ` ``)
- __Gesamtlautstärke anheben__: Dollar (`$`)
- __Übersteuerung am Ausgang korrigieren__: Zirkumflex (`^`)
- __Ausgangspegel prüfen__: ù

Auf einer amerikanischen Tastatur:

- __Gesamtlautstärke senken__: umgekehrter Schrägstrich (`\`)
- __Gesamtlautstärke anheben__: schließende eckige Klammer (`]`)
- __Übersteuerung am Ausgang korrigieren__: öffnende eckige Klammer (`[`)
- __Ausgangspegel prüfen__: gerader Apostroph (`'`)

Auf einer anderen Tastatur sind es die Tasten an derselben Stelle. Namplivi nennt sie so, wie sie auf Ihrer heißen: Drücken Sie **F1** auf __Gesamtlautstärke__.

## Tastenkürzel unter Windows {#raccourcis-sous-windows}

Diese Tabellen folgen der Reihenfolge der Menüs. Sie enthalten nur Befehle mit Tastenkürzel. Die Tasten für die Gesamtlautstärke und den Ausgang ändern sich je nach Tastatur: Lesen Sie [Tasten, die von Ihrer Tastatur abhängen](#les-touches-qui-dependent-de-votre-clavier).

<!-- shortcuts-windows -->

## Tastenkürzel auf dem Mac {#raccourcis-sur-mac}

Wenn ein Befehl mehrere Tastenkürzel hat, trennt sie ein Schrägstrich. Auch hier ändern sich [die Tasten für die Gesamtlautstärke und den Ausgang](#les-touches-qui-dependent-de-votre-clavier) je nach Tastatur.

<!-- shortcuts-mac -->

## Glossar {#lexique}

- **ASIO.** Eine Technik, die ein Audiointerface mit geringer Verzögerung mit Windows verbindet.
- **Box.** Der Lautsprecher eines Verstärkers. Siehe [Eine Box hinzufügen](#ajouter-un-baffle).
- **Block.** Ein Verstärker oder ein Effekt in Ihrer Kette. Siehe [Ihre Kette aufbauen](#construire-votre-chaine).
- **Cent.** Ein Hundertstel eines Halbtons. Siehe [Eine Saite stimmen](#accorder-une-corde).
- **Kette.** Die Folge Ihrer Blöcke, in der Reihenfolge, in der der Ton sie durchläuft.
- **Bypass.** Das Ausschalten eines Blocks: Der Ton läuft unverändert durch ihn hindurch. Siehe [Einen Block ausschalten](#desactiver-un-bloc).
- **Dezibel (dB).** Die Einheit für den Pegel eines Tons. Siehe [Die Einheiten verstehen](#lire-les-unites).
- **Gain.** Um wie viel ein Signal angehoben oder abgesenkt wird. Am Eingang eines Verstärkers bringt mehr Gain mehr Verzerrung.
- **Audiointerface.** Das Gerät, das die Gitarre mit dem Computer verbindet.
- **Latenz.** Die Verzögerung zwischen der Saite und dem Ton. Siehe [Die Latenz verringern](#reduire-la-latence-le-retard-entre-vos-doigts-et-le-son).
- **Musiksoftware.** Eine Software zum Aufnehmen und Mischen, wie REAPER.
- **NAM-Modell.** Eine Datei, die einen Verstärker oder ein Pedal nachbildet. Siehe [Einen Verstärker mit einem NAM-Block spielen](#jouer-un-ampli-avec-un-bloc-nam).
- **Lokaler Tab.** Der Tab der Kette, die Sie in Namplivi spielen, ohne Musiksoftware.
- **Plugin.** Die Version von Namplivi, die Sie zu einer Spur hinzufügen. Siehe [Das Plugin in einer Musiksoftware verwenden](#utiliser-le-plugin-dans-un-logiciel-de-musique).
- **Voreinstellung.** Spielfertige Einstellungen für einen Block.
- **Impulsantwort.** Der klangliche Fingerabdruck einer Box, eines Raums oder eines Geräts.
- **Verzerrung und Übersteuerung.** Ein zu lauter Ton verformt sich. In einem Verstärker ist das gewollt: Er verzerrt. Am Eingang oder am Ausgang des Computers sollten Sie es vermeiden: Der Ton übersteuert.
- **Paralleler Abschnitt.** Eine Gruppe von Pfaden, die gleichzeitig spielen. Siehe [Mehrere Klänge parallel spielen](#jouer-plusieurs-sons-en-parallele).
- **Oversampling.** Eine feinere Berechnung der Modelle. Siehe [Störgeräusche bei starker Verzerrung verringern](#reduire-les-sons-parasites-d-une-forte-distorsion).
- **Pfad.** Einer der Zweige eines parallelen Abschnitts.
