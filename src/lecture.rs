//! settings.json se modifie à la main : une faute de frappe ne doit rien effacer. Lecture champ par
//! champ, copie du dernier fichier bon, et plus aucune écriture tant que le fichier est fautif.
use crate::app::Settings;
use serde_json::{Value, json};
use socle::tr;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Ce que la lecture a donné (jamais enregistré).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Etat {
    /// À montrer à l'ouverture.
    pub avis: Option<String>,
    /// Le fichier attend une correction : ne pas l'écraser.
    pub gele: bool,
}

enum Lu {
    Absent,
    /// Présent mais verrouillé ou refusé.
    Illisible(String),
    /// Vide (écriture coupée) : rien à corriger, rien à garder.
    Vide,
    /// Ce n'est pas du JSON, à cette ligne.
    Casse(usize),
    Bon(Settings),
    /// Lu sans les champs nommés.
    Partiel(Settings, Vec<String>),
}

fn lire(p: &Path) -> Lu {
    // un antivirus ou un éditeur tient parfois le fichier un instant
    for essai in 0.. {
        match std::fs::read(p) {
            Ok(b) => return analyser(&b),
            Err(e) if e.kind() == ErrorKind::NotFound => return Lu::Absent,
            Err(e) if essai == 4 => return Lu::Illisible(e.to_string()),
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(15)),
        }
    }
    Lu::Absent
}

fn analyser(b: &[u8]) -> Lu {
    let b = b.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(b); // Bloc-notes, « UTF-8 avec BOM »
    if b.iter().all(|c| *c == 0 || c.is_ascii_whitespace()) {
        return Lu::Vide;
    }
    if let Ok(s) = serde_json::from_slice(b) {
        return Lu::Bon(s);
    }
    let champs = match serde_json::from_slice::<Value>(b) {
        Ok(Value::Object(o)) => o,
        Ok(_) => return Lu::Casse(1),
        Err(e) => return Lu::Casse(e.line()),
    };
    let lisible = |k: &str, v: Value| serde_json::from_value::<Settings>(json!({ k: v })).is_ok();
    let (mut bons, mut perdus) = (serde_json::Map::new(), vec![]);
    for (k, v) in champs {
        if lisible(&k, v.clone()) {
            bons.insert(k, v);
            continue;
        }
        // le reste d'une liste ou d'un groupe est gardé
        let reste = match v {
            Value::Array(a) => Value::Array(a.into_iter().filter(|x| lisible(&k, json!([x]))).collect()),
            Value::Object(o) => Value::Object(o.into_iter().filter(|(c, x)| lisible(&k, json!({ c: x }))).collect()),
            _ => Value::Null,
        };
        if lisible(&k, reste.clone()) {
            bons.insert(k.clone(), reste);
        }
        perdus.push(k);
    }
    match serde_json::from_value(Value::Object(bons)) {
        Ok(s) => Lu::Partiel(s, perdus),
        Err(_) => Lu::Casse(1),
    }
}

fn voisin(p: &Path, fin: &str) -> PathBuf {
    let mut n = p.as_os_str().to_owned();
    n.push(fin);
    n.into()
}

/// Relit le fichier : les réglages s'il en contient, et ce qu'il faut dire. Un fichier fautif est
/// copié à côté (`.bad`) si `a_nous` : on a le droit d'y écrire (faux pour les vrais réglages lus
/// par un essai).
pub fn relire(p: &Path, a_nous: bool) -> (Option<Settings>, Etat) {
    let lu = lire(p);
    if a_nous && matches!(lu, Lu::Partiel(..) | Lu::Casse(_)) {
        let _ = std::fs::copy(p, voisin(p, ".bad"));
    }
    match lu {
        Lu::Bon(s) => (Some(s), Etat::default()),
        Lu::Partiel(s, perdus) => (Some(s), Etat { avis: Some(tr!("Réglages ignorés : {l}", l = perdus.join(", "))), gele: false }),
        Lu::Absent | Lu::Vide => (None, Etat::default()),
        Lu::Casse(n) => (None, Etat { avis: Some(tr!("settings.json, ligne {n} : à corriger, rien n'est enregistré", n = n)), gele: true }),
        Lu::Illisible(e) => (None, Etat { avis: Some(format!("settings.json : {e}")), gele: true }),
    }
}

