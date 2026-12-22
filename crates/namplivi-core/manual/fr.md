# Manuel de Namplivi

Namplivi est un pédalier de guitare construit sur Neural Amp Modeler. Il se pilote entièrement au clavier, avec un lecteur d'écran. Le dernier chapitre donne tous les raccourcis.

## Avant de commencer

Namplivi demande Windows 11 en 64 bits, sur un processeur qui gère les instructions AVX2, un pilote ASIO et un lecteur d'écran. Windows 10 devrait marcher, mais n'a pas été essayé. L'installeur se télécharge sur la [page des versions](https://github.com/thyhellcat/namplivi/releases/latest). Sur Mac, téléchargez sur la même page l'image disque Namplivi.dmg, glissez Namplivi dans le dossier Applications, puis lancez-le une fois ; le chapitre « Namplivi sur Mac » dit ce qu'il demande.

## La coupure d'urgence

Un larsen, ou un modèle bien plus fort que le précédent, peut sortir très fort dans un casque ou des enceintes.

Ctrl+Maj+Espace coupe le son tout de suite, sans fondu, même quand Namplivi n'a pas le focus. La coupure vaut pour l'onglet local et pour chaque instance du plugin reliée à l'application. Sur Mac, la coupure est <!-- mute-chord-mac -->.

Un nouvel appui rend le son. Pendant 1,5 seconde après le dernier appui, un appui coupe seulement : la répétition de la touche ne rend pas le son par erreur. F5 rend aussi le son.

Sur Mac, depuis une autre application, la coupure d'urgence peut être annoncée par une voix du système au lieu de VoiceOver. Pour que ce soit VoiceOver, ouvrez Utilitaire VoiceOver, Général, et cochez « Permettre à AppleScript de contrôler VoiceOver ».

## Premier son

