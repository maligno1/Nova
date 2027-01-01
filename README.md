# NOVA OS

NOVA OS es una distribución Linux para AMD x86-64, construida alrededor de un entorno de escritorio propio escrito en Rust.

El objetivo a largo plazo es ofrecer un escritorio nativo de Wayland, con compositor y shell propios, compatibilidad con HDR10 y VRR, y una ISO completa e instalable basada en Arch Linux.

> **Estado:** prototipo experimental de ingeniería. El espacio de trabajo Rust incluye un compositor Wayland anidado basado en Smithay/Winit. CI crea una ventana xdg-shell real, adjunta un búfer de memoria compartida, inyecta eventos del teclado y del puntero del sistema anfitrión y comprueba el cierre de clientes y ventanas. La prueba con Xvfb omite el intercambio final de la ventana EGL del sistema anfitrión. Actualmente renderiza las ventanas mapeadas mediante Smithay Space, incluidas sus posiciones y el orden de apilamiento; desplaza las nuevas ventanas y eleva/enfoca una ventana al hacer clic sobre ella. Todavía no es un escritorio completo: siguen en desarrollo el ciclo de vida completo de las ventanas, el shell de NOVA, la sesión DRM/KMS nativa y la integración con la ISO live. Ya están implementados el movimiento básico del puntero y el envío de clics en el compositor anidado. No se declara compatibilidad funcional con HDR/VRR ni una instalación completa. El crate `nova-installer` solo ofrece actualmente un inventario de dispositivos de bloques en modo de solo lectura; todavía no puede particionar, formatear, montar ni instalar el sistema operativo.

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

Para ejecutar el diagnóstico de hardware en modo de solo lectura desde un sistema basado en Arch, utiliza:

```bash
cargo run --release -p nova-doctor
```

GitHub Actions comprueba el formato del código Rust, Clippy, las pruebas y la compilación optimizada. El flujo de compilación de la ISO se puede iniciar manualmente y publica un artefacto experimental temporal. Cada ISO debe probarse arrancándola antes de considerarla utilizable.

## Política de desarrollo

No describir ninguna función como compatible hasta que su comportamiento haya sido probado. Para validar el hardware, registrar el commit exacto, el SHA-256 de la ISO, la versión del kernel y de Mesa, el identificador PCI de la GPU, el modelo de pantalla y los registros de las pruebas.

Nunca ejecutar el instalador contra un disco real hasta haber probado las operaciones destructivas, la revisión del particionado y los procedimientos de recuperación en un entorno seguro.
