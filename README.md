# NOVA OS

NOVA OS es una distribución Linux para AMD x86-64, construida alrededor de un entorno de escritorio propio escrito en Rust.

El objetivo a largo plazo es ofrecer un escritorio nativo de Wayland, con compositor y shell propios, compatibilidad con HDR10 y VRR, y una ISO completa e instalable basada en Arch Linux.

> **Estado:** prototipo experimental de ingeniería. El espacio de trabajo Rust incluye un compositor Wayland anidado basado en Smithay/Winit. CI crea una ventana xdg-shell real, adjunta un búfer de memoria compartida, inyecta eventos del teclado y del puntero del sistema anfitrión y comprueba el cierre de clientes y ventanas. La prueba con Xvfb omite el intercambio final de la ventana EGL del sistema anfitrión. Actualmente renderiza las ventanas mapeadas mediante Smithay Space, incluidas sus posiciones y el orden de apilamiento; desplaza las nuevas ventanas y eleva/enfoca una ventana al hacer clic sobre ella. Todavía no es un escritorio completo: siguen en desarrollo el ciclo de vida completo de las ventanas, el shell de NOVA, la sesión DRM/KMS nativa y la integración con la ISO live. El compositor permite mover ventanas con Alt+arrastrar y solicita el cierre xdg con Alt+F4; el smoke test valida el cierre, pero el movimiento todavía no tiene una prueba automatizada específica. No se declara compatibilidad funcional con HDR/VRR ni una instalación completa. El crate `nova-installer` ofrece inventario de discos de solo lectura, selección interactiva y vista previa UEFI; detecta sistemas de archivos montados y protege los discos que los respaldan, incluidas particiones y dispositivos device-mapper; también protege discos que contienen particiones de swap activas. Valida capacidades y geometría GPT para sectores 512n/4Kn. Todavía no puede particionar, formatear, montar ni instalar el sistema operativo.

## Progreso del desarrollo

**Última actualización: 1 de enero de 2027 · versión objetivo: 0.1 Experimental**

Este seguimiento distingue lo implementado de lo que todavía está en desarrollo. «Parcial» significa que existe código inicial, pero no una función completa validada para uso diario.

| Área | Estado | Implementado hasta ahora |
|---|---|---|
| Base Arch Linux / Archiso | Parcial | Perfil live AMD x86_64, paquetes base y flujo de construcción de ISO en GitHub Actions. |
| Workspace Rust | Hecho | Crates `nova-core`, `nova-compositor`, `nova-session`, `nova-doctor` y `nova-installer`. |
| Compositor Wayland | Parcial | Prototipo Smithay/Winit anidado; xdg-shell, SHM, entrada básica, foco exclusivo y activación coherente entre ventanas, apilamiento y atajo Alt+F4 para solicitar el cierre xdg. La prueba de integración de CI, incluido el atajo Alt+F4 y la solicitud xdg de cierre, pasó en `5c4914f`; el ajuste posterior de movimiento compila y supera el smoke test en `794f704`. |
| Sesión de escritorio / shell NOVA | Pendiente | Se prioriza terminar primero la gestión de ventanas y después crear panel, menú, configuración y aplicaciones propias. Todavía no existe un shell completo. |
| Backend gráfico DRM/KMS | Pendiente | No hay sesión de compositor nativa sobre la GPU/VT; el backend actual es anidado sobre Winit. |
| Diagnóstico AMD | Parcial | Herramienta de diagnóstico de solo lectura para detectar información de AMD, nodos DRM y Vulkan; falta validación exhaustiva en hardware real. |
| Instalador | Parcial | Inventario de discos de solo lectura; falla de forma conservadora si no puede determinar si una entrada sysfs es una partición; protege discos asociados a sistemas de archivos montados, device-mapper y swap activa. Calcula geometría GPT UEFI 512n/4Kn alineada a 1 MiB y respeta el tamaño raíz solicitado. Capacidades desconocidas no se aceptan. No particiona, formatea ni instala. |
| ISO AMD x86_64 | En validación | Archiso construye la imagen y OVMF/QEMU alcanza `Multi-User System` y `Graphical Interface`. La ejecución anterior falló porque el detector no eliminaba códigos ANSI de la consola serie; corregido en `0ce5662`, pendiente de repetir la CI. Sin prueba de hardware AMD real. |
| HDR10 / VRR | Pendiente | Objetivos de diseño, todavía sin implementación ni pruebas funcionales de extremo a extremo. |
| Pruebas automatizadas | Parcial | CI exige ahora el `Cargo.lock` versionado con `--locked` para las comprobaciones Rust. El workflow ISO comprueba/actualiza el lockfile antes de construir y añade un arranque UEFI con OVMF/QEMU hasta el objetivo multiusuario. La prueba UEFI todavía debe superar su primera ejecución; la suite debe seguir ampliándose. |

### Qué funciona actualmente

- El compositor experimental puede crear una sesión Wayland anidada y gestionar superficies xdg-shell con búferes SHM.
- Se procesa entrada básica de teclado y puntero; se pueden elevar y enfocar ventanas al hacer clic.
- El instalador enumera discos completos sin escribir en ellos, identifica discos que respaldan sistemas de archivos montados (también a través de particiones y capas device-mapper) o particiones swap activas, y rechaza generar planes para esos discos. Si no puede leer la información de montajes, aplica protección conservadora. Permite seleccionar uno interactivamente y calcula rangos GPT UEFI para discos 512n y 4Kn; rechaza tamaños de sector desconocidos y capacidades que no sean múltiplos del sector; aplica alineación de 1 MiB y reserva correctamente los metadatos GPT secundarios. Muestra LBA inicial/final y tamaño de cada partición. La conversión de sectores a bytes usa aritmética comprobada; las capacidades inválidas quedan como desconocidas y no sirven para generar un plan. Sigue siendo una vista previa no destructiva.
- El repositorio tiene workflows de GitHub Actions para calidad Rust y construcción de la ISO.

