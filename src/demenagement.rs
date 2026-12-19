//! Le dossier des applis a été déplacé : ce que Launcher a appris (clés = chemins d'exe) suit.
//! Un chemin n'est changé que s'il est introuvable et si la même appli, avec le même nom d'exe,
//! existe à son nouvel emplacement.
use crate::app::Settings;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// `C:\Dev\vigie\dist\Vigie.exe` introuvable → `<racine>\vigie\dist\Vigie.exe` s'il existe.
fn chemin_actuel(ancien: &str, racine: &Path) -> Option<String> {
    // lettre de disque seulement : un chemin réseau injoignable bloquerait le démarrage
    if ancien.as_bytes().get(1) != Some(&b':') || !ancien.to_ascii_lowercase().ends_with(".exe") {
        return None;
    }
    let p = Path::new(ancien);
    let d = p.ancestors().skip(1).find(|d| d.file_name().is_some_and(|n| n.eq_ignore_ascii_case("dist") || n.eq_ignore_ascii_case("target")))?;
    // `Launcher\src-tauri\target\…` : l'appli est un dossier plus haut
    let mut appli = d.parent()?;
    if appli.file_name()?.eq_ignore_ascii_case("src-tauri") {
        appli = appli.parent()?;
    }
    if p.exists() {
        return None;
    }
    let voisin = racine.join(p.strip_prefix(appli.parent()?).ok()?);
    let trouve: PathBuf = if voisin.is_file() { voisin } else { socle::voisines::trouver(&[appli.file_name()?.to_str()?], &[p.file_name()?.to_str()?])? };
    Some(trouve.to_string_lossy().into_owned())
}

struct Suivi<'a> {
    racine: &'a Path,
    vus: HashMap<String, Option<String>>,
}

impl Suivi<'_> {
    /// Nouveau texte d'un chemin, d'une clé d'icône (`p:<chemin>`) ; `None` : inchangé.
    fn texte(&mut self, t: &str) -> Option<String> {
        let (tete, chemin) = match t.get(..2) {
            Some(x @ ("p:" | "P:")) => (x, &t[2..]),
            _ => ("", t),
        };
        let racine = self.racine;
        let n = self.vus.entry(chemin.to_string()).or_insert_with(|| chemin_actuel(chemin, racine)).clone()?;
        Some(format!("{tete}{n}"))
    }

    fn parcourir(&mut self, v: &mut Value) {
        match v {
            Value::String(s) => {
                if let Some(n) = self.texte(s) {
                    *s = n;
                }
            }
            Value::Array(a) => a.iter_mut().for_each(|x| self.parcourir(x)),
            Value::Object(o) => o.values_mut().for_each(|x| self.parcourir(x)),
            _ => {}
        }
    }

    /// Un résultat enregistré ou un espace : tous les chemins qu'il contient.
    fn valeur<T: Serialize + DeserializeOwned>(&mut self, t: &mut T) {
        if let Ok(mut v) = serde_json::to_value(&*t) {
            self.parcourir(&mut v);
            if let Ok(n) = serde_json::from_value(v) {
                *t = n;
            }
        }
    }
}

