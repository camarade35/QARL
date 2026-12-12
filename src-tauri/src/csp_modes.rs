use serde::Serialize;
use std::fs;
use std::io::{Read, Write};
use std::path::{Component, Path};
use std::sync::Mutex;
use tauri::ipc::Channel;
use tokio::io::AsyncWriteExt;

static SETTINGS_LOCK: Mutex<()> = Mutex::new(());
pub(crate) static TRAFFIC_TOOL_LOCK: Mutex<()> = Mutex::new(());
const TRAFFIC_DATA_URL: &str = "https://files.acstuff.club/TCKo/data.zip";
const TRAFFIC_MAX_DOWNLOAD: u64 = 256 * 1024 * 1024;
const TRAFFIC_MAX_EXTRACTED: u64 = 512 * 1024 * 1024;

#[derive(Clone, Serialize)]
pub struct CspMode {
    pub id: String,
    pub name: String,
    pub description: String,
    pub base_mode: String,
    pub start_type: String,
    pub penalties: Option<i32>,
    pub ai_limit: Option<usize>,
    pub ai_level: Option<i32>,
    pub speed_limit: Option<f64>,
    pub laps_count: Option<i32>,
    pub starting_position: Option<i32>,
    pub allowed_tracks: String,
    pub allowed_cars: String,
    pub force_weather: Option<i32>,
    pub force_datetime: Option<i64>,
    pub force_wind: Option<(f64, f64)>,
}

fn ini_value(content: &str, section: &str, key: &str) -> Option<String> {
    let mut current = "";
    for line in content.lines() {
        let line = line.trim();
        if line.starts_with('[') && line.ends_with(']') {
            current = &line[1..line.len() - 1];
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

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && Path::new(id).components().count() == 1
        && matches!(Path::new(id).components().next(), Some(Component::Normal(_)))
        && !id.contains(['\r', '\n', '=', ';', ':'])
}

fn numeric_rule<T: std::str::FromStr>(manifest: &str, id: &str, key: &str) -> Result<Option<T>, String> {
    ini_value(manifest, "RULES", key).filter(|v| !v.is_empty()).map(|value| {
        value.parse().map_err(|_| format!("Règle {key} invalide pour {id} : {value}"))
    }).transpose()
}

pub fn read_mode(ac_path: &Path, id: &str) -> Result<CspMode, String> {
    if !valid_id(id) || id.eq_ignore_ascii_case("splitscreen") {
        return Err(format!("Mode CSP non pris en charge : {id}"));
    }
    let dir = ac_path.join("extension").join("lua").join("new-modes").join(id);
    if !dir.join("mode.lua").is_file() {
        return Err(format!("Script du mode CSP introuvable : {id}"));
    }
    let manifest = fs::read_to_string(dir.join("manifest.ini"))
        .map_err(|e| format!("Lecture du manifeste du mode {id} : {e}"))?;
    let value = |section, key| ini_value(&manifest, section, key).unwrap_or_default();
    let base_mode = value("RULES", "BASE_MODE");
    let base_mode = if base_mode.is_empty() { "PRACTICE".to_string() } else { base_mode };
    if !["PRACTICE", "HOTLAP", "TRACK_DAY", "RACE"].contains(&base_mode.as_str()) {
        return Err(format!("Type de session CSP non pris en charge pour {id} : {base_mode}"));
    }
    let start_type = ini_value(&manifest, "RULES", "START_TYPE").filter(|s| !s.is_empty()).unwrap_or_else(|| "PIT".to_string());
    if !["PIT", "START", "HOTLAP_START"].contains(&start_type.as_str()) {
        return Err(format!("Position de départ CSP non prise en charge : {start_type}"));
    }
    let ai_limit = numeric_rule::<i32>(&manifest, id, "AI_LIMIT")?;
    if ai_limit.is_some_and(|v| v < -1) {
        return Err(format!("Limite IA invalide pour {id}"));
    }
    let penalties = numeric_rule::<i32>(&manifest, id, "PENALTIES")?;
    if penalties.is_some_and(|v| ![-1, 0, 1].contains(&v)) {
        return Err(format!("Pénalités invalides pour {id}"));
    }
    let speed_limit = numeric_rule::<f64>(&manifest, id, "SPEED_LIMIT")?;
    if speed_limit.is_some_and(|v| !v.is_finite() || v < 0.0) {
        return Err(format!("Limite de vitesse invalide pour {id}"));
    }
    let force_weather = match ini_value(&manifest, "RULES", "FORCE_WEATHER").filter(|v| !v.is_empty()) {
        Some(weather) => {
            let names = ["LIGHTTHUNDERSTORM", "THUNDERSTORM", "HEAVYTHUNDERSTORM", "LIGHTDRIZZLE", "DRIZZLE", "HEAVYDRIZZLE", "LIGHTRAIN", "RAIN", "HEAVYRAIN", "LIGHTSNOW", "SNOW", "HEAVYSNOW", "LIGHTSLEET", "SLEET", "HEAVYSLEET", "CLEAR", "FEWCLOUDS", "SCATTEREDCLOUDS", "BROKENCLOUDS", "OVERCASTCLOUDS", "FOG", "MIST", "SMOKE", "HAZE", "SAND", "DUST", "SQUALLS", "TORNADO", "HURRICANE", "COLD", "HOT", "WINDY", "HAIL"];
            Some(names.iter().position(|name| name.eq_ignore_ascii_case(&weather)).ok_or_else(|| format!("Météo imposée inconnue pour {id} : {weather}"))? as i32)
        }
        None => None,
    };
    let force_datetime = ini_value(&manifest, "RULES", "FORCE_DATETIME").filter(|v| !v.is_empty())
        .map(|v| v.parse::<i64>().map_err(|e| format!("Date imposée invalide pour {id} : {e}"))).transpose()?;
    let force_wind = ini_value(&manifest, "RULES", "FORCE_WIND").filter(|v| !v.is_empty()).map(|v| {
        let (direction, speed) = v.split_once(',').ok_or_else(|| format!("Vent imposé invalide pour {id} : {v}"))?;
        let direction = direction.trim().parse::<f64>().map_err(|e| format!("Direction du vent invalide pour {id} : {e}"))?;
        let speed = speed.trim().parse::<f64>().map_err(|e| format!("Vitesse du vent invalide pour {id} : {e}"))?;
        if !direction.is_finite() || !speed.is_finite() { return Err(format!("Vent imposé invalide pour {id}")); }
        Ok((direction, speed))
    }).transpose()?;
    Ok(CspMode {
        id: id.to_string(),
        name: ini_value(&manifest, "ABOUT", "NAME").filter(|s| !s.is_empty()).unwrap_or_else(|| id.to_string()),
        description: value("ABOUT", "DESCRIPTION"),
        base_mode,
        start_type,
        penalties: penalties.filter(|v| *v >= 0),
        ai_limit: ai_limit.filter(|v| *v >= 0).map(|v| v as usize),
        ai_level: numeric_rule::<i32>(&manifest, id, "AI_LEVEL")?.filter(|v| *v >= 0),
        speed_limit,
        laps_count: numeric_rule::<i32>(&manifest, id, "LAPS_COUNT")?.filter(|v| *v > 0),
        starting_position: numeric_rule::<i32>(&manifest, id, "STARTING_POSITION")?.filter(|v| *v > 0),
        allowed_tracks: value("RULES", "ALLOWED_TRACKS"),
        allowed_cars: value("RULES", "ALLOWED_CARS"),
        force_weather, force_datetime, force_wind,
    })
}

pub fn session_ini(mode: &CspMode, duration: i32, laps: i32, start_pos: &str) -> Result<String, String> {
    let spawn = match mode.start_type.as_str() {
        "PIT" | "START" | "HOTLAP_START" => mode.start_type.as_str(),
        _ => return Err(format!("Position de départ CSP non prise en charge : {}", mode.start_type)),
    };
    Ok(match mode.base_mode.as_str() {
        "TRACK_DAY" => format!(
            "[SESSION_0]\nNAME={}\nTYPE=2\nDURATION_MINUTES={duration}\nSPAWN_SET=PIT\n__SPEED_LIMIT={}\n\n",
            mode.name, mode.speed_limit.unwrap_or(0.0)
        ),
        "RACE" => format!(
            "[SESSION_0]\nNAME={}\nTYPE=3\nLAPS={}\nSPAWN_SET=START\nSTARTING_POSITION={start_pos}\n\n",
            mode.name, mode.laps_count.unwrap_or(laps)
        ),
        // Content Manager runs custom HOTLAP modes as practice sessions.
        _ => format!(
            "[SESSION_0]\nNAME={}\nTYPE=1\nDURATION_MINUTES={duration}\nSPAWN_SET={spawn}\n\n",
            mode.name
        ),
    })
}

pub fn feature_header(mode: Option<&CspMode>) -> &'static str {
    if mode.is_some_and(|mode| mode.id == "overtake") {
        "[HEADER]\n__CM_FEATURE_SET=2\n\n"
    } else {
        ""
    }
}

#[derive(Serialize)]
pub struct CspModeList {
    modes: Vec<CspMode>,
    errors: Vec<String>,
}

#[tauri::command]
pub fn list_csp_modes(ac_path: String) -> Result<CspModeList, String> {
    let root = Path::new(&ac_path).join("extension").join("lua").join("new-modes");
    if !root.exists() {
        return Ok(CspModeList { modes: Vec::new(), errors: Vec::new() });
    }
    let entries = fs::read_dir(&root).map_err(|e| format!("Lecture du dossier {} : {e}", root.display()))?;
    let mut modes = Vec::new();
    let mut errors = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("Lecture du dossier des modes CSP : {e}"))?;
        if !entry.file_type().map_err(|e| e.to_string())?.is_dir() {
            continue;
        }
        let id = entry.file_name().to_string_lossy().to_string();
        if id.eq_ignore_ascii_case("splitscreen") { continue; }
        match read_mode(Path::new(&ac_path), &id) {
            Ok(mode) => modes.push(mode),
            Err(error) => errors.push(error),
        }
    }
    modes.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(CspModeList { modes, errors })
}

