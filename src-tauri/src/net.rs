use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::{Duration, Instant};

use crate::settings::Place;
use crate::state::{now_ms, AppState};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RouteStep {
    pub distance_m: f64,
    pub duration_s: f64,
    pub instruction: String,
    pub name: String,
    pub maneuver: String,
    pub geometry: Vec<[f64; 2]>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoutePlan {
    pub distance_m: f64,
    pub duration_s: f64,
    pub geometry: Vec<[f64; 2]>,
    pub steps: Vec<RouteStep>,
    pub bbox: [f64; 4],
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherCurrent {
    pub time: String,
    pub temp_c: f64,
    pub feels_c: f64,
    pub code: u32,
    pub is_day: bool,
    pub wind_kmh: f64,
    pub wind_dir: f64,
    pub humidity: f64,
    pub precip_mm: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherHour {
    pub time: String,
    pub temp_c: f64,
    pub code: u32,
    pub precip_prob: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherDay {
    pub date: String,
    pub min_c: f64,
    pub max_c: f64,
    pub code: u32,
    pub precip_prob: f64,
    pub sunrise: String,
    pub sunset: String,
    pub uv: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Weather {
    pub current: WeatherCurrent,
    pub hourly: Vec<WeatherHour>,
    pub daily: Vec<WeatherDay>,
    pub timezone: String,
    pub lat: f64,
    pub lon: f64,
    pub name: String,
    pub updated_at: u64,
    pub stale: bool,
}

fn cache_get(state: &AppState, key: &str, max_age: Duration) -> Option<Value> {
    let cache = state.http_cache.lock().ok()?;
    let (stored, value) = cache.get(key)?;
    if stored.elapsed() <= max_age {
        Some(value.clone())
    } else {
        None
    }
}

fn cache_get_stale(state: &AppState, key: &str) -> Option<Value> {
    let cache = state.http_cache.lock().ok()?;
    cache.get(key).map(|(_, value)| value.clone())
}

fn cache_put(state: &AppState, key: String, value: Value) {
    if let Ok(mut cache) = state.http_cache.lock() {
        if cache.len() > 80 {
            cache.clear();
        }
        cache.insert(key, (Instant::now(), value));
    }
}

async fn get_json(
    state: &AppState,
    url: &str,
    params: &[(&str, String)],
) -> Result<Value, String> {
    get_json_timeout(state, url, params, 14).await
}

async fn get_json_timeout(
    state: &AppState,
    url: &str,
    params: &[(&str, String)],
    seconds: u64,
) -> Result<Value, String> {
    let response = state
        .http
        .get(url)
        .query(params)
        .timeout(Duration::from_secs(seconds))
        .send()
        .await
        .map_err(|e| format!("Sin conexión: {e}"))?;
    let status = response.status();
    if !status.is_success() {
        let body = response.text().await.unwrap_or_default();
        let snippet: String = body.chars().take(180).collect();
        return Err(format!("El servicio respondió {status}: {snippet}"));
    }
    response
        .json::<Value>()
        .await
        .map_err(|e| format!("Respuesta no válida: {e}"))
}

#[tauri::command]
pub async fn search_places(
    state: tauri::State<'_, AppState>,
    query: String,
    lat: Option<f64>,
    lon: Option<f64>,
) -> Result<Vec<Place>, String> {
    let query = query.trim().to_string();
    if query.len() < 2 {
        return Ok(Vec::new());
    }
    let key = format!(
        "search:{}:{}:{}",
        query.to_lowercase(),
        lat.unwrap_or(0.0).round(),
        lon.unwrap_or(0.0).round()
    );
    if let Some(value) = cache_get(state.inner(), &key, Duration::from_secs(120)) {
        if let Ok(places) = serde_json::from_value::<Vec<Place>>(value) {
            return Ok(places);
        }
    }

    let places = photon_search(state.inner(), &query, lat, lon, 8).await?;
    cache_put(
        state.inner(),
        key,
        serde_json::to_value(&places).unwrap_or_else(|_| json!([])),
    );
    Ok(places)
}

async fn photon_search(
    state: &AppState,
    query: &str,
    lat: Option<f64>,
    lon: Option<f64>,
    limit: usize,
) -> Result<Vec<Place>, String> {
    let mut params: Vec<(&str, String)> = vec![
        ("q", query.to_string()),
        ("limit", limit.to_string()),
    ];
    if let (Some(lat), Some(lon)) = (lat, lon) {
        params.push(("lat", lat.to_string()));
        params.push(("lon", lon.to_string()));
    }
    let value = get_json(state, "https://photon.komoot.io/api/", &params).await?;
    let features = value["features"].as_array().cloned().unwrap_or_default();
    let mut places: Vec<Place> = Vec::new();
    for feature in features {
        if let Some(place) = place_from_feature(&feature) {
            if !places.iter().any(|existing| {
                existing.name == place.name
                    && (existing.lat - place.lat).abs() < 0.0001
                    && (existing.lon - place.lon).abs() < 0.0001
            }) {
                places.push(place);
            }
        }
    }
    Ok(places)
}

fn place_from_feature(feature: &Value) -> Option<Place> {
    let coords = feature["geometry"]["coordinates"].as_array()?;
    let lon = coords.first()?.as_f64()?;
    let lat = coords.get(1)?.as_f64()?;
    let props = &feature["properties"];

    let street = props["street"].as_str().unwrap_or("");
    let house = props["housenumber"].as_str().unwrap_or("");
    let city = props["city"]
        .as_str()
        .or_else(|| props["district"].as_str())
        .unwrap_or("");
    let state = props["state"].as_str().unwrap_or("");
    let country = props["country"].as_str().unwrap_or("");
    let postcode = props["postcode"].as_str().unwrap_or("");

    let name = props["name"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            if street.is_empty() {
                None
            } else if house.is_empty() {
                Some(street)
            } else {
                None
            }
        })
        .or_else(|| props["city"].as_str())
        .or_else(|| props["country"].as_str())?;

    let mut label_parts: Vec<String> = Vec::new();
    let street_line = if house.is_empty() {
        street.to_string()
    } else if street.is_empty() {
        house.to_string()
    } else {
        format!("{street} {house}")
    };
    if !street_line.is_empty() && street_line != name {
        label_parts.push(street_line);
    }
    let city_line = if postcode.is_empty() {
        city.to_string()
    } else if city.is_empty() {
        postcode.to_string()
    } else {
        format!("{postcode} {city}")
    };
    if !city_line.is_empty() && city_line != name {
        label_parts.push(city_line);
    }
    if !state.is_empty() && state != city && state != name {
        label_parts.push(state.to_string());
    }
    if !country.is_empty() && country != name {
        label_parts.push(country.to_string());
    }

    let category = props["osm_value"]
        .as_str()
        .or_else(|| props["type"].as_str())
        .or_else(|| props["osm_key"].as_str())
        .unwrap_or("lugar")
        .to_string();

    Some(Place {
        id: format!("{lat:.6},{lon:.6}"),
        name: name.to_string(),
        label: label_parts.join(", "),
        lat,
        lon,
        category,
        distance_m: None,
    })
}

#[tauri::command]
pub async fn reverse_geocode(
    state: tauri::State<'_, AppState>,
    lat: f64,
    lon: f64,
) -> Result<Option<Place>, String> {
    let key = format!("reverse:{lat:.4}:{lon:.4}");
    if let Some(value) = cache_get(state.inner(), &key, Duration::from_secs(600)) {
        if let Ok(place) = serde_json::from_value::<Option<Place>>(value) {
            return Ok(place);
        }
    }
    let params = vec![
        ("lat", lat.to_string()),
        ("lon", lon.to_string()),
        ("limit", "1".to_string()),
    ];
    let value = get_json(state.inner(), "https://photon.komoot.io/reverse", &params).await?;
    let place = value["features"]
        .as_array()
        .and_then(|features| features.first())
        .and_then(place_from_feature);
    cache_put(
        &state,
        key,
        serde_json::to_value(&place).unwrap_or(Value::Null),
    );
    Ok(place)
}

#[tauri::command]
pub async fn get_route(
    state: tauri::State<'_, AppState>,
    from_lat: f64,
    from_lon: f64,
    to_lat: f64,
    to_lon: f64,
) -> Result<RoutePlan, String> {
    let settings = state.settings_snapshot();
    let server = settings.routing.server.trim_end_matches('/');
    let profile = match settings.routing.profile.as_str() {
        "cycling" => "cycling",
        "foot" => "foot",
        _ => "driving",
    };
    let url = format!(
        "{server}/route/v1/{profile}/{from_lon},{from_lat};{to_lon},{to_lat}"
    );
    let params = vec![
        ("overview", "full".to_string()),
        ("geometries", "geojson".to_string()),
        ("steps", "true".to_string()),
    ];

    let value = get_json(state.inner(), &url, &params).await.map_err(|error| {
        format!("No se pudo calcular la ruta. Revisa la conexión o el servidor OSRM. {error}")
    })?;
    if value["code"].as_str() != Some("Ok") {
        let message = value["message"].as_str().unwrap_or("ruta no disponible");
        return Err(format!("No hay ruta disponible: {message}"));
    }
    let route = value["routes"]
        .as_array()
        .and_then(|routes| routes.first())
        .ok_or_else(|| "El servidor no devolvió ninguna ruta".to_string())?;

    let geometry = parse_geometry(&route["geometry"]["coordinates"])?;
    if geometry.len() < 2 {
        return Err("La ruta no contiene suficientes puntos".to_string());
    }
    let distance_m = route["distance"].as_f64().unwrap_or(0.0);
    let duration_s = route["duration"].as_f64().unwrap_or(0.0);

    let mut steps: Vec<RouteStep> = Vec::new();
    if let Some(leg_steps) = route["legs"][0]["steps"].as_array() {
        for step in leg_steps {
            let step_geometry = parse_geometry(&step["geometry"]["coordinates"]).unwrap_or_default();
            let name = step["name"].as_str().unwrap_or("").to_string();
            let (instruction, maneuver) = build_instruction(step, &name);
            steps.push(RouteStep {
                distance_m: step["distance"].as_f64().unwrap_or(0.0),
                duration_s: step["duration"].as_f64().unwrap_or(0.0),
                instruction,
                name,
                maneuver,
                geometry: step_geometry,
            });
        }
    }

    let mut min_lon = f64::MAX;
    let mut min_lat = f64::MAX;
    let mut max_lon = f64::MIN;
    let mut max_lat = f64::MIN;
    for [lon, lat] in &geometry {
        min_lon = min_lon.min(*lon);
        min_lat = min_lat.min(*lat);
        max_lon = max_lon.max(*lon);
        max_lat = max_lat.max(*lat);
    }

    Ok(RoutePlan {
        distance_m,
        duration_s,
        geometry,
        steps,
        bbox: [min_lon, min_lat, max_lon, max_lat],
        source: "OSRM".to_string(),
    })
}

fn parse_geometry(value: &Value) -> Result<Vec<[f64; 2]>, String> {
    let points = value
        .as_array()
        .ok_or_else(|| "Geometría de ruta no válida".to_string())?;
    let mut geometry = Vec::with_capacity(points.len());
    for point in points {
        let Some(coords) = point.as_array() else {
            continue;
        };
        let (Some(lon), Some(lat)) = (coords.first().and_then(Value::as_f64), coords.get(1).and_then(Value::as_f64)) else {
            continue;
        };
        geometry.push([lon, lat]);
    }
    Ok(geometry)
}

fn build_instruction(step: &Value, name: &str) -> (String, String) {
    let kind = step["maneuver"]["type"].as_str().unwrap_or("continue");
    let modifier = step["maneuver"]["modifier"].as_str().unwrap_or("");
    let road = if name.trim().is_empty() {
        String::new()
    } else {
        format!(" por {name}")
    };
    let direction = match modifier {
        "left" => "izquierda",
        "right" => "derecha",
        "sharp left" => "izquierda cerrada",
        "sharp right" => "derecha cerrada",
        "slight left" => "ligeramente a la izquierda",
        "slight right" => "ligeramente a la derecha",
        "uturn" => "da la vuelta",
        "straight" => "recto",
        _ => "",
    };

    match kind {
        "depart" => (
            if name.trim().is_empty() {
                "Comienza el recorrido".to_string()
            } else {
                format!("Sal hacia {name}")
            },
            "depart".to_string(),
        ),
        "arrive" => ("Llegaste a tu destino".to_string(), "arrive".to_string()),
        "turn" | "end of road" => {
            if direction.is_empty() {
                (format!("Continúa{road}"), "straight".to_string())
            } else {
                (
                    format!("Gira a la {direction}{road}"),
                    format!("turn-{}", modifier_key(modifier)),
                )
            }
        }
        "new name" | "continue" => (format!("Continúa{road}"), "straight".to_string()),
        "merge" => (format!("Incorpórate{road}"), "merge".to_string()),
        "fork" => (
            if direction.is_empty() {
                format!("Continúa{road}")
            } else {
                format!("Mantente a la {direction}{road}")
            },
            format!("fork-{}", modifier_key(modifier)),
        ),
        "on ramp" => (format!("Incorpórate a la vía{road}"), "ramp".to_string()),
        "off ramp" => (
            format!("Toma la salida{road}"),
            format!("exit-{}", modifier_key(modifier)),
        ),
        "roundabout" | "rotary" | "roundabout turn" | "exit roundabout" | "exit rotary" => {
            let exit = step["maneuver"]["exit"].as_u64().unwrap_or(1);
            (
                format!("En la rotonda, toma la salida {exit}{road}"),
                "roundabout".to_string(),
            )
        }
        "use lane" => (format!("Continúa{road}"), "straight".to_string()),
        _ => (format!("Continúa{road}"), "straight".to_string()),
    }
}

fn modifier_key(modifier: &str) -> &'static str {
    match modifier {
        "left" => "left",
        "right" => "right",
        "sharp left" => "sharp-left",
        "sharp right" => "sharp-right",
        "slight left" => "slight-left",
        "slight right" => "slight-right",
        "uturn" => "uturn",
        _ => "straight",
    }
}

#[tauri::command]
pub async fn get_weather(
    state: tauri::State<'_, AppState>,
    lat: f64,
    lon: f64,
    name: Option<String>,
) -> Result<Weather, String> {
    let key = format!("weather:{lat:.2}:{lon:.2}");
    if let Some(value) = cache_get(state.inner(), &key, Duration::from_secs(600)) {
        if let Ok(weather) = serde_json::from_value::<Weather>(value) {
            return Ok(weather);
        }
    }

    let params = vec![
        ("latitude", lat.to_string()),
        ("longitude", lon.to_string()),
        ("timezone", "auto".to_string()),
        ("forecast_days", "7".to_string()),
        (
            "current",
            "temperature_2m,apparent_temperature,is_day,precipitation,weather_code,relative_humidity_2m,wind_speed_10m,wind_direction_10m".to_string(),
        ),
        (
            "hourly",
            "temperature_2m,weather_code,precipitation_probability".to_string(),
        ),
        (
            "daily",
            "weather_code,temperature_2m_max,temperature_2m_min,sunrise,sunset,precipitation_probability_max,uv_index_max".to_string(),
        ),
    ];

    let result = get_json(state.inner(), "https://api.open-meteo.com/v1/forecast", &params)
        .await
        .and_then(|value| parse_weather(&value, lat, lon, name.as_deref()));

    match result {
        Ok(weather) => {
            cache_put(
                &state,
                key,
                serde_json::to_value(&weather).unwrap_or(Value::Null),
            );
            Ok(weather)
        }
        Err(error) => {
            if let Some(value) = cache_get_stale(state.inner(), &key) {
                if let Ok(mut weather) = serde_json::from_value::<Weather>(value) {
                    weather.stale = true;
                    return Ok(weather);
                }
            }
            Err(format!("No se pudo obtener el clima: {error}"))
        }
    }
}

fn number(array: &Value, index: usize) -> f64 {
    array
        .as_array()
        .and_then(|values| values.get(index))
        .and_then(Value::as_f64)
        .unwrap_or(0.0)
}

fn text(array: &Value, index: usize) -> String {
    array
        .as_array()
        .and_then(|values| values.get(index))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

fn parse_weather(value: &Value, lat: f64, lon: f64, name: Option<&str>) -> Result<Weather, String> {
    let current = &value["current"];
    if current.is_null() {
        return Err("El servicio no devolvió datos actuales".to_string());
    }
    let current = WeatherCurrent {
        time: current["time"].as_str().unwrap_or("").to_string(),
        temp_c: current["temperature_2m"].as_f64().unwrap_or(0.0),
        feels_c: current["apparent_temperature"].as_f64().unwrap_or(0.0),
        code: current["weather_code"].as_u64().unwrap_or(0) as u32,
        is_day: current["is_day"].as_u64().unwrap_or(1) == 1,
        wind_kmh: current["wind_speed_10m"].as_f64().unwrap_or(0.0),
        wind_dir: current["wind_direction_10m"].as_f64().unwrap_or(0.0),
        humidity: current["relative_humidity_2m"].as_f64().unwrap_or(0.0),
        precip_mm: current["precipitation"].as_f64().unwrap_or(0.0),
    };

    let hourly_value = &value["hourly"];
    let hourly_times = &hourly_value["time"];
    let count = hourly_times.as_array().map(|a| a.len()).unwrap_or(0).min(48);
    let mut hourly = Vec::with_capacity(count);
    for index in 0..count {
        hourly.push(WeatherHour {
            time: text(hourly_times, index),
            temp_c: number(&hourly_value["temperature_2m"], index),
            code: number(&hourly_value["weather_code"], index) as u32,
            precip_prob: number(&hourly_value["precipitation_probability"], index),
        });
    }

    let daily_value = &value["daily"];
    let daily_times = &daily_value["time"];
    let days = daily_times.as_array().map(|a| a.len()).unwrap_or(0).min(7);
    let mut daily = Vec::with_capacity(days);
    for index in 0..days {
        daily.push(WeatherDay {
            date: text(daily_times, index),
            min_c: number(&daily_value["temperature_2m_min"], index),
            max_c: number(&daily_value["temperature_2m_max"], index),
            code: number(&daily_value["weather_code"], index) as u32,
            precip_prob: number(&daily_value["precipitation_probability_max"], index),
            sunrise: text(&daily_value["sunrise"], index),
            sunset: text(&daily_value["sunset"], index),
            uv: number(&daily_value["uv_index_max"], index),
        });
    }

    Ok(Weather {
        current,
        hourly,
        daily,
        timezone: value["timezone"].as_str().unwrap_or("auto").to_string(),
        lat,
        lon,
        name: name.map(|s| s.to_string()).unwrap_or_else(|| "Tu ubicación".to_string()),
        updated_at: now_ms(),
        stale: false,
    })
}

#[tauri::command]
pub async fn search_nearby(
    state: tauri::State<'_, AppState>,
    category: String,
    lat: f64,
    lon: f64,
) -> Result<Vec<Place>, String> {
    let key = format!("near:{category}:{lat:.3}:{lon:.3}");
    if let Some(value) = cache_get(state.inner(), &key, Duration::from_secs(180)) {
        if let Ok(places) = serde_json::from_value::<Vec<Place>>(value) {
            return Ok(places);
        }
    }

    let Some(filters) = overpass_filters(&category) else {
        return Err("Categoría de lugar no compatible".to_string());
    };
    let mut body = String::new();
    for filter in filters {
        body.push_str(&format!("{filter}(around:6000,{lat},{lon});"));
    }
    let query = format!("[out:json][timeout:10];({body});out center tags 20;");
    let mut value = None;
    let mut last_error = String::new();
    for endpoint in ["https://overpass-api.de/api/interpreter"] {
        match get_json_timeout(
            state.inner(),
            endpoint,
            &[("data", query.clone())],
            5,
        )
        .await
        {
            Ok(response) => {
                value = Some(response);
                break;
            }
            Err(error) => last_error = error,
        }
    }
    if value.is_none() {
        let places = photon_nearby(state.inner(), &category, lat, lon).await.unwrap_or_default();
        cache_put(
            state.inner(),
            key,
            serde_json::to_value(&places).unwrap_or_else(|_| json!([])),
        );
        return Ok(places);
    }
    let value = value.unwrap();
    let _ = last_error;

    let mut places: Vec<Place> = Vec::new();
    let elements = value["elements"].as_array().cloned().unwrap_or_default();
    for element in elements {
        let (Some(place_lat), Some(place_lon)) = (
            element["lat"].as_f64().or_else(|| element["center"]["lat"].as_f64()),
            element["lon"].as_f64().or_else(|| element["center"]["lon"].as_f64()),
        ) else {
            continue;
        };
        let tags = &element["tags"];
        let name = tags["name"]
            .as_str()
            .or_else(|| tags["brand"].as_str())
            .or_else(|| tags["operator"].as_str())
            .unwrap_or_else(|| nearby_label(&category));
        let address = overpass_address(tags);
        let label = if address.is_empty() {
            format!("{} · {:.1} km", nearby_label(&category), haversine_m(lat, lon, place_lat, place_lon) / 1000.0)
        } else {
            address
        };
        let place = Place {
            id: format!(
                "osm-{}-{}",
                element["type"].as_str().unwrap_or("node"),
                element["id"].as_i64().unwrap_or(0)
            ),
            name: name.to_string(),
            label,
            lat: place_lat,
            lon: place_lon,
            category: category.clone(),
            distance_m: Some(haversine_m(lat, lon, place_lat, place_lon)),
        };
        if !places.iter().any(|existing| {
            (existing.lat - place.lat).abs() < 0.00005
                && (existing.lon - place.lon).abs() < 0.00005
        }) {
            places.push(place);
        }
    }
    places.sort_by(|a, b| {
        a.distance_m
            .unwrap_or(f64::MAX)
            .partial_cmp(&b.distance_m.unwrap_or(f64::MAX))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    places.truncate(12);

    cache_put(
        state.inner(),
        key,
        serde_json::to_value(&places).unwrap_or_else(|_| json!([])),
    );
    Ok(places)
}

fn overpass_filters(category: &str) -> Option<Vec<&'static str>> {
    Some(match category {
        "fuel" => vec![r#"nwr["amenity"="fuel"]"#],
        "restaurant" => vec![r#"nwr["amenity"="restaurant"]"#],
        "cafe" => vec![r#"nwr["amenity"="cafe"]"#],
        "attraction" => vec![
            r#"nwr["tourism"="attraction"]"#,
            r#"nwr["tourism"="museum"]"#,
            r#"nwr["historic"]"#,
        ],
        "parking" => vec![r#"nwr["amenity"="parking"]"#],
        "pharmacy" => vec![r#"nwr["amenity"="pharmacy"]"#],
        "hospital" => vec![r#"nwr["amenity"="hospital"]"#],
        "supermarket" => vec![r#"nwr["shop"="supermarket"]"#],
        "hotel" => vec![r#"nwr["tourism"="hotel"]"#],
        "charging" => vec![r#"nwr["amenity"="charging_station"]"#],
        "atm" => vec![r#"nwr["amenity"="atm"]"#, r#"nwr["amenity"="bank"]"#],
        "police" => vec![r#"nwr["amenity"="police"]"#],
        "beach" => vec![r#"nwr["natural"="beach"]"#],
        _ => return None,
    })
}

fn nearby_label(category: &str) -> &'static str {
    match category {
        "fuel" => "Gasolinera",
        "restaurant" => "Restaurante",
        "cafe" => "Cafetería",
        "attraction" => "Atracción",
        "parking" => "Aparcamiento",
        "pharmacy" => "Farmacia",
        "hospital" => "Hospital",
        "supermarket" => "Supermercado",
        "hotel" => "Hotel",
        "charging" => "Punto de recarga",
        "atm" => "Cajero",
        "police" => "Policía",
        "beach" => "Playa",
        _ => "Lugar",
    }
}

async fn photon_nearby(
    state: &AppState,
    category: &str,
    lat: f64,
    lon: f64,
) -> Result<Vec<Place>, String> {
    let queries: &[&str] = match category {
        "fuel" => &["gas station", "gasolinera", "PTT", "Bangchak"],
        "attraction" => &["tourist attraction", "museum", "temple", "monument"],
        "restaurant" => &["restaurant"],
        "cafe" => &["cafe", "coffee"],
        "parking" => &["parking"],
        "pharmacy" => &["pharmacy"],
        "hospital" => &["hospital"],
        "supermarket" => &["supermarket"],
        "hotel" => &["hotel"],
        "charging" => &["charging station", "EV charger"],
        "atm" => &["atm", "bank"],
        "police" => &["police"],
        "beach" => &["beach"],
        _ => &["place"],
    };

    let mut places: Vec<Place> = Vec::new();
    for query in queries {
        let Ok(results) = photon_search(state, query, Some(lat), Some(lon), 12).await else {
            continue;
        };
        for mut place in results {
            let distance = haversine_m(lat, lon, place.lat, place.lon);
            if distance > 50_000.0 {
                continue;
            }
            place.distance_m = Some(distance);
            if !places.iter().any(|existing| {
                (existing.lat - place.lat).abs() < 0.0001
                    && (existing.lon - place.lon).abs() < 0.0001
            }) {
                places.push(place);
            }
        }
        if places.len() >= 8 {
            break;
        }
    }
    places.sort_by(|a, b| {
        a.distance_m
            .unwrap_or(f64::MAX)
            .partial_cmp(&b.distance_m.unwrap_or(f64::MAX))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    places.truncate(12);
    Ok(places)
}

fn overpass_address(tags: &Value) -> String {
    let street = tags["addr:street"].as_str().unwrap_or("");
    let number = tags["addr:housenumber"].as_str().unwrap_or("");
    let city = tags["addr:city"].as_str().unwrap_or("");
    let mut parts: Vec<String> = Vec::new();
    let street_line = if street.is_empty() {
        String::new()
    } else if number.is_empty() {
        street.to_string()
    } else {
        format!("{street} {number}")
    };
    if !street_line.is_empty() {
        parts.push(street_line);
    }
    if !city.is_empty() {
        parts.push(city.to_string());
    }
    parts.join(", ")
}

fn haversine_m(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let radius = 6_371_000.0;
    let phi1 = lat1.to_radians();
    let phi2 = lat2.to_radians();
    let dphi = (lat2 - lat1).to_radians();
    let dlambda = (lon2 - lon1).to_radians();
    let a = (dphi / 2.0).sin().powi(2)
        + phi1.cos() * phi2.cos() * (dlambda / 2.0).sin().powi(2);
    2.0 * radius * a.sqrt().asin()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_spanish_turn_instruction() {
        let step = json!({
            "maneuver": { "type": "turn", "modifier": "left" },
            "name": "Calle Mayor"
        });
        let (instruction, maneuver) = build_instruction(&step, "Calle Mayor");
        assert_eq!(instruction, "Gira a la izquierda por Calle Mayor");
        assert_eq!(maneuver, "turn-left");
    }

    #[test]
    fn builds_roundabout_instruction() {
        let step = json!({
            "maneuver": { "type": "roundabout", "exit": 3 },
            "name": "Plaza"
        });
        let (instruction, maneuver) = build_instruction(&step, "Plaza");
        assert!(instruction.contains("salida 3"));
        assert_eq!(maneuver, "roundabout");
    }
}
