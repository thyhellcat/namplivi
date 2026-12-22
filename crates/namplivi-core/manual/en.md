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
2. At the first launch, the audio configuration opens by itself, already filled in. Check the ASIO driver (on a Mac, the input device), the input channel of your guitar and the output device, then choose “Apply”: the sound starts. If you closed it without applying, F5 opens it again; F4 opens it at any time. A short welcome message then says the essentials; Help, Welcome message shows it again.
3. Play: the example chain Queen of Clean is already open.
4. For another sound, Ctrl+M on a NAM block opens the NAM model browser. Choose a model, then “Load”. Ctrl+B adds a block.
5. F5 stops the sound. Pressing F5 again starts it.

If nothing comes out, Ctrl+I shows the audio status.

To set the gain of your audio interface, choose Audio, Check the input level, or the button of the same name in the global settings, while the sound plays. Namplivi says “Play hard”, listens to a few seconds of playing without counting the silences, then says whether the input clips before Namplivi, or is too loud, right or too quiet, and how far its peak is below clipping. It changes no setting. Escape stops the listening.

## Finding your way

### The window

The main window holds the chain tree, the settings pane of the selected element, the “Keyboard help” button, the tabs and the global settings, above the tree. Tab and Shift+Tab move from one to the next: from the tree, Shift+Tab reaches the global settings. Enter on a block goes to its settings, Escape goes back to the block.

The global settings are, in Tab's order, the “Check the input level”, “Tuner”, “Audio and model status” and “NAM numeric meter” buttons, the “Input mode” list, in a track's tab only, then the general volume. Each button does what its command does in the menus. On Windows its shortcut is in its name, as in “Tuner (Ctrl+T)”; on a Mac, VoiceOver says it after the name. When the command cannot act, for example the numeric meter while no NAM block is selected, the button is unavailable, and pressing it says why.

The general volume, in the global settings, acts on the whole chain, after its last block, from -60 to +24 dB, 0 at the start. Lowering it ends the clipping of the output. It does not change the tuner. Type it in its field, or move it by 1 dB from anywhere in the window: on an American keyboard, the backslash key (\\) lowers it and the close square bracket key (]) raises it. These two keys are known by their place: on another keyboard, they are the keys at the same place, and the help names them as that keyboard does. It is saved with the chain, and Ctrl+Z, Command-Z on a Mac, undoes it. In a track's tab it comes before the plugin's Output volume, which Namplivi does not change.

