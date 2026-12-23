//! Ce qu'on peut lancer : apps du menu Démarrer, apps maison (`<racine>\*\dist`), jeux, projets,
//! fichiers et dossiers. Tout est lu sur un thread de fond ; rien ici ne touche à l'interface.
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Genre {
    App,
    Maison,
    Jeu,
    Commande,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Item {
    pub genre: Genre,
    pub nom: String,
    /// Chemin, URL ou identifiant de commande : sert aussi de clé pour l'apprentissage.
    pub cible: String,
    pub detail: String,
    /// Image (voir `Res::img`).
    #[serde(default)]
    pub img: Option<String>,
    /// Identifiant du jeu dans la bibliothèque d'Ultimate (pour `Ultimate --play <id>`).
    #[serde(default)]
    pub id: Option<String>,
}

/// Dossier virtuel de Windows où chaque appli s'ouvre par son identifiant.
pub const DOSSIER_APPLIS: &str = "shell:AppsFolder\\";

/// Dossier qui contient les applis, quand Launcher tourne depuis lui (`<racine>\\lanceur\\dist`).
pub fn racine_dev() -> Option<PathBuf> {
    std::env::var_os("LANCEUR_DEV").map(PathBuf::from).or_else(socle::voisines::racine)
}

static PROJETS: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);

/// Dossier des projets choisi dans les réglages (vide : automatique).
pub fn choisir_projets(d: &str) {
    if let Ok(mut p) = PROJETS.lock() {
        *p = Some(d.trim().trim_matches('"')).filter(|d| !d.is_empty()).map(PathBuf::from);
    }
}

/// Dossier des projets : celui des réglages, sinon celui des applis. `None` : à choisir (jamais un
/// dossier deviné, il montrerait n'importe quoi).
pub fn dossier_projets() -> Option<PathBuf> {
    PROJETS.lock().ok().and_then(|p| p.clone()).or_else(racine_dev)
}

fn env(k: &str) -> Option<PathBuf> {
    std::env::var_os(k).map(PathBuf::from)
}

/// Apps (menu Démarrer + apps maison) et jeux, dédoublonnés par nom ; `store` : aussi les applis du
/// Microsoft Store (plusieurs secondes si la machine est chargée : jamais au démarrage).
pub fn items(store: bool) -> Vec<Item> {
    let mut v = Vec::new();
    jeux(&mut v); // avant le menu Démarrer : le jeu gagne sur son raccourci
    maison(&mut v);
    for d in [env("APPDATA").map(|a| a.join("Microsoft\\Windows\\Start Menu\\Programs")), env("ProgramData").map(|a| a.join("Microsoft\\Windows\\Start Menu\\Programs"))].into_iter().flatten() {
        menu_demarrer(&d, 0, &mut v);
    }
    if store {
        v.extend(crate::icones::applis_store().into_iter().map(|(nom, id)| {
            let cible = format!("{DOSSIER_APPLIS}{id}");
            Item { genre: Genre::App, nom, img: Some(format!("p:{cible}")), cible, detail: String::new(), id: None }
        }));
    }
    let mut vus = std::collections::HashSet::new();
    v.retain(|i| vus.insert(socle::fuzzy::fold(&i.nom)));
    v
}

/// Raccourci `.url` du menu Démarrer à proposer : pas les jeux Steam et Epic (déjà lus à la source),
/// ni le site web qu'un programme pose dans son dossier.
fn adresse_utile(url: &str, depth: u32) -> bool {
    let u = url.lines().find_map(|l| l.trim().strip_prefix("URL=")).unwrap_or("").to_ascii_lowercase();
    match u.split_once(':') {
        Some(("steam" | "com.epicgames.launcher" | "file" | "javascript", _)) | None => false,
        Some(("http" | "https", _)) => depth == 0,
        Some(_) => true,
    }
}