pub fn suivre(s: &mut Settings, racine: &Path) {
    let mut suivi = Suivi { racine, vus: HashMap::new() };
    for cle in s.appris.usage.keys().cloned().collect::<Vec<_>>() {
        if let Some(n) = suivi.texte(&cle)
            && let Some((fois, quand)) = s.appris.usage.remove(&cle)
        {
            // déjà réutilisée depuis le déplacement : les deux habitudes n'en font qu'une
            let e = s.appris.usage.entry(n).or_insert((0, 0));
            *e = (e.0.saturating_add(fois), e.1.max(quand));
        }
    }
    for cle in s.appris.requetes.values_mut() {
        if let Some(n) = suivi.texte(cle) {
            *cle = n;
        }
    }
    suivi.valeur(&mut s.derniere);
    suivi.valeur(&mut s.epingles);
    suivi.valeur(&mut s.espaces);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_habitudes_suivent_les_applis() {
        let t = std::env::temp_dir().join(format!("launcher-demenagement-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        let (vieux, neuf) = (t.join("vieux"), t.join("neuf"));
        for f in [r"alpha\dist\Alpha.exe", r"jeux\src-tauri\target\release\Jeux.exe", r"garde\dist\Garde.exe"] {
            let f = neuf.join(f);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, b"").unwrap();
        }
        // toujours à l'ancienne place : ne bouge pas, même s'il existe aussi à la nouvelle
        let reste = vieux.join(r"garde\dist\Garde.exe");
        std::fs::create_dir_all(reste.parent().unwrap()).unwrap();
        std::fs::write(&reste, b"").unwrap();
        let c = |d: &Path, p: &str| d.join(p).to_string_lossy().into_owned();
        let (alpha, jeux, perdu, garde) = (c(&vieux, r"alpha\dist\Alpha.exe"), c(&vieux, r"jeux\src-tauri\target\release\Jeux.exe"), c(&vieux, r"perdu\dist\Perdu.exe"), c(&vieux, r"garde\dist\Garde.exe"));
        let (alpha2, jeux2) = (c(&neuf, r"alpha\dist\Alpha.exe"), c(&neuf, r"jeux\src-tauri\target\release\Jeux.exe"));
        let res = |p: &str| serde_json::json!({"ico": "Maison", "titre": "Alpha", "sous": "", "cle": p, "img": format!("p:{p}"), "action": {"Ouvrir": {"cible": p, "args": null, "dossier": null}}, "alt": {"Reveler": p}});
        // copie de réglages inventés, relue depuis un fichier comme les vrais
        let f = t.join("settings.json");
        let j = serde_json::json!({
            "appris": {
                "usage": {&alpha: [5, 100], &alpha2: [2, 300], &jeux: [1, 50], &perdu: [9, 9], &garde: [4, 4], "cmd:Veille": [3, 3], "steam://rungameid/570": [1, 1]},
                "requetes": {"al": &alpha, "je": &jeux, "pe": &perdu, "ve": "cmd:Veille"}
            },
            "derniere": res(&alpha),
            "epingles": [res(&jeux), res(&perdu)],
            "snippets": {"chemin": &alpha}
        });
        std::fs::write(&f, j.to_string()).unwrap();
        let mut s: Settings = socle::settings::load_from(&f);
        suivre(&mut s, &neuf);
        let u = &s.appris.usage;
        assert_eq!(u.get(&alpha2), Some(&(7, 300)), "fusionnée avec l'usage déjà repris");
        assert_eq!(u.get(&jeux2), Some(&(1, 50)));
        assert!(!u.contains_key(&alpha) && !u.contains_key(&jeux));
        assert_eq!((u.get(&perdu), u.get(&garde), u.get("cmd:Veille")), (Some(&(9, 9)), Some(&(4, 4)), Some(&(3, 3))), "introuvable, en place ou autre chose : inchangé");
        assert_eq!((s.appris.requetes["al"].as_str(), s.appris.requetes["je"].as_str(), s.appris.requetes["pe"].as_str()), (alpha2.as_str(), jeux2.as_str(), perdu.as_str()));
        assert_eq!(serde_json::to_value(&s.derniere).unwrap()["alt"], serde_json::json!({"Reveler": alpha2}));
        let d = s.derniere.clone().unwrap();
        assert_eq!((d.cle, d.img), (Some(alpha2.clone()), Some(format!("p:{alpha2}"))));
        assert_eq!((s.epingles[0].cle.as_deref(), s.epingles[1].cle.as_deref()), (Some(jeux2.as_str()), Some(perdu.as_str())));
        assert_eq!(s.snippets["chemin"], alpha, "le texte de l'utilisateur n'est jamais touché");
        // une 2e fois : plus rien à faire
        let avant = serde_json::to_value(&s).unwrap();
        suivre(&mut s, &neuf);
        assert_eq!(serde_json::to_value(&s).unwrap(), avant);
        let _ = std::fs::remove_dir_all(&t);
    }
}