/// Au démarrage : le fichier, sinon la copie du dernier bon.
pub fn charger(p: &Path, a_nous: bool) -> (Settings, Etat) {
    let bon = voisin(p, ".bon");
    let (lu, etat) = relire(p, a_nous);
    if a_nous && lu.is_some() && etat == Etat::default() {
        let _ = std::fs::copy(p, &bon);
    }
    let s = lu.or_else(|| p.exists().then(|| relire(&bon, false).0).flatten());
    (s.unwrap_or_default(), etat)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dossier(nom: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("launcher-lecture-{nom}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d.join("settings.json")
    }

    #[test]
    fn une_valeur_inconnue_ne_remet_pas_tout_par_defaut() {
        // version plus ancienne qui lit une action qu'elle ne connaît pas
        let p = dossier("inconnue");
        std::fs::write(
            &p,
            r#"{"appris":{"usage":{"C:\\a.exe":[9,1]}},"snippets":{"a":"b","c":5},"langue":"en",
            "derniere":{"ico":"App","titre":"x","sous":"","action":{"ActionFuture":{"x":1}}},
            "epingles":[{"ico":"App","titre":"garde","sous":"","action":"Rien"},{"ico":"App","titre":"y","sous":"","action":"Futur"}]}"#,
        )
        .unwrap();
        let (s, e) = charger(&p, true);
        assert_eq!(s.appris.usage["C:\\a.exe"], (9, 1), "les habitudes restent");
        assert_eq!((s.langue.as_str(), s.snippets.get("a").map(String::as_str), s.snippets.contains_key("c")), ("en", Some("b"), false));
        assert_eq!(s.epingles.iter().map(|r| r.titre.as_str()).collect::<Vec<_>>(), ["garde"]);
        assert!(s.derniere.is_none() && !e.gele);
        let avis = e.avis.unwrap();
        assert!(["derniere", "epingles", "snippets"].iter().all(|c| avis.contains(c)), "{avis}");
        assert!(voisin(&p, ".bad").exists(), "l'original est gardé à côté");
        let _ = std::fs::remove_dir_all(p.parent().unwrap());
    }

    #[test]
    fn une_virgule_de_trop_garde_le_fichier_et_le_dernier_bon() {
        let p = dossier("virgule");
        std::fs::write(&p, "{\n\"langue\": \"en\",\n\"snippets\": {\"a\": \"b\"}\n}").unwrap();
        assert_eq!(charger(&p, true).1, Etat::default());
        let faute = "{\n\"langue\": \"en\",\n\"snippets\": {\"a\": \"b\",, \"adresse\": \"12 rue Inventée\"}\n}";
        std::fs::write(&p, faute).unwrap();
        let (s, e) = charger(&p, true);
        assert!(e.gele && e.avis.unwrap().contains("ligne 3"));
        assert_eq!(s.snippets.get("a").map(String::as_str), Some("b"), "le dernier fichier bon sert en attendant");
        assert_eq!(std::fs::read_to_string(&p).unwrap(), faute);
        // écriture coupée : fichier vide, rien à corriger
        std::fs::write(&p, [0u8; 64]).unwrap();
        let (s, e) = charger(&p, true);
        assert!(!e.gele && s.langue == "en");
        // réglages de quelqu'un d'autre (essai) : rien n'est écrit à côté
        let q = dossier("lecture-seule");
        std::fs::write(&q, "{").unwrap();
        assert!(charger(&q, false).1.gele);
        assert_eq!(std::fs::read_dir(q.parent().unwrap()).unwrap().count(), 1);
        for p in [p, q] {
            let _ = std::fs::remove_dir_all(p.parent().unwrap());
        }
    }

    #[test]
    fn bom_du_bloc_notes() {
        assert!(matches!(analyser(b"\xEF\xBB\xBF{\"langue\":\"en\"}"), Lu::Bon(s) if s.langue == "en"));
    }
}
