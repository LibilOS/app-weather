# Clima

El tiempo de hoy y de los próximos diez días.

- `app.json`: datos de la app; `libs/ui-kit/plantilla/app.py` genera con ellos el empaquetado.
- `qml/`: interfaz, con los componentes de `libs/ui-kit`.
- `src/`: núcleo en Rust. Habla con la interfaz con una línea de JSON por mensaje.
- `pruebas/`: recorrido automático con capturas (`build/image/ensayo.sh`).

Construir: `bash build/image/paquete.sh apps/weather`. Licencia: GPL-3.0-or-later.
