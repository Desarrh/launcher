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
    App::new(&ctx, s, Some(Donnees { items, index, projets: vec![], apps: Apps::default(), taux: Default::default() }))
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
    (a.tx, a.rx) = std::sync::mpsc::channel(); // sans les lectures lancées au démarrage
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
    // l'index du disque est relu pendant la frappe
    let (avant, index) = (a.hauteur(), a.fichiers.clone().unwrap());
    a.tx.send(Evt::Fichiers(index, None)).unwrap();
    a.recevoir();
    assert!(a.en_cours.iter().any(|r| matches!(r, Req::Fichiers(_))), "la recherche est refaite");
    assert_eq!(avant, a.hauteur(), "la liste reste en attendant");
    attendre(&mut a);
    assert_eq!(avant, a.hauteur());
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

/// Éteindre : deux Entrée distinctes, par un faux Windows ; jamais retenu, épinglé ni lancé par erreur.
#[test]
fn eteindre_en_deux_entrees_et_jamais_autrement() {
    use moteur::Arret;
    let demandes = || crate::sysw::ARRETS_SIMULES.lock().unwrap().clone();
    let mut a = app();
    let entree = |a: &mut App| {
        image(a, vec![touche(Key::Enter, None, Modifiers::NONE)]);
        image(a, vec![egui::Event::Key { key: Key::Enter, physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE }]);
    };
    for q in ["ete", "eteindre", "shutdown", "arreter"] {
        a.taper(q);
        assert_eq!(a.res[0].action, Action::Sys(Sys::Arret(Arret::Eteindre)), "{q}");
    }
    // jamais par ressemblance
    for q in ["et", "tein", "red", "res"] {
        a.taper(q);
        assert!(q == "red" || q == "res" || a.res.iter().all(|r| !r.arret()), "{q}");
    }
    a.taper("eteindre");
    entree(&mut a);
    entree(&mut a); // tout de suite après : une touche qui rebondit
    assert!(demandes().is_empty() && a.msg.is_some());
    std::thread::sleep(Duration::from_millis(420));
    entree(&mut a);
    let t0 = Instant::now();
    while demandes().is_empty() && t0.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(demandes(), [Arret::Eteindre]);
    // rien n'en reste : ni dernière action (« ! »), ni épingle
    assert!(a.s.derniere.as_ref().is_none_or(|r| !r.arret()));
    let r = moteur::commandes(&a.d.apps).into_iter().find(Res::arret).unwrap();
    a.basculer_epingle(&r);
    assert!(a.s.epingles.is_empty());
    assert!(moteur::actions_de(&r, &a.d.apps, false, None).iter().all(|x| x.action != Action::Epingler));
    // un bouton (`--action`) doit l'écrire en entier
    let agir = |q: &str| App::action_directe(&a.d, &Settings::default(), q, &mut Retenu::default());
    let _ = agir("etein");
    assert_eq!(demandes().len(), 1);
    agir("restart").unwrap();
    agir("Se déconnecter").unwrap();
    assert_eq!(demandes(), [Arret::Eteindre, Arret::Redemarrer, Arret::Deconnecter]);
}

fn menu(a: &mut App, q: &str, action: Action) {
    a.taper(q);
    a.ouvrir_menu();
    let i = a.res.iter().position(|r| r.action == action).unwrap_or_else(|| panic!("{action:?} absente pour « {q} »"));
    a.choisir(i, false);
}

#[test]
fn nom_court_choisi_dans_le_menu() {
    let mut a = app();
    a.taper("ob");
    let avant = a.res[0].titre.clone();
    menu(&mut a, "word", Action::NomCourt);
    assert!(a.menu.is_some() && a.res.is_empty(), "la barre attend le nom");
    a.q = "Ob".into();
    a.calculer();
    assert_eq!(a.res[0].titre, "ob → Word");
    a.choisir(0, false);
    assert!(a.menu.is_none() && a.q == "word", "la barre revient telle quelle");
    a.taper("ob");
    assert_eq!(a.res[0].titre, "Word");
    // il gagne même sur le dernier choix pour la même requête
    let c = a.d.items.iter().find(|i| i.nom == avant).unwrap().cible.clone();
    a.s.appris.noter("ob", &c);
    a.taper("ob");
    assert_eq!(a.res[0].titre, "Word");
    // un seul par appli ; vide : retiré
    menu(&mut a, "word", Action::NomCourt);
    assert_eq!(a.q, "ob");
    a.q.clear();
    a.calculer();
    a.choisir(0, false);
    assert!(a.s.noms.is_empty());
    a.taper("ob");
    assert_eq!(a.res[0].titre, avant);
}

