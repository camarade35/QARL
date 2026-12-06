use serde::Serialize;
use std::collections::HashMap;
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Component, Path, PathBuf};
const MAX_ACD_SIZE: u64 = 128 * 1024 * 1024;
const MAX_ENTRY_SIZE: usize = 16 * 1024 * 1024;
const CSP_KN5_ENCRYPTION_MARKER: &[u8] = b"__AC_SHADERS_PATCH_KN5ENC_v1__";

pub(crate) fn safe_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.ends_with(['.', ' '])
        && !name.contains(['\\', '/', ':', '\0'])
        && Path::new(name).components().all(|c| matches!(c, Component::Normal(_)))
}

pub(crate) fn tool_data(ac: &Path) -> Result<PathBuf, String> {
    let tool = ac.join("extension").join("lua").join("tools").join("csp-traffic-tool");
    if !tool.join("tool.lua").is_file() || !tool.join("manifest.ini").is_file() {
        return Err("Traffic Planner n'est pas installé ou est incomplet.".into());
    }
    let data = tool.join("data");
    let metadata = fs::symlink_metadata(&data).map_err(|e| format!("Lecture de {} : {e}", data.display()))?;
    if !metadata.file_type().is_dir() {
        return Err(format!("Le dossier {} n'est pas un dossier ordinaire.", data.display()));
    }
    Ok(data)
}

fn output_names(id: &str) -> Result<[String; 4], String> {
    if !safe_name(id) { return Err("Identifiant de voiture invalide.".into()); }
    Ok([format!("{id}.kn5"), format!("{id}_lod.kn5"), format!("{id}_collider.kn5"), format!("{id}.json")])
}

#[tauri::command]
pub fn traffic_car_existing(ac_path: String, car_id: String) -> Result<Vec<String>, String> {
    let data = tool_data(Path::new(&ac_path))?;
    existing_in(&data, &car_id)
}

fn existing_in(data: &Path, car_id: &str) -> Result<Vec<String>, String> {
    let mut existing = Vec::new();
    for name in output_names(car_id)? {
        match fs::symlink_metadata(data.join(&name)) {
            Ok(meta) if meta.file_type().is_file() => existing.push(name),
            Ok(_) => return Err(format!("La destination {} n'est pas un fichier ordinaire.", data.join(name).display())),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("Lecture de {} : {error}", data.join(name).display())),
        }
    }
    Ok(existing)
}

pub(crate) fn list_cars(data: &Path) -> Result<Vec<String>, String> {
    let mut ids = Vec::new();
    for entry in fs::read_dir(data).map_err(|e| format!("Lecture de {} : {e}", data.display()))? {
        let entry = entry.map_err(|e| format!("Lecture du dossier Traffic : {e}"))?;
        let path = entry.path();
        if !path.extension().is_some_and(|ext| ext == "json") { continue; }
        let metadata = fs::symlink_metadata(&path).map_err(|e| format!("Lecture de {} : {e}", path.display()))?;
        if !metadata.file_type().is_file() { return Err(format!("{} n'est pas un fichier ordinaire.", path.display())); }
        let id = path.file_stem().and_then(|s| s.to_str()).ok_or_else(|| format!("Nom invalide : {}", path.display()))?;
        if !safe_name(id) { return Err(format!("Nom invalide : {}", path.display())); }
        ids.push(id.to_string());
    }
    ids.sort_by_key(|id| id.to_lowercase());
    Ok(ids)
}

#[tauri::command]
pub fn list_traffic_cars(ac_path: String) -> Result<Vec<String>, String> {
    let _guard = super::csp_modes::TRAFFIC_TOOL_LOCK.lock().map_err(|e| format!("Verrouillage Traffic : {e}"))?;
    list_cars(&tool_data(Path::new(&ac_path))?)
}

