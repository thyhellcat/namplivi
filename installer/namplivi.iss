; Namplivi's installer, namplivi_setup.exe, for Inno Setup 6. scripts\build_installer.cmd compiles it
; and gives it Namplivi's version and the folder of what it installs, build\release, which
; scripts\build_release.cmd fills; nothing here writes them.
;
; The file is UTF-8 with its byte order mark, which the texts of the seven languages need.
;
; A silent installation, as an update runs it: namplivi_setup.exe /VERYSILENT /NORESTART
; /LOG="%LOCALAPPDATA%\Namplivi\setup.log". The log's folder must exist: Setup otherwise stops on a
; message box before it installs anything.

#ifndef AppVersion
  #error AppVersion is not defined: build the installer with scripts\build_installer.cmd
#endif
#ifndef Release
  #error Release is not defined: build the installer with scripts\build_installer.cmd
#endif
; The code below reads Windows's structures at the sizes and places of a 32-bit program, which the
; Setup of Inno Setup 6 is: another major version is refused until that code is read again.
#if Ver < EncodeVer(6, 7, 4) || Ver >= EncodeVer(7, 0, 0)
  #error This script is written for Inno Setup 6, from 6.7.4 on
#endif

; What finds the installation before this one: the folder a silent update installs to, and the entry
; Windows's settings uninstall. It never changes.
#define AppId "B3F0D7A2-5C61-4E8B-9A47-2D1C6F8E0B39"

