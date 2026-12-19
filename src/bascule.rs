//! Choisir une appli déjà ouverte montre sa fenêtre au lieu d'en lancer une autre.
use crate::espace::{Fenetre, Systeme};
use crate::moteur::Action;
use crate::sources::DOSSIER_APPLIS;

/// Ce qu'on reconnaît d'une appli dans ses fenêtres.
#[derive(Debug, PartialEq)]
enum Appli<'a> {
    Exe(String),
    Store(&'a str),
}

/// L'appli que l'action lance seule. `None` : document, dossier, adresse, ou programme avec des
/// arguments (« VS Code sur ce projet » n'est pas la fenêtre VS Code déjà là).
fn appli(action: &Action) -> Option<Appli<'_>> {
    let Action::Ouvrir { cible, args: None, .. } = action else { return None };
    if let Some(id) = cible.strip_prefix(DOSSIER_APPLIS) {
        return Some(Appli::Store(id));
    }
    let bas = cible.to_lowercase();
    if bas.ends_with(".lnk") {
        return crate::icones::programme_du_raccourci(cible).map(Appli::Exe);
    }
    (bas.ends_with(".exe") && !cible.contains("://")).then(|| Appli::Exe(cible.clone()))
}

/// La fenêtre de l'appli utilisée en dernier (Windows les donne du dessus vers le dessous).
fn fenetre_de(a: &Appli, fenetres: &[Fenetre], store: impl Fn(&Fenetre) -> Option<String>) -> Option<isize> {
    let meme = |x: &str, y: &str| x.to_lowercase() == y.to_lowercase();
    fenetres
        .iter()
        .filter(|f| f.pid != std::process::id())
        .find(|f| match a {
            Appli::Exe(e) => meme(&f.exe, e),
            Appli::Store(id) => store(f).is_some_and(|x| meme(&x, id)),
        })
        .map(|f| f.h)
}

/// Vrai : l'appli tournait, sa fenêtre est montrée. Faux : à lancer normalement.
pub fn montrer(action: &Action, sys: &dyn Systeme) -> bool {
    let Some(a) = appli(action) else { return false };
    fenetre_de(&a, &sys.fenetres(), |f| sys.appli_store(f)).is_some_and(|h| sys.montrer(h).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::espace::{EtatFen, Rect};

    #[test]
    fn la_bonne_fenetre_ou_rien() {
        let f = |h: isize, exe: &str| Fenetre { h, pid: 1_000_000 + h as u32, exe: exe.into(), titre: "x".into(), rect: Rect::default(), etat: EtatFen::Normal };
        let v = [f(1, r"C:\a\Autre.exe"), f(2, r"c:\A\appli.EXE"), f(3, r"C:\a\Appli.exe"), f(4, r"C:\w\Paquet.exe")];
        let store = |f: &Fenetre| (f.h == 4).then(|| "Fam_x!App".to_string());
        assert_eq!(fenetre_de(&Appli::Exe(r"C:\a\Appli.exe".into()), &v, store), Some(2), "la plus récente");
        assert_eq!(fenetre_de(&Appli::Exe(r"C:\b\Appli.exe".into()), &v, store), None, "même nom ailleurs : une autre appli");
        assert_eq!(fenetre_de(&Appli::Store("fam_x!app"), &v, store), Some(4));
        let moi = Fenetre { pid: std::process::id(), ..f(9, r"C:\a\Appli.exe") };
        assert_eq!(fenetre_de(&Appli::Exe(r"C:\a\Appli.exe".into()), &[moi], store), None, "jamais la barre elle-même");
    }

    #[test]
    fn seule_une_appli_sans_argument_bascule() {
        let o = |c: &str, a: Option<&str>| Action::Ouvrir { cible: c.into(), args: a.map(Into::into), dossier: None };
        assert_eq!(appli(&o(r"C:\a\Appli.exe", None)), Some(Appli::Exe(r"C:\a\Appli.exe".into())));
        assert_eq!(appli(&o(r"shell:AppsFolder\Fam!App", None)), Some(Appli::Store("Fam!App")));
        for a in [o(r"C:\a\Code.exe", Some("\"C:\\p\"")), o(r"C:\a\notes.txt", None), o(r"C:\a", None), o("steam://rungameid/1", None), o("ms-settings:display", None), Action::Copier("x.exe".into())] {
            assert_eq!(appli(&a), None, "{a:?}");
        }
    }
}