#[test]
fn ne_plus_proposer_et_remontrer() {
    let mut a = app();
    a.taper("word");
    let r = a.res[0].clone();
    let c = r.cle.clone().unwrap();
    a.s.appris.noter("w", &c);
    a.basculer_epingle(&r);
    menu(&mut a, "word", Action::Masquer);
    assert!(a.s.epingles.is_empty() && a.s.appris.usage.is_empty() && a.s.appris.requetes.is_empty());
    for q in ["word", "w", ""] {
        a.taper(q);
        assert!(a.res.iter().all(|r| r.cle.as_ref() != Some(&c)), "« {q} »");
    }
    a.s.masques.clear();
    a.taper("word");
    assert_eq!(a.res[0].titre, "Word");
}

#[test]
fn fleche_bas_revient_vers_la_plus_recente() {
    let mut a = app();
    a.s.historique = vec!["word".into(), "2+2".into(), "discord".into()];
    let fleche = |a: &mut App, k: Key| {
        image(a, vec![touche(k, None, Modifiers::NONE)]);
        image(a, vec![egui::Event::Key { key: k, physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE }]);
        a.texte()
    };
    assert_eq!(fleche(&mut a, Key::ArrowUp), "word");
    assert_eq!(fleche(&mut a, Key::ArrowUp), "2+2");
    assert_eq!(fleche(&mut a, Key::ArrowUp), "discord");
    assert_eq!(fleche(&mut a, Key::ArrowDown), "2+2");
    assert_eq!(fleche(&mut a, Key::ArrowDown), "word");
    // à la plus récente, la flèche redescend dans la liste
    lignes(&mut a, 3);
    a.rappel = Some((0, "z".into()));
    fleche(&mut a, Key::ArrowDown);
    assert_eq!((a.q.as_str(), a.i), ("z", 1));
}

#[test]
fn tab_continue_un_calcul() {
    let mut a = app();
    let tab = |a: &mut App| image(a, vec![touche(Key::Tab, None, Modifiers::NONE), egui::Event::Key { key: Key::Tab, physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE }]);
    a.taper("10/4");
    tab(&mut a);
    let q = a.q.clone();
    assert!(q == "2,5" || q == "2.5", "{q}");
    a.taper(&format!("{q}*2"));
    assert_eq!(a.res[0].titre, "= 5");
    a.taper("12/05/2026");
    tab(&mut a);
    assert_eq!(a.q, "12/05/2026", "une date ne se continue pas");
}

#[test]
fn ctrl_chiffre_maintenu_ne_confirme_pas() {
    let mut a = app();
    lignes(&mut a, 3);
    a.res[1].confirmer = true;
    for _ in 0..5 {
        image(&mut a, vec![touche(Key::Num2, Some(Key::Num2), Modifiers::COMMAND | Modifiers::CTRL)]);
    }
    assert_eq!((a.confirm, a.q.as_str()), (Some(1), "z"), "la première demande, la répétition ne fait rien");
}

/// Clip et Tasks sont des programmes : un seul lancement, à la pause de la frappe.
#[test]
fn un_programme_attend_une_pause() {
    let mut a = app();
    let mut m = Apps { taches: Some(r"C:\absent\Tasks.exe".into()), taches_cli: true, ..Apps::default() };
    m.memoire_cherche = false;
    let d = Donnees { items: vec![], index: Default::default(), projets: vec![], apps: m, taux: Default::default() };
    a.d = Arc::new(d);
    for q in ["t un", "t un ", "t un p", "t un pai", "t un pain"] {
        if let Some(d) = a.differes.as_mut() {
            d.0 -= PAUSE_FRAPPE; // la pause serait finie sans la lettre qui vient
        }
        a.taper(q);
        assert!(a.differes.as_ref().unwrap().0.elapsed() < PAUSE_FRAPPE, "« {q} » : l'attente recommence");
        assert!(a.en_cours.is_empty(), "« {q} » : rien n'est lancé pendant la frappe");
    }
    let (t, v) = a.differes.clone().unwrap();
    assert!(v.iter().all(|r| format!("{r:?}").contains("pain")) && v.len() == 2, "{v:?}");
    a.calculer();
    assert_eq!(a.differes.as_ref().unwrap().0, t, "la même demande garde son heure");
    std::thread::sleep(PAUSE_FRAPPE);
    image(&mut a, vec![]);
    let ctx = a.ctx.clone();
    ctx.run_ui(Default::default(), |_| a.tick()).textures_delta.clear();
    assert!(a.differes.is_none());
}

