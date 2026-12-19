//! Pages des Réglages de Windows (`ms-settings:`) : table fixe, cherchée en français et en anglais.
use crate::moteur::{Action, Ico, Res};
use socle::tr;

/// Adresse après `ms-settings:`, titre français, titre anglais, autres mots (deux langues).
const PAGES: &[(&str, &str, &str, &str)] = &[
    ("", "Réglages de Windows", "Windows settings", "paramètres parametres configuration options"),
    ("bluetooth", "Bluetooth et appareils", "Bluetooth & devices", "casque manette headset"),
    ("printers", "Imprimantes et scanners", "Printers & scanners", ""),
    ("mousetouchpad", "Souris", "Mouse", "pointeur curseur pointer"),
    ("devices-touchpad", "Pavé tactile", "Touchpad", "gestes"),
    ("typing", "Saisie au clavier", "Typing", "correction autocorrect keyboard"),
    ("camera", "Caméras", "Cameras", "webcam"),
    ("usb", "USB", "USB", ""),
    ("autoplay", "Exécution automatique", "AutoPlay", ""),
    ("display", "Affichage", "Display", "écran resolution mise à l'échelle luminosité moniteur screen scale monitor brightness"),
    ("display-advanced", "Affichage avancé", "Advanced display", "fréquence hertz hz refresh rate"),
    ("display-advancedgraphics", "Graphiques", "Graphics", "carte graphique gpu"),
    ("nightlight", "Éclairage nocturne", "Night light", "lumière bleue blue"),
    ("display-hdr", "HDR", "HDR", ""),
    ("sound", "Son", "Sound", "audio volume haut-parleurs micro speakers microphone"),
    ("apps-volume", "Mélangeur de volume", "Volume mixer", "audio son"),
    ("sound-devices", "Périphériques audio", "Sound devices", "son"),
    ("notifications", "Notifications", "Notifications", ""),
    ("quiethours", "Concentration (ne pas déranger)", "Focus (do not disturb)", "assistant"),
    ("powersleep", "Alimentation et batterie", "Power & battery", "veille énergie sleep energy"),
    ("batterysaver", "Économiseur de batterie", "Battery saver", "autonomie"),
    ("storagesense", "Stockage", "Storage", "disque espace disk space"),
    ("storagepolicies", "Assistant de stockage", "Storage Sense", "nettoyage cleanup"),
    ("disksandvolumes", "Disques et volumes", "Disks & volumes", "partition"),
    ("multitasking", "Multitâche", "Multitasking", "ancrage bureaux virtuels snap desktops"),
    ("clipboard", "Presse-papiers", "Clipboard", "historique history"),
    ("remotedesktop", "Bureau à distance", "Remote desktop", "rdp"),
    ("project", "Projection sur ce PC", "Projecting to this PC", "miracast"),
    ("crossdevice", "Expériences partagées", "Shared experiences", "partage de proximité nearby sharing"),
    ("about", "Informations système", "About this PC", "à propos de nom du pc spécifications version specs"),
    ("activation", "Activation de Windows", "Activation", "licence clé license key"),
    ("troubleshoot", "Résolution des problèmes", "Troubleshoot", "dépannage"),
    ("recovery", "Récupération", "Recovery", "réinitialiser reset démarrage avancé"),
    ("optionalfeatures", "Fonctionnalités facultatives", "Optional features", ""),
    ("network-status", "Réseau et internet", "Network & internet", "connexion connection"),
    ("network-wifi", "Wi-Fi", "Wi-Fi", "wifi sans fil wireless"),
    ("network-ethernet", "Ethernet", "Ethernet", "filaire câble cable"),
    ("network-vpn", "VPN", "VPN", ""),
    ("network-proxy", "Proxy", "Proxy", ""),
    ("network-mobilehotspot", "Point d'accès mobile", "Mobile hotspot", "partage de connexion"),
    ("network-airplanemode", "Mode avion", "Airplane mode", ""),
    ("network-advancedsettings", "Paramètres réseau avancés", "Advanced network settings", "carte adapter"),
    ("datausage", "Consommation de données", "Data usage", ""),
    ("personalization", "Personnalisation", "Personalization", "apparence"),
    ("personalization-background", "Arrière-plan du bureau", "Desktop background", "fond d'écran wallpaper"),
    ("colors", "Couleurs de Windows", "Windows colors", "mode sombre clair accent dark light"),
    ("themes", "Thèmes de Windows", "Windows themes", "icônes du bureau desktop icons"),
    ("lockscreen", "Écran de verrouillage", "Lock screen", "écran de veille screen saver"),
    ("personalization-start", "Menu Démarrer", "Start menu", ""),
    ("taskbar", "Barre des tâches", "Taskbar", "zone de notification tray"),
    ("fonts", "Polices", "Fonts", ""),
    ("appsfeatures", "Applications installées", "Installed apps", "désinstaller programmes uninstall programs"),
    ("defaultapps", "Applications par défaut", "Default apps", "navigateur extension browser"),
    ("startupapps", "Applications au démarrage", "Startup apps", "lancement automatique autostart"),
    ("yourinfo", "Vos informations", "Your info", "compte account"),
    ("emailandaccounts", "E-mail et comptes", "Email & accounts", ""),
    ("signinoptions", "Options de connexion", "Sign-in options", "mot de passe code pin empreinte password fingerprint hello"),
    ("otherusers", "Autres utilisateurs", "Other users", "comptes famille accounts family"),
    ("sync", "Sauvegarde Windows", "Windows backup", "synchronisation sync"),
    ("dateandtime", "Date et heure", "Date & time", "horloge fuseau horaire clock time zone"),
    ("regionlanguage", "Langue et région", "Language & region", "clavier keyboard"),
    ("speech", "Voix", "Speech", "reconnaissance vocale"),
    ("gaming-gamebar", "Barre de jeu", "Game Bar", "xbox"),
    ("gaming-gamedvr", "Captures de jeu", "Game captures", "enregistrement record"),
    ("gaming-gamemode", "Mode jeu de Windows", "Windows Game Mode", ""),
    ("easeofaccess-display", "Taille du texte", "Text size", "accessibilité accessibility"),
    ("easeofaccess-visualeffects", "Effets visuels", "Visual effects", "transparence animations transparency"),
    ("easeofaccess-mousepointer", "Pointeur de la souris", "Mouse pointer", "curseur cursor"),
    ("easeofaccess-magnifier", "Loupe", "Magnifier", "zoom"),
    ("easeofaccess-colorfilter", "Filtres de couleur", "Color filters", "daltonien colorblind"),
    ("easeofaccess-highcontrast", "Contraste élevé", "Contrast themes", "accessibilité"),
    ("easeofaccess-narrator", "Narrateur", "Narrator", "lecteur d'écran screen reader"),
    ("easeofaccess-keyboard", "Clavier (accessibilité)", "Keyboard (accessibility)", "touches rémanentes sticky keys impr écran print screen"),
    ("privacy", "Confidentialité et sécurité", "Privacy & security", "vie privée"),
    ("windowsdefender", "Sécurité Windows", "Windows Security", "antivirus pare-feu defender firewall"),
    ("deviceencryption", "Chiffrement de l'appareil", "Device encryption", "bitlocker"),
    ("findmydevice", "Localiser mon appareil", "Find my device", ""),
    ("developers", "Espace développeurs", "For developers", "mode développeur dev"),
    ("privacy-location", "Localisation", "Location", "position gps"),
    ("privacy-webcam", "Accès à la caméra", "Camera access", "autorisations permissions"),
    ("privacy-microphone", "Accès au microphone", "Microphone access", "autorisations permissions micro"),
    ("windowsupdate", "Mises à jour (Windows Update)", "Windows Update", "maj updates"),
    ("windowsupdate-history", "Historique des mises à jour", "Update history", "maj"),
    ("windowsupdate-options", "Options avancées de mise à jour", "Advanced update options", "maj"),
    ("delivery-optimization", "Optimisation de la distribution", "Delivery optimization", ""),
];

