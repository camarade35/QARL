use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{BufReader, Read, Write};
use std::path::{Path, PathBuf};

use super::traffic_car::{install_car_in, list_cars, safe_name, tool_data, TrafficCarResult};

const STATE: &str = "lists.json";
const LIBRARY: &str = "library";
const PENDING: &str = "pending";

#[derive(Clone, Deserialize, Serialize)]
struct CarList {
    id: u64,
    name: String,
    cars: Vec<String>,
}

#[derive(Deserialize, Serialize)]
struct State {
    selected: u64,
    next_id: u64,
    lists: Vec<CarList>,
    active: Vec<String>,
}

#[derive(Serialize)]
pub struct TrafficLists {
    initialized: bool,
    selected: u64,
    lists: Vec<CarList>,
    cars: Vec<String>,
}

fn root(ac: &Path) -> PathBuf {
    ac.join("extension").join("lua").join("tools").join("qarl-traffic-lists")
}

fn read_state(root: &Path) -> Result<State, String> {
    let path = root.join(STATE);
    let bytes = fs::read(&path).map_err(|e| format!("Lecture de {} : {e}", path.display()))?;
    serde_json::from_slice(&bytes).map_err(|e| format!("Lecture de {} : {e}", path.display()))
}

fn write_state(root: &Path, state: &State) -> Result<(), String> {
    let mut file = tempfile::NamedTempFile::new_in(root).map_err(|e| format!("Création des listes : {e}"))?;
    serde_json::to_writer_pretty(&mut file, state).map_err(|e| format!("Écriture des listes : {e}"))?;
    file.flush().map_err(|e| format!("Écriture des listes : {e}"))?;
    file.persist(root.join(STATE)).map_err(|e| format!("Enregistrement des listes : {}", e.error))?;
    Ok(())
}

fn regular(path: &Path) -> Result<(), String> {
    let metadata = fs::symlink_metadata(path).map_err(|e| format!("Lecture de {} : {e}", path.display()))?;
    if !metadata.file_type().is_file() {
        return Err(format!("{} n'est pas un fichier ordinaire.", path.display()));
    }
    Ok(())
}

fn files_for_car(data: &Path, id: &str) -> Result<Vec<String>, String> {
    if !safe_name(id) { return Err("Identifiant de voiture invalide.".into()); }
    let json = format!("{id}.json");
    let path = data.join(&json);
    regular(&path)?;
    let content = fs::read(&path).map_err(|e| format!("Lecture de {} : {e}", path.display()))?;
    let value: serde_json::Value = serde_json::from_slice(&content)
        .map_err(|e| format!("Définition {} invalide : {e}", path.display()))?;
    let mut files = vec![json];
    for key in ["main", "lod", "collider"] {
        let name = value.get(key).and_then(|v| v.as_str())
            .filter(|s| safe_name(s) && Path::new(s).extension().is_some_and(|ext| ext.eq_ignore_ascii_case("kn5")))
            .ok_or_else(|| format!("Chemin {key} non pris en charge dans {}.", path.display()))?;
        regular(&data.join(name))?;
        files.push(name.to_string());
    }
    Ok(files)
}

fn files_for_cars(data: &Path, cars: &[String]) -> Result<BTreeSet<String>, String> {
    let mut names = BTreeMap::new();
    for id in cars {
        for name in files_for_car(data, id)? {
            let folded = name.to_lowercase();
            if let Some(previous) = names.insert(folded, name.clone()) {
                if previous != name {
                    return Err(format!("Noms de fichiers ambigus : {previous}, {name}."));
                }
            }
        }
    }
    Ok(names.into_values().collect())
}

fn equal_files(a: &Path, b: &Path) -> Result<bool, String> {
    regular(a)?;
    regular(b)?;
    let mut a = BufReader::new(fs::File::open(a).map_err(|e| e.to_string())?);
    let mut b = BufReader::new(fs::File::open(b).map_err(|e| e.to_string())?);
    let mut x = [0u8; 65536];
    let mut y = [0u8; 65536];
    loop {
        let n = a.read(&mut x).map_err(|e| format!("Comparaison Traffic : {e}"))?;
        let m = b.read(&mut y).map_err(|e| format!("Comparaison Traffic : {e}"))?;
        if n != m || x[..n] != y[..m] { return Ok(false); }
        if n == 0 { return Ok(true); }
    }
}

