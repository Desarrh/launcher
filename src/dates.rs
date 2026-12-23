//! Dates tapées : « 12/05/2026 » donne le jour de la semaine et l'écart avec aujourd'hui,
//! « dans 45 jours » donne la date. Calendrier grégorien, sans dépendance.
use socle::tr;

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Jour {
    pub an: i64,
    pub mois: u32,
    pub jour: u32,
}

impl Jour {
    /// Jours depuis le 1/1/1970 (algorithme de Howard Hinnant).
    fn numero(self) -> i64 {
        let y = if self.mois <= 2 { self.an - 1 } else { self.an };
        let ere = y.div_euclid(400);
        let a = y - ere * 400;
        let m = (self.mois as i64 + 9) % 12;
        ere * 146_097 + a * 365 + a / 4 - a / 100 + (153 * m + 2) / 5 + self.jour as i64 - 1 - 719_468
    }
    fn depuis(n: i64) -> Jour {
        let z = n + 719_468;
        let ere = z.div_euclid(146_097);
        let j = z - ere * 146_097;
        let a = (j - j / 1460 + j / 36_524 - j / 146_096) / 365;
        let r = j - (365 * a + a / 4 - a / 100);
        let m = (5 * r + 2) / 153;
        let mois = if m < 10 { m + 3 } else { m - 9 } as u32;
        Jour { an: a + ere * 400 + (mois <= 2) as i64, mois, jour: (r - (153 * m + 2) / 5 + 1) as u32 }
    }
    fn valide(self) -> Option<Jour> {
        ((1..=9999).contains(&self.an) && Jour::depuis(self.numero()) == self).then_some(self)
    }
    /// 0 = dimanche.
    fn semaine(self) -> u16 {
        (self.numero() + 4).rem_euclid(7) as u16
    }
    /// Même jour, `n` mois plus tard ; le 31 devient le dernier du mois s'il n'existe pas.
    fn plus_mois(self, n: i64) -> Option<Jour> {
        let m = self.an * 12 + self.mois as i64 - 1 + n;
        let (an, mois) = (m.div_euclid(12), m.rem_euclid(12) as u32 + 1);
        (28..=self.jour.max(28)).rev().chain([self.jour]).filter(|j| *j <= self.jour).find_map(|jour| Jour { an, mois, jour }.valide())
    }
}

pub fn aujourdhui() -> Jour {
    let mut t: windows_sys::Win32::Foundation::SYSTEMTIME = unsafe { std::mem::zeroed() };
    unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t) };
    Jour { an: t.wYear as i64, mois: t.wMonth as u32, jour: t.wDay as u32 }
}

/// (date en toutes lettres, écart avec aujourd'hui), ou rien si ce n'est pas une date. `mois_avant` :
/// « 5/12 » est le 12 mai (interface anglaise) quand les deux lectures sont possibles.
pub fn eval(q: &str, auj: Jour, mois_avant: bool) -> Option<(String, String)> {
    let j = lire(q.trim(), auj, mois_avant)?;
    let n = j.numero() - auj.numero();
    let ecart = match n {
        0 => tr!("aujourd'hui").to_string(),
        1 => tr!("demain").to_string(),
        -1 => tr!("hier").to_string(),
        2.. => tr!("dans {n} jours", n = n),
        _ => tr!("il y a {n} jours", n = -n),
    };
    Some((tr!("{jour} {n} {mois} {an}", jour = nom_jour(j.semaine()), n = j.jour, mois = nom_mois(j.mois as u16), an = j.an), ecart))
}

