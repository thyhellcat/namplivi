# Namplivi manual

Namplivi is a guitar pedalboard built on Neural Amp Modeler. You control it entirely from the keyboard, with a screen reader. The last chapter gives all the shortcuts.

## Before you start

Namplivi requires 64-bit Windows 11, on a processor that supports AVX2 instructions, an ASIO driver and a screen reader. Windows 10 should work, but has not been tried. You can download the installer from the [releases page](https://github.com/thyhellcat/namplivi/releases/latest). On a Mac, download the disk image Namplivi.dmg from the same page, drag Namplivi into the Applications folder, then launch it once; the chapter “Namplivi on a Mac” says what it requires.

## The emergency mute

Feedback, or a model much louder than the previous one, can come out very loud in headphones or speakers.

Ctrl+Shift+Space cuts the sound at once, with no fade, even when Namplivi does not have the focus. The mute applies to the local tab and to every plugin instance linked to the application. On a Mac, the mute is <!-- mute-chord-mac -->.

Pressing it again brings the sound back. For 1.5 seconds after the last press, a press only cuts: key repeat does not bring the sound back by mistake. F5 also brings the sound back.

On a Mac, from another application, the emergency mute may be announced by a system voice instead of VoiceOver. To have VoiceOver announce it, open VoiceOver Utility, General, and check “Allow VoiceOver to be controlled with AppleScript”.

## First sound

1. Start Namplivi.
2. F4 opens the audio configuration. Choose the ASIO driver (on a Mac, the input device), the input channel of your guitar and the output device, then “Apply”.
3. Ctrl+B opens the “Add a block” dialog. The NAM type is already chosen. Choose “OK”.
4. Ctrl+M opens the NAM model browser. Choose a model, then “Load”.
5. F5 starts the sound. Pressing F5 again stops it.

If nothing comes out, Ctrl+I shows the audio status.

## Finding your way

### The window

The main window holds the chain tree, the settings pane of the selected element, the “Keyboard help” button and the tabs. Tab and Shift+Tab move from one to the next. Enter on a block goes to its settings, Escape goes back to the block.

Alt opens the menu bar. The Applications key or Shift+F10 opens the context menu of the selected element, with three submenus: Block, Edit and Chain.

A command that cannot act where you are is grayed out in the menus. Its shortcut says why it refuses.

### The chain tree

The chain is a tree. The blocks are at the first level, and the sound goes through them from top to bottom. The arrow keys move through the chain; Right and Left expand and collapse a parallel section.

Each block has a check box: checked, the block plays; unchecked, it lets the sound through unchanged. Space checks or unchecks it. Sections and lanes also have a check box.

### F1

F1 works everywhere: in the main window and in every dialog.

One press speaks the help for the element that has the focus: for a block, its type and its shortcuts; for a setting, its limits, its unit and the keys that change it; for a button, what it does.

Two quick presses open this help in a window, followed by the list of all commands, with their shortcuts and whether they are available where you are. Escape closes the window.

### The search palette

Ctrl+Shift+P opens the search palette. Type a few words: it finds the commands whose name or help contains them. All the words must be found; capital letters and accents do not matter. Down or Tab goes to the results, Enter runs the chosen command, F1 speaks its help, Escape closes the palette.

A first character changes what it searches for:

- `@`: a block in the chain, which the palette selects;
- `#`: a setting of the selected block, where the palette puts the focus;
- `?`: the help of a command, without running it;
- `>`, or nothing: the commands.

### Announcements and the Journal

At the Minimal level, the starting one, Namplivi announces failures, audio incidents, the emergency mute and the reason a command refuses to act. The Normal level also announces the chosen model or impulse response, opening and saving a chain, undo and redo, and starting and stopping the audio. The Options, Announcement level submenu chooses the level. At both levels, Namplivi says when the input or the output of the local tab or of a linked instance clips, with the tab's name, at most once every five seconds. Options, Announce clipping silences it; the Journal still keeps it.

Ctrl+J opens the Journal: the list of the last 500 events since Namplivi started. Enter opens the text of an event. Escape takes you back to where you were.

## Building a chain

### Add a block

Ctrl+B opens the “Add a block” dialog. Choose the type, then the name, which follows the type as long as you do not change it. The block goes after the selected element, at the end of the selected lane, or at the end of the chain if nothing is selected.

Each effect also has its own direct shortcut, which opens the same dialog with the type already chosen: Ctrl+Shift+O for a boost, Ctrl+Shift+D for a delay, Ctrl+Shift+R for a reverb, Ctrl+Shift+M for a modulation, Ctrl+Shift+C for a compressor, Ctrl+Shift+G for a noise gate. “Add a convolution…”, in the Chain menu, opens the impulse response browser directly.

### Rename and move

F2 renames the selected element. Two neighboring elements cannot have the same name. When a name is already taken, adding, pasting and duplicating add “(2)”, “(3)”.

Alt+Up and Alt+Down move the element before or after its neighbor. At the end, Namplivi says that it goes no further.

### Delete, copy, paste

Delete deletes the selected element, without asking: Ctrl+Z brings it back. The focus goes to the next element, otherwise to the previous one, otherwise to the parent.

Ctrl+X cuts, Ctrl+C copies, Ctrl+V pastes, Ctrl+D duplicates. This clipboard belongs to the chain, not to the system.

With the focus on a lane, these keys act on the lane, with its blocks and its settings. A copied lane is pasted after the selected lane, and nowhere else. Alt+Up and Alt+Down move a lane within its section; to take it to another section, cut it and paste it there. A section can only be pasted at the first level.

### Undo and redo

Ctrl+Z undoes, Ctrl+Y redoes. Each change to the chain and each change of a setting is one step. A key held down makes a single step. Each tab has its own history.

## NAM models

A NAM model is a `.nam` file that reproduces the sound of a real amp or pedal.

### Choose a model

Ctrl+M, on a NAM block, opens the NAM model browser. It shows the models of the folder and its subfolders. It opens in the last folder read, otherwise in the models folder.

The browser holds, in order:

- the folder, which you can type and then confirm with Enter, and the “Choose a folder…” and “Refresh” buttons;
- the search, which looks for all the typed words in the names of files and folders and in the details of the models, ignoring capital letters and accents;
- the list of models;
- the details of the selected model: its name, its author, its architecture, the expected sample rate, the levels it declares. What the file does not say is “Unknown”;
- the size to load, only for a model that offers several; the most powerful one is chosen in advance;
- the “Preview” and “Listen alone” check boxes;
- the “Open a file…”, “Load” and “Cancel” buttons.

Ctrl+L goes to the folder, Ctrl+F to the search, Ctrl+R reads the folder again. Down, from the search, goes to the list. The arrow keys move through the models without loading them. Enter or “Load” loads the selected model, Escape closes the browser without changing anything.

Ctrl+M on a Boost block turns it into a NAM block, which keeps its gain.

### Preview

“Preview” is checked at the start: the model selected in the list plays at once in place of the block's model. “Listen alone” plays the block without the rest of the chain. Namplivi remembers both choices. A preview goes neither into undo nor into the saved chain.

### A model's sample rate

The chain runs at 48 kHz. A model that declares another sample rate is refused.

A model that does not declare its sample rate asks for your consent before it is loaded at 48 kHz. Namplivi remembers your consent for that file. In the browser, the preview plays it without asking; loading it is what asks.

### Raw or Normalized

The “NAM output mode” setting of a NAM block has two values. Raw plays the model at the level it was recorded at. Normalized brings its perceived loudness to a common level, to compare models.

When you load a model, the block starts in Raw if the model's file says it is a pedal, and in Normalized otherwise. Once you choose Raw or Normalized by hand on this block, it keeps that mode whatever model you load next. Normalized works even for a model that does not declare its perceived loudness: Namplivi measures it by playing a guitar recording through the model. It is unavailable when the block has no model, when the measurement fails, or when the correction would exceed 60 dB.

### A pedal before the amp

A pedal model starts in Raw by itself: in Normalized, its output level would change, and the amp after it would no longer be driven as it would be by the real pedal. Not every file says what gear it captures: if a pedal starts in Normalized, switch its block to Raw. The details of the model browser give the gear type.

## Impulse responses

An impulse response is a WAV file that gives the sound the color of a cabinet or a room.

Ctrl+R, on a NAM block, opens the impulse response browser. You move through it like the model browser. The chosen response plays after the block's model: it is usually a cabinet. “Listen alone” lets you hear the response behind the block's model, without the rest of the chain; it is grayed out when no model is loaded before the response.

Ctrl+R again on the same block replaces its response; Ctrl+Z brings back the old one. Ctrl+Shift+I removes the response from a NAM block.

A Convolution block plays only an impulse response, for example a room or a reverb. “Add a convolution…”, in the Chain menu, opens the browser, then adds the block under the file's name. Ctrl+R replaces its response; it always keeps one. Its Mix starts at 100 % for a cabinet and at 25 % for a room: Namplivi recognizes a cabinet by the fact that almost all its energy arrives within the first 100 milliseconds.

Namplivi accepts WAV files in 16, 24 or 32-bit PCM or 32-bit float, mono or stereo, from 8 to 192 kHz, of 32 MiB at most and of 20 seconds at most once the silence at the end is removed.

## Block settings

### Change a setting

The settings pane shows a field for each number, a check box for each switch and a list for each choice.

In a field, Up and Down change the value by a small step, Page Up and Page Down by a large step. You can also type a value, the unit optional, then Enter. Space checks a check box. Alt+Down opens a list. Escape takes you back to the block.

A setting that has no effect in the chosen mode is grayed out and keeps its value.

### Compact settings

Compact settings show the block's settings on a single row, in place of the pane. Ctrl+E, or the “Compact settings” check box in the Options menu, switches between the two views for the whole application.

Tab, from the chain, goes to the row. Left and Right choose the setting. Up and Down change the value by a small step, Page Up and Page Down by a large step, Home and End set it to its limits. On a number, Enter opens a field to type the value. Escape takes you back to the block.

### The NAM block

- Input gain: how hard the signal drives the model; more gain gives more saturation.
- Output volume: the block's level after the model and its impulse response, to match it to the other blocks.
- Bass, Middle, Treble: the block's equalizer, always active and with no check box. At 5, they leave the sound as it is.
- NAM output mode: Raw or Normalized.

### Boost

- Type: Clean only raises the level; Treble cuts the low end and Middle brings out the mids, both with a gentle saturation.
- Input gain: how much the boost raises the level, to push what follows it.

### Delay

- Mode: Normal leaves the sound where it is; Ping-pong sends the echoes from one side to the other; Offset delays one side a little more than the other.
- Time: the time between a note and its echo.
- Feedback: the part of each echo that comes back as a new echo; the larger it is, the longer the repeats last.
- Mix: the balance between the original sound and the echoes.
- Width, in Ping-pong and Offset: the separation of the echoes between the two sides.
- First echo on the right, in Ping-pong: the echoes start from the right.
- Spread, in Offset: how much later the echo on one side arrives than the echo on the other; a little widens the echo, more doubles it.
- Right side ahead, in Offset: the echo on the right arrives first.
- Preset: sets the mode, time, feedback and EQ at once for a known sound, such as Slapback or Tape echo; changing one of them makes it Custom settings again.
- Sync to tempo: the time becomes a note value, chosen in Note value. In music software the plugin follows the software's tempo; elsewhere the delay follows its own Tempo.
- Repeats low cut and Repeats high cut: remove the lows and the highs from the echoes, a little more at each repeat, as a tape or an analog delay does.
- Low shelf, Middle band and High shelf: raise or lower the echoes' lows, mids and highs, each with its frequency; the middle band also has its width (Q). At 0 dB a band is off.
- A NAM model on a delay: Ctrl+M, the same shortcut as for a NAM block, sets a model in the delay's loop. The first echo and every repeat pass through it, as through a tape machine or an analog circuit; the original sound never does, and a bypassed delay plays no model. “Remove the delay's loop model”, in the Block menu, takes it off.
- Loop model drive and Loop model level: how hard the echoes drive the model, then their level after it. The model is played back at the level of what goes into it, followed as it plays, so the echoes are never louder than your guitar.

With a loop model, the shortest time is one audio block.

### Reverb

- Type: Digital, Room, Plate or Spring.
- Decay: the length of the reverb.
- High-frequency damping: the stronger it is, the darker the reverb sounds.
- Mix: the balance between the original sound and the reverb.
- Width: how far the reverb spreads to the left and right; the original sound does not move.

### Modulation

Ctrl+Shift+M adds one. Its Type chooses the effect; the settings it does not use stay unavailable and keep their values. Both choruses, the flanger and the vibrato copy a bucket-brigade delay, with its compander, its limited bandwidth and its hiss; the phaser copies a chain of all-pass stages; the tremolos copy a lamp and a photoresistor (optical), a power stage whose bias swings (bias), or a crossover whose lows and highs swing against each other (harmonic). Both choruses always play in stereo.

- Type: Chorus, Three-voice chorus, Flanger, Phaser, Vibrato, Optical tremolo, Bias tremolo or Harmonic tremolo.
- Rate: how fast the effect sweeps, in hertz.
- Depth: how far it sweeps; at 0 it stays still.
- Mix, for both choruses, the flanger and the phaser: the balance between the original sound and the effect's.
- Feedback, for the flanger and phaser: how much of the effect's sound comes back into it; below 0 it comes back upside down.
- Manual, for the flanger: its delay at the middle of the sweep.
- Stages, for the phaser: 4, 6, 8 or 12.
- Width, for both choruses: how far apart the voices sit to the left and right.
- Age: the wear of the circuit, darker, noisier and wandering more as it rises; at 0 it is clean.
- Drive: how hard the sound drives the circuit into saturation, at about the same level.
- Compander, for both choruses, the flanger and the vibrato: how much the circuit squashes the sound before its delay and expands it after, so that the effect breathes with the playing.

### Compressor

The Type chooses between a Pedal compressor, with a few simple settings, and a Studio compressor. Each type keeps its values when you switch to the other.

In Pedal:

- Sustain: how much the compressor evens out the level and holds the notes.
- Attack: Fast catches the start of each note; Slow lets the pick attack through.
- Mix: the balance between the original sound and the compressed sound.
- Level: the output level, to make up for what the compression takes away.

In Studio:

- Preset: Light, Sustain, Squash or Limiter set the threshold, the ratio, the attack, the release and the output gain in one go. Changing one of them by hand switches to Custom settings.
- Threshold: the level above which the compressor turns the sound down.
- Ratio: the strength of the reduction; at 4, 4 dB above the threshold come out as 1 dB.
- Attack: how fast the compressor reacts.
- Release: how fast it lets go.
- Output gain: the level after the compression.
- Mix: the balance between the original sound and the compressed sound.

### Noise gate

- Threshold: the level the signal must reach for the gate to open; below it, the gate closes and silences the noise.
- Release: how fast the gate closes.
- Hold: how long the gate stays open, so as not to cut the end of the notes.
- Range: how much the gate turns the sound down when it is closed.

### Convolution

- Level: the level of the impulse response alone.
- Mix: the balance between the original sound and the response.

## Playing in parallel

A parallel section splits the sound between several lanes, which play at the same time. Its lanes are at the second level of the tree, and their blocks at the third.

Ctrl+Shift+B opens the “Add a block in parallel” dialog. On a block at the first level, it creates a “Parallel” section with two lanes: the original block in the first, the new one in the second. On a lane or a block in a lane, it adds a lane after that one; on a section, a last lane. A section has eight lanes at most, and a lane does not contain a section.

Alt+Left and Alt+Right move a block to the end of the previous or next lane. A lane that is emptied disappears. A section left with one lane gives its blocks back to the chain, if neither the section nor that lane is bypassed or adjusted. All of this is undone in one step.

The settings of a lane:

- Lane volume: its level in the section's mix.
- Pan: at the center, both sides play at full volume; toward one side, the other goes down, until silence at 100 %. From the chain, Ctrl+Shift+Left and Ctrl+Shift+Right move it, Ctrl+Shift+Home puts it back at the center.
- Invert polarity: flips the lane's waveform.
- Mute this lane: silences it without removing it.
- Solo this lane: silences the other lanes of the section.
- Lane delay: shifts its sound in time against the other lanes.

The section's setting, “Compensate latency differences”, checked at the start, delays the fastest lanes so that all of them stay in time.

## The tuner

Ctrl+T, Command-T on a Mac, opens the tuner in a dialog; the tuner runs until the dialog closes, and the audio starts if it was stopped. The tuner always listens to the guitar before the chain. By default you hear only a reference tone at the nearest note, without your guitar: its first octave comes in as you get closer, and its second once the note is in tune.

The dialog holds:

- Note heard: the note and how far the guitar is from it, for example “A 2, 4 cents sharp”;
- Say the note: says it now;
- Say notes, checked at the start: each note you play is said once its pitch has settled, then its deviation again when it changes;
- Say the deviation, checked at the start: unchecked, only the name of the note is said;
- What you hear: the reference tone only (at the start), the reference tone and the dry guitar, or the reference tone and the chain;
- the waveform of the reference tone: square, sawtooth (at the start), sine or triangle;
- the reference pitch of A4, from 400 to 480 Hz, 440 Hz at the start;
- the in-tune threshold, from 1 to 10 cents, 3 at the start;
- the note hold, from 50 to 500 ms, 100 at the start: how long a new note must hold before the tuner takes it;
- the volumes of the reference tone, of its base note and of its two octaves.

Each setting applies at once and is kept for the next time. To set the intonation, tune the open string, then play it at the 12th fret: the deviation says which way to move the saddle.

## Saving and opening a chain

Ctrl+S saves the chain; the first time, Namplivi asks where. Ctrl+Shift+S saves it to another file. Ctrl+O opens a saved chain. Ctrl+N empties the chain. Chain files have the `.namplivi` extension and go by default to `Documents\Namplivi\Chains`, on a Mac `~/Documents/Namplivi/Chains`.

The file keeps the chain, its names and its settings, and the location of the models and impulse responses, relative to the file's folder when they are on the same drive. It does not contain these files: move the chain and its files together, otherwise it no longer finds them. It does not keep the audio configuration either, which belongs to the computer. When a save changes the file, the previous version becomes a `.bak` file. If nothing is left of the saved chain, Ctrl+S asks where to save, so as not to replace it.

A damaged file is refused, and the open chain does not change.

Before Ctrl+N, Ctrl+O or closing Namplivi, if the chain has unsaved changes, Namplivi asks whether to save them. In a track's tab, Ctrl+N and Ctrl+O ask nothing: Ctrl+Z undoes. During an update, Namplivi asks nothing: it sets the changes aside and gives them back at the next start.

## Block presets

A preset keeps the sound of one block: its settings, and its model or its impulse response. In the Block menu, “Save block as preset…” asks for a name and saves the selected block; a preset of the same name and type is replaced only once you agree. “Load preset…” lists the presets of the selected block's type and gives it the one you choose: the block keeps its name and stays active or bypassed. “Add from preset…” lists all your presets by type and adds the one you choose as a new active block, named after it, where Ctrl+B would add one. Ctrl+Z undoes a load or an addition in one step.

A preset does not contain its model or its impulse response, only where they are and their fingerprint. If one of them has moved or changed, the rest of the preset applies, and Namplivi says which file was set aside.

Presets go to `Documents\Namplivi\Presets` (`~/Documents/Namplivi/Presets` on a Mac), one folder per type of block. “Open presets folder” opens it, to rename, delete or copy presets. Options, Folders… chooses another folder.

## TONE3000

TONE3000 is a free website of models and impulse responses. It requires an account, also free. Ctrl+Shift+T opens Namplivi's TONE3000 window.

### Sign in

“Sign in to TONE3000” opens your browser; once you are signed in, it sends you back to Namplivi. If that does not work, “Sign in with a code” shows a code to type on TONE3000's sign-in page: “Copy the code” copies it, “Open the sign-in page” copies it and opens the page, with the code already filled in. Namplivi keeps the sign-in in the Windows Credential Manager, or on a Mac in your login keychain. TONE3000, Sign out of TONE3000 forgets it.

### Search

- List: Search, Favorites, Trending, New or My downloads on TONE3000.
- Type: NAM models, Impulse responses or All.
- Gear: check boxes for Amp and cabinet, Amp head, Cabinet, Pedal, Outboard, Acoustic space, Experimental. Space checks, Enter reloads the list. No box checked counts as all.
- Architecture: A2, A1 or Custom.
- Filter, in Search, Favorites and My downloads: some words, then Enter.
- Sort by, in Search only: Relevance, Trending first, Newest or Most downloaded.

The “Tones” list gives the results, and “Tone details” the details of the selected tone: creator, license, number of models, description. Ctrl+D adds the tone to your favorites or removes it.

### Download

Enter opens a tone. Check the models you want with Space, then choose the download button, which says what it will take. A model already downloaded is marked “already downloaded”. Escape cancels a download in progress, then goes back, then closes the window.

Models go to your models folder, impulse responses to your impulse responses folder, each tone in its own folder named “Creator - Title”.

## The plugin in music software

On Windows, the installer puts the VST3 plugin in the Windows VST3 folder. On a Mac, the application installs the VST3 plugin in your VST3 folder each time it starts, if it is missing or differs from its own, and carries an Audio Unit version 3, which macOS finds in it: Logic and GarageBand load only the Audio Unit. Add the Namplivi effect to a track in your music software.

The plugin window has an “Edit in Namplivi” button. It starts the application if it is not open, and opens a tab in it for this track. The tab bears the track's name, followed by the name of the music software if it gives one; if the software does not name the track, the tab is called “Instance 1”, “Instance 2”. In this tab, you build the chain as in the local tab.

Ctrl+Tab and Ctrl+Shift+Tab move from one tab to the other, Ctrl+1 to Ctrl+9 go to a tab by its position. Ctrl+F4 closes a track's tab; the local tab does not close.

A track's tab has an “Input mode” setting: Average of both channels, Left only, Right only or Dual mono.

The music software starts the audio and manages the devices: F4 and F5 are not used in this tab. It can automate two of the plugin's settings, Input gain and Output volume. The chain is saved with the music software's project; in this tab, Ctrl+S saves a copy of it to a file.

In a track's tab, Ctrl+T opens the same tuner, which runs in the plugin: it listens to the track's input and plays its reference tone in the track. It stops when the dialog closes or the link to the application ends, and plays no reference tone in an offline export.

An instance that is linked to no application has no emergency mute: use the commands of your music software instead.

The application and the plugin must be the same version. On Windows, the installer sets up both together; if your music software is using the plugin, the installer asks you to close it; on a Mac, the application brings its plugins up to date when it starts.

## Application settings

### Audio

F4 opens the audio configuration:

- ASIO driver, and the “Driver control panel…” button, which opens the driver's settings;
- Sample rate in hertz; the chain always runs at 48 kHz and Namplivi converts the other sample rates;
- Requested period in samples;
- Input channel;
- Output device: the outputs of the ASIO driver, or a Windows device, which adds latency;
- Left output channel and Right output channel;
- the “Refresh devices”, “Apply” and “Cancel” buttons.

Namplivi keeps this configuration for the next starts. If the driver disappears, for example when the interface is unplugged, Namplivi reopens it by itself when it comes back.

Ctrl+I opens the “Audio and model status” window: the actual driver, sample rate and period, the total latency, the peak levels, the load, the errors and the model of the selected block. Escape closes it.

Ctrl+L opens the numeric meter of the selected NAM block. “Measure two seconds” measures the levels at Namplivi's input, at the model's input and at the block's output. In the local tab, the audio must be started; in a track's tab, your music software must be playing.

### Language

Namplivi speaks German, English, Spanish, French, Italian, Japanese and Brazilian Portuguese. On Windows, it takes the language of Windows, or English if Windows uses another one. On a Mac, it takes the first of the preferred languages set in macOS that it speaks, or English if it speaks none of them. The Options, Language submenu changes it at once, and Namplivi remembers your choice.

### Folders

Options, Folders… chooses the models folder, the impulse responses folder and the presets folder. By default, they are `Documents\Namplivi\Models`, `Documents\Namplivi\Impulse responses` and `Documents\Namplivi\Presets`; on a Mac, the same folders under `~/Documents/Namplivi`. Changing folders moves no file.

### Updates

At startup, Namplivi looks for a newer version and offers it to you if it finds one. Help, Check for updates… does the same search at any time. If you accept, Namplivi downloads the version, checks its signature, closes, installs it and restarts.

### Report a problem

Report a problem in Namplivi's [Issues](https://github.com/thyhellcat/namplivi/issues). Attach the `namplivi.log` file: Help, Open the log folder opens its folder, with the file selected. Before you reproduce the problem, check Help, Detailed journal: the file will say more.

## Namplivi on a Mac

Namplivi also runs on macOS 11 or later, on a Mac with an Apple Silicon processor. Macs with an Intel processor are not supported. The sound goes through Core Audio, the speech through VoiceOver.

Elsewhere in this manual, the keys are those of Windows. On a Mac, Command replaces Ctrl and Option replaces Alt; where Command would take a macOS shortcut, Namplivi takes the Control key. The next chapter gives the Mac's keys.

### Audio configuration on a Mac

“Settings…”, in the Namplivi menu, opens the audio configuration, as do <!-- settings-chord-mac --> and F4:

- Input device: the one the guitar comes in on, for example your audio interface. The list shows only the devices that record;
- Output device: the one the sound goes to. Choosing the input sets it to the same device when that device plays; you can choose another one afterwards;
- Sample rate in hertz and Requested period in samples, as on Windows;
- Input channel, among the input device's channels;
- Left output channel and Right output channel, among the output device's channels;
- the “Refresh devices”, “Apply” and “Cancel” buttons.

An output device other than the input one adds latency; Namplivi keeps the two in step. A single interface for input and output gives the shortest latency.

The first time Namplivi opens an input device, macOS asks for access to the microphone. Allow it: without this access, the guitar's sound does not come in. If you refused it, the sound does not start: Namplivi says why and “Open settings” opens the privacy page of System Settings. Allow Namplivi there; macOS may then offer to quit Namplivi, which is not needed. Then start the sound again.

If the input is the Mac's own microphone and the output its own speakers, Namplivi asks before starting the sound, since a loud feedback is likely. With headphones in the Mac's socket, or an audio interface, it asks nothing.

### Function keys

Namplivi uses the function keys: F1 for help, F2 to rename, F4 for the audio configuration, F5 to start the sound. On most Mac keyboards, these keys first set the brightness, the volume or the playback. Hold the Fn key, or globe, while pressing F1 to get F1.

To stop holding Fn, open System Settings, Keyboard, Keyboard Shortcuts…, Function Keys, and turn on “Use F1, F2, etc. keys as standard function keys”. Fn then gives the brightness and the volume.

## Shortcuts on a Mac

The Mac's keys, menu by menu:

<!-- shortcuts-mac -->

## Shortcuts

<!-- shortcuts -->
