//! Capa de transporte: lleva bytes ya formateados. En proceso (`Loopback`, el de la app) o a
//! un archivo JSONL o CSV (`FileSink`). Los de red (Modbus TCP, MQTT) implementarían este
//! mismo trait; no hay ninguno todavía, así que la app no abre puertos.

use std::io::Write;

use crate::error::IoError;

pub trait Transport {
    fn send(&mut self, payload: &[u8]) -> Result<(), IoError>;
}

/// Guarda lo enviado en memoria, para el receptor de la app y las pruebas.
#[derive(Debug, Clone, Default)]
pub struct Loopback {
    pub sent: Vec<Vec<u8>>,
}

impl Transport for Loopback {
    fn send(&mut self, payload: &[u8]) -> Result<(), IoError> {
        self.sent.push(payload.to_vec());
        Ok(())
    }
}

/// Una línea por mensaje en cualquier `Write` (un archivo `.jsonl` o `.csv`).
pub struct FileSink<W: Write> {
    pub out: W,
}

impl<W: Write> Transport for FileSink<W> {
    fn send(&mut self, payload: &[u8]) -> Result<(), IoError> {
        self.out
            .write_all(payload)
            .and_then(|_| self.out.write_all(b"\n"))
            .map_err(|e| IoError::Transport(e.to_string()))
    }
}
