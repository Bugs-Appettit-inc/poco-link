//! Frame pacing "latest-frame-wins": nunca enfileira frame velho.
//! Se o decode/atraso acumula, descarta o frame vencido e mostra o
//! mais novo — é o que corta latência percebida em jogo/desktop.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameMeta {
    pub seq: u64,
    pub pts_us: u64,      // timestamp de apresentação (relógio do stream)
    pub arrived_us: u64,  // quando chegou no cliente
}

#[derive(Default, Debug, Clone, Copy)]
pub struct PacingStats {
    pub received: u64,
    pub presented: u64,
    pub dropped_stale: u64,
    pub dropped_replaced: u64,
    pub max_age_us: u64,
}

/// Caixa de 1 frame: `push` substitui o pendente (contando descarte),
/// `take_for_present` só entrega se a idade <= orçamento; senão descarta.
pub struct Pacer {
    pending: Option<FrameMeta>,
    budget_us: u64,
    pub stats: PacingStats,
}

impl Pacer {
    pub fn new(budget_us: u64) -> Self {
        Self { pending: None, budget_us, stats: PacingStats::default() }
    }
    /// Orçamento padrão: 1,5 frame a 120 Hz ≈ 12,5 ms; a 60 Hz ≈ 25 ms.
    pub fn for_fps(fps: u32) -> Self {
        let frame_us = 1_000_000u64 / fps.max(1) as u64;
        Self::new(frame_us * 3 / 2)
    }
    pub fn push(&mut self, f: FrameMeta) {
        self.stats.received += 1;
        if self.pending.replace(f).is_some() {
            self.stats.dropped_replaced += 1;
        }
    }
    pub fn take_for_present(&mut self, now_us: u64) -> Option<FrameMeta> {
        let f = self.pending.take()?;
        let age = now_us.saturating_sub(f.arrived_us);
        self.stats.max_age_us = self.stats.max_age_us.max(age);
        if age > self.budget_us {
            self.stats.dropped_stale += 1;
            return None;
        }
        self.stats.presented += 1;
        Some(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn f(seq: u64, arrived: u64) -> FrameMeta {
        FrameMeta { seq, pts_us: arrived, arrived_us: arrived }
    }
    #[test]
    fn mostra_frame_novo() {
        let mut p = Pacer::for_fps(120);
        p.push(f(1, 0));
        assert_eq!(p.take_for_present(4_000).unwrap().seq, 1);
        assert_eq!(p.stats.presented, 1);
    }
    #[test]
    fn descarta_frame_velho_em_vez_de_enfileirar() {
        let mut p = Pacer::for_fps(120); // orçamento 12,5 ms
        p.push(f(1, 0));
        assert!(p.take_for_present(30_000).is_none());
        assert_eq!(p.stats.dropped_stale, 1);
    }
    #[test]
    fn frame_novo_substitui_pendente() {
        let mut p = Pacer::for_fps(60);
        p.push(f(1, 0));
        p.push(f(2, 8_000));
        assert_eq!(p.take_for_present(9_000).unwrap().seq, 2);
        assert_eq!(p.stats.dropped_replaced, 1);
    }
}
