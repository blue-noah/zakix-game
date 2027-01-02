//! Ogni numero del gioco (ADR 0006). Le lunghezze sono parti della taglia dell'arena, in 65 536-esimi; i
//! tempi sono passi, 60 al secondo; gli esponenti e i logaritmi sono in 256-esimi.

/// I numeri del gioco. Quelli di default sono in `docs/gioco.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rules {
    /// Quanto avanza l'inquilino in un passo: 0,62 taglie al secondo.
    pub tenant_speed: u16,
    /// Quanto avanza al massimo: 5 taglie al secondo.
    pub tenant_top_speed: u16,
    /// L'esponente dello zoom nella sua velocità: 0,25.
    pub speed_growth: u8,
    /// Quanto accelera a ogni mondo finito: log₂ di 1,1.
    pub world_growth: u8,
    /// Il suo raggio: 0,062.
    pub tenant_radius: u16,
    /// L'esponente dello zoom nel suo raggio: 0,1.
    pub radius_growth: u8,
    /// Il raggio massimo, in 256-esimi di quello del cerchio inscritto: 0,45.
    pub radius_room: u8,
    /// Quanto avanza la lama in un passo: 2,4 taglie al secondo.
    pub blade_speed: u16,
    /// Il taglio più corto ammesso: 0,13.
    pub shortest_cut: u16,
    /// Lo zoom che finisce un mondo: log₂ di 10.
    pub goal: i16,
    /// Entro quale distanza dalla lama c'è coraggio: 0,3.
    pub brave_reach: u16,
    /// Il coraggio massimo, in 256-esimi: 3. Il minimo è sempre 1.
    pub brave_most: u16,
    /// Oltre questo coraggio è ZAKUN!, in 256-esimi: 2,2.
    pub zakun: u16,
    /// Quanto dura una partita a tempo: 60 secondi.
    pub time: u16,
    /// Quanto tempo regala un mondo finito: 5 secondi.
    pub world_time: u16,
    /// Quanto tempo costa una lama spezzata: 5 secondi.
    pub broken_time: u16,
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            tenant_speed: 677,
            tenant_top_speed: 5_461,
            speed_growth: 64,
            world_growth: 35,
            tenant_radius: 4_063,
            radius_growth: 26,
            radius_room: 115,
            blade_speed: 2_621,
            shortest_cut: 8_520,
            goal: 850,
            brave_reach: 19_661,
            brave_most: 768,
            zakun: 563,
            time: 3_600,
            world_time: 300,
            broken_time: 300,
        }
    }
}

/// Perché delle regole non si possono giocare.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RulesError {
    /// L'inquilino starebbe fermo, o andrebbe più forte del suo massimo.
    TenantSpeed,
    /// L'inquilino non avrebbe un corpo, o in un passo scavalcherebbe la lama.
    TenantRadius,
    /// La lama non arriverebbe mai in fondo.
    BladeSpeed,
    /// Un mondo finirebbe prima di cominciare, o mai.
    Goal,
    /// Il coraggio non avrebbe una misura.
    Bravery,
    /// Una partita a tempo finirebbe prima di cominciare.
    Time,
    /// Non c'è nessun mondo in cui giocare.
    Worlds,
}

impl Rules {
    /// Lo zoom più grande che un mondo può chiedere: 64 volte.
    const DEEPEST_GOAL: i16 = 6 * 256;

    /// Il coraggio più alto con cui i punti di un taglio si contano ancora in 32 bit: 5 volte.
    const BRAVEST: u16 = 5 * 256;

    /// Controlla che le regole stiano insieme.
    ///
    /// # Errors
    ///
    /// La prima incoerenza trovata.
    pub fn check(&self) -> Result<(), RulesError> {
        let faults = [
            (self.tenant_speed == 0 || self.tenant_speed > self.tenant_top_speed, RulesError::TenantSpeed),
            (self.tenant_radius < self.tenant_top_speed / 2, RulesError::TenantRadius),
            (self.blade_speed == 0, RulesError::BladeSpeed),
            (self.goal <= 0 || self.goal > Self::DEEPEST_GOAL, RulesError::Goal),
            (self.brave_reach == 0 || !(256..=Self::BRAVEST).contains(&self.brave_most), RulesError::Bravery),
            (self.time == 0, RulesError::Time),
        ];
        faults.iter().find(|(wrong, _)| *wrong).map_or(Ok(()), |(_, fault)| Err(*fault))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_the_numbers_of_the_design_when_reading_the_default_rules_then_they_are_those() {
        let rules = Rules::default();
        let near = |found: u16, wanted: f64| (f64::from(found) - wanted).abs() <= 1.0;
        let whole = 65_536.0;

        assert!(
            near(rules.tenant_speed, 0.62 / 60.0 * whole) && near(rules.tenant_top_speed, 5.0 / 60.0 * whole)
        );
        assert!(near(rules.tenant_radius, 0.062 * whole) && near(rules.blade_speed, 2.4 / 60.0 * whole));
        assert!(near(rules.shortest_cut, 0.13 * whole) && near(rules.brave_reach, 0.3 * whole));
        assert!(near(rules.zakun, 2.2 * 256.0) && near(rules.goal.unsigned_abs(), 10_f64.log2() * 256.0));
        assert!(near(u16::from(rules.world_growth), 1.1_f64.log2() * 256.0));
        assert!(
            near(u16::from(rules.speed_growth), 0.25 * 256.0) && near(u16::from(rules.radius_growth), 25.6)
        );
        assert!(near(u16::from(rules.radius_room), 0.45 * 256.0));
        assert_eq!((rules.brave_most, rules.time), (3 * 256, 60 * 60));
        assert_eq!((rules.world_time, rules.broken_time), (5 * 60, 5 * 60));
    }

    #[test]
    fn given_rules_at_the_edge_when_checking_them_then_only_the_impossible_ones_are_refused() {
        let base = Rules::default();
        let cases = [
            (base, Ok(())),
            (Rules { tenant_speed: 0, ..base }, Err(RulesError::TenantSpeed)),
            (Rules { tenant_speed: base.tenant_top_speed, ..base }, Ok(())),
            (Rules { tenant_speed: base.tenant_top_speed + 1, ..base }, Err(RulesError::TenantSpeed)),
            (Rules { tenant_radius: 2_730, ..base }, Ok(())),
            (Rules { tenant_radius: 2_729, ..base }, Err(RulesError::TenantRadius)),
            (Rules { blade_speed: 0, ..base }, Err(RulesError::BladeSpeed)),
            (Rules { goal: 0, ..base }, Err(RulesError::Goal)),
            (Rules { goal: 1, ..base }, Ok(())),
            (Rules { goal: 1_536, ..base }, Ok(())),
            (Rules { goal: 1_537, ..base }, Err(RulesError::Goal)),
            (Rules { brave_reach: 0, ..base }, Err(RulesError::Bravery)),
            (Rules { brave_most: 256, ..base }, Ok(())),
            (Rules { brave_most: 255, ..base }, Err(RulesError::Bravery)),
            (Rules { brave_most: 1_280, ..base }, Ok(())),
            (Rules { brave_most: 1_281, ..base }, Err(RulesError::Bravery)),
            (Rules { time: 0, ..base }, Err(RulesError::Time)),
        ];

        for (rules, expected) in cases {
            assert_eq!(rules.check(), expected, "{rules:?}");
        }
    }
}