/// Une recherche de fichiers dépassée ne répond pas : seule la dernière compte.
#[test]
fn seule_la_derniere_recherche_de_fichiers_repond() {
    let mut a = app();
    let mut b = b"EXPLIDX2".to_vec();
    let n = 300_000u32;
    b.extend((n + 1).to_le_bytes());
    for i in 0..=n {
        let nom = if i == 0 { "D:".to_string() } else { format!("rapport-{i}.pdf") };
        b.extend(if i == 0 { u32::MAX } else { 0 }.to_le_bytes());
        b.push((i == 0) as u8);
        b.extend(0u32.to_le_bytes());
        b.extend((nom.len() as u16).to_le_bytes());
        b.extend(nom.as_bytes());
    }
    let f = profil().join("index-gros.bin");
    std::fs::write(&f, b).unwrap();
    a.fichiers = sources::lire_explorateur(&f).map(Arc::new);
    for q in ["ra", "rap", "rapp", "rappo", "rapport-299999"] {
        a.taper(q);
        assert_eq!(a.en_cours.iter().filter(|r| matches!(r, Req::Fichiers(_))).count(), 1);
    }
    let mut recus = vec![];
    while let Ok(e) = a.rx.recv_timeout(Duration::from_secs(3)) {
        if let Evt::Async(Req::Fichiers(q), v) = e {
            recus.push((q, v.len()));
        }
        if recus.last().is_some_and(|r| r.0 == "rapport-299999") {
            break;
        }
    }
    assert_eq!(recus.last().map(|r| r.0.as_str()), Some("rapport-299999"));
    // une réponse en retard chasserait la bonne
    while let Ok(e) = a.rx.recv_timeout(Duration::from_millis(400)) {
        assert!(!matches!(e, Evt::Async(Req::Fichiers(_), _)), "réponse dépassée");
    }
}

/// Le fond de la barre n'est composé qu'une fois tant que rien n'y change, et reste juste.
#[test]
fn fond_de_la_barre_garde_et_refait_quand_il_faut() {
    let mut a = app();
    let net = |c: u32| Capture { x: 0, y: 0, w: 764, h: 700, px: (0..764 * 700).map(|i| c + i % 200).collect() };
    let z = (0, 0, 764, 700);
    a.poser_capture(Some(net(0x204060)), z, z);
    a.barre_px = [32, 32, 732, 500, 20];
    let (w, h) = (764usize, 612usize);
    let frais = |a: &mut App| {
        let mut b = vec![0u32; w * h];
        a.fond_pret = None;
        a.composer(&mut b, w, h);
        b
    };
    let garde = |a: &mut App| {
        let mut b = vec![7u32; w * h];
        a.composer(&mut b, w, h);
        b
    };
    let un = frais(&mut a);
    assert!(garde(&mut a) == un);
    // le verre arrive, la hauteur change, une autre ouverture : jamais l'ancien fond
    a.attendre_verre(Duration::from_secs(5));
    let deux = garde(&mut a);
    assert!(deux != un && deux == frais(&mut a));
    a.barre_px[3] = 400;
    let trois = garde(&mut a);
    assert!(trois != deux && trois == frais(&mut a));
    a.poser_capture(Some(net(0x602040)), z, z);
    let quatre = garde(&mut a);
    assert!(quatre != trois && quatre == frais(&mut a));
    a.oublier_capture();
    assert!(a.fond_pret.is_none(), "rien gardé barre cachée");
}

#[test]
fn icones_bornees() {
    let mut a = app();
    lignes(&mut a, 2);
    a.res[0].img = Some("k0".into());
    image(&mut a, vec![]);
    for i in 0..ICONES_MAX + 20 {
        a.tx.send(Evt::Icone(format!("k{i}"), Some(crate::icones::Img { w: 1, h: 1, rgba: vec![0; 4] }))).unwrap();
    }
    a.recevoir();
    assert!(a.icones.len() <= ICONES_MAX && a.icones.contains_key("k0"));
}
