//! Noms courants des programmes de Windows et de quelques applis : on tape « cmd » ou « task
//! manager », le menu Démarrer dit « Invite de commandes » ou « Gestionnaire des tâches ».
use crate::sources::Item;
use socle::fuzzy::fold;

/// Juste derrière un nom qui commence par ce qu'on tape : une vraie appli « PSPad » garde « ps ».
pub const SCORE: i32 = 2350;

/// (débuts du nom affiché, façons de l'appeler), sans accents ni majuscules.
const NOMS: &[(&[&str], &[&str])] = &[
    (&["gestionnaire des taches", "task manager"], &["gestionnaire des taches", "task manager", "taskmgr", "gdt"]),
    (&["editeur du registre", "registry editor"], &["editeur du registre", "registry editor", "regedit"]),
    (&["invite de commandes", "command prompt"], &["invite de commandes", "command prompt", "cmd"]),
    (&["calculatrice", "calculator"], &["calculatrice", "calculator", "calculette"]),
    (&["bloc-notes", "notepad"], &["bloc-notes", "bloc notes", "notepad"]),
    (&["panneau de configuration", "control panel"], &["panneau de configuration", "control panel"]),
    (&["explorateur de fichiers", "file explorer"], &["explorateur de fichiers", "file explorer", "explorer"]),
    (&["outil capture", "snipping tool"], &["outil capture", "snipping tool", "screenshot"]),
    (&["connexion bureau a distance", "remote desktop connection"], &["connexion bureau a distance", "remote desktop connection", "mstsc", "rdp"]),
    (&["terminal", "windows terminal"], &["windows terminal", "wt"]),
    (&["adobe photoshop"], &["ps"]),
    (&["adobe premiere"], &["pr"]),
    (&["adobe after effects"], &["ae"]),
    (&["adobe illustrator"], &["ai"]),
    (&["grand theft auto v"], &["gta5", "gta 5", "gta v", "gtav"]),
];

/// Les entrées que `q` désigne par un autre nom (entier, ou commencé à partir de quatre lettres).
pub fn trouver(q: &str, items: &[Item]) -> Vec<(usize, i32)> {
    let q = fold(q.trim());
    if q.chars().count() < 2 {
        return vec![];
    }
    let mots = |s: &str| s.split(' ').count();
    let dit = |autre: &str| autre == q || q.chars().count() >= 4 && autre.starts_with(&q) && mots(autre) == mots(&q);
    let noms: Vec<&str> = NOMS.iter().filter(|(_, autres)| autres.iter().any(|a| dit(a))).flat_map(|(noms, _)| noms.iter().copied()).collect();
    if noms.is_empty() {
        return vec![];
    }
    let porte = |nom: &str| {
        let nom = fold(nom);
        noms.iter().any(|n| nom.strip_prefix(n).is_some_and(|r| r.is_empty() || r.starts_with(' ')))
    };
    items.iter().enumerate().filter(|(_, i)| porte(&i.nom)).map(|(k, _)| (k, SCORE)).collect()
}
