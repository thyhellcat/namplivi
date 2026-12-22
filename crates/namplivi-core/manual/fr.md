# Manuel de Namplivi

Namplivi est un pédalier de guitare pour ordinateur. Branchez votre guitare, choisissez un ampli, ajoutez vos effets et jouez. Tout se fait au clavier, avec votre lecteur d’écran.

Vous débutez ? Commencez par [Bien démarrer](#bien-demarrer), puis lisez [Construire votre chaîne](#construire-votre-chaine). Gardez les autres chapitres pour le jour où vous en aurez besoin.

Vous avez un Mac ? Lisez d’abord [Utiliser Namplivi sur Mac](#utiliser-namplivi-sur-mac). Les touches de ce manuel sont celles de Windows.

Un souci ? Allez à [Résoudre un problème](#resoudre-un-probleme).

## Bien démarrer {#bien-demarrer}

### Vérifier votre matériel {#verifier-votre-materiel}

Sous Windows, il vous faut :

- **Un ordinateur sous Windows 11, en 64 bits.** Son processeur doit gérer les instructions AVX2. C’est le cas de presque tous les processeurs Intel sortis depuis 2013 et AMD depuis 2015, sauf certains Celeron et Pentium. Windows 10 n’a pas été essayé.
- **Une interface audio.** C’est le boîtier dans lequel vous branchez la guitare. Prenez de préférence son entrée instrument.
- **Un pilote ASIO.** C’est le logiciel qui relie l’interface à l’ordinateur avec peu de retard. En général, le fabricant de l’interface le fournit.
- **Un lecteur d’écran.**

Si vous n’avez pas d’interface audio, ou si la vôtre n’a pas de pilote ASIO, vous pouvez tenter FlexASIO ou ASIO4ALL. Ces deux pilotes n’ont pas été essayés avec Namplivi.

Pour un Mac, consultez [Vérifier votre Mac](#verifier-votre-mac).

### Installer Namplivi sous Windows {#installer-namplivi-sous-windows}

1. Téléchargez `namplivi_setup.exe` depuis la [page des versions de Namplivi](https://github.com/thyhellcat/namplivi/releases/latest).
2. Ouvrez le fichier. Si Windows le bloque, choisissez **Informations complémentaires**, puis **Exécuter quand même**.
3. Suivez les étapes. Vous pouvez ajouter un raccourci sur le bureau.

L’installation met en place l’application et le [plugin pour votre logiciel de musique](#utiliser-le-plugin-dans-un-logiciel-de-musique). Si un composant de Microsoft manque à votre ordinateur, elle le télécharge.

Pour un Mac, consultez [Installer Namplivi sur Mac](#installer-namplivi-sur-mac).

### Jouer votre premier son {#jouer-votre-premier-son}

1. Retenez d’abord cette touche : **Ctrl+Maj+Espace** coupe le son aussitôt, en cas de larsen ou de son trop fort.
2. Branchez la guitare et le casque, ou les enceintes, sur l’interface audio. Baissez leur volume.
3. Ouvrez Namplivi. La fenêtre __Configuration audio__ s’ouvre, déjà remplie.
4. Vérifiez __Pilote ASIO__, qui est votre interface, __Canal d’entrée__, la prise de la guitare, et __Périphérique de sortie__, l’endroit où va le son.
5. Activez le bouton __Appliquer__. Le son démarre.
6. Un message d’accueil résume les commandes utiles. Appuyez sur __Échap__ pour le fermer.
7. Jouez, puis montez doucement le volume de votre casque ou de vos enceintes.

Une chaîne d’exemple, Queen of Clean, est déjà ouverte. Elle contient un ampli au son clair et une réverbération.

**F5** arrête le son, et le redémarre. Dans le menu __Audio__, cette commande s’appelle __Démarrer ou arrêter l’audio__. Si vous avez fermé la configuration audio sans l’appliquer, **F5** la rouvre.

Si vous n’entendez rien, consultez [Vous n’entendez rien](#vous-n-entendez-rien).

### Couper le son en urgence {#couper-le-son-en-urgence}

Un larsen, ou un ampli bien plus fort que le précédent, peut faire très mal aux oreilles.

Appuyez sur **Ctrl+Maj+Espace** : le son s’arrête aussitôt, même quand une autre application est au premier plan. Les plugins Namplivi reliés à l’application se taisent aussi.

Pour rendre le son, attendez deux secondes, puis appuyez de nouveau sur **Ctrl+Maj+Espace**. Si vous appuyez plusieurs fois de suite, le son reste coupé. **F5** le rend aussi.

Si vous fermez Namplivi pendant une coupure, le son est encore coupé à l’ouverture suivante. Namplivi vous le dit.

### Aller plus loin {#aller-plus-loin}

- [Régler le niveau d’entrée](#regler-le-niveau-d-entree), pour que l’ampli réagisse bien à votre jeu.
- [Charger un modèle NAM](#charger-un-modele-nam), pour changer d’ampli.
- [Ouvrir une chaîne](#ouvrir-une-chaine), pour écouter les autres exemples.

## Découvrir la fenêtre {#decouvrir-la-fenetre}

Vous passez l’essentiel de votre temps dans la *chaîne* : la liste de vos amplis et de vos effets. Le reste de la fenêtre sert à les régler.

### Passer d’une zone à l’autre {#passer-d-une-zone-a-l-autre}

__Tab__ et **Maj+Tab** passent d’une zone à l’autre :

- **La chaîne.** Vos amplis et vos effets, dans l’ordre où le son les traverse.
- **Les réglages.** Ceux de l’élément sélectionné dans la chaîne. Pour un bloc, le bouton [__Rétablir les réglages__](#retablir-les-reglages) vient en dernier.
- **Le bouton Aide clavier.** Il ouvre [l’aide](#obtenir-de-l-aide).
- **Les onglets.** Le premier, l’onglet local, contient la chaîne que vous jouez dans Namplivi. Les autres apparaissent quand vous utilisez [le plugin](#utiliser-le-plugin-dans-un-logiciel-de-musique).
- **Les réglages globaux.** Ils sont juste avant la chaîne. Depuis la chaîne, **Maj+Tab** y mène.

Depuis la chaîne, __Entrée__ mène aux réglages du bloc sélectionné. __Échap__ ramène à la chaîne.

### Parcourir les réglages globaux {#parcourir-les-reglages-globaux}

Les réglages globaux valent pour toute la chaîne. Dans l’ordre de __Tab__, vous trouvez :

- __Vérifier le niveau d’entrée.__ Dit si votre guitare arrive trop fort ou trop faiblement. Consultez [Régler le niveau d’entrée](#regler-le-niveau-d-entree).
- __Accordeur.__ Ouvre [l’accordeur](#vous-accorder).
- __État audio et modèle.__ Ouvre [les informations sur le son](#lire-l-etat-audio).
- __Relevé numérique NAM.__ Mesure [les niveaux d’un bloc NAM](#mesurer-les-niveaux-d-un-bloc-nam).
- __Mode d’entrée.__ Présent seulement dans l’onglet d’une piste. Consultez [Choisir le mode d’entrée](#choisir-le-mode-d-entree).
- __Volume général.__ Règle [le volume de toute la chaîne](#regler-le-volume-general).

### Trouver une commande {#trouver-une-commande}

- **Dans la barre de menus.** Appuyez sur __Alt__. Toutes les commandes y sont, sauf celles qui servent à désactiver un bloc, à changer d’onglet, à fermer un onglet et à déplacer le volume général.
- **Dans le menu contextuel.** Sur un élément de la chaîne, appuyez sur la touche **Applications** ou sur **Maj+F10**. Vous y retrouvez les menus __Bloc__, __Édition__ et __Chaîne__.
- **Dans la palette de recherche.** Tapez un mot pour trouver une commande sans connaître son menu.

Une commande grisée ne peut pas agir à cet endroit. Son raccourci vous dit en général pourquoi.

### Chercher avec la palette {#chercher-avec-la-palette}

1. Appuyez sur **Ctrl+Maj+P**, ou choisissez __Palette de recherche…__ dans le menu __Aide__.
2. Tapez un ou plusieurs mots. Les majuscules et les accents ne comptent pas.
3. Appuyez sur __Bas__ pour aller aux résultats.
4. Appuyez sur __Entrée__ pour lancer la commande, ou sur **F1** pour entendre ce qu’elle fait.

La palette trouve aussi un bloc ou un réglage. Commencez par l’un de ces caractères :

- `@` cherche un bloc de la chaîne et le sélectionne.
- `#` cherche un réglage du bloc sélectionné et vous y place.
- `?` affiche l’aide d’une commande sans la lancer.

### Obtenir de l’aide {#obtenir-de-l-aide}

- **Sur l’élément où vous êtes.** Appuyez sur **F1**, la commande __Aide clavier__. Pour un réglage, vous entendez ses limites, son unité et ses touches. Pour un bloc, vous entendez son type et ses raccourcis.
- **Sur toutes les commandes.** Appuyez deux fois de suite sur **F1**, rapidement. Une fenêtre affiche la même aide, puis la liste de toutes les commandes avec leur raccourci. __Échap__ la ferme.
- **Dans ce manuel.** Appuyez sur **Ctrl+F1**, la commande __Manuel__. Il s’ouvre dans votre navigateur.
- **Pour revoir les bases.** Choisissez __Message d’accueil__ dans le menu __Aide__.

**F1** et **Ctrl+F1** marchent aussi dans la plupart des boîtes de dialogue.

### Choisir ce que Namplivi annonce {#choisir-ce-que-namplivi-annonce}

Dans le menu __Options__, ouvrez __Niveau d’annonces__ et choisissez un niveau :

- __Minimal.__ Vous entendez l’essentiel : les échecs, les problèmes de son, la coupure d’urgence et la raison pour laquelle une commande n’agit pas. C’est le niveau de départ.
- __Normal.__ Vous entendez aussi ce qui réussit : un modèle chargé, une chaîne ouverte ou enregistrée, une annulation, le démarrage du son.

Namplivi vous prévient aussi quand le son *sature*, c’est-à-dire quand il est trop fort et se déforme à l’entrée ou à la sortie. Pour ne plus l’entendre, décochez __Annoncer les saturations__ dans le menu __Options__. Pour y remédier, consultez [Corriger une saturation en sortie](#corriger-une-saturation-en-sortie).

### Relire les annonces dans le Journal {#relire-les-annonces-dans-le-journal}

Si une annonce vous a échappé, ouvrez le Journal. Il garde les 500 derniers événements depuis l’ouverture de Namplivi, même ceux qui n’ont pas été annoncés.

1. Appuyez sur **Ctrl+J**, ou choisissez __Journal__ dans le menu __Aide__. Vous arrivez sur l’événement le plus récent.
2. Parcourez la liste avec les flèches.
3. Appuyez sur __Entrée__ pour lire le texte complet d’un événement, et pour le copier.
4. Appuyez sur __Échap__ pour revenir là où vous étiez.

## Construire votre chaîne {#construire-votre-chaine}

Votre son se construit comme un pédalier. Chaque *bloc* est un ampli ou un effet. La *chaîne* est la suite de vos blocs. Votre guitare entre dans le premier, passe dans chacun et sort du dernier.

L’ordre change le son. Un delay après un ampli saturé répète un son saturé. Un delay avant cet ampli envoie ses échos dans la saturation.

Dans la chaîne, __Haut__ et __Bas__ passent d’un bloc à l’autre. Le bloc où vous êtes est le bloc sélectionné. Les commandes de ce chapitre agissent sur lui.

### Choisir un type de bloc {#choisir-un-type-de-bloc}

Namplivi propose douze types de blocs.

Pour le son de l’ampli et le timbre :

- __[NAM](#jouer-un-ampli-avec-un-bloc-nam).__ Reproduit un ampli ou une pédale réels à partir d’un fichier.
- __[Convolution](#convolution).__ Ajoute le son d’un baffle ou d’une pièce à partir d’un fichier.
- __[Égaliseur](#egaliseur).__ Monte ou baisse les graves, les médiums et les aigus.

Pour le niveau et la dynamique :

- __[Boost](#boost).__ Monte le niveau, par exemple pour pousser un ampli.
- __[Compresseur](#compresseur).__ Rapproche les notes fortes des notes faibles et les fait tenir plus longtemps.
- __[Noise gate](#noise-gate).__ Coupe le bruit quand vous ne jouez pas.

Pour l’espace :

- __[Delay](#delay).__ Répète ce que vous jouez, comme un écho.
- __[Réverbération](#reverberation).__ Place votre guitare dans une pièce ou une salle.
- __[Élargisseur stéréo](#elargisseur-stereo).__ Étale le son entre la gauche et la droite.

Pour le mouvement et la hauteur :

- __[Modulation](#modulation).__ Ajoute un chorus, un flanger, un phaser, un vibrato ou un trémolo.
- __[Pitch shifter](#pitch-shifter).__ Transpose le son vers le grave ou l’aigu.
- __[Harmoniseur](#harmoniseur).__ Ajoute une seconde voix dans la tonalité du morceau.

### Ajouter un bloc {#ajouter-un-bloc}

1. Dans la chaîne, sélectionnez le bloc qui doit précéder le nouveau.
2. Appuyez sur **Ctrl+B**, ou choisissez __Ajouter un bloc…__ dans le menu __Chaîne__.
3. Dans __Type__, choisissez un type de bloc.
4. Dans __Préréglage__, choisissez un son de départ. Gardez __Personnalisé__ pour partir des réglages par défaut.
5. Donnez un nom au bloc ou gardez le nom proposé.
6. Activez __Valider__.

Le nouveau bloc est sélectionné. Pour le mettre en tête de chaîne, appuyez sur **Alt+Haut** jusqu’à ce qu’il soit le premier.

Deux types demandent un fichier :

- __NAM.__ Le navigateur de modèles s’ouvre aussitôt. Choisissez-y [un modèle NAM](#charger-un-modele-nam), par exemple un ampli.
- __Convolution.__ Un navigateur s’ouvre aussi, pour choisir le fichier du baffle ou de la pièce.

Quand le son est en marche, vous y entendez chaque fichier à la place qu’aura le bloc dans la chaîne. Activez __Charger__ : le bloc est ajouté avec son fichier. Il en prend le nom, sauf si vous avez changé le nom proposé. __Échap__ ferme le navigateur sans ajouter de bloc.

Pour reprendre un bloc que vous avez déjà enregistré, consultez [Ajouter un bloc depuis un préréglage](#ajouter-un-bloc-depuis-un-prereglage).

### Aller aux réglages d’un bloc {#aller-aux-reglages-d-un-bloc}

1. Sélectionnez le bloc et appuyez sur __Entrée__.
2. Changez les réglages. Vous entendez le résultat dès qu’une valeur change.
3. Appuyez sur __Échap__ pour revenir au bloc.

Toutes les façons de changer une valeur sont dans [Régler un bloc](#regler-un-bloc).

### Désactiver un bloc {#desactiver-un-bloc}

Pour comparer votre son avec et sans un effet, sélectionnez le bloc et appuyez sur la **barre d’espace**. Sa case est décochée et le son le traverse sans changer. Appuyez de nouveau pour le réactiver : il a gardé ses réglages.

Dans la palette et les tableaux de raccourcis, cette commande s’appelle __Contourner / réactiver__.

### Déplacer un bloc {#deplacer-un-bloc}

**Alt+Haut** place le bloc avant le précédent, **Alt+Bas** après le suivant. Dans le menu __Bloc__, ces commandes s’appellent __Déplacer vers le haut__ et __Déplacer vers le bas__.

### Renommer un bloc {#renommer-un-bloc}

1. Sélectionnez le bloc et appuyez sur **F2**, la commande __Renommer…__.
2. Tapez un nom de 1 à 120 caractères, puis activez __Valider__.

Deux blocs de la chaîne ne peuvent pas porter le même nom, sauf s’ils sont dans des [voies](#jouer-plusieurs-sons-en-parallele) différentes. Quand vous ajoutez ou collez un bloc et que son nom est déjà pris, Namplivi lui ajoute un numéro.

### Copier un bloc {#copier-un-bloc}

1. Sélectionnez le bloc. Appuyez sur **Ctrl+C** pour le copier ou sur **Ctrl+X** pour le couper.
2. Sélectionnez le bloc qui doit le précéder.
3. Appuyez sur **Ctrl+V** pour le coller.

La copie garde les réglages et le modèle du bloc. Vous pouvez aussi la coller dans un autre onglet.

Collez le bloc avant d’ouvrir une autre chaîne : Namplivi oublie alors ce que vous avez copié. Pour reprendre un bloc dans une autre chaîne, [enregistrez-le comme préréglage](#enregistrer-un-bloc-comme-prereglage).

### Supprimer un bloc {#supprimer-un-bloc}

Appuyez sur __Suppr__, la commande __Supprimer__. **Ctrl+Z** vous rend le bloc.

### Annuler une modification {#annuler-une-modification}

**Ctrl+Z** annule et **Ctrl+Y** rétablit. Appuyez plusieurs fois sur **Ctrl+Z** pour remonter plus loin.

Vous pouvez annuler les changements de la chaîne comme ceux des réglages. Quand vous tenez une touche pour faire défiler une valeur, tout le mouvement s’annule en une fois. Chaque onglet garde ses propres étapes.

## Régler un bloc {#regler-un-bloc}

Tous les blocs se règlent de la même façon. Dans presque tous les effets, le premier réglage est la liste __Préréglage__, avec des sons prêts à jouer.

### Changer une valeur {#changer-une-valeur}

Pour un nombre :

- __Haut__ et __Bas__ le changent d’un petit pas.
- __Page précédente__ et __Page suivante__ le changent d’un grand pas.
- Vous pouvez aussi taper une valeur, puis appuyer sur __Entrée__ ou __Tab__. L’unité est facultative. __Échap__ abandonne ce que vous avez tapé.

Pour une liste, appuyez sur __Haut__ ou __Bas__. **Alt+Bas** l’ouvre.

Pour une case, appuyez sur la **barre d’espace**.

Pour connaître les limites d’un réglage, appuyez sur **F1**. Namplivi les dit, avec les pas et l’unité.

### Lire les unités {#lire-les-unites}

- **Décibels (dB).** Mesurent un niveau. À 0 dB, rien ne change. Une valeur positive monte le son, une valeur négative le baisse.
- **Décibels pleine échelle (dBFS).** Mesurent un niveau par rapport au maximum possible, qui vaut 0. Plus la valeur est négative, plus le son est faible. Vous les trouvez dans les seuils du compresseur et du noise gate.
- **Millisecondes (ms).** Mesurent une durée. 1000 ms font une seconde.
- **Hertz (Hz).** Mesurent une fréquence, c’est-à-dire la hauteur d’un son, du grave à l’aigu. Dans une modulation, ils mesurent une vitesse : 1 Hz fait un aller-retour par seconde.
- **Battements par minute.** Mesurent un tempo, dans le delay.
- **Pour cent (%).** Mesurent une part, comme celle d’un effet dans le son.

### Doser un effet avec Mélange {#doser-un-effet-avec-melange}

Beaucoup de blocs ont un réglage __Mélange__. À 0 %, vous entendez seulement le son d’origine. À 100 %, vous entendez seulement l’effet.

Dans la plupart des blocs, les deux sons jouent à plein niveau à 50 %. En dessous, c’est l’effet qui baisse. Au-dessus, c’est le son d’origine. La [modulation](#modulation) fait exception : l’un baisse à mesure que l’autre monte.

### Comprendre un réglage grisé {#comprendre-un-reglage-grise}

Un réglage grisé ne sert pas dans le mode choisi. __Tab__ le saute. Sa valeur est conservée pour quand vous changerez de mode. Par exemple, la durée d’un delay est grisée quand ses échos suivent le tempo.

### Rétablir les réglages {#retablir-les-reglages}

Pour repartir d’un réglage connu, sélectionnez le bloc et choisissez __Rétablir les réglages__ dans le menu __Bloc__. Le bouton du même nom se trouve juste après le dernier réglage du bloc.

Le résultat dépend de la liste __Préréglage__ :

- **La liste est sur Personnalisé, ou le bloc n’a pas cette liste.** Les réglages reviennent à leur valeur de départ. Dans un égaliseur, par exemple, chaque zone revient à 0 dB. __Type__ y revient aussi : une modulation redevient un chorus.
- **La liste est sur un préréglage.** Le bloc garde les valeurs de ce préréglage. Les réglages dont il ne s’occupe pas reviennent à leur valeur de départ.

La liste passe à __Personnalisé__ dès que vous changez une valeur du préréglage. Pour retrouver ce préréglage, choisissez-le de nouveau dans la liste. Pour retrouver un préréglage que vous avez enregistré, [chargez-le de nouveau](#charger-un-prereglage-dans-un-bloc).

Le bloc garde son nom, son modèle ou sa réponse impulsionnelle, et il reste activé ou désactivé. Un bloc NAM qui a un modèle garde aussi son __Mode de sortie NAM__. **Ctrl+Z** vous rend vos réglages.

Pour un harmoniseur, Namplivi peut d’abord vous poser une question : consultez [Rétablir les réglages de l’harmoniseur](#retablir-les-reglages-de-l-harmoniseur).

### Utiliser les réglages compacts {#utiliser-les-reglages-compacts}

Les réglages compacts remplacent tous les champs d’un bloc par un seul contrôle. Vous passez d’un réglage à l’autre avec les flèches, sans __Tab__.

Pour changer de présentation, appuyez sur **Ctrl+E**, ou cochez __Réglages compacts__ dans le menu __Options__. Ce choix vaut pour toute l’application.

1. Sélectionnez un bloc et appuyez sur __Tab__ pour aller au contrôle.
2. Choisissez un réglage avec __Gauche__ et __Droite__. Ceux qui ne servent pas dans le mode choisi n’apparaissent pas.
3. Changez sa valeur :
   - __Haut__ et __Bas__ la changent d’un petit pas. Dans une liste, ils changent le choix. Pour une case, __Haut__ coche et __Bas__ décoche.
   - __Page précédente__ et __Page suivante__ la changent d’un grand pas.
   - __Origine__ et __Fin__ la mettent à ses limites.
   - Pour taper un nombre, commencez simplement à l’écrire, ou appuyez sur __Entrée__.
4. Appuyez sur __Échap__ pour revenir au bloc.

Depuis ce contrôle, __Tab__ mène au bouton [__Rétablir les réglages__](#retablir-les-reglages).

## Jouer un ampli avec un bloc NAM {#jouer-un-ampli-avec-un-bloc-nam}

NAM est l’abréviation de Neural Amp Modeler. Un *modèle NAM* est un fichier `.nam` qui reproduit le son d’un ampli ou d’une pédale réels. Quelqu’un a enregistré l’appareil avec ses boutons dans une position donnée, et le modèle rejoue cette position.

Certains modèles contiennent l’ampli seul. D’autres contiennent aussi son *baffle*, c’est-à-dire l’enceinte. Un ampli saturé sans baffle sonne dur et bourdonnant : [ajoutez-lui un baffle](#ajouter-un-baffle).

### Essayer les modèles fournis {#essayer-les-modeles-fournis}

Namplivi est livré avec sept modèles :

- Fender Deluxe Reverb
- Marshall JCM800 Clean
- Peavey 5150
- RiffSmith Clean
- RiffSmith Distorted
- RiffSmith Bass Clean
- RiffSmith Bass Distorted

Pour passer de l’un à l’autre, allez aux réglages d’un bloc qui joue l’un d’eux et changez __Modèle__. Chaque choix charge le modèle aussitôt. Vous comparez de la même façon les modèles de n’importe quel dossier.

Ils se trouvent dans `Documents\Namplivi\Models\examples`. À chaque démarrage, Namplivi remet en place ceux que vous avez changés ou supprimés.

### Charger un modèle NAM {#charger-un-modele-nam}

Quand vous [ajoutez un bloc NAM](#ajouter-un-bloc), le navigateur de modèles s’ouvre de lui-même. Pour changer le modèle d’un bloc déjà dans la chaîne :

1. Sélectionnez le bloc NAM.
2. Appuyez sur **Ctrl+M**, ou choisissez __Choisir le modèle NAM du bloc…__ dans le menu __Bloc__. Le navigateur de modèles s’ouvre sur la liste.
3. Parcourez les modèles avec les flèches. Vous entendez chacun à la place de celui du bloc.
4. Appuyez sur __Entrée__, ou activez __Charger__. __Échap__ ferme sans rien changer.

Pour trouver d’autres modèles, [téléchargez-en sur TONE3000](#telecharger-des-sons-sur-tone3000).

### Trouver un modèle dans vos dossiers {#trouver-un-modele-dans-vos-dossiers}

Le navigateur affiche les modèles d’un dossier et de ses sous-dossiers. Il rouvre le dernier dossier utilisé.

- **Chercher par mot.** Appuyez sur **Ctrl+F**, puis tapez des mots du nom, du dossier ou des détails du modèle. __Bas__ ramène à la liste.
- **Changer de dossier.** Appuyez sur **Ctrl+L**, tapez son chemin, puis appuyez sur __Entrée__. Vous pouvez aussi activer __Choisir un dossier…__, ou parcourir __Arborescence des dossiers__, juste avant la liste, et appuyer sur __Entrée__ sur le bon dossier. Quitter l’arborescence avec __Tab__ fait de même, sauf pour un disque entier.
- **Relire le dossier.** Si vous venez d’y ajouter des fichiers, appuyez sur **Ctrl+R** ou activez __Actualiser__.
- **Ouvrir un seul fichier.** Activez __Ouvrir un fichier…__.

__Détails du modèle__ affiche ce que son auteur a indiqué : le nom, le type de matériel, les niveaux. __Inconnu__ signifie que le fichier ne le dit pas.

### Écouter un modèle avant de le charger {#ecouter-un-modele-avant-de-le-charger}

- __Préécoute.__ Joue le modèle sélectionné dès que vous vous arrêtez dessus. Elle est cochée au départ.
- __Écouter seul.__ Pendant la préécoute, joue le bloc sans le reste de la chaîne. Vous entendez l’ampli sans vos effets.

Namplivi retient ces deux choix. Rien ne change dans votre chaîne tant que vous n’avez pas chargé le modèle.

### Choisir la taille d’un modèle {#choisir-la-taille-d-un-modele}

Certains fichiers contiennent un modèle en plusieurs tailles. La liste __Taille du modèle à charger__ apparaît alors. Au départ, la plus complète est choisie. Une taille allégée demande moins de calcul à l’ordinateur et sonne un peu moins bien. Prenez-la si [le son craque](#le-son-craque).

### Charger un modèle qui ne dit pas sa fréquence {#charger-un-modele-qui-ne-dit-pas-sa-frequence}

Un modèle est fait pour une fréquence d’échantillonnage, c’est-à-dire un nombre de mesures du son par seconde. Namplivi joue à 48 000 Hz.

- **Le modèle indique une autre fréquence.** Namplivi le refuse : son timbre ne serait pas le bon.
- **Le modèle n’indique rien.** Namplivi demande votre accord et s’en souvient pour ce fichier. La plupart du temps, vous pouvez accepter. Si le son vous paraît trop sombre ou trop strident, essayez un autre modèle.

Si vous étiez en train d’ajouter un bloc NAM, un modèle refusé n’ajoute aucun bloc.

### Régler un bloc NAM {#regler-un-bloc-nam}

- __Gain d’entrée.__ Pousse votre guitare dans l’ampli, de -60 à 24 dB. Plus vous montez, plus il sature.
- __Volume de sortie.__ Règle le niveau du bloc, de -40 à 40 dB, sans changer sa saturation.
- __Basses__, __Médiums__ et __Aigus.__ Changent le timbre, de 0 à 10. À 5, ils laissent le son tel quel.
- __Modèle.__ Charge un autre modèle du même dossier. Ce réglage apparaît quand le bloc a un modèle.
- __Mode de sortie NAM.__ Consultez [Choisir entre Brut et Normalisé](#choisir-entre-brut-et-normalise).
- __Mélange entrée / modèle.__ Ajoute le son qui entre dans le bloc à celui du modèle. À 100 %, la valeur de départ, vous entendez le modèle seul. Baissez-la pour garder une part du son direct, comme on le fait souvent avec une basse.

### Choisir entre Brut et Normalisé {#choisir-entre-brut-et-normalise}

Les modèles n’ont pas tous été enregistrés au même niveau. __Mode de sortie NAM__ vous laisse le choix :

- __Normalisé.__ Ramène tous les modèles à peu près au même volume. Vous comparez des amplis sans que le plus fort paraisse le meilleur.
- __Brut.__ Joue le modèle au niveau de l’enregistrement.

Quand vous chargez un modèle, Namplivi choisit __Brut__ pour une pédale et __Normalisé__ pour le reste. Si vous changez ce réglage, le bloc garde votre choix pour les modèles suivants.

__Normalisé__ n’est pas disponible tant que le bloc n’a pas de modèle, ou quand Namplivi ne peut pas mesurer le volume du modèle.

### Placer une pédale devant un ampli {#placer-une-pedale-devant-un-ampli}

1. [Ajoutez un bloc](#ajouter-un-bloc) NAM avant celui de l’ampli. Le navigateur de modèles s’ouvre.
2. Chargez un modèle de pédale.
3. Vérifiez que __Mode de sortie NAM__ est sur __Brut__. Tous les fichiers ne disent pas qu’ils contiennent une pédale.

En __Brut__, la pédale pousse l’ampli comme son auteur l’a réglée. Pour des niveaux encore plus fidèles, consultez [Indiquer le niveau maximal de votre interface](#indiquer-le-niveau-maximal-de-votre-interface).

### Ajouter un baffle {#ajouter-un-baffle}

Une *réponse impulsionnelle* est un fichier WAV qui contient l’empreinte sonore d’un baffle, d’une pièce ou d’un appareil. On l’appelle souvent IR. Un bloc NAM peut en jouer une juste après son modèle.

1. Sélectionnez le bloc NAM.
2. Appuyez sur **Ctrl+R**, ou choisissez __Choisir une réponse impulsionnelle…__ dans le menu __Bloc__.
3. Parcourez la liste. Cette fenêtre s’utilise comme [le navigateur de modèles](#trouver-un-modele-dans-vos-dossiers). __Écouter seul__ y joue la réponse avec le modèle du bloc.
4. Activez __Charger__.

Si vous n’avez pas de baffle, [téléchargez-en sur TONE3000](#telecharger-des-sons-sur-tone3000), avec le type __Réponses impulsionnelles__.

Appuyez de nouveau sur **Ctrl+R** pour changer de baffle. **Ctrl+Maj+I**, la commande __Retirer la réponse impulsionnelle__, vous rend l’ampli seul.

N’ajoutez pas de baffle à un modèle qui en contient déjà un. Le type de matériel, dans les détails du modèle, l’indique souvent.

Pour régler le baffle à part, ou en utiliser un pour plusieurs amplis, ajoutez plutôt un bloc [__Convolution__](#convolution).

### Utiliser vos propres réponses impulsionnelles {#utiliser-vos-propres-reponses-impulsionnelles}

Namplivi accepte les fichiers WAV mono ou stéréo, de 8 à 192 kHz, en 16, 24 ou 32 bits. Un fichier ne doit pas dépasser 32 Mo ni 20 secondes, sans compter le silence de la fin.

Placez-les dans `Documents\Namplivi\Impulse responses` pour les retrouver facilement.

## Ajouter des effets {#ajouter-des-effets}

Pour chaque effet, partez d’un préréglage proche de votre idée, puis ajustez-le. La liste __Préréglage__ affiche __Personnalisé__ dès que vous changez une valeur du préréglage.

Les effets vont dans l’ordre que vous voulez. Voici un point de départ courant :

1. Noise gate, compresseur, pitch shifter
2. Boost ou pédale
3. Ampli et baffle
4. Égaliseur, modulation, delay, réverbération

### Boost {#boost}

Le boost monte le niveau, par exemple pour un solo. Placé avant un ampli, il le fait saturer davantage. Placé après, il monte surtout le volume.

Pour en ajouter un, appuyez sur **Ctrl+Maj+O** ou choisissez __Ajouter un boost…__ dans le menu __Chaîne__.

#### Préréglages du boost {#prereglages-du-boost}

- __Boost clair.__ Monte tout le son de 5 dB.
- __Boost d’aigus.__ Baisse les graves et monte les aigus de 9 dB.
- __Boost de médiums.__ Monte les médiums de 7 dB et baisse un peu les graves et les aigus.

#### Réglages du boost {#reglages-du-boost}

- __Type.__ Change le caractère du boost. __Propre__ monte seulement le niveau. __Aigus__ coupe les graves. __Médiums__ renforce les médiums. Ces deux derniers saturent doucement.
- __Gain d’entrée.__ Monte ou baisse le son, de -60 à 24 dB. Un nouveau boost part de 6 dB.

#### Remplacer un boost par le modèle d’une pédale {#remplacer-un-boost-par-le-modele-d-une-pedale}

Pour jouer une pédale réelle à la place du boost, sélectionnez-le, appuyez sur **Ctrl+M** et chargez un modèle. Le boost devient un [bloc NAM](#regler-un-bloc-nam) et garde son gain. **Ctrl+Z** vous rend le boost.

### Compresseur {#compresseur}

Le compresseur baisse les notes fortes pour les rapprocher des faibles. Votre jeu devient plus régulier et les notes tiennent plus longtemps. On le place souvent au début de la chaîne, avant l’ampli.

Pour en ajouter un, appuyez sur **Ctrl+Maj+C** ou choisissez __Ajouter un compresseur…__ dans le menu __Chaîne__.

#### Préréglages du compresseur {#prereglages-du-compresseur}

Pour lisser le jeu :

- __Léger.__ Adoucit un son clair sans se faire remarquer.
- __Rythmique régulière.__ Égalise un accompagnement et laisse passer l’attaque du médiator.
- __Basse régulière.__ Tient une ligne de basse à un niveau constant.

Pour transformer le jeu :

- __Sustain.__ Fait tenir les notes.
- __Long sustain.__ Les fait tenir encore plus, dans l’esprit d’une pédale.
- __Squash.__ Écrase franchement l’attaque, comme en funk ou en country.
- __Limiteur.__ Retient seulement les pointes les plus fortes.

Un préréglage choisit aussi le type : __Pédale__ pour __Rythmique régulière__ et __Long sustain__, __Studio__ pour les autres.

#### Choisir le type de compresseur {#choisir-le-type-de-compresseur}

- __Pédale.__ Quatre réglages simples. C’est le type de départ.
- __Studio.__ Tous les réglages d’un compresseur de studio.

Les réglages affichés changent avec __Type__. Chaque type garde ses valeurs quand vous passez à l’autre.

#### Réglages du type Pédale {#reglages-du-type-pedale}

- __Sustain.__ Règle combien le son est compressé, de 0 à 10. Plus vous montez, plus les notes tiennent.
- __Attaque.__ __Rapide__ retient le début des notes. __Lente__ laisse passer le coup de médiator.
- __Mélange.__ Dose le son d’origine et le son compressé.
- __Niveau.__ Monte ou baisse le résultat de 24 dB au plus. Montez-le si l’effet rend la guitare trop discrète.

#### Réglages du type Studio {#reglages-du-type-studio}

- __Seuil.__ Le niveau à partir duquel le compresseur agit, de -60 à 0 dBFS. Plus il est bas, plus le compresseur agit souvent.
- __Ratio.__ La force de la compression, de 1 à 20. À 4, un son qui dépasse le seuil de 4 dB n’en dépasse plus que de 1. À 1, rien ne change.
- __Attaque.__ Le temps que met le compresseur à réagir, de 0,1 à 100 ms. Une valeur plus longue laisse passer le coup de médiator.
- __Relâchement.__ Le temps qu’il met à s’arrêter, de 10 à 2000 ms. Avec une valeur très courte, vous pouvez entendre le volume remonter entre les notes.
- __Gain de sortie.__ Monte ou baisse le résultat de 24 dB au plus, pour compenser le niveau perdu.
- __Mélange.__ Dose le son d’origine et le son compressé. Les préréglages n’y touchent pas.

### Noise gate {#noise-gate}

Le noise gate fait taire le souffle et le ronflement dans les silences, et s’ouvre dès que vous jouez. Placez-le de préférence au début de la chaîne : un ampli saturé remonte le bruit et rend le tri plus difficile.

Pour en ajouter un, appuyez sur **Ctrl+Maj+G** ou choisissez __Ajouter un noise gate…__ dans le menu __Chaîne__.

#### Préréglages du noise gate {#prereglages-du-noise-gate}

- __Noise gate doux.__ Se ferme lentement et baisse le bruit sans le supprimer. Il convient à un son clair.
- __Noise gate serré.__ Se ferme vite et coupe presque tout, pour des arrêts nets sur un son saturé.

#### Réglages du noise gate {#reglages-du-noise-gate}

- __Seuil.__ Le niveau à partir duquel le son passe, de -100 à 0 dBFS. Montez-le jusqu’à ce que le bruit disparaisse. Si la fin de vos notes est coupée, baissez-le.
- __Maintien.__ Garde le passage ouvert un moment après la note, de 0 à 200 ms.
- __Relâchement.__ Le temps que met ensuite le son à s’éteindre, de 5 à 500 ms.
- __Plage.__ De combien le bruit est baissé, de 20 à 80 dB. À 80 dB, il est pratiquement coupé.

### Égaliseur {#egaliseur}

L’égaliseur corrige le timbre : enlever un excès de graves, ajouter de la clarté, faire ressortir un solo. Placé après l’ampli, il change le son final. Placé avant, il change la façon dont l’ampli sature.

Pour en ajouter un, appuyez sur **Ctrl+Maj+E** ou choisissez __Ajouter un égaliseur…__ dans le menu __Chaîne__.

#### Préréglages de l’égaliseur {#prereglages-de-l-egaliseur}

- __Plus de présence.__ Monte les aigus et baisse un peu le bas du son.
- __Basses plus serrées.__ Retire des graves et ajoute un peu de médiums.
- __Médiums pour solo.__ Fait ressortir la guitare au milieu des autres instruments.

#### Réglages de l’égaliseur {#reglages-de-l-egaliseur}

L’égaliseur découpe le son en six zones, du grave à l’aigu : un plateau grave, les bandes 2 à 5 et un plateau aigu. Le plateau grave agit sur tout ce qui est sous sa fréquence, le plateau aigu sur tout ce qui est au-dessus. Une bande agit autour de sa fréquence.

- **Fréquence.** Place la zone, de 20 à 20000 Hz. Au départ, les zones sont à 100, 250, 650, 1600, 3500 et 8000 Hz.
- **Gain.** Monte ou baisse la zone de 15 dB au plus. À 0 dB, la valeur de départ, elle ne change rien.
- __Largeur.__ Pour les quatre bandes seulement, de 0,1 à 10. Une valeur basse touche une large zone, une valeur haute une zone étroite.

Chaque champ dit sa zone. Pour la bande 2, vous trouvez __Fréquence, bande 2__, __Gain, bande 250 Hz__ et __Largeur, bande 250 Hz__. Ces deux derniers noms suivent la fréquence que vous choisissez.

#### Trouver une fréquence gênante {#trouver-une-frequence-genante}

1. Baissez d’abord le volume de votre casque ou de vos enceintes.
2. Montez nettement le gain d’une bande.
3. Jouez en déplaçant sa fréquence, jusqu’à ce que le défaut ressorte.
4. Baissez le gain de cette bande sous 0 dB.

### Modulation {#modulation}

La modulation met le son en mouvement. Un seul bloc réunit huit effets : deux chorus, un flanger, un phaser, un vibrato et trois trémolos.

Pour en ajouter une, appuyez sur **Ctrl+Maj+M** ou choisissez __Ajouter une modulation…__ dans le menu __Chaîne__.

#### Préréglages de la modulation {#prereglages-de-la-modulation}

- __Chorus lent.__ Épaissit doucement un son clair.
- __Phaser lent.__ Fait tourner le timbre peu à peu.
- __Trémolo d’ampli.__ Fait battre le volume, comme sur certains vieux amplis.

#### Choisir l’effet de modulation {#choisir-l-effet-de-modulation}

Dans __Type__, choisissez un effet :

- __Chorus.__ Ajoute une copie du son un peu désaccordée, comme si deux guitares jouaient ensemble.
- __Chorus à trois voix.__ La même idée, avec un son plus large et plus dense.
- __Flanger.__ Balaie le son avec un effet de souffle métallique.
- __Phaser.__ Balaie le son avec un effet plus doux et tournoyant.
- __Vibrato.__ Fait onduler la hauteur des notes.
- __Trémolo optique.__ Fait varier le volume.
- __Trémolo de polarisation.__ Fait aussi varier le volume, à la manière d’un ampli à lampes qui sature légèrement.
- __Trémolo harmonique.__ Fait varier les graves et les aigus en sens contraire.

Les deux chorus sont toujours en stéréo.

#### Réglages communs à toutes les modulations {#reglages-communs-a-toutes-les-modulations}

- __Vitesse.__ Le rythme du mouvement, de 0,05 à 10 Hz.
- __Profondeur.__ L’ampleur du mouvement, de 0 à 100 %.
- __Âge.__ Imite l’usure d’un vieil appareil, de 0 à 100 %. Plus vous montez, plus le mouvement devient irrégulier. Les chorus, le flanger et le vibrato deviennent aussi plus sombres et plus bruités. À 0 %, l’effet est propre.

#### Réglages propres à certaines modulations {#reglages-propres-a-certaines-modulations}

Un réglage qui ne sert pas à l’effet choisi est grisé.

- __Mélange.__ Dose le son d’origine et l’effet, pour les chorus, le flanger et le phaser. À 50 %, le mouvement du flanger et du phaser est le plus marqué.
- __Réinjection.__ Renvoie le son dans l’effet, de -95 à 95 %, pour le flanger et le phaser. Plus vous vous éloignez de 0, plus l’effet résonne. Une valeur négative donne une autre couleur.
- __Manual.__ La zone que balaie le flanger, de 0,2 à 10 ms. Une valeur courte sonne aiguë et métallique, une valeur longue plus grave et plus creuse.
- __Étages.__ L’épaisseur du phaser : __4 étages__, __6 étages__, __8 étages__ ou __12 étages__.
- __Largeur.__ Écarte les voix des chorus entre la gauche et la droite. À 0 %, elles restent au centre. Les préréglages n’y touchent pas.
- __Drive.__ Pousse le son dans l’effet pour le faire saturer, à peu près au même volume. Il agit sur tous les types, sauf __Trémolo optique__ et __Trémolo harmonique__.
- __Compandeur.__ Fait respirer l’effet avec votre jeu, pour les chorus, le flanger et le vibrato. Plus vous montez, plus le bruit de fond de l’effet monte et descend avec vos notes.

### Delay {#delay}

Le delay répète ce que vous jouez : un seul écho court pour épaissir le son, un rythme calé sur le morceau ou de longues nappes derrière un solo. Placez-le de préférence après l’ampli, pour que les échos restent nets.

Pour en ajouter un, appuyez sur **Ctrl+Maj+D** ou choisissez __Ajouter un delay…__ dans le menu __Chaîne__.

#### Préréglages du delay {#prereglages-du-delay}

Échos libres :

- __Slapback.__ Un écho court et presque unique, juste après la note. Il épaissit le son, comme souvent en rockabilly et en country.
- __Écho à bande.__ Des répétitions assombries, avec des médiums en avant.
- __Vieil écho à bande.__ La même idée, plus sombre et plus espacée.
- __Analogique.__ Les répétitions les plus sombres de la liste. Elles se fondent derrière la guitare.
- __Ambiance.__ De longs échos nombreux, étalés en stéréo, pour des nappes.
- __Delay discret pour solo.__ Quelques échos en retrait, pour donner de l’ampleur à un solo sans l’encombrer.

Échos calés sur le tempo. Indiquez ensuite [le tempo de votre morceau](#caler-les-echos-sur-le-tempo) :

- __Noires.__ Un écho à chaque temps.
- __Croches pointées.__ Un écho toutes les trois doubles croches. Jouez des croches régulières : les échos tombent entre vos notes.
- __Croches pointées larges.__ Le même rythme, d’un côté à l’autre.
- __Croches en ping-pong.__ Un écho à chaque croche, d’un côté à l’autre.

Un préréglage ne change ni le tempo, ni les réglages fins de la stéréo, ni ceux du modèle NAM des échos.

#### Régler la durée et le nombre des échos {#regler-la-duree-et-le-nombre-des-echos}

- __Durée.__ Le temps entre une note et son écho, de 1 à 2000 ms. Vers 100 ms, l’écho suit la note de très près. À partir de 300 ms, vous l’entendez bien séparé. Un nouveau delay part de 400 ms.
- __Réinjection.__ La part de chaque écho qui repart pour en créer un autre, de 0 à 95 %. À 0 %, vous entendez un seul écho. Plus vous montez, plus les répétitions durent. La valeur de départ est 25 %.
- __Mélange.__ Dose la guitare et les échos. La valeur de départ, 25 %, laisse la guitare devant.

#### Caler les échos sur le tempo {#caler-les-echos-sur-le-tempo}

1. Cochez __Synchro au tempo__. __Durée__ devient grisée.
2. Dans __Valeur de note__, choisissez un rythme, de la ronde à la triple croche. Les valeurs pointées et les triolets sont aussi dans la liste.
3. Dans __Tempo__, tapez le tempo du morceau, de 20 à 300 battements par minute.

Dans un logiciel de musique, le delay suit le tempo du logiciel. Le réglage __Tempo__ sert seulement quand le logiciel n’en donne pas.

La durée d’un écho ne dépasse jamais 2 secondes. À un tempo de 60, une ronde durerait 4 secondes : elle est donc raccourcie.

#### Placer les échos en stéréo {#placer-les-echos-en-stereo}

__Mode__ dit comment les échos occupent la gauche et la droite :

- __Normal.__ Les échos restent à la place du son d’origine.
- __Ping-pong.__ Les échos passent d’un côté à l’autre, en commençant par la gauche.
- __Décalage.__ Chaque écho arrive d’un côté un peu avant l’autre. La gauche est en avance.

D’autres réglages précisent le mode choisi :

- __Largeur.__ Écarte les échos des deux côtés, en __Ping-pong__ et en __Décalage__. À 100 %, ils vont jusqu’au bout. À 0 %, ils se rejoignent au centre.
- __Premier écho à droite.__ Fait partir les échos de la droite, en __Ping-pong__.
- __Écart.__ Le retard d’un côté sur l’autre au premier écho, de 0 à 1000 ms, en __Décalage__. Il grandit à chaque répétition. Une petite valeur, comme les 20 ms de départ, élargit l’écho. Une grande valeur le dédouble.
- __Droite en avance.__ Fait arriver l’écho de droite en premier, en __Décalage__.

#### Changer le timbre des échos {#changer-le-timbre-des-echos}

Ces réglages agissent seulement sur les échos. Leur effet se renforce à chaque répétition : le troisième écho est plus transformé que le premier.

Commencez par ces deux-là. Ils suffisent souvent pour que les échos se fondent derrière la guitare :

- __Coupe-haut des répétitions.__ Retire les aigus au-dessus de la fréquence choisie, de 1000 à 20000 Hz. Essayez 4000 Hz pour des échos sombres. À 20000 Hz, il est désactivé.
- __Coupe-bas des répétitions.__ Retire les graves sous la fréquence choisie, de 20 à 1000 Hz. Essayez 150 Hz si les échos brouillent le son. À 20 Hz, il est désactivé.

Pour aller plus loin, trois zones se montent ou se baissent de 12 dB au plus. À 0 dB, une zone ne change rien.

- **Les graves.** __Gain du plateau grave__ agit sous __Fréquence du plateau grave__, de 50 à 500 Hz.
- **Les médiums.** __Gain de la bande médium__ agit autour de __Fréquence de la bande médium__, de 200 à 5000 Hz. __Largeur de la bande médium (Q)__ va de 0,3 à 4 : une valeur basse touche une large zone, une valeur haute une zone étroite.
- **Les aigus.** __Gain du plateau aigu__ agit au-dessus de __Fréquence du plateau aigu__, de 1000 à 10000 Hz.

Attention si __Réinjection__ est déjà haute : une zone que vous montez regagne du niveau à chaque répétition, et les échos peuvent ne plus s’éteindre. Baissez alors __Réinjection__ ou le gain de cette zone.

#### Faire passer les échos dans un modèle NAM {#faire-passer-les-echos-dans-un-modele-nam}

Les échos peuvent passer dans un modèle d’ampli ou de pédale. Ils se déforment un peu plus à chaque répétition. Votre guitare n’y passe pas.

1. Sélectionnez le delay et appuyez sur **Ctrl+M**.
2. Sélectionnez un modèle, puis activez __Charger__.

Deux réglages deviennent alors disponibles, de -24 à 24 dB. Le « modèle de boucle » est celui que vous venez de charger dans le delay.

- __Gain d’entrée du modèle de boucle.__ Pousse les échos dans le modèle. Plus vous montez, plus ils saturent.
- __Niveau du modèle de boucle.__ Monte ou baisse les échos à la sortie du modèle.

Pour revenir à des échos sans modèle, choisissez __Retirer le modèle de boucle du delay__ dans le menu __Bloc__.

### Réverbération {#reverberation}

La réverbération donne de l’espace à votre guitare, d’une petite pièce à une nappe immense. On la place souvent en dernier.

Pour en ajouter une, appuyez sur **Ctrl+Maj+R** ou choisissez __Ajouter une réverbération…__ dans le menu __Chaîne__.

#### Préréglages de la réverbération {#prereglages-de-la-reverberation}

Pour accompagner discrètement :

- __Petite pièce.__ Une pièce courte et naturelle.
- __Ressort d’ampli.__ Un ressort bref, comme celui de beaucoup d’amplis.
- __Plaque courte.__ Une réverbération brève, pour une rythmique.

Pour un espace plus présent :

- __Ressort surf.__ Un ressort très marqué, comme dans la musique surf.
- __Grande plaque.__ Une réverbération longue et dense.
- __Hall.__ Une salle de concert.
- __Nappe d’ambiance.__ Une réverbération très longue, aussi forte que la guitare.

#### Réglages de la réverbération {#reglages-de-la-reverberation}

- __Type.__ L’espace ou l’appareil imité : __Numérique__, __Pièce__, __Plaque__, __Ressort__ ou __Hall__.
- __Persistance.__ La durée, de 0 à 100 %. Pour une très longue durée, prenez le type __Numérique__ ou __Plaque__.
- __Amortissement des aigus.__ La vitesse à laquelle les aigus s’éteignent, de 0 à 100 %. Plus vous montez, plus la réverbération devient sombre.
- __Mélange.__ Dose la guitare et la réverbération. La valeur de départ est 25 %.
- __Largeur.__ Étale la réverbération entre la gauche et la droite. À 0 %, elle reste au centre. Votre guitare ne bouge pas.

### Convolution {#convolution}

Un bloc Convolution joue une [réponse impulsionnelle](#ajouter-un-baffle), l’empreinte sonore d’un baffle, d’une pièce ou d’un appareil. Il sert à placer et régler un baffle à part, ou à retrouver l’acoustique d’un lieu réel. C’est le seul effet sans préréglages.

#### Ajouter une convolution {#ajouter-une-convolution}

1. Sélectionnez le bloc qui doit la précéder. Pour un baffle, c’est l’ampli.
2. Choisissez __Ajouter une convolution…__ dans le menu __Chaîne__.
3. Sélectionnez un fichier, puis activez __Charger__. Le bloc prend le nom du fichier.

Dans cette fenêtre, __Écouter seul__ joue la réponse derrière l’ampli qui la précède, sans le reste de la chaîne. Sans ampli avant elle, cette case est grisée et vous entendez la chaîne entière.

Pour changer de fichier, sélectionnez le bloc et appuyez sur **Ctrl+R**.

#### Réglages de la convolution {#reglages-de-la-convolution}

- __Niveau.__ Monte ou baisse la réponse impulsionnelle de 24 dB au plus. Le son d’origine ne change pas.
- __Mélange.__ Dose le son d’origine et la réponse. Pour un baffle, Namplivi part de 100 % : gardez cette valeur, sinon vous entendez aussi l’ampli sans baffle. Pour une pièce, il part de 25 %.

### Élargisseur stéréo {#elargisseur-stereo}

L’élargisseur étale un son mono entre la gauche et la droite, et garde les graves au centre. Placez-le en général à la fin de la chaîne. Un son déjà stéréo garde ses deux côtés.

Pour en ajouter un, choisissez __Ajouter un élargisseur stéréo…__ dans le menu __Chaîne__.

#### Préréglages de l’élargisseur {#prereglages-de-l-elargisseur}

- __Léger élargissement.__ Ouvre un peu le son.
- __Élargissement pour casque.__ L’ouvre nettement, pour jouer au casque.

#### Réglages de l’élargisseur {#reglages-de-l-elargisseur}

- __Largeur.__ L’étalement du son, de 0 à 100 %. À 0 %, il ne change pas.
- __Fréquence de séparation.__ La limite entre les graves, qui restent au centre, et le reste, qui s’étale. Elle va de 32,5 à 520 Hz.

### Pitch shifter {#pitch-shifter}

Le pitch shifter change la hauteur de tout ce que vous jouez, accords compris. Il permet de jouer un demi-ton plus bas sans vous réaccorder, ou de doubler votre guitare à l’octave. Placez-le en général au début de la chaîne.

Pour en ajouter un, choisissez __Ajouter un pitch shifter…__ dans le menu __Chaîne__. Sans préréglage, il ne transpose rien tant que vous n’avez pas changé __Transposition__.

#### Préréglages du pitch shifter {#prereglages-du-pitch-shifter}

Ces préréglages transposent la guitare. Vous n’entendez plus le son d’origine :

- __Un demi-ton plus bas__
- __Un ton plus bas__
- __Octave en dessous__
- __Octave au-dessus__

Ces préréglages gardent votre guitare et ajoutent un second son, plus discret :

- __Doublure à l’octave__
- __Doublure à l’octave grave__, comme une pédale d’octave
- __Doublure à la quinte__
- __Doublure à la quarte__
- __Doublure à la tierce majeure__
- __Doublure à la tierce mineure__

Une doublure garde toujours le même écart. Une tierce ne tombe donc juste que sur certaines notes de la gamme. Pour une voix qui suit la tonalité, prenez l’[harmoniseur](#harmoniseur).

#### Réglages du pitch shifter {#reglages-du-pitch-shifter}

- __Transposition.__ Le changement de hauteur, de -24 à 24 demi-tons. Douze demi-tons font une octave. __Page précédente__ et __Page suivante__ changent d’une octave. Vous pouvez taper une fraction de demi-ton, comme 0,1.
- __Fenêtre d’analyse.__ La longueur de son que le bloc examine : 20, 30, 40 ou 60 ms. Une valeur longue suit mieux les notes graves, mais retarde plus le son.
- __Mélange.__ Dose la guitare et le son transposé.
- __Caler l’attaque pour la réécoute.__ Pour jouer en direct, laissez cette case décochée : le retard est plus court. Pour enregistrer dans un logiciel de musique, cochez-la : la note tombe en place à la réécoute. Elle est décochée au départ dans Namplivi, et cochée dans un logiciel de musique.

### Harmoniseur {#harmoniseur}

L’harmoniseur ajoute une seconde voix à vos solos, comme deux guitares qui jouent à la tierce. Vous lui indiquez la gamme du morceau, et il choisit pour chaque note la bonne harmonie.

Pour en ajouter un, choisissez __Ajouter un harmoniseur…__ dans le menu __Chaîne__.

#### Indiquer la tonalité à l’harmoniseur {#indiquer-la-tonalite-a-l-harmoniseur}

1. Dans __Tonique__, choisissez la note qui donne son nom à la tonalité : __Mi__ pour un morceau en mi mineur. La liste ne contient que des dièses : pour si bémol, prenez __La dièse__. Vous pouvez aussi [jouer cette note](#regler-la-tonique-en-jouant-une-note).
2. Dans __Gamme__, choisissez la gamme du morceau :
   - __Majeure.__ Pour un morceau en majeur.
   - __Mineure naturelle.__ Pour la plupart des morceaux en mineur. C’est la gamme de départ.
   - __Dorienne.__ Une gamme mineure dont la sixième note est plus haute d’un demi-ton. En mi, le do devient un do dièse.
   - __Mineure harmonique.__ Une gamme mineure dont la septième note est plus haute d’un demi-ton. En mi, le ré devient un ré dièse.

En mi mineur naturel, avec une tierce au-dessus, un mi s’accompagne d’un sol et un sol s’accompagne d’un si.

#### Régler la tonique en jouant une note {#regler-la-tonique-en-jouant-une-note}

1. Sélectionnez l’harmoniseur. Démarrez le son avec **F5** s’il est arrêté.
2. Choisissez __Régler la tonique en jouant une note__ dans le menu __Bloc__.
3. Quand vous entendez « Jouez une note », jouez une seule note et laissez-la sonner.

Namplivi dit la tonique retenue, par exemple « Tonique : La ». La gamme ne change pas : choisissez-la dans la liste. **Ctrl+Z** vous rend la tonique précédente.

__Échap__ arrête l’écoute sans rien changer. Si Namplivi ne reconnaît aucune note en dix secondes, il le dit et la tonique reste la même.

Dans [l’onglet d’une piste](#utiliser-le-plugin-dans-un-logiciel-de-musique), lancez la lecture ou l’écoute de la piste au lieu d’appuyer sur **F5**.

La commande est grisée quand le son est arrêté et pendant une [coupure d’urgence](#couper-le-son-en-urgence). Elle l’est aussi quand l’harmoniseur est désactivé, ou quand la voie ou la section qui le contient l’est.

#### Préréglages de l’harmoniseur {#prereglages-de-l-harmoniseur}

- __Tierce au-dessus__ et __Tierce en dessous.__ L’harmonie classique à deux guitares.
- __Tierce discrète au-dessus.__ La même, en retrait derrière la guitare.
- __Sixte au-dessus__ et __Sixte en dessous.__ Une harmonie plus écartée.
- __Quinte au-dessus.__ L’intervalle d’un power chord.
- __Quarte en dessous.__ La même note que la quinte, une octave plus bas.

Un préréglage change seulement l’intervalle, le sens et le mélange. Il ne touche pas aux autres réglages.

#### Réglages de l’harmoniseur {#reglages-de-l-harmoniseur}

Pour choisir la voix :

- __Intervalle.__ L’écart entre votre note et la voix : __Tierce__, __Quarte__, __Quinte__ ou __Sixte__.
- __Sens.__ Place la voix __Au-dessus__ ou __En dessous__.
- __Mélange.__ Dose la guitare et la voix. À 100 %, vous entendez la voix seule.
- __Note la plus grave.__ Les notes plus graves que celle-ci ne reçoivent pas de voix. Vous pouvez ainsi jouer un riff sans harmonie sur les cordes graves, puis un solo harmonisé. La liste va de **Sol dièse 1** à **Mi 6**. Le mi grave d’une guitare est **Mi 2**. Au départ, elle est sur **Sol dièse 1** : chaque note reconnue reçoit une voix. Si __Mélange__ est à 100 %, vous n’entendez rien sous la note choisie.

Pour l’accorder avec votre guitare :

- __Intervalles justes.__ Ajuste très finement l’écart entre la voix et votre note, pour que les deux se fondent. Sans cela, elles peuvent onduler légèrement quand vous tenez la note, comme deux cordes presque accordées. Cette case est décochée au départ : la voix prend alors les mêmes intervalles qu’une guitare accordée.
- __Diapason du La 4.__ La hauteur du la sur lequel votre guitare est accordée, de 392 à 494 Hz. Gardez 440 Hz, sauf si votre la est à une autre fréquence, comme 432 Hz. L’harmoniseur peut sinon se tromper de note. Ce réglage est à part de celui de l’[accordeur](#personnaliser-l-accordeur).

Pour changer le mouvement et le timbre de la voix :

- __Glissement.__ Le temps que met la voix pour glisser d’une note à la suivante, de 0 à 1000 ms. À 0, la valeur de départ, elle change d’un coup. Après un silence, elle part directement sur sa note.
- __Aigus de la voix.__ Les baisse ou les monte, de -12 à 12 dB. Une valeur négative rend la voix plus sombre, une valeur positive plus claire. À 0 dB, la valeur de départ, elle ne change pas. Ce réglage ne touche pas à votre guitare.
- __Corriger les formants.__ Les *formants* sont les zones de fréquences qu’un instrument renforce, quelle que soit la note. Ils lui donnent son timbre. Une voix transposée devient plus mince vers l’aigu et plus sourde vers le grave. Cochez cette case pour qu’elle garde le timbre de votre guitare. Elle est décochée au départ.

Pour placer l’harmoniseur après une distorsion :

- __Détecter sur le son clair.__ L’harmoniseur reconnaît alors vos notes sur la guitare telle qu’elle entre dans la chaîne, avant tous les blocs. La voix, elle, est toujours faite avec le son qui arrive à l’harmoniseur. Cette case est décochée au départ.

#### Rétablir les réglages de l’harmoniseur {#retablir-les-reglages-de-l-harmoniseur}

La tonique, la gamme, le diapason et la note la plus grave dépendent du morceau. Si vous avez changé l’un d’eux, [__Rétablir les réglages__](#retablir-les-reglages) vous demande s’il faut les rétablir aussi :

- __Non.__ Les garde et rétablit les autres réglages. C’est le choix par défaut.
- __Oui.__ Les rétablit avec les autres : mi, mineure naturelle, 440 Hz et sol dièse 1.
- __Annuler.__ Ne change rien. __Échap__ fait de même.

#### Obtenir une voix juste {#obtenir-une-voix-juste}

- Jouez une note à la fois. Un accord donne une voix fausse, ou pas de voix.
- Placez l’harmoniseur avant la saturation, sur un son net. S’il est après, cochez __Détecter sur le son clair__.
- Attendez-vous à un très léger retard sur tout le son, guitare comprise. La voix entre quand le bloc a reconnu la note, un peu plus tard dans les graves.
- Une note hors de la gamme prend le même écart que la note de la gamme juste en dessous.

Sur une basse accordée à 440 Hz, les notes plus graves que la quatrième case de la corde de mi ne sont pas reconnues.

## Jouer plusieurs sons en parallèle {#jouer-plusieurs-sons-en-parallele}

Vous pouvez mélanger deux amplis, ou garder votre guitare intacte à côté d’un effet. Une *section parallèle* partage le son entre plusieurs *voies* qui jouent en même temps, puis les réunit.

Dans la chaîne, une section contient ses voies, et chaque voie contient ses blocs. __Droite__ ouvre une section ou une voie, __Gauche__ la ferme.

### Ajouter un bloc en parallèle {#ajouter-un-bloc-en-parallele}

1. Sélectionnez un bloc de la chaîne, par exemple votre ampli.
2. Appuyez sur **Ctrl+Maj+B**, ou choisissez __Ajouter en parallèle…__ dans le menu __Chaîne__.
3. Choisissez le type, le préréglage et le nom du nouveau bloc, puis activez __Valider__. Pour un bloc NAM ou une convolution, choisissez ensuite le fichier.

Le bloc d’origine est maintenant dans une voie et le nouveau dans une autre.

Pour ajouter une voie de plus, sélectionnez une voie, l’un de ses blocs ou la section, puis appuyez de nouveau sur **Ctrl+Maj+B**. Une section contient huit voies au plus. Une voie ne peut pas contenir de section.

### Dupliquer un bloc en parallèle {#dupliquer-un-bloc-en-parallele}

Pour jouer deux versions du même ampli, une à gauche et une à droite, sélectionnez le bloc et appuyez sur **Ctrl+D**, la commande __Dupliquer en parallèle__ du menu __Édition__. La copie arrive dans une nouvelle voie et devient l’élément sélectionné. Réglez ensuite le [panoramique de chaque voie](#regler-une-voie).

Sur une voie, **Ctrl+D** copie la voie entière, avec ses blocs et ses réglages. Pour dupliquer une section, appuyez sur **Ctrl+C**, puis sur **Ctrl+V**.

### Déplacer un bloc d’une voie à l’autre {#deplacer-un-bloc-d-une-voie-a-l-autre}

- **Alt+Gauche** est la commande __Déplacer vers la voie précédente__.
- **Alt+Droite** est la commande __Déplacer vers la voie suivante__.

Le bloc arrive à la fin de l’autre voie. Une voie qui n’a plus de bloc disparaît. Quand il ne reste qu’une voie et que vous n’avez pas changé ses réglages, ses blocs reprennent leur place dans la chaîne.

### Déplacer, copier et désactiver une voie {#deplacer-copier-et-desactiver-une-voie}

Les commandes des blocs marchent aussi sur une voie et sur une section : [déplacer](#deplacer-un-bloc), [renommer](#renommer-un-bloc), [copier](#copier-un-bloc), [supprimer](#supprimer-un-bloc) et [désactiver](#desactiver-un-bloc).

Pour coller une voie copiée, sélectionnez d’abord une voie : la copie arrive après elle. Vous pouvez ainsi mettre une voie dans une autre section. Une section se colle seulement dans la chaîne principale, hors de toute voie.

Une voie désactivée ne se tait pas : le son la traverse sans passer par ses blocs. Pour la faire taire, cochez __Couper cette voie__. Une section désactivée laisse aussi passer le son, sans jouer ses voies.

### Régler une voie {#regler-une-voie}

Sélectionnez la voie et appuyez sur __Entrée__ pour aller à ses réglages :

- __Volume de la voie.__ Son niveau dans le mélange, de -60 à 24 dB.
- __Panoramique.__ Place la voie entre la gauche et la droite. Au centre, les deux côtés jouent à plein volume. Quand vous allez vers un côté, l’autre baisse jusqu’au silence.
- __Couper cette voie.__ La fait taire sans la retirer.
- __Écouter cette voie seule.__ Fait taire les autres voies de la section. Cochez cette case sur plusieurs voies pour les écouter ensemble.
- __Inverser la polarité.__ Retourne le signal de la voie. Essayez cette case si deux voies ensemble sonnent creux ou plus faible qu’une seule.
- __Retard de la voie.__ Décale la voie, de 0 à 250 ms. Quelques millisecondes entre une voie à gauche et une voie à droite élargissent le son.

### Déplacer le panoramique depuis la chaîne {#deplacer-le-panoramique-depuis-la-chaine}

Sur une voie ou l’un de ses blocs, sans ouvrir les réglages :

- **Ctrl+Maj+Gauche**, la commande __Panoramique vers la gauche__, déplace la voie de 10 %.
- **Ctrl+Maj+Droite**, la commande __Panoramique vers la droite__, la déplace de 10 % de l’autre côté.
- **Ctrl+Maj+Origine**, la commande __Centrer le panoramique__, la remet au centre.

### Donner le même niveau aux voies {#donner-le-meme-niveau-aux-voies}

Un son plus fort paraît souvent meilleur. Pour bien comparer deux voies, mettez-les au même niveau.

1. Démarrez le son avec **F5** s’il est arrêté.
2. Sélectionnez une voie de la section.
3. Appuyez sur **Ctrl+Maj+L**, la commande __Égaliser les niveaux des voies__ du menu __Bloc__. Sur une voie, __Tab__ mène aussi au bouton du même nom.
4. Quand vous entendez « Jouez », jouez normalement pendant quelques secondes. Les silences ne comptent pas.

Namplivi règle __Volume de la voie__ pour chacune et vous dit les valeurs. Il laisse de côté les voies coupées ou désactivées. __Échap__ arrête l’écoute, et **Ctrl+Z** annule le résultat.

### Corriger deux voies qui sonnent creux ensemble {#corriger-deux-voies-qui-sonnent-creux-ensemble}

Deux modèles peuvent répondre avec un léger décalage, ou en sens contraire. Mélangés, ils perdent alors du corps.

Le réglage __Compenser les différences de retard et de polarité__ de la section corrige cela, et il est coché au départ. Namplivi mesure les modèles, retarde les voies les plus rapides et redresse celles qui sont inversées. Il rattrape aussi le retard d’un pitch shifter ou d’un harmoniseur placé dans une voie. Quand la mesure d’un modèle n’est pas nette, il n’y touche pas : essayez alors __Inverser la polarité__ sur l’une des voies.

## Garder et retrouver vos sons {#garder-et-retrouver-vos-sons}

Une chaîne enregistrée garde tout votre son. Un préréglage garde un seul bloc, pour le réutiliser dans d’autres chaînes.

### Enregistrer et partager une chaîne {#enregistrer-et-partager-une-chaine}

1. Appuyez sur **Ctrl+S**, ou choisissez __Enregistrer la chaîne__ dans le menu __Fichier__.
2. La première fois, donnez un nom au fichier.

Pour en garder une autre version, appuyez sur **Ctrl+Maj+S**, la commande __Enregistrer sous…__.

Le fichier porte l’extension `.namplivi`. Il contient les blocs, leurs réglages, leurs modèles et leurs réponses impulsionnelles. Pour partager votre son, envoyez ce seul fichier : il s’ouvre sur n’importe quel ordinateur équipé de Namplivi. Vérifiez d’abord que la licence des modèles le permet.

La configuration audio n’y est pas, car elle dépend de votre matériel.

Quand vous enregistrez de nouveau une chaîne, la version précédente reste dans le même dossier, avec `.bak` à la fin de son nom. Pour la rouvrir, copiez ce fichier ailleurs et retirez `.bak` de son nom.

### Ouvrir une chaîne {#ouvrir-une-chaine}

1. Appuyez sur **Ctrl+O**, ou choisissez __Ouvrir une chaîne…__ dans le menu __Fichier__.
2. Parcourez la liste. __Détails de la chaîne__ en donne les blocs, les modèles et la date.
3. Activez __Ouvrir__.

Cette fenêtre s’utilise comme [le navigateur de modèles](#trouver-un-modele-dans-vos-dossiers). La recherche regarde aussi dans les détails : tapez le nom d’un ampli pour trouver les chaînes qui l’utilisent.

Cochez __Préécoute__ pour entendre une chaîne dès que vous vous arrêtez dessus. Cette case est décochée au départ. __Échap__ vous rend la chaîne ouverte, telle qu’elle était.

### Passer d’une chaîne à l’autre {#passer-d-une-chaine-a-l-autre}

- **Rouvrir une chaîne récente.** Dans le menu __Fichier__, ouvrez __Chaînes récentes__. Vous y trouvez les neuf dernières.
- **Parcourir un dossier.** Dans le menu __Fichier__, choisissez __Chaîne suivante__ ou __Chaîne précédente__. Namplivi suit l’ordre alphabétique du dossier de la chaîne ouverte.

Le son continue pendant que vous changez de chaîne. Pour un concert, rangez vos chaînes dans un même dossier et commencez leur nom par 01, 02, 03 : elles se suivent dans l’ordre des morceaux.

Namplivi ne reçoit pas le MIDI : vous ne pouvez pas changer de son avec un pédalier MIDI.

### Commencer une nouvelle chaîne {#commencer-une-nouvelle-chaine}

Appuyez sur **Ctrl+N**, ou choisissez __Nouvelle chaîne__ dans le menu __Fichier__. La chaîne est vide et le son traverse Namplivi sans changer.

Si la chaîne précédente a des modifications non enregistrées, Namplivi vous propose de les enregistrer. Il le propose aussi quand vous ouvrez une autre chaîne ou quand vous quittez Namplivi.

### Partir des chaînes d’exemple {#partir-des-chaines-d-exemple}

Namplivi est livré avec six chaînes d’exemple, dans le dossier `Documents\Namplivi\Chains\examples` :

- Classic Riffs In Stereo
- Contemplative 5150 lead
- Hold down the bass end
- Queen of Clean
- The 80s called
- Vintage Nashville Broadway

Modifiez-les librement. Quand vous enregistrez, Namplivi vous demande un autre dossier et l’exemple reste intact.

### Retrouver un fichier manquant {#retrouver-un-fichier-manquant}

Si un modèle ou une réponse impulsionnelle n’est plus à sa place, Namplivi utilise la copie contenue dans la chaîne. S’il n’y en a pas, il cherche le fichier à côté de la chaîne, puis dans vos dossiers, même sous un autre nom.

S’il ne trouve rien, la chaîne s’ouvre quand même et Namplivi nomme ce qui manque. Remettez le modèle dans votre dossier de modèles, ou la réponse impulsionnelle dans le sien, puis rouvrez la chaîne. Vous pouvez aussi [charger un autre modèle](#charger-un-modele-nam) dans le bloc.

### Reprendre là où vous en étiez {#reprendre-la-ou-vous-en-etiez}

Namplivi rouvre votre dernière chaîne à chaque démarrage. Si le son était en marche quand vous l’avez quitté, il repart. Si vous l’aviez arrêté avec **F5** ou coupé avec la [coupure d’urgence](#couper-le-son-en-urgence), il reste muet.

Si Namplivi ou l’ordinateur s’est arrêté brusquement, votre chaîne revient avec ses modifications non enregistrées. Appuyez alors sur **F5** pour démarrer le son.

### Enregistrer un bloc comme préréglage {#enregistrer-un-bloc-comme-prereglage}

1. Sélectionnez le bloc.
2. Choisissez __Enregistrer le bloc comme préréglage…__ dans le menu __Bloc__.
3. Donnez un nom au fichier et enregistrez-le.

Namplivi range les préréglages par type de bloc. Un préréglage garde les réglages du bloc et l’emplacement de son modèle ou de sa réponse impulsionnelle, mais pas ces fichiers. Pour partager un son complet, [enregistrez plutôt une chaîne](#enregistrer-et-partager-une-chaine).

### Charger un préréglage dans un bloc {#charger-un-prereglage-dans-un-bloc}

1. Sélectionnez un bloc du même type que le préréglage.
2. Appuyez sur **Ctrl+P**, ou choisissez __Charger un préréglage…__ dans le menu __Bloc__.
3. Parcourez la liste. Avec __Préécoute__, vous entendez chaque préréglage dans votre chaîne.
4. Activez __Charger__.

Le bloc prend les réglages du préréglage et garde son nom. Si le modèle du préréglage a été déplacé ou modifié, Namplivi le dit et charge le reste.

### Ajouter un bloc depuis un préréglage {#ajouter-un-bloc-depuis-un-prereglage}

1. Sélectionnez le bloc qui doit précéder le nouveau.
2. Appuyez sur **Ctrl+Maj+A**, ou choisissez __Ajouter depuis un préréglage…__ dans le menu __Bloc__.
3. Sélectionnez un préréglage, puis activez __Charger__.

Le nouveau bloc porte le nom du préréglage.

### Ouvrir vos dossiers {#ouvrir-vos-dossiers}

Vos fichiers sont dans `Documents\Namplivi` : les chaînes dans `Chains`, les modèles dans `Models`, les réponses impulsionnelles dans `Impulse responses` et les préréglages dans `Presets`.

Pour les copier, les renommer ou les supprimer, passez par __Ouvrir un dossier__, dans le menu __Fichier__ :

- __Ouvrir le dossier Namplivi__
- __Ouvrir le dossier des chaînes__
- __Ouvrir le dossier des modèles__
- __Ouvrir le dossier des réponses impulsionnelles__
- __Ouvrir le dossier des préréglages__

Si vos modèles sont rangés ailleurs, laissez-les où ils sont. Choisissez leur dossier dans le navigateur de modèles, qui s’y ouvrira la fois suivante.

## Télécharger des sons sur TONE3000 {#telecharger-des-sons-sur-tone3000}

TONE3000 est un site gratuit où des guitaristes partagent des modèles NAM et des réponses impulsionnelles. Depuis Namplivi, il faut un compte, gratuit lui aussi. Vous cherchez, écoutez et téléchargez sans quitter votre chaîne.

### Vous connecter à TONE3000 {#vous-connecter-a-tone3000}

1. Appuyez sur **Ctrl+Maj+T**, ou choisissez __Parcourir TONE3000…__ dans le menu __TONE3000__.
2. Activez __Se connecter à TONE3000__. Votre navigateur s’ouvre.
3. Connectez-vous ou créez un compte, puis revenez à Namplivi.

Vous ne le faites qu’une fois. Namplivi retient la connexion.

Si le navigateur ne revient pas à Namplivi, passez par un code :

1. Activez __Se connecter par un code__.
2. Activez __Ouvrir la page de connexion__. Le code y est déjà rempli. Pour le taper sur un autre appareil, lisez-le dans la fenêtre ou activez __Copier le code__.
3. Confirmez sur le site. Namplivi se connecte ensuite de lui-même.

Pour vous déconnecter, choisissez __Se déconnecter de TONE3000__ dans le menu __TONE3000__.

### Chercher un son {#chercher-un-son}

1. Dans la fenêtre TONE3000, allez à l’onglet __Recherche__. **Ctrl+Tab** passe d’un onglet à l’autre.
2. Dans __Rechercher__, tapez un ampli, une pédale ou un créateur, puis appuyez sur __Entrée__.
3. Parcourez la liste __Sons__. __Fiche du son__ donne le créateur, le matériel, la licence et la description du son sélectionné.

Pour lire la page complète d’un son, activez __Ouvrir la page du son sur TONE3000__.

Les autres onglets montrent :

- __Favoris.__ Les sons que vous avez gardés.
- __Tendances.__ Les sons populaires en ce moment.
- __Nouveautés.__ Les plus récents.
- __Mes téléchargements sur TONE3000.__ Ceux que vous avez déjà téléchargés avec votre compte.
- __Mes sons.__ Ceux que vous avez publiés.

### Préciser la recherche {#preciser-la-recherche}

Un réglage grisé ne sert pas dans l’onglet ouvert. Namplivi retient vos choix.

- __Type.__ __Modèles NAM__ au départ, __Réponses impulsionnelles__ ou __Tout__.
- __Matériel.__ Tout est coché au départ. Décochez __Tout__ pour tout décocher d’un coup, puis cochez __Ampli et baffle__, __Tête d’ampli__, __Baffle__, __Pédale__, __Matériel de studio__, __Espace acoustique__ ou __Expérimental__. Appuyez sur __Entrée__ pour relancer la recherche. Si rien n’est coché, tous les sons sont affichés. Une tête d’ampli n’a pas de baffle : il faudra [ajouter un baffle](#ajouter-un-baffle).
- __Architecture.__ La génération des modèles : __A2__ au départ, __A1__ ou __Personnalisée__. Si vous ne trouvez pas un son un peu ancien, essayez __A1__.
- __Trier par.__ L’ordre des sons : __Pertinence__, __Tendance__, __Plus récents__ ou __Plus téléchargés__.
- __Créateurs vérifiés seulement.__ Garde les créateurs vérifiés par TONE3000.
- __Modèles calibrés seulement.__ Garde les modèles qui indiquent le niveau de leur enregistrement. Ils profitent du [niveau maximal de votre interface](#indiquer-le-niveau-maximal-de-votre-interface).

### Garder un son en favori {#garder-un-son-en-favori}

Dans la liste, sélectionnez le son et appuyez sur **Ctrl+D**. Appuyez de nouveau pour le retirer de vos favoris.

### Écouter un son dans votre chaîne {#ecouter-un-son-dans-votre-chaine}

1. Avant d’ouvrir TONE3000, sélectionnez dans votre chaîne le bloc à remplacer, par exemple votre ampli.
2. Démarrez le son avec **F5** s’il est arrêté.
3. Dans TONE3000, sélectionnez un son, puis activez __Écouter__.
4. Jouez. Vous entendez le son à la place du bloc, avec vos effets.
5. Activez __Arrêter l’écoute__, ou passez à un autre son.

Si le bloc sélectionné ne prend pas ce type de fichier, par exemple un baffle sur un compresseur, vous entendez le son dans un nouveau bloc, juste après.

Votre chaîne ne change pas et rien n’est gardé sur votre ordinateur.

### Mettre un son dans votre chaîne {#mettre-un-son-dans-votre-chaine}

Sélectionnez un son dans la liste, puis activez l’un de ces boutons :

- __Charger dans le bloc sélectionné.__ Remplace le modèle ou la réponse impulsionnelle du bloc.
- __Ajouter comme nouveau bloc.__ Ajoute un bloc après celui qui est sélectionné.

Namplivi télécharge le son s’il le faut, puis ferme la fenêtre.

Un son contient souvent plusieurs modèles, par exemple un ampli à différents réglages. Depuis la liste, Namplivi prend le premier de l’architecture choisie. Pour en choisir un autre, appuyez sur __Entrée__ sur le son, puis sélectionnez le modèle voulu dans __Modèles__. __Échap__ ramène à la liste.

### Télécharger pour plus tard {#telecharger-pour-plus-tard}

Sélectionnez un son, puis activez __Télécharger__. Vous obtenez tous ses modèles de l’architecture choisie.

Pour en prendre seulement quelques-uns :

1. Appuyez sur __Entrée__ sur le son. Les modèles que vous n’avez pas encore sont déjà cochés.
2. Décochez ceux dont vous ne voulez pas, avec la **barre d’espace**.
3. Activez le bouton __Télécharger__, qui dit combien de modèles il prend.

__Échap__ annule un téléchargement en cours. Si un fichier n’a pas pu être téléchargé, le [__Journal__](#relire-les-annonces-dans-le-journal) dit pourquoi.

Le bouton change si vous avez déjà une partie du son. __Télécharger les modèles manquants__ complète la collection. __Retélécharger__ remplace les fichiers, avec votre accord.

Les fichiers vont dans vos dossiers de modèles et de réponses impulsionnelles, dans un sous-dossier qui porte le nom du créateur et du son. Vous les retrouvez quand vous [chargez un modèle](#charger-un-modele-nam) ou [ajoutez un baffle](#ajouter-un-baffle).

### Supprimer un téléchargement {#supprimer-un-telechargement}

1. Dans la fenêtre TONE3000, allez à l’onglet __Mes téléchargements sur TONE3000__.
2. Sélectionnez le son et appuyez sur __Suppr__, ou choisissez __Supprimer le téléchargement__ dans le menu contextuel.

Les fichiers vont dans la Corbeille. Si votre chaîne utilise ce son, Namplivi vous prévient d’abord et nomme les blocs concernés. Un bloc Convolution qui l’utilise est supprimé.

Le son reste affiché : cette liste montre tout ce que votre compte a téléchargé, même ce qui n’est plus sur l’ordinateur.

## Vous accorder {#vous-accorder}

L’accordeur dit la note que vous jouez et de combien elle est trop haute ou trop basse. Il joue aussi une *note de référence* pour vous accorder à l’oreille. Il marche pour la guitare et pour la basse, jusqu’au si grave d’une cinq cordes.

### Accorder une corde {#accorder-une-corde}

1. Appuyez sur **Ctrl+T**, ou choisissez __Accordeur…__ dans le menu __Audio__. Le son démarre s’il était arrêté. La première fois, une explication s’affiche : __Échap__ la ferme.
2. Jouez une corde. Namplivi dit la note la plus proche et l’écart, par exemple « La 2, 4 cents trop haut ». Un *cent* est un centième de demi-ton.
3. Tournez la mécanique. Plus vous approchez, plus la note de référence s’enrichit : une octave apparaît, puis une seconde quand la corde est juste.
4. Quand vous entendez les trois notes, passez à la corde suivante.
5. Appuyez sur __Échap__ pour fermer l’accordeur.

Au départ, vous entendez seulement la note de référence, sans votre guitare. Pour l’entendre aussi, changez __Ce qu’on entend__.

### Choisir ce que dit l’accordeur {#choisir-ce-que-dit-l-accordeur}

- __Note entendue.__ Affiche la dernière note et son écart.
- __Dire la note.__ Ce bouton répète la dernière note.
- __Dire les notes.__ Dit chaque note que vous jouez. Décochez cette case pour vous accorder seulement à l’oreille.
- __Dire l’écart.__ Ajoute l’écart au nom de la note, et le redit quand il change.

__Dire les notes__ et __Dire l’écart__ sont cochées au départ.

### Personnaliser l’accordeur {#personnaliser-l-accordeur}

- __Ce qu’on entend.__ Au choix : __Note de référence seule__, __Note de référence et guitare sans effets__ ou __Note de référence et chaîne__.
- __Forme d’onde.__ Le timbre de la note de référence : __Carré__, __Dent de scie__, au départ, __Sinus__, le plus doux, ou __Triangle__.
- __Diapason du La 4.__ La hauteur de référence, de 400 à 480 Hz. Gardez 440 Hz, sauf si les autres musiciens utilisent une autre valeur.
- __Seuil de justesse.__ L’écart sous lequel une corde est dite juste, de 1 à 10 cents. La valeur de départ est 3.
- __Tenue de note.__ Le temps qu’une note doit durer pour être prise en compte, de 50 à 500 ms. Montez cette valeur si l’accordeur change de note trop vite.

Pour régler le son de la note de référence :

- __Volume de la note de référence.__ Règle l’ensemble.
- __Volume de la note de base.__ Règle la note elle-même.
- __Volume de la première octave.__ Règle l’octave qui apparaît quand vous approchez.
- __Volume de la deuxième octave.__ Règle celle qui apparaît quand la corde est juste.

Namplivi garde ces réglages pour la fois suivante.

### Vérifier la justesse le long du manche {#verifier-la-justesse-le-long-du-manche}

Accordez la corde à vide, puis jouez-la à la douzième case. Si l’écart change, le pontet est à régler :

- **La note est trop haute.** Éloignez le pontet du manche.
- **La note est trop basse.** Rapprochez-le du manche.

Réaccordez la corde après chaque réglage.

## Régler les niveaux {#regler-les-niveaux}

### Régler le niveau d’entrée {#regler-le-niveau-d-entree}

1. Démarrez le son avec **F5** s’il est arrêté.
2. Choisissez __Vérifier le niveau d’entrée__ dans le menu __Audio__. Un bouton du même nom se trouve dans les [réglages globaux](#parcourir-les-reglages-globaux).
3. Quand vous entendez « Jouez fort », jouez aussi fort que sur scène.
4. Écoutez le résultat, puis tournez le bouton de gain de votre interface si Namplivi vous le demande.
5. Recommencez jusqu’à entendre que le niveau est correct.

Namplivi écoute environ quatre secondes de jeu, sans compter les silences. Il ne change aucun réglage. __Échap__ l’arrête, et il s’arrête de lui-même si vous ne jouez pas.

Le niveau est correct quand vos notes les plus fortes restent entre 3 et 20 dB sous la saturation.

### Régler le volume général {#regler-le-volume-general}

__Volume général__ règle le niveau de toute la chaîne, après le dernier bloc, de -60 à 24 dB. Vous le trouvez dans les [réglages globaux](#parcourir-les-reglages-globaux). Il est enregistré avec la chaîne.

Deux touches le changent de 1 dB, où que vous soyez dans la fenêtre. Sur un clavier français de PC, **astérisque** le baisse et **dollar** le monte. Pour un autre clavier, consultez [Les touches qui dépendent de votre clavier](#les-touches-qui-dependent-de-votre-clavier).

### Vérifier le niveau de sortie {#verifier-le-niveau-de-sortie}

1. Démarrez le son avec **F5** s’il est arrêté.
2. Choisissez __Vérifier le niveau de sortie__ dans le menu __Audio__. Sur un clavier français, vous pouvez aussi appuyer sur **ù**.
3. Quand vous entendez « Jouez fort », jouez fort.

Namplivi dit la marge qui reste avant la saturation, ou de combien la sortie la dépasse. Il ne change pas le volume.

### Corriger une saturation en sortie {#corriger-une-saturation-en-sortie}

Quand la sortie sature, Namplivi vous prévient, dit de combien et nomme la touche qui corrige. Sur un clavier français, c’est l’**accent circonflexe**. Vous pouvez aussi choisir __Corriger la saturation en sortie__ dans le menu __Audio__.

Namplivi baisse alors __Volume général__ juste ce qu’il faut, plus 1 dB de marge. Le même jeu ne sature plus. Montez votre casque ou vos enceintes pour retrouver le volume perdu.

Namplivi ne baisse jamais le volume sans votre demande. **Ctrl+Z** annule la correction.

Pour une guitare moins saturée, c’est autre chose : baissez le [gain d’entrée du bloc NAM](#regler-un-bloc-nam).

### Indiquer le niveau maximal de votre interface {#indiquer-le-niveau-maximal-de-votre-interface}

Ce réglage est facultatif. Il permet à Namplivi de savoir à quel niveau réel joue votre guitare. Un modèle d’ampli sature alors à peu près autant que l’ampli d’origine.

1. Cherchez dans la fiche technique de votre interface le niveau d’entrée maximal de l’entrée instrument, en dBu.
2. Appuyez sur **F4** pour ouvrir la configuration audio.
3. Tapez cette valeur, de -20 à 40, dans __Niveau d’entrée maximal en dBu__, puis activez __Appliquer__.
4. Mettez le gain de l’interface à la position qu’indique la fiche, en général le minimum.

La valeur n’est juste que pour cette position du gain. Si vous ne la connaissez pas, laissez le champ vide.

Seuls les modèles qui indiquent leur niveau en profitent. Si une pédale et l’ampli qui la suit l’indiquent tous les deux, la pédale pousse l’ampli comme dans la réalité.

Namplivi retient une valeur pour chaque interface.

### Mesurer les niveaux d’un bloc NAM {#mesurer-les-niveaux-d-un-bloc-nam}

Le relevé numérique mesure le niveau avant et après un modèle. Il sert surtout à comprendre un son trop faible ou trop fort.

1. Sélectionnez un bloc NAM, le son en marche.
2. Appuyez sur **Ctrl+L**, ou choisissez __Relevé numérique NAM…__ dans le menu __Bloc__.
3. Activez __Relever deux secondes__, puis jouez.

Vous lisez les niveaux à trois endroits : à l’entrée de Namplivi, à l’entrée du modèle et à la sortie du bloc. La *crête* est le niveau le plus fort, *RMS* le niveau moyen. Tous deux sont en [dBFS](#lire-les-unites) : plus le nombre approche de 0, plus le son est fort.

__Annuler le relevé__ arrête la mesure et affiche les niveaux déjà mesurés. **Ctrl+L** passe de cette fenêtre à la chaîne et inversement.

## Configurer l’audio {#configurer-l-audio}

Appuyez sur **F4**, ou choisissez __Configuration audio…__ dans le menu __Audio__. Rien ne change tant que vous n’avez pas activé __Appliquer__.

Sur un Mac, certains réglages diffèrent : consultez [Configurer l’audio sur Mac](#configurer-l-audio-sur-mac).

### Choisir votre interface audio {#choisir-votre-interface-audio}

- __Pilote ASIO.__ Votre interface.
- __Panneau du pilote…__ Ouvre les réglages fournis par le fabricant.
- __Canal d’entrée.__ L’entrée où la guitare est branchée.
- __Périphérique de sortie.__ L’endroit où va le son. Gardez __Sorties du pilote ASIO__ pour jouer avec le moins de retard. Un périphérique de Windows, comme un casque Bluetooth ou USB, marche aussi, mais il ajoute du retard.
- __Canal de sortie gauche__ et __Canal de sortie droite.__ Les sorties utilisées. Elles sont grisées avec un périphérique de Windows.
- __Son test.__ Joue un son à gauche, puis à droite, pour vérifier vos choix avant de les appliquer.
- __Actualiser les périphériques.__ Met les listes à jour quand vous venez de brancher une interface.

Namplivi retient les réglages de chaque interface.

### Réduire la latence, le retard entre vos doigts et le son {#reduire-la-latence-le-retard-entre-vos-doigts-et-le-son}

- __Période demandée en échantillons.__ La quantité de son traitée à la fois. Une petite valeur réduit la latence, mais demande plus à l’ordinateur. Baissez-la peu à peu, jusqu’à ce que [le son craque](#le-son-craque), puis remontez d’un cran. Votre interface peut garder une autre période que celle demandée : [l’état audio](#lire-l-etat-audio) donne celle qui est utilisée.
- __Fréquence en hertz.__ Choisissez de préférence 48000, la fréquence à laquelle joue Namplivi. Il convertit les autres.

Certains blocs ajoutent aussi un retard : le [pitch shifter](#pitch-shifter), l’[harmoniseur](#harmoniseur) et, bien moins, un bloc NAM avec le [suréchantillonnage](#reduire-les-sons-parasites-d-une-forte-distorsion).

### Réduire les sons parasites d’une forte distorsion {#reduire-les-sons-parasites-d-une-forte-distorsion}

Une forte distorsion peut ajouter des sons étrangers aux notes que vous jouez. __Suréchantillonnage des modèles NAM__ les réduit, mais demande plus de calcul à l’ordinateur.

- __Non.__ Le réglage de départ.
- **2×**, **4×** ou **8×.** Plus la valeur est haute, moins il reste de sons parasites. Chaque bloc NAM demande à peu près autant de fois plus de calcul.

Essayez **2×** d’abord. Revenez à une valeur plus petite si le son craque. Les modèles dont [les détails](#trouver-un-modele-dans-vos-dossiers) indiquent l’architecture LSTM n’en profitent pas.

### Jouer sur un morceau ou vous enregistrer {#jouer-sur-un-morceau-ou-vous-enregistrer}

Namplivi ne lit pas de morceaux et n’enregistre pas ce que vous jouez.

- **Pour jouer sur un morceau.** Lancez-le dans une autre application. Si vous n’entendez pas les deux ensemble, choisissez un périphérique de Windows dans __Périphérique de sortie__.
- **Pour vous enregistrer.** Utilisez [le plugin dans un logiciel de musique](#utiliser-le-plugin-dans-un-logiciel-de-musique).

### Débrancher et rebrancher votre interface {#debrancher-et-rebrancher-votre-interface}

Vous pouvez débrancher votre interface sans fermer Namplivi. Le son s’arrête, puis revient de lui-même quand vous la rebranchez, sauf pendant une [coupure d’urgence](#couper-le-son-en-urgence).

### Lire l’état audio {#lire-l-etat-audio}

Appuyez sur **Ctrl+I**, ou choisissez __État audio et modèle…__ dans le menu __Audio__. La fenêtre indique :

- L’interface, la fréquence et la période utilisées, et si Namplivi convertit la fréquence.
- La latence totale, en millisecondes.
- Le niveau à l’entrée au moment où vous ouvrez la fenêtre, et le niveau le plus fort à la sortie.
- La charge de l’ordinateur, puis celle de chaque bloc, du plus lourd au plus léger. Près de 100 %, le son risque de craquer.
- Le nombre d’erreurs.
- Le modèle du bloc sélectionné.

Les valeurs ne bougent pas pendant que vous lisez. Pour les actualiser, fermez la fenêtre avec __Échap__, puis rouvrez-la.

## Utiliser le plugin dans un logiciel de musique {#utiliser-le-plugin-dans-un-logiciel-de-musique}

Avec le plugin Namplivi, vous enregistrez votre guitare dans un logiciel de musique. Vous construisez le son dans Namplivi, avec les mêmes commandes.

Le plugin a été essayé avec REAPER, et avec GarageBand sur Mac.

### Ajouter le plugin à une piste {#ajouter-le-plugin-a-une-piste}

1. Dans votre logiciel de musique, ajoutez l’effet **Namplivi** à la piste de votre guitare. Sous Windows, c’est un plugin VST3.
2. Ouvrez la fenêtre du plugin.
3. Activez __Éditer dans Namplivi__.

Namplivi s’ouvre sur un nouvel onglet, qui porte le nom de la piste, ou « Instance 1 » si elle n’en a pas. Vous y construisez la chaîne comme d’habitude. Chaque plugin a son propre onglet.

La fenêtre du plugin contient aussi un champ __État__, qui donne le nom de la chaîne et dit si le plugin est relié à Namplivi. Un champ __Erreurs__ apparaît en cas de problème.

### Passer d’un onglet à l’autre {#passer-d-un-onglet-a-l-autre}

- **Ctrl+Tab** passe à l’__Onglet suivant__ et **Ctrl+Maj+Tab** à l’__Onglet précédent__.
- **Ctrl+1** à **Ctrl+9** vont directement à un onglet, d’__Onglet 1__ à __Onglet 9__. Le premier est l’onglet local.
- **Ctrl+F4**, la commande __Fermer l’onglet__, ferme l’onglet d’une piste. Le plugin continue de jouer. Pour rouvrir son onglet, activez de nouveau __Éditer dans Namplivi__.

L’onglet local ne se ferme pas.

### Choisir le mode d’entrée {#choisir-le-mode-d-entree}

Une piste peut être en stéréo. Dans les [réglages globaux](#parcourir-les-reglages-globaux) de son onglet, __Mode d’entrée__ dit ce que la chaîne reçoit :

- __Moyenne des deux canaux.__ Mélange la gauche et la droite.
- __Gauche seul__ ou __Droite seul.__ Prend un seul côté. Choisissez celui de la guitare quand l’autre est vide.
- __Double mono.__ Traite la gauche et la droite séparément, avec la même chaîne. Prenez-le si la piste contient deux sons différents.

### Enregistrer votre son avec le morceau {#enregistrer-votre-son-avec-le-morceau}

Votre logiciel de musique enregistre la chaîne avec le morceau. Pour la réutiliser ailleurs, appuyez sur **Ctrl+S** dans l’onglet de la piste : vous en gardez une copie dans un fichier.

Dans cet onglet, **Ctrl+N** et **Ctrl+O** remplacent la chaîne sans vous proposer d’enregistrer. **Ctrl+Z** vous rend la précédente.

### Automatiser le plugin {#automatiser-le-plugin}

Votre logiciel de musique peut faire varier deux réglages du plugin au fil du morceau, chacun de -60 à 24 dB :

- __Gain d’entrée.__ Le niveau de la guitare avant la chaîne.
- __Volume de sortie.__ Le niveau après la chaîne.

### Comprendre ce qui change dans l’onglet d’une piste {#comprendre-ce-qui-change-dans-l-onglet-d-une-piste}

- **Démarrage du son.** Votre logiciel de musique s’en charge, et **F5** ne sert pas ici. Pour rendre le son après une coupure d’urgence, appuyez de nouveau sur **Ctrl+Maj+Espace**.
- __Configuration audio.__ **F4** ne règle que le niveau d’entrée maximal et le suréchantillonnage. Ces deux réglages valent aussi pour l’onglet local.
- __Accordeur.__ Il écoute la piste et joue sa note de référence dans la piste.
- __Delay.__ Il suit [le tempo du morceau](#caler-les-echos-sur-le-tempo).
- **Vérification des niveaux.** Lancez d’abord la lecture ou l’écoute de la piste si Namplivi vous le demande. Les [deux réglages du plugin](#automatiser-le-plugin) ne comptent pas : l’entrée est mesurée avant __Gain d’entrée__, la sortie avant __Volume de sortie__.
- **Saturation.** Corrigez-la comme d’habitude, ou baissez la piste dans votre logiciel : le son redevient propre.
- **Retard des blocs.** Votre logiciel compense le retard du pitch shifter et de l’harmoniseur à la réécoute.

### Utiliser le plugin sans l’application {#utiliser-le-plugin-sans-l-application}

Le plugin joue votre chaîne même quand Namplivi est fermé. Vous ouvrez Namplivi seulement pour modifier le son.

Dans ce cas, la [coupure d’urgence](#couper-le-son-en-urgence) n’agit pas sur le plugin. Coupez le son depuis votre logiciel de musique.

## Personnaliser et mettre à jour Namplivi {#personnaliser-et-mettre-a-jour-namplivi}

### Changer de langue {#changer-de-langue}

Dans le menu __Options__, ouvrez __Langue__ et choisissez une langue. Le changement est immédiat.

Namplivi parle sept langues : **Deutsch**, **English**, **Español**, **Français**, **Italiano**, **Português (Brasil)** et **日本語** (japonais). La première fois, il prend celle de Windows, ou l’anglais s’il ne la parle pas.

### Mettre à jour Namplivi {#mettre-a-jour-namplivi}

Fermez d’abord votre logiciel de musique : l’application et le plugin doivent avoir la même version.

Namplivi cherche une nouvelle version à chaque démarrage. Vous pouvez lire ses nouveautés, puis choisir __Oui__ pour l’installer. Namplivi se ferme, se met à jour et redémarre. Vos modifications non enregistrées sont conservées.

Namplivi propose chaque version une seule fois, et jamais pendant que le son est en marche. Pour l’installer plus tard, choisissez __Rechercher les mises à jour…__ dans le menu __Aide__.

### Connaître votre version {#connaitre-votre-version}

Choisissez __À propos de Namplivi__ dans le menu __Aide__. Vous y trouvez la version, la licence et les composants utilisés.

### Signaler un problème {#signaler-un-probleme}

1. Dans le menu __Aide__, cochez __Journal détaillé__.
2. Reproduisez le problème.
3. Dans le menu __Aide__, choisissez __Ouvrir le dossier du journal de diagnostic__. Le fichier `namplivi.log` est sélectionné.
4. Décrivez le problème, en anglais ou en français, sur la [page des problèmes de Namplivi](https://github.com/thyhellcat/namplivi/issues). Joignez le fichier.

Ce fichier peut contenir des noms de dossiers et de fichiers de votre ordinateur. Relisez-le avant de le publier.

### Désinstaller Namplivi {#desinstaller-namplivi}

Désinstallez Namplivi depuis les paramètres de Windows, comme toute autre application. On vous demande si vous voulez aussi effacer ses réglages. __Oui__ efface en plus la copie de secours de votre dernière chaîne, et les modèles et réponses impulsionnelles que Namplivi a copiés depuis les chaînes ouvertes. Dans les deux cas, vos fichiers du dossier `Documents\Namplivi` sont conservés. Votre connexion à TONE3000 reste enregistrée sur l’ordinateur : pour l’effacer, [déconnectez-vous de TONE3000](#vous-connecter-a-tone3000) avant de désinstaller.

Pour un Mac, consultez [Désinstaller Namplivi du Mac](#desinstaller-namplivi-du-mac).

## Utiliser Namplivi sur Mac {#utiliser-namplivi-sur-mac}

Namplivi marche de la même façon sur Mac et sous Windows. Ce chapitre réunit tout ce qui diffère.

### Vérifier votre Mac {#verifier-votre-mac}

Il vous faut :

- **Un Mac avec une puce Apple.** Les Mac à processeur Intel ne sont pas pris en charge.
- **macOS 11 ou une version plus récente.**
- **Une interface audio.** Elle n’a pas besoin de pilote ASIO.
- **VoiceOver.**

### Installer Namplivi sur Mac {#installer-namplivi-sur-mac}

1. Téléchargez `Namplivi.dmg` depuis la [page des versions de Namplivi](https://github.com/thyhellcat/namplivi/releases/latest), puis ouvrez-le.
2. Copiez Namplivi dans le dossier **Applications**.
3. Ouvrez Namplivi depuis ce dossier, pas depuis l’image disque. Ce premier démarrage installe aussi le plugin.
4. Quand macOS demande l’accès au micro, acceptez. Votre guitare passe par cette autorisation, même avec une interface audio.

Suivez maintenant [Jouer votre premier son](#jouer-votre-premier-son), avec deux différences. Dans la configuration audio, votre interface se choisit dans __Périphérique d’entrée__ au lieu de __Pilote ASIO__. Et la touche qui coupe le son en urgence est <!-- mute-chord-mac -->.

### Utiliser les touches du Mac {#utiliser-les-touches-du-mac}

Dans ce manuel, remplacez :

- __Ctrl__ par __Commande__.
- __Alt__ par __Option__.

Quelques raccourcis utilisent la touche __Contrôle__, car macOS réserve déjà la version avec __Commande__ :

- Coupure d’urgence : <!-- mute-chord-mac -->.
- Choisir le modèle NAM d’un bloc : **Contrôle + M**.
- Changer d’onglet : **Contrôle + Tab**.

D’autres raccourcis sont différents :

- Configuration audio : <!-- settings-chord-mac -->, comme les réglages des autres applications Mac. **F4** marche aussi.
- Rétablir : **Maj + Commande + Z**.
- Supprimer : la touche d’effacement, seule ou avec __Commande__.
- Centrer le panoramique : aussi **Maj + Commande + Flèche vers le bas**.
- Fermer un onglet : **Commande + W**.
- Quitter : **Commande + Q**.

La liste complète se trouve dans [Raccourcis sur Mac](#raccourcis-sur-mac).

### Ouvrir les menus avec VoiceOver {#ouvrir-les-menus-avec-voiceover}

Les touches de VoiceOver, notées VO, sont par défaut **Contrôle + Option**.

- **La barre de menus.** Appuyez sur **VO + M**.
- **Le menu contextuel.** Appuyez sur **VO + Maj + M** sur un élément de la chaîne.

### Utiliser les touches de fonction {#utiliser-les-touches-de-fonction}

Sur la plupart des claviers de Mac, les touches **F1** à **F12** règlent d’abord la luminosité ou le volume. Tenez la touche **Fn**, ou globe, pour vous en servir dans Namplivi : **Fn+F5** démarre le son.

Pour ne plus tenir **Fn** :

1. Ouvrez **Réglages Système**, puis **Clavier**.
2. Activez **Raccourcis clavier…**, puis choisissez **Touches de fonction**.
3. Activez **Utiliser les touches F1, F2 etc. comme des touches de fonction standard**.

### Configurer l’audio sur Mac {#configurer-l-audio-sur-mac}

Dans le menu **Namplivi**, choisissez __Réglages…__. La fenêtre est celle de Windows, à trois différences près :

- __Périphérique d’entrée.__ Remplace le pilote ASIO. Choisissez votre interface audio.
- __Périphérique de sortie.__ Se règle de lui-même sur votre interface quand vous la choisissez à l’entrée. Vous pouvez en choisir un autre, mais il ajoute du retard.
- __Panneau du pilote…__ N’existe pas sur Mac.

Les autres réglages sont décrits dans [Configurer l’audio](#configurer-l-audio).

### Éviter un larsen avec le micro du Mac {#eviter-un-larsen-avec-le-micro-du-mac}

Quand l’entrée est le micro du Mac et la sortie ses haut-parleurs, Namplivi demande confirmation avant de démarrer le son. Un larsen fort est probable. Branchez plutôt un casque ou une interface audio.

### Garder la voix de VoiceOver dans les autres applications {#garder-la-voix-de-voiceover-dans-les-autres-applications}

Quand une autre application est au premier plan, une voix du système peut dire les annonces de Namplivi à la place de VoiceOver. Pour garder VoiceOver :

1. Ouvrez **Utilitaire VoiceOver**, puis **Général**.
2. Cochez **Permettre à AppleScript de contrôler VoiceOver**.
3. Si macOS demande si Namplivi peut contrôler VoiceOver, acceptez.

### Utiliser le plugin sur Mac {#utiliser-le-plugin-sur-mac}

Namplivi installe deux versions du plugin :

- **Audio Unit.** Pour Logic, GarageBand et les autres logiciels qui utilisent ce format.
- **VST3.** Pour REAPER et les autres logiciels qui utilisent ce format.

Le plugin est mis à jour quand vous ouvrez l’application. Si votre logiciel de musique ne le trouve pas, ouvrez Namplivi une fois, puis redémarrez votre logiciel.

### Trouver vos fichiers sur Mac {#trouver-vos-fichiers-sur-mac}

Vos dossiers sont dans `~/Documents/Namplivi`, avec les mêmes noms que sous Windows : `Chains`, `Models`, `Impulse responses` et `Presets`.

### Désinstaller Namplivi du Mac {#desinstaller-namplivi-du-mac}

1. Mettez Namplivi à la Corbeille depuis le dossier **Applications**. La version Audio Unit du plugin part avec lui.
2. Pour retirer aussi la version VST3, supprimez `~/Library/Audio/Plug-Ins/VST3/Namplivi.vst3`.
3. Pour effacer aussi les réglages, supprimez le dossier `~/Library/Application Support/Namplivi`. Il contient en plus la copie de secours de votre dernière chaîne, et les modèles et réponses impulsionnelles copiés depuis les chaînes ouvertes.

Vos chaînes et vos modèles restent dans `~/Documents/Namplivi`. Votre connexion à TONE3000 reste enregistrée sur le Mac : pour l’effacer, [déconnectez-vous de TONE3000](#vous-connecter-a-tone3000) avant de désinstaller.

## Résoudre un problème {#resoudre-un-probleme}

### Vous n’entendez rien {#vous-n-entendez-rien}

Vérifiez dans l’ordre :

1. **Le son est en marche.** Appuyez sur **Ctrl+I**. Si l’état indique __coupé ou arrêté__, fermez la fenêtre avec __Échap__, puis appuyez sur **F5**. Cette touche rend aussi le son après une [coupure d’urgence](#couper-le-son-en-urgence). Si l’état dit que Namplivi attend le retour du pilote ou du périphérique audio, rebranchez votre interface au lieu d’appuyer sur **F5** : le son revient de lui-même. Si le son ne démarre pas, le [__Journal__](#relire-les-annonces-dans-le-journal) dit souvent pourquoi.
2. **Le son sort de votre matériel.** Vérifiez le volume du casque, des enceintes et de l’interface.
3. **La sortie est la bonne.** Appuyez sur **F4**, puis activez __Son test__.
4. **La guitare arrive.** Vérifiez le volume de la guitare et le câble, puis [vérifiez le niveau d’entrée](#regler-le-niveau-d-entree). Si rien n’est mesuré, changez __Canal d’entrée__.
5. **La chaîne laisse passer le son.** Regardez __Volume général__ et le volume de chaque bloc. Un noise gate au seuil trop haut coupe aussi la guitare.

Sur un Mac, vérifiez que Namplivi a accès au micro. Si vous l’avez refusé, Namplivi le dit et vous propose __Ouvrir les réglages__.

### Le plugin reste muet {#le-plugin-reste-muet}

Si Namplivi s’est fermé pendant une [coupure d’urgence](#couper-le-son-en-urgence), le plugin peut rester coupé. Activez __Éditer dans Namplivi__ dans la fenêtre du plugin. Si le son ne revient pas, appuyez sur **Ctrl+Maj+Espace**.

### Vous entendez votre guitare deux fois {#vous-entendez-votre-guitare-deux-fois}

Votre interface envoie peut-être aussi le son direct de la guitare vers le casque. Cherchez sur l’interface ou dans son logiciel un réglage d’écoute directe, souvent nommé Direct Monitor, et désactivez-le.

### Le son craque {#le-son-craque}

L’ordinateur n’a pas le temps de tout calculer. Essayez dans l’ordre :

1. Augmentez [__Période demandée en échantillons__](#reduire-la-latence-le-retard-entre-vos-doigts-et-le-son).
2. Mettez [__Suréchantillonnage des modèles NAM__](#reduire-les-sons-parasites-d-une-forte-distorsion) sur __Non__.
3. Fermez les autres applications.
4. Appuyez sur **Ctrl+I** pour trouver le bloc le plus lourd. Désactivez-le pour vérifier que le son s’améliore, puis supprimez-le ou [prenez une taille de modèle plus petite](#choisir-la-taille-d-un-modele).

### Namplivi annonce un défaut audio {#namplivi-annonce-un-defaut-audio}

Namplivi a rencontré une erreur et coupé la sortie. Appuyez sur **F5** pour rendre le son. Si le défaut revient, désactivez vos blocs un par un pour trouver celui qui le provoque, puis [signalez le problème](#signaler-un-probleme).

### Le son est déformé {#le-son-est-deforme}

- **À l’entrée.** [Vérifiez le niveau d’entrée](#regler-le-niveau-d-entree) et baissez le gain de l’interface si on vous le demande.
- **À la sortie.** [Corrigez la saturation en sortie](#corriger-une-saturation-en-sortie).
- **Dans un ampli.** Baissez son __Gain d’entrée__. Si le son est surtout dur et bourdonnant, [ajoutez un baffle](#ajouter-un-baffle).

### Vous sentez un retard en jouant {#vous-sentez-un-retard-en-jouant}

- [Réduisez la latence](#reduire-la-latence-le-retard-entre-vos-doigts-et-le-son).
- Écoutez par les sorties de votre interface plutôt que par un casque sans fil.
- Si vous utilisez un [pitch shifter](#pitch-shifter), décochez __Caler l’attaque pour la réécoute__.

### Il y a du bruit quand vous ne jouez pas {#il-y-a-du-bruit-quand-vous-ne-jouez-pas}

Ajoutez un [noise gate](#noise-gate) au début de la chaîne. Baissez aussi le gain de l’ampli, qui remonte le bruit.

### Votre interface audio n’est pas dans la liste {#votre-interface-audio-n-est-pas-dans-la-liste}

1. Vérifiez qu’elle est branchée et allumée.
2. Sous Windows, installez le pilote ASIO de son fabricant.
3. Dans la configuration audio, activez __Actualiser les périphériques__.

Si elle est dans la liste mais ne démarre pas, fermez les autres applications qui l’utilisent.

### Un modèle ne se charge pas {#un-modele-ne-se-charge-pas}

- **Il indique une autre fréquence.** Namplivi joue seulement des modèles faits pour 48 000 Hz. Cherchez une autre version du même son.
- **Le fichier est illisible.** Les détails du navigateur en donnent la raison. Téléchargez-le de nouveau.

### Une chaîne ne s’ouvre pas {#une-chaine-ne-s-ouvre-pas}

Namplivi en donne la raison et garde votre chaîne ouverte.

- **Elle vient d’une version plus récente.** [Mettez Namplivi à jour](#mettre-a-jour-namplivi).
- **Le fichier est endommagé.** Essayez sa copie `.bak`, comme l’explique [Enregistrer et partager une chaîne](#enregistrer-et-partager-une-chaine).
- **Un modèle ne dit pas sa fréquence.** Acceptez de le jouer à 48 000 Hz. Sans votre accord, la chaîne ne s’ouvre pas.

### Votre chaîne est trop longue {#votre-chaine-est-trop-longue}

Namplivi peut jouer 32 éléments au plus, en comptant les blocs, les sections et les voies. Supprimez les blocs dont vous ne vous servez pas.

Une chaîne peut contenir huit réponses impulsionnelles au plus, blocs désactivés compris.

### Le plugin ne se relie pas à Namplivi {#le-plugin-ne-se-relie-pas-a-namplivi}

L’application et le plugin doivent avoir la même version. Fermez votre logiciel de musique, [mettez Namplivi à jour](#mettre-a-jour-namplivi), puis rouvrez votre logiciel. Si cela ne suffit pas, réinstallez Namplivi, logiciel de musique fermé.

### TONE3000 ne répond pas {#tone3000-ne-repond-pas}

Vérifiez votre connexion Internet et l’heure de votre ordinateur. Si la session a pris fin, [reconnectez-vous à TONE3000](#vous-connecter-a-tone3000). Si TONE3000 reçoit trop de demandes, attendez une minute.

### Un raccourci ne fait rien {#un-raccourci-ne-fait-rien}

- **La commande n’agit pas à cet endroit.** Écoutez la raison que donne Namplivi, puis sélectionnez l’élément voulu.
- **Vous êtes dans un champ de recherche.** Dans un navigateur de fichiers et dans la fenêtre TONE3000, les touches du volume général et de la sortie y tapent leur caractère. Allez à la liste, puis recommencez.
- **Une autre application utilise le raccourci de la coupure d’urgence.** Le [__Journal__](#relire-les-annonces-dans-le-journal) l’indique. Choisissez alors __Coupure d’urgence__ dans le menu __Audio__, ou fermez l’autre application.

## Les touches qui dépendent de votre clavier {#les-touches-qui-dependent-de-votre-clavier}

Quatre commandes utilisent des touches dont le caractère change selon le clavier. Sur un clavier français ou belge, elles sont à droite de **P** et de **M**.

Sur un clavier français de PC :

- __Baisser le volume général__ : astérisque (`*`)
- __Monter le volume général__ : dollar (`$`)
- __Corriger la saturation en sortie__ : accent circonflexe (`^`)
- __Vérifier le niveau de sortie__ : ù

Sur un clavier belge de PC :

- __Baisser le volume général__ : la lettre grecque mu (`µ`), à droite de ù
- __Monter le volume général__ : dollar (`$`)
- __Corriger la saturation en sortie__ : accent circonflexe (`^`)
- __Vérifier le niveau de sortie__ : ù

Sur un clavier Apple français ou belge :

- __Baisser le volume général__ : accent grave (`` ` ``)
- __Monter le volume général__ : dollar (`$`)
- __Corriger la saturation en sortie__ : accent circonflexe (`^`)
- __Vérifier le niveau de sortie__ : ù

Sur un clavier américain :

- __Baisser le volume général__ : antislash (`\`)
- __Monter le volume général__ : crochet fermant (`]`)
- __Corriger la saturation en sortie__ : crochet ouvrant (`[`)
- __Vérifier le niveau de sortie__ : apostrophe (`'`)

Sur un autre clavier, ce sont les touches placées au même endroit. Namplivi les nomme telles qu’elles sont sur le vôtre : appuyez sur **F1** sur __Volume général__.

## Raccourcis sous Windows {#raccourcis-sous-windows}

Ces tableaux suivent l’ordre des menus. Ils ne contiennent que les commandes qui ont un raccourci. Les touches du volume général et de la sortie changent selon le clavier : consultez [Les touches qui dépendent de votre clavier](#les-touches-qui-dependent-de-votre-clavier).

<!-- shortcuts-windows -->

## Raccourcis sur Mac {#raccourcis-sur-mac}

Quand une commande a plusieurs raccourcis, une barre oblique les sépare. Ici aussi, [les touches du volume général et de la sortie](#les-touches-qui-dependent-de-votre-clavier) changent selon le clavier.

<!-- shortcuts-mac -->

## Lexique {#lexique}

- **ASIO.** Une technique qui relie une interface audio à Windows avec peu de retard.
- **Baffle.** L’enceinte d’un ampli. Consultez [Ajouter un baffle](#ajouter-un-baffle).
- **Bloc.** Un ampli ou un effet de votre chaîne. Consultez [Construire votre chaîne](#construire-votre-chaine).
- **Cent.** Un centième de demi-ton. Consultez [Accorder une corde](#accorder-une-corde).
- **Chaîne.** La suite de vos blocs, dans l’ordre où le son les traverse.
- **Contourner.** Désactiver un bloc : le son le traverse sans changer. Consultez [Désactiver un bloc](#desactiver-un-bloc).
- **Décibel (dB).** L’unité du niveau d’un son. Consultez [Lire les unités](#lire-les-unites).
- **Gain.** De combien un signal est monté ou baissé. À l’entrée d’un ampli, plus de gain donne plus de saturation.
- **Interface audio.** Le boîtier qui relie la guitare à l’ordinateur.
- **Latence.** Le retard entre la corde et le son. Consultez [Réduire la latence](#reduire-la-latence-le-retard-entre-vos-doigts-et-le-son).
- **Logiciel de musique.** Un logiciel pour enregistrer et mixer, comme REAPER.
- **Modèle NAM.** Un fichier qui reproduit un ampli ou une pédale. Consultez [Jouer un ampli avec un bloc NAM](#jouer-un-ampli-avec-un-bloc-nam).
- **Onglet local.** L’onglet de la chaîne que vous jouez dans Namplivi, sans logiciel de musique.
- **Plugin.** La version de Namplivi qui s’ajoute à une piste. Consultez [Utiliser le plugin dans un logiciel de musique](#utiliser-le-plugin-dans-un-logiciel-de-musique).
- **Préréglage.** Des réglages prêts à jouer pour un bloc.
- **Réponse impulsionnelle.** L’empreinte sonore d’un baffle, d’une pièce ou d’un appareil.
- **Saturation.** La déformation d’un son trop fort. Dans un ampli, elle est voulue. À l’entrée ou à la sortie de l’ordinateur, elle est à éviter.
- **Section parallèle.** Un groupe de voies qui jouent en même temps. Consultez [Jouer plusieurs sons en parallèle](#jouer-plusieurs-sons-en-parallele).
- **Suréchantillonnage.** Un calcul plus fin des modèles. Consultez [Réduire les sons parasites d’une forte distorsion](#reduire-les-sons-parasites-d-une-forte-distorsion).
- **Voie.** L’une des branches d’une section parallèle.