/// Désinstalleur, notice, aide d'un programme : des mots entiers (« Tomb Raider », « HelpNDoc » et
/// « Aide-mémoire » n'en sont pas).
fn accessoire(nom: &str) -> bool {
    let n = socle::fuzzy::fold(nom);
    let mots: Vec<&str> = n.split(|c: char| !c.is_alphanumeric()).filter(|m| !m.is_empty()).collect();
    mots.iter().any(|m| ["uninstall", "uninstaller", "desinstaller", "desinstallation", "readme", "lisez"].contains(m))
        || matches!(mots.last(), Some(&"help" | &"aide"))
        || n.starts_with("aide de ") || n.starts_with("aide d'") || n.starts_with("aide sur ")
}

fn menu_demarrer(d: &Path, depth: u32, v: &mut Vec<Item>) {
    let Ok(rd) = std::fs::read_dir(d) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            if depth < 4 {
                menu_demarrer(&p, depth + 1, v);
            }
            continue;
        }
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        let garde = match ext.as_str() {
            "lnk" | "appref-ms" => true,
            "url" => std::fs::read_to_string(&p).is_ok_and(|t| adresse_utile(&t, depth)),
            _ => false,
        };
        let nom = p.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
        if !garde || nom.is_empty() || accessoire(&nom) {
            continue;
        }
        let dossier = p.parent().and_then(|p| p.file_name()).and_then(|s| s.to_str()).unwrap_or("").to_string();
        let detail = if dossier == "Programs" { String::new() } else { dossier };
        let cible = p.to_string_lossy().into_owned();
        v.push(Item { genre: Genre::App, nom, img: Some(format!("p:{cible}")), cible, detail, id: None });
    }
}

/// Ancien nom d'une appli renommée dont le nouvel exe est dans le même dossier (ex. la copie
/// `Vigie.exe` à côté de `Lookout.exe`) : une seule tuile.
fn doublon_renomme(dist: &Path, nom: &str) -> bool {
    const RENOMMES: [(&str, &str); 8] = [
        ("centre", "Control"),
        ("explorateur", "Files"),
        ("lanceur", "Launcher"),
        ("memoire", "Clip"),
        ("bilan", "Recap"),
        ("taches", "Tasks"),
        ("vigie", "Lookout"),
        ("lecteur-universel", "Viewer"),
    ];
    let n = nom.to_lowercase();
    RENOMMES.iter().any(|(ancien, nouveau)| n == *ancien && dist.join(format!("{nouveau}.exe")).is_file())
}

/// Apps Rust de l'utilisateur : `<racine>\*\dist\*.exe` (sans les anciennes versions), plus Ultimate.
fn maison(v: &mut Vec<Item>) {
    let Some(racine) = racine_dev() else { return };
    let Ok(rd) = std::fs::read_dir(&racine) else { return };
    for e in rd.flatten() {
        let dist = e.path().join("dist");
        let Ok(rd) = std::fs::read_dir(&dist) else { continue };
        for f in rd.flatten() {
            let p = f.path();
            let nom = p.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
            let ext_ok = p.extension().is_some_and(|x| x.eq_ignore_ascii_case("exe"));
            if !ext_ok || nom.contains("ancien") || nom.contains('.') || doublon_renomme(&dist, &nom) {
                continue;
            }
            let cible = p.to_string_lossy().into_owned();
            v.push(Item { genre: Genre::Maison, nom, img: Some(format!("p:{cible}")), cible, detail: "".into(), id: None });
        }
    }
    let ult = racine.join("Launcher\\src-tauri\\target\\release\\Ultimate.exe");
    if ult.is_file() {
        let cible = ult.to_string_lossy().into_owned();
        v.push(Item { genre: Genre::Maison, nom: "Ultimate".into(), img: Some(format!("p:{cible}")), cible, detail: "".into(), id: None });
    }
}

// ---------------------------------------------------------------------------------------------
// Jeux : bibliothèque d'Ultimate si elle existe, sinon lecture directe de Steam et Epic.
// ---------------------------------------------------------------------------------------------

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct JeuUltimate {
    #[serde(default)]
    name: String,
    #[serde(default)]
    launch: String,
    #[serde(default)]
    source: String,
    #[serde(default)]
    installed: bool,
    #[serde(default)]
    cover: String,
    #[serde(default)]
    steam_appid: Option<u64>,
    #[serde(default)]
    id: String,
}

