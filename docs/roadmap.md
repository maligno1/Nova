# NOVA OS — hoja de ruta

La prioridad acordada es **construir primero el escritorio NOVA y desarrollar el instalador después**. La ISO live se mantiene como plataforma de pruebas, pero no se considera terminado el producto solo porque arranque.

## Fase 0 — Fundamentos de ingeniería

- [x] Crear repositorio y arquitectura inicial.
- [x] Registrar decisiones AMD-first.
- [x] Crear workspace Rust y tipos compartidos.
- [x] Añadir herramienta de diagnóstico AMD/DRM/Vulkan de solo lectura.
- [x] Añadir CI Rust y workflow Archiso.
- [ ] Publicar licencia, guía de contribución y código de conducta.

**Salida:** base de ingeniería reproducible.

## Fase 1 — Compositor Wayland anidado

- [x] Elegir Smithay 0.7.1.
- [x] Iniciar compositor Winit anidado y publicar socket Wayland.
- [x] Gestionar superficies xdg-shell y búferes SHM.
- [x] Recibir entrada de teclado y puntero.
- [x] Enfocar y elevar ventanas al hacer clic.
- [x] Mantener un único estado Activated coherente entre ventanas.
- [x] Alt+F4 solicita el cierre xdg_toplevel.close; smoke test de integración.
- [x] Movimiento de ventanas con Alt+arrastrar.
- [x] Redimensionado interactivo xdg_toplevel desde bordes y esquinas.
- [x] Cuatro escritorios virtuales y atajos Ctrl+Alt+F1..F4.
- [x] Alt+Tab para recorrer ventanas del escritorio activo.
- [x] Recordar el foco por escritorio y restaurarlo con fallback seguro.
- [ ] Maximizar y mosaico.
- [ ] Pruebas de integración específicas para movimiento, redimensionado y cambio de escritorio.
- [ ] Atajos configurables desde ajustes.

**Salida:** gestor de ventanas anidado interactivo en desarrollo; ciclo de vida y casos de borde siguen en validación.

## Fase 2 — Shell propio NOVA

- [ ] Integrar wlr-layer-shell en el compositor (siguiente hito técnico).
- [ ] Fondo e identidad visual.
- [ ] Panel superior, reloj y estado de sesión.
- [ ] Lanzador de aplicaciones.
- [ ] Dock/lista de ventanas.
- [ ] Notificaciones y ajustes rápidos.
- [ ] Navegación por teclado y accesibilidad básica.

**Salida:** shell NOVA visible y usable dentro del compositor anidado.

## Fase 3 — Aplicaciones esenciales

- [ ] Terminal integrada y lanzador de procesos.
- [ ] Explorador de archivos.
- [ ] Centro de configuración.
- [ ] Configuración de pantallas.
- [ ] Integración de NOVA Doctor.
- [ ] Gestión de sesión, bloqueo y apagado.

**Salida:** flujo de trabajo básico sin KDE ni GNOME.

## Fase 4 — Sesión gráfica nativa AMD

- [ ] Backend DRM/KMS/GBM.
- [ ] Gestión de VT y sesión mediante libseat/logind.
- [ ] Enumeración y hotplug de salidas.
- [ ] Entrada física mediante libinput.
- [ ] Recuperación ante pérdida de dispositivo o fallo del compositor.
- [ ] Inicio automático del escritorio desde la ISO live.
- [ ] Validación en OVMF/QEMU y hardware AMD real.

**Salida:** NOVA arranca directamente a su propia sesión Wayland.

## Fase 5 — Gráficos avanzados y juegos

- [ ] Gestión del color.
- [ ] Pipeline HDR10 y validación de metadatos.
- [ ] VRR/FreeSync y validación de presentación.
- [ ] Multimonitor, distintas frecuencias y HiDPI.
- [ ] Pruebas Vulkan, Steam, Proton y Gamescope.

**Salida:** matriz de compatibilidad documentada. HDR/VRR solo se marcarán como compatibles en combinaciones probadas.

## Fase 6 — Instalador y distribución

- [ ] Diseño de flujo guiado y confirmación explícita del disco.
- [ ] Particionado GPT, sistemas de archivos y cifrado.
- [ ] Despliegue del sistema, usuarios, idioma y zona horaria.
- [ ] Configuración de systemd-boot y recuperación.
- [ ] Pruebas destructivas únicamente en discos virtuales desechables.
- [ ] Pruebas de instalación UEFI de extremo a extremo.
- [ ] Publicar ISO, checksums, firmas, notas y documentación.

**Salida:** ISO instalable con escritorio NOVA y procedimiento de recuperación probado.

## Principios de calidad

- No declarar una función terminada hasta que CI o pruebas de hardware la validen.
- No ejecutar operaciones destructivas sobre discos reales durante el desarrollo.
- Registrar commit, versiones y resultados de cada prueba.
- Mantener HDR10 y VRR como objetivos, no como promesas, hasta su validación.