1. Lancez Namplivi.
2. Au premier lancement, la configuration audio s'ouvre d'elle-même, déjà remplie. Vérifiez le pilote ASIO (sur Mac, le périphérique d'entrée), le canal d'entrée de votre guitare et le périphérique de sortie, puis choisissez « Appliquer » : le son démarre. Si vous l'avez fermée sans l'appliquer, F5 la rouvre ; F4 l'ouvre à tout moment. Un court message d'accueil dit ensuite l'essentiel ; Aide, Message d'accueil le réaffiche.
3. Jouez : la chaîne d'exemple Queen of Clean est déjà ouverte.
4. Pour un autre son, Ctrl+M sur un bloc NAM ouvre le navigateur de modèles NAM. Choisissez un modèle, puis « Charger ». Ctrl+B ajoute un bloc.
5. F5 arrête le son. Un nouvel appui sur F5 le redémarre.

Si rien ne sort, Ctrl+I montre l'état de l'audio.

Pour régler le gain de votre interface audio, choisissez Audio, Vérifier le niveau d'entrée, ou le bouton du même nom dans les réglages globaux, pendant que le son est en marche. Namplivi dit « Jouez fort », écoute quelques secondes de jeu sans compter les silences, puis dit si l'entrée sature avant Namplivi, ou si elle est trop forte, correcte ou trop faible, et de combien sa crête est sous la saturation. Il ne change aucun réglage. Échap arrête l'écoute.

## Se repérer

### La fenêtre

La fenêtre principale contient l'arbre de la chaîne, le panneau des réglages de l'élément sélectionné, le bouton « Aide clavier », les onglets et les réglages globaux, au-dessus de l'arbre. Tab et Maj+Tab passent de l'un à l'autre : depuis l'arbre, Maj+Tab atteint les réglages globaux. Entrée sur un bloc mène à ses réglages, Échap ramène au bloc.

Les réglages globaux sont, dans l'ordre de Tab, les boutons « Vérifier le niveau d'entrée », « Accordeur », « État audio et modèle » et « Relevé numérique NAM », la liste « Mode d'entrée », dans l'onglet d'une piste seulement, puis le volume général. Chaque bouton fait ce que fait sa commande dans les menus. Sous Windows, son raccourci est dans son nom, comme « Accordeur (Ctrl+T) » ; sur Mac, VoiceOver le dit après le nom. Quand la commande ne peut pas agir, par exemple le relevé numérique sans bloc NAM sélectionné, le bouton est indisponible, et l'activer dit pourquoi.

Le volume général, dans les réglages globaux, agit sur toute la chaîne, après son dernier bloc, de -60 à +24 dB, 0 au départ. Le baisser supprime la saturation en sortie. Il ne change pas l'accordeur. Tapez-le dans son champ, ou déplacez-le de 1 dB de partout dans la fenêtre : sur un clavier français, la touche astérisque (\*) le baisse et la touche dollar ($) le monte ; sur un clavier belge, ce sont les touches micro (µ) et dollar ($) ; sur un clavier Apple français ou belge, les touches accent grave (\`) et dollar ($) ; sur un clavier américain, les touches antislash (\\) et crochet fermant (]). Ces deux touches sont reconnues par leur place : sur un autre clavier, ce sont les touches à la même place, et l'aide les nomme comme ce clavier. Il s'enregistre avec la chaîne, et Ctrl+Z, Commande+Z sur Mac, l'annule. Dans l'onglet d'une piste, il vient avant le Volume de sortie du plugin, que Namplivi ne change pas.

Quand la sortie sature, une touche corrige : sur un clavier français ou belge, la touche accent circonflexe (^) ; sur un clavier américain, la touche crochet ouvrant ([) ; sur un autre clavier, c'est la touche à la même place, que l'aide nomme comme ce clavier. Namplivi ne baisse jamais le volume de lui-même : la touche, ou Audio, Corriger la saturation en sortie, baisse le volume général de l'onglet affiché d'autant que la sortie a dépassé depuis la dernière correction, la dernière vérification du niveau de sortie ou le dernier changement de la chaîne, plus 1 dB, et dit de combien. Si rien n'a saturé, rien ne change et Namplivi le dit. Le même jeu ne sature alors plus ; montez votre casque ou vos enceintes pour retrouver le volume perdu. Ctrl+Z, Commande+Z sur Mac, l'annule. Dans un champ de texte, cette touche tape son caractère. Namplivi ne nomme cette touche que lorsqu'elle marche à cet instant : Namplivi devant, sur l'onglet qui sature.

Pour connaître la marge de la sortie, appuyez sur la touche qui la vérifie, pendant que le son est en marche : sur un clavier français ou belge, la touche ù ; sur un clavier américain, la touche apostrophe (') ; sur un autre clavier, c'est la touche à la même place, que l'aide nomme comme ce clavier. Audio, Vérifier le niveau de sortie fait la même chose. Namplivi dit « Jouez fort », écoute quelques secondes de jeu, puis dit de combien la crête est sous la saturation, ou de combien la sortie sature et quelle touche corrige. Il ne change pas le volume. Après un dépassement, la touche qui corrige baisse le volume du dépassement annoncé, plus 1 dB. Échap arrête l'écoute. Dans un champ de texte, cette touche tape son caractère.

Alt ouvre la barre de menus. La touche Applications ou Maj+F10 ouvre le menu contextuel de l'élément sélectionné, avec trois sous-menus : Bloc, Édition et Chaîne.

Une commande qui ne peut pas agir là où vous êtes est grisée dans les menus. Son raccourci dit pourquoi elle refuse.

### L'arbre de la chaîne

La chaîne est un arbre. Les blocs sont au premier niveau, et le son les traverse de haut en bas. Les flèches parcourent la chaîne ; Droite et Gauche ouvrent et ferment une section parallèle.

Chaque bloc a une case à cocher : cochée, le bloc joue ; décochée, il laisse passer le son sans le changer. Espace coche ou décoche. Les sections et les voies ont aussi leur case.

### F1

F1 marche partout : dans la fenêtre principale et dans chaque dialogue.

Un appui dit l'aide de l'élément qui a le focus : pour un bloc, son type et ses raccourcis ; pour un réglage, ses bornes, son unité et les touches qui le changent ; pour un bouton, ce qu'il fait.

Deux appuis rapides ouvrent cette aide dans une fenêtre, suivie de la liste de toutes les commandes, avec leurs raccourcis et si elles sont disponibles là où vous êtes. Échap ferme la fenêtre.

Ctrl+F1 ouvre ce manuel dans votre navigateur web, depuis la fenêtre principale et depuis chaque dialogue.

### La palette de recherche

Ctrl+Maj+P, ou Aide, Palette de recherche, ouvre la palette de recherche. Tapez quelques mots : elle trouve les commandes dont le nom ou l'aide les contient. Tous les mots doivent être trouvés ; les majuscules et les accents ne comptent pas. Flèche bas ou Tab mène aux résultats, Entrée lance la commande choisie, F1 dit son aide, Échap ferme la palette.

Un premier caractère change ce qu'elle cherche :

- `@` : un bloc de la chaîne, que la palette sélectionne ;
- `#` : un réglage du bloc sélectionné, où la palette met le focus ;
- `?` : l'aide d'une commande, sans la lancer ;
- `>`, ou rien : les commandes.

### Les annonces et le Journal

Au niveau Minimal, celui de départ, Namplivi annonce les échecs, les incidents audio, la coupure d'urgence et la raison pour laquelle une commande refuse d'agir. Le niveau Normal annonce aussi le modèle ou la réponse impulsionnelle choisis, l'ouverture et l'enregistrement d'une chaîne, l'annulation et le rétablissement, le démarrage et l'arrêt de l'audio. Le sous-menu Options, Niveau d'annonces choisit le niveau. Aux deux niveaux, Namplivi dit quand l'entrée ou la sortie de l'onglet local ou d'une instance reliée sature, avec le nom de l'onglet. Pour l'entrée, il le dit au plus une fois toutes les cinq secondes. Pour la sortie, il dit de combien, et nomme la touche qui corrige quand elle marche à cet instant, puis ne le redit que si le dépassement s'aggrave d'au moins 1 dB par rapport au dernier nombre dit, ou au premier dépassement qui suit une correction ou un changement de la chaîne. Options, Annoncer les saturations fait taire cette annonce ; le Journal la garde. Elle fait taire aussi le plugin qui n'est relié à aucune application.

Ctrl+J, ou Aide, Journal, ouvre le Journal : la liste des 500 derniers événements depuis le lancement de Namplivi. Entrée ouvre le texte d'un événement. Échap ramène là où vous étiez.

## Construire une chaîne

### Ajouter un bloc

Ctrl+B ouvre le dialogue « Ajouter un bloc ». Choisissez le type, au besoin l'un des préréglages fournis de ce type dans la liste « Préréglage », puis le nom, qui suit le type, puis le préréglage choisi, tant que vous ne le changez pas. Le bloc arrive après l'élément sélectionné, à la fin de la voie sélectionnée, ou à la fin de la chaîne si rien n'est sélectionné.

Un bloc NAM ouvre ensuite le navigateur de modèles NAM, où le bloc, encore vide, s'entend là où il arrivera. Le bloc est ajouté avec le modèle que vous chargez, sous le nom du fichier si vous avez gardé le nom proposé. Échap n'ajoute rien. Il en va de même d'un bloc NAM ajouté en parallèle.

Chaque effet a aussi son raccourci direct, qui ouvre le même dialogue avec le type déjà choisi : Ctrl+Maj+O pour un boost, Ctrl+Maj+D pour un delay, Ctrl+Maj+R pour une réverbération, Ctrl+Maj+M pour une modulation, Ctrl+Maj+C pour un compresseur, Ctrl+Maj+G pour un noise gate, Ctrl+Maj+E pour un égaliseur. « Ajouter une convolution… », dans le menu Chaîne, ouvre directement le navigateur de réponses impulsionnelles. « Ajouter un élargisseur stéréo… », « Ajouter un pitch shifter… » et « Ajouter un harmoniseur… », dans le même menu, n'ont pas de raccourci.

### Renommer et déplacer

F2 renomme l'élément sélectionné. Deux éléments voisins ne peuvent pas porter le même nom. Quand un nom est déjà pris, l'ajout, le collage et la duplication d'une voie ajoutent « (2) », « (3) ».

Alt+Haut et Alt+Bas déplacent l'élément avant ou après son voisin. Au bout, Namplivi dit qu'il ne va pas plus loin.

### Supprimer, copier, coller

Suppr supprime l'élément sélectionné, sans question : Ctrl+Z le rend. Le focus va à l'élément suivant, sinon au précédent, sinon au parent.

Ctrl+X coupe, Ctrl+C copie, Ctrl+V colle. Ce presse-papiers est celui de la chaîne, pas celui du système.

Quand le focus est sur une voie, ces touches agissent sur la voie, avec ses blocs et ses réglages. Une voie copiée se colle après la voie sélectionnée, et nulle part ailleurs. Alt+Haut et Alt+Bas déplacent une voie dans sa section ; pour la mettre dans une autre section, coupez-la et collez-la là-bas. Une section ne se colle qu'au premier niveau.

### Annuler et rétablir

Ctrl+Z annule, Ctrl+Y rétablit. Chaque modification de la chaîne et chaque changement de réglage est une étape. Une touche tenue fait une seule étape. Chaque onglet a son propre historique.

## Les modèles NAM

Un modèle NAM est un fichier `.nam` qui reproduit le son d'un ampli ou d'une pédale réels.

Namplivi est livré avec sept modèles d'amplis, dans le sous-dossier `examples` de `Documents\Namplivi\Models` (`~/Documents/Namplivi/Models` sur Mac). Le réglage Modèle d'un bloc qui joue l'un d'eux propose les autres. À chaque démarrage, Namplivi remet en place ceux qui manquent ou qui ont changé ; il ne touche à aucun de vos fichiers.

### Choisir un modèle

Ctrl+M, sur un bloc NAM, ouvre le navigateur de modèles NAM. Il montre les modèles du dossier et de ses sous-dossiers. Il s'ouvre dans le dernier dossier lu, sinon dans le dossier des modèles. Le focus est sur la liste, sur le modèle du bloc s'il y est, sinon sur le premier. Un dossier long à lire est annoncé.

Le navigateur contient, dans l'ordre :

- le dossier, que vous pouvez taper puis valider par Entrée, et les boutons « Choisir un dossier… » et « Actualiser » ;
- la recherche, qui cherche tous les mots tapés dans les noms des fichiers et des dossiers et dans les détails des modèles, sans tenir compte des majuscules ni des accents ;
- l'arborescence des dossiers de l'ordinateur, à partir de ses disques, pour choisir le dossier sans le taper : les flèches ne lisent rien ; la quitter sur un autre dossier le lit, et Entrée le lit puis va à la liste. Un disque entier n'est lu que par Entrée ;
- la liste des modèles, où « / » sépare les dossiers ;
- les détails du modèle sélectionné : son nom, son auteur, son architecture, la fréquence attendue, les niveaux qu'il déclare. Ce que le fichier ne dit pas est « Inconnu » ;
- la taille à charger, seulement pour un modèle qui en propose plusieurs ; la plus puissante est choisie d'avance ;
- les cases « Préécoute » et « Écouter seul » ;
- les boutons « Ouvrir un fichier… », « Charger » et « Annuler ».

Ctrl+L va au dossier, Ctrl+F à la recherche, Ctrl+R relit le dossier. Flèche bas, depuis la recherche, mène à la liste. Les flèches parcourent les modèles sans les charger. Entrée ou « Charger » charge le modèle sélectionné, Échap ferme le navigateur sans rien changer.

Ctrl+M sur un bloc Boost en fait un bloc NAM, qui garde son gain.

### La préécoute

« Préécoute » est cochée au départ : le modèle sélectionné dans la liste joue tout de suite à la place de celui du bloc. « Écouter seul » fait jouer le bloc sans le reste de la chaîne. Namplivi retient ces deux choix. Une préécoute n'entre ni dans l'annulation ni dans la chaîne enregistrée.

### La fréquence d'un modèle

La chaîne tourne à 48 kHz. Un modèle qui déclare une autre fréquence est refusé.

Un modèle qui ne déclare pas sa fréquence demande votre accord avant d'être chargé à 48 kHz. Namplivi retient votre accord pour ce fichier. Dans le navigateur, la préécoute le joue sans demander ; c'est le chargement qui demande.

### Brut ou Normalisé

Le réglage « Mode de sortie NAM » d'un bloc NAM a deux valeurs. Brut joue le modèle au niveau où il a été enregistré. Normalisé ramène son volume perçu à un niveau commun, pour comparer les modèles.

Quand vous chargez un modèle, le bloc part en Brut si le fichier du modèle dit que c'est une pédale, et en Normalisé sinon. Une fois que vous avez choisi Brut ou Normalisé à la main sur ce bloc, il garde ce mode quel que soit le modèle chargé ensuite. Normalisé marche même pour un modèle qui ne déclare pas son volume perçu : Namplivi le mesure en jouant un enregistrement de guitare à travers le modèle. Il est indisponible quand le bloc n'a pas de modèle, quand la mesure échoue, ou quand la correction dépasserait 60 dB.

### Une pédale avant l'ampli

Un modèle de pédale part de lui-même en Brut : en Normalisé, son niveau de sortie changerait, et l'ampli qui suit ne serait plus attaqué comme par la vraie pédale. Tous les fichiers ne disent pas quel matériel ils capturent : si une pédale part en Normalisé, passez son bloc en Brut. Les détails du navigateur de modèles donnent le type de matériel.

## Les réponses impulsionnelles

Une réponse impulsionnelle est un fichier WAV qui donne au son la couleur d'un baffle ou d'une pièce.

Ctrl+R, sur un bloc NAM, ouvre le navigateur de réponses impulsionnelles. Il se parcourt comme celui des modèles. La réponse choisie joue après le modèle du bloc : c'est d'habitude un baffle. « Écouter seul » fait entendre la réponse derrière le modèle du bloc, sans le reste de la chaîne ; il est grisé quand aucun modèle n'est chargé avant la réponse.

Ctrl+R de nouveau sur le même bloc remplace sa réponse ; Ctrl+Z remet l'ancienne. Ctrl+Maj+I retire la réponse d'un bloc NAM.

Un bloc Convolution ne joue qu'une réponse impulsionnelle, par exemple une pièce ou une réverbération. « Ajouter une convolution… », dans le menu Chaîne, ouvre le navigateur, puis ajoute le bloc sous le nom du fichier. Ctrl+R remplace sa réponse ; il en garde toujours une. Son Mélange part de 100 % pour un baffle et de 25 % pour une pièce : Namplivi reconnaît un baffle à ce que presque toute son énergie arrive dans les 100 premières millisecondes.

Namplivi accepte les fichiers WAV PCM 16, 24 ou 32 bits ou flottants 32 bits, mono ou stéréo, de 8 à 192 kHz, de 32 Mio au plus et de 20 secondes au plus une fois le silence de la fin retiré.

## Les réglages des blocs

### Changer un réglage

Le panneau des réglages montre un champ pour chaque nombre, une case pour chaque interrupteur et une liste pour chaque choix.

Dans un champ, Haut et Bas changent la valeur d'un petit pas, Page précédente et Page suivante d'un grand pas. Vous pouvez aussi taper une valeur, l'unité facultative, puis Entrée. Espace coche une case. Alt+Bas ouvre une liste. Échap ramène au bloc.

Un réglage qui n'agit pas dans le mode choisi est grisé et garde sa valeur.

Après le dernier réglage, le bouton « Rétablir les réglages » remet les valeurs du préréglage choisi dans la liste Préréglage du bloc, ou, sur Personnalisé et pour un bloc sans cette liste, les valeurs de départ du bloc : 0 dB sur chaque bande d'un égaliseur, par exemple. Le nom du bloc, son modèle ou sa réponse impulsionnelle et sa case ne changent pas, et Ctrl+Z rend les réglages. La même commande est dans le menu Bloc, le menu contextuel du bloc et la palette de recherche ; elle est indisponible quand les réglages sont déjà ceux qu'elle remettrait. Sur un harmoniseur dont la tonique, la gamme, le diapason ou la note la plus grave n'est plus à son départ, la commande demande d'abord s'il faut aussi rétablir ces réglages du morceau : Oui les rétablit avec les autres, Non, le choix par défaut, les garde, et Annuler ou Échap ne change rien.

### Les réglages compacts

Les réglages compacts montrent les réglages du bloc sur une seule rangée, à la place du panneau. Ctrl+E, ou la case « Réglages compacts » du menu Options, passe d'une vue à l'autre pour toute l'application.

Tab, depuis la chaîne, mène à la rangée. Gauche et Droite choisissent le réglage. Haut et Bas changent la valeur d'un petit pas, Page précédente et Page suivante d'un grand pas, Origine et Fin la mettent à ses bornes. Sur un nombre, Entrée ouvre un champ pour taper la valeur. Taper un chiffre, le signe moins ou le séparateur décimal l'ouvre aussi, avec ce caractère déjà écrit. Échap ramène au bloc. Tab depuis la rangée mène au bouton « Rétablir les réglages ».

### Le bloc NAM

- Gain d'entrée : la force avec laquelle le signal attaque le modèle ; plus de gain donne plus de saturation.
- Volume de sortie : le niveau du bloc après le modèle et sa réponse impulsionnelle, pour l'accorder aux autres blocs.
- Basses, Médiums, Aigus : l'égaliseur du bloc, toujours actif et sans case. À 5, ils laissent le son tel quel.
- Modèle, quand le bloc en a un : les modèles du même dossier, par ordre alphabétique. En choisir un le charge aussitôt, et Ctrl+Z rend le précédent. C'est la façon la plus rapide de comparer les captures d'un tone.
- Mode de sortie NAM : Brut ou Normalisé.
- Mélange entrée / modèle : la part du son qui entre dans le bloc, tel qu'il est avant le gain d'entrée, entendue à côté du son du modèle. À 100 %, sa valeur de départ, le modèle joue seul ; à 50 %, les deux jouent en entier ; à 0 %, le bloc rend son entrée inchangée.

### Boost

- Préréglage : Boost clair, Boost d’aigus ou Boost de médiums règlent d'un coup le type et le gain ; en changer un le remet en Personnalisé.
- Type : Propre monte seulement le niveau ; Aigus coupe les graves et Médiums accentue les médiums, tous deux en saturant doucement.
- Gain d'entrée : de combien le boost monte le niveau, pour pousser ce qui le suit.

### Delay

- Mode : Normal laisse le son où il est ; Ping-pong envoie les échos d'un côté à l'autre ; Décalage retarde un côté un peu plus que l'autre.
- Durée : le temps entre une note et son écho.
- Réinjection : la part de chaque écho qui revient en un nouvel écho ; plus elle est grande, plus les répétitions durent.
- Mélange : l'équilibre entre le son d'origine et les échos.
- Largeur, en Ping-pong et en Décalage : la séparation des échos entre les deux côtés.
- Premier écho à droite, en Ping-pong : les échos partent de la droite.
- Écart, en Décalage : de combien l'écho d'un côté arrive après celui de l'autre ; un peu élargit l'écho, davantage le dédouble.
- Droite en avance, en Décalage : l'écho de droite arrive en premier.
- Préréglage : règle d’un coup le mode, la durée, la réinjection et l’égaliseur pour un son connu, comme Slapback ou Écho à bande ; en changer un le remet en Personnalisé.
- Synchro au tempo : la durée devient une valeur de note, choisie dans Valeur de note. Dans un logiciel de MAO, le plugin suit le tempo du logiciel ; ailleurs, le delay suit son propre Tempo.
- Coupe-bas et coupe-haut des répétitions : retirent les graves et les aigus des échos, un peu plus à chaque répétition, comme une bande ou un delay analogique.
- Plateau grave, bande médium et plateau aigu : montent ou baissent les graves, les médiums et les aigus des échos, chacun avec sa fréquence ; la bande médium a aussi sa largeur (Q). À 0 dB, une bande est coupée.
- Un modèle NAM sur un delay : Ctrl+M, le même raccourci que pour un bloc NAM, place un modèle dans la boucle du delay. Le premier écho et chaque répétition le traversent, comme une machine à bande ou un circuit analogique ; le son d’origine jamais, et un delay contourné ne joue aucun modèle. « Retirer le modèle de boucle du delay », dans le menu Bloc, le retire.
- Gain d’entrée et niveau du modèle de boucle : la force avec laquelle les échos attaquent le modèle, puis leur niveau après lui. Le modèle rend les échos au niveau de ce qui y entre, suivi pendant le jeu : ils ne sont jamais plus forts que votre guitare.

Avec un modèle de boucle, la durée la plus courte est d’un bloc audio.

### Réverbération

- Préréglage : règle d’un coup le type, la persistance, l’amortissement, le mélange et la largeur pour un son connu, comme Petite pièce ou Ressort surf ; en changer un le remet en Personnalisé.
- Type : Numérique, Pièce, Plaque, Ressort ou Hall, une salle de concert.
- Persistance : la durée de la réverbération.
- Amortissement des aigus : plus il est fort, plus la réverbération sonne sombre.
- Mélange : l'équilibre entre le son d'origine et la réverbération.
- Largeur : l'étalement de la réverbération à gauche et à droite ; le son d'origine ne bouge pas.

### Modulation

Ctrl+Maj+M en ajoute une. Son type choisit l’effet ; les réglages qu’il n’utilise pas restent indisponibles et gardent leur valeur. Les deux chorus, le flanger et le vibrato imitent une ligne à retard analogique, avec son compandeur, sa bande passante limitée et son souffle ; le phaser imite une chaîne d’étages passe-tout ; les trémolos imitent une lampe et une photorésistance (optique), un étage de puissance dont la polarisation varie (polarisation), ou un filtre séparateur dont les graves et les aigus varient l’un contre l’autre (harmonique). Les deux chorus jouent toujours en stéréo.

- Préréglage : Chorus lent, Phaser lent ou Trémolo d’ampli règlent d'un coup le type et tous les réglages sauf la largeur ; en changer un le remet en Personnalisé.
- Type : Chorus, Chorus à trois voix, Flanger, Phaser, Vibrato, Trémolo optique, Trémolo de polarisation ou Trémolo harmonique.
- Vitesse : la vitesse du balayage de l’effet, en hertz.
- Profondeur : l’amplitude du balayage ; à 0, il reste immobile.
- Mélange, pour les deux chorus, le flanger et le phaser : l’équilibre entre le son d’origine et celui de l’effet.
- Réinjection, pour le flanger et le phaser : la part du son de l’effet qui y revient ; sous 0, elle revient inversée.
- Manual, pour le flanger : son retard au milieu du balayage.
- Étages, pour le phaser : 4, 6, 8 ou 12.
- Largeur, pour les deux chorus : l’écart entre les voix à gauche et à droite.
- Âge : l’usure du circuit, plus sombre, plus bruité et plus instable à mesure qu’elle monte ; à 0, il est propre.
- Drive : la force avec laquelle le son pousse le circuit à saturer, à peu près au même niveau.
- Compandeur, pour les deux chorus, le flanger et le vibrato : combien le circuit comprime le son avant son retard et le détend après, pour que l’effet respire avec le jeu.

### Compresseur

Le Type choisit entre un compresseur Pédale, aux quelques réglages simples, et un compresseur Studio. Chaque type garde ses valeurs quand vous passez à l'autre.

- Préréglage : règle d'un coup le type et ses réglages. Léger, Sustain, Squash, Limiteur et Basse régulière sont de type Studio, et ne touchent pas à son mélange ; Rythmique régulière et Long sustain sont de type Pédale. L'autre type reprend ses valeurs par défaut. Changer un de ces réglages, ou le type, le remet en Personnalisé.

En Pédale :

- Sustain : combien le compresseur égalise le niveau et tient les notes.
- Attaque : Rapide saisit le début de chaque note ; Lente laisse passer l'attaque du médiator.
- Mélange : l'équilibre entre le son d'origine et le son compressé.
- Niveau : le niveau de sortie, pour compenser ce que la compression retire.

En Studio :

- Seuil : le niveau au-dessus duquel le compresseur baisse le son.
- Ratio : la force de la réduction ; à 4, 4 dB au-dessus du seuil ressortent en 1 dB.
- Attaque : la vitesse à laquelle le compresseur réagit.
- Relâchement : la vitesse à laquelle il relâche.
- Gain de sortie : le niveau après la compression.
- Mélange : l'équilibre entre le son d'origine et le son compressé.

### Noise gate

- Préréglage : Noise gate doux ou Noise gate serré règlent d'un coup le seuil, le relâchement, le maintien et la plage ; en changer un le remet en Personnalisé.
- Seuil : le niveau que le signal doit atteindre pour que le gate s'ouvre ; en dessous, il se ferme et fait taire le bruit.
- Relâchement : la vitesse à laquelle le gate se ferme.
- Maintien : combien de temps le gate reste ouvert, pour ne pas couper la fin des notes.
- Plage : de combien le gate baisse le son quand il est fermé.

### Convolution

- Niveau : le niveau de la réponse impulsionnelle seule.
- Mélange : l'équilibre entre le son d'origine et la réponse.

### Égaliseur

Six bandes, toutes à plat au départ : un égaliseur laissé à plat ne change pas le son. La première est le plateau grave, qui monte ou baisse tout ce qui est sous sa fréquence ; la dernière est le plateau aigu, tout ce qui est au-dessus de la sienne ; les quatre bandes entre eux, ce qui est autour de la leur. Les réglages d'une bande ou d'un plateau portent sa fréquence actuelle : « Gain, bande 850 Hz », « Gain, plateau grave 120 Hz ».

- Préréglage : Plus de présence, Basses plus serrées ou Médiums pour solo règlent d'un coup toutes les bandes ; en changer une le remet en Personnalisé.
- Fréquence, plateau grave, bande 2 à 5 et plateau aigu : de 20 à 20000 Hz.
- Gain : de -15 à +15 dB ; à 0 dB, la bande ou le plateau est sans effet.
- Largeur, pour les quatre bandes du milieu : bas, la bande est large et douce ; haut, étroite.

### Élargisseur stéréo

Il élargit un son mono : ce qui est au-dessus de sa fréquence de séparation arrive un peu plus tard à droite, avec un retard qui varie lentement, et le grave reste au centre. Il se place en général à la fin de la chaîne. Un son déjà stéréo garde ses deux côtés.

- Préréglage : Léger élargissement ou Élargissement pour casque règlent d'un coup la largeur et la fréquence de séparation ; en changer une le remet en Personnalisé.
- Largeur : de 0 à 100 % ; à 0 %, le son passe tel qu'il est arrivé.
- Fréquence de séparation : de 32,5 à 520 Hz ; en dessous, le son reste au centre.

### Pitch shifter

Il transpose le son de deux octaves au plus, vers le grave ou l'aigu. Il se place en général au début de la chaîne. Il retarde le son, comme un harmoniseur et, bien moins, un bloc NAM quand le suréchantillonnage des modèles NAM est en marche : votre logiciel de MAO est prévenu de son retard et le rattrape, et une section parallèle l'attend.

- Préréglage : règle d'un coup la transposition, la fenêtre d'analyse et le mélange pour un intervalle connu, comme Octave en dessous ou Doublure à la quinte ; changer l'un d'eux le remet en Personnalisé. Une transposition joue seule ; une doublure garde la guitare et ajoute son intervalle à chaque note, au-dessus d'elle sauf la Doublure à l’octave grave, qui ajoute l'octave en dessous comme une pédale d'octave : un écart fixe qui ne suit pas la tonalité, si bien qu'une tierce ne tombe juste que sur certaines notes d'une gamme.
- Transposition : de -24 à 24 demi-tons ; Haut et Bas changent d'un demi-ton, Page haut et Page bas d'une octave, et une valeur décimale se tape.
- Fenêtre d'analyse : 20, 30, 40 ou 60 ms ; plus longue, elle suit mieux les notes graves et retarde plus le son.
- Mélange : l'équilibre entre le son d'origine et le son transposé.
- Caler l'attaque pour la réécoute : décochée, la note vient au plus tôt sous les doigts ; cochée, elle tombe en place quand vous réécoutez une prise, mais vient plus tard quand vous jouez. Un logiciel de MAO enregistre en général la guitare brute et refait passer la prise dans le plugin à chaque lecture, en avançant la piste du retard que le bloc annonce : une note venue plus tôt que ce retard serait alors en avance sur les autres pistes. La case part cochée dans le plugin et décochée dans l'onglet local, où rien ne rattrape le retard. Dès que vous la changez, votre choix est enregistré avec la chaîne et la suit partout.

### Harmoniseur

Il ajoute à ce que vous jouez une seconde voix, à un intervalle qui suit la tonalité du morceau : en mi mineur, la tierce au-dessus de mi est sol, trois demi-tons plus haut, celle au-dessus de fa dièse est la, trois demi-tons aussi, mais celle au-dessus de sol est si, quatre demi-tons plus haut. Il retarde le son autant qu'un pitch shifter neuf ; votre logiciel de MAO est prévenu de son retard et le rattrape, et une section parallèle l'attend.

- Préréglage : règle d'un coup l'intervalle, le sens et le mélange, comme Tierce au-dessus pour des guitares jumelles ou Quinte au-dessus pour un power chord ; changer l'un d'eux le remet en Personnalisé. Tierce discrète au-dessus garde la voix derrière la guitare. La tonique et la gamme restent celles du morceau.
- Tonique : la note qui donne son nom à la tonalité, mi au départ.
- Gamme : Majeure, Mineure naturelle, Dorienne ou Mineure harmonique, mineure naturelle au départ.
- Intervalle : Tierce, Quarte, Quinte ou Sixte, comptées en notes de la gamme.
- Sens : la voix Au-dessus ou En dessous de la note jouée.
- Mélange : l'équilibre entre le son d'origine et la voix ajoutée. À 100 %, on n'entend que la voix.
- Note la plus grave : en dessous, une note ne reçoit pas de voix et le son d'origine joue seul, si bien qu'un riff sur les cordes graves reste sans harmonie ; à 100 % de mélange, on n'entend rien. Sol dièse 1 au départ, la plus grave qu'il reconnaît avec le diapason à 440 Hz : chaque note reçoit une voix.
- Intervalles justes : cochée, la voix prend le rapport pur de son intervalle, 5/4 pour une tierce majeure, 3/2 pour une quinte, et se fond avec la note jouée sans battements ; décochée au départ, elle prend les intervalles d'une guitare accordée.
- Diapason du La 4 : la fréquence du la sur lequel votre guitare est accordée, de 392 à 494 Hz, 440 Hz au départ. Réglez-le sur votre accord, 432 ou 415 Hz par exemple, et l'harmoniseur reconnaît vos notes.
- Glissement : de 0 à 1000 ms, le temps que met la voix pour glisser d'une note à la suivante ; à 0, sa valeur de départ, elle saute d'un coup. Une note jouée après un silence part sur sa propre voix.
- Tonalité de la voix : de -12 à 12 dB, assombrit la voix sous 0, sa valeur de départ, et l'éclaircit au-dessus, en baissant ou en montant ses aigus ; la guitare ne change pas.
- Corriger les formants : cochée, la voix garde le timbre de la guitare au lieu de devenir plus mince en montant ou plus sourde en descendant ; décochée au départ.
- Détecter sur le son clair : cochée, l'harmoniseur reconnaît la note sur la guitare telle qu'elle entre dans la chaîne, avant tout bloc, et transpose toujours le son qui lui arrive ; derrière une distorsion, la note est reconnue aussi vite que sans elle. Un bloc placé avant lui qui retarde le son, comme un pitch shifter, ne décale pas la note reconnue ; dans une voie parallèle aussi, la note est celle de l'entrée de la chaîne. Décochée au départ.

« Régler la tonique en jouant une note », dans le menu Bloc, donne à l'harmoniseur sélectionné la tonique de la note que vous jouez, au lieu de la choisir dans la liste : jouez une note et laissez-la sonner, l'harmoniseur dit la tonique retenue. Ctrl+Z rend la précédente ; Échap arrête l'écoute sans rien changer. Sans note reconnue en dix secondes, rien ne change. La commande demande que le son tourne, et elle est indisponible sur un harmoniseur contourné, pendant la coupure d'urgence et pendant la préécoute d'un fichier.

Il suit une note à la fois : un accord n'a pas de voix, ou une voix fausse. La voix arrive un instant après l'attaque, le temps de reconnaître la note, un peu plus tard pour les notes graves. Il reconnaît les notes au-dessus de 50 Hz : avec le diapason à 440 Hz, la plus grave est le sol dièse 1, à 52 Hz, bien au-dessous du mi grave d'une guitare ; plus bas, et tant qu'aucune note n'est reconnue, seul le son d'origine se joue, et à 100 % de mélange on n'entend rien. Une note hors de la gamme prend l'intervalle de la note de la gamme juste au-dessous.

## Jouer en parallèle

Une section parallèle partage le son entre plusieurs voies, qui jouent en même temps. Ses voies sont au deuxième niveau de l'arbre, et leurs blocs au troisième.

Ctrl+Maj+B ouvre le dialogue « Ajouter un bloc en parallèle ». Sur un bloc du premier niveau, il crée une section « Parallèle » à deux voies : le bloc d'origine dans la première, le nouveau dans la seconde. Sur une voie ou un bloc d'une voie, il ajoute une voie après celle-ci ; sur une section, une dernière voie. Une section a huit voies au plus, et une voie ne contient pas de section.

Ctrl+D, Commande+D sur Mac, duplique en parallèle : la copie du bloc sélectionné va dans une nouvelle voie à côté de la sienne, et prend le focus. Sur un bloc du premier niveau, le bloc et sa copie forment une section « Parallèle », chacun dans sa voie. Sur une voie, la copie est la voie entière, avec ses blocs et ses réglages. Une section ne se duplique pas en parallèle : copiez-la, puis collez-la. Ctrl+Z annule le tout en une étape.

Alt+Gauche et Alt+Droite font passer un bloc à la fin de la voie précédente ou suivante. Une voie vidée disparaît. Une section réduite à une voie rend ses blocs à la chaîne, si ni la section ni cette voie ne sont contournées ou réglées. Tout cela s'annule en une étape.

Les réglages d'une voie :

- Volume de la voie : son niveau dans le mélange de la section.
- Panoramique : au centre, les deux côtés jouent à plein volume ; vers un côté, l'autre baisse, jusqu'au silence à 100 %. Depuis la chaîne, Ctrl+Maj+Gauche et Ctrl+Maj+Droite le déplacent, Ctrl+Maj+Origine le remet au centre.
- Inverser la polarité : retourne la forme d'onde de la voie.
- Couper cette voie : la fait taire sans la retirer.
- Écouter cette voie seule : fait taire les autres voies de la section.
- Retard de la voie : décale son son par rapport aux autres voies.

Le réglage de la section, « Compenser les différences de retard et de polarité », coché au départ, retarde les voies les plus rapides et redresse celles qui sont inversées, d'après la mesure de leurs modèles, pour qu'elles ne s'annulent pas entre elles. Un modèle dont le retard ou la polarité n'est pas net reste tel quel. « Inverser la polarité » d'une voie s'ajoute à cette correction.

Ctrl+Maj+L donne le même niveau aux voies d'une section : Namplivi dit « Jouez », écoute quelques secondes de jeu, puis règle le volume de chaque voie pour les amener toutes à leur niveau moyen, et dit les volumes. Les voies coupées ou contournées restent telles quelles. La commande agit sur la section qui contient la sélection ; sur une voie, Tab atteint d'abord son bouton, « Égaliser les voies ». Le son doit être en marche. Échap arrête l'écoute, et Ctrl+Z annule le résultat en une étape.

## L'accordeur

Ctrl+T, Commande+T sur Mac, ouvre l'accordeur dans un dialogue ; l'accordeur tourne jusqu'à la fermeture du dialogue, et l'audio démarre s'il était arrêté. L'accordeur écoute toujours la guitare avant la chaîne. Il entend aussi une basse, jusqu'au si grave d'une cinq cordes. Par défaut, vous entendez seulement la note de référence, sans votre guitare.

Jouez une corde. L'accordeur dit la note la plus proche et la joue tant que la corde sonne : c'est la note de référence. Tournez la mécanique jusqu'à ce que votre corde sonne comme elle. Plus vous approchez, plus le son s'enrichit : une note à l'octave au-dessus apparaît quand vous êtes proche, puis une seconde, deux octaves au-dessus, quand la corde est juste. Quand vous entendez les trois, la corde est accordée.

Cette explication s'ouvre d'elle-même la première fois que vous ouvrez l'accordeur. F1 pressé deux fois dans son dialogue la rouvre.

Le dialogue contient :

- Note entendue : la note et l'écart de la guitare, par exemple « La 2, 4 cents trop haut » ;
- Dire la note : la dit tout de suite ;
- Dire les notes, cochée au départ : chaque note jouée est dite une fois sa hauteur posée, puis son écart est redit quand il change ;
- Dire l'écart, cochée au départ : décochée, seul le nom de la note est dit ;
- Ce qu'on entend : la note de référence seule (au départ), la note de référence et la guitare sèche, c'est-à-dire sans effet, ou la note de référence et la chaîne ;
- la forme d'onde de la note de référence : carrée, dent de scie (au départ), sinusoïdale ou triangulaire ;
- le diapason du La 4, de 400 à 480 Hz, 440 Hz au départ ;
- le seuil de justesse, de 1 à 10 cents, 3 au départ ;
- la tenue de note, de 50 à 500 ms, 100 au départ : combien de temps une nouvelle note doit tenir avant que l'accordeur la prenne ;
- les volumes de la note de référence, de sa note de base et de ses deux octaves.

Chaque réglage s'applique aussitôt et est gardé pour la fois suivante. Pour régler l'intonation, accordez la corde à vide, puis jouez-la à la 12e case : l'écart dit dans quel sens déplacer le pontet.

## Enregistrer et ouvrir une chaîne

Ctrl+S enregistre la chaîne ; la première fois, Namplivi demande où. Ctrl+Maj+S l'enregistre dans un autre fichier. Ctrl+O ouvre une chaîne enregistrée. Ctrl+N vide la chaîne. Les fichiers de chaîne portent l'extension `.namplivi` et vont par défaut dans `Documents\Namplivi\Chains`, sur Mac `~/Documents/Namplivi/Chains`.

Namplivi est livré avec des chaînes d'exemple, faites pour qu'on parte d'elles, dans le sous-dossier `examples` du dossier des chaînes. Elles jouent les modèles d'exemple. Namplivi les remet en place à chaque démarrage et n'enregistre jamais rien dans ce sous-dossier : Ctrl+S sur un exemple, ou la question sur ses modifications, demande où enregistrer votre version, parmi vos chaînes.

Ctrl+O ouvre le sélecteur de chaînes, le focus sur la liste. Il se parcourt comme le navigateur de modèles : dossier, recherche, arborescence, liste, détails. Les détails de la chaîne sélectionnée donnent ses blocs dans l'ordre, avec les voies des sections parallèles, les modèles et réponses impulsionnelles qu'elle joue, ceux qui sont introuvables, et la date de modification du fichier. La recherche regarde aussi dans ces détails : le nom d'un modèle trouve les chaînes qui le jouent. Entrée ouvre la chaîne sélectionnée, Échap laisse la vôtre comme elle est. Un fichier abîmé est dans la liste avec la raison ; il ne s'ouvre pas. « Ouvrir un fichier… » passe par la boîte de dialogue du système. La case « Préécoute », décochée au départ, fait entendre la chaîne sélectionnée à la place de la vôtre dès que les flèches s'arrêtent sur elle ; Échap rend la vôtre. Une chaîne qui ne peut pas jouer dit pourquoi dans ses détails.

Fichier, Projets récents liste les neuf dernières chaînes ouvertes ou enregistrées, la plus récente en premier ; un chiffre en ouvre une. Fichier, Projet suivant et Projet précédent parcourent les chaînes du dossier de la chaîne ouverte, par ordre alphabétique, et s'arrêtent aux bouts.

Le fichier garde la chaîne, ses noms et ses réglages, et une copie de ses modèles et de ses réponses impulsionnelles : il s'ouvre sur n'importe quel ordinateur, même si vous déplacez ou effacez ces fichiers. Si un modèle ou une réponse impulsionnelle est introuvable à l'enregistrement, Namplivi enregistre le reste et nomme ce qui manque ; il entre à l'enregistrement suivant s'il est revenu. Le fichier ne garde pas la configuration audio, qui appartient à l'ordinateur. Quand un enregistrement change le fichier, la version précédente devient un fichier `.bak`. S'il ne reste rien de la chaîne enregistrée, Ctrl+S demande où enregistrer, pour ne pas la remplacer.

À l'ouverture d'une chaîne, un fichier encore à sa place est joué de là ; sinon, Namplivi met la copie de la chaîne dans un dossier à lui. Si la chaîne n'a pas de copie, Namplivi cherche le fichier à côté d'elle, puis dans votre dossier de modèles ou de réponses impulsionnelles, même sous un autre nom. Il nomme ce qu'il ne trouve pas, avec les blocs concernés ; le reste de la chaîne s'ouvre. Si un modèle ne déclare pas sa fréquence, Namplivi demande votre accord, même si l'auteur de la chaîne a donné le sien ; sans lui, la chaîne ne s'ouvre pas.

Un fichier abîmé est refusé, et la chaîne ouverte ne change pas. Les versions précédentes de Namplivi n'ouvrent pas les chaînes que celle-ci enregistre ; celle-ci ouvre les leurs.

Avant Ctrl+N, Ctrl+O ou la fermeture de Namplivi, si la chaîne a des modifications non enregistrées, Namplivi demande s'il faut les enregistrer. Dans l'onglet d'une piste, Ctrl+N et Ctrl+O ne demandent rien : Ctrl+Z annule. Pendant une mise à jour, Namplivi ne demande rien : il met les modifications de côté et les rend au démarrage suivant.

Au lancement, Namplivi rouvre la chaîne que vous aviez ouverte en le quittant. Si le son était en marche, il repart tout seul ; arrêté par F5, il reste arrêté ; sous la coupure d'urgence, il revient coupé. Après un arrêt inattendu, Namplivi restaure votre chaîne avec ses modifications non enregistrées, et le dit ; le son attend alors F5. S'il n'a pas de chaîne à rouvrir, il ouvre la chaîne d'exemple Queen of Clean, comme au premier lancement.

## Les préréglages de bloc

Un préréglage garde le son d'un bloc : ses réglages, et son modèle ou sa réponse impulsionnelle. Dans le menu Bloc, « Enregistrer le bloc comme préréglage… » ouvre le dialogue d'enregistrement du système, dans le dossier du type du bloc et avec le nom du bloc : changez-les à votre gré ; il demande avant de remplacer un fichier. « Charger un préréglage… » (Ctrl+P) ouvre le même navigateur que les modèles NAM, sur les préréglages du type du bloc sélectionné, puis sur le dernier dossier d'où un préréglage a été chargé. Les détails donnent le type de bloc de chaque préréglage, et le modèle ou la réponse impulsionnelle qu'il charge ; Préécoute le fait entendre dans la chaîne. Le préréglage choisi remplace les réglages du bloc, qui garde son nom et reste actif ou contourné. Un préréglage d'un autre type de bloc est refusé. « Ajouter depuis un préréglage… » (Ctrl+Maj+A) ouvre le navigateur sur le dossier des préréglages, dont les sous-dossiers sont les types de bloc, et ajoute celui que vous choisissez comme nouveau bloc actif, nommé d'après lui, là où Ctrl+B ajouterait un bloc. Ctrl+Z annule un chargement ou un ajout en une étape.

Un préréglage ne contient pas son modèle ni sa réponse impulsionnelle, seulement leur emplacement et leur empreinte. Si l'un d'eux a été déplacé ou a changé, le reste du préréglage s'applique, et Namplivi dit quel fichier a été écarté.

Namplivi est livré avec ses propres préréglages. Ceux des effets sont dans la liste Préréglage de chaque bloc, premier de ses réglages ; enregistrer un bloc comme préréglage garde celui où il est.

Les préréglages vont dans `Documents\Namplivi\Presets` (`~/Documents/Namplivi/Presets` sur Mac), un dossier par type de bloc. Dans le menu Fichier, Ouvrir un dossier, « Ouvrir le dossier des préréglages » l'ouvre, pour renommer, supprimer ou copier des préréglages.

## TONE3000

TONE3000 est un site gratuit de modèles et de réponses impulsionnelles. Il demande un compte, gratuit lui aussi. Ctrl+Maj+T ouvre la fenêtre TONE3000 de Namplivi.

### Se connecter

« Se connecter à TONE3000 » ouvre votre navigateur ; une fois connecté, il vous renvoie à Namplivi. Si cela ne marche pas, « Se connecter par un code » affiche un code à taper sur la page de connexion de TONE3000 : « Copier le code » le copie, « Ouvrir la page de connexion » le copie et ouvre la page, le code déjà rempli. Namplivi garde la connexion dans le gestionnaire d'identifiants de Windows, ou sur Mac dans votre trousseau de session. TONE3000, Se déconnecter de TONE3000 l'oublie.

### Chercher

- Onglets, une liste chacun : Recherche, Favoris, Tendances, Nouveautés, Mes téléchargements sur TONE3000 ou Mes sons, ceux que vous y avez publiés. Gauche et Droite sur les onglets, ou Ctrl+Tab et Ctrl+Maj+Tab de partout dans la fenêtre, passent de l'un à l'autre.
- Type : Modèles NAM, Réponses impulsionnelles ou Tout.
- Matériel : des cases pour Tout, qui coche ou décoche toutes les autres, Ampli et baffle, Tête d'ampli, Baffle, Pédale, Matériel de studio, Espace acoustique, Expérimental. Espace coche, Entrée relance la liste. Aucune case cochée vaut toutes.
- Architecture : A2, A1 ou Personnalisée.
- Filtrer, en Recherche, Favoris, Mes téléchargements et Mes sons : des mots, puis Entrée.
- Trier par, en Recherche seulement : Pertinence, Tendance, Plus récents ou Plus téléchargés.
- Créateurs vérifiés seulement : les sons des créateurs que TONE3000 a vérifiés.
- Modèles calibrés seulement, pour une recherche de modèles : les sons qui ont un modèle disant à quel niveau il a été capturé.

La liste « Sons » donne les résultats, et la « Fiche du son » les détails du son sélectionné : créateur, marques, tags, licence, nombre de modèles, description. « Ouvrir la page du son sur TONE3000 » ouvre sa page dans le navigateur. Ctrl+D ajoute le son à vos favoris ou l'en retire.

### Télécharger

Depuis la liste, le bouton après la fiche du son télécharge le son sélectionné sans l'ouvrir. « Télécharger » prend tout le son, « Télécharger les modèles manquants » seulement ce qui n'est pas sur votre disque, et « Retélécharger » remplace tout, avec votre accord.

Entrée ouvre un son. Cochez avec Espace les modèles que vous voulez, puis choisissez le bouton de téléchargement, qui dit ce qu'il va prendre. Un modèle déjà téléchargé porte la mention « déjà téléchargé ». Un modèle déjà téléchargé n'est remplacé qu'avec votre accord. Échap annule un téléchargement en cours, puis revient en arrière, puis ferme la fenêtre.

Les modèles vont dans votre dossier des modèles, les réponses impulsionnelles dans votre dossier des réponses impulsionnelles, chaque son dans son propre dossier nommé « Créateur - Titre ».

### Écouter et charger

« Écouter » joue le son sélectionné à la place du bloc sélectionné de votre chaîne. La chaîne ne change pas et rien ne reste sur votre disque. Le bouton devient « Arrêter l'écoute » ; choisir un autre son ou fermer la fenêtre l'arrête aussi.

« Charger dans le bloc sélectionné » et « Ajouter comme nouveau bloc » mettent le son dans votre chaîne, en le téléchargeant d'abord s'il n'est pas sur votre disque, puis ferment la fenêtre. Depuis la liste, ces trois boutons prennent le premier modèle de l'architecture choisie ; dans un son ouvert, le modèle où vous êtes.

### Supprimer un téléchargement

Dans Mes téléchargements sur TONE3000, Suppr, ou le menu contextuel, envoie les fichiers du son sélectionné à la Corbeille. Si votre chaîne s'en sert encore, Namplivi demande d'abord, et nomme les blocs : ils perdent leur fichier, et un bloc de convolution est supprimé. Le son reste dans cette liste, qui est celle de votre compte.

## Le plugin dans un logiciel de MAO

Sous Windows, l'installeur met le plugin VST3 dans le dossier VST3 de Windows. Sur Mac, l'application installe le plugin VST3 dans votre dossier VST3 à chaque démarrage, s'il manque ou diffère du sien, et porte une Audio Unit version 3, que macOS trouve en elle : Logic et GarageBand ne chargent que l'Audio Unit. Ajoutez l'effet Namplivi sur une piste de votre logiciel de MAO.

La fenêtre du plugin a un bouton « Éditer dans Namplivi ». Il lance l'application si elle n'est pas ouverte, et lui ouvre un onglet pour cette piste. L'onglet porte le nom de la piste, suivi du nom du logiciel de MAO s'il le donne ; si le logiciel ne nomme pas la piste, il s'appelle « Instance 1 », « Instance 2 ». Dans cet onglet, vous construisez la chaîne comme dans l'onglet local.

Ctrl+Tab et Ctrl+Maj+Tab passent d'un onglet à l'autre, Ctrl+1 à Ctrl+9 vont à un onglet par sa place. Ctrl+F4 ferme l'onglet d'une piste ; l'onglet local ne se ferme pas.

L'onglet d'une piste a un réglage « Mode d'entrée », dans les réglages globaux : Moyenne des deux canaux, Gauche seul, Droite seul ou Double mono.

Le logiciel de MAO démarre l'audio et gère les périphériques : F5 ne sert pas dans cet onglet, et F4 n'y règle que le niveau d'entrée maximal de votre interface et le suréchantillonnage des modèles NAM. Il peut automatiser deux réglages du plugin, Gain d'entrée et Volume de sortie. La chaîne s'enregistre avec le projet du logiciel de MAO ; dans cet onglet, Ctrl+S en enregistre une copie dans un fichier.

Dans l'onglet d'une piste, Ctrl+T ouvre le même accordeur, qui tourne dans le plugin : il écoute l'entrée de la piste et joue sa note de référence dans la piste. Il s'arrête quand le dialogue se ferme ou que la liaison avec l'application prend fin, et ne joue aucune note de référence dans un export hors temps réel.

Une instance qui n'est reliée à aucune application n'a pas de coupure d'urgence : servez-vous alors des commandes de votre logiciel de MAO.

Quand sa sortie dépasse le niveau maximal, le plugin ne coupe pas le son : baissez la piste dans votre logiciel de MAO, et le son est intact. Si l'instance n'est reliée à aucune application, le plugin dit par votre lecteur d'écran de combien la sortie dépasse, puis ne le redit que si le dépassement s'aggrave d'au moins 1 dB ; sa fenêtre le garde dans le champ « Erreurs ». Options, Annoncer les saturations, dans Namplivi, fait taire aussi cette annonce, tout de suite dans les instances déjà ouvertes. Sur Mac, macOS demande une fois si Namplivi peut contrôler VoiceOver : l'Audio Unit en a besoin pour parler. Le plugin VST3 parle au nom de votre logiciel de MAO : derrière une autre application, vous ne l'entendez que si ce logiciel a cette autorisation.

L'application et le plugin doivent être de la même version. Sous Windows, l'installeur met en place les deux ensemble et demande de fermer votre logiciel de MAO s'il utilise le plugin ; sur Mac, l'application met ses plugins à jour à son démarrage.

## Les réglages de l'application

### Audio

F4 ouvre la configuration audio :

- Pilote ASIO, et le bouton « Panneau du pilote… » qui ouvre les réglages du pilote ;
- Niveau d'entrée maximal en dBu, facultatif : voir plus bas ;
- Fréquence en hertz ; la chaîne tourne toujours à 48 kHz et Namplivi convertit les autres fréquences ;
- Période demandée en échantillons ;
- Canal d'entrée ;
- Périphérique de sortie : les sorties du pilote ASIO, ou un périphérique de Windows, qui ajoute de la latence ;
- Canal de sortie gauche et Canal de sortie droite ;
- le bouton « Son test », qui joue un son court à gauche, puis à droite, avec les choix montrés, appliqués ou non ;
- Suréchantillonnage des modèles NAM : voir plus bas ;
- les boutons « Actualiser les périphériques », « Appliquer » et « Annuler ».

Namplivi garde cette configuration pour les prochains démarrages. Si le pilote disparaît, par exemple quand l'interface est débranchée, Namplivi le rouvre de lui-même quand il revient. Il retient aussi la fréquence, la période et les canaux utilisés la dernière fois avec chaque périphérique, et les remet quand vous le choisissez de nouveau.

Le niveau d'entrée maximal sert à attaquer un modèle NAM comme lors de sa capture. La fiche technique de votre interface le donne pour l'entrée instrument, en général avec le gain au minimum ; il ne vaut que pour cette position du bouton de gain. Namplivi règle alors le niveau devant chaque modèle qui déclare le sien ; quand plusieurs blocs NAM se suivent, seul le premier est réglé ainsi, sauf si celui qui précède transmet son niveau réel. C'est ce que fait un bloc NAM suivi d'un autre, en mode Brut comme en mode Normalisé, si son modèle déclare son niveau de sortie et le modèle suivant son niveau d'entrée : il joue alors à ce niveau réel au lieu de celui de son mode, et le modèle suivant est attaqué comme dans la réalité. Sinon, un bloc en mode Brut joue au niveau où il a été enregistré. Le dernier bloc NAM garde son mode. Ce niveau est retenu pour chaque interface, et les instances du plugin s'en servent aussi. Si vous ne le connaissez pas, laissez le champ vide et réglez votre niveau avec le bouton de gain de votre interface.

Le suréchantillonnage des modèles NAM les calcule à 2, 4 ou 8 fois la fréquence de la chaîne. Une forte distorsion crée des fréquences très aiguës que la fréquence normale ne peut pas contenir : elles reviennent plus bas, en fausses notes. Plus le nombre est grand, moins il en reste, mais le processeur travaille à peu près autant de fois plus pour chaque bloc NAM ; si le son craque, choisissez un nombre plus petit. Les modèles de type LSTM restent à la fréquence normale. Les instances du plugin utilisent aussi ce réglage. Au départ, il est sur « Non ».

Ctrl+I ouvre la fenêtre « État audio et modèle » : le pilote, la fréquence et la période effectives, la latence totale, la crête de l'entrée, celle de la sortie sous la saturation ou au-dessus, la charge, celle de chaque bloc, du plus coûteux au moins coûteux, les erreurs et le modèle du bloc sélectionné. Échap la ferme.

Ctrl+L ouvre le relevé numérique du bloc NAM sélectionné. « Relever deux secondes » mesure les niveaux à l'entrée de Namplivi, à l'entrée du modèle et à la sortie du bloc. Dans l'onglet local, l'audio doit être démarré ; dans l'onglet d'une piste, votre logiciel de MAO doit être en lecture.

### Langue

Namplivi parle allemand, anglais, espagnol, français, italien, japonais et portugais du Brésil. Sous Windows, il prend la langue de Windows, ou l'anglais si Windows en parle une autre. Sur Mac, il prend la première des langues préférées réglées dans macOS qu'il parle, ou l'anglais s'il n'en parle aucune. Le sous-menu Options, Langue en change tout de suite, et Namplivi retient votre choix.

### Dossiers

Namplivi range vos fichiers dans le dossier Namplivi de vos documents : les chaînes dans `Documents\Namplivi\Chains`, les modèles dans `Documents\Namplivi\Models`, les réponses impulsionnelles dans `Documents\Namplivi\Impulse responses` et les préréglages de bloc dans `Documents\Namplivi\Presets` ; sur Mac, dans les mêmes dossiers sous `~/Documents/Namplivi`. Les téléchargements de TONE3000 y vont aussi. Pour des fichiers rangés ailleurs, choisissez un autre dossier dans le navigateur qui les charge : il s'y ouvrira la fois suivante. Le sous-menu Fichier, Ouvrir un dossier ouvre, dans l'Explorateur ou le Finder, le dossier Namplivi, puis les dossiers des chaînes, des modèles, des réponses impulsionnelles et des préréglages ; un dossier qui manque est d'abord créé.

### Mises à jour

Au démarrage, Namplivi cherche une version plus récente et vous la propose s'il en trouve une. Aide, Rechercher les mises à jour… fait la même recherche à tout moment. Si vous acceptez, Namplivi télécharge la version, vérifie sa signature, se ferme, l'installe et redémarre.

### Signaler un problème

Signalez un problème dans les [Issues](https://github.com/thyhellcat/namplivi/issues) de Namplivi. Joignez le fichier `namplivi.log` : Aide, Ouvrir le dossier du journal de diagnostic ouvre son dossier, le fichier sélectionné. Avant de reproduire le problème, cochez Aide, Journal détaillé : le fichier en dira davantage.

## Namplivi sur Mac

Namplivi tourne aussi sur macOS 11 ou plus récent, sur un Mac à processeur Apple Silicon. Les Mac à processeur Intel ne sont pas pris en charge. Le son passe par Core Audio, la parole par VoiceOver.

Ailleurs dans ce manuel, les touches sont celles de Windows. Sur Mac, Commande remplace Ctrl et Option remplace Alt ; quand Commande prendrait un raccourci de macOS, Namplivi prend la touche Contrôle. Le chapitre suivant donne les touches du Mac.

### La configuration audio sur Mac

« Réglages… », dans le menu Namplivi, ouvre la configuration audio, comme <!-- settings-chord-mac --> et F4 :

- Périphérique d'entrée : celui par lequel arrive la guitare, par exemple votre interface audio. La liste ne montre que les périphériques qui enregistrent ;
- Niveau d'entrée maximal en dBu, facultatif, comme sous Windows ;
- Périphérique de sortie : celui où va le son. Choisir l'entrée y met le même périphérique quand il joue ; vous pouvez en choisir un autre ensuite ;
- Fréquence en hertz et Période demandée en échantillons, comme sous Windows ;
- Canal d'entrée, parmi les canaux du périphérique d'entrée ;
- Canal de sortie gauche et Canal de sortie droite, parmi les canaux du périphérique de sortie ;
- le bouton « Son test », qui joue un son court à gauche, puis à droite, avec les choix montrés, appliqués ou non ;
- Suréchantillonnage des modèles NAM, comme sous Windows ;
- les boutons « Actualiser les périphériques », « Appliquer » et « Annuler ».

Un périphérique de sortie autre que celui d'entrée ajoute de la latence ; Namplivi garde les deux en phase. Une seule interface pour l'entrée et la sortie donne la latence la plus courte.

La première fois que Namplivi ouvre un périphérique d'entrée, macOS demande l'accès au micro. Acceptez : sans cet accès, le son de la guitare n'arrive pas. Si vous l'avez refusé, le son ne démarre pas : Namplivi dit pourquoi, et « Ouvrir les réglages » ouvre la page de confidentialité de Réglages Système. Autorisez-y Namplivi ; macOS peut alors proposer de quitter Namplivi, ce qui n'est pas nécessaire. Redémarrez ensuite le son.

Si l'entrée est le micro du Mac et la sortie ses propres haut-parleurs, Namplivi demande confirmation avant de démarrer le son, car un larsen fort est probable. Avec un casque sur la prise du Mac, ou une interface audio, il ne demande rien.

### Les touches de fonction

Namplivi se sert des touches de fonction : F1 pour l'aide, F2 pour renommer, F4 pour la configuration audio, F5 pour démarrer le son. Sur la plupart des claviers de Mac, ces touches règlent d'abord la luminosité, le volume ou la lecture. Tenez la touche Fn, ou globe, en pressant F1 pour obtenir F1.

Pour ne plus tenir Fn, ouvrez Réglages Système, Clavier, Raccourcis clavier…, Touches de fonction, et activez « Utiliser les touches F1, F2 etc. comme des touches de fonction standard ». Fn donne alors la luminosité et le volume.

## Les raccourcis sur Mac

Les touches du Mac, menu par menu :

<!-- shortcuts-mac -->

## Les raccourcis

<!-- shortcuts -->