/// Clé d'image d'un jeu : `j:<clé de cache>|<appid Steam>|<url de jaquette>`.
fn img_jeu(cle: &str, appid: Option<u64>, url: &str) -> Option<String> {
    let cle: String = cle.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '-' }).collect();
    Some(format!("j:{cle}|{}|{url}", appid.map(|a| a.to_string()).unwrap_or_default()))
}

fn jeux(v: &mut Vec<Item>) {
    let lib = env("APPDATA").map(|a| a.join("dev.local.launcher\\library.json"));
    if let Some(Ok(b)) = lib.map(std::fs::read) {
        if let Ok(js) = serde_json::from_slice::<Vec<JeuUltimate>>(&b) {
            for j in js.into_iter().filter(|j| j.installed && !j.launch.is_empty() && !j.name.is_empty()) {
                let img = img_jeu(&j.id, j.steam_appid, &j.cover);
                let id = Some(j.id.clone()).filter(|i| !i.is_empty());
                v.push(Item { genre: Genre::Jeu, nom: j.name, cible: j.launch, detail: source(&j.source).to_string(), img, id });
            }
            return;
        }
    }
    steam(v);
    epic(v);
}

fn source(s: &str) -> &str {
    match s {
        "steam" => "Steam",
        "epic" => "Epic",
        "gog" => "GOG",
        _ => s,
    }
}

/// Valeur `"cle"   "valeur"` d'un fichier VDF/ACF (format texte de Steam).
fn vdf<'a>(txt: &'a str, cle: &str) -> impl Iterator<Item = String> + 'a {
    let pat = format!("\"{cle}\"");
    txt.lines().filter_map(move |l| {
        let l = l.trim();
        let rest = l.strip_prefix(&pat)?.trim();
        Some(rest.trim_matches('"').replace("\\\\", "\\"))
    })
}

fn bibliotheques_steam() -> Vec<PathBuf> {
    let racine = steam_path().unwrap_or_else(|| PathBuf::from("C:\\Program Files (x86)\\Steam"));
    let mut libs = vec![racine.clone()];
    if let Ok(t) = std::fs::read_to_string(racine.join("steamapps\\libraryfolders.vdf")) {
        libs.extend(vdf(&t, "path").map(PathBuf::from));
    }
    libs.dedup();
    libs
}

fn steam(v: &mut Vec<Item>) {
    for lib in bibliotheques_steam() {
        let Ok(rd) = std::fs::read_dir(lib.join("steamapps")) else { continue };
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            if !(n.starts_with("appmanifest_") && n.ends_with(".acf")) {
                continue;
            }
            let Ok(t) = std::fs::read_to_string(e.path()) else { continue };
            let (Some(id), Some(nom)) = (vdf(&t, "appid").next(), vdf(&t, "name").next()) else { continue };
            if nom.contains("Steamworks") || nom.contains("Redistributable") {
                continue;
            }
            let img = img_jeu(&format!("steam-{id}"), id.parse().ok(), "");
            v.push(Item { genre: Genre::Jeu, nom, cible: format!("steam://rungameid/{id}"), detail: "Steam".into(), img, id: None });
        }
    }
}

/// Tout ce dont dépend la liste (applis, jeux, projets) : date et taille des dossiers et fichiers
/// lus. Pareille : rien n'a été installé ni retiré, inutile de tout relire.
pub fn empreinte(apps: &crate::moteur::Apps) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    apps.hash(&mut h);
    let mut noter = |p: PathBuf| {
        let m = std::fs::metadata(&p).ok();
        (p, m.as_ref().map(|m| (m.len(), m.modified().ok()))).hash(&mut h);
    };
    fn dossiers(d: PathBuf, depth: u32, noter: &mut dyn FnMut(PathBuf)) {
        if depth < 5 {
            for e in std::fs::read_dir(&d).into_iter().flatten().flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())) {
                dossiers(e.path(), depth + 1, noter);
            }
        }
        noter(d);
    }
    for d in ["APPDATA", "ProgramData"].into_iter().filter_map(env) {
        dossiers(d.join("Microsoft\\Windows\\Start Menu\\Programs"), 0, &mut noter);
    }
    if let Some(r) = racine_dev() {
        for e in std::fs::read_dir(&r).into_iter().flatten().flatten() {
            noter(e.path().join("dist"));
        }
        noter(r.join("Launcher\\src-tauri\\target\\release\\Ultimate.exe"));
    }
    noter(env("APPDATA").unwrap_or_default().join("dev.local.launcher\\library.json"));
    for d in bibliotheques_steam() {
        noter(d.join("steamapps"));
    }
    noter(env("ProgramData").unwrap_or_default().join("Epic\\EpicGamesLauncher\\Data\\Manifests"));
    dossier_projets().into_iter().for_each(&mut noter);
    applis_store_le().hash(&mut h);
    h.finish()
}

