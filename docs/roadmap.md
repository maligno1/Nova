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
- [ ] Mantener un único estado Activated coherente entre ventanas (implementado, pendiente de CI).
- [ ] Probar Alt+F4 y solicitud xdg_toplevel.close (implementado, pendiente de CI).
- [ ] Movimiento, redimensionado, maximizar y mosaico.
- [ ] Escritorios virtuales y atajos configurables.

**Salida:** gestor de ventanas anidado interactivo y probado.

## Fase 2 — Shell propio NOVA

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