fn selected(state: &State) -> Result<&CarList, String> {
    state.lists.iter().find(|list| list.id == state.selected)
        .ok_or_else(|| "Liste Traffic sélectionnée introuvable.".into())
}

fn check_pending(root: &Path) -> Result<(), String> {
    match fs::symlink_metadata(root.join(PENDING)) {
        Ok(_) => return Err(format!("Une opération Traffic a été interrompue. Sauvegarde conservée dans {} ; aucune nouvelle modification n'a été effectuée.", root.join(PENDING).display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("Lecture de la sauvegarde Traffic : {e}")),
    }
    Ok(())
}

fn purge(root: &Path, id: &str) -> Result<(), String> {
    check_pending(root)?;
    let state = read_state(root)?;
    if state.active.iter().any(|car| car == id) || state.lists.iter().any(|list| list.cars.iter().any(|car| car == id)) {
        return Err("Cette voiture est encore utilisée par une liste ou par le trafic actif. Retire-la des listes et lance une autre sélection avant de la supprimer de la bibliothèque.".into());
    }
    let library = root.join(LIBRARY);
    let own: BTreeSet<_> = files_for_car(&library, id)?.into_iter().collect();
    let other: Vec<_> = list_cars(&library)?.into_iter().filter(|car| car != id).collect();
    let shared = files_for_cars(&library, &other)?;
    let files: Vec<_> = own.difference(&shared).collect();
    let staging = tempfile::Builder::new().prefix(".qarl-purge-").tempdir_in(root)
        .map_err(|e| format!("Préparation de la suppression : {e}"))?;
    let mut moved = Vec::new();
    for name in files {
        if let Err(error) = fs::rename(library.join(name), staging.path().join(name)) {
            let mut failed = Vec::new();
            for old in moved.iter().rev() {
                if let Err(e) = fs::hard_link(staging.path().join(old), library.join(old)) {
                    failed.push(format!("{old} : {e}"));
                }
            }
            if !failed.is_empty() {
                let path = staging.keep();
                return Err(format!("Suppression de {name} : {error}. Restauration incomplète : {}. Sauvegarde : {}", failed.join("; "), path.display()));
            }
            return Err(format!("Suppression de {name} : {error}"));
        }
        moved.push(name);
    }
    staging.close().map_err(|e| format!("Nettoyage de la suppression : {e}"))
}

#[tauri::command]
pub async fn traffic_lists_purge(ac_path: String, car_id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = super::csp_modes::TRAFFIC_TOOL_LOCK.lock().map_err(|e| format!("Verrouillage Traffic : {e}"))?;
        purge(&root(Path::new(&ac_path)), &car_id)
    }).await.map_err(|e| format!("Suppression Traffic interrompue : {e}"))?
}

fn snapshot(root: &Path) -> Result<TrafficLists, String> {
    if !root.exists() {
        return Ok(TrafficLists { initialized: false, selected: 0, lists: Vec::new(), cars: Vec::new() });
    }
    check_pending(root)?;
    let state = read_state(root)?;
    selected(&state)?;
    let cars = list_cars(&root.join(LIBRARY))?;
    Ok(TrafficLists { initialized: true, selected: state.selected, lists: state.lists, cars })
}

fn initialize(ac: &Path) -> Result<TrafficLists, String> {
    let data = tool_data(ac)?;
    let root = root(ac);
    if root.exists() { return snapshot(&root); }
    let cars = list_cars(&data)?;
    let files = files_for_cars(&data, &cars)?;
    let tool = root.parent().ok_or("Dossier Traffic invalide.")?;
    let staging = tempfile::Builder::new().prefix(".qarl-lists-init-").tempdir_in(tool)
        .map_err(|e| format!("Création de la bibliothèque : {e}"))?;
    let library = staging.path().join(LIBRARY);
    fs::create_dir(&library).map_err(|e| format!("Création de la bibliothèque : {e}"))?;
    for name in files {
        fs::copy(data.join(&name), library.join(&name)).map_err(|e| format!("Copie de {name} : {e}"))?;
    }
    let state = State {
        selected: 0, next_id: 1,
        lists: vec![CarList { id: 0, name: String::new(), cars: cars.clone() }],
        active: cars,
    };
    write_state(staging.path(), &state)?;
    fs::rename(staging.path(), &root).map_err(|e| format!("Installation de la bibliothèque : {e}"))?;
    snapshot(&root)
}

