//! Núcleo de Clima: lugares guardados y pronóstico de Open-Meteo. Las coordenadas se envían redondeadas
//! a dos decimales (cerca de un kilómetro) y sin ningún dato de la persona.
use libilos_kit::{ahora, aviso, cache, config, emitir, escribir, hilo, jiff::{tz::TimeZone, Timestamp}, json, leer_json, red, servir, ubicacion, widget, Value, R};

const ID: &str = "org.libilos.Clima";
/// Código de la OMM → texto y dibujo.
fn estado(c: i64, dia: bool) -> (&'static str, &'static str) {
    match c {
        0 => ("Despejado", if dia { "sol" } else { "luna" }),
        1 => ("Casi despejado", if dia { "sol" } else { "luna" }),
        2 => ("Nubes y claros", if dia { "nubesol" } else { "nubeluna" }),
        3 => ("Nublado", "nube"),
        45 | 48 => ("Niebla", "niebla"),
        51..=57 => ("Llovizna", "llovizna"),
        61 | 80 => ("Lluvia ligera", "lluvia"),
        63 | 81 => ("Lluvia", "lluvia"),
        65 | 82 => ("Lluvia fuerte", "lluvia"),
        66 | 67 => ("Lluvia helada", "lluvia"),
        71..=77 | 85 | 86 => ("Nieve", "nieve"),
        95 => ("Tormenta", "rayo"),
        96 | 99 => ("Tormenta con granizo", "rayo"),
        _ => ("", "nube"),
    }
}
fn base(v: &str, d: &str) -> String {
    std::env::var(v).unwrap_or_else(|_| d.into())
}
fn lugares() -> Vec<Value> {
    leer_json(&config().join("clima.json"))["lugares"].as_array().cloned().unwrap_or_default()
}
fn unidad() -> String {
    leer_json(&config().join("clima.json"))["unidad"].as_str().unwrap_or("c").into()
}
fn escribir_json(p: &std::path::Path, v: &Value) -> R {
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    escribir(p, &v.to_string())
}
fn guardar(l: &[Value], u: &str) -> R {
    escribir_json(&config().join("clima.json"), &json!({"lugares": l, "unidad": u}))
}
fn archivo(id: &str) -> std::path::PathBuf {
    cache().join("clima").join(format!("{}.json", id.replace(['/', '.'], "_")))
}
fn n(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}
/// Convierte las columnas de Open-Meteo en filas listas para pintar.
fn ordenar(v: &Value, aire: &Value) -> Option<Value> {
    let (a, h, d) = (&v["current"], &v["hourly"], &v["daily"]);
    let t = a["time"].as_i64()?;
    let z = v["timezone"].as_str().and_then(|z| TimeZone::get(z).ok()).unwrap_or_else(TimeZone::system);
    let local = |s: i64, f: &str| Timestamp::from_second(s).unwrap_or_default().to_zoned(z.clone()).strftime(f).to_string();
    let e = estado(a["weather_code"].as_i64()?, a["is_day"] == 1);
    let ho = h["time"].as_array()?.iter().enumerate().filter(|(_, x)| x.as_i64() > Some(t - 3600)).take(25).map(|(i, x)| {
        let s = x.as_i64().unwrap_or(0);
        json!({"h": local(s, "%H").parse::<i64>().unwrap_or(0), "t": n(&h["temperature_2m"][i]), "i": estado(h["weather_code"][i].as_i64().unwrap_or(3), h["is_day"][i] == 1).1, "ll": n(&h["precipitation_probability"][i])})
    }).collect::<Vec<_>>();
    let di = d["time"].as_array()?.iter().enumerate().map(|(i, x)| {
        let s = x.as_i64().unwrap_or(0);
        let e = estado(d["weather_code"][i].as_i64().unwrap_or(3), true);
        let dia = Timestamp::from_second(s).unwrap_or_default().to_zoned(z.clone()).weekday().to_sunday_zero_offset();
        json!({"dia": dia, "max": n(&d["temperature_2m_max"][i]), "min": n(&d["temperature_2m_min"][i]), "i": e.1, "e": e.0, "ll": n(&d["precipitation_probability_max"][i]), "mm": n(&d["precipitation_sum"][i])})
    }).collect::<Vec<_>>();
    Some(json!({"hora": t, "t": n(&a["temperature_2m"]), "siente": n(&a["apparent_temperature"]), "humedad": n(&a["relative_humidity_2m"]), "viento": n(&a["wind_speed_10m"]), "rumbo": n(&a["wind_direction_10m"]), "presion": n(&a["surface_pressure"]), "e": e.0, "i": e.1, "dia": a["is_day"] == 1, "uv": n(&d["uv_index_max"][0]), "sale": d["sunrise"][0].as_i64().map(|s| local(s, "%H:%M")), "pone": d["sunset"][0].as_i64().map(|s| local(s, "%H:%M")), "aire": aire["current"]["us_aqi"], "horas": ho, "dias": di}))
}
fn pedir(l: &Value) -> R<Value> {
    let q = format!("latitude={:.2}&longitude={:.2}&timeformat=unixtime&timezone=auto", n(&l["lat"]), n(&l["lon"]));
    let v = red::json(&format!("{}/v1/forecast?{q}&forecast_days=10&current=temperature_2m,apparent_temperature,relative_humidity_2m,is_day,weather_code,wind_speed_10m,wind_direction_10m,surface_pressure&hourly=temperature_2m,precipitation_probability,weather_code,is_day&daily=weather_code,temperature_2m_max,temperature_2m_min,sunrise,sunset,uv_index_max,precipitation_sum,precipitation_probability_max", base("LIBILOS_METEO", "https://api.open-meteo.com")))?;
    // La calidad del aire es un añadido: si falla, el pronóstico se muestra igual.
    let a = red::json(&format!("{}/v1/air-quality?{q}&current=us_aqi", base("LIBILOS_METEO_AIRE", "https://air-quality-api.open-meteo.com"))).unwrap_or(Value::Null);
    let mut r = ordenar(&v, &a).ok_or("El pronóstico llegó incompleto. Prueba más tarde.")?;
    r["visto"] = json!(ahora());
    let _ = escribir_json(&archivo(l["id"].as_str().unwrap_or("x")), &r);
    Ok(r)
}
fn grados(x: f64, u: &str) -> String {
    format!("{:.0}°", if u == "f" { x * 1.8 + 32.0 } else { x }).replace("-0°", "0°")
}
fn ofrecer() -> R {
    let Some(l) = lugares().first().cloned() else {
        return widget::poner("clima", ID, json!({"ahora": {"nombre": "Clima", "forma": "dato", "titulo": "Clima", "valor": "", "detalle": "Toca para elegir una ciudad", "c": 2, "f": 2}}));
    };
    let (v, u) = (leer_json(&archivo(l["id"].as_str().unwrap_or("x"))), unidad());
    if v["t"].is_null() {
        return Ok(());
    }
    let d = &v["dias"][0];
    widget::poner("clima", ID, json!({"ahora": {"nombre": "Clima", "forma": "dato", "titulo": l["nombre"], "valor": grados(n(&v["t"]), &u), "detalle": format!("{}, {} a {}", v["e"].as_str().unwrap_or_default(), grados(n(&d["min"]), &u), grados(n(&d["max"]), &u)), "trazo": dibujo(v["i"].as_str().unwrap_or("nube")), "c": 2, "f": 2}}))
}
pub fn dibujo(i: &str) -> &'static str {
    match i {
        "sol" => "M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM12 2.500v2M12 19.500v2M2.500 12h2M19.500 12h2M5.300 5.300l1.400 1.400M17.300 17.300l1.400 1.400M18.700 5.300l-1.400 1.400M6.700 17.300l-1.400 1.400",
        "luna" => "M19 14.500A7.500 7.500 0 0 1 9.500 5a7.500 7.500 0 1 0 9.500 9.500z",
        "nubesol" => "M8 9.500a4 4 0 1 1 7.500 2M9 19h8a3.300 3.300 0 0 0 .3-6.600A5 5 0 0 0 8 13a3 3 0 0 0 1 6zM11 2.500v1M5 5l.7.7M17 5l-.7.7",
        "nubeluna" => "M20 8.500A4.500 4.500 0 0 1 14.500 3a4.500 4.500 0 0 0-3 4.500M8 20h8a3.500 3.500 0 0 0 .4-7A5.300 5.300 0 0 0 6.500 14 3 3 0 0 0 8 20z",
        "niebla" => "M7 13a3 3 0 0 1 0-6 5 5 0 0 1 9.500-.5A3.300 3.300 0 0 1 17 13M4 16.500h16M7 20h10",
        "llovizna" => "M7 14a3.300 3.300 0 0 1 0-6.600 5.500 5.500 0 0 1 10.500-.4A3.600 3.600 0 0 1 17 14zM9 17.500v.5M12 19v.5M15 17.500v.5",
        "lluvia" => "M7 14a3.300 3.300 0 0 1 0-6.600 5.500 5.500 0 0 1 10.500-.4A3.600 3.600 0 0 1 17 14zM8.500 17l-1 3M12.500 17l-1 3M16.500 17l-1 3",
        "nieve" => "M7 14a3.300 3.300 0 0 1 0-6.600 5.500 5.500 0 0 1 10.500-.4A3.600 3.600 0 0 1 17 14zM8 18h.01M12 17h.01M16 18h.01M10 21h.01M14 21h.01",
        "rayo" => "M7 14a3.300 3.300 0 0 1 0-6.600 5.500 5.500 0 0 1 10.500-.4A3.600 3.600 0 0 1 17 14M13 11l-3 5h4l-2 5",
        _ => "M8 19h8.500a3.800 3.800 0 0 0 .4-7.600A6 6 0 0 0 5.500 13 3.200 3.200 0 0 0 8 19z",
    }
}
fn publicar() {
    let l: Vec<Value> = lugares().into_iter().map(|mut l| {
        l["v"] = leer_json(&archivo(l["id"].as_str().unwrap_or("x")));
        l
    }).collect();
    emitir(json!({"t": "lugares", "v": l, "unidad": unidad()}));
    let _ = ofrecer();
}
fn refrescar(fuerza: bool) {
    hilo(move || {
        let mut mal = None;
        for l in lugares() {
            let v = leer_json(&archivo(l["id"].as_str().unwrap_or("x")))["visto"].as_i64().unwrap_or(0);
            if fuerza || ahora() - v > 1200 {
                if let Err(x) = pedir(&l) {
                    mal = Some(x);
                    break;
                }
            }
        }
        publicar();
        emitir(json!({"t": "listo", "error": mal}));
    });
}
fn agregar(id: String, nombre: &str, region: &str, lat: f64, lon: f64) -> R {
    let (mut l, u) = (lugares(), unidad());
    let nuevo = json!({"id": id, "nombre": nombre, "region": region, "lat": lat, "lon": lon});
    match l.iter_mut().find(|x| x["id"] == id) {
        Some(x) => *x = nuevo,
        None if id == "aqui" => l.insert(0, nuevo),
        None => l.push(nuevo),
    }
    guardar(&l, &u)
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--actualiza") {
        if let Some(l) = lugares().first() {
            if let Err(x) = pedir(l) {
                eprintln!("{x}");
            }
        }
        let _ = ofrecer();
        return;
    }
    for i in ["sol", "luna", "nubesol", "nubeluna", "nube", "niebla", "llovizna", "lluvia", "nieve", "rayo"] {
        emitir(json!({"t": "dibujo", "k": i, "d": dibujo(i)}));
    }
    publicar();
    refrescar(false);
    servir(|o, m| {
        let s = |k: &str| m[k].as_str().unwrap_or_default().to_string();
        match o {
            "refrescar" => refrescar(m["fuerza"] == true),
            "buscar" => {
                let q = s("q");
                hilo(move || match red::json(&format!("{}/v1/search?name={}&count=12&language=es&format=json", base("LIBILOS_METEO_LUGAR", "https://geocoding-api.open-meteo.com"), red::codificar(&q))) {
                    Ok(v) => emitir(json!({"t": "hallados", "q": q, "v": v["results"].as_array().into_iter().flatten().map(|x| {
                        let r = [x["admin1"].as_str(), x["country"].as_str()].into_iter().flatten().collect::<Vec<_>>().join(", ");
                        json!({"id": x["id"].to_string(), "nombre": x["name"], "region": r, "lat": x["latitude"], "lon": x["longitude"]})
                    }).collect::<Vec<_>>()})),
                    Err(x) => emitir(json!({"t": "hallados", "q": q, "v": [], "error": x})),
                });
            }
            "agregar" => {
                agregar(s("id"), &s("nombre"), &s("region"), n(&m["lat"]), n(&m["lon"]))?;
                publicar();
                refrescar(false);
            }
            "aqui" => hilo(|| {
                aviso("Buscando tu ubicación. Tras reiniciar puede tardar unos minutos.");
                let r = ubicacion::primera(ID, 8, std::time::Duration::from_secs(300)).and_then(|l| {
                    let r = |x: f64| (x * 100.0).round() / 100.0;
                    agregar("aqui".into(), "Mi ubicación", "", r(l.lat), r(l.lon))
                });
                match r {
                    Ok(()) => {
                        publicar();
                        refrescar(true);
                        emitir(json!({"t": "aqui"}));
                    }
                    Err(x) => aviso(&x),
                }
            }),
            "quitar" | "primero" => {
                let (mut l, id) = (lugares(), s("id"));
                let i = l.iter().position(|x| x["id"] == id).ok_or("Ese lugar ya no está.")?;
                let x = l.remove(i);
                if o == "primero" {
                    l.insert(0, x);
                } else {
                    let _ = std::fs::remove_file(archivo(&id));
                }
                guardar(&l, &unidad())?;
                publicar();
            }
            "unidad" => {
                guardar(&lugares(), &s("v"))?;
                publicar();
            }
            _ => return Err(format!("orden desconocida: {o}")),
        }
        Ok(())
    });
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn ordena_el_pronostico() {
        let v = json!({"timezone": "America/Mexico_City", "current": {"time": 1798274700, "temperature_2m": 11.4, "weather_code": 0, "is_day": 0}, "hourly": {"time": [1798264800, 1798272000, 1798275600], "temperature_2m": [9.0, 10.0, 11.0], "weather_code": [0, 2, 61], "is_day": [0, 0, 0], "precipitation_probability": [0, 5, 60]}, "daily": {"time": [1798264800], "weather_code": [95], "temperature_2m_max": [22.0], "temperature_2m_min": [-0.4], "sunrise": [1798289100], "sunset": [1798329000]}});
        let r = ordenar(&v, &Value::Null).unwrap();
        assert_eq!((r["i"].as_str(), r["horas"].as_array().unwrap().len(), r["horas"][1]["i"].as_str()), (Some("luna"), 2, Some("lluvia")));
        assert_eq!((r["dias"][0]["e"].as_str(), r["dias"][0]["dia"].as_i64(), r["sale"].as_str()), (Some("Tormenta"), Some(6), Some("06:45")));
        assert_eq!((grados(-0.4, "c"), grados(20.0, "f")), ("0°".into(), "68°".into()));
        assert!(ordenar(&json!({"error": true}), &Value::Null).is_none());
    }
}
