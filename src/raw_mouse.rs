//! Mouse raw (WM_INPUT no Windows) -> relatório UHID de mouse.
//! Acumula deltas relativos sem aceleração do Windows e emite
//! relatórios HID de 4 bytes [botões, dx, dy, wheel] com clamp i8,
//! fatiando delta grande em vários relatórios (sem perder movimento).

#[derive(Default, Clone, Copy, Debug)]
pub struct RawMouse {
    pub buttons: u8, // bit0 esq, bit1 dir, bit2 meio, bit3/4 laterais
    acc_x: i32,
    acc_y: i32,
    acc_wheel: i32,
}

impl RawMouse {
    pub fn new() -> Self { Self::default() }

    /// Delta relativo cru do WM_INPUT (sem curva de aceleração).
    pub fn add_delta(&mut self, dx: i32, dy: i32) {
        self.acc_x += dx;
        self.acc_y += dy;
    }
    pub fn add_wheel(&mut self, notches: i32) { self.acc_wheel += notches; }
    pub fn set_button(&mut self, bit: u8, down: bool) {
        if down { self.buttons |= 1 << bit; } else { self.buttons &= !(1 << bit); }
    }

    /// Drena o acumulado em relatórios HID [buttons, dx, dy, wheel].
    /// Delta >127 vira vários relatórios; soma sempre fecha exata.
    pub fn drain_reports(&mut self) -> Vec<[u8; 4]> {
        let mut out = Vec::new();
        loop {
            if self.acc_x == 0 && self.acc_y == 0 && self.acc_wheel == 0 {
                if out.is_empty() {
                    out.push([self.buttons, 0, 0, 0]); // clique sem mover
                }
                break;
            }
            let dx = self.acc_x.clamp(-127, 127);
            let dy = self.acc_y.clamp(-127, 127);
            let wh = self.acc_wheel.clamp(-127, 127);
            self.acc_x -= dx;
            self.acc_y -= dy;
            self.acc_wheel -= wh;
            out.push([self.buttons, dx as i8 as u8, dy as i8 as u8, wh as i8 as u8]);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn delta_pequeno_um_relatorio() {
        let mut m = RawMouse::new();
        m.add_delta(10, -5);
        assert_eq!(m.drain_reports(), vec![[0, 10, (-5i8) as u8, 0]]);
    }
    #[test]
    fn delta_grande_fatia_sem_perder() {
        let mut m = RawMouse::new();
        m.add_delta(300, -260);
        let r = m.drain_reports();
        let sx: i32 = r.iter().map(|x| x[1] as i8 as i32).sum();
        let sy: i32 = r.iter().map(|x| x[2] as i8 as i32).sum();
        assert_eq!((sx, sy), (300, -260));
        assert!(r.len() >= 3);
    }
    #[test]
    fn clique_sem_mover_gera_relatorio() {
        let mut m = RawMouse::new();
        m.set_button(0, true);
        assert_eq!(m.drain_reports(), vec![[1, 0, 0, 0]]);
    }
}