#[tauri::command]
pub async fn traffic_lists_get(ac_path: String) -> Result<TrafficLists, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = super::csp_modes::TRAFFIC_TOOL_LOCK.lock().map_err(|e| format!("Verrouillage Traffic : {e}"))?;
        snapshot(&root(Path::new(&ac_path)))
    }).await.map_err(|e| format!("Lecture des listes interrompue : {e}"))?
}

#[tauri::command]
pub async fn traffic_lists_initialize(ac_path: String) -> Result<TrafficLists, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = super::csp_modes::TRAFFIC_TOOL_LOCK.lock().map_err(|e| format!("Verrouillage Traffic : {e}"))?;
        initialize(Path::new(&ac_path))
    }).await.map_err(|e| format!("Initialisation des listes interrompue : {e}"))?
}

#[tauri::command]
pub fn traffic_lists_change(ac_path: String, action: String, list_id: u64, name: String, car_id: String) -> Result<TrafficLists, String> {
    let _guard = super::csp_modes::TRAFFIC_TOOL_LOCK.lock().map_err(|e| format!("Verrouillage Traffic : {e}"))?;
    let root = root(Path::new(&ac_path));
    check_pending(&root)?;
    let mut state = read_state(&root)?;
    match action.as_str() {
        "create" | "rename" => {
            let name = name.trim();
            if name.is_empty() || name.len() > 100 || name.chars().any(char::is_control) {
                return Err("Nom de liste invalide.".into());
            }
            if state.lists.iter().any(|l| (action == "create" || l.id != list_id) && l.name.eq_ignore_ascii_case(name)) {
                return Err("Une liste porte déjà ce nom.".into());
            }
            if action == "create" {
                let id = state.next_id;
                state.next_id = id.checked_add(1).ok_or("Trop de listes.")?;
                state.lists.push(CarList { id, name: name.into(), cars: Vec::new() });
                state.selected = id;
            } else {
                if list_id == 0 { return Err("La liste par défaut ne peut pas être renommée.".into()); }
                state.lists.iter_mut().find(|l| l.id == list_id).ok_or("Liste introuvable.")?.name = name.into();
            }
        }
        "select" => {
            if !state.lists.iter().any(|l| l.id == list_id) { return Err("Liste introuvable.".into()); }
            state.selected = list_id;
        }
        "delete" => {
            if list_id == 0 { return Err("La liste par défaut ne peut pas être supprimée.".into()); }
            if !state.lists.iter().any(|l| l.id == list_id) { return Err("Liste introuvable.".into()); }
            state.lists.retain(|l| l.id != list_id);
            if state.selected == list_id { state.selected = 0; }
        }
        "add" | "remove" => {
            if !safe_name(&car_id) { return Err("Identifiant de voiture invalide.".into()); }
            let list = state.lists.iter_mut().find(|l| l.id == list_id).ok_or("Liste introuvable.")?;
            if action == "add" {
                files_for_car(&root.join(LIBRARY), &car_id)?;
                if !list.cars.contains(&car_id) { list.cars.push(car_id); }
            } else {
                if !list.cars.contains(&car_id) { return Err("Voiture absente de la liste.".into()); }
                list.cars.retain(|car| car != &car_id);
            }
        }
        _ => return Err("Opération Traffic inconnue.".into()),
    }
    write_state(&root, &state)?;
    snapshot(&root)
}

#[tauri::command]
pub async fn traffic_lists_add_car(ac_path: String, car_id: String, list_id: u64) -> Result<TrafficCarResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = super::csp_modes::TRAFFIC_TOOL_LOCK.lock().map_err(|e| format!("Verrouillage Traffic : {e}"))?;
        let ac = Path::new(&ac_path);
        let root = root(ac);
        check_pending(&root)?;
        let mut state = read_state(&root)?;
        let list = state.lists.iter_mut().find(|l| l.id == list_id).ok_or("Liste introuvable.")?;
        let result = install_car_in(ac, &car_id, &[], &root.join(LIBRARY))?;
        if !list.cars.contains(&car_id) { list.cars.push(car_id); }
        write_state(&root, &state)?;
        Ok(result)
    }).await.map_err(|e| format!("Ajout Traffic interrompu : {e}"))?
}