/// Dernière installation ou suppression d'une appli du Microsoft Store (date de la clé qui les liste).
fn applis_store_le() -> Option<u64> {
    use windows_sys::Win32::System::Registry::*;
    let cle: Vec<u16> = "Software\\Classes\\Local Settings\\Software\\Microsoft\\Windows\\CurrentVersion\\AppModel\\Repository\\Packages\0".encode_utf16().collect();
    unsafe {
        let mut k: HKEY = std::ptr::null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, cle.as_ptr(), 0, KEY_QUERY_VALUE, &mut k) != 0 {
            return None;
        }
        let mut t = std::mem::zeroed::<windows_sys::Win32::Foundation::FILETIME>();
        let (rien, zero) = (std::ptr::null_mut::<u32>, std::ptr::null_mut());
        let r = RegQueryInfoKeyW(k, zero, rien(), rien(), rien(), rien(), rien(), rien(), rien(), rien(), rien(), &mut t);
        RegCloseKey(k);
        (r == 0).then_some((t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64)
    }
}

pub fn steam_path() -> Option<PathBuf> {
    use windows_sys::Win32::System::Registry::*;
    let w = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let mut buf = [0u16; 520];
    let mut len = (buf.len() * 2) as u32;
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, w("Software\\Valve\\Steam").as_ptr(), w("SteamPath").as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), buf.as_mut_ptr() as *mut _, &mut len) };
    if r != 0 {
        return None;
    }
    let n = (len as usize / 2).saturating_sub(1).min(buf.len());
    Some(PathBuf::from(String::from_utf16_lossy(&buf[..n]).replace('/', "\\")))
}

fn epic(v: &mut Vec<Item>) {
    let Some(d) = env("ProgramData").map(|p| p.join("Epic\\EpicGamesLauncher\\Data\\Manifests")) else { return };
    let Ok(rd) = std::fs::read_dir(d) else { return };
    for e in rd.flatten() {
        let Ok(b) = std::fs::read(e.path()) else { continue };
        let Ok(j) = serde_json::from_slice::<serde_json::Value>(&b) else { continue };
        let s = |k: &str| j.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        let jeu = j.get("AppCategories").and_then(|c| c.as_array()).is_some_and(|c| c.iter().any(|x| x == "games"));
        if !jeu || j.get("bIsIncompleteInstall").and_then(|x| x.as_bool()) == Some(true) {
            continue;
        }
        let cible = format!("com.epicgames.launcher://apps/{}%3A{}%3A{}?action=launch&silent=true", s("CatalogNamespace"), s("CatalogItemId"), s("AppName"));
        v.push(Item { genre: Genre::Jeu, nom: s("DisplayName"), cible, detail: "Epic".into(), img: None, id: None });
    }
}

/// Projets de dev : sous-dossiers de `dossier_projets` (sans les dossiers cachés).
pub fn projets() -> Vec<PathBuf> {
    let Some(Ok(rd)) = dossier_projets().map(std::fs::read_dir) else { return vec![] };
    let mut v: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.is_dir() && !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'))).collect();
    v.sort();
    v
}

/// URL GitHub du dépôt (remote `origin` de `.git/config`).
pub fn github(projet: &Path) -> Option<String> {
    let t = std::fs::read_to_string(projet.join(".git\\config")).ok()?;
    let mut dans_origin = false;
    for l in t.lines().map(str::trim) {
        if l.starts_with('[') {
            dans_origin = l == "[remote \"origin\"]";
        } else if dans_origin && let Some(u) = l.strip_prefix("url = ") {
            let u = u.trim().trim_end_matches(".git");
            let u = u.strip_prefix("git@github.com:").map(|r| format!("https://github.com/{r}")).unwrap_or_else(|| u.to_string());
            return u.starts_with("https://").then_some(u);
        }
    }
    None
}

