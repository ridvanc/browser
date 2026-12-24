//! Hangi sekmelerin uyutulacağına karar verir. Tarayıcının RAM harcamasını asıl belirleyen yer.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TabState {
    pub id: u64,
    pub awake: bool,
    /// Ekranda görünen sekme
    pub active: bool,
    /// Uyutulursa kullanıcının işi kaybolur: yarım form, çalan ses, "uyanık tut"
    pub busy: bool,
    /// En son görüldüğü an (saniye)
    pub last_used: u64,
}

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// Aynı anda bellekte durabilecek sekme sayısı (görünen dahil)
    pub max_awake: usize,
    /// Bu kadar saniye bakılmayan sekme uyur; 0 = kapalı
    pub idle_secs: u64,
    /// Tarayıcının toplam bellek bütçesi; 0 = kapalı
    pub ram_mb: u64,
}

/// Uyutulacak sekmeler, en eskiden başlayarak.
/// Görünen, meşgul ya da zaten uyuyan sekme asla seçilmez.
pub fn choose(tabs: &[TabState], limits: Limits, now: u64, used_mb: u64) -> Vec<u64> {
    let mut candidates: Vec<TabState> = Vec::new();
    let mut awake = 0usize;
    for tab in tabs {
        if tab.awake {
            awake += 1;
            if !tab.active && !tab.busy {
                candidates.push(*tab);
            }
        }
    }
    candidates.sort_by_key(|tab| tab.last_used);

    let mut chosen = Vec::new();
    // Bütçe aşımında her turda bir sekme uyutulur: bir sonraki ölçüm yetip yetmediğini gösterir.
    let mut over_budget = limits.ram_mb > 0 && used_mb > limits.ram_mb;
    for tab in candidates {
        let idle = limits.idle_secs > 0 && now.saturating_sub(tab.last_used) >= limits.idle_secs;
        if idle || awake > limits.max_awake || over_budget {
            chosen.push(tab.id);
            awake -= 1;
            over_budget = false;
        }
    }
    chosen
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMITS: Limits = Limits { max_awake: 3, idle_secs: 300, ram_mb: 700 };

    fn tab(id: u64, last_used: u64) -> TabState {
        TabState { id, awake: true, active: false, busy: false, last_used }
    }

    #[test]
    fn keeps_recent_tabs() {
        assert!(choose(&[tab(1, 990), tab(2, 995), tab(3, 999)], LIMITS, 1000, 100).is_empty());
    }

    #[test]
    fn oldest_goes_first_over_count() {
        let tabs = [tab(1, 980), tab(2, 950), tab(3, 999), tab(4, 960), tab(5, 998)];
        assert_eq!(choose(&tabs, LIMITS, 1000, 100), vec![2, 4]);
    }

    #[test]
    fn idle_tabs_sleep() {
        assert_eq!(choose(&[tab(1, 700), tab(2, 701)], LIMITS, 1000, 100), vec![1]);
        let off = Limits { idle_secs: 0, ..LIMITS };
        assert!(choose(&[tab(1, 0)], off, 1000, 100).is_empty());
    }

    #[test]
    fn one_per_round_over_budget() {
        assert_eq!(choose(&[tab(1, 990), tab(2, 980)], LIMITS, 1000, 900), vec![2]);
        let off = Limits { ram_mb: 0, ..LIMITS };
        assert!(choose(&[tab(1, 990)], off, 1000, 9000).is_empty());
    }

    #[test]
    fn never_touches_active_busy_or_sleeping() {
        let active = TabState { active: true, ..tab(1, 0) };
        let busy = TabState { busy: true, ..tab(2, 0) };
        let asleep = TabState { awake: false, ..tab(3, 0) };
        let limits = Limits { max_awake: 0, idle_secs: 1, ram_mb: 1 };
        assert!(choose(&[active, busy, asleep], limits, 9999, 9999).is_empty());
    }
}
