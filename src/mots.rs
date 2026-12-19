//! Recherches web et commandes personnelles : `mot → adresse avec {query}` ou `mot → programme et
//! arguments séparés`. Google, YouTube et GitHub sont de simples entrées de départ, modifiables.
use crate::moteur::{Action, Ico, Res};
use serde::{Deserialize, Serialize};
use socle::tr;

pub const REQUETE: &str = "{query}";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Mot {
    pub mot: String,
    #[serde(default)]
    pub nom: String,
    /// Adresse (`https://…{query}`, `spotify:search:{query}`) ou programme.
    pub cible: String,
    /// Arguments du programme, un par élément ; `{query}` y est remplacé aussi.
    #[serde(default)]
    pub args: Vec<String>,
}

pub fn defaut() -> Vec<Mot> {
    [("g", "Google", "https://www.google.com/search?q={query}"), ("yt", "YouTube", "https://www.youtube.com/results?search_query={query}"), ("gh", "GitHub", "https://github.com/search?q={query}")]
        .map(|(mot, nom, cible)| Mot { mot: mot.into(), nom: nom.into(), cible: cible.into(), args: vec![] })
        .into()
}

/// Lettres déjà prises par la barre : un mot personnel ne peut pas les cacher.
const PRIS: [&str; 10] = ["p", "d", "y", "v", "t", "n", "k", "c", "f", "+"];

impl Mot {
    /// `https://…`, `spotify:…` (une seule lettre avant « : » est un disque).
    pub fn adresse(&self) -> bool {
        self.cible.split_once(':').is_some_and(|(s, _)| s.len() > 1 && s.chars().all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c)))
    }
    /// Attend un texte après le mot.
    pub fn demande(&self) -> bool {
        self.cible.contains(REQUETE) || self.args.iter().any(|a| a.contains(REQUETE))
    }
    pub fn nom(&self) -> &str {
        if self.nom.trim().is_empty() { &self.mot } else { &self.nom }
    }
    /// Ce qui empêche l'entrée de servir (affiché dans les réglages). `avant` : les entrées au-dessus ;
    /// à mot égal la première gagne, un brouillon ajouté ne coupe jamais celle qui marche.
    pub fn refus(&self, avant: &[Mot]) -> Option<&'static str> {
        let m = self.mot.trim().to_lowercase();
        if m.is_empty() || self.cible.trim().is_empty() {
            return Some(tr!("à compléter"));
        }
        if m.contains(char::is_whitespace) || m.starts_with([';', ':', '!', '?']) {
            return Some(tr!("un seul mot, sans signe au début"));
        }
        if PRIS.contains(&m.as_str()) || avant.iter().any(|a| a.mot.trim().to_lowercase() == m && !a.cible.trim().is_empty()) {
            return Some(tr!("mot déjà pris"));
        }
        None
    }
    fn action(&self, q: &str) -> Action {
        if self.adresse() {
            // dans un chemin (`/wiki/{query}`), « + » n'est pas un espace
            let (avant, _) = self.cible.split_once(REQUETE).unwrap_or((&self.cible, ""));
            let code = encoder(q, avant.contains('?'));
            return Action::Ouvrir { cible: self.cible.trim().replace(REQUETE, &code), args: None, dossier: None };
        }
        Action::Lancer { exe: self.cible.trim().trim_matches('"').to_string(), args: self.args.iter().map(|a| a.replace(REQUETE, q)).collect() }
    }
}

/// Texte dans une adresse ; `plus` : les espaces en « + » (après un « ? »), sinon en « %20 ».
pub fn encoder(s: &str, plus: bool) -> String {
    let mut o = String::new();
    for b in s.trim().bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => o.push(b as char),
            b' ' if plus => o.push('+'),
            _ => o.push_str(&format!("%{b:02X}")),
        }
    }
    o
}

/// L'entrée valable qui porte ce mot.
pub fn trouver<'a>(mots: &'a [Mot], tete: &str) -> Option<&'a Mot> {
    mots.iter().enumerate().find(|(i, m)| m.mot.trim().to_lowercase() == tete && m.refus(&mots[..*i]).is_none()).map(|x| x.1)
}

