# NOVA Desktop — plan de implementación

Estado: compositor anidado experimental disponible. El escritorio completo y la sesión gráfica nativa todavía no existen.

## Prioridad del proyecto

El orden de trabajo acordado es **escritorio primero, instalador después**. La vista previa del instalador se conserva como código no destructivo, pero no se ampliará hasta que el escritorio y la sesión live estén suficientemente integrados.

## Objetivo

Construir una sesión Wayland propia en Rust, con shell y aplicaciones NOVA, sin depender de KDE Plasma ni GNOME. El desarrollo se realiza primero en modo anidado para iterar sin sustituir la sesión del sistema anfitrión. El backend DRM/KMS se incorpora cuando el comportamiento de ventanas, entrada y renderizado esté probado.

## Base técnica

- Smithay 0.7.1 fijado a la versión upstream.
- Backend inicial: Winit anidado.
- Backend objetivo: DRM/udev con libseat/logind.
- El compositor upstream Anvil es referencia técnica, no se distribuirá como si fuera un escritorio NOVA terminado.
- El renderizado actual usa Smithay Space y GLES; la prueba Xvfb omite el intercambio EGL final por una limitación del runner.

## Funciones del gestor de ventanas

1. Mapear y desmapear superficies xdg-shell.
2. Mantener una única ventana activa y sincronizar el estado Activated con los clientes.
3. Enfocar y elevar ventanas mediante clic.
4. Enviar solicitudes xdg_toplevel.close mediante Alt+F4.
5. Añadir movimiento, redimensionado, maximización y mosaico.
6. Incorporar escritorios virtuales y navegación por teclado.

## Shell NOVA

El primer shell propio deberá incluir:
- Fondo e identidad visual NOVA.
- Panel superior con reloj y estado de sesión.
- Lanzador de aplicaciones.
- Lista de ventanas/dock y controles básicos.
- Terminal y explorador de archivos.
- Notificaciones y ajustes rápidos.
- Integración con NOVA Doctor.

Se evaluará layer-shell para superficies del shell. Hasta tenerlo integrado, no se afirmará que existe un panel funcional.

## Secuencia de ingeniería

1. Mantener el compositor anidado como entorno seguro de desarrollo.
2. Validar con clientes Wayland reales el ciclo de vida, activación, foco y cierre de ventanas.
3. Implementar movimiento, redimensionado y atajos de ventanas; ampliar las pruebas de integración.
4. Crear el shell NOVA y sus componentes visuales.
5. Integrar aplicaciones esenciales y una sesión de usuario no privilegiada.
6. Implementar DRM/KMS, gestión de VT/sesión, enumeración de salidas e input nativo.
7. Iniciar el escritorio NOVA desde la ISO live y probarlo en VM y hardware AMD.

## Criterios de aceptación

- CI compila, formatea, analiza con Clippy y prueba el workspace con `--locked`.
- Un cliente Wayland crea un toplevel, recibe configure, presenta un búfer SHM y recibe entrada solo cuando tiene el foco.
- La activación se sincroniza entre ventanas; Alt+F4 genera una solicitud xdg de cierre.
- El shell dispone de panel, lanzador, lista de ventanas y navegación por teclado.
- La sesión nativa inicia sin escritorio anfitrión y recupera limpiamente de errores.
- La salida física se valida con registro de GPU, kernel, Mesa y pantalla.

HDR10, VRR/FreeSync, gestión avanzada del color y XWayland son objetivos posteriores. No se declararán compatibles hasta tener implementación y pruebas de extremo a extremo.

## Referencia upstream

Smithay 0.7.1 Anvil: https://github.com/Smithay/smithay/tree/v0.7.1/anvil
