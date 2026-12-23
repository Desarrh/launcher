//! Classement : 107 requêtes tapées comme on les tape (débuts de mots, initiales, fautes), sur 110
//! applis et jeux inventés, sans habitude apprise. La bonne réponse doit être la première.
use crate::calc;
use crate::moteur::{self, Appris, Apps, Ctx, Res};
use crate::sources::{Genre, Item};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

const APPS: &[&str] = &[
    "Google Chrome", "Mozilla Firefox", "Microsoft Edge", "Visual Studio Code", "Visual Studio 2022", "Discord", "Spotify", "Steam",
    "Epic Games Launcher", "OBS Studio", "VLC media player", "Notepad++", "Bloc-notes", "Paint", "Photos", "Calculatrice", "Calendrier", "Courrier",
    "Excel", "Word", "PowerPoint", "Outlook", "OneNote", "Microsoft Teams", "Zoom Workplace", "WhatsApp", "Telegram Desktop", "Signal",
    "7-Zip File Manager", "WinRAR", "qBittorrent", "Blender 4.5", "GIMP 3.0", "Inkscape", "Audacity", "HandBrake", "FileZilla", "PuTTY", "WinSCP",
    "Docker Desktop", "Postman", "GitHub Desktop", "Git Bash", "Windows PowerShell", "PowerShell 7 (x64)", "Terminal", "Invite de commandes",
    "Explorateur de fichiers", "Gestionnaire des tâches", "Éditeur du Registre", "Panneau de configuration", "Planificateur de tâches",
    "Outil Capture d'écran", "Lecteur Windows Media", "Connexion Bureau à distance", "NVIDIA App", "MSI Afterburner", "HWiNFO64", "CrystalDiskInfo",
    "CPU-Z", "GPU-Z", "Razer Synapse", "Logitech G HUB", "VoiceMeeter Banana", "DaVinci Resolve", "Adobe Photoshop 2026", "Adobe Premiere Pro 2026",
    "Figma", "Notion", "Obsidian", "Bitwarden", "KeePassXC", "Proton VPN", "Malwarebytes", "Python 3.14 (64-bit)", "IDLE (Python 3.14)", "Node.js",
    "Clip Studio Paint", "Audio Switcher",
];
const MAISON: &[&str] = &["Files", "Viewer", "Clip", "Lookout", "Tasks", "Control", "Recap", "Tube", "Ultimate"];
const JEUX: &[&str] = &[
    "Hades II", "Elden Ring", "Counter-Strike 2", "Dota 2", "Baldur's Gate 3", "Cyberpunk 2077", "Red Dead Redemption 2", "Grand Theft Auto V",
    "Project Zomboid", "Minecraft", "Hollow Knight: Silksong", "Stardew Valley", "Forza Horizon 5", "League of Legends", "VALORANT", "Rocket League",
    "The Witcher 3: Wild Hunt", "Portal 2", "Terraria", "Factorio", "Satisfactory", "Quake",
];

/// (requête, première réponse attendue)
const CAS: &[(&str, &str)] = &[
    ("ch", "Google Chrome"), ("chorme", "Google Chrome"), ("crhome", "Google Chrome"), ("chrmoe", "Google Chrome"), ("gc", "Google Chrome"),
    ("chrom", "Google Chrome"), ("ff", "Mozilla Firefox"), ("fierfox", "Mozilla Firefox"), ("firefxo", "Mozilla Firefox"),
    ("firfox", "Mozilla Firefox"), ("d", "Discord"), ("di", "Discord"), ("discrod", "Discord"), ("dicsord", "Discord"), ("dsicord", "Discord"),
    ("vsc", "Visual Studio Code"), ("code", "Visual Studio Code"), ("vscode", "Visual Studio Code"), ("vs code", "Visual Studio Code"),
    ("sptoify", "Spotify"), ("spotfy", "Spotify"), ("spo", "Spotify"), ("steam", "Steam"), ("stema", "Steam"), ("t", "Terminal"), ("te", "Terminal"),
    ("term", "Terminal"), ("n", "Notepad++"), ("no", "Notepad++"), ("notpead", "Notepad++"), ("c", "Google Chrome"), ("calc", "Calculatrice"),
    ("calculette", "Calculatrice"), ("gestion", "Gestionnaire des tâches"), ("taches", "Gestionnaire des tâches"),
    ("task manager", "Gestionnaire des tâches"), ("gdt", "Gestionnaire des tâches"), ("regedit", "Éditeur du Registre"),
    ("registre", "Éditeur du Registre"), ("cmd", "Invite de commandes"), ("explorateur", "Explorateur de fichiers"),
    ("panneau", "Panneau de configuration"), ("photoshop", "Adobe Photoshop 2026"), ("photohsop", "Adobe Photoshop 2026"),
    ("ps", "Adobe Photoshop 2026"), ("cs2", "Counter-Strike 2"), ("counter", "Counter-Strike 2"), ("gta", "Grand Theft Auto V"),
    ("gta5", "Grand Theft Auto V"), ("rdr2", "Red Dead Redemption 2"), ("bg3", "Baldur's Gate 3"), ("baldurs gate", "Baldur's Gate 3"),
    ("lol", "League of Legends"), ("witcher", "The Witcher 3: Wild Hunt"), ("elden", "Elden Ring"), ("jouer elden", "Elden Ring"),
    ("project zomboid", "Project Zomboid"), ("projet zomboid", "Project Zomboid"), ("zomboid", "Project Zomboid"),
    ("clip studio", "Clip Studio Paint"), ("windows update", "Mises à jour (Windows Update)"), ("windows terminal", "Terminal"),
    ("windows powershell", "Windows PowerShell"), ("windows defender", "Sécurité Windows"), ("windows media", "Lecteur Windows Media"),
    ("q", "qBittorrent"), ("qu", "Quake"), ("qb", "qBittorrent"), ("pa", "Paint"), ("ph", "Photos"), ("p", "Paint"), ("v", "VLC media player"),
    ("vo", "VoiceMeeter Banana"), ("co", "Control"), ("r", "Recap"), ("re", "Recap"), ("a", "Audacity"), ("m", "Minecraft"), ("s", "Spotify"),
    ("e", "Excel"), ("ex", "Excel"), ("audio", "Audio Switcher"), ("audac", "Audacity"), ("wifi", "Wi-Fi"), ("son", "Son"),
    ("luminosité", "Affichage"), ("luminosite", "Affichage"), ("fond d'écran", "Arrière-plan du bureau"), ("vpn", "VPN"),
    ("mode avion", "Mode avion"), ("mode sombre", "Couleurs de Windows"), ("obs", "OBS Studio"), ("7zip", "7-Zip File Manager"),
    ("7z", "7-Zip File Manager"), ("bloc note", "Bloc-notes"), ("capture", "Outil Capture d'écran"), ("eteindre", "Éteindre"),
    ("redemarrer", "Redémarrer"), ("shutdown", "Éteindre"), ("deconnexion", "Se déconnecter"), ("hqdes", "Hades II"), ("exce", "Excel"),
    ("exel", "Excel"), ("word", "Word"), ("wrod", "Word"), ("teams", "Microsoft Teams"), ("temas", "Microsoft Teams"),
];

