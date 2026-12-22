# Namplivi manual

Namplivi is a guitar pedalboard for your computer. Plug in your guitar, choose an amp, add your effects and play. You do everything from the keyboard, with your screen reader.

New to Namplivi? Start with [Getting started](#bien-demarrer), then read [Building your chain](#construire-votre-chaine). Keep the other chapters for the day you need them.

On a Mac? Read [Using Namplivi on a Mac](#utiliser-namplivi-sur-mac) first. The keys in this manual are the Windows ones.

Something wrong? Go to [Solving a problem](#resoudre-un-probleme).

## Getting started {#bien-demarrer}

### Check your equipment {#verifier-votre-materiel}

On Windows, you need:

- **A computer with 64-bit Windows 11.** Its processor must support AVX2 instructions. Almost all Intel processors released since 2013 and AMD processors since 2015 do, except some Celeron and Pentium models. Windows 10 has not been tried.
- **An audio interface.** This is the box you plug your guitar into. Use its instrument input if it has one.
- **An ASIO driver.** This is the software that connects the interface to the computer with little delay. It usually comes from the maker of the interface.
- **A screen reader.**

If you do not have an audio interface, or if yours has no ASIO driver, you can try FlexASIO or ASIO4ALL. Neither driver has been tried with Namplivi.

For a Mac, see [Check your Mac](#verifier-votre-mac).

### Install Namplivi on Windows {#installer-namplivi-sous-windows}

1. Download `namplivi_setup.exe` from the [Namplivi releases page](https://github.com/thyhellcat/namplivi/releases/latest).
2. Open the file. If Windows blocks it, choose **More info**, then **Run anyway**.
3. Follow the steps. You can add a shortcut to the desktop.

The installer sets up the application and the [plugin for your music software](#utiliser-le-plugin-dans-un-logiciel-de-musique). If your computer is missing a Microsoft component, the installer downloads it.

For a Mac, see [Install Namplivi on a Mac](#installer-namplivi-sur-mac).

### Play your first sound {#jouer-votre-premier-son}

1. Learn this shortcut first: **Ctrl+Shift+Space** mutes the sound at once, in case of feedback or a sound that is too loud.
2. Plug your guitar and your headphones or speakers into the audio interface. Turn the headphones or speakers down.
3. Open Namplivi. The __Audio configuration__ window opens, already filled in.
4. Check three settings: __ASIO driver__ is your interface, __Input channel__ is the jack your guitar is plugged into, and __Output device__ is where the sound goes.
5. Activate __Apply__. The sound starts.
6. A welcome message sums up the most useful commands. Press __Escape__ to close it.
7. Play, then slowly turn up your headphones or speakers.

An example chain, Queen of Clean, is already open. It has an amp with a clean sound and a reverb.

**F5** stops the sound, and starts it again. In the __Audio__ menu, this command is called __Start or stop audio__. If you closed the audio configuration without applying it, **F5** opens it again.

If you hear nothing, see [You hear nothing](#vous-n-entendez-rien).

### Mute the sound in an emergency {#couper-le-son-en-urgence}

Feedback, or an amp much louder than the one before, can really hurt your ears.

Press **Ctrl+Shift+Space**: the sound stops at once, even when another application is in front. The Namplivi plugins linked to the application go silent too.

To bring the sound back, wait two seconds, then press **Ctrl+Shift+Space** again. If you press it several times in a row, the sound stays muted. **F5** brings it back too.

If you close Namplivi while it is muted, it is still muted the next time you open it. Namplivi tells you so.

### Go further {#aller-plus-loin}

- [Set the input level](#regler-le-niveau-d-entree), so that the amp responds well to your playing.
- [Load a NAM model](#charger-un-modele-nam), to change amps.
- [Open a chain](#ouvrir-une-chaine), to hear the other examples.

## Getting to know the window {#decouvrir-la-fenetre}

You spend most of your time in the *chain*: the list of your amps and effects. The rest of the window is there to adjust them.

### Move from one area to another {#passer-d-une-zone-a-l-autre}

__Tab__ and **Shift+Tab** move from one area to another:

- **The chain.** Your amps and effects, in the order the sound goes through them.
- **The settings.** Those of the item selected in the chain. For a block, the [__Reset the settings__](#retablir-les-reglages) button comes last.
- **The Keyboard help button.** It opens [the help](#obtenir-de-l-aide).
- **The tabs.** The first one, the local tab, holds the chain you play in Namplivi. The others appear when you use [the plugin](#utiliser-le-plugin-dans-un-logiciel-de-musique).
- **The global settings.** They come just before the chain. From the chain, **Shift+Tab** takes you there.

From the chain, __Enter__ takes you to the settings of the selected block. __Escape__ takes you back to the chain.

### Explore the global settings {#parcourir-les-reglages-globaux}

The global settings apply to the whole chain. In __Tab__ order, they are:

- __Check the input level.__ Tells you whether your guitar comes in too loud or too quiet. See [Set the input level](#regler-le-niveau-d-entree).
- __Tuner.__ Opens [the tuner](#vous-accorder).
- __Audio and model status.__ Opens [the information about the sound](#lire-l-etat-audio).
- __NAM numeric meter.__ Measures [the levels of a NAM block](#mesurer-les-niveaux-d-un-bloc-nam).
- __Input mode.__ Only in a track's tab. See [Choose the input mode](#choisir-le-mode-d-entree).
- __General volume.__ Sets [the volume of the whole chain](#regler-le-volume-general).

### Find a command {#trouver-une-commande}

- **In the menu bar.** Press __Alt__. Every command is there, except those that turn off a block, switch tabs, close a tab and move the general volume.
- **In the context menu.** On an item of the chain, press the **Application** key or **Shift+F10**. It gives you the __Block__, __Edit__ and __Chain__ menus.
- **In the search palette.** Type a word to find a command without knowing which menu it is in.

An unavailable command cannot be used where you are. Its shortcut usually tells you why.

### Search with the palette {#chercher-avec-la-palette}

1. Press **Ctrl+Shift+P**, or choose __Search palette…__ in the __Help__ menu.
2. Type one or more words. Capital letters and accents do not matter.
3. Press __Down__ to go to the results.
4. Press __Enter__ to run the command, or **F1** to hear what it does.

The palette also finds a block or a setting. Start with one of these characters:

- `@` finds a block in the chain and selects it.
- `#` finds a setting of the selected block and takes you to it.
- `?` shows the help of a command without running it.

### Get help {#obtenir-de-l-aide}

- **On the item you are on.** Press **F1**, the __Keyboard help__ command. For a setting, you hear its limits, its unit and its keys. For a block, you hear its type and its shortcuts.
- **On all the commands.** Press **F1** twice, quickly. A window shows the same help, then the list of all the commands with their shortcuts. __Escape__ closes it.
- **In this manual.** Press **Ctrl+F1**, the __Manual__ command. It opens in your browser.
- **To go over the basics again.** Choose __Welcome message__ in the __Help__ menu.

**F1** and **Ctrl+F1** also work in most dialog boxes.

### Choose what Namplivi announces {#choisir-ce-que-namplivi-annonce}

In the __Options__ menu, open __Announcement level__ and choose a level:

- __Minimal.__ You hear the essentials: failures, sound problems, the emergency mute and the reason a command does not work. This is the default level.
- __Normal.__ You also hear when something succeeds: a model loaded, a chain opened or saved, an undo, the sound starting.

Namplivi also warns you when the sound *clips*, that is, when it is too loud and becomes distorted at the input or the output. To stop hearing this warning, uncheck __Announce clipping__ in the __Options__ menu. To fix the clipping, see [Correct clipping at the output](#corriger-une-saturation-en-sortie).

### Read announcements again in the Journal {#relire-les-annonces-dans-le-journal}

If you missed an announcement, open the Journal. It keeps the last 500 events since Namplivi was opened, even those that were not announced.

1. Press **Ctrl+J**, or choose __Journal__ in the __Help__ menu. You land on the most recent event.
2. Move through the list with the arrow keys.
3. Press __Enter__ to read the full text of an event, and to copy it.
4. Press __Escape__ to go back to where you were.

## Building your chain {#construire-votre-chaine}

You build your sound the way you build a pedalboard. Each *block* is an amp or an effect. The *chain* is all your blocks in a row. Your guitar goes into the first one, passes through each of them and comes out of the last.

The order changes the sound. A delay after a distorted amp repeats a distorted sound. A delay before that amp sends its echoes into the distortion.

In the chain, __Up__ and __Down__ move from one block to another. The block you are on is the selected block. The commands in this chapter apply to it.

### Choose a type of block {#choisir-un-type-de-bloc}

Namplivi has twelve types of blocks.

For the amp sound and the tone:

- __[NAM](#jouer-un-ampli-avec-un-bloc-nam).__ Reproduces a real amp or pedal from a file.
- __[Convolution](#convolution).__ Adds the sound of a cabinet or a room from a file.
- __[Equalizer](#egaliseur).__ Raises or lowers the lows, the mids and the highs.

For level and dynamics:

- __[Boost](#boost).__ Raises the level, for example to push an amp.
- __[Compressor](#compresseur).__ Brings loud and quiet notes closer together and makes them last longer.
- __[Noise gate](#noise-gate).__ Cuts the noise when you are not playing.

For space:

- __[Delay](#delay).__ Repeats what you play, like an echo.
- __[Reverb](#reverberation).__ Puts your guitar in a room or a hall.
- __[Stereo widener](#elargisseur-stereo).__ Spreads the sound between left and right.

For movement and pitch:

- __[Modulation](#modulation).__ Adds a chorus, a flanger, a phaser, a vibrato or a tremolo.
- __[Pitch shifter](#pitch-shifter).__ Transposes the sound down or up.
- __[Harmonizer](#harmoniseur).__ Adds a second voice in the key of the song.

### Add a block {#ajouter-un-bloc}

1. In the chain, select the block that the new one should follow.
2. Press **Ctrl+B**, or choose __Add a block…__ in the __Chain__ menu.
3. In __Type__, choose a type of block.
4. In __Preset__, choose a sound to start from. Keep __Custom settings__ to start from the default settings.
5. Give the block a name or keep the suggested one.
6. Activate __OK__.

The new block is selected. To put it at the start of the chain, press **Alt+Up** until it is the first one.

Two types need a file:

- __NAM.__ The model browser opens right away. Choose [a NAM model](#charger-un-modele-nam) there, for example an amp.
- __Convolution.__ A browser opens here too, to choose the file of the cabinet or the room.

When the sound is running, you hear each file at the place the block will have in the chain. Activate __Load__: the block is added with its file. It takes the name of the file, unless you changed the suggested name. __Escape__ closes the browser without adding a block.

To use a block you have already saved, see [Add a block from a preset](#ajouter-un-bloc-depuis-un-prereglage).

### Go to the settings of a block {#aller-aux-reglages-d-un-bloc}

1. Select the block and press __Enter__.
2. Change the settings. You hear the result as soon as a value changes.
3. Press __Escape__ to go back to the block.

All the ways to change a value are in [Adjusting a block](#regler-un-bloc).

### Turn off a block {#desactiver-un-bloc}

To compare your sound with and without an effect, select the block and press the **Space bar**. Its box becomes unchecked and the sound goes through it unchanged. Press it again to turn the block back on: it has kept its settings.

In the palette and the shortcut tables, this command is called __Bypass / enable__.

### Move a block {#deplacer-un-bloc}

**Alt+Up** moves the block before the previous one, **Alt+Down** after the next one. In the __Block__ menu, these commands are called __Move up__ and __Move down__.

### Rename a block {#renommer-un-bloc}

1. Select the block and press **F2**, the __Rename…__ command.
2. Type a name of 1 to 120 characters, then activate __OK__.

Two blocks in the chain cannot have the same name, unless they are in different [lanes](#jouer-plusieurs-sons-en-parallele). When you add or paste a block and its name is already taken, Namplivi adds a number to it.

### Copy a block {#copier-un-bloc}

1. Select the block. Press **Ctrl+C** to copy it or **Ctrl+X** to cut it.
2. Select the block it should follow.
3. Press **Ctrl+V** to paste it.

The copy keeps the settings and the model of the block. You can also paste it in another tab.

Paste the block before you open another chain, because Namplivi then forgets what you copied. To use a block in another chain, [save it as a preset](#enregistrer-un-bloc-comme-prereglage).

### Delete a block {#supprimer-un-bloc}

Press __Delete__, the shortcut for the __Delete__ command. **Ctrl+Z** brings the block back.

### Undo a change {#annuler-une-modification}

**Ctrl+Z** undoes and **Ctrl+Y** redoes. Press **Ctrl+Z** several times to go further back.

You can undo changes to the chain as well as changes to the settings. When you hold down a key to run through a value, the whole movement is undone in one step. Each tab keeps its own steps.

## Adjusting a block {#regler-un-bloc}

All blocks are adjusted in the same way. In almost every effect, the first setting is the __Preset__ list, with sounds that are ready to play.

### Change a value {#changer-une-valeur}

For a number:

- __Up__ and __Down__ change it by a small step.
- __Page Up__ and __Page Down__ change it by a large step.
- You can also type a value, then press __Enter__ or __Tab__. The unit is optional. __Escape__ discards what you typed.

For a list, press __Up__ or __Down__. **Alt+Down** opens it.

For a check box, press the **Space bar**.

To hear the limits of a setting, press **F1**. Namplivi also gives its steps and its unit.

### Understand the units {#lire-les-unites}

- **Decibels (dB).** Measure a level. At 0 dB, nothing changes. A positive value turns the sound up, a negative value turns it down.
- **Decibels full scale (dBFS).** Measure a level against the highest possible one, which is 0. The more negative the value, the quieter the sound. The thresholds of the compressor and the noise gate use them.
- **Milliseconds (ms).** Measure a length of time. 1000 ms is one second.
- **Hertz (Hz).** Measure a frequency, that is, how low or high a sound is. In a modulation, they measure a speed: 1 Hz is one back-and-forth per second.
- **Beats per minute.** Measure a tempo, in the delay.
- **Percent (%).** Measures a share, such as how much of an effect is in the sound.

### Balance an effect with Mix {#doser-un-effet-avec-melange}

Many blocks have a __Mix__ setting. At 0%, you hear only the original sound. At 100%, you hear only the effect.

In most blocks, both sounds play at full level at 50%. Below that, the effect gets quieter. Above it, the original sound does. The [modulation](#modulation) is an exception: one goes down as the other goes up.

### Understand an unavailable setting {#comprendre-un-reglage-grise}

An unavailable setting has no use in the mode you chose. __Tab__ skips it. Its value is kept for when you change modes. For example, the time of a delay is unavailable when its echoes follow the tempo.

### Reset the settings {#retablir-les-reglages}

To start again from settings you know, select the block and choose __Reset the settings__ in the __Block__ menu. The button of the same name comes right after the last setting of the block.

The result depends on the __Preset__ list:

- **The list is on Custom settings, or the block does not have this list.** The settings go back to their default values. In an equalizer, for example, each zone goes back to 0 dB. __Type__ goes back too: a modulation becomes a chorus again.
- **The list is on a preset.** The block keeps the values of that preset. The settings that the preset does not include go back to their default values.

The list changes to __Custom settings__ as soon as you change a value of the preset. To get that preset back, choose it again in the list. To get back a preset you saved yourself, [load it again](#charger-un-prereglage-dans-un-bloc).

The block keeps its name, its model or its impulse response, and it stays on or off. A NAM block that has a model also keeps its __NAM output mode__. **Ctrl+Z** brings your settings back.

For a harmonizer, Namplivi may first ask you a question: see [Reset the settings of the harmonizer](#retablir-les-reglages-de-l-harmoniseur).

### Use the compact settings {#utiliser-les-reglages-compacts}

The compact settings replace all the fields of a block with a single control. You move from one setting to another with the arrow keys, without __Tab__.

To switch views, press **Ctrl+E**, or check __Compact settings__ in the __Options__ menu. This choice applies to the whole application.

1. Select a block and press __Tab__ to go to the control.
2. Choose a setting with __Left__ and __Right__. Settings that have no use in the mode you chose do not appear.
3. Change its value:
   - __Up__ and __Down__ change it by a small step. In a list, they change the choice. For a check box, __Up__ checks it and __Down__ unchecks it.
   - __Page Up__ and __Page Down__ change it by a large step.
   - __Home__ and __End__ set it to its limits.
   - To type a number, just start typing it, or press __Enter__.
4. Press __Escape__ to go back to the block.

From this control, __Tab__ takes you to the [__Reset the settings__](#retablir-les-reglages) button.

## Playing an amp with a NAM block {#jouer-un-ampli-avec-un-bloc-nam}

NAM stands for Neural Amp Modeler. A *NAM model* is a `.nam` file that reproduces the sound of a real amp or pedal. Someone recorded the gear with its knobs in a given position, and the model plays that position back.

Some models contain only the amp. Others also contain its *cabinet*, that is, its speaker. A distorted amp without a cabinet sounds harsh and buzzy: [add a cabinet to it](#ajouter-un-baffle).

### Try the supplied models {#essayer-les-modeles-fournis}

Namplivi comes with seven models:

- Fender Deluxe Reverb
- Marshall JCM800 Clean
- Peavey 5150
- RiffSmith Clean
- RiffSmith Distorted
- RiffSmith Bass Clean
- RiffSmith Bass Distorted

To move from one to another, go to the settings of a block that plays one of them and change __Model__. Each choice loads the model at once. You can compare the models of any folder in the same way.

They are in `Documents\Namplivi\Models\examples`. Each time it starts, Namplivi puts back those you changed or deleted.

### Load a NAM model {#charger-un-modele-nam}

When you [add a NAM block](#ajouter-un-bloc), the model browser opens by itself. To change the model of a block that is already in the chain:

1. Select the NAM block.
2. Press **Ctrl+M**, or choose __Choose the block's NAM model…__ in the __Block__ menu. The model browser opens on the list.
3. Move through the models with the arrow keys. You hear each one in place of the block's own.
4. Press __Enter__, or activate __Load__. __Escape__ closes without changing anything.

To find more models, [download some from TONE3000](#telecharger-des-sons-sur-tone3000).

### Find a model in your folders {#trouver-un-modele-dans-vos-dossiers}

The browser shows the models of a folder and its subfolders. It opens again on the last folder you used.

- **Search by word.** Press **Ctrl+F**, then type words from the name, the folder or the details of the model. __Down__ takes you back to the list.
- **Change folders.** Press **Ctrl+L**, type the path of the folder, then press __Enter__. You can also activate __Choose a folder…__, or go through __Folder tree__, just before the list, and press __Enter__ on the right folder. Leaving the tree with __Tab__ does the same, except for a whole drive.
- **Read the folder again.** If you have just added files to it, press **Ctrl+R** or activate __Refresh__.
- **Open a single file.** Activate __Open a file…__.

__Model details__ shows what its author wrote: the name, the type of gear, the levels. __Unknown__ means that the file does not say.

### Listen to a model before loading it {#ecouter-un-modele-avant-de-le-charger}

- __Preview.__ Plays the selected model as soon as you stop on it. It is checked by default.
- __Listen alone.__ During the preview, plays the block without the rest of the chain. You hear the amp without your effects.

Namplivi remembers both choices. Nothing changes in your chain until you load the model.

### Choose the size of a model {#choisir-la-taille-d-un-modele}

Some files contain a model in several sizes. The __Model size to load__ list then appears. By default, the fullest one is chosen. A lighter size takes less computing power and does not sound quite as good. Use it if [the sound crackles](#le-son-craque).

### Load a model that does not say its sample rate {#charger-un-modele-qui-ne-dit-pas-sa-frequence}

A model is made for one sample rate, that is, a number of measurements of the sound per second. Namplivi plays at 48,000 Hz.

- **The model gives another sample rate.** Namplivi refuses it: its tone would be wrong.
- **The model gives none.** Namplivi asks if you agree and remembers it for that file. Most of the time, you can accept. If the sound seems too dark or too shrill, try another model.

If you were adding a NAM block, a refused model adds no block.

### Adjust a NAM block {#regler-un-bloc-nam}

- __Input gain.__ Pushes your guitar into the amp, from -60 to 24 dB. The higher it is, the more the amp distorts.
- __Output volume.__ Sets the level of the block, from -40 to 40 dB, without changing its distortion.
- __Bass__, __Middle__ and __Treble.__ Change the tone, from 0 to 10. At 5, they leave the sound as it is.
- __Model.__ Loads another model from the same folder. This setting appears when the block has a model.
- __NAM output mode.__ See [Choose between Raw and Normalized](#choisir-entre-brut-et-normalise).
- __Input / model mix.__ Adds the sound that enters the block to that of the model. At 100%, the default value, you hear only the model. Lower it to keep some of the direct sound, as is often done with a bass.

### Choose between Raw and Normalized {#choisir-entre-brut-et-normalise}

Models were not all recorded at the same level. __NAM output mode__ gives you the choice:

- __Normalized.__ Brings all models to about the same volume. You can compare amps without the loudest one seeming the best.
- __Raw.__ Plays the model at the level of the recording.

When you load a model, Namplivi chooses __Raw__ for a pedal and __Normalized__ for everything else. If you change this setting, the block keeps your choice for the next models.

__Normalized__ is unavailable when the block has no model, or when Namplivi cannot measure the volume of the model.

### Put a pedal in front of an amp {#placer-une-pedale-devant-un-ampli}

1. [Add a NAM block](#ajouter-un-bloc) before the one with the amp. The model browser opens.
2. Load a pedal model.
3. Make sure that __NAM output mode__ is on __Raw__. Not all files say that they contain a pedal.

In __Raw__, the pedal pushes the amp the way its author set it. For even more faithful levels, see [Enter the maximum level of your interface](#indiquer-le-niveau-maximal-de-votre-interface).

### Add a cabinet {#ajouter-un-baffle}

An *impulse response* is a WAV file that contains the sonic fingerprint of a cabinet, a room or a piece of gear. It is often called an IR. A NAM block can play one right after its model.

1. Select the NAM block.
2. Press **Ctrl+R**, or choose __Choose an impulse response…__ in the __Block__ menu.
3. Move through the list. This window works like [the model browser](#trouver-un-modele-dans-vos-dossiers). Here, __Listen alone__ plays the response with the model of the block.
4. Activate __Load__.

If you have no cabinets, [download some from TONE3000](#telecharger-des-sons-sur-tone3000), with the type __Impulse responses__.

Press **Ctrl+R** again to change cabinets. **Ctrl+Shift+I**, the __Remove the impulse response__ command, gives you back the amp alone.

Do not add a cabinet to a model that already contains one. The type of gear, in the model details, often tells you.

To adjust the cabinet separately, or to use one for several amps, add a [__Convolution__](#convolution) block instead.

### Use your own impulse responses {#utiliser-vos-propres-reponses-impulsionnelles}

Namplivi accepts mono or stereo WAV files, from 8 to 192 kHz, in 16, 24 or 32 bits. A file must be no larger than 32 MB and no longer than 20 seconds, not counting the silence at the end.

Put them in `Documents\Namplivi\Impulse responses` to find them easily.

## Adding effects {#ajouter-des-effets}

For each effect, start from a preset close to what you have in mind, then adjust it. The __Preset__ list shows __Custom settings__ as soon as you change a value of the preset.

Effects can go in any order you like. Here is a common starting point:

1. Noise gate, compressor, pitch shifter
2. Boost or pedal
3. Amp and cabinet
4. Equalizer, modulation, delay, reverb

### Boost {#boost}

The boost raises the level, for example for a solo. Before an amp, it makes the amp distort more. After it, it mostly raises the volume.

To add one, press **Ctrl+Shift+O** or choose __Add a boost…__ in the __Chain__ menu.

#### Boost presets {#prereglages-du-boost}

- __Clean boost.__ Raises the whole sound by 5 dB.
- __Treble booster.__ Lowers the lows and raises the highs by 9 dB.
- __Middle push.__ Raises the mids by 7 dB and lowers the lows and the highs a little.

#### Boost settings {#reglages-du-boost}

- __Type.__ Changes the character of the boost. __Clean__ only raises the level. __Treble__ cuts the lows. __Middle__ strengthens the mids. These last two distort gently.
- __Input gain.__ Turns the sound up or down, from -60 to 24 dB. A new boost starts at 6 dB.

#### Replace a boost with a pedal model {#remplacer-un-boost-par-le-modele-d-une-pedale}

To play a real pedal in place of the boost, select it, press **Ctrl+M** and load a model. The boost becomes a [NAM block](#regler-un-bloc-nam) and keeps its gain. **Ctrl+Z** brings the boost back.

### Compressor {#compresseur}

The compressor turns down loud notes to bring them closer to quiet ones. Your playing becomes more even and the notes last longer. It often goes at the start of the chain, before the amp.

To add one, press **Ctrl+Shift+C** or choose __Add a compressor…__ in the __Chain__ menu.

#### Compressor presets {#prereglages-du-compresseur}

To smooth your playing:

- __Light.__ Softens a clean sound without being noticed.
- __Even rhythm.__ Evens out a rhythm part and lets the pick attack through.
- __Steady bass.__ Holds a bass line at a constant level.

To transform your playing:

- __Sustain.__ Makes the notes last.
- __Long sustain.__ Makes them last even longer, much as a pedal does.
- __Squash.__ Flattens the attack hard, as in funk or country.
- __Limiter.__ Holds back only the loudest peaks.

A preset also chooses the type: __Pedal__ for __Even rhythm__ and __Long sustain__, __Studio__ for the others.

#### Choose the type of compressor {#choisir-le-type-de-compresseur}

- __Pedal.__ Four simple settings. This is the default type.
- __Studio.__ All the settings of a studio compressor.

The settings shown change with __Type__. Each type keeps its values when you switch to the other.

#### Settings of the Pedal type {#reglages-du-type-pedale}

- __Sustain.__ Sets how much the sound is compressed, from 0 to 10. The higher it is, the longer the notes last.
- __Attack.__ __Fast__ holds back the start of the notes. __Slow__ lets the pick attack through.
- __Mix.__ Balances the original sound and the compressed sound.
- __Level.__ Turns the result up or down by up to 24 dB. Raise it if the effect makes the guitar too quiet.

#### Settings of the Studio type {#reglages-du-type-studio}

- __Threshold.__ The level above which the compressor acts, from -60 to 0 dBFS. The lower it is, the more often the compressor acts.
- __Ratio.__ The strength of the compression, from 1 to 20. At 4, a sound that goes over the threshold by 4 dB goes over it by only 1 dB. At 1, nothing changes.
- __Attack.__ The time the compressor takes to react, from 0.1 to 100 ms. A longer value lets the pick attack through.
- __Release.__ The time it takes to stop, from 10 to 2000 ms. With a very short value, you may hear the volume come back up between notes.
- __Output gain.__ Turns the result up or down by up to 24 dB, to make up for the lost level.
- __Mix.__ Balances the original sound and the compressed sound. The presets leave it alone.

### Noise gate {#noise-gate}

The noise gate silences hiss and hum when you pause, and opens as soon as you play. It is best at the start of the chain: a distorted amp brings up the noise, which is then harder to tell from your notes.

To add one, press **Ctrl+Shift+G** or choose __Add a noise gate…__ in the __Chain__ menu.

#### Noise gate presets {#prereglages-du-noise-gate}

- __Gentle gate.__ Closes slowly and lowers the noise without removing it. It suits a clean sound.
- __Tight gate.__ Closes fast and cuts almost everything, for sharp stops with a distorted sound.

#### Noise gate settings {#reglages-du-noise-gate}

- __Threshold.__ The level above which the sound gets through, from -100 to 0 dBFS. Raise it until the noise disappears. If the ends of your notes are cut off, lower it.
- __Hold.__ Keeps the gate open for a moment after the note, from 0 to 200 ms.
- __Release.__ The time the sound then takes to fade out, from 5 to 500 ms.
- __Range.__ How much the noise is lowered, from 20 to 80 dB. At 80 dB, it is practically gone.

### Equalizer {#egaliseur}

The equalizer corrects the tone: it can remove excess lows, add clarity or bring out a solo. After the amp, it changes the final sound. Before the amp, it changes the way the amp distorts.

To add one, press **Ctrl+Shift+E** or choose __Add an equalizer…__ in the __Chain__ menu.

#### Equalizer presets {#prereglages-de-l-egaliseur}

- __More presence.__ Raises the highs and lowers the bottom of the sound a little.
- __Tighter bass.__ Removes some lows and adds a touch of mids.
- __Solo middles.__ Brings the guitar out among the other instruments.

#### Equalizer settings {#reglages-de-l-egaliseur}

The equalizer divides the sound into six zones, from low to high: a low shelf, bands 2 to 5 and a high shelf. The low shelf acts on everything below its frequency, the high shelf on everything above its own. A band acts around its frequency.

- **Frequency.** Places the zone, from 20 to 20000 Hz. By default, the zones are at 100, 250, 650, 1600, 3500 and 8000 Hz.
- **Gain.** Raises or lowers the zone by up to 15 dB. At 0 dB, the default value, it changes nothing.
- __Width.__ For the four bands only, from 0.1 to 10. A low value affects a wide zone, a high value a narrow one.

Each field names its zone. For band 2, they are __Frequency, band 2__, __Gain, band 250 Hz__ and __Width, band 250 Hz__. The last two names follow the frequency you choose.

#### Find an unpleasant frequency {#trouver-une-frequence-genante}

1. First turn down your headphones or speakers.
2. Turn up the gain of a band by a lot.
3. Play while you move its frequency, until the problem stands out.
4. Lower the gain of that band below 0 dB.

### Modulation {#modulation}

Modulation sets the sound in motion. A single block brings together eight effects: two choruses, a flanger, a phaser, a vibrato and three tremolos.

To add one, press **Ctrl+Shift+M** or choose __Add a modulation…__ in the __Chain__ menu.

#### Modulation presets {#prereglages-de-la-modulation}

- __Slow chorus.__ Gently thickens a clean sound.
- __Slow phaser.__ Makes the tone swirl little by little.
- __Amp tremolo.__ Makes the volume pulse, as on some old amps.

#### Choose the modulation effect {#choisir-l-effet-de-modulation}

In __Type__, choose an effect:

- __Chorus.__ Adds a slightly detuned copy of the sound, as if two guitars were playing together.
- __Three-voice chorus.__ The same idea, with a wider and denser sound.
- __Flanger.__ Sweeps the sound with a metallic whoosh.
- __Phaser.__ Sweeps the sound with a softer, swirling effect.
- __Vibrato.__ Makes the pitch of the notes waver.
- __Optical tremolo.__ Makes the volume rise and fall.
- __Bias tremolo.__ Also makes the volume rise and fall, like a tube amp that distorts slightly.
- __Harmonic tremolo.__ Makes the lows and the highs rise and fall in opposite directions.

Both choruses are always in stereo.

#### Settings shared by all modulations {#reglages-communs-a-toutes-les-modulations}

- __Rate.__ The speed of the movement, from 0.05 to 10 Hz.
- __Depth.__ The size of the movement, from 0 to 100%.
- __Age.__ Imitates the wear of old gear, from 0 to 100%. The higher it is, the more uneven the movement becomes. The choruses, the flanger and the vibrato also become darker and noisier. At 0%, the effect is clean.

#### Settings for certain modulations {#reglages-propres-a-certaines-modulations}

A setting that the chosen effect does not use is unavailable.

- __Mix.__ Balances the original sound and the effect, for the choruses, the flanger and the phaser. At 50%, the movement of the flanger and the phaser is at its strongest.
- __Feedback.__ Sends the sound back into the effect, from -95 to 95%, for the flanger and the phaser. The further you go from 0, the more the effect resonates. A negative value gives a different color.
- __Manual.__ The range the flanger sweeps, from 0.2 to 10 ms. A short value sounds high and metallic, a long value lower and more hollow.
- __Stages.__ The thickness of the phaser: __4 stages__, __6 stages__, __8 stages__ or __12 stages__.
- __Width.__ Spreads the voices of the choruses between left and right. At 0%, they stay in the center. The presets leave it alone.
- __Drive.__ Pushes the sound into the effect to make it distort, at about the same volume. It works on every type except __Optical tremolo__ and __Harmonic tremolo__.
- __Compander.__ Makes the effect breathe with your playing, for the choruses, the flanger and the vibrato. The higher it is, the more the background noise of the effect rises and falls with your notes.

### Delay {#delay}

The delay repeats what you play: a single short echo to thicken the sound, a rhythm in time with the song or long washes behind a solo. It is best after the amp, so that the echoes stay clear.

To add one, press **Ctrl+Shift+D** or choose __Add a delay…__ in the __Chain__ menu.

#### Delay presets {#prereglages-du-delay}

Free echoes:

- __Slapback.__ A short, almost single echo, right after the note. It thickens the sound, as often heard in rockabilly and country.
- __Tape echo.__ Darkened repeats, with the mids up front.
- __Old tape echo.__ The same idea, darker and more spaced out.
- __Analog.__ The darkest repeats on the list. They blend in behind the guitar.
- __Ambient.__ Many long echoes, spread in stereo, for washes of sound.
- __Discreet solo delay.__ A few echoes in the background, to make a solo bigger without crowding it.

Echoes in time with the tempo. After choosing one, set [the tempo of your song](#caler-les-echos-sur-le-tempo):

- __Quarter notes.__ One echo on every beat.
- __Dotted eighths.__ One echo every three sixteenth notes. Play steady eighth notes: the echoes fall between your notes.
- __Wide dotted eighths.__ The same rhythm, from side to side.
- __Ping-pong eighths.__ One echo on every eighth note, from side to side.

A preset does not change the tempo, the fine stereo settings or those of the NAM model for the echoes.

#### Set the time and the number of echoes {#regler-la-duree-et-le-nombre-des-echos}

- __Time.__ The time between a note and its echo, from 1 to 2000 ms. Around 100 ms, the echo follows the note very closely. From 300 ms, you hear it clearly apart. A new delay starts at 400 ms.
- __Feedback.__ The part of each echo that goes back in to make another one, from 0 to 95%. At 0%, you hear a single echo. The higher it is, the longer the repeats last. The default value is 25%.
- __Mix.__ Balances the guitar and the echoes. The default value, 25%, keeps the guitar in front.

#### Match the echoes to the tempo {#caler-les-echos-sur-le-tempo}

1. Check __Sync to tempo__. __Time__ becomes unavailable.
2. In __Note value__, choose a rhythm, from the whole note to the thirty-second note. Dotted values and triplets are also in the list.
3. In __Tempo__, type the tempo of the song, from 20 to 300 beats per minute.

In music software, the delay follows the tempo of the software. The __Tempo__ setting is used only when the software does not give one.

The time of an echo never goes over 2 seconds. At a tempo of 60, a whole note would last 4 seconds, so it is shortened.

#### Place the echoes in stereo {#placer-les-echos-en-stereo}

__Mode__ sets how the echoes fill the left and the right:

- __Normal.__ The echoes stay where the original sound is.
- __Ping-pong.__ The echoes go from side to side, starting on the left.
- __Offset.__ Each echo comes a little earlier on one side than on the other. The left is ahead.

Other settings refine the mode you chose:

- __Width.__ Moves the echoes apart toward the two sides, in __Ping-pong__ and __Offset__. At 100%, they go all the way out. At 0%, they meet in the center.
- __First echo on the right.__ Makes the echoes start from the right, in __Ping-pong__.
- __Spread.__ How far one side is behind the other on the first echo, from 0 to 1000 ms, in __Offset__. It grows with each repeat. A small value, such as the default 20 ms, widens the echo. A large value splits it in two.
- __Right side ahead.__ Makes the echo on the right come first, in __Offset__.

#### Change the tone of the echoes {#changer-le-timbre-des-echos}

These settings act only on the echoes. Their effect builds up with each repeat: the third echo is changed more than the first.

Start with these two. They are often enough to blend the echoes in behind the guitar:

- __Repeats high cut.__ Removes the highs above the frequency you choose, from 1000 to 20000 Hz. Try 4000 Hz for dark echoes. At 20000 Hz, it is off.
- __Repeats low cut.__ Removes the lows below the frequency you choose, from 20 to 1000 Hz. Try 150 Hz if the echoes muddy the sound. At 20 Hz, it is off.

To go further, you can raise or lower three zones by up to 12 dB. At 0 dB, a zone changes nothing.

- **The lows.** __Low shelf gain__ acts below __Low shelf frequency__, from 50 to 500 Hz.
- **The mids.** __Middle band gain__ acts around __Middle band frequency__, from 200 to 5000 Hz. __Middle band width (Q)__ goes from 0.3 to 4: a low value affects a wide zone, a high value a narrow one.
- **The highs.** __High shelf gain__ acts above __High shelf frequency__, from 1000 to 10000 Hz.

Be careful if __Feedback__ is already high: a zone you raise gains level with each repeat, and the echoes may never die out. If that happens, lower __Feedback__ or the gain of that zone.

#### Send the echoes through a NAM model {#faire-passer-les-echos-dans-un-modele-nam}

The echoes can go through an amp or pedal model. They distort a little more with each repeat. Your guitar does not go through it.

1. Select the delay and press **Ctrl+M**.
2. Select a model, then activate __Load__.

Two settings then become available, from -24 to 24 dB. The “loop model” is the one you have just loaded in the delay.

- __Loop model drive.__ Pushes the echoes into the model. The higher it is, the more they distort.
- __Loop model level.__ Turns the echoes up or down as they leave the model.

To go back to echoes without a model, choose __Remove the delay's loop model__ in the __Block__ menu.

### Reverb {#reverberation}

Reverb gives your guitar space, from a small room to an immense wash. It often goes last.

To add one, press **Ctrl+Shift+R** or choose __Add a reverb…__ in the __Chain__ menu.

#### Reverb presets {#prereglages-de-la-reverberation}

For a subtle background:

- __Small room.__ A short, natural room.
- __Amp spring.__ A brief spring, like the one in many amps.
- __Short plate.__ A brief reverb, for rhythm playing.

For a space that stands out more:

- __Surf spring.__ A very strong spring, as in surf music.
- __Large plate.__ A long, dense reverb.
- __Hall.__ A concert hall.
- __Ambient wash.__ A very long reverb, as loud as the guitar.

#### Reverb settings {#reglages-de-la-reverberation}

- __Type.__ The space or the gear it imitates: __Digital__, __Room__, __Plate__, __Spring__ or __Hall__.
- __Decay.__ How long it lasts, from 0 to 100%. For a very long reverb, use the __Digital__ or __Plate__ type.
- __High-frequency damping.__ How fast the highs die out, from 0 to 100%. The higher it is, the darker the reverb becomes.
- __Mix.__ Balances the guitar and the reverb. The default value is 25%.
- __Width.__ Spreads the reverb between left and right. At 0%, it stays in the center. Your guitar does not move.

### Convolution {#convolution}

A Convolution block plays an [impulse response](#ajouter-un-baffle), the sonic fingerprint of a cabinet, a room or a piece of gear. Use it to place and adjust a cabinet separately, or to get the acoustics of a real place. It is the only effect without presets.

#### Add a convolution {#ajouter-une-convolution}

1. Select the block it should follow. For a cabinet, that is the amp.
2. Choose __Add a convolution…__ in the __Chain__ menu.
3. Select a file, then activate __Load__. The block takes the name of the file.

In this window, __Listen alone__ plays the response behind the amp that comes before it, without the rest of the chain. With no amp before it, this check box is unavailable and you hear the whole chain.

To change files, select the block and press **Ctrl+R**.

#### Convolution settings {#reglages-de-la-convolution}

- __Level.__ Turns the impulse response up or down by up to 24 dB. The original sound does not change.
- __Mix.__ Balances the original sound and the response. For a cabinet, Namplivi starts at 100%: keep this value, otherwise you also hear the amp without a cabinet. For a room, it starts at 25%.

### Stereo widener {#elargisseur-stereo}

The widener spreads a mono sound between left and right, and keeps the lows in the center. It usually goes at the end of the chain. A sound that is already in stereo keeps its two sides.

To add one, choose __Add a stereo widener…__ in the __Chain__ menu.

#### Widener presets {#prereglages-de-l-elargisseur}

- __Slight widening.__ Opens up the sound a little.
- __Headphone widening.__ Opens it up a lot, for playing with headphones.

#### Widener settings {#reglages-de-l-elargisseur}

- __Width.__ How far the sound spreads, from 0 to 100%. At 0%, it does not change.
- __Split frequency.__ The limit between the lows, which stay in the center, and the rest, which spreads. It goes from 32.5 to 520 Hz.

### Pitch shifter {#pitch-shifter}

The pitch shifter changes the pitch of everything you play, chords included. With it, you can play a half step lower without retuning, or double your guitar at the octave. It usually goes at the start of the chain.

To add one, choose __Add a pitch shifter…__ in the __Chain__ menu. Without a preset, it transposes nothing until you change __Transposition__.

#### Pitch shifter presets {#prereglages-du-pitch-shifter}

These presets transpose the guitar. You no longer hear the original sound:

- __Half step down__
- __Whole step down__
- __Octave below__
- __Octave above__

These presets keep your guitar and add a second, quieter sound:

- __Octave doubling__
- __Low octave doubling__, like an octave pedal
- __Fifth doubling__
- __Fourth doubling__
- __Major third doubling__
- __Minor third doubling__

These doublings always keep the same interval. A third is therefore right on only some notes of the scale. For a voice that follows the key, use the [harmonizer](#harmoniseur).

#### Pitch shifter settings {#reglages-du-pitch-shifter}

- __Transposition.__ The change of pitch, from -24 to 24 semitones. Twelve semitones make an octave. __Page Up__ and __Page Down__ change it by an octave. You can type a fraction of a semitone, such as 0.1.
- __Analysis window.__ The length of sound the block examines: 20, 30, 40 or 60 ms. A long value follows low notes better, but delays the sound more.
- __Mix.__ Balances the guitar and the transposed sound.
- __Align the attack for playback.__ To play live, leave this box unchecked: the delay is shorter. To record in music software, check it: the note falls in time when you play the recording back. By default, it is unchecked in Namplivi and checked in music software.

### Harmonizer {#harmoniseur}

The harmonizer adds a second voice to your solos, like two guitars playing in thirds. You tell it the scale of the song, and it chooses the right harmony for each note.

To add one, choose __Add a harmonizer…__ in the __Chain__ menu.

#### Tell the harmonizer the key {#indiquer-la-tonalite-a-l-harmoniseur}

1. In __Tonic__, choose the note the key is named after: __E__ for a song in E minor. The list has only sharps: for B flat, choose __A sharp__. You can also [play that note](#regler-la-tonique-en-jouant-une-note).
2. In __Scale__, choose the scale of the song:
   - __Major.__ For a song in a major key.
   - __Natural minor.__ For most songs in a minor key. This is the default scale.
   - __Dorian.__ A minor scale whose sixth note is a half step higher. In E, C becomes C sharp.
   - __Harmonic minor.__ A minor scale whose seventh note is a half step higher. In E, D becomes D sharp.

In E natural minor, with a third above, an E comes with a G and a G comes with a B.

#### Set the tonic by playing a note {#regler-la-tonique-en-jouant-une-note}

1. Select the harmonizer. Start the sound with **F5** if it is stopped.
2. Choose __Set the tonic by playing a note__ in the __Block__ menu.
3. When you hear “Play a note”, play a single note and let it ring.

Namplivi says the tonic it took, for example “Tonic: A”. The scale does not change: choose it in the list. **Ctrl+Z** brings back the previous tonic.

__Escape__ stops the listening without changing anything. If Namplivi recognizes no note within ten seconds, it says so and the tonic stays the same.

In [a track's tab](#utiliser-le-plugin-dans-un-logiciel-de-musique), start playback or turn on monitoring for the track instead of pressing **F5**.

The command is unavailable when the sound is stopped and during an [emergency mute](#couper-le-son-en-urgence). It is also unavailable when the harmonizer is off, or when the lane or section that contains it is off.

#### Harmonizer presets {#prereglages-de-l-harmoniseur}

- __Third above__ and __Third below.__ The classic twin-guitar harmony.
- __Quiet third above.__ The same, in the background behind the guitar.
- __Sixth above__ and __Sixth below.__ A wider harmony.
- __Fifth above.__ The interval of a power chord.
- __Fourth below.__ The same note as the fifth, an octave lower.

A preset changes only the interval, the direction and the mix. It leaves the other settings alone.

#### Harmonizer settings {#reglages-de-l-harmoniseur}

To choose the voice:

- __Interval.__ The distance between your note and the voice: __Third__, __Fourth__, __Fifth__ or __Sixth__.
- __Direction.__ Puts the voice __Above__ or __Below__.
- __Mix.__ Balances the guitar and the voice. At 100%, you hear only the voice.
- __Lowest note.__ Notes lower than this one get no voice. This lets you play a riff without harmony on the low strings, then a harmonized solo. The list goes from **G sharp 1** to **E 6**. The low E of a guitar is **E 2**. By default, the list is on **G sharp 1**: every note recognized gets a voice. If __Mix__ is at 100%, you hear nothing below the note you choose.

To tune it to your guitar:

- __Just intervals.__ Very finely adjusts the distance between the voice and your note, so that the two blend. Without this, they may waver slightly when you hold the note, like two strings almost in tune. This box is unchecked by default: the voice then uses the same intervals as a tuned guitar.
- __Reference pitch of A4.__ The pitch of the A your guitar is tuned to, from 392 to 494 Hz. Keep 440 Hz, unless your A is at another frequency, such as 432 Hz. Otherwise, the harmonizer may take one note for another. This setting is separate from the one in the [tuner](#personnaliser-l-accordeur).

To change the movement and the tone of the voice:

- __Glide.__ The time the voice takes to slide from one note to the next, from 0 to 1000 ms. At 0, the default value, it changes at once. After a silence, it starts right on its note.
- __Voice treble.__ Lowers or raises the highs of the voice, from -12 to 12 dB. A negative value makes the voice darker, a positive value brighter. At 0 dB, the default value, it does not change. This setting does not affect your guitar.
- __Correct the formants.__ *Formants* are the frequency ranges that an instrument strengthens, whatever the note. They give it its tone. A transposed voice becomes thinner as it goes up and duller as it goes down. Check this box so that it keeps the tone of your guitar. It is unchecked by default.

To put the harmonizer after a distortion:

- __Detect on the clean sound.__ The harmonizer then recognizes your notes on the guitar as it enters the chain, before all the blocks. The voice itself is always made from the sound that reaches the harmonizer. This box is unchecked by default.

#### Reset the settings of the harmonizer {#retablir-les-reglages-de-l-harmoniseur}

The tonic, the scale, the reference pitch and the lowest note depend on the song. If you changed one of them, [__Reset the settings__](#retablir-les-reglages) asks you whether to reset them too:

- __No.__ Keeps them and resets the other settings. This is the default choice.
- __Yes.__ Resets them with the others: E, natural minor, 440 Hz and G sharp 1.
- __Cancel.__ Changes nothing. __Escape__ does the same.

#### Get a voice that is in tune {#obtenir-une-voix-juste}

- Play one note at a time. With a chord, the voice is out of tune, or there is no voice.
- Put the harmonizer before the distortion, on a clean sound. If it comes after, check __Detect on the clean sound__.
- Expect a very slight delay on the whole sound, guitar included. The voice comes in once the block has recognized the note, a little later for low notes.
- A note outside the scale takes the same interval as the scale note just below it.

On a bass tuned to 440 Hz, notes lower than the fourth fret of the E string are not recognized.

## Playing several sounds in parallel {#jouer-plusieurs-sons-en-parallele}

You can blend two amps, or keep your guitar untouched alongside an effect. A *parallel section* splits the sound between several *lanes* that play at the same time, then brings them back together.

In the chain, a section contains its lanes, and each lane contains its blocks. __Right__ opens a section or a lane, __Left__ closes it.

### Add a block in parallel {#ajouter-un-bloc-en-parallele}

1. Select a block in the chain, for example your amp.
2. Press **Ctrl+Shift+B**, or choose __Add in parallel…__ in the __Chain__ menu.
3. Choose the type, preset and name of the new block, then activate __OK__. For a NAM block or a convolution, choose the file next.

The original block is now in one lane and the new one in another.

To add one more lane, select a lane, one of its blocks or the section, then press **Ctrl+Shift+B** again. A section holds up to eight lanes. A lane cannot contain a section.

### Duplicate a block in parallel {#dupliquer-un-bloc-en-parallele}

To play two versions of the same amp, one on the left and one on the right, select the block and press **Ctrl+D**, the __Duplicate in parallel__ command in the __Edit__ menu. The copy goes into a new lane and becomes the selected item. Then set the [pan of each lane](#regler-une-voie).

On a lane, **Ctrl+D** copies the whole lane, with its blocks and settings. To duplicate a section, press **Ctrl+C**, then **Ctrl+V**.

### Move a block from one lane to another {#deplacer-un-bloc-d-une-voie-a-l-autre}

- **Alt+Left** is the __Move to previous lane__ command.
- **Alt+Right** is the __Move to next lane__ command.

The block goes to the end of the other lane. A lane with no blocks left disappears. When only one lane remains and you have not changed its settings, its blocks go back to their place in the chain.

### Move, copy and turn off a lane {#deplacer-copier-et-desactiver-une-voie}

The commands for blocks also work on a lane and on a section: [move](#deplacer-un-bloc), [rename](#renommer-un-bloc), [copy](#copier-un-bloc), [delete](#supprimer-un-bloc) and [turn off](#desactiver-un-bloc).

To paste a lane you copied, select a lane first: the copy goes after it. This is also how you put a lane in another section. A section can only be pasted in the main chain, outside any lane.

A lane that is off is not silent: the sound goes through it without passing through its blocks. To silence it, check __Mute this lane__. A section that is off also lets the sound through, without playing its lanes.

### Adjust a lane {#regler-une-voie}

Select the lane and press __Enter__ to go to its settings:

- __Lane volume.__ Its level in the mix, from -60 to 24 dB.
- __Pan.__ Places the lane between left and right. In the center, both sides play at full volume. As you move toward one side, the other fades down to silence.
- __Mute this lane.__ Silences it without removing it.
- __Solo this lane.__ Silences the other lanes of the section. Check this box on several lanes to hear them together.
- __Invert polarity.__ Flips the lane's signal. Try this box if two lanes together sound hollow, or quieter than one alone.
- __Lane delay.__ Shifts the lane in time, from 0 to 250 ms. A few milliseconds between a lane on the left and a lane on the right widen the sound.

### Move the pan from the chain {#deplacer-le-panoramique-depuis-la-chaine}

On a lane or one of its blocks, without opening the settings:

- **Ctrl+Shift+Left**, the __Pan left__ command, moves the lane by 10%.
- **Ctrl+Shift+Right**, the __Pan right__ command, moves it by 10% the other way.
- **Ctrl+Shift+Home**, the __Center pan__ command, puts it back in the center.

### Bring the lanes to the same level {#donner-le-meme-niveau-aux-voies}

A louder sound often seems better. To compare two lanes fairly, bring them to the same level.

1. Start the sound with **F5** if it is stopped.
2. Select a lane of the section.
3. Press **Ctrl+Shift+L**, the __Match the lane levels__ command in the __Block__ menu. On a lane, __Tab__ also takes you to the button of the same name.
4. When you hear “Play”, play normally for a few seconds. Silences do not count.

Namplivi sets __Lane volume__ for each one and tells you the values. It leaves out the lanes that are muted or off. __Escape__ stops the listening, and **Ctrl+Z** undoes the result.

### Fix two lanes that sound hollow together {#corriger-deux-voies-qui-sonnent-creux-ensemble}

Two models may respond slightly out of time, or with opposite polarity. Blended together, they then sound thin.

The section's __Compensate delay and polarity differences__ setting fixes this, and it is checked by default. Namplivi measures the models, delays the fastest lanes and flips the ones that are inverted. It also makes up for the delay of a pitch shifter or a harmonizer placed in a lane. When the measurement of a model is not clear, it leaves that model alone: in that case, try __Invert polarity__ on one of the lanes.

## Saving and finding your sounds {#garder-et-retrouver-vos-sons}

A saved chain keeps your whole sound. A preset keeps a single block, to use again in other chains.

### Save and share a chain {#enregistrer-et-partager-une-chaine}

1. Press **Ctrl+S**, or choose __Save the chain__ in the __File__ menu.
2. The first time, give the file a name.

To keep another version, press **Ctrl+Shift+S**, the __Save as…__ command.

The file has the extension `.namplivi`. It contains the blocks, their settings, their models and their impulse responses. To share your sound, send this one file: it opens on any computer that has Namplivi. First check that the license of the models allows it.

The audio configuration is not in it, because it depends on your equipment.

When you save a chain again, the previous version stays in the same folder, with `.bak` at the end of its name. To open it again, copy that file somewhere else and remove `.bak` from its name.

### Open a chain {#ouvrir-une-chaine}

1. Press **Ctrl+O**, or choose __Open a chain…__ in the __File__ menu.
2. Move through the list. __Chain details__ gives the blocks, the models and the date of the chain.
3. Activate __Open__.

This window works like [the model browser](#trouver-un-modele-dans-vos-dossiers). The search also looks in the details: type the name of an amp to find the chains that use it.

Check __Preview__ to hear a chain as soon as you stop on it. This box is unchecked by default. __Escape__ gives you back the chain that was open, just as it was.

### Switch from one chain to another {#passer-d-une-chaine-a-l-autre}

- **Reopen a recent chain.** In the __File__ menu, open __Recent chains__. It lists the last nine.
- **Go through a folder.** In the __File__ menu, choose __Next chain__ or __Previous chain__. Namplivi follows the alphabetical order of the folder that holds the open chain.

The sound keeps playing while you change chains. For a gig, put your chains in one folder and start their names with 01, 02, 03: they follow each other in the order of the songs.

Namplivi does not receive MIDI: you cannot change sounds with a MIDI foot controller.

### Start a new chain {#commencer-une-nouvelle-chaine}

Press **Ctrl+N**, or choose __New chain__ in the __File__ menu. The chain is empty and the sound goes through Namplivi unchanged.

If the previous chain has unsaved changes, Namplivi offers to save them. It also does so when you open another chain or quit Namplivi.

### Start from the example chains {#partir-des-chaines-d-exemple}

Namplivi comes with six example chains, in the folder `Documents\Namplivi\Chains\examples`:

- Classic Riffs In Stereo
- Contemplative 5150 lead
- Hold down the bass end
- Queen of Clean
- The 80s called
- Vintage Nashville Broadway

Change them as you like. When you save, Namplivi asks you for another folder and the example stays intact.

### Recover a missing file {#retrouver-un-fichier-manquant}

If a model or an impulse response is no longer where it was, Namplivi uses the copy inside the chain. If there is none, it looks for the file next to the chain, then in your folders, even under another name.

If it finds nothing, the chain still opens and Namplivi names what is missing. Put the model back in your models folder, or the impulse response back in its own, then open the chain again. You can also [load another model](#charger-un-modele-nam) in the block.

### Pick up where you left off {#reprendre-la-ou-vous-en-etiez}

Namplivi reopens your last chain every time it starts. If the sound was running when you quit, it starts again. If you had stopped it with **F5** or muted it with the [emergency mute](#couper-le-son-en-urgence), it stays silent.

If Namplivi or the computer stopped abruptly, your chain comes back with its unsaved changes. Press **F5** to start the sound.

### Save a block as a preset {#enregistrer-un-bloc-comme-prereglage}

1. Select the block.
2. Choose __Save block as preset…__ in the __Block__ menu.
3. Name the file and save it.

Namplivi sorts presets by type of block. A preset keeps the settings of the block and the location of its model or impulse response, but not those files. To share a complete sound, [save a chain instead](#enregistrer-et-partager-une-chaine).

### Load a preset into a block {#charger-un-prereglage-dans-un-bloc}

1. Select a block of the same type as the preset.
2. Press **Ctrl+P**, or choose __Load preset…__ in the __Block__ menu.
3. Move through the list. With __Preview__, you hear each preset in your chain.
4. Activate __Load__.

The block takes the settings of the preset and keeps its name. If the preset's model has been moved or changed, Namplivi says so and loads the rest.

### Add a block from a preset {#ajouter-un-bloc-depuis-un-prereglage}

1. Select the block that the new one should follow.
2. Press **Ctrl+Shift+A**, or choose __Add from preset…__ in the __Block__ menu.
3. Select a preset, then activate __Load__.

The new block takes the name of the preset.

### Open your folders {#ouvrir-vos-dossiers}

Your files are in `Documents\Namplivi`: the chains in `Chains`, the models in `Models`, the impulse responses in `Impulse responses` and the presets in `Presets`.

To copy, rename or delete them, go to __Open a folder__, in the __File__ menu:

- __Open the Namplivi folder__
- __Open the chains folder__
- __Open the models folder__
- __Open the impulse responses folder__
- __Open the presets folder__

If you keep your models somewhere else, leave them where they are. Choose their folder in the model browser, which will open there the next time.

## Downloading tones from TONE3000 {#telecharger-des-sons-sur-tone3000}

TONE3000 is a free site where guitarists share tones: NAM models and impulse responses. To use it from Namplivi, you need an account, which is free too. You search, listen and download without leaving your chain.

### Sign in to TONE3000 {#vous-connecter-a-tone3000}

1. Press **Ctrl+Shift+T**, or choose __Browse TONE3000…__ in the __TONE3000__ menu.
2. Activate __Sign in to TONE3000__. Your browser opens.
3. Sign in or create an account, then go back to Namplivi.

You only do this once. Namplivi remembers that you are signed in.

If the browser does not take you back to Namplivi, use a code:

1. Activate __Sign in with a code__.
2. Activate __Open the sign-in page__. The code is already filled in there. To type it on another device, read it in the window or activate __Copy the code__.
3. Confirm on the site. Namplivi then signs in by itself.

To sign out, choose __Sign out of TONE3000__ in the __TONE3000__ menu.

### Search for a tone {#chercher-un-son}

1. In the TONE3000 window, go to the __Search__ tab. **Ctrl+Tab** moves from one tab to the next.
2. In __Search__, type an amp, a pedal or a creator, then press __Enter__.
3. Move through the __Tones__ list. __Tone details__ gives the creator, the gear, the license and the description of the selected tone.

To read the full page of a tone, activate __Open the tone's page on TONE3000__.

The other tabs show:

- __Favorites.__ The tones you have added to your favorites.
- __Trending.__ The tones that are popular right now.
- __New.__ The most recent ones.
- __My downloads on TONE3000.__ The ones you have already downloaded with your account.
- __My tones.__ The ones you have published.

### Narrow the search {#preciser-la-recherche}

A setting that is unavailable has no use in the open tab. Namplivi remembers your choices.

- __Type.__ __NAM models__ by default, __Impulse responses__ or __All__.
- __Gear.__ Everything is checked by default. Uncheck __All__ to uncheck everything at once, then check __Amp and cabinet__, __Amp head__, __Cabinet__, __Pedal__, __Outboard__, __Acoustic space__ or __Experimental__. Press __Enter__ to run the search again. If nothing is checked, all tones are shown. An amp head has no cabinet: you will need to [add a cabinet](#ajouter-un-baffle).
- __Architecture.__ The generation of the models: __A2__ by default, __A1__ or __Custom__. If you cannot find a tone that is a little older, try __A1__.
- __Sort by.__ The order of the tones: __Relevance__, __Trending first__, __Newest__ or __Most downloaded__.
- __Verified creators only.__ Shows only the creators verified by TONE3000.
- __Calibrated models only.__ Shows only the models that state the level they were recorded at. They benefit from the [maximum level of your interface](#indiquer-le-niveau-maximal-de-votre-interface).

### Add a tone to your favorites {#garder-un-son-en-favori}

In the list, select the tone and press **Ctrl+D**. Press it again to remove the tone from your favorites.

### Listen to a tone in your chain {#ecouter-un-son-dans-votre-chaine}

1. Before you open TONE3000, select the block to replace in your chain, for example your amp.
2. Start the sound with **F5** if it is stopped.
3. In TONE3000, select a tone, then activate __Listen__.
4. Play. You hear the tone in place of the block, with your effects.
5. Activate __Stop listening__, or move to another tone.

If the selected block does not take this type of file, for example a cabinet on a compressor, you hear the tone in a new block, just after it.

Your chain does not change and nothing is kept on your computer.

### Put a tone in your chain {#mettre-un-son-dans-votre-chaine}

Select a tone in the list, then activate one of these buttons:

- __Load into the selected block.__ Replaces the block's model or impulse response.
- __Add as a new block.__ Adds a block after the selected one.

Namplivi downloads the tone if needed, then closes the window.

A tone often contains several models, for example one amp at different settings. From the list, Namplivi takes the first one of the chosen architecture. To choose another, press __Enter__ on the tone, then select the model you want in __Models__. __Escape__ takes you back to the list.

### Download for later {#telecharger-pour-plus-tard}

Select a tone, then activate __Download__. You get all its models of the chosen architecture.

To take only a few of them:

1. Press __Enter__ on the tone. The models you do not have yet are already checked.
2. Uncheck the ones you do not want, with the **Space bar**.
3. Activate the __Download__ button, which says how many models it will take.

__Escape__ cancels a download in progress. If a file could not be downloaded, the [__Journal__](#relire-les-annonces-dans-le-journal) says why.

The button changes if you already have part of the tone. __Download the missing models__ completes the collection. __Download again__ replaces the files, once you agree.

The files go to your models and impulse responses folders, in a subfolder named after the creator and the tone. You will find them there when you [load a model](#charger-un-modele-nam) or [add a cabinet](#ajouter-un-baffle).

### Delete a download {#supprimer-un-telechargement}

1. In the TONE3000 window, go to the __My downloads on TONE3000__ tab.
2. Select the tone and press __Delete__, or choose __Delete the download__ in the context menu.

The files go to the Recycle Bin. If your chain uses this tone, Namplivi warns you first and names the blocks concerned. A Convolution block that uses it is deleted.

The tone stays in the list: this list shows everything your account has downloaded, even what is no longer on the computer.

## Tuning up {#vous-accorder}

The tuner says which note you are playing and how sharp or flat it is. It also plays a *reference tone*, so you can tune by ear. It works for guitar and for bass, down to the low B of a five-string.

### Tune a string {#accorder-une-corde}

1. Press **Ctrl+T**, or choose __Tuner…__ in the __Audio__ menu. The sound starts if it was stopped. The first time, an explanation appears: __Escape__ closes it.
2. Play a string. Namplivi says the nearest note and how far off you are, for example “A 2, 4 cents sharp”. A *cent* is one hundredth of a semitone.
3. Turn the tuning peg. The closer you get, the fuller the reference tone becomes: one octave appears, then a second when the string is in tune.
4. When you hear all three notes, move on to the next string.
5. Press __Escape__ to close the tuner.

By default, you hear only the reference tone, without your guitar. To hear your guitar too, change __What you hear__.

### Choose what the tuner says {#choisir-ce-que-dit-l-accordeur}

- __Note heard.__ Shows the last note and how far off it is.
- __Say the note.__ This button repeats the last note.
- __Say notes.__ Says each note you play. Uncheck this box to tune by ear only.
- __Say the deviation.__ Adds how far off you are to the name of the note, and says it again when it changes.

__Say notes__ and __Say the deviation__ are checked by default.

### Customize the tuner {#personnaliser-l-accordeur}

- __What you hear.__ Choose __Reference tone only__, __Reference tone and dry guitar__ or __Reference tone and chain__.
- __Waveform.__ The character of the reference tone: __Square__, __Sawtooth__ (the default), __Sine__ (the softest) or __Triangle__.
- __Reference pitch of A4.__ The pitch everything is tuned to, from 400 to 480 Hz. Keep 440 Hz, unless the other musicians use another value.
- __In-tune threshold.__ How close a string must be to count as in tune, from 1 to 10 cents. The default value is 3.
- __Note hold.__ How long a note must last before the tuner counts it, from 50 to 500 ms. Turn this up if the tuner changes notes too quickly.

To adjust the sound of the reference tone:

- __Reference tone volume.__ Sets the whole tone.
- __Base note volume.__ Sets the note itself.
- __First octave volume.__ Sets the octave that appears as you get close.
- __Second octave volume.__ Sets the one that appears when the string is in tune.

Namplivi keeps these settings for the next time.

### Check the intonation along the neck {#verifier-la-justesse-le-long-du-manche}

Tune the open string, then play it at the twelfth fret. If the deviation changes, the bridge saddle needs adjusting:

- **The note is sharp.** Move the saddle away from the neck.
- **The note is flat.** Move it toward the neck.

Tune the string again after each adjustment.

## Setting the levels {#regler-les-niveaux}

### Set the input level {#regler-le-niveau-d-entree}

1. Start the sound with **F5** if it is stopped.
2. Choose __Check the input level__ in the __Audio__ menu. There is a button of the same name in the [global settings](#parcourir-les-reglages-globaux).
3. When you hear “Play hard”, play as hard as you do on stage.
4. Listen to the result, then turn the gain knob of your interface if Namplivi asks you to.
5. Repeat until you hear that the level is right.

Namplivi listens to about four seconds of playing, not counting silences. It does not change any setting. __Escape__ stops it, and it stops by itself if you do not play.

The level is right when your loudest notes stay between 3 and 20 dB below clipping.

### Set the general volume {#regler-le-volume-general}

__General volume__ sets the level of the whole chain, after the last block, from -60 to 24 dB. It is in the [global settings](#parcourir-les-reglages-globaux) and is saved with the chain.

Two keys change it by 1 dB, wherever you are in the window. On an American keyboard, **backslash** lowers it and **close square bracket** raises it. For another keyboard, see [Keys that depend on your keyboard](#les-touches-qui-dependent-de-votre-clavier).

### Check the output level {#verifier-le-niveau-de-sortie}

1. Start the sound with **F5** if it is stopped.
2. Choose __Check the output level__ in the __Audio__ menu. On an American keyboard, you can also press **apostrophe**.
3. When you hear “Play hard”, play hard.

Namplivi says how much room is left before clipping, or by how much the output goes over. It does not change the volume.

### Correct clipping at the output {#corriger-une-saturation-en-sortie}

When the output clips, Namplivi warns you, says by how much and names the key that corrects it. On an American keyboard, it is **open square bracket**. You can also choose __Correct the output clipping__ in the __Audio__ menu.

Namplivi then lowers __General volume__ by just what is needed, plus 1 dB to spare. The same playing no longer clips. Turn up your headphones or speakers to get the lost volume back.

Namplivi never lowers the volume unless you ask. **Ctrl+Z** undoes the correction.

Making your guitar less distorted is another matter: turn down the [input gain of the NAM block](#regler-un-bloc-nam).

### Enter the maximum level of your interface {#indiquer-le-niveau-maximal-de-votre-interface}

This setting is optional. It tells Namplivi how strong your guitar's signal really is. An amp model then distorts about as much as the original amp.

1. In the specifications of your interface, look for the maximum input level of the instrument input, in dBu.
2. Press **F4** to open the audio configuration.
3. Type this value, from -20 to 40, in __Maximum input level in dBu__, then activate __Apply__.
4. Set the gain of the interface to the position the specifications give, usually the minimum.

The value is only right for that position of the gain. If you do not know it, leave the field empty.

Only the models that state their level benefit from it. If a pedal and the amp after it both state it, the pedal pushes the amp as it would in real life.

Namplivi remembers one value for each interface.

### Measure the levels of a NAM block {#mesurer-les-niveaux-d-un-bloc-nam}

The numeric meter measures the level before and after a model. It mostly helps you understand why a sound is too quiet or too loud.

1. Select a NAM block, with the sound running.
2. Press **Ctrl+L**, or choose __NAM numeric meter…__ in the __Block__ menu.
3. Activate __Measure two seconds__, then play.

You read the levels in three places: at the input of Namplivi, at the input of the model and at the output of the block. The *peak* is the loudest level, *RMS* the average level. Both are in [dBFS](#lire-les-unites): the closer the number gets to 0, the louder the sound.

__Cancel measurement__ stops the measurement and shows the levels measured so far. **Ctrl+L** moves from this window to the chain and back.

## Setting up the audio {#configurer-l-audio}

Press **F4**, or choose __Audio configuration…__ in the __Audio__ menu. Nothing changes until you activate __Apply__.

On a Mac, some settings are different: see [Set up the audio on a Mac](#configurer-l-audio-sur-mac).

### Choose your audio interface {#choisir-votre-interface-audio}

- __ASIO driver.__ Your interface.
- __Driver control panel…__ Opens the settings provided by the manufacturer.
- __Input channel.__ The input the guitar is plugged into.
- __Output device.__ Where the sound goes. Keep __ASIO driver outputs__ to play with the least delay. A Windows device, such as Bluetooth or USB headphones, works too, but it adds delay.
- __Left output channel__ and __Right output channel.__ The outputs used. They are unavailable with a Windows device.
- __Test sound.__ Plays a sound on the left, then on the right, to check your choices before you apply them.
- __Refresh devices.__ Updates the lists when you have just plugged in an interface.

Namplivi remembers the settings of each interface.

### Reduce latency, the delay between your fingers and the sound {#reduire-la-latence-le-retard-entre-vos-doigts-et-le-son}

- __Requested period in samples.__ How much sound is processed at a time. A small value reduces latency, but asks more of the computer. Lower it little by little until [the sound crackles](#le-son-craque), then go back up one step. Your interface may keep a period other than the one you requested: [the audio status](#lire-l-etat-audio) gives the one in use.
- __Sample rate in hertz.__ If you can, choose 48000, the rate Namplivi plays at. It converts any other rate.

Some blocks also add a delay: the [pitch shifter](#pitch-shifter), the [harmonizer](#harmoniseur) and, much less, a NAM block with [oversampling](#reduire-les-sons-parasites-d-une-forte-distorsion).

### Reduce the unwanted sounds of heavy distortion {#reduire-les-sons-parasites-d-une-forte-distorsion}

Heavy distortion can add sounds that do not belong to the notes you play. __NAM model oversampling__ reduces them, but takes more computing power.

- __No.__ The default.
- **2×**, **4×** or **8×.** The higher the value, the fewer unwanted sounds remain. The work for each NAM block is multiplied by about the same number.

Try **2×** first. Go back to a smaller value if the sound crackles. Models whose [details](#trouver-un-modele-dans-vos-dossiers) give the LSTM architecture do not benefit from it.

### Play along with a song or record yourself {#jouer-sur-un-morceau-ou-vous-enregistrer}

Namplivi does not play songs and does not record what you play.

- **To play along with a song.** Start it in another application. If you do not hear both together, choose a Windows device in __Output device__.
- **To record yourself.** Use [the plugin in music software](#utiliser-le-plugin-dans-un-logiciel-de-musique).

### Unplug your interface and plug it back in {#debrancher-et-rebrancher-votre-interface}

You can unplug your interface without closing Namplivi. The sound stops, then comes back by itself when you plug it in again, except during an [emergency mute](#couper-le-son-en-urgence).

### Read the audio status {#lire-l-etat-audio}

Press **Ctrl+I**, or choose __Audio and model status…__ in the __Audio__ menu. The window gives:

- The interface, the sample rate and the period in use, and whether Namplivi converts the sample rate.
- The total latency, in milliseconds.
- The input level at the moment you open the window, and the loudest level at the output.
- The load on the computer, then the load of each block, from the heaviest to the lightest. Near 100%, the sound may crackle.
- The number of errors.
- The model of the selected block.

The values do not move while you read. To update them, close the window with __Escape__, then open it again.

## Using the plugin in music software {#utiliser-le-plugin-dans-un-logiciel-de-musique}

With the Namplivi plugin, you record your guitar in music software. You build the sound in Namplivi, with the same commands.

The plugin has been tried with REAPER, and with GarageBand on a Mac.

### Add the plugin to a track {#ajouter-le-plugin-a-une-piste}

1. In your music software, add the **Namplivi** effect to your guitar track. On Windows, it is a VST3 plugin.
2. Open the plugin's window.
3. Activate __Edit in Namplivi__.

Namplivi opens on a new tab, which has the name of the track, or “Instance 1” if the track has no name. You build the chain there as usual. Each plugin has its own tab.

The plugin's window also contains a __State__ field, which gives the name of the chain and says whether the plugin is linked to Namplivi. An __Errors__ field appears if there is a problem.

### Move from one tab to another {#passer-d-un-onglet-a-l-autre}

- **Ctrl+Tab** goes to the __Next tab__ and **Ctrl+Shift+Tab** to the __Previous tab__.
- **Ctrl+1** to **Ctrl+9** go straight to a tab, from __Tab 1__ to __Tab 9__. The first one is the local tab.
- **Ctrl+F4**, the __Close tab__ command, closes a track's tab. The plugin keeps playing. To reopen its tab, activate __Edit in Namplivi__ again.

The local tab cannot be closed.

### Choose the input mode {#choisir-le-mode-d-entree}

A track can be in stereo. In the [global settings](#parcourir-les-reglages-globaux) of its tab, __Input mode__ says what the chain receives:

- __Average of both channels.__ Mixes the left and the right.
- __Left only__ or __Right only.__ Takes one side. Choose the side the guitar is on when the other is empty.
- __Dual mono.__ Processes the left and the right separately, with the same chain. Use it if the track contains two different sounds.

### Save your sound with the song {#enregistrer-votre-son-avec-le-morceau}

Your music software saves the chain with the song. To use it somewhere else, press **Ctrl+S** in the track's tab: this keeps a copy of it in a file.

In this tab, **Ctrl+N** and **Ctrl+O** replace the chain without offering to save it. **Ctrl+Z** gives you back the previous one.

### Automate the plugin {#automatiser-le-plugin}

Your music software can change two settings of the plugin over the course of the song, each from -60 to 24 dB:

- __Input gain.__ The level of the guitar before the chain.
- __Output volume.__ The level after the chain.

### Know what changes in a track's tab {#comprendre-ce-qui-change-dans-l-onglet-d-une-piste}

- **Starting the sound.** Your music software takes care of it, and **F5** has no use here. To bring the sound back after an emergency mute, press **Ctrl+Shift+Space** again.
- __Audio configuration.__ **F4** only sets the maximum input level and the oversampling. These two settings also apply to the local tab.
- __Tuner.__ It listens to the track and plays its reference tone in the track.
- __Delay.__ It follows [the tempo of the song](#caler-les-echos-sur-le-tempo).
- **Checking the levels.** First start playback or turn on monitoring for the track if Namplivi asks you to. The plugin's [two settings](#automatiser-le-plugin) do not count: the input is measured before __Input gain__, the output before __Output volume__.
- **Clipping.** Correct it as usual, or turn down the track in your music software: the sound is clean again.
- **Delay of the blocks.** On playback, your music software makes up for the delay of the pitch shifter and the harmonizer.

### Use the plugin without the application {#utiliser-le-plugin-sans-l-application}

The plugin plays your chain even when Namplivi is closed. You open Namplivi only to change the sound.

When Namplivi is closed, the [emergency mute](#couper-le-son-en-urgence) does not affect the plugin. Mute the sound from your music software.

## Customizing and updating Namplivi {#personnaliser-et-mettre-a-jour-namplivi}

### Change the language {#changer-de-langue}

In the __Options__ menu, open __Language__ and choose a language. It changes right away.

Namplivi speaks seven languages: **Deutsch**, **English**, **Español**, **Français**, **Italiano**, **Português (Brasil)** and **日本語** (Japanese). The first time, it takes the language of Windows, or English if it does not speak that one.

### Update Namplivi {#mettre-a-jour-namplivi}

Close your music software first: the application and the plugin must have the same version.

Namplivi looks for a new version every time it starts. You can read what is new, then choose __Yes__ to install it. Namplivi closes, updates itself and restarts. Your unsaved changes are kept.

Namplivi offers each version only once, and never while the sound is running. To install it later, choose __Check for updates…__ in the __Help__ menu.

### Find your version {#connaitre-votre-version}

Choose __About Namplivi__ in the __Help__ menu. It gives the version, the license and the components used.

### Report a problem {#signaler-un-probleme}

1. In the __Help__ menu, check __Detailed journal__.
2. Make the problem happen again.
3. In the __Help__ menu, choose __Open the log folder__. The file `namplivi.log` is selected.
4. Describe the problem, in English or in French, on the [Namplivi issues page](https://github.com/thyhellcat/namplivi/issues). Attach the file.

This file may contain names of folders and files on your computer. Read it through before you publish it.

### Uninstall Namplivi {#desinstaller-namplivi}

Uninstall Namplivi from the Windows settings, like any other application. The uninstaller asks whether you also want to erase its settings. __Yes__ also erases the backup of your last chain, and the models and impulse responses that Namplivi copied from the chains you opened. Either way, your files in the folder `Documents\Namplivi` are kept. Your TONE3000 sign-in stays on the computer: to erase it, [sign out of TONE3000](#vous-connecter-a-tone3000) before you uninstall.

For a Mac, see [Uninstall Namplivi from the Mac](#desinstaller-namplivi-du-mac).

## Using Namplivi on a Mac {#utiliser-namplivi-sur-mac}

Namplivi works the same way on a Mac and on Windows. This chapter brings together everything that differs.

### Check your Mac {#verifier-votre-mac}

You need:

- **A Mac with an Apple chip.** Macs with an Intel processor are not supported.
- **macOS 11 or later.**
- **An audio interface.** It does not need an ASIO driver.
- **VoiceOver.**

### Install Namplivi on a Mac {#installer-namplivi-sur-mac}

1. Download `Namplivi.dmg` from the [Namplivi releases page](https://github.com/thyhellcat/namplivi/releases/latest), then open it.
2. Copy Namplivi to the **Applications** folder.
3. Open Namplivi from that folder, not from the disk image. This first start also installs the plugin.
4. When macOS asks for access to the microphone, accept. Your guitar needs this permission, even with an audio interface.

Now follow [Play your first sound](#jouer-votre-premier-son), with two differences. In the audio configuration, you choose your interface in __Input device__ instead of __ASIO driver__. And the key for the emergency mute is <!-- mute-chord-mac -->.

### Use the Mac's keys {#utiliser-les-touches-du-mac}

In this manual, replace:

- __Ctrl__ with __Command__.
- __Alt__ with __Option__.

A few shortcuts use the __Control__ key, because macOS already uses the one with __Command__:

- Emergency mute: <!-- mute-chord-mac -->.
- Choose the NAM model of a block: **Control-M**.
- Change tabs: **Control-Tab**.

Other shortcuts are different:

- Audio configuration: <!-- settings-chord-mac -->, like the settings of other Mac applications. **F4** works too.
- Redo: **Shift-Command-Z**.
- Delete: the Delete key, alone or with __Command__.
- Center the pan: also **Shift-Command-Down Arrow**.
- Close a tab: **Command-W**.
- Quit: **Command-Q**.

The full list is in [Shortcuts on a Mac](#raccourcis-sur-mac).

### Open the menus with VoiceOver {#ouvrir-les-menus-avec-voiceover}

The VoiceOver keys, written VO, are **Control-Option** by default.

- **The menu bar.** Press **VO-M**.
- **The context menu.** Press **VO-Shift-M** on an item of the chain.

### Use the function keys {#utiliser-les-touches-de-fonction}

On most Mac keyboards, the keys **F1** to **F12** control the brightness or the volume by default. Hold the **Fn** key, or globe, to use them in Namplivi: **Fn-F5** starts the sound.

To stop having to hold **Fn**:

1. Open **System Settings**, then **Keyboard**.
2. Activate **Keyboard Shortcuts…**, then choose **Function Keys**.
3. Turn on **Use F1, F2, etc. keys as standard function keys**.

### Set up the audio on a Mac {#configurer-l-audio-sur-mac}

In the **Namplivi** menu, choose __Settings…__. The window is the same as on Windows, with three differences:

- __Input device.__ Replaces the ASIO driver. Choose your audio interface.
- __Output device.__ Sets itself to your interface when you choose it for the input. You can choose another device, but it adds delay.
- __Driver control panel…__ Does not exist on a Mac.

The other settings are described in [Setting up the audio](#configurer-l-audio).

### Avoid feedback with the Mac's microphone {#eviter-un-larsen-avec-le-micro-du-mac}

When the input is the Mac's microphone and the output its speakers, Namplivi asks you to confirm before it starts the sound. Loud feedback is likely. Plug in headphones or an audio interface instead.

### Keep VoiceOver speaking in other applications {#garder-la-voix-de-voiceover-dans-les-autres-applications}

When another application is in front, a system voice may speak Namplivi's announcements instead of VoiceOver. To keep VoiceOver:

1. Open **VoiceOver Utility**, then **General**.
2. Check **Allow VoiceOver to be controlled with AppleScript**.
3. If macOS asks whether Namplivi can control VoiceOver, accept.

### Use the plugin on a Mac {#utiliser-le-plugin-sur-mac}

Namplivi installs two versions of the plugin:

- **Audio Unit.** For Logic, GarageBand and other software that uses this format.
- **VST3.** For REAPER and other software that uses this format.

The plugin is updated when you open the application. If your music software does not find it, open Namplivi once, then restart your music software.

### Find your files on a Mac {#trouver-vos-fichiers-sur-mac}

Your folders are in `~/Documents/Namplivi`, with the same names as on Windows: `Chains`, `Models`, `Impulse responses` and `Presets`.

### Uninstall Namplivi from the Mac {#desinstaller-namplivi-du-mac}

1. Move Namplivi to the Trash from the **Applications** folder. The Audio Unit version of the plugin goes with it.
2. To remove the VST3 version too, delete `~/Library/Audio/Plug-Ins/VST3/Namplivi.vst3`.
3. To erase the settings too, delete the folder `~/Library/Application Support/Namplivi`. It also contains the backup of your last chain, and the models and impulse responses copied from the chains you opened.

Your chains and models stay in `~/Documents/Namplivi`. Your TONE3000 sign-in stays on the Mac: to erase it, [sign out of TONE3000](#vous-connecter-a-tone3000) before you uninstall.

## Solving a problem {#resoudre-un-probleme}

### You hear nothing {#vous-n-entendez-rien}

Check in this order:

1. **The sound is running.** Press **Ctrl+I**. If the status says __muted or stopped__, close the window with __Escape__, then press **F5**. This key also brings the sound back after an [emergency mute](#couper-le-son-en-urgence). If the status says that Namplivi is waiting for the audio driver or device to come back, reconnect your interface instead of pressing **F5**: the sound comes back by itself. If the sound does not start, the [__Journal__](#relire-les-annonces-dans-le-journal) often says why.
2. **The sound comes out of your equipment.** Check the volume of the headphones, the speakers and the interface.
3. **The output is the right one.** Press **F4**, then activate __Test sound__.
4. **The guitar is coming in.** Check the volume of the guitar and the cable, then [check the input level](#regler-le-niveau-d-entree). If nothing is measured, change __Input channel__.
5. **The chain lets the sound through.** Check __General volume__ and the volume of each block. A noise gate with its threshold too high also cuts the guitar.

On a Mac, check that Namplivi has access to the microphone. If you refused it, Namplivi says so and offers __Open settings__.

### The plugin stays silent {#le-plugin-reste-muet}

If Namplivi closed during an [emergency mute](#couper-le-son-en-urgence), the plugin may stay muted. Activate __Edit in Namplivi__ in the plugin's window. If the sound does not come back, press **Ctrl+Shift+Space**.

### You hear your guitar twice {#vous-entendez-votre-guitare-deux-fois}

Your interface may also be sending the direct sound of the guitar to the headphones. On the interface or in its software, look for a direct monitoring setting, often called Direct Monitor, and turn it off.

### The sound crackles {#le-son-craque}

The computer does not have time to process everything. Try these in order:

1. Increase [__Requested period in samples__](#reduire-la-latence-le-retard-entre-vos-doigts-et-le-son).
2. Set [__NAM model oversampling__](#reduire-les-sons-parasites-d-une-forte-distorsion) to __No__.
3. Close the other applications.
4. Press **Ctrl+I** to find the heaviest block. Turn it off to check that the sound improves, then delete it or [use a smaller model size](#choisir-la-taille-d-un-modele).

### Namplivi announces an audio fault {#namplivi-annonce-un-defaut-audio}

Namplivi ran into an error and muted the output. Press **F5** to bring the sound back. If the fault returns, turn off your blocks one by one to find the one that causes it, then [report the problem](#signaler-un-probleme).

### The sound is distorted {#le-son-est-deforme}

- **At the input.** [Check the input level](#regler-le-niveau-d-entree) and turn down the gain of the interface if you are asked to.
- **At the output.** [Correct the clipping at the output](#corriger-une-saturation-en-sortie).
- **In an amp.** Turn down its __Input gain__. If the sound is mostly harsh and buzzy, [add a cabinet](#ajouter-un-baffle).

### You feel a delay when you play {#vous-sentez-un-retard-en-jouant}

- [Reduce the latency](#reduire-la-latence-le-retard-entre-vos-doigts-et-le-son).
- Listen through the outputs of your interface rather than through wireless headphones.
- If you use a [pitch shifter](#pitch-shifter), uncheck __Align the attack for playback__.

### There is noise when you are not playing {#il-y-a-du-bruit-quand-vous-ne-jouez-pas}

Add a [noise gate](#noise-gate) at the start of the chain. Also turn down the gain of the amp, which brings up the noise.

### Your audio interface is not in the list {#votre-interface-audio-n-est-pas-dans-la-liste}

1. Check that it is plugged in and turned on.
2. On Windows, install the ASIO driver from its manufacturer.
3. In the audio configuration, activate __Refresh devices__.

If it is in the list but does not start, close the other applications that are using it.

### A model does not load {#un-modele-ne-se-charge-pas}

- **It states another sample rate.** Namplivi only plays models made for 48,000 Hz. Look for another version of the same tone.
- **The file cannot be read.** The details in the browser give the reason. Download it again.

### A chain does not open {#une-chaine-ne-s-ouvre-pas}

Namplivi gives the reason and keeps your chain open.

- **It comes from a newer version.** [Update Namplivi](#mettre-a-jour-namplivi).
- **The file is damaged.** Try its `.bak` copy, as explained in [Save and share a chain](#enregistrer-et-partager-une-chaine).
- **A model does not say its sample rate.** Agree to play it at 48,000 Hz. Unless you agree, the chain does not open.

### Your chain is too long {#votre-chaine-est-trop-longue}

Namplivi can play up to 32 items, counting blocks, sections and lanes. Delete the blocks you are not using.

A chain can contain up to eight impulse responses, including those in blocks that are off.

### The plugin does not link to Namplivi {#le-plugin-ne-se-relie-pas-a-namplivi}

The application and the plugin must have the same version. Close your music software, [update Namplivi](#mettre-a-jour-namplivi), then reopen your music software. If that is not enough, reinstall Namplivi with your music software closed.

### TONE3000 does not respond {#tone3000-ne-repond-pas}

Check your Internet connection and the time on your computer. If the session has ended, [sign in to TONE3000 again](#vous-connecter-a-tone3000). If TONE3000 is getting too many requests, wait a minute.

### A shortcut does nothing {#un-raccourci-ne-fait-rien}

- **The command does not work in that place.** Listen to the reason Namplivi gives, then select the right item.
- **You are in a search field.** In a file browser and in the TONE3000 window, the keys for the general volume and the output type their own character there. Go to the list, then try again.
- **Another application uses the emergency mute shortcut.** The [__Journal__](#relire-les-annonces-dans-le-journal) says so. In that case, choose __Emergency mute__ in the __Audio__ menu, or close the other application.

## Keys that depend on your keyboard {#les-touches-qui-dependent-de-votre-clavier}

Four commands use keys whose character changes with the keyboard. On an American keyboard, they are to the right of **P** and of the semicolon.

On an American keyboard:

- __Lower the general volume__: backslash (`\`)
- __Raise the general volume__: close square bracket (`]`)
- __Correct the output clipping__: open square bracket (`[`)
- __Check the output level__: apostrophe (`'`)

On a French PC keyboard:

- __Lower the general volume__: asterisk (`*`)
- __Raise the general volume__: dollar (`$`)
- __Correct the output clipping__: circumflex accent (`^`)
- __Check the output level__: ù

On a Belgian PC keyboard:

- __Lower the general volume__: the Greek letter mu (`µ`), to the right of ù
- __Raise the general volume__: dollar (`$`)
- __Correct the output clipping__: circumflex accent (`^`)
- __Check the output level__: ù

On a French or Belgian Apple keyboard:

- __Lower the general volume__: grave accent (`` ` ``)
- __Raise the general volume__: dollar (`$`)
- __Correct the output clipping__: circumflex accent (`^`)
- __Check the output level__: ù

On another keyboard, they are the keys in the same places. Namplivi names them as they are on yours: press **F1** on __General volume__.

## Shortcuts on Windows {#raccourcis-sous-windows}

These tables follow the order of the menus. They only contain the commands that have a shortcut. The keys for the general volume and the output change with the keyboard: see [Keys that depend on your keyboard](#les-touches-qui-dependent-de-votre-clavier).

<!-- shortcuts-windows -->

## Shortcuts on a Mac {#raccourcis-sur-mac}

When a command has several shortcuts, a slash separates them. Here too, [the keys for the general volume and the output](#les-touches-qui-dependent-de-votre-clavier) change with the keyboard.

<!-- shortcuts-mac -->

## Glossary {#lexique}

- **ASIO.** A technology that connects an audio interface to Windows with little delay.
- **Cabinet.** The speaker box of an amp. See [Add a cabinet](#ajouter-un-baffle).
- **Block.** An amp or an effect in your chain. See [Building your chain](#construire-votre-chaine).
- **Cent.** One hundredth of a semitone. See [Tune a string](#accorder-une-corde).
- **Chain.** Your blocks one after another, in the order the sound goes through them.
- **Bypass.** To turn a block off: the sound goes through it unchanged. See [Turn off a block](#desactiver-un-bloc).
- **Decibel (dB).** The unit for the level of a sound. See [Understand the units](#lire-les-unites).
- **Gain.** How much a signal is turned up or down. At the input of an amp, more gain gives more distortion.
- **Audio interface.** The box that connects the guitar to the computer.
- **Latency.** The delay between the string and the sound. See [Reduce latency](#reduire-la-latence-le-retard-entre-vos-doigts-et-le-son).
- **Music software.** Software for recording and mixing, such as REAPER.
- **NAM model.** A file that reproduces an amp or a pedal. See [Playing an amp with a NAM block](#jouer-un-ampli-avec-un-bloc-nam).
- **Local tab.** The tab of the chain you play in Namplivi, without music software.
- **Plugin.** The version of Namplivi that you add to a track. See [Using the plugin in music software](#utiliser-le-plugin-dans-un-logiciel-de-musique).
- **Preset.** Ready-to-play settings for a block.
- **Impulse response.** The sonic fingerprint of a cabinet, a room or a piece of gear.
- **Distortion and clipping.** What happens to a sound that is too loud. In an amp, it is called distortion, and it is wanted. At the input or output of the computer, it is called clipping, and it is to be avoided.
- **Parallel section.** A group of lanes that play at the same time. See [Playing several sounds in parallel](#jouer-plusieurs-sons-en-parallele).
- **Oversampling.** A finer calculation of the models. See [Reduce the unwanted sounds of heavy distortion](#reduire-les-sons-parasites-d-une-forte-distorsion).
- **Lane.** One of the branches of a parallel section.