[Setup]
AppId={#AppId}
AppName=Namplivi
AppVersion={#AppVersion}
AppVerName=Namplivi {#AppVersion}
VersionInfoVersion={#AppVersion}
OutputDir=..\build\installer
OutputBaseFilename=namplivi_setup
Compression=lzma2/max
SolidCompression=yes

; A 64-bit Windows on an x64 processor, Windows 10 at least, and the Program Files of 64-bit programs.
ArchitecturesAllowed=x64os
ArchitecturesInstallIn64BitMode=x64os
MinVersion=10.0
PrivilegesRequired=admin
DefaultDirName={autopf}\Namplivi

; The pages: the folder, the desktop shortcut, then one confirmation, the same over an installation
; as at a first one: Setup opens a later page with the focus on no control, and a screen reader then
; says its heading alone. An installation found by its identifier gives its folder and what was
; chosen for the shortcut, proposed on those pages and taken as they are by a silent update.
DisableWelcomePage=yes
DisableDirPage=no
UsePreviousAppDir=yes
UsePreviousTasks=yes
DisableProgramGroupPage=yes
DisableReadyPage=no
AlwaysShowDirOnReadyPage=yes
ShowLanguageDialog=no
LanguageDetectionMethod=uilanguage

UninstallDisplayName=Namplivi
UninstallDisplayIcon={app}\namplivi.exe

; The installation writes, and the uninstallation removes, the plugin's way to the application and
; files of the account that runs it, on purpose: the compiler's warning about a user's areas in an
; installation for all users does not apply.
UsedUserAreasWarning=no

; Windows's Restart Manager stays out: it would close Namplivi before the code below has asked, and
; the uninstaller never calls it. The code below asks, then has Namplivi close by its own Quit.
CloseApplications=no
RestartApplications=no

[Languages]
; English first: the language Setup falls back to when Windows speaks none of the seven.
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "it"; MessagesFile: "compiler:Languages\Italian.isl"
Name: "pt_BR"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "ja"; MessagesFile: "compiler:Languages\Japanese.isl"

[Messages]
; Inno Setup's French text for the last page names icons on the desktop, where there may be none.
fr.FinishedLabel=[name] est installé sur votre ordinateur. Vous le trouverez dans le menu Démarrer.

[CustomMessages]
; The installer's own texts, outside Namplivi's catalogues: one block per language, in the order of
; [Languages], each text as `language.Key=text`. A text is added at the end of each of the seven
; blocks, never to some of them alone.

; English
en.RunningAskInstall=Namplivi is open and has to be closed first. If your chain has unsaved changes, Namplivi will ask whether to save them.%n%nClose Namplivi and install?
en.RunningAskUninstall=Namplivi is open and has to be closed first. If your chain has unsaved changes, Namplivi will ask whether to save them.%n%nClose Namplivi and uninstall it?
en.RunningDialog=Namplivi was not closed: one of its dialogs is waiting for an answer. Answer it, then try again.
en.RunningKept=Namplivi was not closed: your chain still has unsaved changes. Save it, or quit Namplivi without saving, then try again.
en.RunningNotClosed=Namplivi could not be closed. Choose Exit in its File menu, then try again.
en.RuntimeTitle=Microsoft's Visual C++ component
en.RuntimeDownloading=Namplivi needs this component, which is missing or too old on this computer. It is being downloaded from Microsoft.
en.RuntimeInstalling=This component is being installed.
en.RuntimeNotDownloaded=Namplivi needs Microsoft's Visual C++ component, which could not be downloaded.%n%n%1%n%nNothing was installed. Check this computer's Internet connection, then start the installation again.
en.RuntimeRefused=The file downloaded for Microsoft's Visual C++ component is not signed by Microsoft. For your safety, it was not opened.%n%nNothing was installed. Start the installation again later.
en.RuntimeFailed=Microsoft's Visual C++ component could not be installed, error %2. %1%n%nNothing was installed.
en.EraseTheUsersFiles=Your files in Documents\Namplivi will be kept. Namplivi also has its settings, any backup of your last chain, and copies of the models and impulse responses that came inside the chains you opened. Keep all this if you plan to reinstall Namplivi.%n%nErase these settings and copies too?
en.NoAVX2=This processor does not support the AVX2 instructions Namplivi needs. Namplivi cannot run on this computer.
en.PluginHeld=The Namplivi plugin is in use by another program. Save your work and close your music software, then choose Retry.
en.PluginHeldRetry=Retry
en.PluginHeldCancel=Cancel

; French
fr.RunningAskInstall=Namplivi est ouvert, il faut d’abord le fermer. Si votre chaîne a des modifications non enregistrées, il vous demandera s’il faut les enregistrer.%n%nFermer Namplivi et installer ?
fr.RunningAskUninstall=Namplivi est ouvert, il faut d’abord le fermer. Si votre chaîne a des modifications non enregistrées, il vous demandera s’il faut les enregistrer.%n%nFermer Namplivi et le désinstaller ?
fr.RunningDialog=Namplivi n’a pas été fermé : une de ses boîtes de dialogue attend une réponse. Répondez-y, puis recommencez.
fr.RunningKept=Namplivi n’a pas été fermé : votre chaîne a encore des modifications non enregistrées. Enregistrez-la, ou quittez Namplivi sans enregistrer, puis recommencez.
fr.RunningNotClosed=Namplivi n’a pas pu être fermé. Choisissez Quitter dans son menu Fichier, puis recommencez.
fr.RuntimeTitle=Composant Visual C++ de Microsoft
fr.RuntimeDownloading=Namplivi a besoin de ce composant, absent ou trop ancien sur cet ordinateur. Il est en cours de téléchargement depuis le site de Microsoft.
fr.RuntimeInstalling=Ce composant est en cours d’installation.
fr.RuntimeNotDownloaded=Namplivi a besoin du composant Visual C++ de Microsoft, qui n’a pas pu être téléchargé.%n%n%1%n%nRien n’a été installé. Vérifiez la connexion Internet de cet ordinateur, puis relancez l’installation.
fr.RuntimeRefused=Le fichier téléchargé pour le composant Visual C++ de Microsoft n’est pas signé par Microsoft. Par sécurité, il n’a pas été ouvert.%n%nRien n’a été installé. Relancez l’installation plus tard.
fr.RuntimeFailed=Le composant Visual C++ de Microsoft n’a pas pu être installé, erreur %2. %1%n%nRien n’a été installé.
fr.EraseTheUsersFiles=Vos fichiers du dossier Documents\Namplivi seront conservés. Namplivi garde aussi ses réglages, une copie de secours de votre dernière chaîne s’il y en a une, et une copie des modèles et réponses impulsionnelles contenus dans les chaînes que vous avez ouvertes. Conservez le tout si vous comptez réinstaller Namplivi.%n%nEffacer aussi ces réglages et ces copies ?
fr.NoAVX2=Ce processeur ne gère pas les instructions AVX2, dont Namplivi a besoin. Namplivi ne peut pas fonctionner sur cet ordinateur.
fr.PluginHeld=Un autre logiciel utilise le plugin Namplivi. Enregistrez votre travail et fermez votre logiciel de musique, puis activez Réessayer.
fr.PluginHeldRetry=Réessayer
fr.PluginHeldCancel=Annuler

; German
de.RunningAskInstall=Namplivi ist geöffnet und muss zuerst geschlossen werden. Wenn Ihre Kette nicht gespeicherte Änderungen hat, fragt Namplivi, ob sie gespeichert werden sollen.%n%nNamplivi schließen und installieren?
de.RunningAskUninstall=Namplivi ist geöffnet und muss zuerst geschlossen werden. Wenn Ihre Kette nicht gespeicherte Änderungen hat, fragt Namplivi, ob sie gespeichert werden sollen.%n%nNamplivi schließen und deinstallieren?
de.RunningDialog=Namplivi wurde nicht geschlossen: Einer seiner Dialoge wartet auf eine Antwort. Beantworten Sie ihn und versuchen Sie es erneut.
de.RunningKept=Namplivi wurde nicht geschlossen: Ihre Kette hat noch nicht gespeicherte Änderungen. Speichern Sie die Kette oder beenden Sie Namplivi, ohne zu speichern, und versuchen Sie es dann erneut.
de.RunningNotClosed=Namplivi konnte nicht geschlossen werden. Wählen Sie im Menü „Datei“ von Namplivi „Beenden“ und versuchen Sie es dann erneut.
de.RuntimeTitle=Visual C++-Komponente von Microsoft
de.RuntimeDownloading=Namplivi braucht diese Komponente, die auf diesem Computer fehlt oder zu alt ist. Sie wird gerade von Microsoft heruntergeladen.
de.RuntimeInstalling=Diese Komponente wird gerade installiert.
de.RuntimeNotDownloaded=Namplivi braucht die Visual C++-Komponente von Microsoft, die nicht heruntergeladen werden konnte.%n%n%1%n%nEs wurde nichts installiert. Prüfen Sie die Internetverbindung dieses Computers und starten Sie die Installation dann erneut.
de.RuntimeRefused=Die für die Visual C++-Komponente von Microsoft heruntergeladene Datei ist nicht von Microsoft signiert. Zur Sicherheit wurde sie nicht geöffnet.%n%nEs wurde nichts installiert. Starten Sie die Installation später erneut.
de.RuntimeFailed=Die Visual C++-Komponente von Microsoft konnte nicht installiert werden, Fehler %2. %1%n%nEs wurde nichts installiert.
de.EraseTheUsersFiles=Ihre Dateien in Dokumente\Namplivi bleiben erhalten. Namplivi hat außerdem seine Einstellungen, gegebenenfalls eine Sicherung Ihrer letzten Kette und Kopien der Modelle und Impulsantworten aus den Ketten, die Sie geöffnet haben. Behalten Sie alles, wenn Sie Namplivi wieder installieren möchten.%n%nAuch diese Einstellungen und Kopien löschen?
de.NoAVX2=Dieser Prozessor unterstützt die AVX2-Befehle nicht, die Namplivi benötigt. Namplivi kann auf diesem Computer nicht ausgeführt werden.
de.PluginHeld=Das Namplivi-Plugin wird von einem anderen Programm verwendet. Speichern Sie Ihre Arbeit und schließen Sie Ihre Musiksoftware, und wählen Sie dann „Wiederholen“.
de.PluginHeldRetry=Wiederholen
de.PluginHeldCancel=Abbrechen

; Spanish
es.RunningAskInstall=Namplivi está abierto y antes hay que cerrarlo. Si su cadena tiene cambios sin guardar, Namplivi le preguntará si quiere guardarlos.%n%n¿Desea cerrar Namplivi e instalar?
es.RunningAskUninstall=Namplivi está abierto y antes hay que cerrarlo. Si su cadena tiene cambios sin guardar, Namplivi le preguntará si quiere guardarlos.%n%n¿Desea cerrar Namplivi y desinstalarlo?
es.RunningDialog=Namplivi no se cerró: uno de sus cuadros de diálogo espera una respuesta. Respóndalo y vuelva a intentarlo.
es.RunningKept=Namplivi no se cerró: su cadena todavía tiene cambios sin guardar. Guárdela, o salga de Namplivi sin guardar, y vuelva a intentarlo.
es.RunningNotClosed=No se pudo cerrar Namplivi. Elija Salir en su menú Archivo y vuelva a intentarlo.
es.RuntimeTitle=Componente Visual C++ de Microsoft
es.RuntimeDownloading=Namplivi necesita este componente, que falta o es demasiado antiguo en este equipo. Se está descargando de Microsoft.
es.RuntimeInstalling=Se está instalando este componente.
es.RuntimeNotDownloaded=Namplivi necesita el componente Visual C++ de Microsoft, que no se pudo descargar.%n%n%1%n%nNo se instaló nada. Compruebe la conexión a Internet de este equipo y vuelva a iniciar la instalación.
es.RuntimeRefused=El archivo descargado para el componente Visual C++ de Microsoft no está firmado por Microsoft. Por seguridad, no se abrió.%n%nNo se instaló nada. Vuelva a iniciar la instalación más tarde.
es.RuntimeFailed=No se pudo instalar el componente Visual C++ de Microsoft, error %2. %1%n%nNo se instaló nada.
es.EraseTheUsersFiles=Sus archivos de Documentos\Namplivi se conservarán. Namplivi guarda además sus ajustes, la copia de seguridad de su última cadena, si la hay, y copias de los modelos y respuestas al impulso incluidos en las cadenas que ha abierto. Consérvelo todo si piensa volver a instalar Namplivi.%n%n¿Desea borrar también estos ajustes y copias?
es.NoAVX2=Este procesador no admite las instrucciones AVX2 que Namplivi necesita. Namplivi no puede funcionar en este equipo.
es.PluginHeld=Otro programa está usando el plugin de Namplivi. Guarde su trabajo y cierre su programa de música; después, pulse Reintentar.
es.PluginHeldRetry=Reintentar
es.PluginHeldCancel=Cancelar

; Italian
it.RunningAskInstall=Namplivi è aperto e bisogna prima chiuderlo. Se la tua catena ha modifiche non salvate, Namplivi ti chiederà se salvarle.%n%nChiudere Namplivi e installare?
it.RunningAskUninstall=Namplivi è aperto e bisogna prima chiuderlo. Se la tua catena ha modifiche non salvate, Namplivi ti chiederà se salvarle.%n%nChiudere Namplivi e disinstallarlo?
it.RunningDialog=Namplivi non è stato chiuso: una delle sue finestre di dialogo attende una risposta. Rispondi, poi riprova.
it.RunningKept=Namplivi non è stato chiuso: la tua catena ha ancora modifiche non salvate. Salvala, oppure esci da Namplivi senza salvare, poi riprova.
it.RunningNotClosed=Non è stato possibile chiudere Namplivi. Scegli Esci nel suo menu File, poi riprova.
it.RuntimeTitle=Componente Visual C++ di Microsoft
it.RuntimeDownloading=Namplivi ha bisogno di questo componente, che su questo computer manca o è troppo vecchio. È in corso il download da Microsoft.
it.RuntimeInstalling=È in corso l’installazione di questo componente.
it.RuntimeNotDownloaded=Namplivi ha bisogno del componente Visual C++ di Microsoft, che non è stato possibile scaricare.%n%n%1%n%nNon è stato installato nulla. Controlla la connessione a Internet di questo computer, poi avvia di nuovo l’installazione.
it.RuntimeRefused=Il file scaricato per il componente Visual C++ di Microsoft non è firmato da Microsoft. Per sicurezza non è stato aperto.%n%nNon è stato installato nulla. Avvia di nuovo l’installazione più tardi.
it.RuntimeFailed=Non è stato possibile installare il componente Visual C++ di Microsoft, errore %2. %1%n%nNon è stato installato nulla.
it.EraseTheUsersFiles=I tuoi file in Documenti\Namplivi verranno conservati. Namplivi ha anche le sue impostazioni, l’eventuale copia di sicurezza della tua ultima catena e le copie dei modelli e delle risposte all’impulso contenuti nelle catene che hai aperto. Conserva tutto se pensi di reinstallare Namplivi.%n%nCancellare anche queste impostazioni e queste copie?
it.NoAVX2=Questo processore non supporta le istruzioni AVX2 di cui Namplivi ha bisogno. Namplivi non può funzionare su questo computer.
it.PluginHeld=Il plugin di Namplivi è usato da un altro programma. Salva il tuo lavoro e chiudi il tuo software musicale, poi premi Riprova.
it.PluginHeldRetry=Riprova
it.PluginHeldCancel=Annulla

; Portuguese of Brazil
pt_BR.RunningAskInstall=O Namplivi está aberto e precisa ser fechado primeiro. Se a sua cadeia tiver alterações não salvas, o Namplivi perguntará se deve salvá-las.%n%nFechar o Namplivi e instalar?
pt_BR.RunningAskUninstall=O Namplivi está aberto e precisa ser fechado primeiro. Se a sua cadeia tiver alterações não salvas, o Namplivi perguntará se deve salvá-las.%n%nFechar o Namplivi e desinstalá-lo?
pt_BR.RunningDialog=O Namplivi não foi fechado: uma de suas caixas de diálogo aguarda uma resposta. Responda a ela e tente novamente.
pt_BR.RunningKept=O Namplivi não foi fechado: sua cadeia ainda tem alterações não salvas. Salve-a, ou saia do Namplivi sem salvar, e tente novamente.
pt_BR.RunningNotClosed=Não foi possível fechar o Namplivi. Escolha Sair no menu Arquivo dele e tente novamente.
pt_BR.RuntimeTitle=Componente Visual C++ da Microsoft
pt_BR.RuntimeDownloading=O Namplivi precisa deste componente, que falta ou é antigo demais neste computador. Ele está sendo baixado da Microsoft.
pt_BR.RuntimeInstalling=Este componente está sendo instalado.
pt_BR.RuntimeNotDownloaded=O Namplivi precisa do componente Visual C++ da Microsoft, que não pôde ser baixado.%n%n%1%n%nNada foi instalado. Verifique a conexão deste computador com a Internet e inicie a instalação novamente.
pt_BR.RuntimeRefused=O arquivo baixado para o componente Visual C++ da Microsoft não está assinado pela Microsoft. Por segurança, ele não foi aberto.%n%nNada foi instalado. Inicie a instalação novamente mais tarde.
pt_BR.RuntimeFailed=Não foi possível instalar o componente Visual C++ da Microsoft, erro %2. %1%n%nNada foi instalado.
pt_BR.EraseTheUsersFiles=Seus arquivos em Documentos\Namplivi serão mantidos. O Namplivi também guarda seus ajustes, um backup da sua última cadeia, se houver, e cópias dos modelos e respostas ao impulso contidos nas cadeias que você abriu. Mantenha tudo se pretende reinstalar o Namplivi.%n%nApagar também esses ajustes e essas cópias?
pt_BR.NoAVX2=Este processador não oferece suporte às instruções AVX2 de que o Namplivi precisa. O Namplivi não pode ser executado neste computador.
pt_BR.PluginHeld=O plugin do Namplivi está sendo usado por outro programa. Salve seu trabalho e feche seu software de música; depois, pressione Repetir.
pt_BR.PluginHeldRetry=Repetir
pt_BR.PluginHeldCancel=Cancelar

; Japanese
ja.RunningAskInstall=Namplivi が開いているため、先に閉じる必要があります。チェーンに保存されていない変更がある場合は、保存するかどうかを Namplivi が確認します。%n%nNamplivi を閉じてインストールしますか？
ja.RunningAskUninstall=Namplivi が開いているため、先に閉じる必要があります。チェーンに保存されていない変更がある場合は、保存するかどうかを Namplivi が確認します。%n%nNamplivi を閉じてアンインストールしますか？
ja.RunningDialog=Namplivi は閉じられませんでした。Namplivi のダイアログが応答を待っています。応答してから、もう一度お試しください。
ja.RunningKept=Namplivi は閉じられませんでした。チェーンに保存されていない変更が残っています。チェーンを保存するか、保存せずに Namplivi を終了してから、もう一度お試しください。
ja.RunningNotClosed=Namplivi を閉じられませんでした。Namplivi の「ファイル」メニューで「終了」を選んでから、もう一度お試しください。
ja.RuntimeTitle=Microsoft の Visual C++ コンポーネント
ja.RuntimeDownloading=Namplivi にはこのコンポーネントが必要ですが、このコンピューターにはないか、古すぎます。Microsoft からダウンロードしています。
ja.RuntimeInstalling=このコンポーネントをインストールしています。
ja.RuntimeNotDownloaded=Namplivi に必要な Microsoft の Visual C++ コンポーネントをダウンロードできませんでした。%n%n%1%n%n何もインストールされていません。このコンピューターのインターネット接続を確認してから、インストールをやり直してください。
ja.RuntimeRefused=Microsoft の Visual C++ コンポーネントとしてダウンロードしたファイルに、Microsoft の署名がありません。安全のため、ファイルは開いていません。%n%n何もインストールされていません。後でインストールをやり直してください。
ja.RuntimeFailed=Microsoft の Visual C++ コンポーネントをインストールできませんでした。エラー %2。%1%n%n何もインストールされていません。
ja.EraseTheUsersFiles=「ドキュメント\Namplivi」のファイルは残ります。Namplivi はほかに、設定、前回のチェーンのバックアップ（ある場合）、開いたチェーンに含まれていたモデルとインパルスレスポンスのコピーを保存しています。Namplivi を再インストールする予定がある場合は、すべて残しておいてください。%n%nこれらの設定とコピーも削除しますか？
ja.NoAVX2=このプロセッサーは、Namplivi に必要な AVX2 命令に対応していません。Namplivi はこのコンピューターでは動作しません。
ja.PluginHeld=Namplivi プラグインは別のソフトが使用中です。作業を保存して音楽ソフトを終了してから、「再試行」を選んでください。
ja.PluginHeldRetry=再試行
ja.PluginHeldCancel=キャンセル

[Files]
Source: "{#Release}\namplivi.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Release}\NampliviEngine.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Release}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
; The licence texts and copyright notices of what Namplivi is built with.
Source: "{#Release}\THIRD-PARTY-LICENSES.txt"; DestDir: "{app}"; Flags: ignoreversion
; The plugin, in the VST3 folder every host scans, with the licence texts inside its bundle.
Source: "{#Release}\Namplivi.vst3\*"; DestDir: "{commoncf64}\VST3\Namplivi.vst3"; Flags: ignoreversion recursesubdirs createallsubdirs

[Registry]
; Where the plugin's edit button finds the application: the plugin reads this value of the account
; it runs in, the account that installs.
Root: HKCU; Subkey: "Software\Namplivi"; ValueType: string; ValueName: "ApplicationPath"; ValueData: "{app}\namplivi.exe"; Flags: uninsdeletevalue uninsdeletekeyifempty

[Tasks]
; The desktop shortcut, ticked unless the user unticks it, under Inno Setup's own texts. An update
; finds what the installation before it chose.
Name: "desktopicon"; Description: "{code:DesktopShortcutText}"; GroupDescription: "{cm:AdditionalIcons}"

[Icons]
; In the Start menu itself, with no folder of its own, and on the desktop when its task is chosen.
Name: "{autoprograms}\Namplivi"; Filename: "{app}\namplivi.exe"
Name: "{autodesktop}\Namplivi"; Filename: "{app}\namplivi.exe"; Tasks: desktopicon

[Run]
; The final box, ticked. Namplivi starts with the rights of whoever started Setup, never Setup's own
; (runasoriginaluser, which postinstall implies). A silent installation starts nothing.
Filename: "{app}\namplivi.exe"; Description: "{cm:LaunchProgram,Namplivi}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
; What Namplivi and its plugin write again by themselves, in the data folder of the account that
; uninstalls: the diagnostic logs, the installation log, the channel's discovery file, the
; measured loudness of each model; and the cache of models that the plugin of 0.2.0 and before left
; there. The settings and the agreed sample rates go only when
; the user answers yes to the question of [Code]; otherwise they stay, and the folder with them.
; Documents\Namplivi is never touched.
Type: files; Name: "{localappdata}\Namplivi\namplivi.log"
Type: files; Name: "{localappdata}\Namplivi\namplivi.previous.log"
Type: files; Name: "{localappdata}\Namplivi\setup.log"
Type: files; Name: "{localappdata}\Namplivi\channel.json"
Type: files; Name: "{localappdata}\Namplivi\channel.tmp"
Type: files; Name: "{localappdata}\Namplivi\loudness.txt"
Type: files; Name: "{localappdata}\Namplivi\loudness.txt.new"
Type: filesandordirs; Name: "{localappdata}\Namplivi\Plugin cache"
; namplivi_core::launch::LISTENING.
Type: filesandordirs; Name: "{localappdata}\Namplivi\listening"
Type: dirifempty; Name: "{localappdata}\Namplivi"

[Code]
// Each part below adds its own procedures, bound to Setup's events by an `event` attribute, so
// that no part edits another's.

const
  UninstallKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{#AppId}_is1';
  // What a Namplivi on the default channel holds, in its user's session, for as long as it runs
  // (namplivi_core::launch::INSTANCE_MUTEX).
  InstanceMutex = 'Local\Namplivi';
  // Given to namplivi.exe, it opens no window: it asks the Namplivi that runs to close as its Quit
  // does, waits for the end of its process, and ends with one of the codes below
  // (namplivi_core::launch::QUIT_*).
  QuitOption = '--quit';
  QuitDone = 0;
  QuitDialogOpen = 2;
  QuitKept = 3;
  // The Visual C++ runtime Namplivi wants at least: the redistributable of the Build Tools that
  // compile it, the version of its libraries.
  RuntimeWanted = '14.52.37029.0';
  // Microsoft's permanent link to the latest redistributable of the 14 line, for x64.
  RuntimeAddress = 'https://aka.ms/vc14/vc_redist.x64.exe';
  // Where the redistributable says it is installed, in the registry of 64-bit programs.
  RuntimeKey = 'SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64';
  RuntimeFile = 'vc_redist.x64.exe';
  // How long each step of the runtime's page shows at least, so that a screen reader says it.
  RuntimeStepShownMs = 4000;

// ---- The desktop shortcut ----

// Inno Setup's own text for the box of the desktop shortcut, without the mark of its Alt letter.
// The list of the page gives a screen reader the mark itself, which NVDA says as a word in the
// middle of the box's name; Space ticks the box, the one control of the page. Japanese writes the
// letter apart, between brackets, which go with it.
function DesktopShortcutText(Param: String): String;
var
  Letter: Integer;
begin
  Result := CustomMessage('CreateDesktopIcon');
  Letter := Pos('(&', Result);
  if (Letter > 0) and (Copy(Result, Letter + 3, 1) = ')') then
    Delete(Result, Letter, 4)
  else
    StringChangeEx(Result, '&', '', True);
end;

// ---- Namplivi's files ----

// The names of the files [Files] puts in the program's folder, the uninstaller's own aside. A file
// added to [Files] is added here, or it stays behind in a folder Namplivi leaves, and an
// uninstallation that could not remove it says all is removed.
function NamplivisFiles: TArrayOfString;
begin
  SetArrayLength(Result, 4);
  Result[0] := 'namplivi.exe';
  Result[1] := 'NampliviEngine.dll';
  Result[2] := 'LICENSE';
  Result[3] := 'THIRD-PARTY-LICENSES.txt';
end;

// Whether a file of NamplivisFiles is in Folder, a path that ends with its backslash.
function AFileOfNampliviIsIn(const Folder: String): Boolean;
var
  Names: TArrayOfString;
  I: Integer;
begin
  Result := False;
  Names := NamplivisFiles;
  for I := 0 to GetArrayLength(Names) - 1 do
    if FileExists(Folder + Names[I]) then
      Result := True;
end;

// ---- The user's folders ----

// The user's folders in Documents\Namplivi, by the names Namplivi gives them
// (namplivi_core::folders::UserFolders::in_documents), made so that files can be put there before
// Namplivi's first start. They are made here and not by [Dirs], whose folders the uninstaller
// removes when they are empty. Installed by another account, they are in that account's documents:
// Namplivi makes its own user's when it starts.
<event('CurStepChanged')>
procedure MakeTheUsersFolders(CurStep: TSetupStep);
var
  Names: TArrayOfString;
  Folder: String;
  I: Integer;
begin
  if CurStep <> ssPostInstall then
    Exit;
  SetArrayLength(Names, 4);
  Names[0] := 'Models';
  Names[1] := 'Impulse responses';
  Names[2] := 'Chains';
  Names[3] := 'Presets';
  try
    for I := 0 to GetArrayLength(Names) - 1 do
    begin
      Folder := ExpandConstant('{userdocs}\Namplivi\') + Names[I];
      if not DirExists(Folder) and not ForceDirectories(Folder) then
        Log('folders: ' + Folder + ' is not made.');
    end;
  except
    // An account with no documents folder.
    Log('folders: none is made: ' + GetExceptionMessage);
  end;
end;

// ---- The uninstallation ----

// Windows's settings ask before they uninstall. The uninstaller they start drops its own
// confirmation: /SILENT keeps its progress window, its error messages and the code's questions
// below, and the code below says its end. Setup writes the entry just before this step.
<event('CurStepChanged')>
procedure UninstallWithoutItsConfirmation(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
    RegWriteStringValue(HKLM, UninstallKey, 'UninstallString',
      '"' + ExpandConstant('{uninstallexe}') + '" /SILENT');
end;

// Whether the uninstaller was started with /VERYSILENT, which Setup tells apart from /SILENT to no
// script: its second phase is given the command line of the first.
function StartedVerySilent: Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 1 to ParamCount do
    if CompareText(ParamStr(I), '/VERYSILENT') = 0 then
      Result := True;
end;

// /SILENT, as Windows's settings run the uninstaller, also drops the uninstaller's own message that
// it is over: it comes here, with its text and in its language, once the uninstallation has run. A
// file of Namplivi's the uninstaller could not delete, one another program holds open, stays in the
// folder: the message is then the uninstaller's own for an uninstallation that left elements
// behind, followed by the folder that holds them. A very silent run and suppressed message boxes
// show none, and a refused or failed uninstallation never gets here.
<event('CurUninstallStepChanged')>
procedure SayTheUninstallationIsOver(CurUninstallStep: TUninstallStep);
var
  Folder, Text: String;
begin
  if (CurUninstallStep <> usDone) or not UninstallSilent or StartedVerySilent then
    Exit;
  Folder := ExpandConstant('{app}');
  if AFileOfNampliviIsIn(AddBackslash(Folder)) then
  begin
    Log('A file of Namplivi stays in ' + Folder + '.');
    Text := FmtMessage(SetupMessage(msgUninstalledMost), ['Namplivi']) + #13#10#13#10 + Folder;
  end
  else
    Text := FmtMessage(SetupMessage(msgUninstalledAll), ['Namplivi']);
  SuppressibleMsgBox(Text, mbInformation, MB_OK, IDOK);
end;

// ---- The user's files ----

// What Namplivi keeps of its user in the data folder, by the names Namplivi gives them: the
// settings, the sample rates the user agreed to for models whose rate is unknown, and the chain kept
// from a run that stopped or that an update ended. The chains, models and impulse responses the user
// saved live elsewhere and are never touched, but for the copies Namplivi made of those that came
// inside a chain (EraseTheUsersFiles).
function UsersFiles: TArrayOfString;
begin
  SetArrayLength(Result, 6);
  Result[0] := 'settings.txt';
  Result[1] := 'consents.txt';
  // namplivi_core::last_session and namplivi_core::updates::rescue: a chain of the user's.
  Result[2] := 'session.json';
  Result[3] := 'session.damaged.json';
  Result[4] := 'rescue.json';
  Result[5] := 'rescue.damaged.json';
end;

// Erases the user's files from the data folder of the account that uninstalls. [UninstallDelete]
// then removes the folder if nothing else is left in it.
procedure EraseTheUsersFiles;
var
  Folder: String;
  Names: TArrayOfString;
  I: Integer;
begin
  Folder := ExpandConstant('{localappdata}\Namplivi\');
  Names := UsersFiles;
  for I := 0 to GetArrayLength(Names) - 1 do
    DeleteFile(Folder + Names[I]);
  // namplivi_core::kept_files::FOLDER_NAME.
  DelTree(Folder + 'project-files', True, True, True);
  Log('The user''s files are erased.');
end;

// Whether the user's files go is asked as the uninstallation begins, its own confirmation passed,
// No the default: a hasty Enter loses nothing. Windows's settings run the uninstaller with /SILENT,
// which shows its boxes: the question is asked there too, or it would never be. /VERYSILENT asks
// nothing, and suppressed message boxes answer the default: both keep the files.
<event('CurUninstallStepChanged')>
procedure AskWhetherTheUsersFilesGo(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep <> usUninstall then
    Exit;
  if not StartedVerySilent and
    (SuppressibleMsgBox(CustomMessage('EraseTheUsersFiles'), mbConfirmation,
      MB_YESNO or MB_DEFBUTTON2, IDNO) = IDYES) then
    EraseTheUsersFiles
  else
    Log('The user''s files stay.');
end;

// ---- A folder changed ----

// The folder of the installation before this one, and the uninstaller its entry in Windows's
// settings names, read before Setup writes the new entry.
var
  FolderBefore, UninstallerBefore: String;

// The program between the two first quotes of a command line, or '' when it does not start with
// a quoted program.
function QuotedProgram(const Line: String): String;
var
  Rest: String;
  Closing: Integer;
begin
  Result := '';
  if Copy(Line, 1, 1) <> '"' then
    Exit;
  Rest := Copy(Line, 2, Length(Line) - 1);
  Closing := Pos('"', Rest);
  if Closing > 1 then
    Result := Copy(Rest, 1, Closing - 1);
end;

// Given another folder over an installation, Setup installs there and leaves the folder before as
// it was: a Namplivi that still starts, and its uninstaller. Once the new folder is installed, the
// files Setup put in the folder before go, and the folder too when nothing else is left in it.
<event('CurStepChanged')>
procedure LeaveNoNampliviBehind(CurStep: TSetupStep);
var
  Before, Line: String;
  Names: TArrayOfString;
  I: Integer;
begin
  if CurStep = ssInstall then
  begin
    if not RegQueryStringValue(HKLM, UninstallKey, 'Inno Setup: App Path', FolderBefore) then
      FolderBefore := '';
    if not RegQueryStringValue(HKLM, UninstallKey, 'UninstallString', Line) then
      Line := '';
    UninstallerBefore := QuotedProgram(Line);
    Exit;
  end;
  if (CurStep <> ssPostInstall) or (FolderBefore = '') or
    (CompareText(AddBackslash(FolderBefore), AddBackslash(ExpandConstant('{app}'))) = 0) then
    Exit;
  Log('The installation moved from ' + FolderBefore + ': Namplivi leaves that folder.');
  Before := AddBackslash(FolderBefore);
  Names := NamplivisFiles;
  for I := 0 to GetArrayLength(Names) - 1 do
    DeleteFile(Before + Names[I]);
  // The uninstaller Namplivi's entry names, never one found by its pattern: another program
  // installed in the same folder can have an uninstaller numbered next to Namplivi's.
  if (UninstallerBefore <> '') and
    (CompareText(ExtractFilePath(UninstallerBefore), Before) = 0) then
  begin
    DeleteFile(UninstallerBefore);
    DeleteFile(ChangeFileExt(UninstallerBefore, '.dat'));
    DeleteFile(ChangeFileExt(UninstallerBefore, '.msg'));
  end;
  RemoveDir(FolderBefore);
end;

// ---- The Visual C++ runtime ----

// namplivi.exe does not start without the Visual C++ runtime, and cannot say so itself. So Setup
// looks for the runtime before it copies any file. When it is missing, or older than
// RuntimeWanted, Setup downloads Microsoft's redistributable into its own temporary folder, which
// only administrators write to, checks there that Microsoft signed it, and runs it silently.
// Without it nothing is installed. The installer holds no file of Microsoft's.
//
// /RuntimeFrom=<file> names a file to copy in place of the download, for a machine without the
// Internet. The copy goes through the same check: only a file Microsoft signed is run.
//
// Setup is a 32-bit program: for Windows's functions below, a pointer is a Cardinal.

type
  TRuntimeGuid = record
    D1: Cardinal;
    D2: Word;
    D3: Word;
    D4: array [0..7] of Byte;
  end;
  // WINTRUST_FILE_INFO: a string of the script is a pointer to its characters.
  TRuntimeTrustedFile = record
    Size: Cardinal;
    Path: String;
    FileHandle: Cardinal;
    KnownSubject: Cardinal;
  end;
  // WINTRUST_DATA.
  TRuntimeTrustData = record
    Size: Cardinal;
    PolicyCallbackData: Cardinal;
    SIPClientData: Cardinal;
    UIChoice: Cardinal;
    RevocationChecks: Cardinal;
    UnionChoice: Cardinal;
    TrustedFile: Cardinal;
    StateAction: Cardinal;
    StateData: Cardinal;
    URLReference: Cardinal;
    ProvFlags: Cardinal;
    UIContext: Cardinal;
    SignatureSettings: Cardinal;
  end;
  // CERT_CHAIN_POLICY_PARA and CERT_CHAIN_POLICY_STATUS.
  TRuntimePolicyParameters = record
    Size: Cardinal;
    Flags: Cardinal;
    Extra: Cardinal;
  end;
  TRuntimePolicyStatus = record
    Size: Cardinal;
    Error: Cardinal;
    ChainIndex: Integer;
    ElementIndex: Integer;
    Extra: Cardinal;
  end;

function RuntimeVerifyTrust(Window: Integer; var Action: TRuntimeGuid;
  var Data: TRuntimeTrustData): Integer;
  external 'WinVerifyTrust@wintrust.dll stdcall';
function RuntimeProviderData(StateData: Cardinal): Cardinal;
  external 'WTHelperProvDataFromStateData@wintrust.dll stdcall';
function RuntimeSigner(ProviderData, Signer, CounterSigner, CounterIndex: Cardinal): Cardinal;
  external 'WTHelperGetProvSignerFromChain@wintrust.dll stdcall';
function RuntimeSignersCertificate(Signer, Index: Cardinal): Cardinal;
  external 'WTHelperGetProvCertFromChain@wintrust.dll stdcall';
function RuntimeCertificateName(Certificate, NameType, Flags: Cardinal; Attribute: AnsiString;
  Name: String; Size: Cardinal): Cardinal;
  external 'CertGetNameStringW@crypt32.dll stdcall';
function RuntimeChainPolicy(Policy, Chain: Cardinal; var Parameters: TRuntimePolicyParameters;
  var Status: TRuntimePolicyStatus): BOOL;
  external 'CertVerifyCertificateChainPolicy@crypt32.dll stdcall';
function RuntimeAllocate(Flags, Bytes: Cardinal): Cardinal;
  external 'LocalAlloc@kernel32.dll stdcall';
function RuntimeRelease(Memory: Cardinal): Cardinal;
  external 'LocalFree@kernel32.dll stdcall';
procedure RuntimeWriteTrustedFile(Destination: Cardinal; var Source: TRuntimeTrustedFile;
  Bytes: Cardinal);
  external 'RtlMoveMemory@kernel32.dll stdcall';
procedure RuntimeReadPointer(var Destination: Cardinal; Source, Bytes: Cardinal);
  external 'RtlMoveMemory@kernel32.dll stdcall';

type
  // STARTUPINFOW and PROCESS_INFORMATION.
  TRuntimeStartup = record
    Size, Reserved, Desktop, Title, X, Y, XSize, YSize, XCountChars, YCountChars,
      FillAttribute, Flags: Cardinal;
    ShowWindow, Reserved2Size: Word;
    Reserved2, StandardInput, StandardOutput, StandardError: Cardinal;
  end;
  TRuntimeProcess = record
    Process, Thread, ProcessId, ThreadId: Cardinal;
  end;

function RuntimeStartProcess(Application: Cardinal; CommandLine: String; ProcessAttributes,
  ThreadAttributes: Cardinal; InheritHandles: BOOL; CreationFlags, Environment,
  CurrentDirectory: Cardinal; var Startup: TRuntimeStartup;
  var Started: TRuntimeProcess): BOOL;
  external 'CreateProcessW@kernel32.dll stdcall';
function RuntimeWaitFor(Handle, Milliseconds: Cardinal): Cardinal;
  external 'WaitForSingleObject@kernel32.dll stdcall';
function RuntimeExitCode(Process: Cardinal; var Code: Cardinal): BOOL;
  external 'GetExitCodeProcess@kernel32.dll stdcall';
function RuntimeCloseHandle(Handle: Cardinal): BOOL;
  external 'CloseHandle@kernel32.dll stdcall';
function RuntimeTicks: Cardinal;
  external 'GetTickCount@kernel32.dll stdcall';

var
  RuntimePage: TDownloadWizardPage;
  RuntimeDownloadingText, RuntimeInstallingText: TNewEdit;

// Whether the signature Windows has just found valid is Microsoft Corporation's: the signer's
// organisation, and a chain that ends at a root of Microsoft's own, which no other publisher's
// certificate does whatever name it bears.
function RuntimeSignerIsMicrosoft(StateData: Cardinal): Boolean;
var
  Provider, Signer, Entry, Certificate, Chain, Count: Cardinal;
  Organisation: String;
  Parameters: TRuntimePolicyParameters;
  Status: TRuntimePolicyStatus;
begin
  Result := False;
  Provider := RuntimeProviderData(StateData);
  if Provider = 0 then
    Exit;
  Signer := RuntimeSigner(Provider, 0, 0, 0);
  if Signer = 0 then
    Exit;
  Entry := RuntimeSignersCertificate(Signer, 0);
  if Entry = 0 then
    Exit;
  // CRYPT_PROVIDER_CERT: its size, then the certificate.
  RuntimeReadPointer(Certificate, Entry + 4, 4);
  // CRYPT_PROVIDER_SGNR: the chain Windows built is its tenth field, at 40 in a 32-bit program.
  RuntimeReadPointer(Chain, Signer + 40, 4);
  if (Certificate = 0) or (Chain = 0) then
    Exit;
  // CERT_NAME_ATTR_TYPE, the organisation's attribute.
  Organisation := StringOfChar(' ', 256);
  Count := RuntimeCertificateName(Certificate, 3, 0, '2.5.4.10', Organisation, 256);
  if Count = 0 then
    Exit;
  Organisation := Copy(Organisation, 1, Count - 1);
  // CERT_CHAIN_POLICY_MICROSOFT_ROOT, the root of Microsoft's applications included: the one its
  // redistributables chain to.
  Parameters.Size := 12;
  Parameters.Flags := $20000;
  Parameters.Extra := 0;
  Status.Size := 20;
  Status.Error := 0;
  Status.ChainIndex := 0;
  Status.ElementIndex := 0;
  Status.Extra := 0;
  if not RuntimeChainPolicy(7, Chain, Parameters, Status) then
    Status.Error := 1;
  Log(Format('runtime: signed by "%s", the chain''s root answers %x', [Organisation, Status.Error]));
  Result := (Organisation = 'Microsoft Corporation') and (Status.Error = 0);
end;

// Whether Windows finds on the file a valid signature, its chain included, of Microsoft
// Corporation.
function RuntimeIsSignedByMicrosoft(const Path: String): Boolean;
var
  Action: TRuntimeGuid;
  TrustedFile: TRuntimeTrustedFile;
  Data: TRuntimeTrustData;
  Trust: Integer;
begin
  Result := False;
  // WINTRUST_ACTION_GENERIC_VERIFY_V2.
  Action.D1 := $00AAC56B;
  Action.D2 := $CD44;
  Action.D3 := $11D0;
  Action.D4[0] := $8C;
  Action.D4[1] := $C2;
  Action.D4[2] := $00;
  Action.D4[3] := $C0;
  Action.D4[4] := $4F;
  Action.D4[5] := $C2;
  Action.D4[6] := $95;
  Action.D4[7] := $EE;
  TrustedFile.Size := 16;
  TrustedFile.Path := Path;
  TrustedFile.FileHandle := 0;
  TrustedFile.KnownSubject := 0;
  Data.Size := 52;
  Data.PolicyCallbackData := 0;
  Data.SIPClientData := 0;
  // No window of Windows's own, the whole chain checked for revocation but its root, the file
  // named by its path, and the state kept to read the signer.
  Data.UIChoice := 2;
  Data.RevocationChecks := 1;
  Data.UnionChoice := 1;
  Data.StateAction := 1;
  Data.StateData := 0;
  Data.URLReference := 0;
  Data.ProvFlags := $80;
  Data.UIContext := 0;
  Data.SignatureSettings := 0;
  Data.TrustedFile := RuntimeAllocate($40, 16);
  if Data.TrustedFile = 0 then
    Exit;
  try
    RuntimeWriteTrustedFile(Data.TrustedFile, TrustedFile, 16);
    Trust := RuntimeVerifyTrust(-1, Action, Data);
    Log(Format('runtime: Windows answers %x for the signature of %s', [Trust, Path]));
    if Trust = 0 then
      Result := RuntimeSignerIsMicrosoft(Data.StateData);
  finally
    // The state and the memory are given back whatever Windows answered, and whatever failed.
    Data.StateAction := 2;
    RuntimeVerifyTrust(-1, Action, Data);
    RuntimeRelease(Data.TrustedFile);
  end;
end;

// Whether the runtime is there and recent enough: listed by its redistributable at RuntimeWanted or
// later, and the four libraries Namplivi loads in Windows's folder. A redistributable that waits
// for a restart to replace libraries in use lists its version at once.
function RuntimeIsThere: Boolean;
var
  Installed, Major, Minor, Build, Revision: Cardinal;
  Wanted: Int64;
  Redirected: Boolean;
begin
  Result := False;
  if not StrToVersion(RuntimeWanted, Wanted) then
    RaiseException('RuntimeWanted is not a version');
  if not (RegQueryDWordValue(HKLM64, RuntimeKey, 'Installed', Installed)
    and RegQueryDWordValue(HKLM64, RuntimeKey, 'Major', Major)
    and RegQueryDWordValue(HKLM64, RuntimeKey, 'Minor', Minor)
    and RegQueryDWordValue(HKLM64, RuntimeKey, 'Bld', Build)
    and RegQueryDWordValue(HKLM64, RuntimeKey, 'Rbld', Revision)) or (Installed <> 1) then
  begin
    Log('runtime: none is listed');
    Exit;
  end;
  Log(Format('runtime: %d.%d.%d.%d is listed, %s is wanted', [Major, Minor, Build, Revision,
    RuntimeWanted]));
  if ComparePackedVersion(PackVersionComponents(Major, Minor, Build, Revision), Wanted) < 0 then
    Exit;
  // The folder of 64-bit libraries, which a 32-bit program is otherwise sent away from.
  Redirected := EnableFsRedirection(False);
  try
    Result := FileExists(ExpandConstant('{sys}\MSVCP140.dll'))
      and FileExists(ExpandConstant('{sys}\MSVCP140_ATOMIC_WAIT.dll'))
      and FileExists(ExpandConstant('{sys}\VCRUNTIME140.dll'))
      and FileExists(ExpandConstant('{sys}\VCRUNTIME140_1.dll'));
  finally
    EnableFsRedirection(Redirected);
  end;
  if not Result then
    Log('runtime: listed, but a library of it is missing');
end;

<event('InitializeWizard')>
procedure RuntimeMakeItsPage;
var
  Heading: TNewStaticText;
  Top: Integer;
begin
  RuntimePage := CreateDownloadPage(CustomMessage('RuntimeTitle'),
    CustomMessage('RuntimeDownloading'), nil);
  RuntimePage.ShowBaseNameInsteadOfUrl := True;
  // A screen reader says of Setup's page only the control that has the focus: its heading and its
  // labels, never. A read-only field of one line is read whole with its label, as its name, by JAWS
  // and NVDA; a field of several lines only by its first line, or not at all, and a text changed in
  // a field that keeps the focus, or on its button, is not said under JAWS. So the page's title
  // names a field that holds its text, and each step has a field of its own, which takes the focus
  // as the step begins.
  //
  // Windows names a field after the label just above it among their parent's windows, and each
  // control put on the page comes above those put before it: the title goes on after the field it
  // names. Put before it, the field has no name.
  Top := RuntimePage.AbortButton.Top + RuntimePage.AbortButton.Height + ScaleY(16);
  RuntimeDownloadingText := TNewEdit.Create(RuntimePage);
  RuntimeDownloadingText.Parent := RuntimePage.Surface;
  Heading := TNewStaticText.Create(RuntimePage);
  Heading.Parent := RuntimePage.Surface;
  Heading.Top := Top;
  Heading.Caption := CustomMessage('RuntimeTitle');
  RuntimeInstallingText := TNewEdit.Create(RuntimePage);
  RuntimeInstallingText.Parent := RuntimePage.Surface;
  RuntimeDownloadingText.Text := CustomMessage('RuntimeDownloading');
  RuntimeInstallingText.Text := CustomMessage('RuntimeInstalling');
  RuntimeDownloadingText.Top := Top + Heading.Height + ScaleY(4);
  RuntimeInstallingText.Top := RuntimeDownloadingText.Top;
  RuntimeDownloadingText.Width := RuntimePage.SurfaceWidth;
  RuntimeInstallingText.Width := RuntimePage.SurfaceWidth;
  RuntimeDownloadingText.ReadOnly := True;
  RuntimeInstallingText.ReadOnly := True;
end;

var
  RuntimeStepBegan: Cardinal;

// Keeps the step that has the focus on the page until it has shown for RuntimeStepShownMs, Setup's
// messages let through meanwhile. A screen reader asks about the control that has just taken the
// focus over a second later, or more: a step gone by then is said as "unknown", or not at all. A
// file given by /RuntimeFrom comes at once, and a fast computer installs the runtime in a second;
// a download or an installation that lasts adds nothing here.
procedure RuntimeLetTheStepBeRead;
begin
  while RuntimeTicks - RuntimeStepBegan < RuntimeStepShownMs do
  begin
    Sleep(50);
    RuntimePage.SetProgress(0, 0);
  end;
end;

// The page as it opens, the download's text in its field, which has the focus: the button that
// stops the download comes after it, by Tab.
procedure RuntimeShowItsPage;
begin
  RuntimeInstallingText.Visible := False;
  RuntimeDownloadingText.Visible := True;
  RuntimePage.AbortButton.Visible := True;
  RuntimePage.Show;
  WizardForm.ActiveControl := RuntimeDownloadingText;
  RuntimeStepBegan := RuntimeTicks;
  Log('runtime: the page shows');
end;

// The page while the redistributable runs, once the download's step has been read: the
// installation's text, in the field that now has the focus. Nothing is downloaded any more, so the
// button that would stop it goes.
procedure RuntimeSayItInstalls;
begin
  RuntimeLetTheStepBeRead;
  RuntimeInstallingText.Visible := True;
  WizardForm.ActiveControl := RuntimeInstallingText;
  RuntimeDownloadingText.Visible := False;
  RuntimePage.AbortButton.Visible := False;
  RuntimePage.SetText(CustomMessage('RuntimeInstalling'), '');
  RuntimeStepBegan := RuntimeTicks;
  Log('runtime: the page says it installs');
end;

// Runs the redistributable silently and waits for it: whether it started, and its exit code. Setup's
// Exec disables Setup's window while it waits, and a screen reader then says nothing of the page:
// here the window stays as it is, and the page keeps answering a screen reader while it shows.
function RuntimeRun(const Redistributable: String; var Code: Integer): Boolean;
var
  Startup: TRuntimeStartup;
  Started: TRuntimeProcess;
  Ended: Cardinal;
begin
  // STARTUPINFOW's size for a 32-bit program.
  Startup.Size := 68;
  // STARTF_USESHOWWINDOW: the redistributable shows no window of its own.
  Startup.Flags := 1;
  Startup.ShowWindow := SW_HIDE;
  Result := RuntimeStartProcess(0, '"' + Redistributable + '" /install /quiet /norestart', 0, 0,
    False, 0, 0, 0, Startup, Started);
  if not Result then
  begin
    Code := DLLGetLastError;
    Exit;
  end;
  // WAIT_TIMEOUT. The page's progress, a marquee, lets Setup's messages through when it shows.
  while RuntimeWaitFor(Started.Process, 50) = 258 do
    RuntimePage.SetProgress(0, 0);
  RuntimeExitCode(Started.Process, Ended);
  Code := Ended;
  RuntimeCloseHandle(Started.Thread);
  RuntimeCloseHandle(Started.Process);
end;

// Puts the redistributable in Setup's temporary folder: the given file's copy, or the download,
// with its page unless Setup is silent. Gives why it did not come, or nothing.
function RuntimeFetch(const Redistributable: String): String;
var
  Given: String;
  Step: Integer;
begin
  Result := '';
  Given := ExpandConstant('{param:RuntimeFrom}');
  try
    if Given <> '' then
    begin
      Log('runtime: copied from ' + Given);
      if not CopyFile(Given, Redistributable, False) then
        RaiseException('/RuntimeFrom: ' + Given);
    end
    else if WizardSilent then
      DownloadTemporaryFile(RuntimeAddress, RuntimeFile, '', nil)
    else
    begin
      RuntimePage.Clear;
      RuntimePage.Add(RuntimeAddress, RuntimeFile, '');
      RuntimePage.Download;
    end;
  except
    Result := GetExceptionMessage;
    Log('runtime: not fetched: ' + Result);
    // Setup's download says its own steps in English before Windows's code and Windows's text
    // for it, in Windows's language: `...: (12007) <text>`. Only these are shown.
    Step := Pos(': (', Result);
    while Step > 0 do
    begin
      Result := Copy(Result, Step + 2, Length(Result));
      Step := Pos(': (', Result);
    end;
    Result := AddPeriod(Result);
  end;
end;

// Brings the runtime when it is missing, and gives why it did not come, or nothing. A restart the
// redistributable asks for is a success, and Setup asks for none: the runtime is listed, and
// Windows replaces at its next start the libraries a program was using.
function RuntimeBring: String;
var
  Redistributable, Cause: String;
  Code: Integer;
begin
  Result := '';
  if RuntimeIsThere then
  begin
    Log('runtime: there, nothing is downloaded');
    Exit;
  end;
  Redistributable := ExpandConstant('{tmp}\' + RuntimeFile);
  if not WizardSilent then
    RuntimeShowItsPage;
  try
    Cause := RuntimeFetch(Redistributable);
    if Cause <> '' then
      Result := FmtMessage(CustomMessage('RuntimeNotDownloaded'), [Cause])
    else if not RuntimeIsSignedByMicrosoft(Redistributable) then
    begin
      if DeleteFile(Redistributable) then
        Log('runtime: refused and deleted, never run: ' + Redistributable)
      else
        Log('runtime: refused, never run, and not deleted: ' + Redistributable);
      Result := CustomMessage('RuntimeRefused');
    end
    else
    begin
      if not WizardSilent then
        RuntimeSayItInstalls;
      Log('runtime: running ' + Redistributable);
      if not RuntimeRun(Redistributable, Code) then
        Log('runtime: the redistributable did not start')
      else
        Log(Format('runtime: the redistributable ended with code %d', [Code]));
      // 3010: installed, a restart asked for.
      if (Code <> 0) and (Code <> 3010) then
        Result := FmtMessage(CustomMessage('RuntimeFailed'), [SysErrorMessage(Code), IntToStr(Code)])
      else if not WizardSilent then
        RuntimeLetTheStepBeRead;
      DeleteFile(Redistributable);
    end;
  finally
    if not WizardSilent then
      RuntimePage.Hide;
  end;
  // A screen reader says of Setup's page of the failure only the button that has the focus: the
  // text is said in a message box, which is read whole.
  if (Result <> '') and not WizardSilent then
    MsgBox(Result, mbError, MB_OK);
end;

// Before any file is copied. A text returned stops Setup before it installs anything, and Setup
// shows it: on its page, or in its own message box when it is silent.
<event('PrepareToInstall')>
function RuntimeBringIt(var NeedsRestart: Boolean): String;
begin
  Result := RuntimeBring;
end;

// ---- A plugin another program holds ----

// Windows replaces no file a program has loaded: music software left open keeps the plugin, and an
// installation that found so while copying would leave the new application beside the old plugin.
// So the plugin is looked at before anything is closed, downloaded or copied, and its user is
// asked to close the program that holds it. Setup never closes that program.

function HeldOpenFile(Path: String; Access, Share, Security, Disposition, Flags,
  Template: Cardinal): Cardinal;
  external 'CreateFileW@kernel32.dll stdcall';
function HeldCloseFile(Handle: Cardinal): BOOL;
  external 'CloseHandle@kernel32.dll stdcall';

// Whether a program has the file loaded, or open without letting it be written or deleted.
function FileIsHeld(const Path: String): Boolean;
var
  Handle: Cardinal;
  Error: Integer;
begin
  // GENERIC_WRITE and DELETE, every share allowed, OPEN_EXISTING.
  Handle := HeldOpenFile(Path, $40010000, 7, 0, 3, 0, 0);
  if Handle <> $FFFFFFFF then
  begin
    HeldCloseFile(Handle);
    Result := False;
    Exit;
  end;
  // ERROR_SHARING_VIOLATION and ERROR_USER_MAPPED_FILE. Any other failure is left to the copy,
  // which names its cause.
  Error := DLLGetLastError;
  Result := (Error = 32) or (Error = 1224);
  if Result then
    Log('Held by another program: ' + Path);
end;

// Whether a file of Folder, or of a folder in it, is held.
function AFileIsHeldIn(const Folder: String): Boolean;
var
  Found: TFindRec;
begin
  Result := False;
  if not FindFirst(Folder + '\*', Found) then
    Exit;
  try
    repeat
      if Found.Attributes and FILE_ATTRIBUTE_DIRECTORY = 0 then
        Result := FileIsHeld(Folder + '\' + Found.Name)
      else if (Found.Name <> '.') and (Found.Name <> '..') then
        Result := AFileIsHeldIn(Folder + '\' + Found.Name);
    until Result or not FindNext(Found);
  finally
    FindClose(Found);
  end;
end;

function HeldHook(Kind: Integer; Callback, Module, Thread: Cardinal): Cardinal;
  external 'SetWindowsHookExW@user32.dll stdcall';
function HeldUnhook(Hook: Cardinal): BOOL;
  external 'UnhookWindowsHookEx@user32.dll stdcall';
function HeldThisThread: Cardinal;
  external 'GetCurrentThreadId@kernel32.dll stdcall';
function HeldNameButton(Box: HWND; Button: Integer; Name: String): BOOL;
  external 'SetDlgItemTextW@user32.dll stdcall';

// Names the two buttons of the question just before it shows.
function NameTheButtons(Code: Integer; Window, Activation: Cardinal): Integer;
begin
  Result := 0;
  // HCBT_ACTIVATE. A window without such buttons is left as it is.
  if Code = 5 then
  begin
    HeldNameButton(Window, IDRETRY, CustomMessage('PluginHeldRetry'));
    HeldNameButton(Window, IDCANCEL, CustomMessage('PluginHeldCancel'));
  end;
end;

// Whether the installed plugin, if any, can be replaced, its user asked for as long as a program
// holds it; False once they cancel. With message boxes suppressed the answer is Cancel.
//
// The question names its button, which Windows names otherwise in some languages: the buttons get
// the installer's words. A task dialog would take them as they are, but JAWS says its button alone
// and not its text.
function ThePluginIsFree: Boolean;
var
  Hook: Cardinal;
  Answer: Integer;
begin
  Result := True;
  while AFileIsHeldIn(ExpandConstant('{commoncf64}\VST3\Namplivi.vst3')) do
  begin
    // WH_CBT, for this thread alone.
    Hook := HeldHook(5, CreateCallback(@NameTheButtons), 0, HeldThisThread);
    try
      Answer := SuppressibleMsgBox(CustomMessage('PluginHeld'), mbError, MB_RETRYCANCEL, IDCANCEL);
    finally
      HeldUnhook(Hook);
    end;
    if Answer <> IDRETRY then
    begin
      Log('Cancelled: the plugin is held by another program. Nothing was installed.');
      Result := False;
      Exit;
    end;
  end;
end;

// Install, on the page of the confirmation, before a running Namplivi is asked to close: Cancel
// stays on the page.
<event('NextButtonClick')>
function AskForThePluginBeforeInstalling(CurPageID: Integer): Boolean;
begin
  Result := (CurPageID <> wpReady) or WizardSilent or ThePluginIsFree;
end;

// ---- A running Namplivi ----

// Whether no Namplivi runs any more. One that runs is closed only once `Question` is answered yes,
// and by itself: `Executable`, a namplivi.exe, asks it to close as its own Quit does, which asks
// first about unsaved changes, and no process is ended from here. When Namplivi stays, a message
// says why. With message boxes suppressed the answer is yes and the reason goes to the log alone.
function NampliviNoLongerRuns(const Executable, Question: String): Boolean;
var
  Code: Integer;
  Reason: String;
begin
  Result := False;
  if SuppressibleMsgBox(Question, mbConfirmation, MB_YESNO, IDYES) <> IDYES then
  begin
    Log('A Namplivi runs, and its user keeps it.');
    Exit;
  end;
  if not Exec(Executable, QuitOption, '', SW_HIDE, ewWaitUntilTerminated, Code) then
    Code := -1;
  Log(Format('Namplivi was asked to quit: code %d.', [Code]));
  if Code = QuitDone then
  begin
    Result := True;
    Exit;
  end;
  if Code = QuitDialogOpen then
    Reason := CustomMessage('RunningDialog')
  else if Code = QuitKept then
    Reason := CustomMessage('RunningKept')
  else
    Reason := CustomMessage('RunningNotClosed');
  SuppressibleMsgBox(Reason, mbError, MB_OK, IDOK);
end;

// Install, on the page of the confirmation: a Namplivi that runs is closed first, or the page
// stays. The runtime comes before that: when it cannot come nothing will be installed, so Namplivi
// is left running and the page stays, and the Namplivi that asks needs it to start. The Namplivi
// that asks is the one this installer carries, whatever is installed. A silent installation is
// Namplivi's own update, which Namplivi has left already: nothing is asked.
<event('NextButtonClick')>
function CloseNampliviBeforeInstalling(CurPageID: Integer): Boolean;
begin
  Result := True;
  if (CurPageID <> wpReady) or WizardSilent then
    Exit;
  if CheckForMutexes(InstanceMutex) then
  begin
    if RuntimeBring <> '' then
    begin
      Log('A Namplivi runs and the runtime did not come: Namplivi is not asked to quit.');
      Result := False;
      Exit;
    end;
    ExtractTemporaryFile('namplivi.exe');
    Result := NampliviNoLongerRuns(ExpandConstant('{tmp}\namplivi.exe'),
      CustomMessage('RunningAskInstall'));
  end;
end;

// Before the uninstaller removes anything: a Namplivi that runs is closed first, or nothing is
// uninstalled.
<event('InitializeUninstall')>
function CloseNampliviBeforeUninstalling: Boolean;
begin
  Result := True;
  if CheckForMutexes(InstanceMutex) then
    Result := NampliviNoLongerRuns(ExpandConstant('{app}\namplivi.exe'),
      CustomMessage('RunningAskUninstall'));
end;

// ---- The foreground of a silent installation ----

// A silent installation is started by a program that runs with no window, after Namplivi has
// ended: no process of the chain may take the foreground, which stays on the desktop. A message
// box Setup opens then comes behind it, and a screen reader says nothing of it. Each box is brought
// to the front once as it comes, Setup's thread joined for that moment to the input of the window
// that has the foreground, which lets Windows give it the foreground; a user who leaves the box is
// not pulled back.

function BoxForegroundWindow: HWND;
  external 'GetForegroundWindow@user32.dll stdcall';
function BoxSetForeground(Window: HWND): BOOL;
  external 'SetForegroundWindow@user32.dll stdcall';
function BoxBringToTop(Window: HWND): BOOL;
  external 'BringWindowToTop@user32.dll stdcall';
function BoxThreadOf(Window: HWND; ProcessId: Cardinal): Cardinal;
  external 'GetWindowThreadProcessId@user32.dll stdcall';
function BoxJoinInput(Thread, ToThread: Cardinal; Join: BOOL): BOOL;
  external 'AttachThreadInput@user32.dll stdcall';
function BoxThisThread: Cardinal;
  external 'GetCurrentThreadId@kernel32.dll stdcall';
function BoxEachWindow(Thread, Callback: Cardinal; Parameter: Integer): BOOL;
  external 'EnumThreadWindows@user32.dll stdcall';
// Its 0 or 1 read as a Boolean, which a condition joins where a BOOL is refused.
function BoxIsVisible(Window: HWND): Boolean;
  external 'IsWindowVisible@user32.dll stdcall';
function BoxClassName(Window: HWND; Name: String; Count: Integer): Integer;
  external 'GetClassNameW@user32.dll stdcall';
function BoxTimer(Window: HWND; Id, Milliseconds, Callback: Cardinal): Cardinal;
  external 'SetTimer@user32.dll stdcall';
function BoxFocus: HWND;
  external 'GetFocus@user32.dll stdcall';
procedure BoxTell(Event: Cardinal; Window: HWND; ObjectId, Child: Integer);
  external 'NotifyWinEvent@user32.dll stdcall';

const
  // The class of Windows's own dialogs, a message box among them.
  BoxClass = '#32770';
  // How often Setup's thread looks for a box behind, in milliseconds: its loop, and a message
  // box's own, run the timer.
  LookForABoxEvery = 250;

var
  // The last box brought to the front, never brought again.
  BroughtBox: HWND;
  // The last box whose focus was told again to the screen reader.
  ToldBox: HWND;
  // The callback that looks at each window of Setup's thread, made once.
  BoxLooker: Cardinal;

function BoxClassOf(Window: HWND): String;
var
  Name: String;
  Count: Integer;
begin
  Name := StringOfChar(' ', 64);
  Count := BoxClassName(Window, Name, 64);
  Result := Copy(Name, 1, Count);
end;

procedure BringToTheFront(Window: HWND);
var
  Ours, Theirs: Cardinal;
  Joined: Boolean;
begin
  Ours := BoxThisThread;
  Theirs := BoxThreadOf(BoxForegroundWindow, 0);
  Joined := (Theirs <> 0) and (Theirs <> Ours);
  if Joined then
    BoxJoinInput(Ours, Theirs, True);
  BoxBringToTop(Window);
  BoxSetForeground(Window);
  if Joined then
    BoxJoinInput(Ours, Theirs, False);
  if BoxForegroundWindow = Window then
    Log('A message box came behind: brought to the front.')
  else
    Log('A message box came behind: Windows kept it there.');
end;

// Called for each window of Setup's thread: a box that has not had the front gets it. One look
// later, the box in front tells its focus again. NVDA drops a focus that comes while Windows still
// names another window as the foreground, and then says nothing of the box until a key; it ignores
// a focus it has already said.
function BringABoxToTheFront(Window: HWND; Parameter: Integer): BOOL;
begin
  Result := not (BoxIsVisible(Window) and (BoxClassOf(Window) = BoxClass));
  if Result then
    Exit;
  if Window <> BroughtBox then
  begin
    BroughtBox := Window;
    if BoxForegroundWindow <> Window then
      BringToTheFront(Window);
  end
  else if Window <> ToldBox then
  begin
    ToldBox := Window;
    // EVENT_OBJECT_FOCUS, of the control's OBJID_CLIENT.
    if BoxForegroundWindow = Window then
      BoxTell($8005, BoxFocus, -4, 0);
  end;
end;

procedure LookForABox(Window: HWND; Message, Id, Time: Cardinal);
begin
  BoxEachWindow(BoxThisThread, BoxLooker, 0);
end;

<event('InitializeSetup')>
function BringBoxesToTheFrontWhenSilent: Boolean;
begin
  Result := True;
  if WizardSilent then
  begin
    BoxLooker := CreateCallback(@BringABoxToTheFront);
    BoxTimer(0, 0, LookForABoxEvery, CreateCallback(@LookForABox));
  end;
end;

// ---- The processor ----

// Every C++ part of Namplivi, the plugin's included, is compiled for AVX2: a processor without it is
// refused before any page, and nothing is installed. Setup's script is interpreted, so this check
// runs on any processor. /PretendNoAVX2 stands in for such a processor, for the tests.

const
  // PF_AVX2_INSTRUCTIONS_AVAILABLE.
  AVX2Feature = 40;

// Its 0 or 1 read as a Boolean, which `and` joins where a BOOL is refused.
function ProcessorHas(Feature: Cardinal): Boolean;
  external 'IsProcessorFeaturePresent@kernel32.dll stdcall';

function PretendsNoAVX2: Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 1 to ParamCount do
    if CompareText(ParamStr(I), '/PretendNoAVX2') = 0 then
      Result := True;
end;

<event('InitializeSetup')>
function RefuseAProcessorWithoutAVX2: Boolean;
begin
  Result := ProcessorHas(AVX2Feature) and not PretendsNoAVX2;
  if not Result then
  begin
    Log('Refused: this processor does not support AVX2. ' + CustomMessage('NoAVX2'));
    SuppressibleMsgBox(CustomMessage('NoAVX2'), mbError, MB_OK, IDOK);
  end;
end;

// ---- The plugin of a silent installation ----

// A silent installation shows no page: it asks as it starts, once the processor is accepted and the
// part that brings boxes to the front is in place, and Cancel ends Setup there.
<event('InitializeSetup')>
function AskForThePluginWhenSilent: Boolean;
begin
  Result := not WizardSilent or ThePluginIsFree;
end;
