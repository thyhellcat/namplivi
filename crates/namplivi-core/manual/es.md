# Manual de Namplivi

Namplivi es una pedalera de guitarra para su equipo informático. Conecte su guitarra, elija un amplificador, añada sus efectos y toque. Todo se hace con el teclado y su lector de pantalla.

¿Es la primera vez que lo usa? Comience por [Primeros pasos](#bien-demarrer) y luego lea [Construir su cadena](#construire-votre-chaine). Deje los demás capítulos para cuando los necesite.

¿Tiene un Mac? Lea antes [Usar Namplivi en Mac](#utiliser-namplivi-sur-mac). Las teclas de este manual son las de Windows.

¿Algo no funciona? Vaya a [Resolver un problema](#resoudre-un-probleme).

## Primeros pasos {#bien-demarrer}

### Comprobar su equipo {#verifier-votre-materiel}

En Windows, necesita:

- **Un equipo con Windows 11 de 64 bits.** Su procesador debe admitir las instrucciones AVX2. Es el caso de casi todos los procesadores Intel lanzados desde 2013 y AMD desde 2015, salvo algunos Celeron y Pentium. Windows 10 no se ha probado.
- **Una interfaz de audio.** Es el aparato al que se conecta la guitarra. Use preferentemente su entrada de instrumento.
- **Un controlador ASIO.** Es el programa que comunica la interfaz con el equipo con poco retraso. Por lo general, lo proporciona el fabricante de la interfaz.
- **Un lector de pantalla.**

Si no tiene interfaz de audio, o si la suya no tiene controlador ASIO, puede probar con FlexASIO o ASIO4ALL. Estos dos controladores no se han probado con Namplivi.

Para un Mac, consulte [Comprobar su Mac](#verifier-votre-mac).

### Instalar Namplivi en Windows {#installer-namplivi-sous-windows}

1. Descargue `namplivi_setup.exe` de la [página de versiones de Namplivi](https://github.com/thyhellcat/namplivi/releases/latest).
2. Abra el archivo. Si Windows lo bloquea, elija **Más información** y luego **Ejecutar de todas formas**.
3. Siga los pasos. Puede añadir un acceso directo en el escritorio.

La instalación incluye la aplicación y el [plugin para su programa de música](#utiliser-le-plugin-dans-un-logiciel-de-musique). Si a su equipo le falta un componente de Microsoft, lo descarga.

Para un Mac, consulte [Instalar Namplivi en Mac](#installer-namplivi-sur-mac).

### Tocar su primer sonido {#jouer-votre-premier-son}

1. Antes de nada, recuerde este atajo: **Ctrl+Mayús+Espacio** silencia el sonido al instante si hay un acople o si suena demasiado fuerte.
2. Conecte la guitarra y los auriculares, o los altavoces, a la interfaz de audio. Baje el volumen de los auriculares o altavoces.
3. Abra Namplivi. Se abre la ventana __Configuración de audio__, con los campos ya rellenos.
4. Compruebe __Controlador ASIO__, que es su interfaz, __Canal de entrada__, donde está conectada la guitarra, y __Dispositivo de salida__, por donde sale el sonido.
5. Pulse el botón __Aplicar__. El sonido se inicia.
6. Un mensaje de bienvenida resume los comandos útiles. Pulse __Esc__ para cerrarlo.
7. Toque y suba poco a poco el volumen de sus auriculares o altavoces.

Ya está abierta una cadena de ejemplo, Queen of Clean. Contiene un amplificador de sonido limpio y una reverberación.

**F5** detiene el sonido y lo vuelve a iniciar. En el menú __Audio__, este comando se llama __Iniciar o detener el audio__. Si ha cerrado la configuración de audio sin aplicarla, **F5** la abre de nuevo.

Si no oye nada, consulte [No oye nada](#vous-n-entendez-rien).

### Silenciar el sonido en una emergencia {#couper-le-son-en-urgence}

Un acople, o un amplificador mucho más fuerte que el anterior, puede hacerle mucho daño en los oídos.

Pulse **Ctrl+Mayús+Espacio**: Namplivi silencia el sonido al instante, incluso cuando otra aplicación está en primer plano. Los plugins de Namplivi vinculados a la aplicación también se callan.

Para recuperar el sonido, espere dos segundos y vuelva a pulsar **Ctrl+Mayús+Espacio**. Si lo pulsa varias veces seguidas, el sonido sigue silenciado. **F5** también lo devuelve.

Si cierra Namplivi con el sonido silenciado, seguirá así la próxima vez que lo abra. Namplivi se lo dice.

### Siguientes pasos {#aller-plus-loin}

- [Ajustar el nivel de entrada](#regler-le-niveau-d-entree), para que el amplificador responda bien a su forma de tocar.
- [Cargar un modelo NAM](#charger-un-modele-nam), para cambiar de amplificador.
- [Abrir una cadena](#ouvrir-une-chaine), para escuchar los demás ejemplos.

## Conocer la ventana {#decouvrir-la-fenetre}

Pasará la mayor parte del tiempo en la *cadena*: la lista de sus amplificadores y efectos. El resto de la ventana sirve para ajustarlos.

### Pasar de una zona a otra {#passer-d-une-zone-a-l-autre}

__Tab__ y **Mayús+Tab** pasan de una zona a otra:

- **La cadena.** Sus amplificadores y efectos, en el orden en que los recorre el sonido.
- **Los ajustes.** Los del elemento seleccionado en la cadena. En un bloque, el botón [__Restablecer los ajustes__](#retablir-les-reglages) es el último.
- **El botón Ayuda del teclado.** Abre [la ayuda](#obtenir-de-l-aide).
- **Las pestañas.** La primera, la pestaña local, contiene la cadena que toca en Namplivi. Las demás aparecen cuando usa [el plugin](#utiliser-le-plugin-dans-un-logiciel-de-musique).
- **Los ajustes globales.** Están justo antes de la cadena. Desde la cadena, **Mayús+Tab** lleva a ellos.

Desde la cadena, __Entrar__ lleva a los ajustes del bloque seleccionado. __Esc__ vuelve a la cadena.

### Recorrer los ajustes globales {#parcourir-les-reglages-globaux}

Los ajustes globales se aplican a toda la cadena. En el orden de __Tab__, encontrará:

- __Comprobar el nivel de entrada.__ Dice si su guitarra llega demasiado alta o demasiado baja. Consulte [Ajustar el nivel de entrada](#regler-le-niveau-d-entree).
- __Afinador.__ Abre [el afinador](#vous-accorder).
- __Estado del audio y del modelo.__ Abre [la información sobre el sonido](#lire-l-etat-audio).
- __Medidor numérico NAM.__ Mide [los niveles de un bloque NAM](#mesurer-les-niveaux-d-un-bloc-nam).
- __Modo de entrada.__ Aparece solo en la pestaña de una pista. Consulte [Elegir el modo de entrada](#choisir-le-mode-d-entree).
- __Volumen general.__ Ajusta [el volumen de toda la cadena](#regler-le-volume-general).

### Encontrar un comando {#trouver-une-commande}

- **En la barra de menús.** Pulse __Alt__. Ahí están todos los comandos, salvo los que sirven para desactivar un bloque, cambiar de pestaña, cerrar una pestaña y ajustar el volumen general.
- **En el menú contextual.** En un elemento de la cadena, pulse la tecla **Aplicaciones** o **Mayús+F10**. Encontrará los menús __Bloque__, __Edición__ y __Cadena__.
- **En la paleta de búsqueda.** Escriba una palabra para encontrar un comando sin conocer su menú.

Un comando no disponible no puede actuar en ese lugar. Por lo general, su atajo le dice por qué.

### Buscar con la paleta {#chercher-avec-la-palette}

1. Pulse **Ctrl+Mayús+P**, o elija __Paleta de búsqueda…__ en el menú __Ayuda__.
2. Escriba una o varias palabras. Las mayúsculas y los acentos no cuentan.
3. Pulse __Abajo__ para ir a los resultados.
4. Pulse __Entrar__ para ejecutar el comando, o **F1** para oír lo que hace.

La paleta también encuentra un bloque o un ajuste. Comience por uno de estos caracteres:

- `@` busca un bloque de la cadena y lo selecciona.
- `#` busca un ajuste del bloque seleccionado y le lleva a él.
- `?` muestra la ayuda de un comando sin ejecutarlo.

### Obtener ayuda {#obtenir-de-l-aide}

- **Sobre el elemento en el que está.** Pulse **F1**, el comando __Ayuda del teclado__. En un ajuste, oirá sus límites, su unidad y sus teclas. En un bloque, oirá su tipo y sus atajos.
- **Sobre todos los comandos.** Pulse **F1** dos veces seguidas, rápidamente. Una ventana muestra la misma ayuda y luego la lista de todos los comandos con su atajo. __Esc__ la cierra.
- **En este manual.** Pulse **Ctrl+F1**, el comando __Manual__. Se abre en su navegador.
- **Para repasar lo básico.** Elija __Mensaje de bienvenida__ en el menú __Ayuda__.

**F1** y **Ctrl+F1** funcionan también en la mayoría de los cuadros de diálogo.

### Elegir lo que anuncia Namplivi {#choisir-ce-que-namplivi-annonce}

En el menú __Opciones__, abra __Nivel de anuncios__ y elija un nivel:

- __Mínimo.__ Oye lo esencial: los fallos, los problemas de sonido, el silencio de emergencia y el motivo por el que un comando no actúa. Es el nivel inicial.
- __Normal.__ Oye además lo que sale bien: un modelo cargado, una cadena abierta o guardada, un cambio deshecho, el inicio del sonido.

Namplivi también le avisa cuando el sonido *satura*, es decir, cuando es demasiado fuerte y se deforma en la entrada o en la salida. Para dejar de oír este aviso, desmarque __Anunciar las saturaciones__ en el menú __Opciones__. Para solucionarlo, consulte [Corregir una saturación en la salida](#corriger-une-saturation-en-sortie).

### Releer los anuncios en el Registro {#relire-les-annonces-dans-le-journal}

Si se le ha escapado un anuncio, abra el Registro. Conserva los 500 últimos eventos desde que se abrió Namplivi, incluso los que no se han anunciado.

1. Pulse **Ctrl+J**, o elija __Registro__ en el menú __Ayuda__. Irá al evento más reciente.
2. Recorra la lista con las flechas.
3. Pulse __Entrar__ para leer el texto completo de un evento y para copiarlo.
4. Pulse __Esc__ para volver a donde estaba.

## Construir su cadena {#construire-votre-chaine}

Su sonido se construye como una pedalera. Cada *bloque* es un amplificador o un efecto. La *cadena* es la sucesión de sus bloques. Su guitarra entra en el primero, pasa por cada uno y sale del último.

El orden cambia el sonido. Un delay después de un amplificador saturado repite un sonido saturado. Un delay antes de ese amplificador envía sus ecos a la saturación.

En la cadena, __Arriba__ y __Abajo__ pasan de un bloque a otro. El bloque en el que está es el bloque seleccionado. Los comandos de este capítulo actúan sobre él.

### Elegir un tipo de bloque {#choisir-un-type-de-bloc}

Namplivi ofrece doce tipos de bloques.

Para el sonido del amplificador y el timbre:

- __[NAM](#jouer-un-ampli-avec-un-bloc-nam).__ Reproduce un amplificador o un pedal reales a partir de un archivo.
- __[Convolución](#convolution).__ Añade el sonido de una pantalla o de una sala a partir de un archivo.
- __[Ecualizador](#egaliseur).__ Sube o baja los graves, los medios y los agudos.

Para el nivel y la dinámica:

- __[Boost](#boost).__ Sube el nivel, por ejemplo para empujar un amplificador.
- __[Compresor](#compresseur).__ Acerca las notas fuertes a las débiles y las hace durar más.
- __[Puerta de ruido](#noise-gate).__ Silencia el ruido cuando no toca.

Para el espacio:

- __[Delay](#delay).__ Repite lo que toca, como un eco.
- __[Reverberación](#reverberation).__ Sitúa su guitarra en una habitación o en una sala.
- __[Ensanchador estéreo](#elargisseur-stereo).__ Reparte el sonido entre la izquierda y la derecha.

Para el movimiento y la altura:

- __[Modulación](#modulation).__ Añade un chorus, un flanger, un phaser, un vibrato o un trémolo.
- __[Pitch shifter](#pitch-shifter).__ Transpone el sonido hacia los graves o los agudos.
- __[Armonizador](#harmoniseur).__ Añade una segunda voz en la tonalidad de la canción.

### Añadir un bloque {#ajouter-un-bloc}

1. En la cadena, seleccione el bloque que debe ir antes del nuevo.
2. Pulse **Ctrl+B**, o elija __Añadir un bloque…__ en el menú __Cadena__.
3. En __Tipo__, elija un tipo de bloque.
4. En __Preajuste__, elija un sonido de partida. Deje __Personalizado__ para partir de los ajustes predeterminados.
5. Dé un nombre al bloque o conserve el nombre propuesto.
6. Pulse __Aceptar__.

El nuevo bloque queda seleccionado. Para ponerlo al principio de la cadena, pulse **Alt+Arriba** hasta que sea el primero.

Dos tipos piden un archivo:

- __NAM.__ El explorador de modelos se abre enseguida. Elija en él [un modelo NAM](#charger-un-modele-nam), por ejemplo un amplificador.
- __Convolución.__ También se abre un explorador, para elegir el archivo de la pantalla o de la sala.

Cuando el sonido está en marcha, oye ahí cada archivo en el lugar que tendrá el bloque en la cadena. Pulse __Cargar__: el bloque se añade con su archivo. Toma el nombre del archivo, salvo si usted ha cambiado el nombre propuesto. __Esc__ cierra el explorador sin añadir ningún bloque.

Para volver a usar un bloque que ya ha guardado, consulte [Añadir un bloque desde un preajuste](#ajouter-un-bloc-depuis-un-prereglage).

### Ir a los ajustes de un bloque {#aller-aux-reglages-d-un-bloc}

1. Seleccione el bloque y pulse __Entrar__.
2. Cambie los ajustes. Oye el resultado en cuanto cambia un valor.
3. Pulse __Esc__ para volver al bloque.

Todas las maneras de cambiar un valor están en [Ajustar un bloque](#regler-un-bloc).

### Desactivar un bloque {#desactiver-un-bloc}

Para comparar su sonido con un efecto y sin él, seleccione el bloque y pulse la **barra espaciadora**. Su casilla queda sin marcar y el sonido lo atraviesa sin cambiar. Pulse de nuevo para reactivarlo: ha conservado sus ajustes.

En la paleta y en las tablas de atajos, este comando se llama __Omitir / activar__.

### Mover un bloque {#deplacer-un-bloc}

**Alt+Arriba** coloca el bloque antes del anterior y **Alt+Abajo**, después del siguiente. En el menú __Bloque__, estos comandos se llaman __Subir__ y __Bajar__.

### Cambiar el nombre de un bloque {#renommer-un-bloc}

1. Seleccione el bloque y pulse **F2**, el comando __Cambiar nombre…__.
2. Escriba un nombre de 1 a 120 caracteres y pulse __Aceptar__.

Dos bloques de la cadena no pueden tener el mismo nombre, salvo si están en [vías](#jouer-plusieurs-sons-en-parallele) diferentes. Cuando añade o pega un bloque y su nombre ya está en uso, Namplivi le añade un número.

### Copiar un bloque {#copier-un-bloc}

1. Seleccione el bloque. Pulse **Ctrl+C** para copiarlo o **Ctrl+X** para cortarlo.
2. Seleccione el bloque que debe ir antes.
3. Pulse **Ctrl+V** para pegarlo.

La copia conserva los ajustes y el modelo del bloque. También puede pegarla en otra pestaña.

Pegue el bloque antes de abrir otra cadena: al abrirla, Namplivi olvida lo que ha copiado. Para usar un bloque en otra cadena, [guárdelo como preajuste](#enregistrer-un-bloc-comme-prereglage).

### Eliminar un bloque {#supprimer-un-bloc}

Pulse __Supr__, el comando __Eliminar__. **Ctrl+Z** le devuelve el bloque.

### Deshacer un cambio {#annuler-une-modification}

**Ctrl+Z** deshace y **Ctrl+Y** rehace. Pulse **Ctrl+Z** varias veces para retroceder más.

Puede deshacer tanto los cambios de la cadena como los de los ajustes. Cuando mantiene pulsada una tecla para recorrer valores, todo el movimiento se deshace de una vez. Cada pestaña guarda sus propios pasos.

## Ajustar un bloque {#regler-un-bloc}

Todos los bloques se ajustan de la misma manera. En casi todos los efectos, el primer ajuste es la lista __Preajuste__, con sonidos listos para tocar.

### Cambiar un valor {#changer-une-valeur}

Para un número:

- __Arriba__ y __Abajo__ lo cambian un paso pequeño.
- __Re Pág__ y __Av Pág__ lo cambian un paso grande.
- También puede escribir un valor y luego pulsar __Entrar__ o __Tab__. La unidad es opcional. __Esc__ descarta lo que ha escrito.

Para una lista, pulse __Arriba__ o __Abajo__. **Alt+Abajo** la abre.

Para una casilla, pulse la **barra espaciadora**.

Para conocer los límites de un ajuste, pulse **F1**. Namplivi los dice, junto con los pasos y la unidad.

### Leer las unidades {#lire-les-unites}

- **Decibelios (dB).** Miden un nivel. A 0 dB, nada cambia. Un valor positivo sube el sonido; uno negativo lo baja.
- **Decibelios de escala completa (dBFS).** Miden un nivel respecto al máximo posible, que vale 0. Cuanto más negativo es el valor, más débil es el sonido. Los encontrará en los umbrales del compresor y de la puerta de ruido.
- **Milisegundos (ms).** Miden una duración. 1000 ms son un segundo.
- **Hercios (Hz).** Miden una frecuencia, es decir, la altura de un sonido, de grave a agudo. En una modulación, miden una velocidad: 1 Hz es una ida y vuelta por segundo.
- **Pulsaciones por minuto.** Miden un tempo, en el delay.
- **Tanto por ciento (%).** Mide una parte, como la de un efecto en el sonido.

### Ajustar la cantidad de efecto con Mezcla {#doser-un-effet-avec-melange}

Muchos bloques tienen un ajuste __Mezcla__. Al 0 %, oye solo el sonido original. Al 100 %, oye solo el efecto.

En la mayoría de los bloques, los dos sonidos suenan a pleno nivel al 50 %. Por debajo, baja el efecto. Por encima, baja el sonido original. La [modulación](#modulation) es una excepción: uno baja a medida que el otro sube.

### Entender un ajuste no disponible {#comprendre-un-reglage-grise}

Un ajuste no disponible no sirve en el modo elegido. __Tab__ se lo salta. Su valor se conserva para cuando cambie de modo. Por ejemplo, el tiempo de un delay no está disponible cuando sus ecos siguen el tempo.

### Restablecer los ajustes {#retablir-les-reglages}

Para volver a un ajuste conocido, seleccione el bloque y elija __Restablecer los ajustes__ en el menú __Bloque__. El botón del mismo nombre está justo después del último ajuste del bloque.

El resultado depende de la lista __Preajuste__:

- **La lista está en Personalizado, o el bloque no tiene esa lista.** Los ajustes vuelven a su valor inicial. En un ecualizador, por ejemplo, cada zona vuelve a 0 dB. __Tipo__ también vuelve al suyo: una modulación pasa a ser de nuevo un chorus.
- **La lista está en un preajuste.** El bloque conserva los valores de ese preajuste. Los ajustes que el preajuste no cambia vuelven a su valor inicial.

La lista pasa a __Personalizado__ en cuanto cambia un valor del preajuste. Para recuperar ese preajuste, elíjalo de nuevo en la lista. Para recuperar un preajuste que usted ha guardado, [cárguelo de nuevo](#charger-un-prereglage-dans-un-bloc).

El bloque conserva su nombre, su modelo o su respuesta al impulso, y sigue activado o desactivado. Un bloque NAM que tiene un modelo conserva también su __Modo de salida NAM__. **Ctrl+Z** le devuelve sus ajustes.

En un armonizador, Namplivi puede hacerle antes una pregunta: consulte [Restablecer los ajustes del armonizador](#retablir-les-reglages-de-l-harmoniseur).

### Usar los ajustes compactos {#utiliser-les-reglages-compacts}

Los ajustes compactos sustituyen todos los campos de un bloque por un solo control. Se pasa de un ajuste a otro con las flechas, sin __Tab__.

Para cambiar de presentación, pulse **Ctrl+E**, o marque __Ajustes compactos__ en el menú __Opciones__. Esta opción se aplica a toda la aplicación.

1. Seleccione un bloque y pulse __Tab__ para ir al control.
2. Elija un ajuste con __Izquierda__ y __Derecha__. Los que no sirven en el modo elegido no aparecen.
3. Cambie su valor:
   - __Arriba__ y __Abajo__ lo cambian un paso pequeño. En una lista, cambian la opción. En una casilla, __Arriba__ la marca y __Abajo__ la desmarca.
   - __Re Pág__ y __Av Pág__ lo cambian un paso grande.
   - __Inicio__ y __Fin__ lo llevan a sus límites.
   - Para introducir un número, simplemente empiece a escribirlo, o pulse __Entrar__.
4. Pulse __Esc__ para volver al bloque.

Desde este control, __Tab__ lleva al botón [__Restablecer los ajustes__](#retablir-les-reglages).

## Tocar con un amplificador en un bloque NAM {#jouer-un-ampli-avec-un-bloc-nam}

NAM es la abreviatura de Neural Amp Modeler. Un *modelo NAM* es un archivo `.nam` que reproduce el sonido de un amplificador o de un pedal reales. Alguien grabó el aparato con los mandos en una posición determinada, y el modelo reproduce esa posición.

Algunos modelos contienen solo el amplificador. Otros contienen también su *pantalla*, es decir, la caja con los altavoces. Un amplificador saturado sin pantalla suena duro y zumba: [añádale una pantalla](#ajouter-un-baffle).

### Probar los modelos incluidos {#essayer-les-modeles-fournis}

Namplivi incluye siete modelos:

- Fender Deluxe Reverb
- Marshall JCM800 Clean
- Peavey 5150
- RiffSmith Clean
- RiffSmith Distorted
- RiffSmith Bass Clean
- RiffSmith Bass Distorted

Para pasar de uno a otro, vaya a los ajustes de un bloque que use uno de ellos y cambie __Modelo__. Cada elección carga el modelo enseguida. De la misma manera puede comparar los modelos de cualquier carpeta.

Están en `Documents\Namplivi\Models\examples`. Cada vez que se inicia, Namplivi repone los que haya cambiado o eliminado.

### Cargar un modelo NAM {#charger-un-modele-nam}

Cuando [añade un bloque NAM](#ajouter-un-bloc), el explorador de modelos se abre solo. Para cambiar el modelo de un bloque que ya está en la cadena:

1. Seleccione el bloque NAM.
2. Pulse **Ctrl+M**, o elija __Elegir el modelo NAM del bloque…__ en el menú __Bloque__. El explorador de modelos se abre en la lista.
3. Recorra los modelos con las flechas. Oye cada uno en lugar del modelo del bloque.
4. Pulse __Entrar__, o el botón __Cargar__. __Esc__ cierra sin cambiar nada.

Para encontrar otros modelos, [descárguelos de TONE3000](#telecharger-des-sons-sur-tone3000).

### Encontrar un modelo en sus carpetas {#trouver-un-modele-dans-vos-dossiers}

El explorador muestra los modelos de una carpeta y de sus subcarpetas. Vuelve a abrir la última carpeta usada.

- **Buscar por palabra.** Pulse **Ctrl+F** y escriba palabras del nombre, de la carpeta o de los detalles del modelo. __Abajo__ vuelve a la lista.
- **Cambiar de carpeta.** Pulse **Ctrl+L**, escriba su ruta y pulse __Entrar__. También puede pulsar __Elegir una carpeta…__, o recorrer __Árbol de carpetas__, justo antes de la lista, y pulsar __Entrar__ en la carpeta adecuada. Salir del árbol con __Tab__ hace lo mismo, salvo si se trata de una unidad entera.
- **Volver a leer la carpeta.** Si acaba de añadirle archivos, pulse **Ctrl+R** o el botón __Actualizar__.
- **Abrir un solo archivo.** Pulse __Abrir un archivo…__.

__Detalles del modelo__ muestra lo que ha indicado su autor: el nombre, el tipo de equipo, los niveles. __Desconocido__ significa que el archivo no lo dice.

### Escuchar un modelo antes de cargarlo {#ecouter-un-modele-avant-de-le-charger}

- __Preescucha.__ Hace sonar el modelo seleccionado en cuanto se detiene en él. Está marcada al principio.
- __Escuchar solo.__ Durante la preescucha, hace sonar el bloque sin el resto de la cadena. Oye el amplificador sin sus efectos.

Namplivi recuerda estas dos opciones. Nada cambia en su cadena mientras no cargue el modelo.

### Elegir el tamaño de un modelo {#choisir-la-taille-d-un-modele}

Algunos archivos contienen un modelo en varios tamaños. Entonces aparece la lista __Tamaño del modelo que se va a cargar__. Al principio está elegido el más completo. Un tamaño reducido exige menos cálculo al equipo y suena un poco peor. Úselo si [el sonido crepita](#le-son-craque).

### Cargar un modelo que no indica su frecuencia de muestreo {#charger-un-modele-qui-ne-dit-pas-sa-frequence}

Un modelo está hecho para una frecuencia de muestreo, es decir, un número de medidas del sonido por segundo. Namplivi funciona a 48 000 Hz.

- **El modelo indica otra frecuencia de muestreo.** Namplivi lo rechaza: su timbre no sería el correcto.
- **El modelo no indica nada.** Namplivi le pide permiso y lo recuerda para ese archivo. La mayoría de las veces puede aceptar. Si el sonido le parece demasiado oscuro o demasiado estridente, pruebe otro modelo.

Si estaba añadiendo un bloque NAM, un modelo rechazado no añade ningún bloque.

### Ajustar un bloque NAM {#regler-un-bloc-nam}

- __Ganancia de entrada.__ Ajusta la fuerza con la que su guitarra entra en el amplificador, de -60 a 24 dB. Cuanto más la sube, más satura el amplificador.
- __Volumen de salida.__ Ajusta el nivel del bloque, de -40 a 40 dB, sin cambiar su saturación.
- __Graves__, __Medios__ y __Agudos.__ Cambian el timbre, de 0 a 10. En 5, dejan el sonido tal cual.
- __Modelo.__ Carga otro modelo de la misma carpeta. Este ajuste aparece cuando el bloque tiene un modelo.
- __Modo de salida NAM.__ Consulte [Elegir entre Sin normalizar y Normalizado](#choisir-entre-brut-et-normalise).
- __Mezcla entrada / modelo.__ Añade el sonido que entra en el bloque al del modelo. Al 100 %, el valor inicial, oye solo el modelo. Bájela para conservar una parte del sonido directo, como se hace a menudo con un bajo.

### Elegir entre Sin normalizar y Normalizado {#choisir-entre-brut-et-normalise}

No todos los modelos se han grabado al mismo nivel. __Modo de salida NAM__ le deja elegir:

- __Normalizado.__ Lleva todos los modelos a un volumen parecido. Puede comparar amplificadores sin que el más fuerte parezca el mejor.
- __Sin normalizar.__ Reproduce el modelo al nivel de la grabación.

Cuando carga un modelo, Namplivi elige __Sin normalizar__ para un pedal y __Normalizado__ para lo demás. Si cambia este ajuste, el bloque conserva su elección para los modelos siguientes.

__Normalizado__ no está disponible mientras el bloque no tiene modelo, ni cuando Namplivi no puede medir el volumen del modelo.

### Colocar un pedal antes de un amplificador {#placer-une-pedale-devant-un-ampli}

1. [Añada un bloque](#ajouter-un-bloc) NAM antes del bloque del amplificador. Se abre el explorador de modelos.
2. Cargue un modelo de pedal.
3. Compruebe que __Modo de salida NAM__ está en __Sin normalizar__. No todos los archivos dicen que contienen un pedal.

En __Sin normalizar__, el pedal empuja el amplificador tal como lo ajustó su autor. Para unos niveles aún más fieles, consulte [Indicar el nivel máximo de su interfaz](#indiquer-le-niveau-maximal-de-votre-interface).

### Añadir una pantalla {#ajouter-un-baffle}

Una *respuesta al impulso* es un archivo WAV que contiene la huella sonora de una pantalla, de una sala o de un aparato. A menudo se la llama IR. Un bloque NAM puede reproducir una justo después de su modelo.

1. Seleccione el bloque NAM.
2. Pulse **Ctrl+R**, o elija __Elegir una respuesta al impulso…__ en el menú __Bloque__.
3. Recorra la lista. Esta ventana se usa como [el explorador de modelos](#trouver-un-modele-dans-vos-dossiers). En ella, __Escuchar solo__ hace sonar la respuesta con el modelo del bloque.
4. Pulse __Cargar__.

Si no tiene ninguna pantalla, [descargue una de TONE3000](#telecharger-des-sons-sur-tone3000), con el tipo __Respuestas al impulso__.

Pulse de nuevo **Ctrl+R** para cambiar de pantalla. **Ctrl+Mayús+I**, el comando __Quitar la respuesta al impulso__, vuelve a dejar solo el amplificador.

No añada una pantalla a un modelo que ya contiene una. El tipo de equipo, en los detalles del modelo, suele indicarlo.

Para ajustar la pantalla por separado, o usar una para varios amplificadores, añada mejor un bloque [__Convolución__](#convolution).

### Usar sus propias respuestas al impulso {#utiliser-vos-propres-reponses-impulsionnelles}

Namplivi admite archivos WAV mono o estéreo, de 8 a 192 kHz, de 16, 24 o 32 bits. Un archivo no debe superar los 32 MB ni los 20 segundos, sin contar el silencio del final.

Colóquelos en `Documents\Namplivi\Impulse responses` para encontrarlos fácilmente.

## Añadir efectos {#ajouter-des-effets}

Para cada efecto, parta de un preajuste cercano a su idea y luego retóquelo. La lista __Preajuste__ muestra __Personalizado__ en cuanto cambia un valor del preajuste.

Los efectos van en el orden que usted quiera. Este es un punto de partida habitual:

1. Puerta de ruido, compresor, pitch shifter
2. Boost o pedal
3. Amplificador y pantalla
4. Ecualizador, modulación, delay, reverberación

### Boost {#boost}

El boost sube el nivel, por ejemplo para un solo. Antes de un amplificador, lo hace saturar más. Después, sube sobre todo el volumen.

Para añadir uno, pulse **Ctrl+Mayús+O** o elija __Añadir un boost…__ en el menú __Cadena__.

#### Preajustes del boost {#prereglages-du-boost}

- __Boost limpio.__ Sube todo el sonido 5 dB.
- __Boost de agudos.__ Baja los graves y sube los agudos 9 dB.
- __Boost de medios.__ Sube los medios 7 dB y baja un poco los graves y los agudos.

#### Ajustes del boost {#reglages-du-boost}

- __Tipo.__ Cambia el carácter del boost. __Limpio__ solo sube el nivel. __Agudos__ corta los graves. __Medios__ realza los medios. Estos dos últimos saturan suavemente.
- __Ganancia de entrada.__ Sube o baja el sonido, de -60 a 24 dB. Un boost nuevo empieza en 6 dB.

#### Sustituir un boost por el modelo de un pedal {#remplacer-un-boost-par-le-modele-d-une-pedale}

Para usar un pedal real en lugar del boost, selecciónelo, pulse **Ctrl+M** y cargue un modelo. El boost se convierte en un [bloque NAM](#regler-un-bloc-nam) y conserva su ganancia. **Ctrl+Z** le devuelve el boost.

### Compresor {#compresseur}

El compresor baja las notas fuertes para acercarlas a las débiles. Lo que toca suena más regular y las notas duran más. Suele colocarse al principio de la cadena, antes del amplificador.

Para añadir uno, pulse **Ctrl+Mayús+C** o elija __Añadir un compresor…__ en el menú __Cadena__.

#### Preajustes del compresor {#prereglages-du-compresseur}

Para igualar lo que toca:

- __Suave.__ Suaviza un sonido limpio sin hacerse notar.
- __Rítmica uniforme.__ Iguala un acompañamiento y deja pasar el ataque de la púa.
- __Bajo estable.__ Mantiene una línea de bajo a un nivel constante.

Para transformar lo que toca:

- __Sustain.__ Hace durar las notas.
- __Sustain largo.__ Las hace durar aún más, al estilo de un pedal.
- __Squash.__ Aplasta claramente el ataque, como en el funk o el country.
- __Limitador.__ Retiene solo los picos más fuertes.

Un preajuste elige también el tipo: __Pedal__ para __Rítmica uniforme__ y __Sustain largo__, __Estudio__ para los demás.

#### Elegir el tipo de compresor {#choisir-le-type-de-compresseur}

- __Pedal.__ Cuatro ajustes sencillos. Es el tipo inicial.
- __Estudio.__ Todos los ajustes de un compresor de estudio.

Los ajustes que se muestran cambian con __Tipo__. Cada tipo conserva sus valores cuando pasa al otro.

#### Ajustes del tipo Pedal {#reglages-du-type-pedale}

- __Sustain.__ Ajusta cuánto se comprime el sonido, de 0 a 10. Cuanto más lo sube, más duran las notas.
- __Ataque.__ __Rápido__ retiene el comienzo de las notas. __Lento__ deja pasar el golpe de púa.
- __Mezcla.__ Equilibra el sonido original y el comprimido.
- __Nivel.__ Sube o baja el resultado 24 dB como máximo. Súbalo si el efecto deja la guitarra demasiado discreta.

#### Ajustes del tipo Estudio {#reglages-du-type-studio}

- __Umbral.__ El nivel a partir del cual actúa el compresor, de -60 a 0 dBFS. Cuanto más bajo es, más a menudo actúa el compresor.
- __Ratio.__ La fuerza de la compresión, de 1 a 20. En 4, un sonido que supera el umbral en 4 dB pasa a superarlo solo en 1. En 1, nada cambia.
- __Ataque.__ El tiempo que tarda el compresor en reaccionar, de 0,1 a 100 ms. Un valor más largo deja pasar el golpe de púa.
- __Liberación.__ El tiempo que tarda en dejar de actuar, de 10 a 2000 ms. Con un valor muy corto, puede que oiga subir el volumen entre las notas.
- __Ganancia de salida.__ Sube o baja el resultado 24 dB como máximo, para compensar el nivel perdido.
- __Mezcla.__ Equilibra el sonido original y el comprimido. Los preajustes no la cambian.

### Puerta de ruido {#noise-gate}

La puerta de ruido hace callar el soplido y el zumbido en los silencios, y se abre en cuanto toca. Es mejor colocarla al principio de la cadena: un amplificador saturado aumenta el ruido y hace más difícil separarlo de las notas.

Para añadir una, pulse **Ctrl+Mayús+G** o elija __Añadir una puerta de ruido…__ en el menú __Cadena__.

#### Preajustes de la puerta de ruido {#prereglages-du-noise-gate}

- __Puerta de ruido suave.__ Se cierra despacio y baja el ruido sin eliminarlo. Va bien con un sonido limpio.
- __Puerta de ruido firme.__ Se cierra rápido y corta casi todo, para paradas nítidas con un sonido saturado.

#### Ajustes de la puerta de ruido {#reglages-du-noise-gate}

- __Umbral.__ El nivel a partir del cual pasa el sonido, de -100 a 0 dBFS. Súbalo hasta que desaparezca el ruido. Si se corta el final de las notas, bájelo.
- __Mantenimiento.__ Mantiene la puerta abierta un momento después de la nota, de 0 a 200 ms.
- __Liberación.__ El tiempo que tarda después el sonido en apagarse, de 5 a 500 ms.
- __Rango.__ Cuánto se baja el ruido, de 20 a 80 dB. A 80 dB, queda prácticamente cortado.

### Ecualizador {#egaliseur}

El ecualizador corrige el timbre: quitar un exceso de graves, dar claridad, hacer destacar un solo. Después del amplificador, cambia el sonido final. Antes, cambia la manera en que satura el amplificador.

Para añadir uno, pulse **Ctrl+Mayús+E** o elija __Añadir un ecualizador…__ en el menú __Cadena__.

#### Preajustes del ecualizador {#prereglages-de-l-egaliseur}

- __Más presencia.__ Sube los agudos y baja un poco la parte grave del sonido.
- __Graves más firmes.__ Quita graves y añade algo de medios.
- __Medios para solo.__ Hace destacar la guitarra entre los demás instrumentos.

#### Ajustes del ecualizador {#reglages-de-l-egaliseur}

El ecualizador divide el sonido en seis zonas, de grave a agudo: un shelving de graves, las bandas 2 a 5 y un shelving de agudos. El shelving de graves actúa sobre todo lo que está por debajo de su frecuencia; el de agudos, sobre todo lo que está por encima. Una banda actúa alrededor de su frecuencia.

- **Frecuencia.** Sitúa la zona, de 20 a 20000 Hz. Al principio, las zonas están en 100, 250, 650, 1600, 3500 y 8000 Hz.
- **Ganancia.** Sube o baja la zona 15 dB como máximo. A 0 dB, el valor inicial, no cambia nada.
- __Anchura.__ Solo para las cuatro bandas, de 0,1 a 10. Un valor bajo abarca una zona ancha; uno alto, una zona estrecha.

Cada campo dice su zona. Para la banda 2, encontrará __Frecuencia, banda 2__, __Ganancia, banda 250 Hz__ y __Anchura, banda 250 Hz__. Estos dos últimos nombres siguen la frecuencia que elija.

#### Encontrar una frecuencia molesta {#trouver-une-frequence-genante}

1. Baje primero el volumen de sus auriculares o altavoces.
2. Suba claramente la ganancia de una banda.
3. Toque mientras mueve su frecuencia, hasta que el defecto destaque.
4. Baje la ganancia de esa banda por debajo de 0 dB.

### Modulación {#modulation}

La modulación pone el sonido en movimiento. Un solo bloque reúne ocho efectos: dos chorus, un flanger, un phaser, un vibrato y tres trémolos.

Para añadir una, pulse **Ctrl+Mayús+M** o elija __Añadir una modulación…__ en el menú __Cadena__.

#### Preajustes de la modulación {#prereglages-de-la-modulation}

- __Chorus lento.__ Da un poco de cuerpo a un sonido limpio.
- __Phaser lento.__ Hace girar el timbre poco a poco.
- __Trémolo de amplificador.__ Hace latir el volumen, como en algunos amplificadores antiguos.

#### Elegir el efecto de modulación {#choisir-l-effet-de-modulation}

En __Tipo__, elija un efecto:

- __Chorus.__ Añade una copia del sonido algo desafinada, como si dos guitarras tocaran juntas.
- __Chorus de tres voces.__ La misma idea, con un sonido más amplio y más denso.
- __Flanger.__ Barre el sonido con un efecto de soplido metálico.
- __Phaser.__ Barre el sonido con un efecto más suave y giratorio.
- __Vibrato.__ Hace ondular la altura de las notas.
- __Trémolo óptico.__ Hace variar el volumen.
- __Trémolo de polarización.__ También hace variar el volumen, a la manera de un amplificador de válvulas que satura ligeramente.
- __Trémolo armónico.__ Hace variar los graves y los agudos en sentido contrario.

Los dos chorus son siempre estéreo.

#### Ajustes comunes a todas las modulaciones {#reglages-communs-a-toutes-les-modulations}

- __Velocidad.__ El ritmo del movimiento, de 0,05 a 10 Hz.
- __Profundidad.__ La amplitud del movimiento, de 0 a 100 %.
- __Edad.__ Imita el desgaste de un aparato viejo, de 0 a 100 %. Cuanto más la sube, más irregular se vuelve el movimiento. Los chorus, el flanger y el vibrato se vuelven además más oscuros y ruidosos. Al 0 %, el efecto es limpio.

#### Ajustes propios de algunas modulaciones {#reglages-propres-a-certaines-modulations}

Un ajuste que no sirve para el efecto elegido no está disponible.

- __Mezcla.__ Equilibra el sonido original y el efecto, para los chorus, el flanger y el phaser. Al 50 %, el movimiento del flanger y del phaser es el más marcado.
- __Realimentación.__ Devuelve el sonido al efecto, de -95 a 95 %, para el flanger y el phaser. Cuanto más se aleja de 0, más resuena el efecto. Un valor negativo da otro color.
- __Manual.__ La zona que barre el flanger, de 0,2 a 10 ms. Un valor corto suena agudo y metálico; uno largo, más grave y hueco.
- __Etapas.__ La densidad del phaser: __4 etapas__, __6 etapas__, __8 etapas__ o __12 etapas__.
- __Anchura.__ Separa las voces de los chorus entre la izquierda y la derecha. Al 0 %, se quedan en el centro. Los preajustes no la cambian.
- __Drive.__ Hace que el sonido entre con más fuerza en el efecto y lo sature, casi sin cambiar el volumen. Actúa en todos los tipos, salvo __Trémolo óptico__ y __Trémolo armónico__.
- __Compansor.__ Hace respirar el efecto con lo que toca, para los chorus, el flanger y el vibrato. Cuanto más lo sube, más sube y baja el ruido de fondo del efecto con sus notas.

### Delay {#delay}

El delay repite lo que toca: un solo eco corto para dar cuerpo al sonido, un ritmo que sigue la canción o largos mantos de sonido detrás de un solo. Es mejor colocarlo después del amplificador, para que los ecos se mantengan nítidos.

Para añadir uno, pulse **Ctrl+Mayús+D** o elija __Añadir un delay…__ en el menú __Cadena__.

#### Preajustes del delay {#prereglages-du-delay}

Ecos libres:

- __Slapback.__ Un eco corto y casi único, justo después de la nota. Da cuerpo al sonido, como es habitual en el rockabilly y el country.
- __Eco de cinta.__ Repeticiones oscurecidas, con los medios en primer plano.
- __Eco de cinta antiguo.__ La misma idea, más oscura y más espaciada.
- __Analógico.__ Las repeticiones más oscuras de la lista. Se funden detrás de la guitarra.
- __Ambiental.__ Muchos ecos largos, repartidos en estéreo, para crear mantos.
- __Delay discreto para solo.__ Unos pocos ecos en segundo plano, para dar amplitud a un solo sin recargarlo.

Ecos que siguen el tempo. Indique después [el tempo de su canción](#caler-les-echos-sur-le-tempo):

- __Negras.__ Un eco en cada tiempo.
- __Corcheas con puntillo.__ Un eco cada tres semicorcheas. Toque corcheas regulares: los ecos caen entre sus notas.
- __Corcheas con puntillo amplias.__ El mismo ritmo, de un lado a otro.
- __Corcheas en ping-pong.__ Un eco en cada corchea, de un lado a otro.

Un preajuste no cambia el tempo, ni los ajustes finos del estéreo, ni los del modelo NAM de los ecos.

#### Ajustar el tiempo y el número de los ecos {#regler-la-duree-et-le-nombre-des-echos}

- __Tiempo.__ El tiempo entre una nota y su eco, de 1 a 2000 ms. Hacia 100 ms, el eco sigue la nota muy de cerca. A partir de 300 ms, se oye bien separado. Un delay nuevo empieza en 400 ms.
- __Realimentación.__ La parte de cada eco que vuelve a entrar para crear otro, de 0 a 95 %. Al 0 %, oye un solo eco. Cuanto más la sube, más duran las repeticiones. El valor inicial es 25 %.
- __Mezcla.__ Equilibra la guitarra y los ecos. El valor inicial, 25 %, deja la guitarra delante.

#### Hacer que los ecos sigan el tempo {#caler-les-echos-sur-le-tempo}

1. Marque __Sincronizar al tempo__. __Tiempo__ deja de estar disponible.
2. En __Valor de nota__, elija un ritmo, de la redonda a la fusa. Los valores con puntillo y los tresillos también están en la lista.
3. En __Tempo__, escriba el tempo de la canción, de 20 a 300 pulsaciones por minuto.

En un programa de música, el delay sigue el tempo del programa. El ajuste __Tempo__ sirve solo cuando el programa no da ninguno.

El tiempo de un eco nunca supera los 2 segundos. A un tempo de 60, una redonda duraría 4 segundos: por eso se acorta.

#### Colocar los ecos en estéreo {#placer-les-echos-en-stereo}

__Modo__ dice cómo ocupan los ecos la izquierda y la derecha:

- __Normal.__ Los ecos se quedan en el lugar del sonido original.
- __Ping-pong.__ Los ecos pasan de un lado a otro, empezando por la izquierda.
- __Desfase.__ Cada eco llega a un lado un poco antes que al otro. La izquierda va adelantada.

Otros ajustes precisan el modo elegido:

- __Anchura.__ Separa los ecos hacia los dos lados, en __Ping-pong__ y en __Desfase__. Al 100 %, llegan hasta el extremo. Al 0 %, se juntan en el centro.
- __Primer eco a la derecha.__ Hace que los ecos salgan de la derecha, en __Ping-pong__.
- __Separación.__ El retraso de un lado respecto al otro en el primer eco, de 0 a 1000 ms, en __Desfase__. Aumenta en cada repetición. Un valor pequeño, como los 20 ms iniciales, ensancha el eco. Un valor grande lo desdobla.
- __Derecha adelantada.__ Hace que llegue primero el eco de la derecha, en __Desfase__.

#### Cambiar el timbre de los ecos {#changer-le-timbre-des-echos}

Estos ajustes actúan solo sobre los ecos. Su efecto se acentúa en cada repetición: el tercer eco está más transformado que el primero.

Comience por estos dos. Suelen bastar para que los ecos se fundan detrás de la guitarra:

- __Corte de agudos de las repeticiones.__ Quita los agudos por encima de la frecuencia elegida, de 1000 a 20000 Hz. Pruebe 4000 Hz para unos ecos oscuros. A 20000 Hz, está desactivado.
- __Corte de graves de las repeticiones.__ Quita los graves por debajo de la frecuencia elegida, de 20 a 1000 Hz. Pruebe 150 Hz si los ecos enturbian el sonido. A 20 Hz, está desactivado.

Para ir más allá, puede subir o bajar tres zonas, 12 dB como máximo. A 0 dB, una zona no cambia nada.

- **Los graves.** __Ganancia del shelving de graves__ actúa por debajo de __Frecuencia del shelving de graves__, de 50 a 500 Hz.
- **Los medios.** __Ganancia de la banda media__ actúa alrededor de __Frecuencia de la banda media__, de 200 a 5000 Hz. __Anchura de la banda media (Q)__ va de 0,3 a 4: un valor bajo abarca una zona ancha; uno alto, una zona estrecha.
- **Los agudos.** __Ganancia del shelving de agudos__ actúa por encima de __Frecuencia del shelving de agudos__, de 1000 a 10000 Hz.

Tenga cuidado si __Realimentación__ ya está alta: si sube una zona, esta gana nivel en cada repetición, y puede que los ecos no se apaguen nunca. En ese caso, baje __Realimentación__ o la ganancia de esa zona.

#### Hacer pasar los ecos por un modelo NAM {#faire-passer-les-echos-dans-un-modele-nam}

Los ecos pueden pasar por un modelo de amplificador o de pedal. Se deforman un poco más en cada repetición. Su guitarra no pasa por él.

1. Seleccione el delay y pulse **Ctrl+M**.
2. Seleccione un modelo y pulse __Cargar__.

Entonces quedan disponibles dos ajustes, de -24 a 24 dB. El «modelo de bucle» es el que acaba de cargar en el delay.

- __Drive del modelo de bucle.__ Ajusta la fuerza con la que los ecos entran en el modelo. Cuanto más lo sube, más saturan.
- __Nivel del modelo de bucle.__ Sube o baja los ecos a la salida del modelo.

Para volver a unos ecos sin modelo, elija __Quitar el modelo de bucle del delay__ en el menú __Bloque__.

### Reverberación {#reverberation}

La reverberación da espacio a su guitarra, desde una habitación pequeña hasta un manto inmenso. Suele colocarse al final.

Para añadir una, pulse **Ctrl+Mayús+R** o elija __Añadir una reverberación…__ en el menú __Cadena__.

#### Preajustes de la reverberación {#prereglages-de-la-reverberation}

Para acompañar con discreción:

- __Sala pequeña.__ Una sala corta y natural.
- __Muelle de amplificador.__ Un muelle breve, como el de muchos amplificadores.
- __Placa corta.__ Una reverberación breve, para una guitarra rítmica.

Para un espacio más presente:

- __Muelle surf.__ Un muelle muy marcado, como en la música surf.
- __Placa grande.__ Una reverberación larga y densa.
- __Sala de conciertos.__ El espacio de un auditorio.
- __Manto ambiental.__ Una reverberación muy larga, tan fuerte como la guitarra.

#### Ajustes de la reverberación {#reglages-de-la-reverberation}

- __Tipo.__ El espacio o el aparato que imita: __Digital__, __Sala__, __Placa__, __Muelle__ o __Sala de conciertos__.
- __Decaimiento.__ La duración, de 0 a 100 %. Para una duración muy larga, use el tipo __Digital__ o __Placa__.
- __Amortiguación de agudos.__ La rapidez con la que se apagan los agudos, de 0 a 100 %. Cuanto más la sube, más oscura se vuelve la reverberación.
- __Mezcla.__ Equilibra la guitarra y la reverberación. El valor inicial es 25 %.
- __Anchura.__ Reparte la reverberación entre la izquierda y la derecha. Al 0 %, se queda en el centro. Su guitarra no se mueve.

### Convolución {#convolution}

Un bloque Convolución reproduce una [respuesta al impulso](#ajouter-un-baffle), la huella sonora de una pantalla, de una sala o de un aparato. Sirve para colocar y ajustar una pantalla por separado, o para recuperar la acústica de un lugar real. Es el único efecto sin preajustes.

#### Añadir una convolución {#ajouter-une-convolution}

1. Seleccione el bloque que debe ir antes. Para una pantalla, es el amplificador.
2. Elija __Añadir una convolución…__ en el menú __Cadena__.
3. Seleccione un archivo y pulse __Cargar__. El bloque toma el nombre del archivo.

En esta ventana, __Escuchar solo__ hace sonar la respuesta detrás del amplificador que la precede, sin el resto de la cadena. Si no hay ningún amplificador antes, esta casilla no está disponible y oye la cadena entera.

Para cambiar de archivo, seleccione el bloque y pulse **Ctrl+R**.

#### Ajustes de la convolución {#reglages-de-la-convolution}

- __Nivel.__ Sube o baja la respuesta al impulso 24 dB como máximo. El sonido original no cambia.
- __Mezcla.__ Equilibra el sonido original y la respuesta. Para una pantalla, Namplivi empieza en 100 %: conserve ese valor; si no, oirá también el amplificador sin pantalla. Para una sala, empieza en 25 %.

### Ensanchador estéreo {#elargisseur-stereo}

El ensanchador reparte un sonido mono entre la izquierda y la derecha, y mantiene los graves en el centro. Por lo general, colóquelo al final de la cadena. Un sonido que ya es estéreo conserva sus dos lados.

Para añadir uno, elija __Añadir un ensanchador estéreo…__ en el menú __Cadena__.

#### Preajustes del ensanchador {#prereglages-de-l-elargisseur}

- __Ensanche ligero.__ Abre un poco el sonido.
- __Ensanche para auriculares.__ Lo abre claramente, para tocar con auriculares.

#### Ajustes del ensanchador {#reglages-de-l-elargisseur}

- __Anchura.__ La amplitud del sonido, de 0 a 100 %. Al 0 %, no cambia.
- __Frecuencia de separación.__ El límite entre los graves, que se quedan en el centro, y el resto, que se reparte. Va de 32,5 a 520 Hz.

### Pitch shifter {#pitch-shifter}

El pitch shifter cambia la altura de todo lo que toca, incluidos los acordes. Permite tocar un semitono más bajo sin cambiar la afinación, o doblar su guitarra a la octava. Por lo general, colóquelo al principio de la cadena.

Para añadir uno, elija __Añadir un pitch shifter…__ en el menú __Cadena__. Sin preajuste, no transpone nada mientras no cambie __Transposición__.

#### Preajustes del pitch shifter {#prereglages-du-pitch-shifter}

Estos preajustes transponen la guitarra. Deja de oír el sonido original:

- __Un semitono más bajo__
- __Un tono más bajo__
- __Octava abajo__
- __Octava arriba__

Estos preajustes conservan su guitarra y añaden un segundo sonido, más discreto:

- __Duplicación a la octava__
- __Duplicación a la octava grave__, como un pedal de octava
- __Duplicación a la quinta__
- __Duplicación a la cuarta__
- __Duplicación a la tercera mayor__
- __Duplicación a la tercera menor__

Una duplicación mantiene siempre la misma distancia. Por eso, una tercera solo es correcta en algunas notas de la escala. Para una voz que siga la tonalidad, use el [armonizador](#harmoniseur).

#### Ajustes del pitch shifter {#reglages-du-pitch-shifter}

- __Transposición.__ El cambio de altura, de -24 a 24 semitonos. Doce semitonos son una octava. __Re Pág__ y __Av Pág__ cambian una octava. Puede escribir una fracción de semitono, como 0,1.
- __Ventana de análisis.__ La duración del sonido que examina el bloque: 20, 30, 40 o 60 ms. Un valor largo sigue mejor las notas graves, pero retrasa más el sonido.
- __Mezcla.__ Equilibra la guitarra y el sonido transpuesto.
- __Alinear el ataque para la reproducción.__ Para tocar en directo, deje esta casilla sin marcar: el retraso es menor. Para grabar en un programa de música, márquela: al escuchar la grabación, la nota cae en su sitio. Al principio está sin marcar en Namplivi, y marcada en un programa de música.

### Armonizador {#harmoniseur}

El armonizador añade una segunda voz a sus solos, como dos guitarras que tocan a la tercera. Usted le indica la escala de la canción, y él elige la armonía correcta para cada nota.

Para añadir uno, elija __Añadir un armonizador…__ en el menú __Cadena__.

#### Indicar la tonalidad al armonizador {#indiquer-la-tonalite-a-l-harmoniseur}

1. En __Tónica__, elija la nota que da nombre a la tonalidad: __Mi__ para una canción en mi menor. La lista contiene solo sostenidos: para si bemol, elija __La sostenido__. También puede [tocar esa nota](#regler-la-tonique-en-jouant-une-note).
2. En __Escala__, elija la escala de la canción:
   - __Mayor.__ Para una canción en tono mayor.
   - __Menor natural.__ Para la mayoría de las canciones en tono menor. Es la escala inicial.
   - __Dórica.__ Una escala menor cuya sexta nota es un semitono más alta. En mi, el do pasa a ser do sostenido.
   - __Menor armónica.__ Una escala menor cuya séptima nota es un semitono más alta. En mi, el re pasa a ser re sostenido.

En mi menor natural, con una tercera por encima, a un mi lo acompaña un sol, y a un sol lo acompaña un si.

#### Ajustar la tónica tocando una nota {#regler-la-tonique-en-jouant-une-note}

1. Seleccione el armonizador. Inicie el sonido con **F5** si está detenido.
2. Elija __Ajustar la tónica tocando una nota__ en el menú __Bloque__.
3. Cuando oiga «Toque una nota», toque una sola nota y déjela sonar.

Namplivi dice la tónica elegida, por ejemplo «Tónica: La». La escala no cambia: elíjala en la lista. **Ctrl+Z** le devuelve la tónica anterior.

__Esc__ detiene la escucha sin cambiar nada. Si Namplivi no reconoce ninguna nota en diez segundos, lo dice y la tónica sigue siendo la misma.

En [la pestaña de una pista](#utiliser-le-plugin-dans-un-logiciel-de-musique), inicie la reproducción o la escucha de la pista en lugar de pulsar **F5**.

El comando no está disponible cuando el sonido está detenido ni durante un [silencio de emergencia](#couper-le-son-en-urgence). Tampoco lo está cuando el armonizador está desactivado, o cuando lo está la vía o la sección que lo contiene.

#### Preajustes del armonizador {#prereglages-de-l-harmoniseur}

- __Tercera por encima__ y __Tercera por debajo.__ La armonía clásica a dos guitarras.
- __Tercera discreta por encima.__ La misma, en segundo plano detrás de la guitarra.
- __Sexta por encima__ y __Sexta por debajo.__ Una armonía más abierta.
- __Quinta por encima.__ El intervalo de un power chord.
- __Cuarta por debajo.__ La misma nota que la quinta, una octava más abajo.

Un preajuste cambia solo el intervalo, la dirección y la mezcla. No toca los demás ajustes.

#### Ajustes del armonizador {#reglages-de-l-harmoniseur}

Para elegir la voz:

- __Intervalo.__ La distancia entre su nota y la voz: __Tercera__, __Cuarta__, __Quinta__ o __Sexta__.
- __Dirección.__ Coloca la voz __Por encima__ o __Por debajo__.
- __Mezcla.__ Equilibra la guitarra y la voz. Al 100 %, oye solo la voz.
- __Nota más grave.__ Las notas más graves que esta no reciben voz. Así puede tocar un riff sin armonía en las cuerdas graves y luego un solo armonizado. La lista va de **Sol sostenido 1** a **Mi 6**. El mi grave de una guitarra es **Mi 2**. Al principio está en **Sol sostenido 1**: cada nota reconocida recibe una voz. Si __Mezcla__ está al 100 %, no oye nada por debajo de la nota elegida.

Para afinarla con su guitarra:

- __Intervalos puros.__ Ajusta con mucha precisión la distancia entre la voz y su nota, para que las dos se fundan. Sin esto, pueden ondular ligeramente cuando mantiene la nota, como dos cuerdas casi afinadas. Esta casilla está sin marcar al principio: la voz usa entonces los mismos intervalos que una guitarra afinada.
- __Diapasón del La 4.__ La altura del la con el que está afinada su guitarra, de 392 a 494 Hz. Conserve 440 Hz, salvo si su la está en otra frecuencia, como 432 Hz. De lo contrario, el armonizador puede equivocarse de nota. Este ajuste es independiente del que tiene el [afinador](#personnaliser-l-accordeur).

Para cambiar el movimiento y el timbre de la voz:

- __Deslizamiento.__ El tiempo que tarda la voz en deslizarse de una nota a la siguiente, de 0 a 1000 ms. En 0, el valor inicial, cambia de golpe. Después de un silencio, empieza directamente en su nota.
- __Agudos de la voz.__ Los baja o los sube, de -12 a 12 dB. Un valor negativo hace la voz más oscura; uno positivo, más clara. A 0 dB, el valor inicial, no cambia. Este ajuste no afecta a su guitarra.
- __Corregir los formantes.__ Los *formantes* son las zonas de frecuencias que un instrumento refuerza, sea cual sea la nota. Le dan su timbre. Una voz transpuesta se vuelve más fina hacia los agudos y más apagada hacia los graves. Marque esta casilla para que conserve el timbre de su guitarra. Está sin marcar al principio.

Para colocar el armonizador después de una distorsión:

- __Detectar en el sonido limpio.__ El armonizador reconoce entonces sus notas en la guitarra tal como entra en la cadena, antes de todos los bloques. La voz, en cambio, se crea siempre con el sonido que llega al armonizador. Esta casilla está sin marcar al principio.

#### Restablecer los ajustes del armonizador {#retablir-les-reglages-de-l-harmoniseur}

La tónica, la escala, el diapasón y la nota más grave dependen de la canción. Si ha cambiado alguno de ellos, [__Restablecer los ajustes__](#retablir-les-reglages) le pregunta si también hay que restablecerlos:

- __No.__ Los conserva y restablece los demás ajustes. Es la opción predeterminada.
- __Sí.__ Los restablece junto con los demás: mi, menor natural, 440 Hz y sol sostenido 1.
- __Cancelar.__ No cambia nada. __Esc__ hace lo mismo.

#### Obtener una voz afinada {#obtenir-une-voix-juste}

- Toque una sola nota a la vez. Un acorde da una voz equivocada, o ninguna.
- Coloque el armonizador antes de la saturación, con un sonido nítido. Si está después, marque __Detectar en el sonido limpio__.
- Cuente con un retraso muy ligero en todo el sonido, incluida la guitarra. La voz entra cuando el bloque ha reconocido la nota, un poco más tarde en los graves.
- Una nota ajena a la escala toma la misma distancia que la nota de la escala que está justo por debajo.

En un bajo afinado a 440 Hz, no se reconocen las notas más graves que el cuarto traste de la cuerda de mi.

## Tocar varios sonidos en paralelo {#jouer-plusieurs-sons-en-parallele}

Puede mezclar dos amplificadores, o conservar su guitarra intacta junto a un efecto. Una *sección paralela* reparte el sonido entre varias *vías* que suenan al mismo tiempo y luego las reúne.

En la cadena, una sección contiene sus vías, y cada vía contiene sus bloques. __Derecha__ abre una sección o una vía; __Izquierda__ la cierra.

### Añadir un bloque en paralelo {#ajouter-un-bloc-en-parallele}

1. Seleccione un bloque de la cadena, por ejemplo su amplificador.
2. Pulse **Ctrl+Mayús+B**, o elija __Añadir en paralelo…__ en el menú __Cadena__.
3. Elija el tipo, el preajuste y el nombre del nuevo bloque y pulse __Aceptar__. Para un bloque NAM o una convolución, elija después el archivo.

El bloque original está ahora en una vía y el nuevo en otra.

Para añadir otra vía, seleccione una vía, uno de sus bloques o la sección, y pulse de nuevo **Ctrl+Mayús+B**. Una sección contiene ocho vías como máximo. Una vía no puede contener una sección.

### Duplicar un bloque en paralelo {#dupliquer-un-bloc-en-parallele}

Para tocar con dos versiones del mismo amplificador, una a la izquierda y otra a la derecha, seleccione el bloque y pulse **Ctrl+D**, el comando __Duplicar en paralelo__ del menú __Edición__. La copia llega a una vía nueva y queda seleccionada. Ajuste después el [panorama de cada vía](#regler-une-voie).

En una vía, **Ctrl+D** copia la vía entera, con sus bloques y sus ajustes. Para duplicar una sección, pulse **Ctrl+C** y luego **Ctrl+V**.

### Mover un bloque de una vía a otra {#deplacer-un-bloc-d-une-voie-a-l-autre}

- **Alt+Izquierda** es el comando __Mover a la vía anterior__.
- **Alt+Derecha** es el comando __Mover a la vía siguiente__.

El bloque llega al final de la otra vía. Una vía que se queda sin bloques desaparece. Cuando solo queda una vía y usted no ha cambiado sus ajustes, sus bloques vuelven a su lugar en la cadena.

### Mover, copiar y desactivar una vía {#deplacer-copier-et-desactiver-une-voie}

Los comandos de los bloques también funcionan con una vía y con una sección: [mover](#deplacer-un-bloc), [cambiar el nombre](#renommer-un-bloc), [copiar](#copier-un-bloc), [eliminar](#supprimer-un-bloc) y [desactivar](#desactiver-un-bloc).

Para pegar una vía copiada, seleccione primero una vía: la copia llega después de ella. Así puede poner una vía en otra sección. Una sección solo se pega en la cadena principal, fuera de cualquier vía.

Una vía desactivada no se calla: el sonido la atraviesa sin pasar por sus bloques. Para que no suene, marque __Silenciar esta vía__. Una sección desactivada también deja pasar el sonido, sin usar sus vías.

### Ajustar una vía {#regler-une-voie}

Seleccione la vía y pulse __Entrar__ para ir a sus ajustes:

- __Volumen de la vía.__ Su nivel en la mezcla, de -60 a 24 dB.
- __Panorama.__ Coloca la vía entre la izquierda y la derecha. En el centro, los dos lados suenan a pleno volumen. Cuando va hacia un lado, el otro baja hasta el silencio.
- __Silenciar esta vía.__ La silencia sin quitarla.
- __Escuchar solo esta vía.__ Silencia las demás vías de la sección. Marque esta casilla en varias vías para escucharlas juntas.
- __Invertir la polaridad.__ Invierte la señal de la vía. Pruebe esta casilla si dos vías juntas suenan huecas o más débiles que una sola.
- __Retardo de la vía.__ Retrasa la vía, de 0 a 250 ms. Unos milisegundos entre una vía a la izquierda y otra a la derecha ensanchan el sonido.

### Mover el panorama desde la cadena {#deplacer-le-panoramique-depuis-la-chaine}

En una vía o en uno de sus bloques, sin abrir los ajustes:

- **Ctrl+Mayús+Izquierda**, el comando __Panorama a la izquierda__, mueve la vía un 10 %.
- **Ctrl+Mayús+Derecha**, el comando __Panorama a la derecha__, la mueve un 10 % hacia el otro lado.
- **Ctrl+Mayús+Inicio**, el comando __Centrar el panorama__, la devuelve al centro.

### Dar el mismo nivel a las vías {#donner-le-meme-niveau-aux-voies}

Un sonido más fuerte suele parecer mejor. Para comparar bien dos vías, póngalas al mismo nivel.

1. Inicie el sonido con **F5** si está detenido.
2. Seleccione una vía de la sección.
3. Pulse **Ctrl+Mayús+L**, el comando __Igualar los niveles de las vías__ del menú __Bloque__. En una vía, __Tab__ también lleva al botón del mismo nombre.
4. Cuando oiga «Toque», toque con normalidad durante unos segundos. Los silencios no cuentan.

Namplivi ajusta __Volumen de la vía__ en cada una y le dice los valores. Deja de lado las vías silenciadas o desactivadas. __Esc__ detiene la escucha, y **Ctrl+Z** deshace el resultado.

### Corregir dos vías que suenan huecas juntas {#corriger-deux-voies-qui-sonnent-creux-ensemble}

Dos modelos pueden responder con un ligero desfase, o en sentido contrario. Al mezclarlos, pierden cuerpo.

El ajuste __Compensar las diferencias de retardo y de polaridad__ de la sección lo corrige, y está marcado al principio. Namplivi mide los modelos, retrasa las vías más rápidas y endereza las que están invertidas. También compensa el retraso de un pitch shifter o de un armonizador situado en una vía. Cuando la medida de un modelo no es clara, no lo toca: pruebe entonces __Invertir la polaridad__ en una de las vías.

## Guardar y recuperar sus sonidos {#garder-et-retrouver-vos-sons}

Una cadena guardada conserva todo su sonido. Un preajuste conserva un solo bloque, para usarlo en otras cadenas.

### Guardar y compartir una cadena {#enregistrer-et-partager-une-chaine}

1. Pulse **Ctrl+S**, o elija __Guardar la cadena__ en el menú __Archivo__.
2. La primera vez, dé un nombre al archivo.

Para conservar otra versión, pulse **Ctrl+Mayús+S**, el comando __Guardar como…__.

El archivo lleva la extensión `.namplivi`. Contiene los bloques, sus ajustes, sus modelos y sus respuestas al impulso. Para compartir su sonido, envíe solo ese archivo: se abre en cualquier equipo que tenga Namplivi. Compruebe antes que la licencia de los modelos lo permite.

La configuración de audio no está incluida, porque depende de sus aparatos.

Cuando vuelve a guardar una cadena, la versión anterior queda en la misma carpeta, con `.bak` al final de su nombre. Para abrirla, copie ese archivo en otro lugar y quite `.bak` de su nombre.

### Abrir una cadena {#ouvrir-une-chaine}

1. Pulse **Ctrl+O**, o elija __Abrir una cadena…__ en el menú __Archivo__.
2. Recorra la lista. __Detalles de la cadena__ indica sus bloques, sus modelos y su fecha.
3. Pulse __Abrir__.

Esta ventana se usa como [el explorador de modelos](#trouver-un-modele-dans-vos-dossiers). La búsqueda también mira en los detalles: escriba el nombre de un amplificador para encontrar las cadenas que lo usan.

Marque __Preescucha__ para oír una cadena en cuanto se detenga en ella. Esta casilla está sin marcar al principio. __Esc__ le devuelve la cadena abierta, tal como estaba.

### Pasar de una cadena a otra {#passer-d-une-chaine-a-l-autre}

- **Volver a abrir una cadena reciente.** En el menú __Archivo__, abra __Cadenas recientes__. Ahí están las nueve últimas.
- **Recorrer una carpeta.** En el menú __Archivo__, elija __Cadena siguiente__ o __Cadena anterior__. Namplivi sigue el orden alfabético de la carpeta de la cadena abierta.

El sonido continúa mientras cambia de cadena. Para un concierto, ponga sus cadenas en una misma carpeta y empiece sus nombres por 01, 02, 03: así se suceden en el orden de las canciones.

Namplivi no recibe MIDI: no puede cambiar de sonido con una pedalera MIDI.

### Empezar una cadena nueva {#commencer-une-nouvelle-chaine}

Pulse **Ctrl+N**, o elija __Nueva cadena__ en el menú __Archivo__. La cadena está vacía y el sonido atraviesa Namplivi sin cambios.

Si la cadena anterior tiene cambios sin guardar, Namplivi le propone guardarlos. También lo propone cuando abre otra cadena o cuando sale de Namplivi.

### Partir de las cadenas de ejemplo {#partir-des-chaines-d-exemple}

Namplivi incluye seis cadenas de ejemplo, en la carpeta `Documents\Namplivi\Chains\examples`:

- Classic Riffs In Stereo
- Contemplative 5150 lead
- Hold down the bass end
- Queen of Clean
- The 80s called
- Vintage Nashville Broadway

Cámbielas con toda libertad. Al guardar, Namplivi le pide otra carpeta y el ejemplo queda intacto.

### Recuperar un archivo que falta {#retrouver-un-fichier-manquant}

Si un modelo o una respuesta al impulso ya no está en su lugar, Namplivi usa la copia que contiene la cadena. Si no la hay, busca el archivo junto a la cadena y después en sus carpetas, incluso con otro nombre.

Si no encuentra nada, la cadena se abre de todos modos y Namplivi nombra lo que falta. Vuelva a poner el modelo en su carpeta de modelos, o la respuesta al impulso en la suya, y abra de nuevo la cadena. También puede [cargar otro modelo](#charger-un-modele-nam) en el bloque.

### Continuar donde lo dejó {#reprendre-la-ou-vous-en-etiez}

Namplivi abre su última cadena cada vez que se inicia. Si el sonido estaba en marcha cuando salió, vuelve a sonar. Si lo había detenido con **F5** o silenciado con el [silencio de emergencia](#couper-le-son-en-urgence), sigue callado.

Si Namplivi se cerró o el equipo se apagó de golpe, su cadena vuelve con los cambios sin guardar. Pulse entonces **F5** para iniciar el sonido.

### Guardar un bloque como preajuste {#enregistrer-un-bloc-comme-prereglage}

1. Seleccione el bloque.
2. Elija __Guardar el bloque como preajuste…__ en el menú __Bloque__.
3. Dé un nombre al archivo y guárdelo.

Namplivi ordena los preajustes por tipo de bloque. Un preajuste conserva los ajustes del bloque y la ubicación de su modelo o de su respuesta al impulso, pero no esos archivos. Para compartir un sonido completo, [guarde mejor una cadena](#enregistrer-et-partager-une-chaine).

### Cargar un preajuste en un bloque {#charger-un-prereglage-dans-un-bloc}

1. Seleccione un bloque del mismo tipo que el preajuste.
2. Pulse **Ctrl+P**, o elija __Cargar un preajuste…__ en el menú __Bloque__.
3. Recorra la lista. Con __Preescucha__, oye cada preajuste en su cadena.
4. Pulse __Cargar__.

El bloque toma los ajustes del preajuste y conserva su nombre. Si el modelo del preajuste se ha movido o ha cambiado, Namplivi lo dice y carga el resto.

### Añadir un bloque desde un preajuste {#ajouter-un-bloc-depuis-un-prereglage}

1. Seleccione el bloque que debe ir antes del nuevo.
2. Pulse **Ctrl+Mayús+A**, o elija __Añadir desde un preajuste…__ en el menú __Bloque__.
3. Seleccione un preajuste y pulse __Cargar__.

El nuevo bloque lleva el nombre del preajuste.

### Abrir sus carpetas {#ouvrir-vos-dossiers}

Sus archivos están en `Documents\Namplivi`: las cadenas en `Chains`, los modelos en `Models`, las respuestas al impulso en `Impulse responses` y los preajustes en `Presets`.

Para copiarlos, cambiarles el nombre o eliminarlos, use __Abrir una carpeta__, en el menú __Archivo__:

- __Abrir la carpeta Namplivi__
- __Abrir la carpeta de cadenas__
- __Abrir la carpeta de modelos__
- __Abrir la carpeta de respuestas al impulso__
- __Abrir la carpeta de preajustes__

Si guarda sus modelos en otro sitio, déjelos donde están. Elija su carpeta en el explorador de modelos, que se abrirá en ella la próxima vez.

## Descargar sonidos de TONE3000 {#telecharger-des-sons-sur-tone3000}

TONE3000 es un sitio gratuito donde los guitarristas comparten modelos NAM y respuestas al impulso. Desde Namplivi hace falta una cuenta, también gratuita. Puede buscar, escuchar y descargar sonidos sin salir de su cadena.

### Iniciar sesión en TONE3000 {#vous-connecter-a-tone3000}

1. Pulse **Ctrl+Mayús+T**, o elija __Explorar TONE3000…__ en el menú __TONE3000__.
2. Pulse __Iniciar sesión en TONE3000__. Se abre su navegador.
3. Inicie sesión o cree una cuenta y vuelva a Namplivi.

Solo tiene que hacerlo una vez. Namplivi recuerda la sesión.

Si el navegador no vuelve a Namplivi, use un código:

1. Pulse __Iniciar sesión con un código__.
2. Pulse __Abrir la página de inicio de sesión__. El código ya está escrito en ella. Para escribirlo en otro dispositivo, léalo en la ventana o pulse __Copiar el código__.
3. Confirme en el sitio. Namplivi inicia sesión después por sí solo.

Para cerrar la sesión, elija __Cerrar sesión en TONE3000__ en el menú __TONE3000__.

### Buscar un sonido {#chercher-un-son}

1. En la ventana de TONE3000, vaya a la pestaña __Búsqueda__. **Ctrl+Tab** pasa de una pestaña a otra.
2. En __Buscar__, escriba un amplificador, un pedal o un creador y pulse __Entrar__.
3. Recorra la lista __Sonidos__. __Ficha del sonido__ indica el creador, el equipo, la licencia y la descripción del sonido seleccionado.

Para leer la página completa de un sonido, pulse __Abrir la página del sonido en TONE3000__.

Las demás pestañas muestran:

- __Favoritos.__ Los sonidos que ha guardado.
- __Tendencias.__ Los sonidos populares en este momento.
- __Novedades.__ Los más recientes.
- __Mis descargas en TONE3000.__ Los que ya ha descargado con su cuenta.
- __Mis sonidos.__ Los que ha publicado.

### Precisar la búsqueda {#preciser-la-recherche}

Un ajuste no disponible no sirve en la pestaña abierta. Namplivi recuerda lo que elige.

- __Tipo.__ __Modelos NAM__ al principio, __Respuestas al impulso__ o __Todo__.
- __Equipo.__ Todo está marcado al principio. Desmarque __Todo__ para desmarcarlo todo de una vez y marque __Amplificador y pantalla__, __Cabezal__, __Pantalla__, __Pedal__, __Equipo de estudio__, __Espacio acústico__ o __Experimental__. Pulse __Entrar__ para repetir la búsqueda. Si no hay nada marcado, se muestran todos los sonidos. Un cabezal no tiene pantalla: tendrá que [añadir una pantalla](#ajouter-un-baffle).
- __Arquitectura.__ La generación de los modelos: __A2__ al principio, __A1__ o __Personalizada__. Si no encuentra un sonido algo antiguo, pruebe con __A1__.
- __Ordenar por.__ El orden de los sonidos: __Relevancia__, __Tendencia__, __Más recientes__ o __Más descargados__.
- __Solo creadores verificados.__ Muestra solo los creadores verificados por TONE3000.
- __Solo modelos calibrados.__ Muestra solo los modelos que indican el nivel de su grabación. Aprovechan el [nivel máximo de su interfaz](#indiquer-le-niveau-maximal-de-votre-interface).

### Guardar un sonido en favoritos {#garder-un-son-en-favori}

En la lista, seleccione el sonido y pulse **Ctrl+D**. Pulse otra vez para quitarlo de sus favoritos.

### Escuchar un sonido en su cadena {#ecouter-un-son-dans-votre-chaine}

1. Antes de abrir TONE3000, seleccione en su cadena el bloque que quiere reemplazar, por ejemplo su amplificador.
2. Inicie el sonido con **F5** si está detenido.
3. En TONE3000, seleccione un sonido y pulse __Escuchar__.
4. Toque. Oye el sonido en el lugar del bloque, con sus efectos.
5. Pulse __Dejar de escuchar__, o pase a otro sonido.

Si el bloque seleccionado no admite ese tipo de archivo, por ejemplo una pantalla en un compresor, oye el sonido en un bloque nuevo, justo después.

Su cadena no cambia y no se guarda nada en su equipo.

### Poner un sonido en su cadena {#mettre-un-son-dans-votre-chaine}

Seleccione un sonido en la lista y pulse uno de estos botones:

- __Cargar en el bloque seleccionado.__ Reemplaza el modelo o la respuesta al impulso del bloque.
- __Añadir como bloque nuevo.__ Añade un bloque después del que está seleccionado.

Namplivi descarga el sonido si hace falta y cierra la ventana.

Un sonido suele contener varios modelos, por ejemplo un amplificador con distintos ajustes. Desde la lista, Namplivi toma el primero de la arquitectura elegida. Para elegir otro, pulse __Entrar__ en el sonido y seleccione el modelo que quiera en __Modelos__. __Esc__ vuelve a la lista.

### Descargar para más tarde {#telecharger-pour-plus-tard}

Seleccione un sonido y pulse __Descargar__. Obtiene todos sus modelos de la arquitectura elegida.

Para descargar solo algunos:

1. Pulse __Entrar__ en el sonido. Los modelos que aún no tiene ya están marcados.
2. Desmarque los que no quiera, con la **barra espaciadora**.
3. Pulse el botón __Descargar__, que dice cuántos modelos va a descargar.

__Esc__ cancela una descarga en curso. Si un archivo no se ha podido descargar, el [__Registro__](#relire-les-annonces-dans-le-journal) dice por qué.

El botón cambia si ya tiene una parte del sonido. __Descargar los modelos que faltan__ completa la colección. __Descargar de nuevo__ reemplaza los archivos, si usted lo acepta.

Los archivos van a sus carpetas de modelos y de respuestas al impulso, en una subcarpeta con el nombre del creador y del sonido. Los encontrará ahí cuando [cargue un modelo](#charger-un-modele-nam) o [añada una pantalla](#ajouter-un-baffle).

### Eliminar una descarga {#supprimer-un-telechargement}

1. En la ventana de TONE3000, vaya a la pestaña __Mis descargas en TONE3000__.
2. Seleccione el sonido y pulse __Supr__, o elija __Eliminar la descarga__ en el menú contextual.

Los archivos van a la Papelera de reciclaje. Si su cadena usa ese sonido, Namplivi le avisa antes y nombra los bloques afectados. Un bloque Convolución que lo usa se elimina.

El sonido sigue en la lista, que muestra todo lo que su cuenta ha descargado, incluso lo que ya no está en el equipo.

## Afinar {#vous-accorder}

El afinador dice la nota que toca y cuánto está por encima o por debajo de la afinación correcta. También reproduce un *tono de referencia* para afinar de oído. Sirve para la guitarra y para el bajo, hasta el si grave de un bajo de cinco cuerdas.

### Afinar una cuerda {#accorder-une-corde}

1. Pulse **Ctrl+T**, o elija __Afinador…__ en el menú __Audio__. El sonido se inicia si estaba detenido. La primera vez aparece una explicación: __Esc__ la cierra.
2. Toque una cuerda. Namplivi dice la nota más cercana y la desviación, por ejemplo «La 2, 4 cents por encima». Un *cent* es una centésima de semitono.
3. Gire la clavija. Cuanto más se acerca, más se enriquece el tono de referencia: aparece una octava, y luego otra cuando la cuerda está afinada.
4. Cuando oiga las tres notas, pase a la cuerda siguiente.
5. Pulse __Esc__ para cerrar el afinador.

Al principio solo oye el tono de referencia, sin su guitarra. Para oírla también, cambie __Lo que se oye__.

### Elegir lo que dice el afinador {#choisir-ce-que-dit-l-accordeur}

- __Nota oída.__ Muestra la última nota y su desviación.
- __Decir la nota.__ Este botón repite la última nota.
- __Decir las notas.__ Dice cada nota que toca. Desmarque esta casilla para afinar solo de oído.
- __Decir la desviación.__ Añade la desviación al nombre de la nota, y la repite cuando cambia.

__Decir las notas__ y __Decir la desviación__ están marcadas al principio.

### Personalizar el afinador {#personnaliser-l-accordeur}

- __Lo que se oye.__ A elegir: __Solo el tono de referencia__, __Tono de referencia y guitarra sin efectos__ o __Tono de referencia y cadena__.
- __Forma de onda.__ El timbre del tono de referencia: __Cuadrada__, __Diente de sierra__ (la inicial), __Senoidal__ (la más suave) o __Triangular__.
- __Diapasón del La 4.__ La altura de referencia, de 400 a 480 Hz. Deje 440 Hz, salvo si los demás músicos usan otro valor.
- __Umbral de afinación.__ La desviación por debajo de la cual una cuerda se considera afinada, de 1 a 10 cents. El valor inicial es 3.
- __Duración de nota.__ El tiempo que debe durar una nota para que se tenga en cuenta, de 50 a 500 ms. Suba este valor si el afinador cambia de nota demasiado rápido.

Para ajustar el sonido del tono de referencia:

- __Volumen del tono de referencia.__ Ajusta el conjunto.
- __Volumen de la nota base.__ Ajusta la nota en sí.
- __Volumen de la primera octava.__ Ajusta la octava que aparece cuando se acerca.
- __Volumen de la segunda octava.__ Ajusta la que aparece cuando la cuerda está afinada.

Namplivi conserva estos ajustes para la próxima vez.

### Comprobar la afinación a lo largo del mástil {#verifier-la-justesse-le-long-du-manche}

Afine la cuerda al aire y tóquela después en el traste doce. Si la desviación cambia, hay que ajustar la silleta:

- **La nota está demasiado alta.** Aleje la silleta del mástil.
- **La nota está demasiado baja.** Acérquela al mástil.

Vuelva a afinar la cuerda después de cada ajuste.

## Ajustar los niveles {#regler-les-niveaux}

### Ajustar el nivel de entrada {#regler-le-niveau-d-entree}

1. Inicie el sonido con **F5** si está detenido.
2. Elija __Comprobar el nivel de entrada__ en el menú __Audio__. Hay un botón del mismo nombre en los [ajustes globales](#parcourir-les-reglages-globaux).
3. Cuando oiga «Toque fuerte», toque tan fuerte como en el escenario.
4. Escuche el resultado y gire el control de ganancia de su interfaz si Namplivi se lo pide.
5. Repita hasta oír que el nivel es correcto.

Namplivi escucha lo que toca durante unos cuatro segundos, sin contar los silencios. No cambia ningún ajuste. __Esc__ lo detiene, y se detiene por sí solo si usted no toca.

El nivel es correcto cuando sus notas más fuertes quedan entre 3 y 20 dB por debajo de la saturación.

### Ajustar el volumen general {#regler-le-volume-general}

__Volumen general__ ajusta el nivel de toda la cadena, después del último bloque, de -60 a 24 dB. Está en los [ajustes globales](#parcourir-les-reglages-globaux). Se guarda con la cadena.

Dos teclas lo cambian 1 dB, esté donde esté en la ventana. En un teclado español de PC, la **Ç** lo baja y el **signo más** lo sube. Para otro teclado, consulte [Teclas que dependen de su teclado](#les-touches-qui-dependent-de-votre-clavier).

### Comprobar el nivel de salida {#verifier-le-niveau-de-sortie}

1. Inicie el sonido con **F5** si está detenido.
2. Elija __Comprobar el nivel de salida__ en el menú __Audio__. En un teclado español, también puede pulsar el **acento agudo**.
3. Cuando oiga «Toque fuerte», toque fuerte.

Namplivi dice el margen que queda antes de la saturación, o cuánto la supera la salida. No cambia el volumen.

### Corregir una saturación en la salida {#corriger-une-saturation-en-sortie}

Cuando la salida satura, Namplivi le avisa, dice cuánto y nombra la tecla que lo corrige. En un teclado español es el **acento grave**. También puede elegir __Corregir la saturación en la salida__ en el menú __Audio__.

Namplivi baja entonces __Volumen general__ lo justo, más 1 dB de margen. Si toca con la misma fuerza, ya no satura. Suba el volumen de sus auriculares o altavoces para recuperar el que ha perdido.

Namplivi nunca baja el volumen sin que usted lo pida. **Ctrl+Z** deshace la corrección.

La corrección no hace que la guitarra suene menos saturada. Para eso, baje la [ganancia de entrada del bloque NAM](#regler-un-bloc-nam).

### Indicar el nivel máximo de su interfaz {#indiquer-le-niveau-maximal-de-votre-interface}

Este ajuste es opcional. Permite a Namplivi saber a qué nivel real suena su guitarra. Un modelo de amplificador satura entonces casi lo mismo que el amplificador original.

1. Busque en la ficha técnica de su interfaz el nivel de entrada máximo de la entrada de instrumento, en dBu.
2. Pulse **F4** para abrir la configuración de audio.
3. Escriba ese valor, de -20 a 40, en __Nivel de entrada máximo en dBu__ y pulse __Aplicar__.
4. Ponga la ganancia de la interfaz en la posición que indica la ficha, por lo general el mínimo.

El valor solo es correcto para esa posición de la ganancia. Si no lo conoce, deje el campo vacío.

Solo lo aprovechan los modelos que indican su nivel. Si un pedal y el amplificador que lo sigue lo indican los dos, el pedal empuja el amplificador como en la realidad.

Namplivi recuerda un valor para cada interfaz.

### Medir los niveles de un bloque NAM {#mesurer-les-niveaux-d-un-bloc-nam}

El medidor numérico mide el nivel antes y después de un modelo. Sirve sobre todo para entender un sonido demasiado débil o demasiado fuerte.

1. Seleccione un bloque NAM, con el sonido en marcha.
2. Pulse **Ctrl+L**, o elija __Medidor numérico NAM…__ en el menú __Bloque__.
3. Pulse __Medir dos segundos__ y toque.

Los niveles se leen en tres puntos: en la entrada de Namplivi, en la entrada del modelo y en la salida del bloque. El *pico* es el nivel más alto; *RMS*, el nivel medio. Los dos están en [dBFS](#lire-les-unites): cuanto más se acerca el número a 0, más fuerte es el sonido.

__Cancelar la medición__ detiene la medición y muestra los niveles ya medidos. **Ctrl+L** pasa de esta ventana a la cadena y al revés.

## Configurar el audio {#configurer-l-audio}

Pulse **F4**, o elija __Configuración de audio…__ en el menú __Audio__. Nada cambia hasta que pulsa __Aplicar__.

En un Mac, algunos ajustes son distintos: consulte [Configurar el audio en Mac](#configurer-l-audio-sur-mac).

### Elegir su interfaz de audio {#choisir-votre-interface-audio}

- __Controlador ASIO.__ Su interfaz.
- __Panel del controlador…__ Abre los ajustes que ofrece el fabricante.
- __Canal de entrada.__ La entrada donde está conectada la guitarra.
- __Dispositivo de salida.__ El lugar adonde va el sonido. Deje __Salidas del controlador ASIO__ para tocar con el menor retraso. Un dispositivo de Windows, como unos auriculares Bluetooth o USB, también funciona, pero añade retraso.
- __Canal de salida izquierdo__ y __Canal de salida derecho.__ Las salidas que se usan. No están disponibles con un dispositivo de Windows.
- __Sonido de prueba.__ Reproduce un sonido a la izquierda y luego a la derecha, para comprobar lo que ha elegido antes de aplicarlo.
- __Actualizar dispositivos.__ Pone al día las listas cuando acaba de conectar una interfaz.

Namplivi recuerda los ajustes de cada interfaz.

### Reducir la latencia, el retraso entre sus dedos y el sonido {#reduire-la-latence-le-retard-entre-vos-doigts-et-le-son}

- __Período solicitado en muestras.__ La cantidad de sonido que se procesa cada vez. Un valor pequeño reduce la latencia, pero exige más al equipo. Bájelo poco a poco hasta que [el sonido crepite](#le-son-craque) y suba entonces un paso. Su interfaz puede mantener un período distinto del solicitado: [el estado del audio](#lire-l-etat-audio) indica el que se usa.
- __Frecuencia de muestreo en hercios.__ Elija preferiblemente 48000, la frecuencia a la que funciona Namplivi. Las demás las convierte.

Algunos bloques también añaden retraso: el [pitch shifter](#pitch-shifter), el [armonizador](#harmoniseur) y, mucho menos, un bloque NAM con el [sobremuestreo](#reduire-les-sons-parasites-d-une-forte-distorsion).

### Reducir los sonidos parásitos de una distorsión fuerte {#reduire-les-sons-parasites-d-une-forte-distorsion}

Una distorsión fuerte puede añadir sonidos ajenos a las notas que toca. __Sobremuestreo de los modelos NAM__ los reduce, pero exige más cálculo al equipo.

- __No.__ El ajuste inicial.
- **2×**, **4×** u **8×.** Cuanto más alto es el valor, menos sonidos parásitos quedan. El cálculo de cada bloque NAM se multiplica más o menos por ese número.

Pruebe primero **2×**. Vuelva a un valor más bajo si el sonido crepita. Los modelos cuyos [detalles](#trouver-un-modele-dans-vos-dossiers) indican la arquitectura LSTM no lo aprovechan.

### Tocar sobre una canción o grabarse {#jouer-sur-un-morceau-ou-vous-enregistrer}

Namplivi no reproduce canciones ni graba lo que toca.

- **Para tocar sobre una canción.** Reprodúzcala en otra aplicación. Si no oye las dos cosas juntas, elija un dispositivo de Windows en __Dispositivo de salida__.
- **Para grabarse.** Use [el plugin en un programa de música](#utiliser-le-plugin-dans-un-logiciel-de-musique).

### Desconectar y volver a conectar su interfaz {#debrancher-et-rebrancher-votre-interface}

Puede desconectar su interfaz sin cerrar Namplivi. El sonido se detiene y vuelve por sí solo cuando la conecta de nuevo, salvo durante un [silencio de emergencia](#couper-le-son-en-urgence).

### Leer el estado del audio {#lire-l-etat-audio}

Pulse **Ctrl+I**, o elija __Estado del audio y del modelo…__ en el menú __Audio__. La ventana indica:

- La interfaz, la frecuencia y el período que se usan, y si Namplivi convierte la frecuencia.
- La latencia total, en milisegundos.
- El nivel en la entrada en el momento en que abre la ventana, y el nivel más alto en la salida.
- La carga del equipo y la de cada bloque, del más pesado al más ligero. Cerca del 100 %, el sonido puede crepitar.
- El número de errores.
- El modelo del bloque seleccionado.

Los valores no se mueven mientras los lee. Para actualizarlos, cierre la ventana con __Esc__ y vuelva a abrirla.

## Usar el plugin en un programa de música {#utiliser-le-plugin-dans-un-logiciel-de-musique}

Con el plugin Namplivi, puede grabar su guitarra en un programa de música. El sonido se construye en Namplivi, con los mismos comandos.

El plugin se ha probado con REAPER, y con GarageBand en Mac.

### Añadir el plugin a una pista {#ajouter-le-plugin-a-une-piste}

1. En su programa de música, añada el efecto **Namplivi** a la pista de su guitarra. En Windows, es un plugin VST3.
2. Abra la ventana del plugin.
3. Pulse __Editar en Namplivi__.

Namplivi se abre en una pestaña nueva, que lleva el nombre de la pista, o «Instancia 1» si no tiene. Ahí construye la cadena como siempre. Cada plugin tiene su propia pestaña.

La ventana del plugin contiene también un campo __Estado__, que indica el nombre de la cadena y dice si el plugin está vinculado a Namplivi. Si hay un problema, aparece un campo __Errores__.

### Pasar de una pestaña a otra {#passer-d-un-onglet-a-l-autre}

- **Ctrl+Tab** pasa a la __Pestaña siguiente__ y **Ctrl+Mayús+Tab** a la __Pestaña anterior__.
- **Ctrl+1** a **Ctrl+9** van directamente a una pestaña, de __Pestaña 1__ a __Pestaña 9__. La primera es la pestaña local.
- **Ctrl+F4**, el comando __Cerrar pestaña__, cierra la pestaña de una pista. El plugin sigue sonando. Para abrir de nuevo su pestaña, vuelva a pulsar __Editar en Namplivi__.

La pestaña local no se cierra.

### Elegir el modo de entrada {#choisir-le-mode-d-entree}

Una pista puede ser estéreo. En los [ajustes globales](#parcourir-les-reglages-globaux) de su pestaña, __Modo de entrada__ dice lo que recibe la cadena:

- __Promedio de ambos canales.__ Mezcla la izquierda y la derecha.
- __Solo izquierdo__ o __Solo derecho.__ Toma un solo lado. Elija el de la guitarra cuando el otro está vacío.
- __Mono dual.__ Procesa la izquierda y la derecha por separado, con la misma cadena. Elíjalo si la pista contiene dos sonidos distintos.

### Guardar su sonido con la canción {#enregistrer-votre-son-avec-le-morceau}

Su programa de música guarda la cadena con la canción. Para usarla en otro sitio, pulse **Ctrl+S** en la pestaña de la pista: guarda una copia en un archivo.

En esa pestaña, **Ctrl+N** y **Ctrl+O** reemplazan la cadena sin proponerle guardar. **Ctrl+Z** le devuelve la anterior.

### Automatizar el plugin {#automatiser-le-plugin}

Su programa de música puede hacer variar dos ajustes del plugin a lo largo de la canción, cada uno de -60 a 24 dB:

- __Ganancia de entrada.__ El nivel de la guitarra antes de la cadena.
- __Volumen de salida.__ El nivel después de la cadena.

### Entender lo que cambia en la pestaña de una pista {#comprendre-ce-qui-change-dans-l-onglet-d-une-piste}

- **Inicio del sonido.** De eso se encarga su programa de música, y **F5** no sirve aquí. Para recuperar el sonido después de un silencio de emergencia, pulse de nuevo **Ctrl+Mayús+Espacio**.
- __Configuración de audio.__ **F4** solo ajusta el nivel de entrada máximo y el sobremuestreo. Estos dos ajustes valen también para la pestaña local.
- __Afinador.__ Escucha la pista y reproduce su tono de referencia en ella.
- __Delay.__ Sigue [el tempo de la canción](#caler-les-echos-sur-le-tempo).
- **Comprobación de los niveles.** Inicie antes la reproducción o la escucha de la pista si Namplivi se lo pide. Los [dos ajustes del plugin](#automatiser-le-plugin) no cuentan: la entrada se mide antes de __Ganancia de entrada__ y la salida antes de __Volumen de salida__.
- **Saturación.** Corríjala como siempre, o baje la pista en su programa: el sonido vuelve a ser limpio.
- **Retraso de los bloques.** Al reproducir lo grabado, su programa compensa el retraso del pitch shifter y del armonizador.

### Usar el plugin sin la aplicación {#utiliser-le-plugin-sans-l-application}

El plugin reproduce su cadena incluso cuando Namplivi está cerrado. Solo tiene que abrir Namplivi para cambiar el sonido.

En ese caso, el [silencio de emergencia](#couper-le-son-en-urgence) no actúa sobre el plugin. Silencie el sonido desde su programa de música.

## Personalizar y actualizar Namplivi {#personnaliser-et-mettre-a-jour-namplivi}

### Cambiar de idioma {#changer-de-langue}

En el menú __Opciones__, abra __Idioma__ y elija un idioma. El cambio es inmediato.

Namplivi habla siete idiomas: **Deutsch**, **English**, **Español**, **Français**, **Italiano**, **Português (Brasil)** y **日本語** (japonés). La primera vez toma el de Windows, o el inglés si no lo habla.

### Actualizar Namplivi {#mettre-a-jour-namplivi}

Cierre primero su programa de música: la aplicación y el plugin deben tener la misma versión.

Namplivi busca una versión nueva cada vez que se inicia. Puede leer sus novedades y elegir __Sí__ para instalarla. Namplivi se cierra, se actualiza y vuelve a abrirse. Sus cambios sin guardar se conservan.

Namplivi propone cada versión una sola vez, y nunca mientras el sonido está en marcha. Para instalarla más tarde, elija __Buscar actualizaciones…__ en el menú __Ayuda__.

### Conocer su versión {#connaitre-votre-version}

Elija __Acerca de Namplivi__ en el menú __Ayuda__. Ahí encuentra la versión, la licencia y los componentes utilizados.

### Informar de un problema {#signaler-un-probleme}

1. En el menú __Ayuda__, marque __Registro detallado__.
2. Reproduzca el problema.
3. En el menú __Ayuda__, elija __Abrir la carpeta del registro de diagnóstico__. El archivo `namplivi.log` está seleccionado.
4. Describa el problema, en inglés o en francés, en la [página de problemas de Namplivi](https://github.com/thyhellcat/namplivi/issues). Adjunte el archivo.

Este archivo puede contener nombres de carpetas y de archivos de su equipo. Reléalo antes de publicarlo.

### Desinstalar Namplivi {#desinstaller-namplivi}

Desinstale Namplivi desde la configuración de Windows, como cualquier otra aplicación. Se le pregunta si también quiere borrar sus ajustes. __Sí__ borra además la copia de seguridad de su última cadena, y los modelos y respuestas al impulso que Namplivi ha copiado de las cadenas abiertas. En los dos casos, sus archivos de la carpeta `Documents\Namplivi` se conservan. Su sesión de TONE3000 queda guardada en el equipo: para borrarla, [cierre la sesión en TONE3000](#vous-connecter-a-tone3000) antes de desinstalar.

Para un Mac, consulte [Desinstalar Namplivi del Mac](#desinstaller-namplivi-du-mac).

## Usar Namplivi en Mac {#utiliser-namplivi-sur-mac}

Namplivi funciona igual en Mac y en Windows. Este capítulo reúne todo lo que es distinto.

### Comprobar su Mac {#verifier-votre-mac}

Necesita:

- **Un Mac con chip de Apple.** Los Mac con procesador Intel no son compatibles.
- **macOS 11 o una versión más reciente.**
- **Una interfaz de audio.** No necesita controlador ASIO.
- **VoiceOver.**

### Instalar Namplivi en Mac {#installer-namplivi-sur-mac}

1. Descargue `Namplivi.dmg` de la [página de versiones de Namplivi](https://github.com/thyhellcat/namplivi/releases/latest) y ábralo.
2. Copie Namplivi en la carpeta **Aplicaciones**.
3. Abra Namplivi desde esa carpeta, no desde la imagen de disco. Este primer inicio instala también el plugin.
4. Cuando macOS pida acceso al micrófono, acepte. Su guitarra pasa por este permiso, incluso con una interfaz de audio.

Siga ahora [Tocar su primer sonido](#jouer-votre-premier-son), con dos diferencias. En la configuración de audio, su interfaz se elige en __Dispositivo de entrada__ en lugar de __Controlador ASIO__. Y la tecla que silencia el sonido en una emergencia es <!-- mute-chord-mac -->.

### Usar las teclas del Mac {#utiliser-les-touches-du-mac}

En este manual, sustituya:

- __Ctrl__ por __Comando__.
- __Alt__ por __Opción__.

Algunos atajos usan la tecla __Control__, porque macOS ya reserva la versión con __Comando__:

- Silencio de emergencia: <!-- mute-chord-mac -->.
- Elegir el modelo NAM de un bloque: **Control + M**.
- Cambiar de pestaña: **Control + Tab**.

Otros atajos son distintos:

- Configuración de audio: <!-- settings-chord-mac -->, como los ajustes de las demás aplicaciones de Mac. **F4** también funciona.
- Rehacer: **Mayús + Comando + Z**.
- Eliminar: la tecla de borrado, sola o con __Comando__.
- Centrar el panorama: también **Mayús + Comando + Flecha abajo**.
- Cerrar una pestaña: **Comando + W**.
- Salir: **Comando + Q**.

La lista completa está en [Atajos en Mac](#raccourcis-sur-mac).

### Abrir los menús con VoiceOver {#ouvrir-les-menus-avec-voiceover}

Las teclas de VoiceOver, que se escriben VO, son de forma predeterminada **Control + Opción**.

- **La barra de menús.** Pulse **VO + M**.
- **El menú contextual.** Pulse **VO + Mayús + M** en un elemento de la cadena.

### Usar las teclas de función {#utiliser-les-touches-de-fonction}

En la mayoría de los teclados de Mac, las teclas **F1** a **F12** ajustan en principio el brillo o el volumen. Mantenga pulsada la tecla **Fn**, o globo, para usarlas en Namplivi: **Fn+F5** inicia el sonido.

Para no tener que mantener pulsada **Fn**:

1. Abra **Ajustes del Sistema** y luego **Teclado**.
2. Pulse **Atajos de teclado…** y elija **Teclas de función**.
3. Active **Usar teclas de función (F1, F2, etc.) como teclas de función estándar**.

### Configurar el audio en Mac {#configurer-l-audio-sur-mac}

En el menú **Namplivi**, elija __Ajustes…__. La ventana es la de Windows, con tres diferencias:

- __Dispositivo de entrada.__ Sustituye al controlador ASIO. Elija su interfaz de audio.
- __Dispositivo de salida.__ Se pone por sí solo en su interfaz cuando la elige en la entrada. Puede elegir otro, pero añade retraso.
- __Panel del controlador…__ No existe en Mac.

Los demás ajustes se describen en [Configurar el audio](#configurer-l-audio).

### Evitar un acople con el micrófono del Mac {#eviter-un-larsen-avec-le-micro-du-mac}

Cuando la entrada es el micrófono del Mac y la salida sus altavoces, Namplivi pide confirmación antes de iniciar el sonido. Es probable un acople fuerte. Conecte mejor unos auriculares o una interfaz de audio.

### Conservar la voz de VoiceOver en las demás aplicaciones {#garder-la-voix-de-voiceover-dans-les-autres-applications}

Cuando otra aplicación está en primer plano, una voz del sistema puede decir los anuncios de Namplivi en lugar de VoiceOver. Para conservar VoiceOver:

1. Abra **Utilidad VoiceOver** y luego **General**.
2. Marque **Permitir que AppleScript controle VoiceOver**.
3. Si macOS pregunta si Namplivi puede controlar VoiceOver, acepte.

### Usar el plugin en Mac {#utiliser-le-plugin-sur-mac}

Namplivi instala dos versiones del plugin:

- **Audio Unit.** Para Logic, GarageBand y los demás programas que usan este formato.
- **VST3.** Para REAPER y los demás programas que usan este formato.

El plugin se actualiza cuando abre la aplicación. Si su programa de música no lo encuentra, abra Namplivi una vez y reinicie su programa.

### Encontrar sus archivos en Mac {#trouver-vos-fichiers-sur-mac}

Sus carpetas están en `~/Documents/Namplivi`, con los mismos nombres que en Windows: `Chains`, `Models`, `Impulse responses` y `Presets`.

### Desinstalar Namplivi del Mac {#desinstaller-namplivi-du-mac}

1. Mueva Namplivi a la Papelera desde la carpeta **Aplicaciones**. La versión Audio Unit del plugin se va con él.
2. Para quitar también la versión VST3, elimine `~/Library/Audio/Plug-Ins/VST3/Namplivi.vst3`.
3. Para borrar también los ajustes, elimine la carpeta `~/Library/Application Support/Namplivi`. Contiene además la copia de seguridad de su última cadena, y los modelos y respuestas al impulso copiados de las cadenas abiertas.

Sus cadenas y sus modelos quedan en `~/Documents/Namplivi`. Su sesión de TONE3000 queda guardada en el Mac: para borrarla, [cierre la sesión en TONE3000](#vous-connecter-a-tone3000) antes de desinstalar.

## Resolver un problema {#resoudre-un-probleme}

### No oye nada {#vous-n-entendez-rien}

Compruebe por orden:

1. **El sonido está en marcha.** Pulse **Ctrl+I**. Si el estado indica __silenciado o detenido__, cierre la ventana con __Esc__ y pulse **F5**. Esta tecla también devuelve el sonido después de un [silencio de emergencia](#couper-le-son-en-urgence). Si el estado dice que Namplivi espera a que vuelva el controlador o el dispositivo de audio, conecte de nuevo su interfaz en lugar de pulsar **F5**: el sonido vuelve por sí solo. Si el sonido no se inicia, el [__Registro__](#relire-les-annonces-dans-le-journal) suele decir por qué.
2. **El sonido sale de sus aparatos.** Compruebe el volumen de los auriculares, de los altavoces y de la interfaz.
3. **La salida es la correcta.** Pulse **F4** y luego __Sonido de prueba__.
4. **La guitarra llega.** Compruebe el volumen de la guitarra y el cable, y después [compruebe el nivel de entrada](#regler-le-niveau-d-entree). Si no se mide nada, cambie __Canal de entrada__.
5. **La cadena deja pasar el sonido.** Mire __Volumen general__ y el volumen de cada bloque. Una puerta de ruido con el umbral demasiado alto también silencia la guitarra.

En un Mac, compruebe que Namplivi tiene acceso al micrófono. Si lo rechazó, Namplivi lo dice y le propone __Abrir ajustes__.

### El plugin sigue sin sonar {#le-plugin-reste-muet}

Si Namplivi se cerró durante un [silencio de emergencia](#couper-le-son-en-urgence), el plugin puede seguir silenciado. Pulse __Editar en Namplivi__ en la ventana del plugin. Si el sonido no vuelve, pulse **Ctrl+Mayús+Espacio**.

### Oye su guitarra dos veces {#vous-entendez-votre-guitare-deux-fois}

Quizá su interfaz envía también el sonido directo de la guitarra a los auriculares. Busque en la interfaz o en su programa un ajuste de escucha directa, a menudo llamado Direct Monitor, y desactívelo.

### El sonido crepita {#le-son-craque}

El equipo no tiene tiempo de calcularlo todo. Pruebe por orden:

1. Aumente [__Período solicitado en muestras__](#reduire-la-latence-le-retard-entre-vos-doigts-et-le-son).
2. Ponga [__Sobremuestreo de los modelos NAM__](#reduire-les-sons-parasites-d-une-forte-distorsion) en __No__.
3. Cierre las demás aplicaciones.
4. Pulse **Ctrl+I** para encontrar el bloque más pesado. Desactívelo para comprobar que el sonido mejora, y luego elimínelo o [use un tamaño de modelo más pequeño](#choisir-la-taille-d-un-modele).

### Namplivi anuncia un fallo de audio {#namplivi-annonce-un-defaut-audio}

Namplivi ha encontrado un error y ha silenciado la salida. Pulse **F5** para recuperar el sonido. Si el fallo se repite, desactive sus bloques uno por uno para encontrar el que lo provoca e [informe del problema](#signaler-un-probleme).

### El sonido está deformado {#le-son-est-deforme}

- **En la entrada.** [Compruebe el nivel de entrada](#regler-le-niveau-d-entree) y baje la ganancia de la interfaz si Namplivi se lo pide.
- **En la salida.** [Corrija la saturación en la salida](#corriger-une-saturation-en-sortie).
- **En un amplificador.** Baje su __Ganancia de entrada__. Si el sonido es sobre todo duro y zumbante, [añada una pantalla](#ajouter-un-baffle).

### Nota un retraso al tocar {#vous-sentez-un-retard-en-jouant}

- [Reduzca la latencia](#reduire-la-latence-le-retard-entre-vos-doigts-et-le-son).
- Escuche por las salidas de su interfaz y no por unos auriculares inalámbricos.
- Si usa un [pitch shifter](#pitch-shifter), desmarque __Alinear el ataque para la reproducción__.

### Hay ruido cuando no toca {#il-y-a-du-bruit-quand-vous-ne-jouez-pas}

Añada una [puerta de ruido](#noise-gate) al principio de la cadena. Baje también la ganancia del amplificador, que aumenta el ruido.

### Su interfaz de audio no está en la lista {#votre-interface-audio-n-est-pas-dans-la-liste}

1. Compruebe que está conectada y encendida.
2. En Windows, instale el controlador ASIO de su fabricante.
3. En la configuración de audio, pulse __Actualizar dispositivos__.

Si está en la lista pero no se inicia, cierre las demás aplicaciones que la usan.

### Un modelo no se carga {#un-modele-ne-se-charge-pas}

- **Indica otra frecuencia de muestreo.** Namplivi solo reproduce modelos hechos para 48 000 Hz. Busque otra versión del mismo sonido.
- **El archivo no se puede leer.** Los detalles del explorador indican el motivo. Descárguelo de nuevo.

### Una cadena no se abre {#une-chaine-ne-s-ouvre-pas}

Namplivi indica el motivo y mantiene abierta su cadena.

- **Viene de una versión más reciente.** [Actualice Namplivi](#mettre-a-jour-namplivi).
- **El archivo está dañado.** Pruebe su copia `.bak`, como explica [Guardar y compartir una cadena](#enregistrer-et-partager-une-chaine).
- **Un modelo no indica su frecuencia de muestreo.** Acepte reproducirlo a 48 000 Hz. Si no lo acepta, la cadena no se abre.

### Su cadena es demasiado larga {#votre-chaine-est-trop-longue}

Namplivi puede reproducir 32 elementos como máximo, contando los bloques, las secciones y las vías. Elimine los bloques que no use.

Una cadena puede contener ocho respuestas al impulso como máximo, incluidos los bloques desactivados.

### El plugin no se vincula a Namplivi {#le-plugin-ne-se-relie-pas-a-namplivi}

La aplicación y el plugin deben tener la misma versión. Cierre su programa de música, [actualice Namplivi](#mettre-a-jour-namplivi) y vuelva a abrir su programa. Si no basta, reinstale Namplivi con el programa de música cerrado.

### TONE3000 no responde {#tone3000-ne-repond-pas}

Compruebe su conexión a Internet y la hora de su equipo. Si la sesión ha terminado, [vuelva a iniciar sesión en TONE3000](#vous-connecter-a-tone3000). Si TONE3000 recibe demasiadas solicitudes, espere un minuto.

### Un atajo no hace nada {#un-raccourci-ne-fait-rien}

- **El comando no actúa en ese lugar.** Escuche el motivo que da Namplivi y seleccione el elemento adecuado.
- **Está en un campo de búsqueda.** En un explorador de archivos y en la ventana de TONE3000, las teclas del volumen general y de la salida escriben ahí su carácter. Vaya a la lista y vuelva a intentarlo.
- **Otra aplicación usa el atajo del silencio de emergencia.** El [__Registro__](#relire-les-annonces-dans-le-journal) lo indica. Elija entonces __Silencio de emergencia__ en el menú __Audio__, o cierre la otra aplicación.

## Teclas que dependen de su teclado {#les-touches-qui-dependent-de-votre-clavier}

Cuatro comandos usan teclas cuyo carácter cambia según el teclado. En un teclado español, están a la derecha de la **P** y de la **Ñ**.

En un teclado español de PC:

- __Bajar el volumen general__: Ç
- __Subir el volumen general__: signo más (`+`)
- __Corregir la saturación en la salida__: acento grave (`` ` ``)
- __Comprobar el nivel de salida__: acento agudo (`´`)

En un teclado francés de PC:

- __Bajar el volumen general__: asterisco (`*`)
- __Subir el volumen general__: dólar (`$`)
- __Corregir la saturación en la salida__: acento circunflejo (`^`)
- __Comprobar el nivel de salida__: ù

En un teclado Apple francés o belga:

- __Bajar el volumen general__: acento grave (`` ` ``)
- __Subir el volumen general__: dólar (`$`)
- __Corregir la saturación en la salida__: acento circunflejo (`^`)
- __Comprobar el nivel de salida__: ù

En un teclado estadounidense:

- __Bajar el volumen general__: barra invertida (`\`)
- __Subir el volumen general__: corchete de cierre (`]`)
- __Corregir la saturación en la salida__: corchete de apertura (`[`)
- __Comprobar el nivel de salida__: comillas rectas (`'`)

En otro teclado, son las teclas situadas en el mismo lugar. Namplivi las nombra tal como son en el suyo: pulse **F1** en __Volumen general__.

## Atajos en Windows {#raccourcis-sous-windows}

Estas tablas siguen el orden de los menús. Solo contienen los comandos que tienen un atajo. Las teclas del volumen general y de la salida cambian según el teclado: consulte [Teclas que dependen de su teclado](#les-touches-qui-dependent-de-votre-clavier).

<!-- shortcuts-windows -->

## Atajos en Mac {#raccourcis-sur-mac}

Cuando un comando tiene varios atajos, los separa una barra. También aquí, [las teclas del volumen general y de la salida](#les-touches-qui-dependent-de-votre-clavier) cambian según el teclado.

<!-- shortcuts-mac -->

## Glosario {#lexique}

- **ASIO.** Una técnica que conecta una interfaz de audio a Windows con poco retraso.
- **Pantalla.** La caja de altavoces de un amplificador. Consulte [Añadir una pantalla](#ajouter-un-baffle).
- **Bloque.** Un amplificador o un efecto de su cadena. Consulte [Construir su cadena](#construire-votre-chaine).
- **Cent.** Una centésima de semitono. Consulte [Afinar una cuerda](#accorder-une-corde).
- **Cadena.** La sucesión de sus bloques, en el orden en que el sonido los atraviesa.
- **Omitir.** Desactivar un bloque: el sonido lo atraviesa sin cambios. Consulte [Desactivar un bloque](#desactiver-un-bloc).
- **Decibelio (dB).** La unidad del nivel de un sonido. Consulte [Leer las unidades](#lire-les-unites).
- **Ganancia.** Cuánto se sube o se baja una señal. En la entrada de un amplificador, más ganancia da más saturación.
- **Interfaz de audio.** El aparato que conecta la guitarra al equipo.
- **Latencia.** El retraso entre la cuerda y el sonido. Consulte [Reducir la latencia](#reduire-la-latence-le-retard-entre-vos-doigts-et-le-son).
- **Programa de música.** Un programa para grabar y mezclar, como REAPER.
- **Modelo NAM.** Un archivo que reproduce un amplificador o un pedal. Consulte [Tocar con un amplificador en un bloque NAM](#jouer-un-ampli-avec-un-bloc-nam).
- **Pestaña local.** La pestaña de la cadena que toca en Namplivi, sin programa de música.
- **Plugin.** La versión de Namplivi que se añade a una pista. Consulte [Usar el plugin en un programa de música](#utiliser-le-plugin-dans-un-logiciel-de-musique).
- **Preajuste.** Unos ajustes de un bloque, listos para tocar.
- **Respuesta al impulso.** La huella sonora de una pantalla, de una sala o de un aparato.
- **Saturación.** La deformación de un sonido demasiado fuerte. En un amplificador, es deseada. En la entrada o en la salida del equipo, hay que evitarla.
- **Sección paralela.** Un grupo de vías que suenan al mismo tiempo. Consulte [Tocar varios sonidos en paralelo](#jouer-plusieurs-sons-en-parallele).
- **Sobremuestreo.** Un cálculo más fino de los modelos. Consulte [Reducir los sonidos parásitos de una distorsión fuerte](#reduire-les-sons-parasites-d-une-forte-distorsion).
- **Vía.** Una de las ramas de una sección paralela.