### Qué falta para NOVA OS 0.1

1. Completar el ciclo de vida de ventanas y construir el shell de escritorio NOVA.
2. Implementar y probar el backend DRM/KMS/GBM nativo, incluida la gestión de VT y dispositivos.
3. Integrar el arranque live con el inicio real de la sesión gráfica y una experiencia de usuario no privilegiada.
4. Desarrollar el instalador guiado: selección y confirmación de disco, particionado, sistemas de archivos, despliegue del sistema, configuración inicial y gestor de arranque. Probarlo primero en discos virtuales desechables.
5. Arrancar y probar la ISO en una máquina virtual y en hardware AMD compatible; publicar resultados y hashes.
6. Investigar HDR y VRR después de disponer de una ruta gráfica nativa verificable.

### Estado de CI

La CI Rust pasó en `794f704d3bf6c1f5e66a62843887b97dcae6d5e3`: formato, Clippy, pruebas, compilación release y smoke test del compositor anidado. La prueba UEFI de la ISO llegó a `Multi-User System` y `Graphical Interface`, pero el detector falló por los códigos ANSI de la consola serie. La corrección está en `0ce56623ccfb70d339262dde9efac943232b6191` y su workflow está pendiente de repetir la prueba. La compilación no sustituye la validación en hardware AMD real ni demuestra un escritorio completo. Consulta [CI Rust](https://github.com/maligno1/Nova/actions/runs/53178282098), [ISO anterior](https://github.com/maligno1/Nova/actions/runs/53178282167) y [ISO con detector corregido](https://github.com/maligno1/Nova/actions/runs/53181114717).

## Principios

- Componentes del escritorio propios, escritos en Rust.
- Arquitectura nativa de Wayland, sin depender de KDE Plasma ni GNOME.
- Gráficos AMD como plataforma de hardware inicial.
- HDR10, gestión del color y VRR/FreeSync son objetivos de ingeniería; no se anuncian como funciones compatibles hasta validarlas de extremo a extremo.
- Compilaciones reproducibles, decisiones documentadas y validación en hardware real.
- Español como idioma inicial del proyecto.

## Plataforma inicial

- Base: Arch Linux / Archiso.
- Arquitectura: x86_64, orientada a AMD.
- Gráficos: kernel Linux, AMDGPU, Mesa, RADV y Vulkan.
- Protocolo de pantalla: Wayland.
- Base del compositor: Smithay 0.7.1 (prototipo anidado).
- Audio: PipeWire.
- Arranque: UEFI con systemd-boot.
- Instalador: prototipo inicial de inventario de discos en modo de solo lectura; el flujo de instalación y sus operaciones destructivas aún no están implementados.

## Estructura del repositorio

- `crates/nova-core`: tipos compartidos de plataforma y sesión.
- `crates/nova-compositor`: compositor Wayland anidado experimental basado en Smithay/Winit.
- `crates/nova-session`: lanzador independiente y mínimo de la sesión del compositor.
- `crates/nova-doctor`: diagnóstico de solo lectura de AMD, conectores DRM y Vulkan.
- `crates/nova-installer`: prototipo de inventario de dispositivos de bloques completos en modo de solo lectura.
- `profiles/nova`: perfil Archiso live para AMD x86_64.
- `scripts/build-iso.sh`: script para construir la ISO localmente.
- `docs/desktop/implementation-plan.md`: plan del primer prototipo gráfico y criterios de aceptación.
- `docs/architecture.md`: límites y responsabilidades de los componentes.
- `docs/roadmap.md`: fases de implementación.
- `docs/graphics.md`: estrategia para AMD, Wayland, HDR y VRR.
- `docs/decisions`: decisiones técnicas registradas.
- `docs/testing/iso-validation.md`: procedimiento de validación de la imagen live.

## Compilación

En un equipo de compilación con Arch Linux, `archiso` y Rust/Cargo instalados, ejecuta:

```bash
sudo bash scripts/build-iso.sh
```

Para abrir el selector interactivo de discos del instalador (solo inventario y vista previa, sin modificar unidades), ejecuta:

```bash
nova-installer --interactive
```

También puedes consultar el inventario con `nova-installer` o generar una vista previa explícita con `nova-installer --plan /dev/DEVICE`. **Ninguno de estos comandos particiona ni instala todavía.**

Para ejecutar el diagnóstico de hardware en modo de solo lectura desde un sistema basado en Arch, utiliza:

```bash
cargo run --release -p nova-doctor
```

GitHub Actions comprueba el formato del código Rust, Clippy, las pruebas y la compilación optimizada. El flujo de compilación de la ISO se puede iniciar manualmente y publica un artefacto experimental temporal. Cada ISO debe probarse arrancándola antes de considerarla utilizable.

## Política de desarrollo

No describir ninguna función como compatible hasta que su comportamiento haya sido probado. Para validar el hardware, registrar el commit exacto, el SHA-256 de la ISO, la versión del kernel y de Mesa, el identificador PCI de la GPU, el modelo de pantalla y los registros de las pruebas.

Nunca ejecutar el instalador contra un disco real hasta haber probado las operaciones destructivas, la revisión del particionado y los procedimientos de recuperación en un entorno seguro.