fn apply(ac: &Path) -> Result<(), String> {
    let root = root(ac);
    if !root.exists() { return Ok(()); }
    check_pending(&root)?;
    let mut state = read_state(&root)?;
    let next = selected(&state)?.cars.clone();
    if next.is_empty() { return Err("La liste Traffic sélectionnée est vide ; ajoute une voiture avant de lancer.".into()); }
    let data = tool_data(ac)?;
    let library = root.join(LIBRARY);
    let old = files_for_cars(&library, &state.active)?;
    let new = files_for_cars(&library, &next)?;
    let mut present = list_cars(&data)?;
    let mut expected = state.active.clone();
    present.sort();
    expected.sort();
    if present != expected { return Err("Les voitures dans le dossier Traffic ont changé hors de QARL ; aucune modification effectuée.".into()); }
    for name in &old {
        if !equal_files(&data.join(name), &library.join(name))? {
            return Err(format!("Le fichier Traffic {name} a été modifié hors de QARL ; aucune modification effectuée."));
        }
    }
    let remove: Vec<_> = old.difference(&new).cloned().collect();
    let add: Vec<_> = new.difference(&old).cloned().collect();
    if remove.is_empty() && add.is_empty() { return Ok(()); }
    for name in &add {
        match fs::symlink_metadata(data.join(name)) {
            Ok(_) => return Err(format!("Le fichier Traffic {name} existe déjà ; aucune modification effectuée.")),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("Lecture de {name} : {error}")),
        }
    }
    let staging = tempfile::Builder::new().prefix(".qarl-lists-stage-").tempdir_in(&root)
        .map_err(|e| format!("Création de la sauvegarde : {e}"))?;
    let backup = staging.path().join("backup");
    let staged = staging.path().join("new");
    fs::create_dir(&backup).map_err(|e| format!("Création de la sauvegarde : {e}"))?;
    fs::create_dir(&staged).map_err(|e| format!("Création des fichiers temporaires : {e}"))?;
    for name in &add {
        fs::copy(library.join(name), staged.join(name)).map_err(|e| format!("Préparation de {name} : {e}"))?;
    }
    let journal = serde_json::json!({ "remove": remove, "add": add });
    fs::write(staging.path().join("operation.json"), serde_json::to_vec_pretty(&journal).map_err(|e| e.to_string())?)
        .map_err(|e| format!("Préparation du journal Traffic : {e}"))?;
    let pending = root.join(PENDING);
    fs::rename(staging.path(), &pending).map_err(|e| format!("Préparation de la sauvegarde : {e}"))?;
    let backup = pending.join("backup");
    let staged = pending.join("new");
    let mut moved = Vec::new();
    let mut installed = Vec::new();
    let result = (|| -> Result<(), String> {
        for name in &remove {
            fs::rename(data.join(name), backup.join(name)).map_err(|e| format!("Sauvegarde de {name} : {e}"))?;
            moved.push(name);
            if !equal_files(&backup.join(name), &library.join(name))? {
                return Err(format!("Le fichier Traffic {name} a été modifié pendant l'application."));
            }
        }
        for name in &add {
            if fs::hard_link(staged.join(name), data.join(name)).is_ok() {
                installed.push(name);
            } else {
                let mut input = fs::File::open(staged.join(name)).map_err(|e| format!("Lecture de {name} : {e}"))?;
                let mut output = fs::OpenOptions::new().write(true).create_new(true).open(data.join(name))
                    .map_err(|e| format!("Installation de {name} : {e}"))?;
                installed.push(name);
                std::io::copy(&mut input, &mut output).map_err(|e| format!("Installation de {name} : {e}"))?;
            }
        }
        state.active = next;
        write_state(&root, &state)?;
        Ok(())
    })();
    if let Err(error) = result {
        let mut restore_errors = Vec::new();
        for name in installed.iter().rev() {
            if let Err(e) = fs::remove_file(data.join(name)) { restore_errors.push(format!("{name} : {e}")); }
        }
        for name in moved.iter().rev() {
            if let Err(e) = fs::hard_link(backup.join(name), data.join(name)) {
                restore_errors.push(format!("{name} : {e}"));
            } else if let Err(e) = fs::remove_file(backup.join(name)) {
                restore_errors.push(format!("{name} : {e}"));
            }
        }
        if !restore_errors.is_empty() {
            return Err(format!("{error}. Restauration incomplète : {}. Sauvegarde : {}", restore_errors.join("; "), pending.display()));
        }
        fs::remove_dir_all(&pending).map_err(|e| format!("{error}. Nettoyage impossible : {e}. Dossier : {}", pending.display()))?;
        return Err(error);
    }
    fs::remove_dir_all(&pending).map_err(|e| format!("Liste appliquée, mais nettoyage impossible : {e}. Dossier : {}", pending.display()))?;
    Ok(())
}