#[derive(Serialize)]
pub struct DriftTrack {
    id: String,
    installed: bool,
}

#[tauri::command]
pub fn list_drift_challenge_tracks(ac_path: String) -> Result<Vec<DriftTrack>, String> {
    let ac_root = Path::new(&ac_path);
    read_mode(ac_root, "drift-challenge")?;
    let config_dir = ac_root.join("extension").join("lua").join("new-modes").join("drift-challenge").join("tracks");
    let entries = fs::read_dir(&config_dir)
        .map_err(|e| format!("Lecture de {} : {e}", config_dir.display()))?;
    let mut tracks = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("Lecture de {} : {e}", config_dir.display()))?;
        if !entry.file_type().map_err(|e| e.to_string())?.is_file() { continue; }
        let path = entry.path();
        if !path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("lua")) { continue; }
        let id = path.file_stem().and_then(|stem| stem.to_str())
            .ok_or_else(|| format!("Nom de circuit invalide : {}", path.display()))?.to_string();
        if !valid_id(&id) { return Err(format!("Identifiant de circuit invalide : {id}")); }
        let track_dir = ac_root.join("content").join("tracks").join(&id);
        let installed = match fs::metadata(&track_dir) {
            Ok(metadata) => metadata.is_dir(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
            Err(error) => return Err(format!("Lecture de {} : {error}", track_dir.display())),
        };
        tracks.push(DriftTrack { id, installed });
    }
    tracks.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(tracks)
}

#[derive(Serialize)]
pub struct TrafficToolStatus {
    pub state: &'static str,
    pub data_present: bool,
}

#[tauri::command]
pub fn csp_traffic_tool_status(ac_path: String) -> Result<TrafficToolStatus, String> {
    let tools = Path::new(&ac_path).join("extension").join("lua").join("tools");
    let active = tools.join("csp-traffic-tool");
    let disabled = tools.join("disabled").join("csp-traffic-tool");
    let active_exists = match fs::symlink_metadata(&active) {
        Ok(_) => true,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
        Err(error) => return Err(format!("Lecture de {} : {error}", active.display())),
    };
    let (state, path) = if active.join("tool.lua").is_file() && active.join("manifest.ini").is_file() {
        ("active", active)
    } else if active_exists {
        ("incomplete", active)
    } else if disabled.join("tool.lua").is_file() && disabled.join("manifest.ini").is_file() {
        ("disabled", disabled)
    } else {
        ("missing", active)
    };
    let data = path.join("data");
    let data_present = if data.is_dir() {
        let entries = fs::read_dir(&data).map_err(|e| format!("Lecture de {} : {e}", data.display()))?;
        let mut has_model = false;
        let mut has_font = false;
        for entry in entries {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            if path.is_file() {
                has_model |= path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("kn5"));
                has_font |= path.file_name().is_some_and(|name| name.eq_ignore_ascii_case("license_plate.ttf"));
            }
        }
        has_model && has_font
    } else { false };
    Ok(TrafficToolStatus { state, data_present })
}

