# Manual de Namplivi

Namplivi es una pedalera de guitarra basada en Neural Amp Modeler. Se maneja por completo con el teclado y un lector de pantalla. El último capítulo da todos los atajos.

## Antes de empezar

Namplivi requiere Windows 11 de 64 bits, en un procesador compatible con las instrucciones AVX2, un controlador ASIO y un lector de pantalla. Windows 10 debería funcionar, pero no se ha probado. El instalador se descarga en la [página de versiones](https://github.com/thyhellcat/namplivi/releases/latest). En Mac, descargue de la misma página la imagen de disco Namplivi.dmg, arrastre Namplivi a la carpeta Aplicaciones y ábralo una vez; el capítulo «Namplivi en Mac» indica lo que requiere.

## El silencio de emergencia

Un acoplamiento, o un modelo mucho más fuerte que el anterior, puede sonar muy fuerte en unos auriculares o unos altavoces.

Ctrl+Mayús+Espacio silencia el sonido al instante, sin fundido, incluso cuando Namplivi no tiene el foco. El silencio se aplica a la pestaña local y a cada instancia del plugin vinculada a la aplicación. En Mac, el silencio es <!-- mute-chord-mac -->.

Una nueva pulsación devuelve el sonido. Durante 1,5 segundos después de la última pulsación, una pulsación solo silencia: la repetición de la tecla no devuelve el sonido por error. F5 también devuelve el sonido.

En Mac, desde otra aplicación, el silencio de emergencia puede anunciarse con una voz del sistema en lugar de VoiceOver. Para que lo anuncie VoiceOver, abra Utilidad VoiceOver, General, y marque «Permitir que AppleScript controle VoiceOver».

## Primer sonido

1. Inicie Namplivi.
2. La primera vez, la configuración de audio se abre sola, ya rellenada. Compruebe el controlador ASIO (en Mac, el dispositivo de entrada), el canal de entrada de su guitarra y el dispositivo de salida, y luego elija «Aplicar»: el sonido se inicia. Si la cerró sin aplicarla, F5 vuelve a abrirla; F4 la abre en cualquier momento. Un breve mensaje de bienvenida dice después lo esencial; Ayuda, Mensaje de bienvenida lo muestra de nuevo.
3. Toque: la cadena de ejemplo Queen of Clean ya está abierta.
4. Para otro sonido, Ctrl+M en un bloque NAM abre el Explorador de modelos NAM. Elija un modelo y luego «Cargar». Ctrl+B agrega un bloque.
5. F5 detiene el sonido. Una nueva pulsación de F5 lo inicia.

Si no sale nada, Ctrl+I muestra el estado del audio.

Para ajustar la ganancia de su interfaz de audio, elija Audio, Comprobar el nivel de entrada, o el botón del mismo nombre en los ajustes globales, mientras el sonido está en marcha. Namplivi dice «Toque fuerte», escucha unos segundos sin contar los silencios y luego dice si la entrada satura antes de Namplivi, o si está demasiado alta, correcta o demasiado baja, y a cuánto está su pico por debajo de la saturación. No cambia ningún ajuste. Esc detiene la escucha.

## Orientarse

### La ventana

La ventana principal contiene el árbol de la cadena, el panel de ajustes del elemento seleccionado, el botón «Ayuda del teclado», las pestañas y los ajustes globales, encima del árbol. Tab y Mayús+Tab pasan de uno a otro: desde el árbol, Mayús+Tab llega a los ajustes globales. Entrar sobre un bloque lleva a sus ajustes, Esc vuelve al bloque.

Los ajustes globales son, en el orden de Tab, los botones «Comprobar el nivel de entrada», «Afinador», «Estado del audio y del modelo» y «Medidor numérico NAM», la lista «Modo de entrada», solo en la pestaña de una pista, y después el volumen general. Cada botón hace lo que hace su comando en los menús. En Windows, su atajo está en su nombre, como «Afinador (Ctrl+T)»; en Mac, VoiceOver lo dice después del nombre. Cuando el comando no puede actuar, por ejemplo el medidor numérico sin un bloque NAM seleccionado, el botón no está disponible, y al pulsarlo se dice por qué.

El volumen general, en los ajustes globales, actúa sobre toda la cadena, después de su último bloque, de -60 a +24 dB, 0 al principio. Al bajarlo, cesa la saturación de la salida. No cambia el afinador. Escríbalo en su campo, o muévalo en pasos de 1 dB desde cualquier parte de la ventana: en un teclado español, la tecla de la cedilla (ç) lo baja y la tecla del signo más (+) lo sube; en un teclado estadounidense, son la barra invertida (\\) y el corchete de cierre (]). Estas dos teclas se reconocen por su lugar: en otro teclado, son las teclas del mismo lugar, y la ayuda las nombra como lo hace ese teclado. Se guarda con la cadena, y Ctrl+Z, Comando+Z en un Mac, lo deshace. En la pestaña de una pista va antes del volumen de salida del plugin, que Namplivi no cambia.

