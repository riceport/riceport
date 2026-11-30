# Riceport 1.0.1 — Hotfix x64

## Correcciones

- Evita que la captura periódica de fotogramas de cierre de DwindleScene deje imágenes antiguas superpuestas al cambiar entre `end4-pc` e `illogical impulse` o al reconstruir el shell
- Reserva las escenas de DirectComposition para las transiciones de Super+D y Super+F, conservando el comportamiento de estos atajos
- Incluye la corrección del recorte de ventanas sobredimensionadas al mosaicar y el ajuste de las miniaturas durante cambios de escritorio

## Validación

- Reproducción del fallo con una ventana Chromium con contador y animación continua, seguida de dos pruebas de cambio de perfil sin congelación visible
- Super+F (entrada y salida) y Super+D (dos pulsaciones): ruta DwindleScene activada y liberada según el registro de pruebas
- Compilación incremental Windows x64 correcta
- Instalador: 98 pruebas de `iiw-setup-core` superadas y prueba específica del paquete de release superada
- Contenido del ZIP: 3836 entradas únicas, ejecutables y DLL de arquitectura x64 y dependencias disponibles en el paquete o en System32

## Distribución

Este paquete de urgencia incluye el instalador Windows x64 y el ZIP x64. La publicación ARM64 nativa no forma parte de este parche; en máquinas ARM64 compatibles con emulación x64 se puede utilizar el paquete x64, sujeto a las limitaciones de sus componentes nativos

SHA-256 de `riceport-1.0.1.zip`:

`59355b7a6f932b8c4183ab37dc190424ab68ac50bd284f5825a1edece676c6cb`

La release de GitHub debe adjuntar `riceport-setup.exe`, `riceport-1.0.1.zip` y `riceport-1.0.1.zip.sha256`. Antes de publicar, la referencia Quickshell indicada en `sources.lock` debe existir en `riceport/quickshell`
