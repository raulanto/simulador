//! Giro y espejo de un equipo en el plano: de qué lado salen sus puertos y dónde caen. Sin
//! girar, las entradas van a la izquierda y las salidas a la derecha (el proceso corre de
//! izquierda a derecha); espejar las cambia de lado y cada cuarto de vuelta las lleva un lado
//! más en el sentido de las agujas del reloj (con el eje y hacia abajo, como el plano).

use serde::{Deserialize, Serialize};

use crate::equipment::Equipment;
use crate::units::{PositionMm, SizeMm};

/// Lado del marco del equipo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    Left,
    Top,
    Right,
    Bottom,
}

impl Side {
    /// Un cuarto de vuelta en el sentido de las agujas del reloj.
    fn turned(self) -> Self {
        match self {
            Self::Left => Self::Top,
            Self::Top => Self::Right,
            Self::Right => Self::Bottom,
            Self::Bottom => Self::Left,
        }
    }

    /// Lados arriba y abajo: la tubería sale en vertical.
    pub fn vertical(self) -> bool {
        matches!(self, Self::Top | Self::Bottom)
    }
}

/// Giros admitidos, en grados.
pub const ROTATIONS: [u16; 4] = [0, 90, 180, 270];

/// Lado donde están las salidas (`out`) o las entradas de un equipo con ese giro y espejo.
pub fn port_side(rotation: u16, mirrored: bool, out: bool) -> Side {
    let base = if out != mirrored {
        Side::Right
    } else {
        Side::Left
    };
    (0..(rotation / 90) % 4).fold(base, |s, _| s.turned())
}

/// Punto del puerto sobre su lado, a la fracción `t` del lado (0,5 es el centro), con el
/// equipo desplazado `(dx, dy)` mm (arrastre en curso).
pub fn port_point(e: &Equipment, out: bool, t: f64, (dx, dy): (f64, f64)) -> (PositionMm, Side) {
    let side = port_side(e.style.rotation, e.style.mirrored, out);
    let (x, y) = (e.position.x + dx, e.position.y + dy);
    let (w, h) = (e.size.width, e.size.height);
    let p = match side {
        Side::Left => PositionMm { x, y: y + h * t },
        Side::Right => PositionMm {
            x: x + w,
            y: y + h * t,
        },
        Side::Top => PositionMm { x: x + w * t, y },
        Side::Bottom => PositionMm {
            x: x + w * t,
            y: y + h,
        },
    };
    (p, side)
}

/// Giro de `quarters` cuartos de vuelta (negativo: al revés) y, si `mirror`, espejo: el
/// estilo nuevo y el marco, que cambia ancho por alto en un giro impar sin mover el centro.
pub fn turned(e: &Equipment, quarters: i32, mirror: bool) -> (super::Style, PositionMm, SizeMm) {
    let mut style = e.style.clone();
    style.rotation = ((i32::from(style.rotation) / 90 + quarters).rem_euclid(4) * 90) as u16;
    style.mirrored ^= mirror;
    let (mut at, mut size) = (e.position, e.size);
    if quarters.rem_euclid(2) == 1 {
        let (cx, cy) = (at.x + size.width / 2.0, at.y + size.height / 2.0);
        size = SizeMm {
            width: size.height,
            height: size.width,
        };
        at = PositionMm {
            x: cx - size.width / 2.0,
            y: cy - size.height / 2.0,
        };
    }
    (style, at, size)
}

/// Recorrido sin quiebres guardados entre dos puertos: un codo que respeta la dirección en
/// que sale cada uno (dos tramos rectos si salen en la misma dirección, uno en L si no).
pub fn elbow(a: PositionMm, sa: Side, b: PositionMm, sb: Side) -> Vec<PositionMm> {
    let mut out = vec![a];
    match (sa.vertical(), sb.vertical()) {
        (false, false) => {
            let mid = (a.x + b.x) / 2.0;
            out.push(PositionMm { x: mid, y: a.y });
            out.push(PositionMm { x: mid, y: b.y });
        }
        (true, true) => {
            let mid = (a.y + b.y) / 2.0;
            out.push(PositionMm { x: a.x, y: mid });
            out.push(PositionMm { x: b.x, y: mid });
        }
        (false, true) => out.push(PositionMm { x: b.x, y: a.y }),
        (true, false) => out.push(PositionMm { x: a.x, y: b.y }),
    }
    out.push(b);
    out.dedup_by(|p, q| (p.x - q.x).abs() < 1e-6 && (p.y - q.y).abs() < 1e-6);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ports_follow_rotation_and_mirror() {
        assert_eq!(port_side(0, false, true), Side::Right);
        assert_eq!(port_side(0, false, false), Side::Left);
        assert_eq!(port_side(90, false, true), Side::Bottom);
        assert_eq!(port_side(180, false, true), Side::Left);
        assert_eq!(port_side(270, false, true), Side::Top);
        assert_eq!(port_side(0, true, true), Side::Left);
        assert_eq!(port_side(90, true, false), Side::Bottom);
    }

    #[test]
    fn turning_swaps_the_frame_around_its_center() {
        let mut e = crate::test_support::project().equipment[0].clone();
        e.position = PositionMm { x: 0.0, y: 0.0 };
        e.size = SizeMm {
            width: 400.0,
            height: 200.0,
        };
        let (s, at, size) = turned(&e, 1, false);
        assert_eq!((s.rotation, s.mirrored), (90, false));
        assert_eq!(
            (at.x, at.y, size.width, size.height),
            (100.0, -100.0, 200.0, 400.0)
        );
        (e.style, e.size) = (s, size);
        let (s, _, size) = turned(&e, -1, true);
        assert_eq!((s.rotation, s.mirrored, size.width), (0, true, 400.0));
        let (s, _, _) = turned(&e, -2, false);
        assert_eq!(s.rotation, 270);
    }

    #[test]
    fn elbow_keeps_exit_direction() {
        let p = |x, y| PositionMm { x, y };
        let h = elbow(p(0.0, 0.0), Side::Right, p(1000.0, 500.0), Side::Left);
        assert_eq!(
            h,
            vec![
                p(0.0, 0.0),
                p(500.0, 0.0),
                p(500.0, 500.0),
                p(1000.0, 500.0)
            ]
        );
        let v = elbow(p(0.0, 0.0), Side::Bottom, p(1000.0, 500.0), Side::Top);
        assert_eq!(
            v,
            vec![
                p(0.0, 0.0),
                p(0.0, 250.0),
                p(1000.0, 250.0),
                p(1000.0, 500.0)
            ]
        );
        let l = elbow(p(0.0, 0.0), Side::Right, p(1000.0, 500.0), Side::Top);
        assert_eq!(l, vec![p(0.0, 0.0), p(1000.0, 0.0), p(1000.0, 500.0)]);
    }
}