#[tauri::command]
pub async fn traffic_lists_apply(ac_path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = super::csp_modes::TRAFFIC_TOOL_LOCK.lock().map_err(|e| format!("Verrouillage Traffic : {e}"))?;
        apply(Path::new(&ac_path))
    }).await.map_err(|e| format!("Application de la liste Traffic interrompue : {e}"))?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (tempfile::TempDir, PathBuf) {
        let ac = tempfile::tempdir().unwrap();
        let tool = ac.path().join("extension").join("lua").join("tools").join("csp-traffic-tool");
        let data = tool.join("data");
        fs::create_dir_all(&data).unwrap();
        fs::write(tool.join("tool.lua"), "").unwrap();
        fs::write(tool.join("manifest.ini"), "").unwrap();
        fs::write(data.join("license_plate.ttf"), b"font").unwrap();
        fs::write(data.join("unmanaged.kn5"), b"untouched").unwrap();
        for name in ["shared.kn5", "a_lod.kn5", "b_lod.kn5"] {
            fs::write(data.join(name), name).unwrap();
        }
        for (id, lod) in [("a", "a_lod.kn5"), ("b", "b_lod.kn5")] {
            fs::write(data.join(format!("{id}.json")), format!(r#"{{"main":"shared.kn5","lod":"{lod}","collider":"shared.kn5"}}"#)).unwrap();
        }
        (ac, data)
    }

    #[test]
    fn switches_only_at_launch_and_preserves_shared_and_unmanaged_files() {
        let (ac, data) = fixture();
        initialize(ac.path()).unwrap();
        let root = root(ac.path());
        let mut state = read_state(&root).unwrap();
        state.lists.push(CarList { id: 1, name: "One".into(), cars: vec!["a".into()] });
        state.selected = 1;
        write_state(&root, &state).unwrap();
        assert!(data.join("b.json").exists());
        apply(ac.path()).unwrap();
        assert!(!data.join("b.json").exists());
        assert!(!data.join("b_lod.kn5").exists());
        assert!(data.join("a.json").exists());
        assert_eq!(fs::read(data.join("shared.kn5")).unwrap(), b"shared.kn5");
        assert_eq!(fs::read(data.join("license_plate.ttf")).unwrap(), b"font");
        assert_eq!(fs::read(data.join("unmanaged.kn5")).unwrap(), b"untouched");
        apply(ac.path()).unwrap();
        let mut state = read_state(&root).unwrap();
        state.selected = 0;
        write_state(&root, &state).unwrap();
        apply(ac.path()).unwrap();
        assert!(data.join("b.json").exists());
        assert!(data.join("b_lod.kn5").exists());
    }

    #[test]
    fn refuses_empty_or_external_changes_without_touching_data() {
        let (ac, data) = fixture();
        initialize(ac.path()).unwrap();
        let root = root(ac.path());
        let mut state = read_state(&root).unwrap();
        state.lists.push(CarList { id: 1, name: "Empty".into(), cars: vec![] });
        state.selected = 1;
        write_state(&root, &state).unwrap();
        assert!(apply(ac.path()).unwrap_err().contains("vide"));
        assert!(data.join("b.json").exists());
        state.lists[1].cars.push("a".into());
        write_state(&root, &state).unwrap();
        fs::write(data.join("b_lod.kn5"), b"user modification").unwrap();
        assert!(apply(ac.path()).unwrap_err().contains("modifié"));
        assert_eq!(fs::read(data.join("b_lod.kn5")).unwrap(), b"user modification");
        assert!(data.join("b.json").exists());
    }

    #[test]
    fn refuses_unknown_new_definitions_and_interrupted_operation() {
        let (ac, data) = fixture();
        initialize(ac.path()).unwrap();
        fs::write(data.join("other.json"), "{}").unwrap();
        assert!(apply(ac.path()).unwrap_err().contains("hors de QARL"));
        assert!(data.join("other.json").exists());
        fs::create_dir(root(ac.path()).join(PENDING)).unwrap();
        assert!(apply(ac.path()).unwrap_err().contains("interrompue"));
        assert!(data.join("a.json").exists());
    }

    #[test]
    fn purge_refuses_used_cars_and_keeps_shared_models() {
        let (ac, data) = fixture();
        initialize(ac.path()).unwrap();
        let root = root(ac.path());
        assert!(purge(&root, "b").is_err());
        let mut state = read_state(&root).unwrap();
        state.lists[0].cars.retain(|id| id != "b");
        write_state(&root, &state).unwrap();
        assert!(purge(&root, "b").is_err());
        apply(ac.path()).unwrap();
        purge(&root, "b").unwrap();
        assert!(!root.join(LIBRARY).join("b.json").exists());
        assert!(!root.join(LIBRARY).join("b_lod.kn5").exists());
        assert!(root.join(LIBRARY).join("shared.kn5").exists());
        assert!(data.join("a.json").exists());
    }

    #[test]
    fn refuses_non_model_references_before_initializing() {
        let (ac, data) = fixture();
        fs::write(data.join("a.json"), r#"{"main":"license_plate.ttf","lod":"a_lod.kn5","collider":"shared.kn5"}"#).unwrap();
        assert!(initialize(ac.path()).is_err());
        assert!(!root(ac.path()).exists());
        assert_eq!(fs::read(data.join("license_plate.ttf")).unwrap(), b"font");
    }

    #[test]
    fn choosing_and_editing_lists_does_not_change_live_data() {
        let (ac, data) = fixture();
        initialize(ac.path()).unwrap();
        let path = ac.path().to_str().unwrap().to_string();
        traffic_lists_change(path.clone(), "create".into(), 0, "City".into(), String::new()).unwrap();
        let state = read_state(&root(ac.path())).unwrap();
        assert_eq!(state.selected, 1);
        assert!(data.join("a.json").exists() && data.join("b.json").exists());
        traffic_lists_change(path.clone(), "add".into(), 1, String::new(), "a".into()).unwrap();
        traffic_lists_change(path.clone(), "remove".into(), 0, String::new(), "a".into()).unwrap();
        assert!(data.join("a.json").exists() && data.join("b.json").exists());
        apply(ac.path()).unwrap();
        assert!(data.join("a.json").exists() && !data.join("b.json").exists());
    }

    #[test]
    fn adding_library_car_does_not_install_until_launch() {
        let (ac, data) = fixture();
        initialize(ac.path()).unwrap();
        let car = ac.path().join("content").join("cars").join("new_car");
        fs::create_dir_all(car.join("data")).unwrap();
        fs::write(car.join("data").join("lods.ini"), "[LOD_0]\nFILE=car.kn5\n").unwrap();
        fs::write(car.join("car.kn5"), b"new model").unwrap();
        fs::write(car.join("collider.kn5"), b"new collider").unwrap();
        tauri::async_runtime::block_on(traffic_lists_add_car(ac.path().to_str().unwrap().into(), "new_car".into(), 0)).unwrap();
        assert!(root(ac.path()).join(LIBRARY).join("new_car.json").exists());
        assert!(!data.join("new_car.json").exists());
        apply(ac.path()).unwrap();
        assert!(data.join("new_car.json").exists());
        assert_eq!(fs::read(data.join("new_car.kn5")).unwrap(), b"new model");
    }
}