fn remove_car(ac: &Path, id: &str, approved_existing: &[String]) -> Result<(), String> {
    let _guard = super::csp_modes::TRAFFIC_TOOL_LOCK.lock().map_err(|e| format!("Verrouillage Traffic : {e}"))?;
    let data = tool_data(ac)?;
    let names = output_names(id)?;
    let existing = traffic_car_existing(ac.to_string_lossy().to_string(), id.to_string())?;
    if !existing.contains(&names[3]) || existing.len() != approved_existing.len()
        || existing.iter().any(|name| !approved_existing.contains(name)) {
        return Err("Les fichiers existants ont changé ; recommence l'opération.".into());
    }
    for other in list_cars(&data)? {
        let path = data.join(format!("{other}.json"));
        let bytes = fs::read(&path).map_err(|e| format!("Lecture de {} : {e}", path.display()))?;
        let value: serde_json::Value = serde_json::from_slice(&bytes)
            .map_err(|e| format!("Lecture de {} : {e}", path.display()))?;
        for (index, key) in ["main", "lod", "collider"].iter().enumerate() {
            let name = value.get(key).and_then(|v| v.as_str())
                .ok_or_else(|| format!("Champ {key} invalide dans {}.", path.display()))?;
            if other == id && !name.eq_ignore_ascii_case(&names[index]) {
                return Err(format!("La définition {id} utilise des noms de modèles non standard ; aucune suppression effectuée."));
            }
            if other != id && existing.iter().take(3).any(|file| file.eq_ignore_ascii_case(name)) {
                return Err(format!("Le modèle {name} est aussi utilisé par {other} ; aucune suppression effectuée."));
            }
        }
    }
    let staging = tempfile::Builder::new().prefix(".qarl-traffic-delete-").tempdir_in(&data)
        .map_err(|e| format!("Création temporaire : {e}"))?;
    let mut moved = Vec::new();
    for name in &existing {
        if let Err(error) = fs::rename(data.join(name), staging.path().join(name)) {
            let mut errors = Vec::new();
            for old in moved.iter().rev() {
                if let Err(e) = fs::rename(staging.path().join(old), data.join(old)) {
                    errors.push(format!("{old} : {e}"));
                }
            }
            if !errors.is_empty() {
                let path = staging.keep();
                return Err(format!("Suppression de {name} : {error}. Restauration incomplète : {}. Fichiers conservés dans {}.", errors.join("; "), path.display()));
            }
            return Err(format!("Suppression de {name} : {error}"));
        }
        moved.push(name);
    }
    staging.close().map_err(|e| format!("Suppression des fichiers temporaires Traffic : {e}"))?;
    Ok(())
}

#[tauri::command]
pub async fn remove_traffic_car(ac_path: String, car_id: String, approved_existing: Vec<String>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || remove_car(Path::new(&ac_path), &car_id, &approved_existing))
        .await.map_err(|e| format!("Suppression Traffic interrompue : {e}"))?
}

fn acd_key(id: &str) -> Result<Vec<u8>, String> {
    let name = id.to_ascii_lowercase();
    let chars = name.as_bytes();
    if chars.is_empty() || chars.iter().any(|b| !b.is_ascii() || *b == 0) {
        return Err("Nom de dossier incompatible avec la lecture ACD.".into());
    }
    let mut a = [0i32; 8];
    a[3] = 0x1683;
    a[4] = 66;
    a[5] = 101;
    a[6] = 171;
    for &b in chars { a[0] = a[0].wrapping_add(b as i32); }
    for i in (0..chars.len().saturating_sub(1)).step_by(2) {
        a[1] = a[1].wrapping_mul(chars[i] as i32).wrapping_sub(chars[i + 1] as i32);
    }
    for i in (1..chars.len().saturating_sub(3)).step_by(3) {
        a[2] = (a[2].wrapping_mul(chars[i] as i32) / (chars[i + 1] as i32 + 27))
            .wrapping_sub(27).wrapping_sub(chars[i - 1] as i32);
    }
    for &b in chars.iter().skip(1) { a[3] = a[3].wrapping_sub(b as i32); }
    for i in (1..chars.len().saturating_sub(4)).step_by(4) {
        a[4] = (chars[i] as i32 + 15).wrapping_mul(a[4]).wrapping_mul(chars[i - 1] as i32 + 15).wrapping_add(22);
    }
    for i in (0..chars.len().saturating_sub(2)).step_by(2) {
        a[5] = a[5].wrapping_sub(chars[i] as i32);
        a[6] %= chars[i] as i32;
    }
    for i in 0..chars.len().saturating_sub(1) {
        a[7] = a[7] / chars[i] as i32 + chars[i + 1] as i32;
    }
    Ok(a.iter().map(|n| (n & 255).to_string()).collect::<Vec<_>>().join("-").into_bytes())
}