/// Résultat de `mot texte` (ou du mot seul, s'il n'attend rien).
pub fn resultat(m: &Mot, reste: &str, a_espace: bool) -> Option<Res> {
    let ico = if m.adresse() { Ico::Web } else { Ico::Terminal };
    let sous = if m.adresse() && m.demande() { tr!("Recherche web") } else { m.cible.as_str() };
    let mut r = match (m.demande(), reste.is_empty()) {
        (true, _) if !a_espace => return None,
        (true, true) => Res::new(ico, tr!("{nom} : tape ta recherche", nom = m.nom()), "", Action::Rien),
        (true, false) => Res::new(ico, tr!("{nom} : {q}", nom = m.nom(), q = reste), sous, m.action(reste)),
        (false, true) => Res::new(ico, m.nom(), sous, m.action("")).cle(format!("mot:{}", m.mot)),
        (false, false) => return None,
    };
    r.section = Some(if m.adresse() { "Web" } else { tr!("Commandes") }.into());
    Some(r)
}

/// `--neuf "un texte" {query}` → arguments séparés (les guillemets gardent les espaces).
pub fn lire_args(s: &str) -> Vec<String> {
    let (mut v, mut mot, mut dans, mut ouvert) = (vec![], String::new(), false, false);
    for c in s.chars() {
        match c {
            '"' => (dans, ouvert) = (!dans, true),
            c if c.is_whitespace() && !dans => {
                if ouvert || !mot.is_empty() {
                    v.push(std::mem::take(&mut mot));
                }
                ouvert = false;
            }
            c => mot.push(c),
        }
    }
    if ouvert || !mot.is_empty() {
        v.push(mot);
    }
    v
}

pub fn ecrire_args(v: &[String]) -> String {
    v.iter().map(|a| if a.is_empty() || a.contains(char::is_whitespace) { format!("\"{a}\"") } else { a.clone() }).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(mot: &str, cible: &str, args: &[&str]) -> Mot {
        Mot { mot: mot.into(), nom: String::new(), cible: cible.into(), args: args.iter().map(|a| a.to_string()).collect() }
    }
    fn ouvre(a: &Action) -> &str {
        if let Action::Ouvrir { cible, args: None, .. } = a { cible } else { "" }
    }

    #[test]
    fn adresses_et_programmes() {
        let r = resultat(&defaut()[0], "rust & egui", true).unwrap();
        assert_eq!(ouvre(&r.action), "https://www.google.com/search?q=rust+%26+egui");
        let r = resultat(&m("w", "https://fr.wikipedia.org/wiki/{query}", &[]), "Le Cid", true).unwrap();
        assert_eq!(ouvre(&r.action), "https://fr.wikipedia.org/wiki/Le%20Cid");
        // Programme : arguments séparés ; le texte tapé reste un seul argument, guillemets compris.
        let p = m("note", r"C:\x\Note.exe", &["--ajouter", "{query}"]);
        assert!(!p.adresse() && p.demande());
        assert_eq!(resultat(&p, "a \" b & c", true).unwrap().action, Action::Lancer { exe: r"C:\x\Note.exe".into(), args: vec!["--ajouter".into(), "a \" b & c".into()] });
        // Sans {query} : le mot seul suffit.
        assert!(resultat(&m("mail", "https://mail.exemple.fr", &[]), "", false).is_some());
        assert!(resultat(&defaut()[0], "", false).is_none(), "« g » seul : recherche ordinaire");
    }

    #[test]
    fn mots_refuses() {
        let v = vec![m("p", "x.exe", &[]), m("a", "x.exe", &[]), m("A", "y.exe", &[]), m("", "x.exe", &[]), m("b c", "x.exe", &[]), m("ok", "x.exe", &[])];
        assert_eq!(v.iter().enumerate().map(|(i, x)| x.refus(&v[..i]).is_none()).collect::<Vec<_>>(), [false, true, false, false, false, true]);
        assert!(trouver(&v, "a").is_some_and(|x| x.cible == "x.exe") && trouver(&v, "ok").is_some() && trouver(&v, "p").is_none());
        assert!(defaut().iter().all(|x| trouver(&defaut(), &x.mot).is_some()));
    }

    #[test]
    fn arguments_aller_retour() {
        let v = lire_args("--neuf  \"un texte\" {query} \"\"");
        assert_eq!(v, ["--neuf", "un texte", "{query}", ""]);
        assert_eq!(lire_args(&ecrire_args(&v)), v);
        assert!(lire_args("   ").is_empty());
    }
}
