//! Mapa de registros Modbus de una muestra y su trama Modbus TCP (función 16, escribir varios
//! registros), en hexadecimal. Cada sensor ocupa `REGISTERS` registros desde `base`:
//!
//! | Registro | Contenido |
//! |---|---|
//! | base + 0, 1 | valor en float32 IEEE 754, big-endian (palabra alta primero) |
//! | base + 2 | estado NE 107: 0 OK, 1 F, 2 C, 3 S, 4 M |
//! | base + 3, 4 | secuencia, u32 big-endian |
//! | base + 5 | reservado (0) |

use brew_core::Ne107;

use crate::sample::Sample;

pub const REGISTERS: u16 = 6;

pub fn status_code(s: Ne107) -> u16 {
    match s {
        Ne107::Ok => 0,
        Ne107::Failure => 1,
        Ne107::FunctionCheck => 2,
        Ne107::OutOfSpecification => 3,
        Ne107::MaintenanceRequired => 4,
    }
}

pub fn registers(s: &Sample) -> [u16; REGISTERS as usize] {
    let v = (s.value as f32).to_bits();
    let seq = s.seq as u32;
    [
        (v >> 16) as u16,
        v as u16,
        status_code(s.status),
        (seq >> 16) as u16,
        seq as u16,
        0,
    ]
}

/// El valor de vuelta desde los dos primeros registros.
pub fn value_of(regs: &[u16]) -> Option<f32> {
    match regs {
        [hi, lo, ..] => Some(f32::from_bits((u32::from(*hi) << 16) | u32::from(*lo))),
        _ => None,
    }
}

/// Trama Modbus TCP: MBAP (transacción, protocolo 0, largo, unidad) y PDU de la función 16.
pub fn frame(transaction: u16, unit: u8, base: u16, regs: &[u16]) -> Vec<u8> {
    let count = regs.len() as u16;
    let bytes = (regs.len() * 2) as u8;
    let mut pdu = vec![0x10];
    pdu.extend(base.to_be_bytes());
    pdu.extend(count.to_be_bytes());
    pdu.push(bytes);
    for r in regs {
        pdu.extend(r.to_be_bytes());
    }
    let mut out = Vec::with_capacity(7 + pdu.len());
    out.extend(transaction.to_be_bytes());
    out.extend(0u16.to_be_bytes());
    out.extend((pdu.len() as u16 + 1).to_be_bytes());
    out.push(unit);
    out.extend(pdu);
    out
}

/// Bytes en hexadecimal separados por espacios: «00 01 00 00 …».
pub fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use brew_core::ElementId;

    #[test]
    fn float_is_big_endian_and_frame_has_mbap_and_fc16() {
        let s = Sample {
            sensor_id: ElementId::new("tt-101"),
            tag: "TT-101".into(),
            seq: 3,
            at: jiff::Timestamp::UNIX_EPOCH,
            value: 1.0,
            ucum: "Cel",
            status: Ne107::OutOfSpecification,
        };
        let r = registers(&s);
        assert_eq!(r, [0x3F80, 0x0000, 3, 0, 3, 0]);
        assert_eq!(value_of(&r), Some(1.0));
        let f = frame(7, 1, 100, &r);
        assert_eq!(
            hex(&f),
            "00 07 00 00 00 13 01 10 00 64 00 06 0C 3F 80 00 00 00 03 00 00 00 03 00 00"
        );
    }
}
