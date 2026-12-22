//! Essais de la barre entière, sans fenêtre : clavier, messages, réglages. Dossiers temporaires et
//! mode test : ni les réglages ni les applis de l'utilisateur ne sont touchés.
use super::*;
use std::path::PathBuf;

/// Profil isolé, le même pour tout le passage. Un seul essai à la fois touche à settings.json.
static PROFIL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn profil() -> PathBuf {
    static UNE: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    UNE.get_or_init(|| {
        let d = std::env::temp_dir().join(format!("launcher-essais-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("LauncherTest")).unwrap();
        // Windows : sans danger avec plusieurs fils (SetEnvironmentVariable)
        unsafe {
            std::env::set_var("SOCLE_TEST", "1");
            std::env::set_var("APPDATA", &d);
            std::env::set_var("LOCALAPPDATA", &d);
        }
        d
    })
    .clone()
}

fn app() -> App {
    let p = profil();
    assert!(ecriture() == "LauncherTest" && socle::settings::path(ecriture()).starts_with(p));
    let mut s = Settings::default();
    s.maj.auto = false;
    let items = crate::classement::items();
    let index = socle::fuzzy::Index::from_iter(items.iter().map(|i| i.nom.as_str()));
    let ctx = egui::Context::default();
    App::new(&ctx, s, Donnees { items, index, projets: vec![], apps: Apps::default(), taux: Default::default() })
}

fn touche(key: Key, physical_key: Option<Key>, modifiers: Modifiers) -> egui::Event {
    egui::Event::Key { key, physical_key, pressed: true, repeat: false, modifiers }
}

/// Une image avec ces touches. Une touche jamais relâchée se répète, comme au clavier.
fn image(a: &mut App, events: Vec<egui::Event>) {
    let ctx = a.ctx.clone();
    let raw = egui::RawInput { events, focused: true, screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(764.0, 900.0))), ..Default::default() };
    let mut out = ctx.run_ui(raw, |ui| {
        a.handle_keys();
        egui::CentralPanel::default().show(ui, |ui| a.draw(ui));
    });
    out.textures_delta.clear();
}

fn lignes(a: &mut App, n: usize) {
    (a.menu, a.q, a.q_calc) = (None, "z".into(), Some("z".into()));
    a.res = (1..=n).map(|i| Res::new(Ico::App, format!("r{i}"), "", Action::Remplir(format!("ligne{i}")))).collect();
}

#[test]
fn entree_maintenue_ne_vaut_pas_confirmation() {
    let mut a = app();
    lignes(&mut a, 1);
    a.res[0].confirmer = true;
    image(&mut a, vec![touche(Key::Enter, None, Modifiers::NONE)]);
    assert_eq!((a.confirm, a.q.as_str()), (Some(0), "z"), "la première demande");
    for _ in 0..5 {
        image(&mut a, vec![touche(Key::Enter, None, Modifiers::NONE)]); // pas relâchée : egui la dit répétée
    }
    assert_eq!(a.q, "z", "tenue enfoncée : rien ne part");
    image(&mut a, vec![egui::Event::Key { key: Key::Enter, physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE }]);
    image(&mut a, vec![touche(Key::Enter, None, Modifiers::NONE)]);
    assert_eq!(a.q, "ligne1", "relâchée puis pressée : confirmé");
}

#[test]
fn ctrl_chiffre_sur_un_clavier_francais() {
    let mut a = app();
    // rangée des chiffres AZERTY : ce qu'egui reçoit pour & é " ' ( - è _ ç
    for (k, signe) in ["&", "é", "\"", "'", "(", "-", "è", "_", "ç"].iter().enumerate() {
        lignes(&mut a, 9);
        image(&mut a, vec![touche(Key::from_name(signe).unwrap_or(CHIFFRES[k]), Some(CHIFFRES[k]), Modifiers::COMMAND | Modifiers::CTRL)]);
        assert_eq!(a.q, format!("ligne{}", k + 1), "Ctrl+{signe}");
        image(&mut a, vec![egui::Event::Key { key: CHIFFRES[k], physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE }]);
    }
    assert_eq!(a.ctx.zoom_factor(), 1.0, "Ctrl+- ne rapetisse pas la barre");
}