fn traffic_lod_path(ac: &Path) -> Result<std::path::PathBuf, String> {
    let tool = ac.join("extension").join("lua").join("tools").join("csp-traffic-tool");
    if !tool.join("tool.lua").is_file() || !tool.join("manifest.ini").is_file() {
        return Err("Traffic Tool actif est absent ou incomplet ; installez-le avant de régler la distance LOD.".into());
    }
    let path = tool.join("src").join("simulation").join("TrafficCar.lua");
    let metadata = fs::symlink_metadata(&path).map_err(|e| format!("Lecture de {} : {e}", path.display()))?;
    if !metadata.file_type().is_file() { return Err(format!("{} n'est pas un fichier ordinaire.", path.display())); }
    Ok(path)
}

fn traffic_lod_value(content: &str) -> Result<(std::ops::Range<usize>, u32), String> {
    if content.match_indices("function TrafficCar:updateLODs()").count() != 1 {
        return Err("La fonction LOD de Traffic Tool est absente ou ambiguë ; aucune modification effectuée.".into());
    }
    let mut found = Vec::new();
    for prefix in [
        "function TrafficCar:updateLODs()\n  if self._distanceSquared < ",
        "function TrafficCar:updateLODs()\r\n  if self._distanceSquared < ",
    ] {
        for (start, _) in content.match_indices(prefix) {
            if start != 0 && content.as_bytes()[start - 1] != b'\n' { continue; }
            let start = start + prefix.len();
            let end = start + content[start..].bytes().take_while(u8::is_ascii_digit).count();
            let remainder = &content[end..];
            let suffix = "^2 ~= (self._fullLOD ~= nil) then";
            if start == end || !(remainder == suffix || remainder.starts_with(&format!("{suffix}\n")) || remainder.starts_with(&format!("{suffix}\r\n"))) {
                return Err("La condition LOD de Traffic Tool n'est pas reconnue ; aucune modification effectuée.".into());
            }
            let value = content[start..end].parse::<u32>().map_err(|e| format!("Distance LOD invalide : {e}"))?;
            found.push((start..end, value));
        }
    }
    if found.len() != 1 { return Err("La condition LOD de Traffic Tool est absente ou ambiguë ; aucune modification effectuée.".into()); }
    Ok(found.remove(0))
}

#[tauri::command]
pub fn csp_traffic_lod_distance(ac_path: String) -> Result<u32, String> {
    let _guard = TRAFFIC_TOOL_LOCK.lock().map_err(|e| format!("Verrouillage Traffic : {e}"))?;
    let path = traffic_lod_path(Path::new(&ac_path))?;
    let content = fs::read_to_string(&path).map_err(|e| format!("Lecture de {} : {e}", path.display()))?;
    Ok(traffic_lod_value(&content)?.1)
}

#[tauri::command]
pub fn csp_set_traffic_lod_distance(ac_path: String, expected: u32, distance: u32) -> Result<(), String> {
    if !(10..=100).contains(&distance) || distance % 5 != 0 {
        return Err("La distance LOD doit être comprise entre 10 et 100 mètres, par pas de 5.".into());
    }
    let _guard = TRAFFIC_TOOL_LOCK.lock().map_err(|e| format!("Verrouillage Traffic : {e}"))?;
    let path = traffic_lod_path(Path::new(&ac_path))?;
    let content = fs::read_to_string(&path).map_err(|e| format!("Lecture de {} : {e}", path.display()))?;
    let (range, current) = traffic_lod_value(&content)?;
    if current != expected { return Err("La distance LOD a changé hors de QARL ; actualise avant de réessayer.".into()); }
    if current == distance { return Ok(()); }
    let mut updated = content.clone();
    updated.replace_range(range, &distance.to_string());
    let parent = path.parent().ok_or("Dossier Traffic invalide.")?;
    let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(|e| format!("Préparation de {} : {e}", path.display()))?;
    temp.write_all(updated.as_bytes()).map_err(|e| format!("Préparation de {} : {e}", path.display()))?;
    let permissions = fs::metadata(&path).map_err(|e| format!("Lecture de {} : {e}", path.display()))?.permissions();
    temp.as_file().set_permissions(permissions).map_err(|e| format!("Permissions de {} : {e}", path.display()))?;
    if fs::read_to_string(&path).map_err(|e| format!("Lecture de {} : {e}", path.display()))? != content {
        return Err("TrafficCar.lua a changé pendant la modification ; aucune modification effectuée.".into());
    }
    temp.persist(&path).map_err(|e| format!("Enregistrement de {} : {}", path.display(), e.error))?;
    Ok(())
}

fn copy_new_traffic_tool_contents(source: &Path, destination: &Path) -> std::io::Result<()> {
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let target = destination.join(entry.file_name());
        if kind.is_dir() {
            fs::create_dir(&target)?;
            copy_new_traffic_tool_contents(&entry.path(), &target)?;
        } else if kind.is_file() {
            let mut input = fs::File::open(entry.path())?;
            let mut output = fs::OpenOptions::new().write(true).create_new(true).open(target)?;
            std::io::copy(&mut input, &mut output)?;
        } else {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Fichier non pris en charge : {}", entry.path().display())));
        }
    }
    Ok(())
}

#[tauri::command]
pub fn csp_prepare_traffic_tool(ac_path: String) -> Result<(), String> {
    let _guard = TRAFFIC_TOOL_LOCK.lock().map_err(|error| format!("Verrouillage de Traffic Planner : {error}"))?;
    let status = csp_traffic_tool_status(ac_path.clone())?;
    if status.state != "disabled" { return Ok(()); }
    let tools = Path::new(&ac_path).join("extension").join("lua").join("tools");
    let source = tools.join("disabled").join("csp-traffic-tool");
    let destination = tools.join("csp-traffic-tool");
    match fs::create_dir(&destination) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            return if csp_traffic_tool_status(ac_path)?.state == "active" { Ok(()) }
                else { Err(format!("Le dossier {} existe déjà mais ne contient pas un outil complet.", destination.display())) };
        }
        Err(error) => return Err(format!("Création de {} : {error}", destination.display())),
    }
    copy_new_traffic_tool_contents(&source, &destination).map_err(|error| {
        format!("Copie de Traffic Planner vers {} interrompue : {error}. Le dossier créé peut être incomplet ; vérifiez-le avant de réessayer.", destination.display())
    })
}

#[derive(Clone, Serialize)]
pub struct TrafficInstallProgress {
    phase: &'static str,
    current: u64,
    total: Option<u64>,
}

#[derive(Serialize)]
pub struct TrafficInstallResult {
    installed: usize,
    preserved: usize,
}

