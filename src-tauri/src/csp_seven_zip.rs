use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

fn checked_path(name: &str) -> Result<PathBuf, String> {
    let normalized = name.replace('\\', "/");
    if normalized.starts_with('/') || normalized.contains(':') || normalized.contains('\0') {
        return Err(format!("Chemin d'archive invalide : {name}"));
    }
    let path = Path::new(&normalized);
    if path
        .components()
        .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err(format!("Chemin d'archive invalide : {name}"));
    }
    if path.as_os_str().is_empty() {
        return Err("Chemin d'archive vide.".into());
    }
    Ok(path.to_path_buf())
}

pub(crate) fn relative_name<'a>(name: &'a str, root_prefix: &str) -> Option<&'a str> {
    name.strip_prefix(root_prefix)
        .filter(|relative| !relative.is_empty())
}

pub(crate) fn extracted_file(root: &Path, name: &str) -> Result<PathBuf, String> {
    let relative = checked_path(name)?;
    let mut path = root.to_path_buf();
    for component in relative.components() {
        path.push(component.as_os_str());
        let metadata = std::fs::symlink_metadata(&path)
            .map_err(|error| format!("Fichier extrait introuvable {name} : {error}"))?;
        if metadata.file_type().is_symlink() {
            return Err(format!("Lien non autorisé dans l'archive : {name}"));
        }
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::fs::MetadataExt;
            if metadata.file_attributes() & 0x400 != 0 {
                return Err(format!(
                    "Point de réanalyse non autorisé dans l'archive : {name}"
                ));
            }
        }
    }
    if !path.is_file() {
        return Err(format!("Fichier extrait invalide : {name}"));
    }
    Ok(path)
}

pub(crate) fn extract_archive(
    executable: &Path,
    archive: &Path,
    entries: &[String],
    mut progress: impl FnMut(f64),
) -> Result<tempfile::TempDir, String> {
    for entry in entries {
        checked_path(entry)?;
    }
    let temp = tempfile::Builder::new()
        .prefix("qarl_csp_")
        .tempdir()
        .map_err(|error| format!("Dossier temporaire impossible à créer : {error}"))?;
    let mut command = Command::new(executable);
    command
        .arg("x")
        .arg(format!("-o{}", temp.path().display()))
        .args(["-y", "-bso0", "-bse1", "-bsp1"])
        .arg("--")
        .arg(archive)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(target_os = "windows")]
    command.creation_flags(0x08000000);
    let mut child = command
        .spawn()
        .map_err(|error| format!("Impossible de lancer 7-Zip : {error}"))?;
    let mut stdout = child.stdout.take().ok_or("Sortie 7-Zip indisponible.")?;
    let mut buffer = [0; 1024];
    let mut pending = String::new();
    let mut last_percent = 0;
    loop {
        let count = match stdout.read(&mut buffer) {
            Ok(count) => count,
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "Lecture de la progression 7-Zip impossible : {error}"
                ));
            }
        };
        if count == 0 {
            break;
        }
        pending.push_str(&String::from_utf8_lossy(&buffer[..count]));
        while let Some(index) = pending.find(['\r', '\n']) {
            let line = pending[..index].trim();
            if let Some((number, _)) = line.split_once('%') {
                if let Ok(percent) = number.trim().parse::<u8>() {
                    if percent <= 100 && percent > last_percent {
                        last_percent = percent;
                        progress(percent as f64);
                    }
                }
            }
            pending.drain(..=index);
        }
        if pending.len() > 4096 {
            pending.clear();
        }
    }
    let status = child
        .wait()
        .map_err(|error| format!("Attente de 7-Zip impossible : {error}"))?;
    if !status.success() {
        return Err(format!(
            "Extraction 7-Zip échouée (code {}). Vérifie l'archive et son mot de passe.",
            status
                .code()
                .map_or_else(|| "inconnu".into(), |code| code.to_string())
        ));
    }
    Ok(temp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_archive_paths() {
        assert!(checked_path("Sol 2.2.9/apps/python/file.ini").is_ok());
        for path in [
            "../escape",
            "/absolute",
            "C:/escape",
            "folder/../../escape",
            "file:stream",
            "",
        ] {
            assert!(checked_path(path).is_err(), "{path}");
        }
    }

    #[test]
    fn skips_entries_outside_the_selected_root() {
        assert_eq!(
            relative_name("Sol/apps/python/file.ini", "Sol/"),
            Some("apps/python/file.ini")
        );
        assert_eq!(relative_name("README.pdf", "Sol/"), None);
        assert_eq!(relative_name("Sol/", "Sol/"), None);
        assert_eq!(
            relative_name("apps/python/file.ini", ""),
            Some("apps/python/file.ini")
        );
    }

    #[test]
    fn extracts_solid_archive_in_one_pass() {
        let seven_zip = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("resources")
            .join("7z.exe");
        let source = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(source.path().join("Sol/apps")).unwrap();
        std::fs::write(source.path().join("Sol/apps/a.txt"), b"first").unwrap();
        std::fs::write(source.path().join("Sol/apps/b.txt"), b"second").unwrap();
        let archive = source.path().join("test.7z");
        let status = Command::new(&seven_zip)
            .current_dir(source.path())
            .args(["a", "-t7z", "-ms=on", "-bd", "-bso0"])
            .arg(&archive)
            .arg("Sol")
            .status()
            .unwrap();
        assert!(status.success());
        let entries = vec!["Sol/apps/a.txt".into(), "Sol/apps/b.txt".into()];
        let temp = extract_archive(&seven_zip, &archive, &entries, |_| {}).unwrap();
        assert_eq!(
            std::fs::read(extracted_file(temp.path(), &entries[0]).unwrap()).unwrap(),
            b"first"
        );
        assert_eq!(
            std::fs::read(extracted_file(temp.path(), &entries[1]).unwrap()).unwrap(),
            b"second"
        );
        assert!(extract_archive(&seven_zip, &archive, &["../escape".into()], |_| {}).is_err());
        let invalid = source.path().join("broken.7z");
        std::fs::write(&invalid, b"not an archive").unwrap();
        assert!(extract_archive(&seven_zip, &invalid, &entries, |_| {}).is_err());
    }
}