#[test]
fn un_message_se_montre_une_fois() {
    let _p = PROFIL.lock();
    let mut a = app();
    let _ = std::fs::remove_file(socle::settings::path(ecriture()));
    a.msg = Some(("échec du lancement".into(), true)); // arrivé barre cachée
    a.ouvrir(None);
    assert!(a.msg.is_some(), "un échec se voit à l'ouverture suivante");
    image(&mut a, vec![]);
    a.ouvrir(None);
    assert!(a.msg.is_none(), "et pas à celle d'après");
    a.msg = Some(("échec".into(), true));
    image(&mut a, vec![]);
    image(&mut a, vec![egui::Event::Text("c".into())]);
    assert!(a.q == "c" && a.msg.is_none(), "la première lettre l'efface");
}

#[test]
fn rien_de_prive_dans_la_derniere_action() {
    let _p = PROFIL.lock();
    let mut a = app();
    let absent = r"C:\absent\Clip.exe".to_string();
    let avant = Res::new(Ico::App, "Hades", "", Action::Remplir("x".into()));
    a.s.derniere = Some(avant.clone());
    for r in [
        Res::new(Ico::Memoire, "code du portail 4821", "Copie", Action::Sortie { exe: absent.clone(), args: vec!["--copier".into(), "7".into()] }),
        Res::new(Ico::Copier, "Copier « contrat »", "IBAN : FR76", Action::Sortie { exe: absent, args: vec!["--snippet".into(), "contrat".into(), "--champ".into(), "IBAN=FR76".into()] }),
    ] {
        a.executer(r.clone(), r.action.clone());
        assert_eq!(a.s.derniere, Some(avant.clone()));
    }
    let j = serde_json::to_string(&a.s).unwrap();
    assert!(!j.contains("4821") && !j.contains("FR76"));
}

#[test]
fn reglages_fautifs_ni_ecrases_ni_tus() {
    let _p = PROFIL.lock();
    let mut a = app();
    let p = socle::settings::path(ecriture());
    a.s.snippets.insert("a".into(), "b".into());
    a.saver.touch();
    a.flush();
    let bon = std::fs::read_to_string(&p).unwrap();
    let faute = bon.replacen("\"snippets\": {", "\"snippets\": {\n    \"adresse\": \"12 rue Inventée\",,", 1);
    assert_ne!(faute, bon);
    std::fs::write(&p, &faute).unwrap();
    a.ouvrir(None);
    assert!(a.msg.as_ref().is_some_and(|m| m.1 && m.0.contains("settings.json")), "la faute est dite");
    a.s.appris.noter("ch", "k");
    a.saver.touch();
    a.flush();
    assert_eq!(std::fs::read_to_string(&p).unwrap(), faute, "et rien n'est écrit dessus");
    // corrigé : les deux ajouts sont là
    std::fs::write(&p, faute.replacen(",,", ",", 1)).unwrap();
    a.ouvrir(None);
    a.flush();
    let fin: Settings = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
    assert!(fin.snippets.contains_key("adresse") && fin.appris.requetes.contains_key("ch"));
    let _ = std::fs::remove_file(&p);
}

#[test]
fn la_barre_tient_dans_un_petit_ecran() {
    let mut a = app();
    lignes(&mut a, 30);
    for (l, h, k) in [(1920u32, 1080u32, 1.5f64), (1366, 768, 1.0), (1920, 1080, 1.0), (5120, 1440, 1.0), (1920, 1200, 2.0)] {
        let z = crate::zone_barre((0, 0), (l, h), k);
        (a.vitre, a.ppp) = (Vitre { ox: z.0, oy: z.1, mw: l, mh: h }, k as f32);
        let bas = z.1 as f32 + a.taille_fenetre().1 * k as f32;
        assert!(bas <= h as f32 + 1.0, "{l}x{h} à {k} : la barre finit à {bas}");
        if h as f64 / k >= 1000.0 {
            assert_eq!(a.liste_max(), LISTE_MAX);
        }
    }
}