fn extract_traffic_data(archive_path: &Path, staging: &Path, progress: &impl Fn(TrafficInstallProgress)) -> Result<Vec<String>, String> {
    let file = fs::File::open(archive_path).map_err(|e| format!("Ouverture de l'archive : {e}"))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("Archive Traffic invalide : {e}"))?;
    if archive.len() > 1000 { return Err("L'archive Traffic contient trop de fichiers.".into()); }
    let entries_count = archive.len() as u64;
    let mut names = Vec::new();
    let mut total_size = 0u64;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|e| format!("Lecture de l'archive : {e}"))?;
        if entry.is_dir() && entry.name() == "data/" { continue; }
        let name = entry.name().strip_prefix("data/").ok_or_else(|| format!("Chemin inattendu dans l'archive : {}", entry.name()))?;
        if name.is_empty() || name.starts_with('.') || name.ends_with('.') ||
            !name.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b'.')) ||
            entry.is_dir() || entry.is_symlink() || names.iter().any(|existing: &String| existing.eq_ignore_ascii_case(name)) {
            return Err(format!("Fichier non pris en charge dans l'archive : {}", entry.name()));
        }
        let name = name.to_string();
        total_size = total_size.checked_add(entry.size()).ok_or("Archive Traffic trop volumineuse.")?;
        if total_size > TRAFFIC_MAX_EXTRACTED { return Err("Archive Traffic trop volumineuse.".into()); }
        let mut output = fs::OpenOptions::new().write(true).create_new(true).open(staging.join(&name))
            .map_err(|e| format!("Création temporaire de {name} : {e}"))?;
        let size = entry.size();
        let copied = std::io::copy(&mut entry.by_ref().take(size + 1), &mut output)
            .map_err(|e| format!("Extraction de {name} : {e}"))?;
        if copied != entry.size() { return Err(format!("Taille invalide pour {name}.")); }
        names.push(name);
        progress(TrafficInstallProgress { phase: "extracting", current: (index + 1) as u64, total: Some(entries_count) });
    }
    if !names.iter().any(|name| name.to_ascii_lowercase().ends_with(".kn5"))
        || !names.iter().any(|name| name.eq_ignore_ascii_case("license_plate.ttf")) {
        return Err("L'archive ne contient pas les modèles et la police Traffic attendus.".into());
    }
    Ok(names)
}

fn install_staged_traffic_data(ac_path: &Path, staging: &Path, names: &[String]) -> Result<TrafficInstallResult, String> {
    let _guard = TRAFFIC_TOOL_LOCK.lock().map_err(|error| format!("Verrouillage de Traffic Planner : {error}"))?;
    let tool = ac_path.join("extension").join("lua").join("tools").join("csp-traffic-tool");
    let meta = fs::symlink_metadata(&tool).map_err(|e| format!("Lecture de {} : {e}", tool.display()))?;
    if !meta.file_type().is_dir() || !tool.join("tool.lua").is_file() || !tool.join("manifest.ini").is_file() {
        return Err("Traffic Planner actif est absent, incomplet ou lié à un autre dossier.".into());
    }
    let data = tool.join("data");
    match fs::create_dir(&data) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            let meta = fs::symlink_metadata(&data).map_err(|e| format!("Lecture de {} : {e}", data.display()))?;
            if !meta.file_type().is_dir() {
                return Err(format!("Le chemin {} n'est pas un dossier ordinaire.", data.display()));
            }
        }
        Err(e) => return Err(format!("Création de {} : {e}", data.display())),
    }
    let mut result = TrafficInstallResult { installed: 0, preserved: 0 };
    for name in names {
        let source = staging.join(name);
        let destination = data.join(name);
        match fs::symlink_metadata(&destination) {
            Ok(_) => { result.preserved += 1; continue; }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("Lecture de {} : {error}. Certains fichiers peuvent déjà avoir été installés.", destination.display())),
        }
        let mut input = fs::File::open(&source).map_err(|e| format!("Lecture de {} : {e}. Certains fichiers peuvent déjà avoir été installés.", source.display()))?;
        let mut output = tempfile::NamedTempFile::new_in(&data)
            .map_err(|e| format!("Installation de {} : {e}. Certains fichiers peuvent déjà avoir été installés.", destination.display()))?;
        std::io::copy(&mut input, &mut output)
            .map_err(|e| format!("Installation de {} : {e}. Certains fichiers peuvent déjà avoir été installés.", destination.display()))?;
        match output.persist_noclobber(&destination) {
            Ok(_) => result.installed += 1,
            Err(error) if error.error.kind() == std::io::ErrorKind::AlreadyExists => result.preserved += 1,
            Err(error) => return Err(format!("Installation de {} : {}. Certains fichiers peuvent déjà avoir été installés.", destination.display(), error.error)),
        }
    }
    Ok(result)
}

#[tauri::command]
pub async fn csp_install_traffic_data(ac_path: String, on_event: Channel<TrafficInstallProgress>) -> Result<TrafficInstallResult, String> {
    let status = csp_traffic_tool_status(ac_path.clone())?;
    if status.state != "active" { return Err("Installez d'abord Traffic Planner.".into()); }
    let temp = tempfile::tempdir().map_err(|e| format!("Création du dossier temporaire : {e}"))?;
    let archive_path = temp.path().join("traffic-data.zip");
    let client = reqwest::Client::builder()
        .https_only(true)
        .connect_timeout(std::time::Duration::from_secs(30))
        .timeout(std::time::Duration::from_secs(600))
        .build().map_err(|e| format!("Initialisation du téléchargement : {e}"))?;
    let mut response = client.get(TRAFFIC_DATA_URL).send().await
        .and_then(|response| response.error_for_status()).map_err(|e| format!("Téléchargement des véhicules Traffic : {e}"))?;
    let total = response.content_length();
    if total.is_some_and(|size| size > TRAFFIC_MAX_DOWNLOAD) { return Err("Archive Traffic trop volumineuse.".into()); }
    let mut output = tokio::fs::File::create(&archive_path).await.map_err(|e| format!("Création du fichier temporaire : {e}"))?;
    let mut downloaded = 0u64;
    let _ = on_event.send(TrafficInstallProgress { phase: "downloading", current: 0, total });
    while let Some(chunk) = response.chunk().await.map_err(|e| format!("Téléchargement des véhicules Traffic : {e}"))? {
        downloaded += chunk.len() as u64;
        if downloaded > TRAFFIC_MAX_DOWNLOAD { return Err("Archive Traffic trop volumineuse.".into()); }
        output.write_all(&chunk).await.map_err(|e| format!("Écriture du téléchargement : {e}"))?;
        let _ = on_event.send(TrafficInstallProgress { phase: "downloading", current: downloaded, total });
    }
    output.flush().await.map_err(|e| format!("Finalisation du téléchargement : {e}"))?;
    drop(output);
    tauri::async_runtime::spawn_blocking(move || {
        let staging = temp.path().join("data");
        fs::create_dir(&staging).map_err(|e| format!("Création du dossier temporaire : {e}"))?;
        let names = extract_traffic_data(&archive_path, &staging, &|event| { let _ = on_event.send(event); })?;
        let _ = on_event.send(TrafficInstallProgress { phase: "installing", current: 0, total: None });
        install_staged_traffic_data(Path::new(&ac_path), &staging, &names)
    }).await.map_err(|e| format!("Installation Traffic interrompue : {e}"))?
}