fn read_i32(reader: &mut Cursor<&[u8]>) -> Result<i32, String> {
    let mut bytes = [0; 4];
    reader.read_exact(&mut bytes).map_err(|_| "Archive ACD tronquée ou non prise en charge.".to_string())?;
    Ok(i32::from_le_bytes(bytes))
}

fn read_acd(path: &Path, id: &str) -> Result<HashMap<String, Vec<u8>>, String> {
    let size = fs::metadata(path).map_err(|e| format!("Lecture de {} : {e}", path.display()))?.len();
    if size > MAX_ACD_SIZE { return Err("Archive ACD trop volumineuse.".into()); }
    let bytes = fs::read(path).map_err(|e| format!("Lecture de {} : {e}", path.display()))?;
    let mut reader = Cursor::new(bytes.as_slice());
    let key = acd_key(id)?;
    let mut entries = HashMap::new();
    if bytes.len() < 4 { return Err("Archive ACD vide ou tronquée.".into()); }
    if i32::from_le_bytes(bytes[0..4].try_into().map_err(|_| "Archive ACD tronquée.")?) == -1111 {
        read_i32(&mut reader)?;
        read_i32(&mut reader)?;
    }
    while (reader.position() as usize) < bytes.len() {
        let length = usize::try_from(read_i32(&mut reader)?).map_err(|_| "Nom ACD invalide.")?;
        if length == 0 || length > 1024 { return Err("Nom de fichier ACD invalide.".into()); }
        let mut name = vec![0; length];
        reader.read_exact(&mut name).map_err(|_| "Archive ACD tronquée.")?;
        let name = String::from_utf8(name).map_err(|_| "Nom de fichier ACD non pris en charge.")?.to_ascii_lowercase();
        let size = usize::try_from(read_i32(&mut reader)?).map_err(|_| "Taille ACD invalide.")?;
        if size > MAX_ENTRY_SIZE || size.checked_mul(4).is_none_or(|n| n > bytes.len().saturating_sub(reader.position() as usize)) {
            return Err("Archive ACD corrompue, trop volumineuse ou non prise en charge.".into());
        }
        let mut decrypted = Vec::with_capacity(size);
        for i in 0..size {
            let mut word = [0; 4];
            reader.read_exact(&mut word).map_err(|_| "Archive ACD tronquée.")?;
            decrypted.push(word[0].wrapping_sub(key[i % key.len()]));
        }
        if entries.insert(name, decrypted).is_some() { return Err("Fichier en double dans l'archive ACD.".into()); }
    }
    Ok(entries)
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap_or_else(|_| encoding_rs::WINDOWS_1252.decode(bytes).0.into_owned())
}

fn read_data(car: &Path, id: &str) -> Result<HashMap<String, String>, String> {
    let dir = car.join("data");
    let mut result = HashMap::new();
    let wanted = ["lods.ini", "car.ini", "suspensions.ini", "tyres.ini", "lights.ini"];
    if dir.is_dir() {
        for name in wanted {
            match fs::read(dir.join(name)) {
                Ok(bytes) => { result.insert(name.to_string(), text(&bytes)); }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(format!("Lecture de {} : {e}", dir.join(name).display())),
            }
        }
    } else {
        let entries = read_acd(&car.join("data.acd"), id)?;
        for name in wanted {
            if let Some(bytes) = entries.get(name) { result.insert(name.to_string(), text(bytes)); }
        }
    }
    let lods = result.get("lods.ini").ok_or("lods.ini est absent ou illisible ; l'archive peut être protégée ou non prise en charge.")?;
    if ini_value(lods, "LOD_0", "FILE").is_none() {
        return Err("LOD_0 est absent ou illisible ; l'archive peut être protégée ou non prise en charge.".into());
    }
    Ok(result)
}