When the output clips, one key puts it right: on an American keyboard, the open square bracket key ([); on another keyboard, it is the key at the same place, which the help names as that keyboard does. Namplivi never lowers the volume by itself: the key, or Audio, Correct the output clipping, lowers the general volume of the tab shown by as much as the output went over since the last correction, the last check of the output level or the last change to the chain, plus 1 dB, and says by how much. If nothing clipped, nothing changes and Namplivi says so. The same playing then no longer clips; turn up your headphones or speakers to get the lost volume back. Ctrl+Z, Command-Z on a Mac, undoes it. In a text field, this key types its character. Namplivi names this key only when it works at that moment: Namplivi in front, on the tab that clips.

To know the margin of the output, press the key that checks it, while the sound plays: on an American keyboard, the apostrophe key ('); on another keyboard, it is the key at the same place, which the help names as that keyboard does. Audio, Check the output level does the same. Namplivi says “Play hard”, listens to a few seconds of playing, then says how far the peak is below clipping, or by how much the output clips and which key corrects it. It does not change the volume. After an overshoot, the key that corrects lowers the volume by the overshoot it told, plus 1 dB. Escape stops the listening. In a text field, this key types its character.

Alt opens the menu bar. The Applications key or Shift+F10 opens the context menu of the selected element, with three submenus: Block, Edit and Chain.

A command that cannot act where you are is grayed out in the menus. Its shortcut says why it refuses.

### The chain tree

The chain is a tree. The blocks are at the first level, and the sound goes through them from top to bottom. The arrow keys move through the chain; Right and Left expand and collapse a parallel section.

Each block has a check box: checked, the block plays; unchecked, it lets the sound through unchanged. Space checks or unchecks it. Sections and lanes also have a check box.

### F1

F1 works everywhere: in the main window and in every dialog.

One press speaks the help for the element that has the focus: for a block, its type and its shortcuts; for a setting, its limits, its unit and the keys that change it; for a button, what it does.

Two quick presses open this help in a window, followed by the list of all commands, with their shortcuts and whether they are available where you are. Escape closes the window.

Ctrl+F1 opens this manual in your web browser, from the main window and from every dialog.

### The search palette

Ctrl+Shift+P, or Help, Search palette, opens the search palette. Type a few words: it finds the commands whose name or help contains them. All the words must be found; capital letters and accents do not matter. Down or Tab goes to the results, Enter runs the chosen command, F1 speaks its help, Escape closes the palette.

A first character changes what it searches for:

- `@`: a block in the chain, which the palette selects;
- `#`: a setting of the selected block, where the palette puts the focus;
- `?`: the help of a command, without running it;
- `>`, or nothing: the commands.

### Announcements and the Journal

At the Minimal level, the starting one, Namplivi announces failures, audio incidents, the emergency mute and the reason a command refuses to act. The Normal level also announces the chosen model or impulse response, opening and saving a chain, undo and redo, and starting and stopping the audio. The Options, Announcement level submenu chooses the level. At both levels, Namplivi says when the input or the output of the local tab or of a linked instance clips, with the tab's name. For the input, it says it at most once every five seconds. For the output, it says by how much and, when the key that corrects it works at that moment, names it, then says it again only when the overshoot is at least 1 dB worse than what it last said, or for the first one after a correction or a change to the chain. Options, Announce clipping silences it; the Journal still keeps it. It also silences the plugin linked to no application.

Ctrl+J, or Help, Journal, opens the Journal: the list of the last 500 events since Namplivi started. Enter opens the text of an event. Escape takes you back to where you were.

## Building a chain

### Add a block

Ctrl+B opens the “Add a block” dialog. Choose the type, one of that type's supplied presets in the “Preset” list if you want one, then the name, which follows the type, then the preset chosen, as long as you do not change it. The block goes after the selected element, at the end of the selected lane, or at the end of the chain if nothing is selected.

A NAM block then opens the NAM model browser, where the block, still empty, is heard where it will go. The block is added with the model you load, under the file's name if you kept the proposed name. Escape adds nothing. The same goes for a NAM block added in parallel.

Each effect also has its own direct shortcut, which opens the same dialog with the type already chosen: Ctrl+Shift+O for a boost, Ctrl+Shift+D for a delay, Ctrl+Shift+R for a reverb, Ctrl+Shift+M for a modulation, Ctrl+Shift+C for a compressor, Ctrl+Shift+G for a noise gate, Ctrl+Shift+E for an equalizer. “Add a convolution…”, in the Chain menu, opens the impulse response browser directly. “Add a stereo widener…”, “Add a pitch shifter…” and “Add a harmonizer…”, in the same menu, have no shortcut.

### Rename and move

F2 renames the selected element. Two neighboring elements cannot have the same name. When a name is already taken, adding, pasting and duplicating a lane add “(2)”, “(3)”.

Alt+Up and Alt+Down move the element before or after its neighbor. At the end, Namplivi says that it goes no further.

### Delete, copy, paste

Delete deletes the selected element, without asking: Ctrl+Z brings it back. The focus goes to the next element, otherwise to the previous one, otherwise to the parent.

Ctrl+X cuts, Ctrl+C copies, Ctrl+V pastes. This clipboard belongs to the chain, not to the system.

With the focus on a lane, these keys act on the lane, with its blocks and its settings. A copied lane is pasted after the selected lane, and nowhere else. Alt+Up and Alt+Down move a lane within its section; to take it to another section, cut it and paste it there. A section can only be pasted at the first level.

### Undo and redo

Ctrl+Z undoes, Ctrl+Y redoes. Each change to the chain and each change of a setting is one step. A key held down makes a single step. Each tab has its own history.

## NAM models

A NAM model is a `.nam` file that reproduces the sound of a real amp or pedal.

Namplivi comes with seven amplifier models, in the `examples` subfolder of `Documents\Namplivi\Models` (`~/Documents/Namplivi/Models` on a Mac). The Model setting of a block that plays one of them offers the others. At each start, Namplivi puts back those that are missing or changed; it touches none of your own files.

### Choose a model

Ctrl+M, on a NAM block, opens the NAM model browser. It shows the models of the folder and its subfolders. It opens in the last folder read, otherwise in the models folder. The focus is on the list, on the block's own model when it is there, otherwise on the first. A folder that takes a while to read is announced.

The browser holds, in order:

- the folder, which you can type and then confirm with Enter, and the “Choose a folder…” and “Refresh” buttons;
- the search, which looks for all the typed words in the names of files and folders and in the details of the models, ignoring capital letters and accents;
- the tree of the computer's folders, from its drives down, to choose the folder without typing it: the arrow keys read nothing; leaving the tree on another folder reads it, and Enter reads it and goes to the list. A whole drive is read by Enter alone;
- the list of models, where “/” separates the folders;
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

After the last setting, the “Reset the settings” button puts back the values of the preset chosen in the block's Preset list, or, on Custom settings and for a block without that list, the values the block starts with: 0 dB on every band of an equalizer, for example. The block's name, its model or impulse response and its check box do not change, and Ctrl+Z gives the settings back. The same command is in the Block menu, the block's context menu and the search palette; it is unavailable when the settings are already those it would put back. On a harmonizer whose tonic, scale, reference pitch or lowest note is no longer at its start, the command first asks whether to reset these song settings too: Yes resets them with the others, No, the default, keeps them, and Cancel or Escape changes nothing.

### Compact settings

Compact settings show the block's settings on a single row, in place of the pane. Ctrl+E, or the “Compact settings” check box in the Options menu, switches between the two views for the whole application.

Tab, from the chain, goes to the row. Left and Right choose the setting. Up and Down change the value by a small step, Page Up and Page Down by a large step, Home and End set it to its limits. On a number, Enter opens a field to type the value. Typing a digit, a minus sign or the decimal separator opens it too, with that character already written. Escape takes you back to the block. Tab from the row goes to the “Reset the settings” button.

### The NAM block

- Input gain: how hard the signal drives the model; more gain gives more saturation.
- Output volume: the block's level after the model and its impulse response, to match it to the other blocks.
- Bass, Middle, Treble: the block's equalizer, always active and with no check box. At 5, they leave the sound as it is.
- Model, when the block has one: the models of the same folder, in alphabetical order. Choosing one loads it at once, and Ctrl+Z gives the one before back. This is the quickest way to compare the captures of a tone.
- NAM output mode: Raw or Normalized.
- Input / model mix: how much of the sound that enters the block, as it was before the input gain, is heard beside the model's. At 100 %, where it starts, the model plays alone; at 50 %, both play whole; at 0 %, the block gives its input back unchanged.

### Boost

- Preset: Clean boost, Treble booster or Middle push set the type and the gain at once; changing one of them makes it Custom settings again.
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

- Preset: sets the type, decay, damping, mix and width at once for a known sound, such as Small room or Surf spring; changing one of them makes it Custom settings again.
- Type: Digital, Room, Plate, Spring or Hall, a concert hall.
- Decay: the length of the reverb.
- High-frequency damping: the stronger it is, the darker the reverb sounds.
- Mix: the balance between the original sound and the reverb.
- Width: how far the reverb spreads to the left and right; the original sound does not move.

### Modulation

Ctrl+Shift+M adds one. Its Type chooses the effect; the settings it does not use stay unavailable and keep their values. Both choruses, the flanger and the vibrato copy a bucket-brigade delay, with its compander, its limited bandwidth and its hiss; the phaser copies a chain of all-pass stages; the tremolos copy a lamp and a photoresistor (optical), a power stage whose bias swings (bias), or a crossover whose lows and highs swing against each other (harmonic). Both choruses always play in stereo.

- Preset: Slow chorus, Slow phaser or Amp tremolo set the type and every setting but the width at once; changing one of them makes it Custom settings again.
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

- Preset: sets the type and its settings at once. Light, Sustain, Squash, Limiter and Steady bass are of the type Studio, and leave its mix as it is; Even rhythm and Long sustain are of the type Pedal. The other type goes back to its default values. Changing one of these settings, or the type, makes it Custom settings again.

In Pedal:

- Sustain: how much the compressor evens out the level and holds the notes.
- Attack: Fast catches the start of each note; Slow lets the pick attack through.
- Mix: the balance between the original sound and the compressed sound.
- Level: the output level, to make up for what the compression takes away.

In Studio:

- Threshold: the level above which the compressor turns the sound down.
- Ratio: the strength of the reduction; at 4, 4 dB above the threshold come out as 1 dB.
- Attack: how fast the compressor reacts.
- Release: how fast it lets go.
- Output gain: the level after the compression.
- Mix: the balance between the original sound and the compressed sound.

### Noise gate

- Preset: Gentle gate or Tight gate set the threshold, the release, the hold and the range at once; changing one of them makes it Custom settings again.
- Threshold: the level the signal must reach for the gate to open; below it, the gate closes and silences the noise.
- Release: how fast the gate closes.
- Hold: how long the gate stays open, so as not to cut the end of the notes.
- Range: how much the gate turns the sound down when it is closed.

### Convolution

- Level: the level of the impulse response alone.
- Mix: the balance between the original sound and the response.

### Equalizer

Six bands, all flat at first: an equalizer left flat does not change the sound. The first is the low shelf, which raises or lowers everything under its frequency; the last is the high shelf, everything above its own; the four bands between them, what is around theirs. The settings of a band or a shelf are named after its current frequency: “Gain, band 850 Hz”, “Gain, low shelf 120 Hz”.

- Preset: More presence, Tighter bass or Solo middles set all the bands at once; changing one of them makes it Custom settings again.
- Frequency, low shelf, band 2 to 5 and high shelf: from 20 to 20000 Hz.
- Gain: from -15 to +15 dB; at 0 dB, the band or the shelf is off.
- Width, for the four middle bands: low, the band is wide and gentle; high, narrow.

### Stereo widener

It makes a mono sound wide: what is above its split frequency comes a little later on the right, by a delay that wanders slowly, and the lows stay in the centre. It is usually the last block of the chain. A sound already in stereo keeps its two sides.

- Preset: Slight widening or Headphone widening set the width and the split frequency at once; changing one of them makes it Custom settings again.
- Width: from 0 to 100%; at 0%, the sound passes as it came.
- Split frequency: from 32.5 to 520 Hz; under it, the sound stays in the centre.

### Pitch shifter

It transposes the sound by up to two octaves, down or up. It is usually the first block of the chain. It delays the sound, as does a harmonizer, and a NAM block, much less, when the NAM model oversampling is on: your music software is told its delay and makes up for it, and a parallel section waits for it.

- Preset: sets the transposition, the analysis window and the mix at once for a known interval, such as Octave below or Fifth doubling; changing one of them makes it Custom settings again. A transposition plays alone; a doubling keeps the guitar and adds its interval to every note, above it except the Low octave doubling, which adds the octave under it like an octave pedal: a fixed interval that follows no key, so a third is right on only some notes of a scale.
- Transposition: from -24 to 24 semitones; Up and Down change a semitone, Page Up and Page Down an octave, and a decimal value can be typed.
- Analysis window: 20, 30, 40 or 60 ms; longer, it follows low notes better and delays the sound more.
- Mix: the balance between the original sound and the transposed one.
- Align the attack for playback: unchecked, a note comes under your fingers as early as it can; checked, it falls in time when you play back a take, but comes later while you play. Music software usually records the raw guitar and passes the take through the plugin again at each playback, moving the track forward by the delay the block declares: a note that came sooner than that delay would then be ahead of the other tracks. The box starts checked in the plugin and unchecked in the local tab, where nothing makes up for the delay. Once you change it, your choice is saved with the chain and follows it everywhere.

### Harmonizer

It adds a second voice to what you play, at an interval that follows the key of the song: in E minor, a third above E is G, three semitones higher, and a third above F sharp is A, three semitones too, but above G it is B, four semitones higher. It delays the sound as much as a new pitch shifter does; your music software is told its delay and makes up for it, and a parallel section waits for it.

- Preset: sets the interval, the direction and the mix at once, such as Third above for twin guitars or Fifth above for a power chord; changing one of them makes it Custom settings again. Quiet third above keeps the voice behind the guitar. The tonic and the scale stay those of the song.
- Tonic: the note the key is named after, E at the start.
- Scale: Major, Natural minor, Dorian or Harmonic minor, natural minor at the start.
- Interval: Third, Fourth, Fifth or Sixth, counted in notes of the scale.
- Direction: the voice Above or Below the note played.
- Mix: the balance between the original sound and the added voice. At 100% only the voice is heard.
- Lowest note: under it, a note gets no voice and the original sound plays alone, so that a riff on the low strings stays without harmony; at 100% of mix nothing is heard. G sharp 1 at the start, the lowest it recognizes with the reference pitch at 440 Hz: every note gets a voice.
- Just intervals: checked, the voice takes the pure ratio of its interval, 5/4 for a major third, 3/2 for a fifth, and blends with the note played without beating; unchecked at the start, it takes the intervals of a tuned guitar.
- Reference pitch of A4: the frequency of the A your guitar is tuned to, from 392 to 494 Hz, 440 Hz at the start. Set it to your tuning, 432 or 415 Hz for instance, and the harmonizer recognizes your notes.
- Glide: from 0 to 1000 ms, the time the voice takes to slide from one note to the next; at 0, where it starts, it jumps at once. A note played after a rest starts on its own voice.
- Voice tone: from -12 to 12 dB, darkens the voice below 0, where it starts, and brightens it above, by lowering or raising its highs; the guitar does not change.
- Correct the formants: checked, the voice keeps the timbre of the guitar instead of growing thinner as it goes up or duller as it goes down; unchecked at the start.
- Detect on the clean sound: checked, the harmonizer recognizes the note on the guitar as it enters the chain, before any block, while it still transposes the sound that reaches it; behind a distortion the note is recognized as soon as without it. A block before it that delays the sound, such as a pitch shifter, does not shift the note recognized; in a parallel lane too, the note is that of the chain's input. Unchecked at the start.

“Set the tonic by playing a note”, in the Block menu, gives the selected harmonizer the tonic of the note you play, in place of choosing it in the list: play one note and let it ring, the harmonizer says the tonic it took. Ctrl+Z gives back the one before; Escape stops the listening and changes nothing. Without a note recognized within ten seconds, nothing changes. The command needs the sound running, and is unavailable on a harmonizer bypassed, during the emergency mute and while a file is being tried.

It follows one note at a time: a chord has no voice of its own, or a wrong one. The voice comes a moment after the attack, the time to recognize the note, a little longer for low notes. It recognizes notes above 50 Hz: with the reference pitch at 440 Hz, the lowest is G sharp 1, at 52 Hz, well under a guitar's low E; lower, and as long as no note is recognized, only the original sound plays, and at 100% of mix nothing is heard. A note outside the scale takes the interval of the scale note just under it.

## Playing in parallel

A parallel section splits the sound between several lanes, which play at the same time. Its lanes are at the second level of the tree, and their blocks at the third.

Ctrl+Shift+B opens the “Add a block in parallel” dialog. On a block at the first level, it creates a “Parallel” section with two lanes: the original block in the first, the new one in the second. On a lane or a block in a lane, it adds a lane after that one; on a section, a last lane. A section has eight lanes at most, and a lane does not contain a section.

Ctrl+D, Command-D on a Mac, duplicates in parallel: the copy of the selected block goes in a new lane beside its own, and takes the focus. On a block at the first level, the block and its copy form a “Parallel” section, each in its own lane. On a lane, the copy is the whole lane, with its blocks and its settings. A section is not duplicated in parallel: copy it, then paste it. Ctrl+Z undoes it all in one step.

Alt+Left and Alt+Right move a block to the end of the previous or next lane. A lane that is emptied disappears. A section left with one lane gives its blocks back to the chain, if neither the section nor that lane is bypassed or adjusted. All of this is undone in one step.

The settings of a lane:

- Lane volume: its level in the section's mix.
- Pan: at the center, both sides play at full volume; toward one side, the other goes down, until silence at 100 %. From the chain, Ctrl+Shift+Left and Ctrl+Shift+Right move it, Ctrl+Shift+Home puts it back at the center.
- Invert polarity: flips the lane's waveform.
- Mute this lane: silences it without removing it.
- Solo this lane: silences the other lanes of the section.
- Lane delay: shifts its sound in time against the other lanes.

The section's setting, “Compensate delay and polarity differences”, checked at the start, delays the fastest lanes and turns the inverted ones the right way up, as measured on their models, so that they do not cancel each other out. A model whose delay or polarity is not clear is left as it is. “Invert polarity” on a lane is added to this correction.

Ctrl+Shift+L gives the lanes of a section the same level: Namplivi says “Play”, listens to a few seconds of playing, then sets the volume of each lane to bring them all to their mean level, and says the volumes. Muted and bypassed lanes stay as they are. The command acts on the section that holds the selection; on a lane, Tab first reaches its button, “Match the lanes”. The sound must be playing. Escape stops the listening, and Ctrl+Z undoes the result in one step.

## The tuner

Ctrl+T, Command-T on a Mac, opens the tuner in a dialog; the tuner runs until the dialog closes, and the audio starts if it was stopped. The tuner always listens to the guitar before the chain. It hears a bass too, down to the low B of a five-string. By default you hear only the reference tone, without your guitar.

Play a string. The tuner says the nearest note and plays it for as long as the string rings: this is the reference note. Turn the tuning peg until your string sounds like it. The closer you get, the richer the sound: a note one octave up comes in as you get close, then another, two octaves up, once the string is in tune. When you hear all three, the string is in tune.

This explanation opens by itself the first time you open the tuner. F1 pressed twice in its dialog opens it again.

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

Namplivi comes with example chains to start from, in the `examples` subfolder of the chains folder. They play the example models. Namplivi puts them back at each start and never saves anything in this subfolder: Ctrl+S on an example, or the question about its changes, asks where to save your version, among your chains.

Ctrl+O opens the chain picker, with the focus on the list. It works like the model browser: folder, search, tree, list, details. The details of the selected chain give its blocks in order, with the lanes of the parallel sections, the models and impulse responses it plays, those that are not found, and the date the file was modified. The search also looks in these details: a model's name finds the chains that play it. Enter opens the selected chain, Escape leaves yours as it is. A damaged file is in the list with the reason; it does not open. “Open a file…” goes through the system's dialog. The “Preview” check box, unchecked at first, plays the selected chain in place of yours as soon as the arrow keys stop on it; Escape gives yours back. A chain that cannot play says why in its details.

File, Recent projects lists the nine chains last opened or saved, the latest first; a digit opens one. File, Next project and Previous project go through the chains of the open one's folder, in alphabetical order, and stop at its ends.

The file keeps the chain, its names and its settings, and a copy of its models and impulse responses: it opens on any computer, even if you move or erase these files. If a model or an impulse response cannot be found when you save, Namplivi saves the rest and names what is missing; it goes in at the next save once it is back. The file does not keep the audio configuration, which belongs to the computer. When a save changes the file, the previous version becomes a `.bak` file. If nothing is left of the saved chain, Ctrl+S asks where to save, so as not to replace it.

When a chain opens, a file still in its place is played from there; otherwise Namplivi puts the chain's copy in a folder of its own. If the chain holds no copy, Namplivi looks for the file beside the chain, then in your folder of models or of impulse responses, even under another name. It names what it does not find, with the blocks concerned; the rest of the chain opens. If a model does not declare its sample rate, Namplivi asks for your consent, even if the chain's author gave theirs; without it, the chain is not opened.

A damaged file is refused, and the open chain does not change. Earlier versions of Namplivi do not open the chains this version saves; this version opens theirs.

Before Ctrl+N, Ctrl+O or closing Namplivi, if the chain has unsaved changes, Namplivi asks whether to save them. In a track's tab, Ctrl+N and Ctrl+O ask nothing: Ctrl+Z undoes. During an update, Namplivi asks nothing: it sets the changes aside and gives them back at the next start.

At launch, Namplivi reopens the chain you had open when you closed it. If the sound was on, it starts again by itself; stopped with F5, it stays stopped; under the emergency mute, it comes back muted. If Namplivi stopped unexpectedly, it restores your chain with its unsaved changes and says so; the sound then waits for F5. With no chain to reopen, it opens the example chain Queen of Clean, as at the first launch.

## Block presets

A preset keeps the sound of one block: its settings, and its model or its impulse response. In the Block menu, “Save block as preset…” opens the system's save dialog, in the folder of the block's type and with the block's name: change them as you like; it asks before replacing a file. “Load preset…” (Ctrl+P) opens the same browser as the NAM models, on the presets of the selected block's type, then on the last folder a preset was loaded from. The details give each preset's type of block, and the model or the impulse response it loads; Preview lets you hear it in the chain. The preset you choose replaces the block's settings: the block keeps its name and stays active or bypassed. A preset of another type of block is refused. “Add from preset…” (Ctrl+Shift+A) opens the browser on the presets folder, whose subfolders are the types of block, and adds the preset you choose as a new active block, named after it, where Ctrl+B would add one. Ctrl+Z undoes a load or an addition in one step.

A preset does not contain its model or its impulse response, only where they are and their fingerprint. If one of them has moved or changed, the rest of the preset applies, and Namplivi says which file was set aside.

Namplivi comes with presets of its own. Those of the effects are in the Preset list of each block, first of its settings; saving a block as a preset keeps the one it is on.

Presets go to `Documents\Namplivi\Presets` (`~/Documents/Namplivi/Presets` on a Mac), one folder per type of block. In the File menu, Open a folder, Open the presets folder opens it, to rename, delete or copy presets.

## TONE3000

TONE3000 is a free website of models and impulse responses. It requires an account, also free. Ctrl+Shift+T opens Namplivi's TONE3000 window.

### Sign in

“Sign in to TONE3000” opens your browser; once you are signed in, it sends you back to Namplivi. If that does not work, “Sign in with a code” shows a code to type on TONE3000's sign-in page: “Copy the code” copies it, “Open the sign-in page” copies it and opens the page, with the code already filled in. Namplivi keeps the sign-in in the Windows Credential Manager, or on a Mac in your login keychain. TONE3000, Sign out of TONE3000 forgets it.

### Search

- Tabs, a list each: Search, Favorites, Trending, New, My downloads on TONE3000 or My tones, those you published there. Left and Right on the tabs, or Ctrl+Tab and Ctrl+Shift+Tab from anywhere in the window, go from one to the other.
- Type: NAM models, Impulse responses or All.
- Gear: check boxes for All, which checks or clears every other, Amp and cabinet, Amp head, Cabinet, Pedal, Outboard, Acoustic space, Experimental. Space checks, Enter reloads the list. No box checked counts as all.
- Architecture: A2, A1 or Custom.
- Filter, in Search, Favorites, My downloads and My tones: some words, then Enter.
- Sort by, in Search only: Relevance, Trending first, Newest or Most downloaded.
- Verified creators only: the tones of the creators TONE3000 verified.
- Calibrated models only, when searching for models: the tones with a model that says the level it was captured at.

The “Tones” list gives the results, and “Tone details” the details of the selected tone: creator, brands, tags, license, number of models, description. “Open the tone's page on TONE3000” opens its page in the browser. Ctrl+D adds the tone to your favorites or removes it.

### Download

From the list, the button after the tone details downloads the selected tone without opening it. “Download” takes the whole tone, “Download the missing models” only what is not on your disk, and “Download again” replaces everything, once you agree.

Enter opens a tone. Check the models you want with Space, then choose the download button, which says what it will take. A model already downloaded is marked “already downloaded”. An already downloaded model is replaced only if you agree. Escape cancels a download in progress, then goes back, then closes the window.

Models go to your models folder, impulse responses to your impulse responses folder, each tone in its own folder named “Creator - Title”.

### Listen and load

“Listen” plays the selected tone in place of the block selected in your chain. The chain does not change and nothing stays on your disk. The button becomes “Stop listening”; another tone chosen, or the window closed, stops it too.

“Load into the selected block” and “Add as a new block” put the tone into your chain, downloading it first if it is not on your disk, then close the window. From the list, these three buttons take the first model of the chosen architecture; in an opened tone, the model you are on.

### Delete a download

In My downloads on TONE3000, Delete, or the context menu, sends the files of the selected tone to the Recycle Bin, or to the Trash on a Mac. If your chain still uses them, Namplivi asks first, and names the blocks: they lose their file, and a convolution block is deleted. The tone stays in this list, which is your account's.

## The plugin in music software

On Windows, the installer puts the VST3 plugin in the Windows VST3 folder. On a Mac, the application installs the VST3 plugin in your VST3 folder each time it starts, if it is missing or differs from its own, and carries an Audio Unit version 3, which macOS finds in it: Logic and GarageBand load only the Audio Unit. Add the Namplivi effect to a track in your music software.

The plugin window has an “Edit in Namplivi” button. It starts the application if it is not open, and opens a tab in it for this track. The tab bears the track's name, followed by the name of the music software if it gives one; if the software does not name the track, the tab is called “Instance 1”, “Instance 2”. In this tab, you build the chain as in the local tab.

Ctrl+Tab and Ctrl+Shift+Tab move from one tab to the other, Ctrl+1 to Ctrl+9 go to a tab by its position. Ctrl+F4 closes a track's tab; the local tab does not close.

A track's tab has an “Input mode” setting, among the global settings: Average of both channels, Left only, Right only or Dual mono.

The music software starts the audio and manages the devices: F5 is not used in this tab, and F4 sets only your interface's maximum input level and the NAM model oversampling there. It can automate two of the plugin's settings, Input gain and Output volume. The chain is saved with the music software's project; in this tab, Ctrl+S saves a copy of it to a file.

In a track's tab, Ctrl+T opens the same tuner, which runs in the plugin: it listens to the track's input and plays its reference tone in the track. It stops when the dialog closes or the link to the application ends, and plays no reference tone in an offline export.

An instance that is linked to no application has no emergency mute: use the commands of your music software instead.

When its output goes over the maximum level, the plugin does not cut the sound: turn the track down in your music software, and the sound is intact. If the instance is linked to no application, the plugin says through your screen reader by how much the output is over, then says it again only when the overshoot is at least 1 dB worse; its window keeps it in the “Errors” field. Options, Announce clipping, in Namplivi silences this announcement too, at once in the instances already open. On a Mac, macOS asks once whether Namplivi may control VoiceOver: the Audio Unit needs it to speak. The VST3 plugin speaks in the name of your music software: from behind another application, you hear it only if that software has this permission.

The application and the plugin must be the same version. On Windows, the installer sets up both together; if your music software is using the plugin, the installer asks you to close it; on a Mac, the application brings its plugins up to date when it starts.

## Application settings

### Audio

F4 opens the audio configuration:

- ASIO driver, and the “Driver control panel…” button, which opens the driver's settings;
- Maximum input level in dBu, optional: see below;
- Sample rate in hertz; the chain always runs at 48 kHz and Namplivi converts the other sample rates;
- Requested period in samples;
- Input channel;
- Output device: the outputs of the ASIO driver, or a Windows device, which adds latency;
- Left output channel and Right output channel;
- the “Test sound” button, which plays a short sound on the left, then on the right, with the choices shown, applied or not;
- NAM model oversampling: see below;
- the “Refresh devices”, “Apply” and “Cancel” buttons.

Namplivi keeps this configuration for the next starts. If the driver disappears, for example when the interface is unplugged, Namplivi reopens it by itself when it comes back. It also remembers the sample rate, the period and the channels last used with each device, and sets them again when you choose that device again.

The maximum input level lets Namplivi drive a NAM model as it was when it was captured. Your interface's data sheet gives it for the instrument input, usually with the gain at its minimum; it holds for that position of the gain knob only. Namplivi then sets the level before each model that declares its own; when several NAM blocks follow one another, only the first is set this way, unless the one before passes on its real level. A NAM block followed by another one does so, in Raw or Normalized mode, when its model declares its output level and the next model its input level: it then plays at that real level instead of its mode's, and the next model is driven as in reality. Otherwise a block in Raw mode plays at the level it was recorded at. The last NAM block keeps its mode. This level is remembered for each interface, and the instances of the plugin use it too. If you do not know it, leave the field empty and set your level with your interface's gain knob.

NAM model oversampling computes the models at 2, 4 or 8 times the chain's rate. A strong distortion makes very high frequencies that the normal rate cannot hold: they come back lower, as wrong notes. The higher the number, the fewer remain, but the processor works about as many times more for each NAM block; if the sound breaks up, choose a lower number. Models of the LSTM type stay at the normal rate. The instances of the plugin use this setting too. By default, it is “No”.

Ctrl+I opens the “Audio and model status” window: the actual driver, sample rate and period, the total latency, the peak of the input, that of the output below clipping or above it, the load, the load of each block from the highest to the lowest, the errors and the model of the selected block. Escape closes it.

Ctrl+L opens the numeric meter of the selected NAM block. “Measure two seconds” measures the levels at Namplivi's input, at the model's input and at the block's output. In the local tab, the audio must be started; in a track's tab, your music software must be playing.

### Language

Namplivi speaks German, English, Spanish, French, Italian, Japanese and Brazilian Portuguese. On Windows, it takes the language of Windows, or English if Windows uses another one. On a Mac, it takes the first of the preferred languages set in macOS that it speaks, or English if it speaks none of them. The Options, Language submenu changes it at once, and Namplivi remembers your choice.

### Folders

Namplivi keeps your files in the Namplivi folder of your documents: chains in `Documents\Namplivi\Chains`, models in `Documents\Namplivi\Models`, impulse responses in `Documents\Namplivi\Impulse responses` and block presets in `Documents\Namplivi\Presets`; on a Mac, in the same folders under `~/Documents/Namplivi`. Downloads from TONE3000 go there too. For files kept elsewhere, choose another folder in the browser that loads them: it opens there next time. The File menu's Open a folder submenu opens, in the Explorer or the Finder, the Namplivi folder, then the chains, models, impulse responses and presets folders; a missing folder is made first.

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
- Maximum input level in dBu, optional, as on Windows;
- Output device: the one the sound goes to. Choosing the input sets it to the same device when that device plays; you can choose another one afterwards;
- Sample rate in hertz and Requested period in samples, as on Windows;
- Input channel, among the input device's channels;
- Left output channel and Right output channel, among the output device's channels;
- the “Test sound” button, which plays a short sound on the left, then on the right, with the choices shown, applied or not;
- NAM model oversampling, as on Windows;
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