#[tauri::command]
pub fn csp_traffic_track_has_config(ac_path: String, track_id: String, layout_id: String) -> Result<bool, String> {
    if !valid_id(&track_id) {
        return Err(format!("Identifiant de circuit invalide : {track_id}"));
    }
    let default_layout = layout_id.is_empty() || layout_id == track_id
        || layout_id.eq_ignore_ascii_case("default") || layout_id.to_lowercase() == "défaut";
    if !default_layout && !valid_id(&layout_id) {
        return Err(format!("Identifiant de tracé invalide : {layout_id}"));
    }
    let mut path = Path::new(&ac_path).join("content").join("tracks").join(&track_id);
    if !default_layout { path = path.join(layout_id); }
    path = path.join("data").join("traffic.json");
    match fs::metadata(&path) {
        Ok(metadata) => Ok(metadata.is_file()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("Lecture de {} : {error}", path.display())),
    }
}

#[derive(Serialize)]
pub struct CspModeSetting {
    pub section: String,
    pub key: String,
    pub label: String,
    pub hint: String,
    pub value: String,
    pub default_value: String,
}

fn numeric_constraints(hint: &str) -> (Option<f64>, Option<f64>, Option<f64>) {
    fn first_number(text: &str) -> Option<f64> {
        text.split_whitespace().next()?.trim_end_matches(|c: char| !c.is_ascii_digit() && c != '.').parse().ok()
    }
    let lower = hint.to_ascii_lowercase();
    let range = lower.split_once("from ").and_then(|(_, s)| s.split_once(" to "));
    let (min, max) = range.map(|(a, b)| (first_number(a), first_number(b))).unwrap_or((None, None));
    let step = lower.split_once("round to ").and_then(|(_, s)| first_number(s));
    (min, max, step)
}

#[tauri::command]
pub fn read_csp_mode_settings(ac_path: String, documents_path: String, id: String) -> Result<Vec<CspModeSetting>, String> {
    read_mode(Path::new(&ac_path), &id)?;
    let template = Path::new(&ac_path).join("extension").join("lua").join("new-modes").join(&id).join("settings.ini");
    if !template.exists() { return Ok(Vec::new()); }
    let contents = fs::read_to_string(&template).map_err(|e| format!("Lecture de {} : {e}", template.display()))?;
    let path = super::resolve_cfg_dir(Path::new(&documents_path)).join("extension").join("state").join("lua").join("new_modes").join(format!("{id}__settings.ini"));
    let user = if path.exists() {
        fs::read_to_string(&path).map_err(|e| format!("Lecture de {} : {e}", path.display()))?
    } else { String::new() };
    let mut section = String::new();
    let mut settings = Vec::new();
    for line in contents.lines() {
        let line = line.trim();
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].to_string();
        } else if !section.is_empty() && !line.starts_with(';') {
            if let Some((key, raw)) = line.split_once('=') {
                let key = key.trim();
                let mut parts = raw.split(';');
                let default = parts.next().unwrap_or("").trim();
                let label = parts.next().unwrap_or(key).trim();
                let hint = parts.collect::<Vec<_>>().join(";").trim().to_string();
                settings.push(CspModeSetting {
                    section: section.clone(),
                    key: key.to_string(),
                    label: label.to_string(),
                    hint,
                    value: ini_value(&user, &section, key).unwrap_or_else(|| default.to_string()),
                    default_value: default.to_string(),
                });
            }
        }
    }
    Ok(settings)
}