fn source_models(car: &Path, values: &HashMap<String, String>) -> Result<[PathBuf; 3], String> {
    let lods = values.get("lods.ini").ok_or("lods.ini introuvable.")?;
    let main = ini_value(lods, "LOD_0", "FILE").ok_or("LOD_0 manquant.")?;
    let lod = ini_value(lods, "LOD_1", "FILE").unwrap_or_else(|| main.clone());
    if !safe_name(&main) || !safe_name(&lod) { return Err("Nom de fichier KN5 invalide dans lods.ini.".into()); }
    let sources = [car.join(main), car.join(lod), car.join("collider.kn5")];
    for source in &sources {
        if !source.is_file() { return Err(format!("Modèle manquant : {}", source.display())); }
    }
    Ok(sources)
}

fn has_csp_encryption_marker(mut reader: impl Read) -> std::io::Result<bool> {
    let mut buffer = vec![0; 64 * 1024 + CSP_KN5_ENCRYPTION_MARKER.len() - 1];
    let mut retained = 0;
    loop {
        let count = reader.read(&mut buffer[retained..])?;
        if count == 0 { return Ok(false); }
        let length = retained + count;
        if buffer[..length].windows(CSP_KN5_ENCRYPTION_MARKER.len()).any(|part| part == CSP_KN5_ENCRYPTION_MARKER) {
            return Ok(true);
        }
        retained = length.min(CSP_KN5_ENCRYPTION_MARKER.len() - 1);
        buffer.copy_within(length - retained..length, 0);
    }
}

fn protected_models(ac: &Path, id: &str) -> Result<Vec<String>, String> {
    output_names(id)?;
    let car = ac.join("content").join("cars").join(id);
    if !car.is_dir() { return Err(format!("Voiture introuvable : {id}")); }
    let values = read_data(&car, id)?;
    let mut found = Vec::new();
    for source in source_models(&car, &values)? {
        let file = fs::File::open(&source).map_err(|e| format!("Lecture de {} : {e}", source.display()))?;
        if has_csp_encryption_marker(file).map_err(|e| format!("Lecture de {} : {e}", source.display()))? {
            let name = source.file_name().and_then(|s| s.to_str()).ok_or("Nom de modèle invalide.")?;
            if !found.iter().any(|existing| existing == name) { found.push(name.to_string()); }
        }
    }
    Ok(found)
}

#[tauri::command]
pub async fn traffic_car_protected_models(ac_path: String, car_id: String) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || protected_models(Path::new(&ac_path), &car_id))
        .await.map_err(|e| format!("Vérification Traffic interrompue : {e}"))?
}

fn ini_value(content: &str, section: &str, key: &str) -> Option<String> {
    let mut current = "";
    for line in content.lines() {
        let line = line.trim().trim_start_matches('\u{feff}');
        if line.starts_with('[') && line.ends_with(']') {
            current = &line[1..line.len()-1];
        } else if current.eq_ignore_ascii_case(section) && !line.starts_with(';') {
            if let Some((name, value)) = line.split_once('=') {
                if name.trim().eq_ignore_ascii_case(key) {
                    return Some(value.split(';').next().unwrap_or("").trim().to_string());
                }
            }
        }
    }
    None
}

#[derive(Serialize)]
pub struct TrafficCarDefault {
    file: String,
    section: String,
    key: String,
    fallback: f64,
}

fn number(data: &HashMap<String, String>, file: &str, section: &str, key: &str, fallback: f64, defaults: &mut Vec<TrafficCarDefault>) -> f64 {
    let value = data.get(file).and_then(|s| ini_value(s, section, key)).and_then(|v| v.parse::<f64>().ok());
    match value {
        Some(v) if v.is_finite() && v > 0.0 => v,
        _ => { defaults.push(TrafficCarDefault { file: file.into(), section: section.into(), key: key.into(), fallback }); fallback }
    }
}