// ---------------------------------------------------------------------------------------------
// Fichiers : index de l'Explorateur s'il est lisible, sinon un parcours léger des dossiers perso.
// ---------------------------------------------------------------------------------------------

/// Noms ignorés partout (système, caches, dépendances) : ils noieraient les vrais fichiers.
const EXCLUS: &[&str] = &["windows", "program files", "program files (x86)", "programdata", "appdata", "$recycle.bin", "system volume information", "node_modules", "target", ".git", ".cargo", ".rustup", "__pycache__", ".vs", ".vscode", "obj", ".cache", ".npm", ".gradle", "msocache", "$windows.~ws", "windowsapps", ".venv", "venv", "site-packages", "steamapps"];

fn exclu(nom: &str) -> bool {
    let l = nom.to_ascii_lowercase();
    l.starts_with('.') && l != ".config" || EXCLUS.contains(&l.as_str())
}

pub struct Fichiers {
    /// Noms repliés (minuscules, sans accents).
    pub index: socle::fuzzy::Index,
    /// Noms bout à bout (une seule allocation) et leur début ; n + 1 valeurs. Vide : le nom est
    /// celui de l'index (tout en minuscules, sans accent).
    noms: String,
    debuts: Vec<u32>,
    /// Parent dans `noms` (u32::MAX = racine : le nom est alors un chemin complet).
    parent: Vec<u32>,
    pub dossier: Vec<bool>,
}

impl Fichiers {
    pub fn len(&self) -> usize {
        self.parent.len()
    }
    pub fn nom(&self, i: usize) -> &str {
        let (a, b) = (self.debuts[i] as usize, self.debuts[i + 1] as usize);
        if a == b { self.index.folded(i) } else { &self.noms[a..b] }
    }

    pub fn chemin(&self, i: usize) -> PathBuf {
        let mut parts = vec![];
        let mut k = i as u32;
        let mut garde = 0;
        while k != u32::MAX && garde < 256 {
            parts.push(self.nom(k as usize));
            k = self.parent[k as usize];
            garde += 1;
        }
        let mut p = PathBuf::new();
        for s in parts.iter().rev() {
            if p.as_os_str().is_empty() && s.len() == 2 && s.ends_with(':') {
                p.push(format!("{s}\\"));
            } else {
                p.push(s);
            }
        }
        p
    }
    fn push(&mut self, nom: &str, parent: u32, dir: bool) -> u32 {
        // Fichiers : léger malus, les dossiers passent devant à score égal.
        self.index.push(nom, if dir { 20 } else { 0 });
        if self.index.folded(self.index.len() - 1) != nom {
            self.noms.push_str(nom);
        }
        self.debuts.push(self.noms.len() as u32);
        self.parent.push(parent);
        self.dossier.push(dir);
        (self.parent.len() - 1) as u32
    }
    /// Rend la place prise d'avance pendant la lecture (une copie de l'index a la taille juste).
    fn tasser(mut self) -> Self {
        self.index = self.index.clone();
        self.noms.shrink_to_fit();
        self.debuts.shrink_to_fit();
        self.parent.shrink_to_fit();
        self.dossier.shrink_to_fit();
        self
    }
    fn vide() -> Self {
        Fichiers { index: socle::fuzzy::Index::new(), noms: String::new(), debuts: vec![0], parent: vec![], dossier: vec![] }
    }
}

/// Index de Files (anciennement Explorateur) : `%LOCALAPPDATA%\\Files\\index.bin`, sinon l'ancien dossier.
pub fn index_explorateur() -> Option<PathBuf> {
    let d = env("LOCALAPPDATA")?;
    let nouveau = d.join("Files\\index.bin");
    Some(if nouveau.is_file() { nouveau } else { d.join("Explorateur\\index.bin") })
}