#[tauri::command]
pub fn write_csp_mode_setting(ac_path: String, documents_path: String, id: String, section: String, key: String, value: String) -> Result<(), String> {
    let _guard = SETTINGS_LOCK.lock().map_err(|e| format!("Verrouillage des réglages CSP : {e}"))?;
    if value.contains(['\r', '\n', ';']) {
        return Err("Valeur de réglage CSP invalide".to_string());
    }
    let settings = read_csp_mode_settings(ac_path, documents_path.clone(), id.clone())?;
    let setting = settings.iter().find(|s| s.section == section && s.key == key)
        .ok_or_else(|| format!("Réglage CSP inconnu : {section}/{key}"))?;
    if setting.hint.eq_ignore_ascii_case("1 or 0") && value != "0" && value != "1" {
        return Err(format!("Valeur booléenne attendue pour {key} : 0 ou 1"));
    }
    if setting.default_value.parse::<f64>().is_ok() {
        let number = value.parse::<f64>().map_err(|_| format!("Valeur numérique attendue pour {key}"))?;
        if !number.is_finite() { return Err(format!("Valeur numérique invalide pour {key}")); }
        let (min, max, step) = numeric_constraints(&setting.hint);
        if min.is_some_and(|min| number < min) || max.is_some_and(|max| number > max) {
            return Err(format!("Valeur hors limites pour {key} : {}", setting.hint));
        }
        if step.is_some_and(|step| step > 0.0 && (number / step - (number / step).round()).abs() > 0.000001) {
            return Err(format!("Pas invalide pour {key} : {}", setting.hint));
        }
    }
    let choices: Vec<&str> = setting.hint.split(',').filter_map(|s| s.trim().split_once(" for ").map(|(choice, _)| choice.trim())).collect();
    if !choices.is_empty() && !choices.contains(&value.as_str()) {
        return Err(format!("Valeur non autorisée pour {key} : {}", setting.hint));
    }
    let dir = super::resolve_cfg_dir(Path::new(&documents_path)).join("extension").join("state").join("lua").join("new_modes");
    fs::create_dir_all(&dir).map_err(|e| format!("Création de {} : {e}", dir.display()))?;
    let path = dir.join(format!("{id}__settings.ini"));
    let content = if path.exists() {
        fs::read_to_string(&path).map_err(|e| format!("Lecture de {} : {e}", path.display()))?
    } else { String::new() };
    let mut lines: Vec<String> = content.lines().map(str::to_string).collect();
    let mut current = String::new();
    let mut section_start = None;
    let mut section_end = lines.len();
    let mut found = None;
    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if current.eq_ignore_ascii_case(&section) { section_end = i; }
            current = trimmed[1..trimmed.len()-1].to_string();
            if current.eq_ignore_ascii_case(&section) { section_start = Some(i); }
        } else if current.eq_ignore_ascii_case(&section) && !trimmed.starts_with(';') {
            if let Some((existing, _)) = trimmed.split_once('=') {
                if existing.trim().eq_ignore_ascii_case(&key) { found = Some(i); }
            }
        }
    }
    let entry = format!("{key}={value}");
    if let Some(i) = found {
        let comment = lines[i].find(';').map(|pos| format!(" {}", &lines[i][pos..])).unwrap_or_default();
        lines[i] = format!("{entry}{comment}");
    } else if section_start.is_some() {
        lines.insert(section_end, entry);
    } else {
        if !lines.is_empty() { lines.push(String::new()); }
        lines.push(format!("[{section}]"));
        lines.push(entry);
    }
    let mut temporary = tempfile::NamedTempFile::new_in(&dir)
        .map_err(|e| format!("Création d'un fichier temporaire dans {} : {e}", dir.display()))?;
    write!(temporary, "{}\n", lines.join("\n")).map_err(|e| format!("Écriture des réglages CSP : {e}"))?;
    temporary.persist(&path).map_err(|e| format!("Écriture de {} : {e}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn traffic_lod_changes_only_the_full_model_threshold() {
        let ac = tempfile::tempdir().unwrap();
        let tool = ac.path().join("extension").join("lua").join("tools").join("csp-traffic-tool");
        let simulation = tool.join("src").join("simulation");
        fs::create_dir_all(&simulation).unwrap();
        fs::write(tool.join("tool.lua"), "").unwrap();
        fs::write(tool.join("manifest.ini"), "").unwrap();
        let path = simulation.join("TrafficCar.lua");
        let original = "function TrafficCar:updateLODs()\r\n  if self._distanceSquared < 80^2 ~= (self._fullLOD ~= nil) then\r\n  end\r\nend\r\nlocal delay = self._distanceSquared > 80^2\r\n";
        fs::write(&path, original).unwrap();
        let ac_path = ac.path().to_str().unwrap().to_string();
        assert_eq!(csp_traffic_lod_distance(ac_path.clone()).unwrap(), 80);
        csp_set_traffic_lod_distance(ac_path.clone(), 80, 30).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), original.replacen("< 80^2", "< 30^2", 1));
        assert_eq!(csp_traffic_lod_distance(ac_path.clone()).unwrap(), 30);
        for value in [0, 9, 11, 101, 105] {
            assert!(csp_set_traffic_lod_distance(ac_path.clone(), 30, value).is_err());
        }
        assert!(csp_set_traffic_lod_distance(ac_path.clone(), 80, 40).is_err());
        assert_eq!(csp_traffic_lod_distance(ac_path.clone()).unwrap(), 30);
        let mut current = 30;
        for value in (10..=100).step_by(5) {
            csp_set_traffic_lod_distance(ac_path.clone(), current, value).unwrap();
            assert_eq!(fs::read_to_string(&path).unwrap(), original.replacen("< 80^2", &format!("< {value}^2"), 1));
            current = value;
        }
        csp_set_traffic_lod_distance(ac_path, 100, 80).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
    }

    #[test]
    fn traffic_lod_refuses_unrecognized_or_ambiguous_code() {
        let condition = "function TrafficCar:updateLODs()\n  if self._distanceSquared < 80^2 ~= (self._fullLOD ~= nil) then\n";
        assert_eq!(traffic_lod_value(condition).unwrap().1, 80);
        assert!(traffic_lod_value(&condition.replace("80^2", "80*80")).is_err());
        assert!(traffic_lod_value(&format!("{condition}{condition}")).is_err());
        assert!(traffic_lod_value(&format!("-- {condition}")).is_err());
    }

    fn make_traffic_zip(path: &Path, entries: &[(&str, &[u8])]) {
        let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
        for (name, data) in entries {
            zip.start_file(*name, zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated)).unwrap();
            zip.write_all(data).unwrap();
        }
        zip.finish().unwrap();
    }

    #[test]
    fn installs_traffic_data_without_replacing_existing_files() {
        let root = tempfile::tempdir().unwrap();
        let zip_path = root.path().join("archive.zip");
        let staging = root.path().join("staging");
        fs::create_dir(&staging).unwrap();
        make_traffic_zip(&zip_path, &[("data/car.kn5", b"new model"), ("data/license_plate.ttf", b"font")]);
        let names = extract_traffic_data(&zip_path, &staging, &|_| {}).unwrap();
        let tool = root.path().join("extension").join("lua").join("tools").join("csp-traffic-tool");
        fs::create_dir_all(tool.join("data")).unwrap();
        fs::write(tool.join("tool.lua"), "").unwrap();
        fs::write(tool.join("manifest.ini"), "").unwrap();
        fs::write(tool.join("data").join("car.kn5"), "custom model").unwrap();

        let result = install_staged_traffic_data(root.path(), &staging, &names).unwrap();
        assert_eq!((result.installed, result.preserved), (1, 1));
        assert_eq!(fs::read(tool.join("data").join("car.kn5")).unwrap(), b"custom model");
        assert_eq!(fs::read(tool.join("data").join("license_plate.ttf")).unwrap(), b"font");
        let result = install_staged_traffic_data(root.path(), &staging, &names).unwrap();
        assert_eq!((result.installed, result.preserved), (0, 2));
    }

    #[test]
    fn rejects_unexpected_or_incomplete_traffic_archives() {
        for entries in [
            vec![("data/../escape.kn5", &b"bad"[..]), ("data/license_plate.ttf", &b"font"[..])],
            vec![("data/car.kn5", &b"model"[..])],
            vec![("data/car.kn5", &b"model"[..]), ("data/CAR.kn5", &b"duplicate"[..]), ("data/license_plate.ttf", &b"font"[..])],
        ] {
            let root = tempfile::tempdir().unwrap();
            let zip_path = root.path().join("archive.zip");
            let staging = root.path().join("staging");
            fs::create_dir(&staging).unwrap();
            make_traffic_zip(&zip_path, &entries);
            assert!(extract_traffic_data(&zip_path, &staging, &|_| {}).is_err());
            assert!(!root.path().join("escape.kn5").exists());
        }
    }

    #[test]
    fn refuses_traffic_data_when_tool_or_data_directory_is_invalid() {
        let root = tempfile::tempdir().unwrap();
        let staging = root.path().join("staging");
        fs::create_dir(&staging).unwrap();
        fs::write(staging.join("car.kn5"), "model").unwrap();
        let names = vec!["car.kn5".to_string()];
        assert!(install_staged_traffic_data(root.path(), &staging, &names).is_err());
        let tool = root.path().join("extension").join("lua").join("tools").join("csp-traffic-tool");
        fs::create_dir_all(&tool).unwrap();
        fs::write(tool.join("tool.lua"), "").unwrap();
        fs::write(tool.join("manifest.ini"), "").unwrap();
        fs::write(tool.join("data"), "existing file").unwrap();
        assert!(install_staged_traffic_data(root.path(), &staging, &names).is_err());
        assert_eq!(fs::read_to_string(tool.join("data")).unwrap(), "existing file");
    }

    #[test]
    fn reads_manifest_values_and_rejects_unsafe_ids() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("extension").join("lua").join("new-modes").join("rally");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("mode.lua"), "").unwrap();
        fs::write(dir.join("manifest.ini"), "[ABOUT]\nNAME=Rally Stage\n[RULES]\nBASE_MODE=HOTLAP\nPENALTIES=0 ; comment\nFORCE_WEATHER=CLEAR\nFORCE_DATETIME=930272400\nFORCE_WIND=0, 0\n").unwrap();
        let mode = read_mode(root.path(), "rally").unwrap();
        assert_eq!(mode.name, "Rally Stage");
        assert_eq!(mode.penalties, Some(0));
        assert_eq!(mode.force_weather, Some(15));
        assert_eq!(mode.force_datetime, Some(930272400));
        assert_eq!(mode.force_wind, Some((0.0, 0.0)));
        assert!(session_ini(&mode, 30, 5, "1").unwrap().contains("TYPE=1\nDURATION_MINUTES=30\nSPAWN_SET=PIT"));
        assert!(read_mode(root.path(), "../rally").is_err());
    }

    #[test]
    fn track_day_session_uses_speed_limit() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("extension").join("lua").join("new-modes").join("overtake");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("mode.lua"), "").unwrap();
        fs::write(dir.join("manifest.ini"), "[ABOUT]\nNAME=Overtake\n[RULES]\nBASE_MODE=TRACK_DAY\nSPEED_LIMIT=60\n").unwrap();
        let mode = read_mode(root.path(), "overtake").unwrap();
        let session = session_ini(&mode, 30, 5, "1").unwrap();
        assert!(session.contains("TYPE=2\nDURATION_MINUTES=30\nSPAWN_SET=PIT\n__SPEED_LIMIT=60"));
        assert_eq!(feature_header(Some(&mode)), "[HEADER]\n__CM_FEATURE_SET=2\n\n");
        let mut other_mode = mode.clone();
        other_mode.id = "revenant".to_string();
        assert!(session_ini(&other_mode, 30, 5, "1").unwrap().contains("TYPE=2\nDURATION_MINUTES=30\nSPAWN_SET=PIT"));
        assert_eq!(feature_header(Some(&other_mode)), "");
    }

    #[test]
    fn scan_keeps_valid_modes_when_a_manifest_is_invalid() {
        let root = tempfile::tempdir().unwrap();
        let base = root.path().join("extension").join("lua").join("new-modes");
        for id in ["valid", "broken", "splitscreen"] {
            let dir = base.join(id);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("mode.lua"), "").unwrap();
            let rules = if id == "broken" { "AI_LIMIT=not-a-number" } else { "BASE_MODE=PRACTICE" };
            fs::write(dir.join("manifest.ini"), format!("[RULES]\n{rules}\n")).unwrap();
        }
        let result = list_csp_modes(root.path().to_string_lossy().to_string()).unwrap();
        assert_eq!(result.modes.len(), 1);
        assert_eq!(result.modes[0].id, "valid");
        assert_eq!(result.errors.len(), 1);
        assert!(result.errors[0].contains("AI_LIMIT"));
    }

    #[test]
    fn drift_tracks_distinguish_configurations_from_installed_circuits() {
        let root = tempfile::tempdir().unwrap();
        let mode = root.path().join("extension").join("lua").join("new-modes").join("drift-challenge");
        fs::create_dir_all(mode.join("tracks")).unwrap();
        fs::write(mode.join("mode.lua"), "").unwrap();
        fs::write(mode.join("manifest.ini"), "[RULES]\nBASE_MODE=PRACTICE\n").unwrap();
        fs::write(mode.join("tracks").join("available.lua"), "").unwrap();
        fs::write(mode.join("tracks").join("missing.lua"), "").unwrap();
        fs::write(mode.join("tracks").join("preview.png"), "").unwrap();
        fs::create_dir_all(root.path().join("content").join("tracks").join("available")).unwrap();
        let tracks = list_drift_challenge_tracks(root.path().to_string_lossy().to_string()).unwrap();
        assert_eq!(tracks.len(), 2);
        assert_eq!(tracks[0].id, "available");
        assert!(tracks[0].installed);
        assert_eq!(tracks[1].id, "missing");
        assert!(!tracks[1].installed);
        let empty = tempfile::tempdir().unwrap();
        let mode = empty.path().join("extension").join("lua").join("new-modes").join("drift-challenge");
        fs::create_dir_all(&mode).unwrap();
        fs::write(mode.join("mode.lua"), "").unwrap();
        fs::write(mode.join("manifest.ini"), "[RULES]\nBASE_MODE=PRACTICE\n").unwrap();
        assert!(list_drift_challenge_tracks(empty.path().to_string_lossy().to_string()).is_err());
    }

    #[test]
    fn updates_only_the_selected_setting() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("extension").join("lua").join("new-modes").join("traffic");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("mode.lua"), "").unwrap();
        fs::write(dir.join("manifest.ini"), "[RULES]\nBASE_MODE=PRACTICE\n").unwrap();
        fs::write(dir.join("settings.ini"), "[SETTINGS]\nTRAFFIC_DENSITY=1000 ; Density; from 100 to 2500\nCARNAGE_MODE=0 ; Carnage; 1 or 0\n").unwrap();
        let cfg = root.path().join("cfg");
        fs::create_dir_all(&cfg).unwrap();
        let state = cfg.join("extension").join("state").join("lua").join("new_modes");
        fs::create_dir_all(&state).unwrap();
        let path = state.join("traffic__settings.ini");
        fs::write(&path, "[SETTINGS]\nTRAFFIC_DENSITY=500 ; keep comment\nOTHER=keep\n").unwrap();
        let ac = root.path().to_string_lossy().to_string();
        let docs = cfg.to_string_lossy().to_string();
        write_csp_mode_setting(ac.clone(), docs.clone(), "traffic".into(), "SETTINGS".into(), "CARNAGE_MODE".into(), "1".into()).unwrap();
        let content = fs::read_to_string(&path).unwrap();
        assert!(content.contains("TRAFFIC_DENSITY=500"));
        assert!(content.contains("OTHER=keep"));
        assert!(content.contains("CARNAGE_MODE=1"));
        write_csp_mode_setting(ac.clone(), docs.clone(), "traffic".into(), "SETTINGS".into(), "TRAFFIC_DENSITY".into(), "600".into()).unwrap();
        let content = fs::read_to_string(&path).unwrap();
        assert!(content.contains("TRAFFIC_DENSITY=600 ; keep comment"));
        assert!(write_csp_mode_setting(ac.clone(), docs.clone(), "traffic".into(), "SETTINGS".into(), "CARNAGE_MODE".into(), "2".into()).is_err());
        assert!(write_csp_mode_setting(ac, docs, "traffic".into(), "SETTINGS".into(), "TRAFFIC_DENSITY".into(), "2600".into()).is_err());
        assert_eq!(fs::read_to_string(path).unwrap(), content);
    }

    #[test]
    fn parses_numeric_setting_constraints() {
        assert_eq!(numeric_constraints("from 100 to 2500, round to 100"), (Some(100.0), Some(2500.0), Some(100.0)));
        assert_eq!(numeric_constraints("from 0.2x to 2; perc."), (Some(0.2), Some(2.0), None));
    }

    #[test]
    fn saves_traffic_slider_boundaries_without_touching_other_settings() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("extension").join("lua").join("new-modes").join("traffic");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("mode.lua"), "").unwrap();
        fs::write(dir.join("manifest.ini"), "[RULES]\nBASE_MODE=PRACTICE\n").unwrap();
        fs::write(dir.join("settings.ini"), "[SETTINGS]\nTRAFFIC_DENSITY=1000 ; Density; from 100 to 2500, round to 100\nSPEED_MULT=1 ; Speed; from 0.2x to 2; perc.\nCARNAGE_MODE=0 ; Carnage; 1 or 0\n").unwrap();
        let cfg = root.path().join("cfg");
        fs::create_dir_all(&cfg).unwrap();
        let ac = root.path().to_string_lossy().to_string();
        let docs = cfg.to_string_lossy().to_string();
        for (key, values) in [("TRAFFIC_DENSITY", ["100", "2500"]), ("SPEED_MULT", ["0.2", "2"])] {
            for value in values {
                write_csp_mode_setting(ac.clone(), docs.clone(), "traffic".into(), "SETTINGS".into(), key.into(), value.into()).unwrap();
                let settings = read_csp_mode_settings(ac.clone(), docs.clone(), "traffic".into()).unwrap();
                assert_eq!(settings.iter().find(|setting| setting.key == key).unwrap().value, value);
            }
        }
        assert!(write_csp_mode_setting(ac.clone(), docs.clone(), "traffic".into(), "SETTINGS".into(), "TRAFFIC_DENSITY".into(), "2501".into()).is_err());
        assert!(write_csp_mode_setting(ac.clone(), docs.clone(), "traffic".into(), "SETTINGS".into(), "SPEED_MULT".into(), "2.1".into()).is_err());
        let settings = read_csp_mode_settings(ac, docs, "traffic".into()).unwrap();
        assert_eq!(settings.iter().find(|setting| setting.key == "TRAFFIC_DENSITY").unwrap().value, "2500");
        assert_eq!(settings.iter().find(|setting| setting.key == "SPEED_MULT").unwrap().value, "2");
        assert_eq!(settings.iter().find(|setting| setting.key == "CARNAGE_MODE").unwrap().value, "0");
    }

    #[test]
    fn detects_disabled_tool_without_confusing_partial_data_for_models() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("extension").join("lua").join("tools").join("disabled").join("csp-traffic-tool");
        fs::create_dir_all(dir.join("data")).unwrap();
        fs::write(dir.join("manifest.ini"), "").unwrap();
        fs::write(dir.join("tool.lua"), "").unwrap();
        fs::write(dir.join("data/license_plate.ttf"), "").unwrap();
        let status = csp_traffic_tool_status(root.path().to_string_lossy().to_string()).unwrap();
        assert_eq!(status.state, "disabled");
        assert!(!status.data_present);
    }

    #[test]
    fn checks_traffic_json_for_the_selected_layout() {
        let root = tempfile::tempdir().unwrap();
        let track = root.path().join("content").join("tracks").join("track");
        fs::create_dir_all(track.join("data")).unwrap();
        fs::create_dir_all(track.join("layout with spaces").join("data")).unwrap();
        fs::write(track.join("data").join("traffic.json"), "{}").unwrap();
        let ac = root.path().to_string_lossy().to_string();
        let check = |track: &str, layout: &str| csp_traffic_track_has_config(ac.clone(), track.into(), layout.into());
        assert!(check("track", "").unwrap());
        assert!(check("track", "track").unwrap());
        assert!(check("track", "default").unwrap());
        assert!(!check("track", "layout with spaces").unwrap());
        fs::write(track.join("layout with spaces").join("data").join("traffic.json"), "{}").unwrap();
        assert!(check("track", "layout with spaces").unwrap());
        assert!(!check("track", "other").unwrap());
        assert!(check("../track", "").is_err());
        assert!(check("track", "../layout").is_err());
    }

    #[test]
    fn prepares_traffic_tool_without_changing_existing_destination() {
        let root = tempfile::tempdir().unwrap();
        let tools = root.path().join("extension").join("lua").join("tools");
        let source = tools.join("disabled").join("csp-traffic-tool");
        let target = tools.join("csp-traffic-tool");
        fs::create_dir_all(source.join("src")).unwrap();
        fs::write(source.join("manifest.ini"), "manifest").unwrap();
        fs::write(source.join("tool.lua"), "original").unwrap();
        fs::write(source.join("src").join("module.lua"), "module").unwrap();
        let ac = root.path().to_string_lossy().to_string();

        csp_prepare_traffic_tool(ac.clone()).unwrap();
        assert_eq!(fs::read_to_string(target.join("tool.lua")).unwrap(), "original");
        assert_eq!(fs::read_to_string(target.join("src").join("module.lua")).unwrap(), "module");
        assert_eq!(fs::read_to_string(source.join("tool.lua")).unwrap(), "original");
        fs::write(target.join("tool.lua"), "custom").unwrap();
        csp_prepare_traffic_tool(ac.clone()).unwrap();
        assert_eq!(fs::read_to_string(target.join("tool.lua")).unwrap(), "custom");

        let incomplete = tempfile::tempdir().unwrap();
        let tools = incomplete.path().join("extension").join("lua").join("tools");
        let source = tools.join("disabled").join("csp-traffic-tool");
        let target = tools.join("csp-traffic-tool");
        fs::create_dir_all(&source).unwrap();
        fs::write(source.join("manifest.ini"), "manifest").unwrap();
        fs::write(source.join("tool.lua"), "original").unwrap();
        fs::create_dir(&target).unwrap();
        fs::write(target.join("custom.txt"), "keep").unwrap();
        csp_prepare_traffic_tool(incomplete.path().to_string_lossy().to_string()).unwrap();
        assert_eq!(fs::read_to_string(target.join("custom.txt")).unwrap(), "keep");
        assert!(!target.join("tool.lua").exists());
    }

    #[test]
    fn missing_traffic_tool_is_not_created() {
        let root = tempfile::tempdir().unwrap();
        csp_prepare_traffic_tool(root.path().to_string_lossy().to_string()).unwrap();
        assert!(!root.path().join("extension").join("lua").join("tools").join("csp-traffic-tool").exists());
    }
}
