# Asistente de voz

## Cómo funciona

CarOS combina dos capas:

1. **Reconocimiento local (Vosk español)** con un modelo pequeño que se ejecuta en la tablet.
   La primera vez se descarga (~47 MB comprimidos, ~85 MB en disco) desde Vosk; después no
   necesita conexión.
2. **Comandos locales**: un parser en Rust reconoce navegación, POI, música, volumen, clima,
   tema y consultas de ruta. No usa Internet.
3. **LLM opcional en la nube**: solo si el comando local no coincide, si está activado y hay
   una API key. Envía la transcripción y un contexto mínimo (vista, posición, ruta y música).

El micrófono se captura con `arecord` y, si falla, con `parecord`; no se envía audio a la nube.
La síntesis de respuestas usa `speechSynthesis` de WebKitGTK.

Vosk y su modelo se distribuyen bajo licencia Apache 2.0; se descargan desde los servidores oficiales de Vosk.

## Requisitos

- Micrófono visible para PipeWire/PulseAudio/ALSA.
- `alsa-utils` (`arecord`) y, opcionalmente, `pulseaudio-utils` (`parecord`).
- ~85 MB libres para el modelo y la librería de Vosk (descarga comprimida ~47 MB).
- Permiso de micrófono del sistema. Comprueba:

```bash
arecord -l
wpctl status
```

## Uso

1. Pulsa **Asistente** en la barra superior o `Ctrl+Espacio`.
2. La primera vez pulsa **Descargar modelo local**.
3. Pulsa el micrófono y habla. La escucha dura 4–10 s según Ajustes.
4. El asistente muestra la transcripción, la respuesta y, si procede, una lista de lugares.

También puedes usar los botones rápidos del panel sin micrófono.

## Comandos locales

### Navegación

- «Navega a Siam Paragon»
- «Llévame a casa» / «Navega al trabajo»
- «Gasolinera más cercana»
- «Navega a la gasolinera más cercana»
- «Muéstrame atracciones cerca»
- «Busca restaurantes»
- «¿Cuánto falta?»
- «Cancela la ruta»

### POI cercanos

Categorías: gasolinera, atracción/museo, restaurante, cafetería, aparcamiento, farmacia,
hospital, supermercado, hotel, punto de recarga, cajero, policía y playa. Se consultan en
Overpass/OpenStreetMap en un radio de 6 km y se ordenan por distancia.

### Multimedia y sistema

- «Pon música», «pausa», «siguiente», «anterior»
- «Sube/baja el volumen», «silencia»
- «Qué tiempo hace»
- «Modo noche» / «Modo día»
- «Abre ajustes», «abre el mapa», «inicio»
- «¿Qué puedes hacer?»

## LLM en la nube opcional

En **Ajustes → Asistente de voz** activa «LLM en la nube» y configura:

- Endpoint compatible con OpenAI (por defecto `https://api.openai.com/v1`).
- Modelo (por defecto `gpt-4o-mini`).
- API key.

El backend pide una respuesta JSON con una acción permitida. Si la nube falla, se mantiene el
comportamiento local. Para desactivar la nube, apaga el interruptor: no se hará ninguna petición.

> La API key se guarda en texto plano en `~/.config/caros/settings.json`. Protege el archivo.
> El LLM solo se usa cuando el comando local no se entiende; las órdenes de navegación y POI
> habituales se resuelven localmente.

## Solución de problemas

| Problema | Comprobación |
|---|---|
| «No se pudo capturar audio» | `arecord -l`, `wpctl status`, micrófono activo |
| «Modelo local no descargado» | Pulsa Descargar; comprueba conexión y espacio |
| «No se ha entendido ninguna palabra» | Habla más cerca, reduce ruido, sube la duración |
| La nube no responde | Endpoint/modelo/API key y saldo del proveedor |
| Respuesta sin voz | Instala voces de español en Ubuntu (`speech-dispatcher`, `espeak-ng`) |
