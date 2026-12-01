use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;
use std::io::Seek;
use std::io::SeekFrom;
use std::path::Path;

pub fn read_latest_recipe(path: &Path) -> Option<klm::storage::KpackRecipe> {
    let mut file = File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    if len == 0 {
        return None;
    }

    // Lit au maximum les 64 derniers Mo (largement suffisant pour les derniers snapshots)
    const TAIL_BYTES: u64 = 64 * 1024 * 1024;
    let start = len.saturating_sub(TAIL_BYTES);
    file.seek(SeekFrom::Start(start)).ok()?;

    let mut reader = BufReader::new(file);
    // Si on a démarré au milieu du fichier, on ignore la première ligne potentiellement coupée
    if start > 0 {
        let mut discard = String::new();
        let _ = reader.read_line(&mut discard);
    }

    let mut last_valid = None;
    for line in reader.lines().map_while(Result::ok) {
        if let Ok(recipe) = serde_json::from_str::<klm::storage::KpackRecipe>(&line) {
            last_valid = Some(recipe);
        }
    }

    // Fallback complet uniquement si un snapshot dépasse 64 Mo
    if last_valid.is_none() && start > 0 {
        let full_file = File::open(path).ok()?;
        for line in BufReader::new(full_file).lines().map_while(Result::ok) {
            if let Ok(recipe) = serde_json::from_str::<klm::storage::KpackRecipe>(&line) {
                last_valid = Some(recipe);
            }
        }
    }
    last_valid
}