fn lire(q: &str, auj: Jour, mois_avant: bool) -> Option<Jour> {
    // 12/05/2026, 12-05-2026, 12.05.2026, 2026-05-12
    if let Some(sep) = q.chars().find(|c| !c.is_ascii_digit()).filter(|c| "/-.".contains(*c)) {
        let p: Vec<&str> = q.split(sep).collect();
        let [a, b, c] = p[..] else { return None };
        if !p.iter().all(|x| x.bytes().all(|b| b.is_ascii_digit())) {
            return None;
        }
        let n = |x: &str| x.parse::<u32>().ok();
        return match (a.len(), b.len(), c.len()) {
            (4, 1..=2, 1..=2) => Jour { an: n(a)? as i64, mois: n(b)?, jour: n(c)? }.valide(),
            (1..=2, 1..=2, 4) => {
                let essai = |jour, mois| Some(Jour { an: n(c)? as i64, mois, jour }).filter(|j: &Jour| (1..=12).contains(&j.mois)).and_then(Jour::valide);
                let (a, b) = (n(a)?, n(b)?);
                if mois_avant { essai(b, a).or_else(|| essai(a, b)) } else { essai(a, b).or_else(|| essai(b, a)) }
            }
            _ => None,
        };
    }
    // « dans 45 jours », « il y a 3 semaines », « in 2 months », « 10 days ago »
    let f = socle::fuzzy::fold(q);
    let mots: Vec<&str> = f.split_whitespace().collect();
    let (sens, n, unite) = match mots[..] {
        ["dans" | "in", n, u] => (1, n, u),
        ["il", "y", "a", n, u] => (-1, n, u),
        [n, u, "ago"] => (-1, n, u),
        _ => return None,
    };
    let n = if matches!(n, "un" | "une" | "a" | "one") { 1 } else { n.parse::<i64>().ok().filter(|n| (0..=1_000_000).contains(n))? } * sens;
    match unite {
        "jour" | "jours" | "j" | "day" | "days" => Jour::depuis(auj.numero() + n).valide(),
        "semaine" | "semaines" | "week" | "weeks" => Jour::depuis(auj.numero() + n * 7).valide(),
        "mois" | "month" | "months" => auj.plus_mois(n),
        "an" | "ans" | "annee" | "annees" | "year" | "years" => auj.plus_mois(n * 12),
        _ => None,
    }
}

/// 0 = dimanche.
pub fn nom_jour(j: u16) -> &'static str {
    match j {
        0 => tr!("dimanche"),
        1 => tr!("lundi"),
        2 => tr!("mardi"),
        3 => tr!("mercredi"),
        4 => tr!("jeudi"),
        5 => tr!("vendredi"),
        _ => tr!("samedi"),
    }
}

pub fn nom_mois(m: u16) -> &'static str {
    match m {
        1 => tr!("janvier"),
        2 => tr!("février"),
        3 => tr!("mars"),
        4 => tr!("avril"),
        5 => tr!("mai"),
        6 => tr!("juin"),
        7 => tr!("juillet"),
        8 => tr!("août"),
        9 => tr!("septembre"),
        10 => tr!("octobre"),
        11 => tr!("novembre"),
        _ => tr!("décembre"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AUJ: Jour = Jour { an: 2026, mois: 12, jour: 23 };

    fn e(q: &str) -> Option<(String, String)> {
        eval(q, AUJ, false)
    }

    #[test]
    fn jour_de_la_semaine_et_ecart() {
        let v = |q: &str, d: &str, n: &str| assert_eq!(e(q), Some((d.into(), n.into())), "{q}");
        v("12/05/2026", "mardi 12 mai 2026", "il y a 225 jours");
        v("2026-05-12", "mardi 12 mai 2026", "il y a 225 jours");
        v("25.12.2026", "vendredi 25 décembre 2026", "dans 2 jours");
        v("23/12/2026", "mercredi 23 décembre 2026", "aujourd'hui");
        v("29/02/2028", "mardi 29 février 2028", "dans 433 jours");
        v("dans 45 jours", "samedi 6 février 2027", "dans 45 jours");
        v("il y a une semaine", "mercredi 16 décembre 2026", "il y a 7 jours");
        v("in 2 months", "mardi 23 février 2027", "dans 62 jours");
        v("1 day ago", "mardi 22 décembre 2026", "hier");
        // un seul des deux nombres peut être le mois
        v("12/25/2026", "vendredi 25 décembre 2026", "dans 2 jours");
        assert_eq!(eval("05/12/2026", AUJ, true).unwrap().0, "mardi 12 mai 2026");
    }

    #[test]
    fn ce_qui_n_est_pas_une_date() {
        for q in ["31/02/2026", "12/05", "0/0/2026", "12/05/26", "dans 45", "dans 3 km", "dans un verre", "1/2/3", "a/b/2026", "dans 99999999 ans", "dans", "12-", "2026-13-01"] {
            assert_eq!(e(q), None, "{q}");
        }
    }

    #[test]
    fn aller_et_retour_sur_quatre_siecles() {
        let debut = Jour { an: 1900, mois: 1, jour: 1 }.numero();
        for n in debut..debut + 146_097 {
            assert_eq!(Jour::depuis(n).numero(), n);
        }
        assert_eq!(Jour { an: 1970, mois: 1, jour: 1 }.numero(), 0);
        // fin de mois : pas de 31 février
        assert_eq!(Jour { an: 2027, mois: 1, jour: 31 }.plus_mois(1), Some(Jour { an: 2027, mois: 2, jour: 28 }));
        assert_eq!(Jour { an: 2028, mois: 2, jour: 29 }.plus_mois(-12), Some(Jour { an: 2027, mois: 2, jour: 28 }));
    }
}
