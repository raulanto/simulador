//! Exportar una corrida a CSV: lecturas, eventos y estadísticas, separados por coma con
//! comillas donde haga falta.

use crate::error::DbError;
use crate::workspace::Workspace;

fn cell(s: &str) -> String {
    if s.contains([',', '"', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

impl Workspace {
    pub fn samples_csv(&self, run_id: &str) -> Result<String, DbError> {
        let mut q = self.conn.prepare(
            "SELECT tag, t_s, ts_ms, value, quality FROM samples WHERE run_id = ?1 ORDER BY t_s, tag",
        )?;
        let mut out = String::from("tag,t_s,ts_ms,valor,calidad\n");
        let rows = q.query_map([run_id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, f64>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, Option<f64>>(3)?,
                r.get::<_, String>(4)?,
            ))
        })?;
        for row in rows {
            let (tag, t, ts, v, q) = row?;
            let v = v.map_or(String::new(), |v| v.to_string());
            out.push_str(&format!("{},{t},{ts},{v},{q}\n", cell(&tag)));
        }
        Ok(out)
    }

    pub fn events_csv(&self, run_id: &str) -> Result<String, DbError> {
        let mut out = String::from("seq,t_s,ts_ms,origen,severidad,alarma,mensaje\n");
        for e in self.run_events(run_id)? {
            out.push_str(&format!(
                "{},{},{},{},{},{},{}\n",
                e.seq,
                e.t_s,
                e.ts_ms,
                cell(&e.source),
                e.severity,
                if e.alarm { "sí" } else { "no" },
                cell(&e.message)
            ));
        }
        Ok(out)
    }

    pub fn report_csv(&self, run_id: &str) -> Result<String, DbError> {
        let mut out = String::from("categoria,sujeto,medida,clave,valor,unidad\n");
        let Some(run) = self.run(run_id)? else {
            return Ok(out);
        };
        for l in &run.report {
            out.push_str(&format!(
                "{},{},{},{},{},{}\n",
                cell(&l.category),
                cell(&l.subject),
                cell(&l.metric),
                cell(&l.key),
                l.value,
                cell(&l.unit)
            ));
        }
        for (label, v) in &run.values {
            let v = v.map_or(String::new(), |v| v.to_string());
            out.push_str(&format!("Experimento,{},valor,,{v},\n", cell(label)));
        }
        Ok(out)
    }
}
