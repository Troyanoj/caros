# Mapas offline (MBTiles)

## Formatos compatibles

CarOS sirve **MBTiles raster** (PNG/JPEG) y **MBTiles vectoriales OpenMapTiles** (PBF) mediante
un servidor HTTP local en un puerto aleatorio. También acepta la variante con tablas `map` +
`images` (teselas deduplicadas).

El mapa de Tailandia incluido en `data/tiles/thailand.mbtiles` es vectorial OpenMapTiles
(259.090 teselas, z4–14, actualizado en octubre de 2026) y funciona directamente.

![Mapa offline de Tailandia](screenshots/offline-map.png)

No compatible:

- MBTiles vectoriales con un esquema distinto de OpenMapTiles (Shortbread, etc.).
- Paquetes PMTiles (convertir a MBTiles o añadir soporte PMTiles).

## Instalación

```bash
mkdir -p ~/.local/share/caros/maps
cp mi_mapa.mbtiles ~/.local/share/caros/maps/
```

Para el mapa de Tailandia incluido en el repositorio:

```bash
./scripts/install-thailand-map.sh
# o manualmente:
mkdir -p ~/.local/share/caros/maps
cp data/tiles/thailand.mbtiles ~/.local/share/caros/maps/
```

También hay una copia en `dist/maps/thailand.mbtiles`.

Reinicia CarOS. En **Ajustes → Navegación y mapas** aparecerá:

- Estado del servidor.
- Nombre, número de teselas, formato y rango de zoom.
- Botón **Abrir carpeta de mapas**.

Activa **Priorizar mapas offline** para usar el MBTiles cuando esté disponible. Si no hay MBTiles o el esquema vectorial no es compatible, CarOS usa OpenFreeMap online.

También puedes forzar una ruta con:

```bash
CAROS_MBTILES=/ruta/al/mapa.mbtiles caros
```

## Cómo comprobar un MBTiles

Con `sqlite3`:

```bash
sqlite3 mi_mapa.mbtiles "SELECT name, value FROM metadata;"
sqlite3 mi_mapa.mbtiles "SELECT COUNT(*) FROM tiles;"
```

Debe existir la tabla `tiles` (o `map` + `images`) y el campo `format` debería ser `png`, `jpg`, `webp` o `pbf`.

## Cómo generar uno

Herramientas habituales:

- [QGIS](https://qgis.org/): exportar teselas a MBTiles desde un mapa raster.
- [Tilemaker](https://github.com/systemed/tilemaker): generar teselas vectoriales OpenMapTiles; necesita el perfil/configuración adecuado.
- [mbutil](https://github.com/mapbox/mbutil): empaquetar una carpeta XYZ en MBTiles.
- [Maplibre/MapTiler](https://www.maptiler.com/): descarga de regiones (revisa la licencia).

Para una tablet de 64 GB, un recorte provincial/regional suele ser suficiente. Evita MBTiles de varios GB si la RAM es de 4 GB: el servidor usa una caché LRU de 256 teselas y no carga el archivo entero.

## Atribución

Respeta la licencia de los datos y de las teselas (normalmente © OpenStreetMap contributors, CC-BY-SA/ODbL). CarOS muestra la atribución en el mapa.