Cuando la salida satura, una tecla lo corrige: en un teclado español, la tecla del acento grave (\`); en un teclado estadounidense, el corchete de apertura ([); en otro teclado, es la tecla del mismo lugar, y la ayuda la nombra como lo hace ese teclado. Namplivi nunca baja el volumen por sí mismo: la tecla, o Audio, Corregir la saturación en la salida, baja el volumen general de la pestaña mostrada tanto como la salida se ha pasado desde la última corrección, la última comprobación del nivel de salida o el último cambio de la cadena, más 1 dB, y dice cuánto. Si nada ha saturado, nada cambia y Namplivi lo dice. Lo mismo tocado de nuevo ya no satura; suba el volumen de sus auriculares o altavoces para recuperar el volumen perdido. Ctrl+Z, Comando+Z en un Mac, lo deshace. En un campo de texto, esta tecla escribe su carácter. Namplivi nombra esta tecla solo cuando funciona en ese momento: con Namplivi delante, en la pestaña que satura.

Para conocer el margen de la salida, pulse la tecla que lo comprueba, mientras el sonido está en marcha: en un teclado español, la tecla del acento agudo (´); en un teclado estadounidense, las comillas rectas ('); en otro teclado, es la tecla del mismo lugar, y la ayuda la nombra como lo hace ese teclado. Audio, Comprobar el nivel de salida hace lo mismo. Namplivi dice «Toque fuerte», escucha unos segundos y luego dice a cuánto está el pico por debajo de la saturación, o cuánto satura la salida y qué tecla lo corrige. No cambia el volumen. Después de una saturación, la tecla que corrige baja el volumen lo que se ha dicho, más 1 dB. Esc detiene la escucha. En un campo de texto, esta tecla escribe su carácter.

Alt abre la barra de menús. La tecla Aplicaciones o Mayús+F10 abre el menú contextual del elemento seleccionado, con tres submenús: Bloque, Edición y Cadena.

Un comando que no puede actuar donde usted está aparece atenuado en los menús. Su atajo dice por qué se niega.

### El árbol de la cadena

La cadena es un árbol. Los bloques están en el primer nivel, y el sonido los recorre de arriba abajo. Las flechas recorren la cadena; Derecha e Izquierda abren y cierran una sección paralela.

Cada bloque tiene una casilla: marcada, el bloque suena; desmarcada, deja pasar el sonido sin cambiarlo. Espacio marca o desmarca. Las secciones y las vías también tienen su casilla.

### F1

F1 funciona en todas partes: en la ventana principal y en cada diálogo.

Una pulsación dice la ayuda del elemento que tiene el foco: para un bloque, su tipo y sus atajos; para un ajuste, sus límites, su unidad y las teclas que lo cambian; para un botón, lo que hace.

Dos pulsaciones rápidas abren esta ayuda en una ventana, seguida de la lista de todos los comandos, con sus atajos y si están disponibles donde usted está. Esc cierra la ventana.

Ctrl+F1 abre este manual en su navegador web, desde la ventana principal y desde cada diálogo.

### La paleta de búsqueda

Ctrl+Mayús+P, o Ayuda, Paleta de búsqueda, abre la paleta de búsqueda. Escriba algunas palabras: encuentra los comandos cuyo nombre o ayuda las contiene. Deben encontrarse todas las palabras; las mayúsculas y los acentos no cuentan. Abajo o Tab lleva a los resultados, Entrar ejecuta el comando elegido, F1 dice su ayuda, Esc cierra la paleta.

Un primer carácter cambia lo que busca:

- `@`: un bloque de la cadena, que la paleta selecciona;
- `#`: un ajuste del bloque seleccionado, donde la paleta pone el foco;
- `?`: la ayuda de un comando, sin ejecutarlo;
- `>`, o nada: los comandos.

### Los anuncios y el Registro

En el nivel Mínimo, el inicial, Namplivi anuncia los fallos, los incidentes de audio, el silencio de emergencia y el motivo por el que un comando se niega a actuar. El nivel Normal anuncia también el modelo o la respuesta al impulso elegidos, la apertura y el guardado de una cadena, el deshacer y el rehacer, el inicio y la parada del audio. El submenú Opciones, Nivel de anuncios elige el nivel. En los dos niveles, Namplivi dice cuándo se satura la entrada o la salida de la pestaña local o de una instancia vinculada, con el nombre de la pestaña. Para la entrada, lo dice como mucho una vez cada cinco segundos. Para la salida, dice de cuánto es el exceso y nombra la tecla que lo corrige cuando funciona en ese momento, y solo lo repite si el exceso supera en al menos 1 dB el último número dicho, o si es el primero tras una corrección o un cambio de la cadena. Opciones, Anunciar las saturaciones silencia este anuncio; el Registro lo conserva. También silencia el plugin no vinculado a ninguna aplicación.

Ctrl+J, o Ayuda, Registro, abre el Registro: la lista de los 500 últimos eventos desde el inicio de Namplivi. Entrar abre el texto de un evento. Esc vuelve a donde usted estaba.

## Construir una cadena

### Agregar un bloque

Ctrl+B abre el diálogo «Agregar un bloque». Elija el tipo, si lo desea uno de los preajustes incluidos de ese tipo en la lista «Preajuste», y luego el nombre, que sigue al tipo, y luego al preajuste elegido, mientras usted no lo cambie. El bloque llega después del elemento seleccionado, al final de la vía seleccionada, o al final de la cadena si no hay nada seleccionado.

Un bloque NAM abre después el Explorador de modelos NAM, donde el bloque, todavía vacío, se oye donde va a llegar. El bloque se agrega con el modelo que cargue, con el nombre del archivo si conservó el nombre propuesto. Esc no agrega nada. Lo mismo vale para un bloque NAM agregado en paralelo.

Cada efecto tiene también su atajo directo, que abre el mismo diálogo con el tipo ya elegido: Ctrl+Mayús+O para un boost, Ctrl+Mayús+D para un delay, Ctrl+Mayús+R para una reverberación, Ctrl+Mayús+M para una modulación, Ctrl+Mayús+C para un compresor, Ctrl+Mayús+G para una puerta de ruido, Ctrl+Mayús+E para un ecualizador. «Agregar una convolución…», en el menú Cadena, abre directamente el Explorador de respuestas al impulso. «Agregar un ensanchador estéreo…», «Agregar un pitch shifter…» y «Agregar un armonizador…», en el mismo menú, no tienen atajo.

### Cambiar el nombre y mover

F2 cambia el nombre del elemento seleccionado. Dos elementos vecinos no pueden tener el mismo nombre. Cuando un nombre ya está en uso, agregar, pegar y duplicar una vía añaden «(2)», «(3)».

Alt+Arriba y Alt+Abajo mueven el elemento antes o después de su vecino. En el extremo, Namplivi dice que no va más allá.

### Eliminar, copiar, pegar

Supr elimina el elemento seleccionado, sin preguntar: Ctrl+Z lo devuelve. El foco va al elemento siguiente, si no al anterior, si no al padre.

Ctrl+X corta, Ctrl+C copia, Ctrl+V pega. Este portapapeles es el de la cadena, no el del sistema.

Con el foco en una vía, estas teclas actúan sobre la vía, con sus bloques y sus ajustes. Una vía copiada se pega después de la vía seleccionada, y en ningún otro lugar. Alt+Arriba y Alt+Abajo mueven una vía dentro de su sección; para llevarla a otra sección, córtela y péguela allí. Una sección solo se pega en el primer nivel.

### Deshacer y rehacer

Ctrl+Z deshace, Ctrl+Y rehace. Cada modificación de la cadena y cada cambio de ajuste es un paso. Una tecla mantenida hace un solo paso. Cada pestaña tiene su propio historial.

## Los modelos NAM

Un modelo NAM es un archivo `.nam` que reproduce el sonido de un amplificador o de un pedal reales.

Namplivi incluye siete modelos de amplificador, en la subcarpeta `examples` de `Documents\Namplivi\Models` (`~/Documents/Namplivi/Models` en un Mac). El ajuste Modelo de un bloque que usa uno de ellos ofrece los demás. En cada inicio, Namplivi repone los que faltan o han cambiado; no toca ninguno de sus propios archivos.

### Elegir un modelo

Ctrl+M, sobre un bloque NAM, abre el Explorador de modelos NAM. Muestra los modelos de la carpeta y de sus subcarpetas. Se abre en la última carpeta leída, si no en la carpeta de modelos. El foco está en la lista, en el modelo del bloque si está en ella; si no, en el primero. Si una carpeta tarda en leerse, se anuncia.

El explorador contiene, en orden:

- la carpeta, que puede escribir y confirmar con Entrar, y los botones «Elegir una carpeta…» y «Actualizar»;
- la búsqueda, que busca todas las palabras escritas en los nombres de los archivos y de las carpetas y en los detalles de los modelos, sin tener en cuenta las mayúsculas ni los acentos;
- el árbol de carpetas del equipo, a partir de sus unidades, para elegir la carpeta sin escribirla: las flechas no leen nada; salir del árbol en otra carpeta la lee, y Entrar la lee y va a la lista. Una unidad entera solo se lee con Entrar;
- la lista de modelos, donde «/» separa las carpetas;
- los detalles del modelo seleccionado: su nombre, su autor, su arquitectura, la frecuencia esperada, los niveles que declara. Lo que el archivo no dice es «Desconocido»;
- el tamaño que se cargará, solo para un modelo que ofrece varios; el más potente está elegido de antemano;
- las casillas «Preescucha» y «Escuchar solo»;
- los botones «Abrir un archivo…», «Cargar» y «Cancelar».

Ctrl+L va a la carpeta, Ctrl+F a la búsqueda, Ctrl+R vuelve a leer la carpeta. Abajo, desde la búsqueda, lleva a la lista. Las flechas recorren los modelos sin cargarlos. Entrar o «Cargar» carga el modelo seleccionado, Esc cierra el explorador sin cambiar nada.

Ctrl+M sobre un bloque Boost lo convierte en un bloque NAM, que conserva su ganancia.

### La preescucha

«Preescucha» está marcada al principio: el modelo seleccionado en la lista suena al instante en lugar del del bloque. «Escuchar solo» hace sonar el bloque sin el resto de la cadena. Namplivi recuerda estas dos opciones. Una preescucha no entra ni en el deshacer ni en la cadena guardada.

### La frecuencia de un modelo

La cadena funciona a 48 kHz. Un modelo que declara otra frecuencia se rechaza.

Un modelo que no declara su frecuencia pide su permiso antes de cargarse a 48 kHz. Namplivi recuerda su permiso para ese archivo. En el explorador, la preescucha lo reproduce sin preguntar; es la carga la que pregunta.

### Sin normalizar o Normalizado

El ajuste «Modo de salida NAM» de un bloque NAM tiene dos valores. Sin normalizar reproduce el modelo al nivel en que se grabó. Normalizado lleva su volumen percibido a un nivel común, para comparar los modelos.

Cuando usted carga un modelo, el bloque empieza en Sin normalizar si el archivo del modelo dice que es un pedal, y en Normalizado en los demás casos. Una vez que usted elige Sin normalizar o Normalizado a mano en ese bloque, conserva ese modo con cualquier modelo que cargue después. Normalizado funciona incluso con un modelo que no declara su volumen percibido: Namplivi lo mide reproduciendo una grabación de guitarra a través del modelo. No está disponible cuando el bloque no tiene modelo, cuando la medición falla, o cuando la corrección superaría 60 dB.

### Un pedal antes del amplificador

Un modelo de pedal empieza por sí solo en Sin normalizar: en Normalizado, su nivel de salida cambiaría, y el amplificador que lo sigue ya no recibiría la señal como la daría el pedal real. No todos los archivos dicen qué equipo capturan: si un pedal empieza en Normalizado, pase su bloque a Sin normalizar. Los detalles del explorador de modelos dan el tipo de equipo.

## Las respuestas al impulso

Una respuesta al impulso es un archivo WAV que da al sonido el color de una pantalla o de una sala.

Ctrl+R, sobre un bloque NAM, abre el Explorador de respuestas al impulso. Se recorre como el de modelos. La respuesta elegida suena después del modelo del bloque: suele ser una pantalla. «Escuchar solo» hace oír la respuesta detrás del modelo del bloque, sin el resto de la cadena; está atenuado cuando no hay ningún modelo cargado antes de la respuesta.

Ctrl+R de nuevo sobre el mismo bloque reemplaza su respuesta; Ctrl+Z devuelve la anterior. Ctrl+Mayús+I quita la respuesta de un bloque NAM.

Un bloque Convolución solo reproduce una respuesta al impulso, por ejemplo una sala o una reverberación. «Agregar una convolución…», en el menú Cadena, abre el explorador y luego agrega el bloque con el nombre del archivo. Ctrl+R reemplaza su respuesta; siempre conserva una. Su Mezcla parte del 100 % para una pantalla y del 25 % para una sala: Namplivi reconoce una pantalla porque casi toda su energía llega en los primeros 100 milisegundos.

Namplivi acepta archivos WAV PCM de 16, 24 o 32 bits o de coma flotante de 32 bits, mono o estéreo, de 8 a 192 kHz, de 32 MiB como máximo y de 20 segundos como máximo una vez quitado el silencio del final.

## Los ajustes de los bloques

### Cambiar un ajuste

El panel de ajustes muestra un campo para cada número, una casilla para cada interruptor y una lista para cada opción.

En un campo, Arriba y Abajo cambian el valor un paso pequeño, Re Pág y Av Pág un paso grande. También puede escribir un valor, con la unidad opcional, y luego Entrar. Espacio marca una casilla. Alt+Abajo abre una lista. Esc vuelve al bloque.

Un ajuste que no actúa en el modo elegido aparece atenuado y conserva su valor.

Después del último ajuste, el botón «Restablecer los ajustes» devuelve los valores del preajuste elegido en la lista Preajuste del bloque, o, en Personalizado y para un bloque sin esa lista, los valores con los que empieza el bloque: 0 dB en cada banda de un ecualizador, por ejemplo. El nombre del bloque, su modelo o su respuesta al impulso y su casilla no cambian, y Ctrl+Z devuelve los ajustes. El mismo comando está en el menú Bloque, el menú contextual del bloque y la paleta de búsqueda; no está disponible cuando los ajustes ya son los que devolvería. En un armonizador cuya tónica, escala, diapasón o nota más grave ya no está en su valor de inicio, el comando pregunta primero si también hay que restablecer estos ajustes de la canción: Sí los restablece con los demás, No, la opción predeterminada, los conserva, y Cancelar o Esc no cambia nada.

### Los ajustes compactos

Los ajustes compactos muestran los ajustes del bloque en una sola fila, en lugar del panel. Ctrl+E, o la casilla «Ajustes compactos» del menú Opciones, pasa de una vista a otra en toda la aplicación.

Tab, desde la cadena, lleva a la fila. Izquierda y Derecha eligen el ajuste. Arriba y Abajo cambian el valor un paso pequeño, Re Pág y Av Pág un paso grande, Inicio y Fin lo llevan a sus límites. Sobre un número, Entrar abre un campo para escribir el valor. Escribir una cifra, el signo menos o el separador decimal también lo abre, con ese carácter ya escrito. Esc vuelve al bloque. Tab, desde la fila, lleva al botón «Restablecer los ajustes».

### El bloque NAM

- Ganancia de entrada: la fuerza con la que la señal ataca el modelo; más ganancia da más saturación.
- Volumen de salida: el nivel del bloque después del modelo y de su respuesta al impulso, para igualarlo con los demás bloques.
- Graves, Medios, Agudos: el ecualizador del bloque, siempre activo y sin casilla. En 5, dejan el sonido tal cual.
- Modelo, cuando el bloque tiene uno: los modelos de la misma carpeta, por orden alfabético. Al elegir uno se carga enseguida, y Ctrl+Z devuelve el anterior. Es la manera más rápida de comparar las capturas de un tone.
- Modo de salida NAM: Sin normalizar o Normalizado.
- Mezcla entrada / modelo: cuánto del sonido que entra en el bloque, tal como es antes de la ganancia de entrada, se oye junto al del modelo. En 100 %, su valor inicial, el modelo suena solo; en 50 %, los dos suenan enteros; en 0 %, el bloque devuelve su entrada sin cambios.

### Boost

- Preajuste: Boost limpio, Boost de agudos o Boost de medios ajustan a la vez el tipo y la ganancia; cambiar uno de ellos lo vuelve Personalizado.
- Tipo: Limpio solo sube el nivel; Agudos corta los graves y Medios realza los medios, ambos saturando suavemente.
- Ganancia de entrada: cuánto sube el nivel el boost, para empujar lo que le sigue.

### Delay

- Modo: Normal deja el sonido donde está; Ping-pong envía los ecos de un lado al otro; Desfase retrasa un lado un poco más que el otro.
- Tiempo: el tiempo entre una nota y su eco.
- Realimentación: la parte de cada eco que vuelve como un nuevo eco; cuanto mayor es, más duran las repeticiones.
- Mezcla: el equilibrio entre el sonido original y los ecos.
- Anchura, en Ping-pong y en Desfase: la separación de los ecos entre los dos lados.
- Primer eco a la derecha, en Ping-pong: los ecos salen de la derecha.
- Separación, en Desfase: cuánto después llega el eco de un lado respecto al del otro; un poco ensancha el eco, más lo desdobla.
- Derecha adelantada, en Desfase: el eco de la derecha llega primero.
- Preajuste: ajusta a la vez el modo, el tiempo, la realimentación y el ecualizador para un sonido conocido, como Slapback o Eco de cinta; cambiar uno de ellos lo vuelve Personalizado.
- Sincronizar al tempo: el tiempo se vuelve un valor de nota, elegido en Valor de nota. En un programa de música, el plugin sigue su tempo; en otro caso, el delay sigue su propio Tempo.
- Corte de graves y corte de agudos de las repeticiones: quitan los graves y los agudos de los ecos, un poco más en cada repetición, como una cinta o un delay analógico.
- Estante grave, banda media y estante agudo: suben o bajan los graves, los medios y los agudos de los ecos, cada uno con su frecuencia; la banda media tiene también su anchura (Q). A 0 dB una banda está apagada.
- Un modelo NAM en un delay: Ctrl+M, el mismo atajo que para un bloque NAM, pone un modelo en el bucle del delay. El primer eco y cada repetición lo atraviesan, como una máquina de cinta o un circuito analógico; el sonido original nunca, y un delay omitido no suena ningún modelo. «Quitar el modelo de bucle del delay», en el menú Bloque, lo quita.
- Empuje y nivel del modelo de bucle: cuánto empujan los ecos el modelo, y luego su nivel tras él. El modelo devuelve los ecos al nivel de lo que entra, seguido mientras suena: nunca suenan más fuerte que su guitarra.

Con un modelo de bucle, el tiempo más corto es un bloque de audio.

### Reverberación

- Preajuste: ajusta a la vez el tipo, el decaimiento, la amortiguación, la mezcla y la anchura para un sonido conocido, como Sala pequeña o Muelle surf; cambiar uno de ellos lo vuelve Personalizado.
- Tipo: Digital, Sala, Placa, Muelle o Sala de conciertos.
- Decaimiento: la duración de la reverberación.
- Amortiguación de agudos: cuanto más fuerte es, más oscura suena la reverberación.
- Mezcla: el equilibrio entre el sonido original y la reverberación.
- Anchura: la extensión de la reverberación a la izquierda y a la derecha; el sonido original no se mueve.

### Modulación

Ctrl+Mayús+M agrega una. Su tipo elige el efecto; los ajustes que no usa quedan no disponibles y conservan su valor. Los dos chorus, el flanger y el vibrato imitan una línea de retardo analógica, con su compansor, su ancho de banda limitado y su soplido; el phaser imita una cadena de etapas pasa todo; los trémolos imitan una lámpara y una fotorresistencia (óptico), una etapa de potencia cuya polarización oscila (polarización), o un divisor cuyos graves y agudos oscilan uno contra otro (armónico). Los dos chorus suenan siempre en estéreo.

- Preajuste: Chorus lento, Phaser lento o Trémolo de amplificador ajustan a la vez el tipo y todos los ajustes salvo la anchura; cambiar uno de ellos lo vuelve Personalizado.
- Tipo: Chorus, Chorus de tres voces, Flanger, Phaser, Vibrato, Trémolo óptico, Trémolo de polarización o Trémolo armónico.
- Velocidad: la velocidad del barrido del efecto, en hercios.
- Profundidad: la amplitud del barrido; en 0 se queda quieto.
- Mezcla, para los dos chorus, el flanger y el phaser: el equilibrio entre el sonido original y el del efecto.
- Realimentación, para el flanger y el phaser: cuánto del sonido del efecto vuelve a entrar en él; por debajo de 0 vuelve invertido.
- Manual, para el flanger: su retardo en el centro del barrido.
- Etapas, para el phaser: 4, 6, 8 o 12.
- Anchura, para los dos chorus: la separación entre las voces a la izquierda y a la derecha.
- Edad: el desgaste del circuito, más oscuro, más ruidoso y más inestable cuanto más sube; en 0 está limpio.
- Drive: con cuánta fuerza el sonido lleva el circuito a saturar, a un nivel parecido.
- Compansor, para los dos chorus, el flanger y el vibrato: cuánto comprime el circuito el sonido antes de su retardo y lo expande después, para que el efecto respire con la interpretación.

### Compresor

El Tipo elige entre un compresor Pedal, con pocos ajustes sencillos, y un compresor Estudio. Cada tipo conserva sus valores cuando usted pasa al otro.

- Preajuste: ajusta a la vez el tipo y sus ajustes. Suave, Sustain, Squash, Limitador y Bajo estable son del tipo Estudio y no tocan su mezcla; Rítmica uniforme y Sustain largo son del tipo Pedal. El otro tipo recupera sus valores predeterminados. Cambiar uno de estos ajustes, o el tipo, lo vuelve Personalizado.

En Pedal:

- Sustain: cuánto iguala el compresor el nivel y sostiene las notas.
- Ataque: Rápido atrapa el inicio de cada nota; Lento deja pasar el ataque de la púa.
- Mezcla: el equilibrio entre el sonido original y el sonido comprimido.
- Nivel: el nivel de salida, para compensar lo que la compresión quita.

En Estudio:

- Umbral: el nivel por encima del cual el compresor baja el sonido.
- Ratio: la fuerza de la reducción; en 4, 4 dB por encima del umbral salen como 1 dB.
- Ataque: la rapidez con la que reacciona el compresor.
- Liberación: la rapidez con la que suelta.
- Ganancia de salida: el nivel después de la compresión.
- Mezcla: el equilibrio entre el sonido original y el sonido comprimido.

### Puerta de ruido

- Preajuste: Puerta de ruido suave o Puerta de ruido firme ajustan a la vez el umbral, la liberación, el mantenimiento y el rango; cambiar uno de ellos lo vuelve Personalizado.
- Umbral: el nivel que la señal debe alcanzar para que la puerta se abra; por debajo, se cierra y silencia el ruido.
- Liberación: la rapidez con la que se cierra la puerta.
- Mantenimiento: cuánto tiempo la puerta sigue abierta, para no cortar el final de las notas.
- Rango: cuánto baja el sonido la puerta cuando está cerrada.

### Convolución

- Nivel: el nivel de la respuesta al impulso sola.
- Mezcla: el equilibrio entre el sonido original y la respuesta.

### Ecualizador

Seis bandas, todas planas al principio: un ecualizador plano no cambia el sonido. La primera es el estante grave, que realza o atenúa todo lo que está por debajo de su frecuencia; la última es el estante agudo, todo lo que está por encima de la suya; las cuatro bandas entre ellos, lo que está alrededor de la suya. Los ajustes de una banda o de un estante llevan su frecuencia actual: «Ganancia, banda 850 Hz», «Ganancia, estante grave 120 Hz».

- Preajuste: Más presencia, Graves más firmes o Medios para solo ajustan a la vez todas las bandas; cambiar una de ellas lo vuelve Personalizado.
- Frecuencia, estante grave, banda 2 a 5 y estante agudo: de 20 a 20000 Hz.
- Ganancia: de -15 a +15 dB; a 0 dB, la banda o el estante no actúa.
- Anchura, para las cuatro bandas centrales: bajo, la banda es ancha y suave; alto, estrecha.

### Ensanchador estéreo

Ensancha un sonido mono: lo que está por encima de su frecuencia de separación llega un poco más tarde a la derecha, con un retardo que varía lentamente, y los graves se quedan en el centro. Suele ir al final de la cadena. Un sonido que ya es estéreo conserva sus dos lados.

- Preajuste: Ensanche ligero o Ensanche para auriculares ajustan a la vez la anchura y la frecuencia de separación; cambiar una de ellas lo vuelve Personalizado.
- Anchura: de 0 a 100 %; a 0 %, el sonido pasa tal como llegó.
- Frecuencia de separación: de 32,5 a 520 Hz; por debajo, el sonido se queda en el centro.

### Pitch shifter

Transpone el sonido hasta dos octavas, hacia abajo o hacia arriba. Suele ir al principio de la cadena. Retrasa el sonido, como un armonizador y, mucho menos, un bloque NAM con el sobremuestreo de los modelos NAM activado: su software de música conoce su retardo y lo compensa, y una sección paralela lo espera.

- Preajuste: ajusta a la vez la transposición, la ventana de análisis y la mezcla para un intervalo conocido, como Octava abajo o Duplicación a la quinta; cambiar uno de ellos lo vuelve Personalizado. Una transposición suena sola; una duplicación conserva la guitarra y añade su intervalo a cada nota, por encima de ella salvo la Duplicación a la octava grave, que añade la octava por debajo como un pedal de octava: un intervalo fijo que no sigue la tonalidad, de modo que una tercera solo es correcta en algunas notas de una escala.
- Transposición: de -24 a 24 semitonos; Arriba y Abajo cambian un semitono, Re Pág y Av Pág una octava, y se puede escribir un valor decimal.
- Ventana de análisis: 20, 30, 40 o 60 ms; más larga, sigue mejor las notas graves y retrasa más el sonido.
- Mezcla: el equilibrio entre el sonido original y el transpuesto.
- Alinear el ataque para la reproducción: desmarcada, la nota llega bajo los dedos lo antes posible; marcada, cae a tiempo cuando usted vuelve a escuchar una toma, pero llega más tarde al tocar. Un programa de música suele grabar la guitarra sin procesar y vuelve a pasar la toma por el plugin en cada reproducción, adelantando la pista el retardo que el bloque declara: una nota que llegara antes de ese retardo quedaría entonces adelantada respecto a las demás pistas. La casilla empieza marcada en el plugin y desmarcada en la pestaña local, donde nada compensa el retardo. En cuanto usted la cambia, su elección se guarda con la cadena y la sigue a todas partes.

### Armonizador

Añade a lo que toca una segunda voz, a un intervalo que sigue la tonalidad de la canción: en mi menor, la tercera por encima de mi es sol, tres semitonos más arriba, la de fa sostenido es la, también tres semitonos, pero la de sol es si, cuatro semitonos más arriba. Retrasa el sonido tanto como un pitch shifter nuevo; su software de música conoce su retardo y lo compensa, y una sección paralela lo espera.

- Preajuste: ajusta a la vez el intervalo, la dirección y la mezcla, como Tercera por encima para guitarras gemelas o Quinta por encima para un power chord; cambiar uno de ellos lo vuelve Personalizado. Tercera discreta por encima mantiene la voz detrás de la guitarra. La tónica y la escala siguen siendo las de la canción.
- Tónica: la nota que da nombre a la tonalidad, mi al principio.
- Escala: Mayor, Menor natural, Dórica o Menor armónica, menor natural al principio.
- Intervalo: Tercera, Cuarta, Quinta o Sexta, contadas en notas de la escala.
- Dirección: la voz Por encima o Por debajo de la nota tocada.
- Mezcla: el equilibrio entre el sonido original y la voz añadida. Al 100 % solo se oye la voz.
- Nota más grave: por debajo, una nota no recibe voz y el sonido original suena solo, de modo que un riff en las cuerdas graves queda sin armonía; al 100 % de mezcla no se oye nada. Sol sostenido 1 al principio, la más grave que reconoce con el diapasón a 440 Hz: cada nota recibe una voz.
- Intervalos justos: marcada, la voz toma la relación pura de su intervalo, 5/4 para una tercera mayor, 3/2 para una quinta, y se funde con la nota tocada sin batimientos; desmarcada al principio, toma los intervalos de una guitarra afinada.
- Diapasón del La 4: la frecuencia del la al que está afinada su guitarra, de 392 a 494 Hz, 440 Hz al principio. Ajústelo a su afinación, 432 o 415 Hz por ejemplo, y el armonizador reconoce sus notas.
- Deslizamiento: de 0 a 1000 ms, el tiempo que tarda la voz en deslizarse de una nota a la siguiente; en 0, el valor inicial, salta de golpe. Una nota tocada tras un silencio empieza en su propia voz.
- Tono de la voz: de -12 a 12 dB, oscurece la voz por debajo de 0, el valor inicial, y la aclara por encima, bajando o subiendo sus agudos; la guitarra no cambia.
- Corregir los formantes: marcada, la voz conserva el timbre de la guitarra en lugar de volverse más delgada al subir o más apagada al bajar; desmarcada al inicio.
- Detectar en el sonido limpio: marcada, el armonizador reconoce la nota en la guitarra tal como entra en la cadena, antes de cualquier bloque, y sigue transponiendo el sonido que le llega; detrás de una distorsión, la nota se reconoce tan rápido como sin ella. Un bloque anterior que retrasa el sonido, como un pitch shifter, no desplaza la nota reconocida; también en una vía paralela la nota es la de la entrada de la cadena. Desmarcada al inicio.

«Ajustar la tónica tocando una nota», en el menú Bloque, da al armonizador seleccionado la tónica de la nota que toca, en lugar de elegirla en la lista: toque una nota y déjela sonar, el armonizador anuncia la tónica elegida. Ctrl+Z devuelve la anterior; Escape detiene la escucha sin cambiar nada. Si no se reconoce ninguna nota en diez segundos, nada cambia. El comando necesita que el sonido esté en marcha, y no está disponible en un armonizador omitido, durante el silencio de emergencia ni mientras se prueba un archivo.

Sigue una sola nota a la vez: un acorde no tiene voz, o tiene una equivocada. La voz llega un instante después del ataque, el tiempo de reconocer la nota, algo más tarde en las notas graves. Reconoce las notas por encima de 50 Hz: con el diapasón a 440 Hz, la más grave es el sol sostenido 1, a 52 Hz, muy por debajo del mi grave de una guitarra; más abajo, y mientras no se reconozca ninguna nota, solo suena el original, y con la mezcla al 100 % no se oye nada. Una nota ajena a la escala toma el intervalo de la nota de la escala que está justo por debajo.

## Tocar en paralelo

Una sección paralela reparte el sonido entre varias vías, que suenan al mismo tiempo. Sus vías están en el segundo nivel del árbol, y sus bloques en el tercero.

Ctrl+Mayús+B abre el diálogo «Agregar un bloque en paralelo». Sobre un bloque del primer nivel, crea una sección «Paralelo» de dos vías: el bloque original en la primera, el nuevo en la segunda. Sobre una vía o un bloque de una vía, agrega una vía después de esta; sobre una sección, una última vía. Una sección tiene ocho vías como máximo, y una vía no contiene ninguna sección.

Ctrl+D, Comando+D en un Mac, duplica en paralelo: la copia del bloque seleccionado va a una nueva vía junto a la suya, y toma el foco. Sobre un bloque del primer nivel, el bloque y su copia forman una sección «Paralelo», cada uno en su vía. Sobre una vía, la copia es la vía entera, con sus bloques y sus ajustes. Una sección no se duplica en paralelo: cópiela y luego péguela. Ctrl+Z lo deshace todo en un paso.

Alt+Izquierda y Alt+Derecha pasan un bloque al final de la vía anterior o siguiente. Una vía vaciada desaparece. Una sección reducida a una vía devuelve sus bloques a la cadena, si ni la sección ni esa vía están omitidas o ajustadas. Todo esto se deshace en un paso.

Los ajustes de una vía:

- Volumen de la vía: su nivel en la mezcla de la sección.
- Panorama: en el centro, los dos lados suenan a pleno volumen; hacia un lado, el otro baja, hasta el silencio al 100 %. Desde la cadena, Ctrl+Mayús+Izquierda y Ctrl+Mayús+Derecha lo desplazan, Ctrl+Mayús+Inicio lo devuelve al centro.
- Invertir la polaridad: invierte la forma de onda de la vía.
- Silenciar esta vía: la hace callar sin quitarla.
- Escuchar solo esta vía: hace callar las demás vías de la sección.
- Retardo de la vía: desplaza su sonido respecto a las demás vías.

El ajuste de la sección, «Compensar las diferencias de retardo y de polaridad», marcado al principio, retrasa las vías más rápidas y endereza las invertidas, según la medición de sus modelos, para que no se anulen entre sí. Un modelo cuyo retardo o polaridad no está claro se deja tal cual. «Invertir la polaridad» de una vía se suma a esta corrección.

Ctrl+Mayús+L da el mismo nivel a las vías de una sección: Namplivi dice «Toque», escucha unos segundos, luego ajusta el volumen de cada vía para llevarlas todas a su nivel medio y dice los volúmenes. Las vías silenciadas u omitidas quedan como están. El comando actúa sobre la sección que contiene la selección; en una vía, Tab llega primero a su botón, «Igualar las vías». El sonido debe estar en marcha. Esc detiene la escucha y Ctrl+Z deshace el resultado en un paso.

## El afinador

Ctrl+T, Comando+T en un Mac, abre el afinador en un diálogo; el afinador funciona hasta que se cierra el diálogo, y el audio se inicia si estaba detenido. El afinador siempre escucha la guitarra antes de la cadena. También oye un bajo, hasta el si grave de uno de cinco cuerdas. De forma predeterminada oye solo el tono de referencia, sin su guitarra.

Toque una cuerda. El afinador dice la nota más cercana y la toca mientras la cuerda suena: es el tono de referencia. Gire la clavija hasta que su cuerda suene como él. Cuanto más se acerque, más rico es el sonido: una nota una octava más arriba entra cuando está cerca, y luego una segunda, dos octavas más arriba, cuando la cuerda está afinada. Cuando oiga las tres, la cuerda está afinada.

Esta explicación se abre sola la primera vez que abre el afinador. F1 pulsado dos veces en su diálogo la vuelve a abrir.

El diálogo contiene:

- Nota oída: la nota y cuánto se aleja la guitarra de ella, por ejemplo «La 2, 4 cents por encima»;
- Decir la nota: la dice en el acto;
- Decir las notas, marcada al principio: cada nota que toca se dice una vez estabilizada su altura, y luego su desviación cuando cambia;
- Decir la desviación, marcada al principio: desmarcada, solo se dice el nombre de la nota;
- Lo que se oye: solo el tono de referencia (al principio), el tono de referencia y la guitarra sin efectos, o el tono de referencia y la cadena;
- la forma de onda del tono de referencia: cuadrada, diente de sierra (al principio), senoidal o triangular;
- el diapasón del La 4, de 400 a 480 Hz, 440 Hz al principio;
- el umbral de afinación, de 1 a 10 cents, 3 al principio;
- la duración de nota, de 50 a 500 ms, 100 al principio: cuánto debe mantenerse una nota nueva antes de que el afinador la tome;
- los volúmenes del tono de referencia, de su nota base y de sus dos octavas.

Cada ajuste se aplica en el acto y se conserva para la próxima vez. Para ajustar la octavación, afine la cuerda al aire y luego tóquela en el traste 12: la desviación indica hacia dónde mover la selleta.

## Guardar y abrir una cadena

Ctrl+S guarda la cadena; la primera vez, Namplivi pregunta dónde. Ctrl+Mayús+S la guarda en otro archivo. Ctrl+O abre una cadena guardada. Ctrl+N vacía la cadena. Los archivos de cadena llevan la extensión `.namplivi` y van por defecto a `Documents\Namplivi\Chains`, en Mac a `~/Documents/Namplivi/Chains`.

Namplivi incluye cadenas de ejemplo como punto de partida, en la subcarpeta `examples` de la carpeta de cadenas. Usan los modelos de ejemplo. Namplivi las repone en cada inicio y nunca guarda nada en esa subcarpeta: Ctrl+S sobre un ejemplo, o la pregunta sobre sus cambios, pregunta dónde guardar su versión, entre sus cadenas.

Ctrl+O abre el selector de cadenas, con el foco en la lista. Se recorre como el explorador de modelos: carpeta, búsqueda, árbol, lista, detalles. Los detalles de la cadena seleccionada dan sus bloques en orden, con las vías de las secciones paralelas, los modelos y respuestas al impulso que usa, los que no se encuentran y la fecha de modificación del archivo. La búsqueda también mira en estos detalles: el nombre de un modelo encuentra las cadenas que lo usan. Entrar abre la cadena seleccionada, Esc deja la suya como está. Un archivo dañado aparece en la lista con el motivo; no se abre. «Abrir un archivo…» pasa por el diálogo del sistema. La casilla «Preescucha», sin marcar al principio, hace oír la cadena seleccionada en lugar de la suya en cuanto las flechas se detienen en ella; Esc devuelve la suya. Una cadena que no puede sonar dice por qué en sus detalles.

Archivo, Proyectos recientes muestra las nueve últimas cadenas abiertas o guardadas, la más reciente primero; una cifra abre una de ellas. Archivo, Proyecto siguiente y Proyecto anterior recorren las cadenas de la carpeta de la cadena abierta, por orden alfabético, y se detienen en los extremos.

El archivo guarda la cadena, sus nombres y sus ajustes, y una copia de sus modelos y de sus respuestas al impulso: se abre en cualquier equipo, aunque mueva o borre esos archivos. Si al guardar no se encuentra un modelo o una respuesta al impulso, Namplivi guarda el resto y nombra lo que falta; entra en el siguiente guardado si ha vuelto. El archivo no guarda la configuración de audio, que pertenece al equipo. Cuando un guardado cambia el archivo, la versión anterior pasa a ser un archivo `.bak`. Si no queda nada de la cadena guardada, Ctrl+S pregunta dónde guardar, para no reemplazarla.

Al abrir una cadena, un archivo que sigue en su sitio suena desde allí; si no, Namplivi pone la copia de la cadena en una carpeta propia. Si la cadena no tiene copia, Namplivi busca el archivo junto a ella y después en su carpeta de modelos o de respuestas al impulso, aunque tenga otro nombre. Nombra lo que no encuentra, con los bloques afectados; el resto de la cadena se abre. Si un modelo no declara su frecuencia de muestreo, Namplivi pide su consentimiento, aunque el autor de la cadena haya dado el suyo; sin él, la cadena no se abre.

Un archivo dañado se rechaza, y la cadena abierta no cambia. Las versiones anteriores de Namplivi no abren las cadenas que guarda esta; esta abre las de ellas.

Antes de Ctrl+N, Ctrl+O o del cierre de Namplivi, si la cadena tiene cambios sin guardar, Namplivi pregunta si hay que guardarlos. En la pestaña de una pista, Ctrl+N y Ctrl+O no preguntan nada: Ctrl+Z deshace. Durante una actualización, Namplivi no pregunta nada: aparta los cambios y los devuelve en el siguiente inicio.

Al iniciarse, Namplivi vuelve a abrir la cadena que tenía abierta al cerrarlo. Si el sonido estaba en marcha, vuelve a empezar solo; detenido con F5, sigue detenido; bajo el silencio de emergencia, vuelve silenciado. Tras un cierre inesperado, Namplivi restaura su cadena con los cambios sin guardar, y lo dice; el sonido espera entonces a F5. Si no hay ninguna cadena que volver a abrir, abre la cadena de ejemplo Queen of Clean, como la primera vez.

## Los preajustes de bloque

Un preajuste guarda el sonido de un bloque: sus ajustes, y su modelo o su respuesta al impulso. En el menú Bloque, «Guardar el bloque como preajuste…» abre el diálogo de guardar del sistema, en la carpeta del tipo del bloque y con el nombre del bloque: cámbielos como quiera; pregunta antes de reemplazar un archivo. «Cargar un preajuste…» (Ctrl+P) abre el mismo explorador que los modelos NAM, en los preajustes del tipo del bloque seleccionado y, después, en la última carpeta de la que se cargó un preajuste. Los detalles dan el tipo de bloque de cada preajuste, y el modelo o la respuesta al impulso que carga; Preescucha permite oírlo en la cadena. El preajuste elegido reemplaza los ajustes del bloque, que conserva su nombre y sigue activo u omitido. Un preajuste de otro tipo de bloque se rechaza. «Añadir desde un preajuste…» (Ctrl+Mayús+A) abre el explorador en la carpeta de preajustes, cuyas subcarpetas son los tipos de bloque, y añade el que elija como nuevo bloque activo, con su nombre, donde Ctrl+B añadiría un bloque. Ctrl+Z deshace una carga o una adición en un paso.

Un preajuste no contiene su modelo ni su respuesta al impulso, solo dónde están y su huella. Si uno de ellos se ha movido o ha cambiado, el resto del preajuste se aplica, y Namplivi dice qué archivo se ha descartado.

Namplivi incluye sus propios preajustes. Los de los efectos están en la lista Preajuste de cada bloque, el primero de sus ajustes; guardar un bloque como preajuste conserva el que tiene elegido.

Los preajustes van a `Documents\Namplivi\Presets` (`~/Documents/Namplivi/Presets` en Mac), una carpeta por tipo de bloque. En el menú Archivo, Abrir una carpeta, «Abrir la carpeta de preajustes» la abre, para cambiar el nombre de los preajustes, eliminarlos o copiarlos.

## TONE3000

TONE3000 es un sitio gratuito de modelos y de respuestas al impulso. Pide una cuenta, gratuita también. Ctrl+Mayús+T abre la ventana TONE3000 de Namplivi.

### Iniciar sesión

«Iniciar sesión en TONE3000» abre su navegador; una vez iniciada la sesión, le devuelve a Namplivi. Si esto no funciona, «Iniciar sesión con un código» muestra un código que hay que escribir en la página de inicio de sesión de TONE3000: «Copiar el código» lo copia, «Abrir la página de inicio de sesión» lo copia y abre la página, con el código ya rellenado. Namplivi guarda la sesión en el Administrador de credenciales de Windows, o en Mac en su llavero de inicio de sesión. TONE3000, Cerrar sesión en TONE3000 la olvida.

### Buscar

- Pestañas, una lista cada una: Búsqueda, Favoritos, Tendencias, Novedades, Mis descargas en TONE3000 o Mis sonidos, los que usted publicó allí. Izquierda y Derecha en las pestañas, o Ctrl+Tab y Ctrl+Mayús+Tab desde cualquier lugar de la ventana, pasan de una a otra.
- Tipo: Modelos NAM, Respuestas al impulso o Todo.
- Equipo: casillas para Todo, que marca o desmarca todas las demás, Amplificador y pantalla, Cabezal, Pantalla, Pedal, Equipo de estudio, Espacio acústico, Experimental. Espacio marca, Entrar vuelve a cargar la lista. Ninguna casilla marcada equivale a todas.
- Arquitectura: A2, A1 o Personalizada.
- Filtrar, en Búsqueda, Favoritos, Mis descargas en TONE3000 y Mis sonidos: unas palabras, y luego Entrar.
- Ordenar por, solo en Búsqueda: Relevancia, Tendencia, Más recientes o Más descargados.
- Solo creadores verificados: los sonidos de los creadores que TONE3000 verificó.
- Solo modelos calibrados, en una búsqueda de modelos: los sonidos con un modelo que indica el nivel al que se capturó.

La lista «Sonidos» da los resultados, y la «Ficha del sonido» los detalles del sonido seleccionado: creador, marcas, etiquetas, licencia, número de modelos, descripción. «Abrir la página del sonido en TONE3000» abre su página en el navegador. Ctrl+D agrega el sonido a sus favoritos o lo quita de ellos.

### Descargar

Desde la lista, el botón después de la ficha del sonido descarga el sonido seleccionado sin abrirlo. «Descargar» toma todo el sonido, «Descargar los modelos que faltan» solo lo que no está en su disco, y «Descargar de nuevo» lo reemplaza todo, si usted lo acepta.

Entrar abre un sonido. Marque con Espacio los modelos que quiera y luego elija el botón de descarga, que dice lo que va a tomar. Un modelo ya descargado lleva la mención «ya descargado». Un modelo ya descargado solo se reemplaza si usted lo acepta. Esc cancela una descarga en curso, luego vuelve atrás, luego cierra la ventana.

Los modelos van a su carpeta de modelos, las respuestas al impulso a su carpeta de respuestas al impulso, cada sonido en su propia carpeta llamada «Creador - Título».

### Escuchar y cargar

«Escuchar» reproduce el sonido seleccionado en lugar del bloque seleccionado de su cadena. La cadena no cambia y nada queda en su disco. El botón pasa a ser «Dejar de escuchar»; elegir otro sonido o cerrar la ventana también lo detiene.

«Cargar en el bloque seleccionado» y «Añadir como bloque nuevo» ponen el sonido en su cadena, descargándolo antes si no está en su disco, y luego cierran la ventana. Desde la lista, estos tres botones toman el primer modelo de la arquitectura elegida; en un sonido abierto, el modelo en el que está.

### Eliminar una descarga

En Mis descargas en TONE3000, Supr, o el menú contextual, envía los archivos del sonido seleccionado a la Papelera. Si su cadena todavía los usa, Namplivi pregunta antes y nombra los bloques: pierden su archivo, y un bloque de convolución se elimina. El sonido permanece en esta lista, que es la de su cuenta.

## El plugin en un programa de música

En Windows, el instalador pone el plugin VST3 en la carpeta VST3 de Windows. En Mac, la aplicación instala el plugin VST3 en su carpeta VST3 cada vez que se inicia, si falta o difiere del suyo, y lleva una Audio Unit versión 3, que macOS encuentra en ella: Logic y GarageBand solo cargan la Audio Unit. Agregue el efecto Namplivi en una pista de su programa de música.

La ventana del plugin tiene un botón «Editar en Namplivi». Inicia la aplicación si no está abierta, y le abre una pestaña para esa pista. La pestaña lleva el nombre de la pista, seguido del nombre del programa de música si este lo da; si el programa no nombra la pista, se llama «Instancia 1», «Instancia 2». En esta pestaña, usted construye la cadena como en la pestaña local.

Ctrl+Tab y Ctrl+Mayús+Tab pasan de una pestaña a otra, Ctrl+1 a Ctrl+9 van a una pestaña por su posición. Ctrl+F4 cierra la pestaña de una pista; la pestaña local no se cierra.

La pestaña de una pista tiene un ajuste «Modo de entrada», entre los ajustes globales: Promedio de ambos canales, Solo izquierdo, Solo derecho o Mono dual.

El programa de música inicia el audio y gestiona los dispositivos: F5 no sirve en esta pestaña, y F4 solo ajusta en ella el nivel de entrada máximo de su interfaz y el sobremuestreo de los modelos NAM. Puede automatizar dos ajustes del plugin, Ganancia de entrada y Volumen de salida. La cadena se guarda con el proyecto del programa de música; en esta pestaña, Ctrl+S guarda una copia en un archivo.

En la pestaña de una pista, Ctrl+T abre el mismo afinador, que funciona en el plugin: escucha la entrada de la pista y toca su tono de referencia en la pista. Se detiene cuando se cierra el diálogo o termina el vínculo con la aplicación, y no toca ningún tono de referencia en una exportación sin conexión.

Una instancia que no está vinculada a ninguna aplicación no tiene silencio de emergencia: use entonces los comandos de su programa de música.

Cuando su salida supera el nivel máximo, el plugin no recorta el sonido: baje la pista en su programa de música y el sonido queda intacto. Si la instancia no está vinculada a ninguna aplicación, el plugin dice mediante su lector de pantalla en cuánto se supera, y solo lo repite si el exceso empeora al menos 1 dB; su ventana lo conserva en el campo «Errores». Opciones, Anunciar las saturaciones, en Namplivi, silencia también este anuncio, de inmediato en las instancias ya abiertas. En Mac, macOS pregunta una vez si Namplivi puede controlar VoiceOver: la Audio Unit lo necesita para hablar. El plugin VST3 habla en nombre de su programa de música: detrás de otra aplicación, solo lo oye si ese programa tiene este permiso.

La aplicación y el plugin deben ser de la misma versión. En Windows, el instalador instala los dos juntos y le pide que cierre su programa de música si está usando el plugin; en Mac, la aplicación actualiza sus plugins al iniciarse.

## Los ajustes de la aplicación

### Audio

F4 abre la configuración de audio:

- Controlador ASIO, y el botón «Panel del controlador…» que abre los ajustes del controlador;
- Nivel de entrada máximo en dBu, opcional: véase más abajo;
- Frecuencia de muestreo en hercios; la cadena funciona siempre a 48 kHz y Namplivi convierte las demás frecuencias;
- Período solicitado en muestras;
- Canal de entrada;
- Dispositivo de salida: las salidas del controlador ASIO, o un dispositivo de Windows, que añade latencia;
- Canal de salida izquierdo y Canal de salida derecho;
- el botón «Sonido de prueba», que reproduce un sonido corto a la izquierda y luego a la derecha, con las opciones mostradas, aplicadas o no;
- Sobremuestreo de los modelos NAM: véase más abajo;
- los botones «Actualizar dispositivos», «Aplicar» y «Cancelar».

Namplivi conserva esta configuración para los próximos inicios. Si el controlador desaparece, por ejemplo cuando se desconecta la interfaz, Namplivi lo vuelve a abrir por sí mismo cuando regresa. También recuerda la frecuencia de muestreo, el período y los canales usados la última vez con cada dispositivo, y los restablece cuando vuelve a elegirlo.

El nivel de entrada máximo permite atacar un modelo NAM como cuando fue capturado. La ficha técnica de su interfaz lo da para la entrada de instrumento, normalmente con la ganancia al mínimo; solo vale para esa posición del control de ganancia. Namplivi ajusta entonces el nivel delante de cada modelo que declara el suyo; cuando varios bloques NAM se suceden, solo se ajusta así el primero, salvo si el anterior transmite su nivel real. Lo hace un bloque NAM seguido de otro, tanto en modo Sin normalizar como en modo Normalizado, si su modelo declara su nivel de salida y el modelo siguiente su nivel de entrada: entonces suena a ese nivel real en lugar del de su modo, y el modelo siguiente se ataca como en la realidad. Si no, un bloque en modo Sin normalizar suena al nivel con el que se grabó. El último bloque NAM conserva su modo. Este nivel se recuerda para cada interfaz, y las instancias del plugin también lo usan. Si no lo conoce, deje el campo vacío y ajuste su nivel con el control de ganancia de su interfaz.

El sobremuestreo de los modelos NAM los calcula a 2, 4 u 8 veces la frecuencia de la cadena. Una distorsión fuerte crea frecuencias muy agudas que la frecuencia normal no puede contener: vuelven más abajo, como notas falsas. Cuanto mayor es el número, menos quedan, pero el procesador trabaja aproximadamente esas mismas veces más para cada bloque NAM; si el sonido crepita, elija un número menor. Los modelos de tipo LSTM se quedan en la frecuencia normal. Las instancias del plugin también usan este ajuste. Al principio está en «No».

Ctrl+I abre la ventana «Estado del audio y del modelo»: el controlador, la frecuencia y el período efectivos, la latencia total, el pico de la entrada, el de la salida por debajo o por encima de la saturación, la carga, la de cada bloque de mayor a menor, los errores y el modelo del bloque seleccionado. Esc la cierra.

Ctrl+L abre el Medidor numérico NAM del bloque NAM seleccionado. «Medir dos segundos» mide los niveles en la entrada de Namplivi, en la entrada del modelo y en la salida del bloque. En la pestaña local, el audio debe estar iniciado; en la pestaña de una pista, su programa de música debe estar reproduciendo.

### Idioma

Namplivi habla alemán, español, francés, inglés, italiano, japonés y portugués de Brasil. En Windows, toma el idioma de Windows, o el inglés si Windows habla otro. En Mac, toma el primero de los idiomas preferidos configurados en macOS que habla, o el inglés si no habla ninguno. El submenú Opciones, Idioma lo cambia al instante, y Namplivi recuerda su elección.

### Carpetas

Namplivi guarda sus archivos en la carpeta Namplivi de sus documentos: las cadenas en `Documents\Namplivi\Chains`, los modelos en `Documents\Namplivi\Models`, las respuestas al impulso en `Documents\Namplivi\Impulse responses` y los preajustes de bloque en `Documents\Namplivi\Presets`; en Mac, en las mismas carpetas bajo `~/Documents/Namplivi`. Las descargas de TONE3000 también van ahí. Para archivos guardados en otro lugar, elija otra carpeta en el explorador de Namplivi que los carga: la próxima vez se abrirá en ella. El submenú Archivo, Abrir una carpeta abre, en el Explorador o el Finder, la carpeta Namplivi, y luego las carpetas de cadenas, modelos, respuestas al impulso y preajustes; una carpeta que falta se crea primero.

### Actualizaciones

Al iniciarse, Namplivi busca una versión más reciente y se la propone si encuentra una. Ayuda, Buscar actualizaciones… hace la misma búsqueda en cualquier momento. Si usted acepta, Namplivi descarga la versión, verifica su firma, se cierra, la instala y se reinicia.

### Informar de un problema

Informe de un problema en las [Issues](https://github.com/thyhellcat/namplivi/issues) de Namplivi. Adjunte el archivo `namplivi.log`: Ayuda, Abrir la carpeta del registro abre su carpeta, con el archivo seleccionado. Antes de reproducir el problema, marque Ayuda, Registro detallado: el archivo dirá más.

## Namplivi en Mac

Namplivi también funciona en macOS 11 o posterior, en un Mac con procesador Apple Silicon. Los Mac con procesador Intel no son compatibles. El sonido pasa por Core Audio y la voz por VoiceOver.

En el resto de este manual, las teclas son las de Windows. En Mac, Comando sustituye a Ctrl y Opción sustituye a Alt; cuando Comando tomaría un atajo de macOS, Namplivi usa la tecla Control. El capítulo siguiente da las teclas del Mac.

### La configuración de audio en Mac

«Ajustes…», en el menú Namplivi, abre la configuración de audio, igual que <!-- settings-chord-mac --> y F4:

- Dispositivo de entrada: por el que entra la guitarra, por ejemplo su interfaz de audio. La lista solo muestra los dispositivos que graban;
- Nivel de entrada máximo en dBu, opcional, como en Windows;
- Dispositivo de salida: al que va el sonido. Elegir la entrada pone aquí el mismo dispositivo cuando reproduce; después puede elegir otro;
- Frecuencia de muestreo en hercios y Período solicitado en muestras, como en Windows;
- Canal de entrada, entre los canales del dispositivo de entrada;
- Canal de salida izquierdo y Canal de salida derecho, entre los canales del dispositivo de salida;
- el botón «Sonido de prueba», que reproduce un sonido corto a la izquierda y luego a la derecha, con las opciones mostradas, aplicadas o no;
- Sobremuestreo de los modelos NAM, como en Windows;
- los botones «Actualizar dispositivos», «Aplicar» y «Cancelar».

Un dispositivo de salida distinto del de entrada añade latencia; Namplivi mantiene los dos sincronizados. Una sola interfaz para la entrada y la salida da la latencia más corta.

La primera vez que Namplivi abre un dispositivo de entrada, macOS pide acceso al micrófono. Permítalo: sin este acceso, el sonido de la guitarra no entra. Si lo rechazó, el sonido no se inicia: Namplivi dice por qué y «Abrir ajustes» abre la página de privacidad de Ajustes del Sistema. Autorice allí a Namplivi; es posible que macOS proponga entonces salir de Namplivi, lo que no es necesario. Después, vuelva a iniciar el sonido.

Si la entrada es el micrófono del Mac y la salida sus propios altavoces, Namplivi pregunta antes de iniciar el sonido, porque es probable un acople fuerte. Con auriculares en la toma del Mac, o con una interfaz de audio, no pregunta nada.

### Las teclas de función

Namplivi usa las teclas de función: F1 para la ayuda, F2 para cambiar el nombre, F4 para la configuración de audio, F5 para iniciar el sonido. En la mayoría de los teclados de Mac, estas teclas ajustan primero el brillo, el volumen o la reproducción. Mantenga pulsada la tecla Fn, o globo, al pulsar F1 para obtener F1.

Para no tener que mantener Fn, abra Ajustes del Sistema, Teclado, Atajos de teclado…, Teclas de función, y active «Usar teclas de función (F1, F2, etc.) como teclas de función estándar». Fn da entonces el brillo y el volumen.

## Los atajos en Mac

Las teclas del Mac, menú por menú:

<!-- shortcuts-mac -->

## Los atajos

<!-- shortcuts -->