/// Charge l'index de l'Explorateur (format `EXPLIDX2`/`EXPLIDX1` : parent u32, dossier u8, [mtime u32], longueur u16, nom).
pub fn lire_explorateur(f: &Path) -> Option<Fichiers> {
    let b = std::fs::read(f).ok()?;
    let v2 = match b.get(..8)? {
        b"EXPLIDX2" => true,
        b"EXPLIDX1" => false,
        _ => return None,
    };
    let n = u32::from_le_bytes(b.get(8..12)?.try_into().ok()?) as usize;
    let mut out = Fichiers::vide();
    // Correspondance nœud de l'Explorateur → entrée gardée (u32::MAX = exclu).
    let mut map: Vec<u32> = Vec::with_capacity(n.min(b.len() / 7)); // `n` vient du fichier : jamais cru sur parole
    let mut k = 12;
    for _ in 0..n {
        let parent = u32::from_le_bytes(b.get(k..k + 4)?.try_into().ok()?);
        let dir = *b.get(k + 4)? != 0;
        k += if v2 { 9 } else { 5 };
        let len = u16::from_le_bytes(b.get(k..k + 2)?.try_into().ok()?) as usize;
        let nom = std::str::from_utf8(b.get(k + 2..k + 2 + len)?).ok()?;
        k += 2 + len;
        let p = if parent == u32::MAX {
            u32::MAX
        } else {
            match map.get(parent as usize) {
                Some(&m) if m != u32::MAX => m,
                Some(_) => {
                    map.push(u32::MAX);
                    continue;
                }
                None => return None, // fichier abîmé
            }
        };
        if parent != u32::MAX && exclu(nom) {
            map.push(u32::MAX);
            continue;
        }
        map.push(out.push(nom, p, dir || parent == u32::MAX));
    }
    Some(out.tasser())
}

/// Repli sans Explorateur : dossiers perso et projets, 8 niveaux, 300 000 entrées au plus.
pub fn parcourir() -> Fichiers {
    let mut out = Fichiers::vide();
    let mut racines: Vec<PathBuf> = vec![];
    if let Some(u) = env("USERPROFILE") {
        for d in ["Desktop", "Documents", "Downloads", "Pictures", "Videos", "Music", "OneDrive"] {
            racines.push(u.join(d));
        }
    }
    racines.extend(dossier_projets());
    for r in racines.into_iter().filter(|r| r.is_dir()) {
        let id = out.push(&r.to_string_lossy(), u32::MAX, true);
        marcher(&r, id, 0, &mut out);
    }
    out.tasser()
}