fn lights(content: Option<&String>) -> serde_json::Value {
    let mut headlights = Vec::new();
    let mut rear = Vec::new();
    let mut brakes = Vec::new();
    if let Some(content) = content {
        let mut section = String::new();
        for line in content.lines() {
            let line = line.trim();
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len()-1].to_ascii_uppercase();
            } else if let Some((key, name)) = line.split_once('=') {
                if !key.trim().eq_ignore_ascii_case("NAME") { continue; }
                let name = name.split(';').next().unwrap_or("").trim();
                if name.is_empty() { continue; }
                let normalized = name.to_ascii_lowercase();
                if section.starts_with("BRAKE_") { brakes.push(name.to_string()); }
                else if section.starts_with("LIGHT_") && (normalized.contains("head") || normalized.contains("front") || normalized.contains("beam")) { headlights.push(name.to_string()); }
                else if section.starts_with("LIGHT_") && (normalized.contains("rear") || normalized.contains("tail")) { rear.push(name.to_string()); }
            }
        }
    }
    serde_json::json!({ "headlights": headlights, "rear": rear, "brakes": brakes })
}

#[derive(Serialize)]
pub struct TrafficCarResult {
    defaults: Vec<TrafficCarDefault>,
}

pub(crate) fn install_car_in(ac: &Path, id: &str, approved_existing: &[String], data_dir: &Path) -> Result<TrafficCarResult, String> {
    let names = output_names(id)?;
    let car = ac.join("content").join("cars").join(id);
    if !car.is_dir() { return Err(format!("Voiture introuvable : {id}")); }
    let values = read_data(&car, id)?;
    let sources = source_models(&car, &values)?;
    let mut defaults = Vec::new();
    let mass = number(&values, "car.ini", "BASIC", "TOTALMASS", 1500.0, &mut defaults);
    let wheelbase = number(&values, "suspensions.ini", "BASIC", "WHEELBASE", 2.6, &mut defaults);
    let track = number(&values, "suspensions.ini", "FRONT", "TRACK", 1.5, &mut defaults);
    let radius = number(&values, "tyres.ini", "FRONT", "RADIUS", 0.33, &mut defaults);
    let definition = serde_json::json!({
        "main": names[0], "lod": names[1], "collider": names[2],
        "color": "modern", "maxSpeed": 120, "dynamic": 0.8,
        "dimensions": { "width": 1.6, "fakeShadowZ": 2.4, "turningOffset": 2.3, "wheelRadius": radius, "front": 0.5, "rear": 4.0, "fakeShadowX": 1.15 },
        "lights": lights(values.get("lights.ini")),
        "physics": { "width": track, "length": wheelbase, "mass": mass, "suspensionForce": 30, "suspensionTravel": 0.05, "wheelsGripForce": 7, "suspensionDamping": 15 }
    });
    let staging = tempfile::Builder::new().prefix(".qarl-traffic-").tempdir_in(data_dir)
        .map_err(|e| format!("Création temporaire : {e}"))?;
    for (source, name) in sources.iter().zip(names.iter()) {
        fs::copy(source, staging.path().join(name)).map_err(|e| format!("Copie de {} : {e}", source.display()))?;
    }
    fs::write(staging.path().join(&names[3]), serde_json::to_vec_pretty(&definition).map_err(|e| e.to_string())?)
        .map_err(|e| format!("Création du JSON Traffic : {e}"))?;
    let existing = existing_in(data_dir, id)?;
    if existing.iter().any(|name| !approved_existing.contains(name)) || approved_existing.iter().any(|name| !existing.contains(name)) {
        return Err("Les fichiers existants ont changé ; recommence l'opération.".into());
    }
    let backup = staging.path().join("backup");
    fs::create_dir(&backup).map_err(|e| format!("Création de la sauvegarde : {e}"))?;
    let mut moved_old = Vec::new();
    let mut installed = Vec::new();
    let operation = (|| -> Result<(), String> {
        for name in &existing {
            fs::rename(data_dir.join(name), backup.join(name)).map_err(|e| format!("Sauvegarde de {name} : {e}"))?;
            moved_old.push(name);
        }
        for name in &names {
            let mut input = fs::File::open(staging.path().join(name)).map_err(|e| format!("Lecture de {name} : {e}"))?;
            let mut output = fs::OpenOptions::new().write(true).create_new(true).open(data_dir.join(name))
                .map_err(|e| format!("Installation de {name} : {e}"))?;
            installed.push(name);
            std::io::copy(&mut input, &mut output).map_err(|e| format!("Installation de {name} : {e}"))?;
        }
        Ok(())
    })();
    if let Err(error) = operation {
        let mut restore_errors = Vec::new();
        for name in installed.iter().rev() {
            if let Err(e) = fs::remove_file(data_dir.join(name)) { restore_errors.push(format!("Suppression de {name} : {e}")); }
        }
        for name in moved_old.iter().rev() {
            if let Err(e) = fs::rename(backup.join(name), data_dir.join(name)) { restore_errors.push(format!("Restauration de {name} : {e}")); }
        }
        if !restore_errors.is_empty() {
            let path = staging.keep();
            return Err(format!("{error}\nRestauration incomplète : {}. Sauvegarde conservée dans {}.", restore_errors.join("; "), path.display()));
        }
        return Err(error);
    }
    Ok(TrafficCarResult { defaults })
}