#[test]
fn un_espace_epingle_montre_sa_vraie_commande() {
    let mut a = app();
    let e = |l: &str| crate::espace::Espace { nom: "atelier".into(), serveur: Some(crate::espace::Serveur { ligne: l.into(), port: None, approuve: false }), ..Default::default() };
    a.s.espaces = vec![e("npm run dev")];
    let r = moteur::ligne_ouvrir(&a.s.espaces[0], &a.d.apps);
    a.basculer_epingle(&r);
    a.s.espaces = vec![e("autre commande")];
    a.q.clear();
    a.calculer();
    let ligne = a.res.iter().find(|r| r.titre.contains("atelier")).unwrap();
    assert!(ligne.sous.contains("autre commande") && ligne.confirmer, "{}", ligne.sous);
}

#[test]
fn la_hauteur_ne_saute_pas_pendant_la_frappe() {
    let mut a = app();
    // trois fichiers inventés, au format de l'index de Files
    let mut b = b"EXPLIDX2".to_vec();
    let noeuds = [(u32::MAX, true, "D:"), (0, false, "rapport annuel.pdf"), (0, false, "rapport de stage.docx"), (0, false, "rapportage.txt")];
    b.extend((noeuds.len() as u32).to_le_bytes());
    for (p, d, n) in noeuds {
        b.extend(p.to_le_bytes());
        b.push(d as u8);
        b.extend(0u32.to_le_bytes());
        b.extend((n.len() as u16).to_le_bytes());
        b.extend(n.as_bytes());
    }
    let f = profil().join("index-essai.bin");
    std::fs::write(&f, b).unwrap();
    a.fichiers = sources::lire_explorateur(&f).map(Arc::new);
    image(&mut a, vec![]); // polices chargées
    let attendre = |a: &mut App| {
        while a.en_cours.iter().any(|r| matches!(r, Req::Fichiers(_))) {
            std::thread::sleep(Duration::from_millis(2));
            let ctx = a.ctx.clone();
            ctx.run_ui(Default::default(), |_| a.tick()).textures_delta.clear();
        }
    };
    let mut mot = String::from("rap");
    a.taper(&mot);
    attendre(&mut a);
    for c in "port".chars() {
        mot.push(c);
        a.taper(&mot);
        let avant = a.hauteur();
        assert!(!a.en_cours.is_empty());
        attendre(&mut a);
        assert_eq!(avant, a.hauteur(), "« {mot} » : la liste ne se vide pas en attendant la réponse");
    }
}

#[test]
fn une_jaquette_ratee_est_redemandee() {
    let mut a = app();
    a.icones_ratees.insert("j:x|1|".into(), Instant::now());
    a.demander_icone("j:x|1|".into());
    assert!(!a.icones.contains_key("j:x|1|"), "pas tout de suite");
    if let Some(t) = Instant::now().checked_sub(Duration::from_secs(301)) {
        a.icones_ratees.insert("j:x|1|".into(), t);
        a.demander_icone("j:x|1|".into());
        assert!(a.icones.contains_key("j:x|1|") && a.icones_ratees.is_empty());
    }
}

#[test]
fn une_action_longue_n_efface_pas_les_habitudes_prises_entre_temps() {
    let mut s = Settings::default();
    s.appris.noter("dis", "discord");
    Retenu { choix: Some(("st".into(), "steam".into())), derniere: None }.dans(&mut s);
    assert!(s.appris.requetes.len() == 2 && s.appris.usage.len() == 2);
}