fn marcher(d: &Path, id: u32, depth: u32, out: &mut Fichiers) {
    let Ok(rd) = std::fs::read_dir(d) else { return };
    for e in rd.flatten() {
        if out.len() >= 300_000 {
            return;
        }
        let nom = e.file_name().to_string_lossy().into_owned();
        if exclu(&nom) {
            continue;
        }
        let dir = e.file_type().is_ok_and(|t| t.is_dir());
        let k = out.push(&nom, id, dir);
        if dir && depth < 8 {
            marcher(&e.path(), k, depth + 1, out);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn doublon_ancien_nom() {
        let d = std::env::temp_dir().join(format!("launcher-test-doublon-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("Vigie.exe"), b"").unwrap();
        assert!(!super::doublon_renomme(&d, "Vigie"));
        std::fs::write(d.join("Lookout.exe"), b"").unwrap();
        assert!(super::doublon_renomme(&d, "Vigie"));
        assert!(!super::doublon_renomme(&d, "Lookout"));
        assert!(!super::doublon_renomme(&d, "Penombre"));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Liste les apps et jeux trouvés (pour préparer des réglages de test) : `--ignored --nocapture`.
    #[test]
    #[ignore]
    fn lister_items() {
        for it in super::items(true) {
            println!("{:?}\t{}\t{}\t{}", it.genre, it.nom, it.cible, it.img.unwrap_or_default());
        }
    }
    use super::*;

    fn tmp(nom: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("lanceur-test-{nom}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn menu_demarrer_sans_les_accessoires() {
        let d = tmp("menu");
        std::fs::create_dir_all(d.join("Un programme")).unwrap();
        for n in ["Tomb Raider.lnk", "Raider.IO.lnk", "HelpNDoc.lnk", "Aide-mémoire.lnk", "GitHub.appref-ms", "Uninstall Truc.lnk", "Désinstaller Truc.lnk", "Truc Help.lnk", "Aide de Truc.lnk", "Lisez-moi.lnk", "notes.txt"] {
            std::fs::write(d.join(n), b"").unwrap();
        }
        for (n, u) in [("Mon site.url", "https://exemple.fr"), ("Jeu Uplay.url", "uplay://launch/1/0"), ("Portal.url", "steam://rungameid/400"), ("Un programme\\Site du programme.url", "https://exemple.org")] {
            std::fs::write(d.join(n), format!("[InternetShortcut]\r\nURL={u}\r\n")).unwrap();
        }
        let mut v = vec![];
        menu_demarrer(&d, 0, &mut v);
        let mut noms: Vec<&str> = v.iter().map(|i| i.nom.as_str()).collect();
        noms.sort();
        assert_eq!(noms, ["Aide-mémoire", "GitHub", "HelpNDoc", "Jeu Uplay", "Mon site", "Raider.IO", "Tomb Raider"]);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn index_explorateur_relu() {
        // Construit un petit index au format EXPLIDX2 : C: > Users > a.txt, C: > node_modules > x.js
        let mut b = b"EXPLIDX2".to_vec();
        let nodes: &[(u32, bool, &str)] = &[(u32::MAX, true, "C:"), (0, true, "Users"), (1, false, "a.txt"), (0, true, "node_modules"), (3, false, "x.js")];
        b.extend((nodes.len() as u32).to_le_bytes());
        for (p, d, n) in nodes {
            b.extend(p.to_le_bytes());
            b.push(*d as u8);
            b.extend(0u32.to_le_bytes());
            b.extend((n.len() as u16).to_le_bytes());
            b.extend(n.as_bytes());
        }
        let d = tmp("idx");
        let f = d.join("index.bin");
        std::fs::write(&f, b).unwrap();
        let fx = lire_explorateur(&f).unwrap();
        assert_eq!(fx.len(), 3, "node_modules et son contenu sont exclus");
        let hit = fx.index.search("a.txt", 1)[0].index;
        assert_eq!(fx.chemin(hit), PathBuf::from("C:\\Users\\a.txt"));
        // Nombre d'entrées délirant : refusé sans réserver des gigaoctets.
        std::fs::write(&f, b"EXPLIDX2\xff\xff\xff\xff").unwrap();
        assert!(lire_explorateur(&f).is_none());
        let _ = std::fs::remove_dir_all(d);
    }

    /// Un nom déjà en minuscules et sans accent n'est gardé qu'une fois.
    #[test]
    fn noms_gardes_une_seule_fois() {
        let mut fx = Fichiers::vide();
        let racine = fx.push("D:", u32::MAX, true);
        for n in ["Rapport été.pdf", "notes.txt", "photo.jpg"] {
            fx.push(n, racine, false);
        }
        let fx = fx.tasser();
        assert_eq!((1..4).map(|i| fx.nom(i)).collect::<Vec<_>>(), ["Rapport été.pdf", "notes.txt", "photo.jpg"]);
        assert_eq!(fx.noms, "D:Rapport été.pdf");
        assert_eq!(fx.chemin(fx.index.search("notes", 1)[0].index), PathBuf::from("D:\\notes.txt"));
    }

    #[test]
    fn github_depuis_config() {
        let d = tmp("gh");
        std::fs::create_dir_all(d.join(".git")).unwrap();
        std::fs::write(d.join(".git\\config"), "[core]\n\tbare = false\n[remote \"origin\"]\n\turl = https://github.com/Desarrh/lanceur.git\n").unwrap();
        assert_eq!(github(&d).as_deref(), Some("https://github.com/Desarrh/lanceur"));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn vdf_simple() {
        let t = "\"AppState\"\n{\n\t\"appid\"\t\t\"570\"\n\t\"name\"\t\t\"Dota 2\"\n}";
        assert_eq!(vdf(t, "name").next().as_deref(), Some("Dota 2"));
    }
}