/// Chaque mot de la requête commence un mot d'une même langue : le titre d'abord, puis les autres mots.
fn score(fr: &str, en: &str, mots: &str, q: &str) -> Option<i32> {
    let m = |t: &str| crate::app::mots_commencent(t, q);
    if m(fr) || m(en) {
        let exact = [fr, en].iter().filter_map(|t| socle::fuzzy::score(t, q)).max().unwrap_or(0);
        return Some(exact - 60);
    }
    (m(&format!("{fr} {mots}")) || m(&format!("{en} {mots}"))).then_some(300)
}

/// Les pages qui répondent à la requête (4 au plus), avec leur score. Rien avant trois lettres.
pub fn chercher(q: &str, bonus: impl Fn(&str) -> i32) -> Vec<(i32, Res)> {
    let q = q.trim();
    if q.chars().count() < 3 {
        return vec![];
    }
    let en_anglais = socle::i18n::current() == "en";
    let mut v: Vec<(i32, Res)> = PAGES
        .iter()
        .filter_map(|(page, fr, en, mots)| {
            let cible = format!("ms-settings:{page}");
            let s = score(fr, en, mots, q)? + bonus(&cible);
            let action = Action::Ouvrir { cible: cible.clone(), args: None, dossier: None };
            Some((s, Res::new(Ico::Commande, if en_anglais { *en } else { *fr }, tr!("Réglages de Windows"), action).cle(cible)))
        })
        .collect();
    v.sort_by(|a, b| b.0.cmp(&a.0));
    v.truncate(4);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trouvees_en_francais_et_en_anglais() {
        let premier = |q: &str| chercher(q, |_| 0).into_iter().next().and_then(|r| r.1.cle).unwrap_or_default();
        for (q, page) in [
            ("bluetooth", "bluetooth"),
            ("affichage", "display"),
            ("display", "display"),
            ("mises à jour", "windowsupdate"),
            ("mises a jour", "windowsupdate"),
            ("windows update", "windowsupdate"),
            ("wifi", "network-wifi"),
            ("imprim", "printers"),
            ("default apps", "defaultapps"),
            ("fond d'écran", "personalization-background"),
            ("wallpaper", "personalization-background"),
            ("son", "sound"),
        ] {
            assert_eq!(premier(q), format!("ms-settings:{page}"), "{q}");
        }
        assert!(chercher("bl", |_| 0).is_empty(), "rien avant trois lettres");
        assert!(chercher("chrome", |_| 0).is_empty() && chercher("zzzz", |_| 0).is_empty() && chercher("...", |_| 0).is_empty());
        assert!(chercher("ecran", |_| 0).len() <= 4);
    }

    #[test]
    fn table_sans_doublon() {
        let mut vus = std::collections::HashSet::new();
        assert!(PAGES.iter().all(|p| vus.insert(p.0) && !p.1.is_empty() && !p.2.is_empty()));
    }
}