/// Requêtes qui doivent réussir au moins ; le détail des ratés s'affiche avec `--nocapture`.
const EXIGE: usize = 98;

pub fn applis() -> Apps {
    let x = |n: &str| Some(PathBuf::from(format!("C:\\s\\{n}.exe")));
    Apps {
        memoire: x("Clip"), memoire_cherche: true, memoire_snippets: true,
        taches: x("Tasks"), taches_cli: true,
        control: x("Control"), control_scene: true, control_micro: true, control_son: true,
        penombre: x("Control"), penombre_cli: true,
        vigie: x("Lookout"), vigie_dev: true, vigie_pause: true,
        bilan: x("Recap"), bilan_resume: true,
        ultimate: x("Ultimate"), ultimate_play: true, ultimate_pick: true,
        viewer: x("Viewer"), viewer_convert: true,
        files: x("Files"),
        ..Apps::default()
    }
}

pub fn items() -> Vec<Item> {
    let it = |genre: Genre, n: &&str| Item { genre, nom: n.to_string(), cible: if genre == Genre::Jeu { format!("steam://rungameid/{n}") } else { format!("C:\\Demo\\{n}.lnk") }, detail: String::new(), img: None, id: None };
    JEUX.iter().map(|n| it(Genre::Jeu, n)).chain(MAISON.iter().map(|n| it(Genre::Maison, n))).chain(APPS.iter().map(|n| it(Genre::App, n))).collect()
}

/// La liste une fois les travaux lents finis (ils ne trouvent rien ici).
pub fn liste(q: &str, appris: &Appris, sel: Option<&str>) -> Vec<Res> {
    let (items, apps) = (items(), applis());
    let index = socle::fuzzy::Index::from_iter(items.iter().map(|i| i.nom.as_str()));
    let (mots, projets) = (crate::mots::defaut(), ["atelier", "carnet", "meteo"].map(|n| PathBuf::from(format!("C:\\Demo\\{n}"))));
    let mut asyncs = HashMap::new();
    let sel = sel.map(|s| moteur::selection(s, &calc::Rates::default()));
    loop {
        let cx = Ctx { items: &items, index: &index, appris, taux: &calc::Rates::default(), snippets: &BTreeMap::new(), snippets_clip: &[], espaces: &[], mots: &mots, noms: &BTreeMap::new(), masques: &[], projets: &projets, apps: &apps, sel: sel.as_deref(), derniere: None, asyncs: &asyncs };
        let (res, reqs) = moteur::requete(q, &cx);
        if reqs.is_empty() {
            return res;
        }
        asyncs.extend(reqs.into_iter().map(|r| (r, vec![])));
    }
}

#[test]
fn cent_sept_requetes() {
    let appris = Appris::default();
    let mut bons = 0;
    for (q, attendu) in CAS {
        let r = liste(q, &appris, None);
        let premier = r.first().map_or("", |r| r.titre.as_str());
        if premier == *attendu {
            bons += 1;
        } else {
            let rang = r.iter().position(|r| r.titre == *attendu).map_or("-".into(), |p| (p + 1).to_string());
            println!("« {q} » : « {premier} » au lieu de « {attendu} » (rang {rang})");
        }
    }
    println!("classement : {bons}/{}", CAS.len());
    assert_eq!(CAS.len(), 107);
    assert!(bons >= EXIGE, "{bons} bonnes réponses, il en faut {EXIGE}");
}