fn install_car(ac: &Path, id: &str, approved_existing: &[String]) -> Result<TrafficCarResult, String> {
    let _guard = super::csp_modes::TRAFFIC_TOOL_LOCK.lock().map_err(|e| format!("Verrouillage Traffic : {e}"))?;
    let data = tool_data(ac)?;
    install_car_in(ac, id, approved_existing, &data)
}

#[tauri::command]
pub async fn add_car_to_csp_traffic(ac_path: String, car_id: String, approved_existing: Vec<String>) -> Result<TrafficCarResult, String> {
    tauri::async_runtime::spawn_blocking(move || install_car(Path::new(&ac_path), &car_id, &approved_existing))
        .await.map_err(|e| format!("Ajout Traffic interrompu : {e}"))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_protection_marker_across_read_boundaries() {
        let mut bytes = vec![b'x'; 64 * 1024 + CSP_KN5_ENCRYPTION_MARKER.len() - 3];
        bytes.extend_from_slice(CSP_KN5_ENCRYPTION_MARKER);
        assert!(has_csp_encryption_marker(Cursor::new(&bytes)).unwrap());
        assert!(!has_csp_encryption_marker(Cursor::new(b"ordinary model")).unwrap());
    }

    #[test]
    fn reports_protected_source_models_without_modifying_them() {
        let root = tempfile::tempdir().unwrap();
        let car = root.path().join("content").join("cars").join("test_car");
        fs::create_dir_all(car.join("data")).unwrap();
        fs::write(car.join("data").join("lods.ini"), "[LOD_0]\nFILE=car.kn5\n[LOD_1]\nFILE=lod.kn5\n").unwrap();
        fs::write(car.join("car.kn5"), CSP_KN5_ENCRYPTION_MARKER).unwrap();
        fs::write(car.join("lod.kn5"), b"ordinary model").unwrap();
        fs::write(car.join("collider.kn5"), b"collider").unwrap();
        assert_eq!(protected_models(root.path(), "test_car").unwrap(), vec!["car.kn5"]);
        assert_eq!(fs::read(car.join("car.kn5")).unwrap(), CSP_KN5_ENCRYPTION_MARKER);
        assert!(!root.path().join("extension").exists());
    }

    #[test]
    fn lists_and_removes_only_confirmed_traffic_files() {
        let root = tempfile::tempdir().unwrap();
        let tool = root.path().join("extension").join("lua").join("tools").join("csp-traffic-tool");
        let data = tool.join("data");
        fs::create_dir_all(&data).unwrap();
        fs::write(tool.join("tool.lua"), "").unwrap();
        fs::write(tool.join("manifest.ini"), "").unwrap();
        let names = output_names("test_car").unwrap();
        for name in &names[..3] { fs::write(data.join(name), "model").unwrap(); }
        fs::write(data.join(&names[3]), r#"{"main":"test_car.kn5","lod":"test_car_lod.kn5","collider":"test_car_collider.kn5"}"#).unwrap();
        fs::write(data.join("unrelated.kn5"), "keep").unwrap();
        assert_eq!(list_cars(&data).unwrap(), vec!["test_car"]);
        assert!(remove_car(root.path(), "test_car", &[]).is_err());
        assert!(data.join(&names[3]).exists());
        remove_car(root.path(), "test_car", &names).unwrap();
        assert!(names.iter().all(|name| !data.join(name).exists()));
        assert_eq!(fs::read_to_string(data.join("unrelated.kn5")).unwrap(), "keep");
        fs::write(data.join(&names[3]), r#"{"main":"test_car.kn5","lod":"test_car_lod.kn5","collider":"test_car_collider.kn5"}"#).unwrap();
        remove_car(root.path(), "test_car", &[names[3].clone()]).unwrap();
        assert!(!data.join(&names[3]).exists());
    }

    #[test]
    fn refuses_to_remove_shared_or_nonstandard_models() {
        let root = tempfile::tempdir().unwrap();
        let tool = root.path().join("extension").join("lua").join("tools").join("csp-traffic-tool");
        let data = tool.join("data");
        fs::create_dir_all(&data).unwrap();
        fs::write(tool.join("tool.lua"), "").unwrap();
        fs::write(tool.join("manifest.ini"), "").unwrap();
        let names = output_names("test_car").unwrap();
        for name in &names[..3] { fs::write(data.join(name), "model").unwrap(); }
        fs::write(data.join(&names[3]), r#"{"main":"test_car.kn5","lod":"test_car_lod.kn5","collider":"test_car_collider.kn5"}"#).unwrap();
        fs::write(data.join("other.json"), r#"{"main":"test_car.kn5","lod":"other_lod.kn5","collider":"other_collider.kn5"}"#).unwrap();
        assert!(remove_car(root.path(), "test_car", &names).is_err());
        assert!(names.iter().all(|name| data.join(name).exists()));
        fs::write(data.join("other.json"), r#"{"main":"other.kn5","lod":"other_lod.kn5","collider":"other_collider.kn5"}"#).unwrap();
        fs::write(data.join(&names[3]), r#"{"main":"other.kn5","lod":"test_car_lod.kn5","collider":"test_car_collider.kn5"}"#).unwrap();
        assert!(remove_car(root.path(), "test_car", &names).is_err());
        assert!(names.iter().all(|name| data.join(name).exists()));
        fs::write(data.join(&names[3]), r#"{"main":"test_car.kn5","lod":"test_car_lod.kn5","collider":"test_car_collider.kn5"}"#).unwrap();
        fs::write(data.join("other.json"), "{invalid").unwrap();
        assert!(remove_car(root.path(), "test_car", &names).is_err());
        assert!(names.iter().all(|name| data.join(name).exists()));
    }

    #[test]
    fn installs_plain_car_and_replaces_only_approved_files() {
        let root = tempfile::tempdir().unwrap();
        let car = root.path().join("content").join("cars").join("test_car");
        let data = car.join("data");
        let tool = root.path().join("extension").join("lua").join("tools").join("csp-traffic-tool");
        let target = tool.join("data");
        fs::create_dir_all(&data).unwrap();
        fs::create_dir_all(&target).unwrap();
        fs::write(tool.join("tool.lua"), "").unwrap();
        fs::write(tool.join("manifest.ini"), "").unwrap();
        fs::write(data.join("lods.ini"), "[LOD_0]\nFILE=car.kn5\n").unwrap();
        fs::write(data.join("car.ini"), "[BASIC]\nTOTALMASS=1200\n").unwrap();
        fs::write(data.join("suspensions.ini"), "[BASIC]\nWHEELBASE=2.7\n[FRONT]\nTRACK=1.6\n").unwrap();
        fs::write(data.join("tyres.ini"), "[FRONT]\nRADIUS=0.31\n").unwrap();
        fs::write(data.join("lights.ini"), "[LIGHT_0]\nNAME=front_light\n[BRAKE_0]\nNAME=stop\n").unwrap();
        fs::write(car.join("car.kn5"), b"model").unwrap();
        fs::write(car.join("collider.kn5"), b"collider").unwrap();
        let result = install_car(root.path(), "test_car", &[]).unwrap();
        assert!(result.defaults.is_empty());
        assert_eq!(fs::read(target.join("test_car_lod.kn5")).unwrap(), b"model");
        let json: serde_json::Value = serde_json::from_slice(&fs::read(target.join("test_car.json")).unwrap()).unwrap();
        assert_eq!(json["physics"]["mass"], 1200.0);
        assert_eq!(json["physics"]["length"], 2.7);
        assert_eq!(json["dimensions"]["wheelRadius"], 0.31);
        assert_eq!(json["lights"]["headlights"][0], "front_light");
        assert_eq!(json["lights"]["brakes"][0], "stop");
        fs::write(target.join("test_car.kn5"), b"user model").unwrap();
        assert!(install_car(root.path(), "test_car", &[]).is_err());
        assert_eq!(fs::read(target.join("test_car.kn5")).unwrap(), b"user model");
        let existing = output_names("test_car").unwrap().to_vec();
        install_car(root.path(), "test_car", &existing).unwrap();
        assert_eq!(fs::read(target.join("test_car.kn5")).unwrap(), b"model");
        assert_eq!(fs::read(car.join("car.kn5")).unwrap(), b"model");
    }

    #[test]
    fn rejects_invalid_ids_and_truncated_acd() {
        assert!(output_names("../car").is_err());
        assert!(output_names("car\\file").is_err());
        let root = tempfile::tempdir().unwrap();
        let archive = root.path().join("data.acd");
        fs::write(&archive, [4, 0, 0, 0, b'x']).unwrap();
        assert!(read_acd(&archive, "car").is_err());
    }

    #[test]
    fn reads_standard_acd_entries_in_memory() {
        let root = tempfile::tempdir().unwrap();
        let archive = root.path().join("data.acd");
        let key = acd_key("testcar").unwrap();
        let payload = b"[LOD_0]\nFILE=test.kn5\n";
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&(-1111i32).to_le_bytes());
        bytes.extend_from_slice(&0i32.to_le_bytes());
        bytes.extend_from_slice(&(8i32).to_le_bytes());
        bytes.extend_from_slice(b"lods.ini");
        bytes.extend_from_slice(&(payload.len() as i32).to_le_bytes());
        for (i, byte) in payload.iter().enumerate() {
            bytes.extend_from_slice(&[byte.wrapping_add(key[i % key.len()]), 0, 0, 0]);
        }
        fs::write(&archive, bytes).unwrap();
        let data = read_acd(&archive, "testcar").unwrap();
        assert_eq!(data["lods.ini"], payload);
    }

    #[test]
    fn refuses_missing_models_before_changing_existing_data() {
        let root = tempfile::tempdir().unwrap();
        let car = root.path().join("content").join("cars").join("test_car");
        let tool = root.path().join("extension").join("lua").join("tools").join("csp-traffic-tool");
        fs::create_dir_all(car.join("data")).unwrap();
        fs::create_dir_all(tool.join("data")).unwrap();
        fs::write(tool.join("tool.lua"), "").unwrap();
        fs::write(tool.join("manifest.ini"), "").unwrap();
        fs::write(car.join("data").join("lods.ini"), "[LOD_0]\nFILE=car.kn5\n").unwrap();
        fs::write(tool.join("data").join("test_car.json"), "keep").unwrap();
        assert!(install_car(root.path(), "test_car", &["test_car.json".into()]).is_err());
        assert_eq!(fs::read_to_string(tool.join("data").join("test_car.json")).unwrap(), "keep");
    }
}
