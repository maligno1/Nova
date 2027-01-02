# NOVA Desktop — plan de implementación

Estado: compositor Wayland anidado experimental disponible y validado por CI. El escritorio completo y la sesión gráfica nativa todavía no existen.

## Prioridad del proyecto

El orden de trabajo acordado es **escritorio primero, instalador después**. La ISO live se conserva como plataforma de pruebas; que arranque no significa que el escritorio esté terminado.

## Base técnica

- Smithay 0.7.1 fijado a la versión upstream.
- Backend actual: Winit anidado con GLES.
- Backend objetivo: DRM/udev con libseat/logind.
- El compositor actual no es todavía una sesión nativa DRM/KMS.
- El renderizado actual usa Smithay Space; la prueba Xvfb omite el intercambio EGL final por una limitación del runner.

## Gestor de ventanas — estado validado por CI

- [x] Crear y mapear superficies xdg-shell con búferes SHM.
- [x] Mantener el estado Activated y el foco de teclado.
- [x] Elevar ventanas al hacer clic.
- [x] Solicitar cierre xdg con Alt+F4.
- [x] Mover ventanas con Alt+arrastrar.
- [x] Redimensionar desde bordes y esquinas.
- [x] Alt+Tab para recorrer ventanas.
- [x] Cuatro escritorios virtuales con Ctrl+Alt+F1..F4.
- [x] Recordar la última ventana enfocada por escritorio y usar fallback si ya no existe.
- [ ] Maximizar y mosaico.
- [ ] Pruebas de integración específicas de movimiento, resize y workspaces.
- [ ] Revisar límites min/max declarados por clientes y frecuencia de configure durante resize.

## Arquitectura del shell NOVA

Se adopta **wlr-layer-shell** como protocolo para panel, fondo y superficies del shell. Smithay 0.7.1 incluye `WlrLayerShellState`, `WlrLayerShellHandler`, `LayerSurface` y `delegate_layer_shell!`; el protocolo está disponible en la versión fijada. Esto es una decisión de arquitectura, no una afirmación de que ya exista un panel.

Estado de integración en el compositor anidado:
- [x] Exponer el global `zwlr_layer_shell_v1` junto con una salida lógica `NOVA-1`.
- [x] Registrar y retirar superficies layer-shell en el `LayerMap` de la salida.
- [x] Enviar el configure inicial después del primer commit y organizar las capas antes de calcular su geometría.
- [x] Renderizar mediante `Space::render_elements_for_output`, que incluye superficies layer-shell y respeta su orden respecto a las ventanas.
- [x] Enviar frame callbacks a las superficies layer-shell mapeadas.
- [x] Incluir las capas en el hit-testing del puntero, respetando su orden de apilado.
- [x] Permitir foco de teclado al pulsar superficies que declaran interactividad de teclado.
- [x] Verificar en el smoke test que el compositor anuncia `wl_output` y `zwlr_layer_shell_v1`.
- [ ] Prueba de integración que cree una superficie layer-shell real, reconozca configure y presente un búfer.
- [ ] Completar la política de foco exclusivo y los popups de layer-shell.
- [ ] Sincronizar el modo lógico con el tamaño/escala real de la ventana Winit.

Implementación restante:
1. Completar la interacción de superficies layer-shell (pointer, teclado y popups).
2. Añadir un cliente de prueba layer-shell y validar configure/ack/búfer en CI.
3. Implementar el cliente shell NOVA separado del compositor.
4. Añadir panel superior/reloj, fondo, lanzador y dock.
5. Probar foco, exclusión de zona, teclado y cierre/reinicio del shell.

El backend Winit actual no ofrece aún la arquitectura multi-output nativa. La primera integración usará una salida lógica de desarrollo; DRM/KMS y hotplug se abordarán después, sin fingir soporte multi-monitor.

## Componentes visuales previstos

- Fondo e identidad visual NOVA.
- Panel superior con reloj y estado de sesión.
- Lanzador de aplicaciones.
- Dock/lista de ventanas.
- Notificaciones y ajustes rápidos.
- Terminal, explorador de archivos e integración de NOVA Doctor en fases posteriores.

## Secuencia de ingeniería

1. Mantener el compositor anidado como entorno seguro de desarrollo.
2. Integrar y probar el protocolo layer-shell en Smithay.
3. Integrar las superficies layer en layout, input y renderizado.
4. Crear el shell NOVA como cliente Wayland independiente.
5. Integrar aplicaciones esenciales y sesión de usuario no privilegiada.
6. Implementar DRM/KMS, gestión de VT/sesión, enumeración de salidas e input nativo.
7. Iniciar el escritorio NOVA desde la ISO live y probarlo en VM y hardware AMD.

## Criterios de aceptación

- CI compila, formatea, analiza con Clippy y prueba el workspace con `--locked`.
- Un cliente Wayland crea un toplevel, recibe configure, presenta un búfer SHM y recibe entrada solo cuando tiene el foco.
- Las superficies layer-shell se configuran, reconocen y renderizan en el orden correcto.
- El shell dispone de panel, lanzador, lista de ventanas y navegación por teclado.
- La sesión nativa inicia sin escritorio anfitrión y recupera limpiamente de errores.
- La salida física se valida con registro de GPU, kernel, Mesa y pantalla.

HDR10, VRR/FreeSync, gestión avanzada del color y XWayland son objetivos posteriores. No se declararán compatibles hasta tener implementación y pruebas de extremo a extremo.

## Referencia upstream

Smithay 0.7.1 Anvil: https://github.com/Smithay/smithay/tree/v0.7.1/anvil
