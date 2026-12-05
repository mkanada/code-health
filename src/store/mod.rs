//! Histórico em SQLite: `.code-health/health.db` (P08).
//!
//! `Store::open(root)` cria o banco, aplica as migrações por `PRAGMA
//! user_version` e liga WAL + `busy_timeout` de 5 s. Todas as tabelas da
//! especificação nascem já aqui (as de unidades e clusters ficam vazias
//! até o P10/P13).
//!
//! Cada tool abre o seu próprio `Store` (operações curtas; o WAL evita
//! `database is locked` entre duas conexões).

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, OptionalExtension, params};

use crate::root::Root;

/// Versão do esquema; `Store::open` migra até aqui.
const VERSAO_ESQUEMA: u32 = 2;

/// Um registro de `snapshots`.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub id: i64,
    pub ts: String,
    pub commit_sha: Option<String>,
    pub branch: Option<String>,
    pub label: Option<String>,
    pub dirty: bool,
}

/// Um ponto da série de `trend`: snapshot + valor da métrica.
#[derive(Debug, Clone, PartialEq)]
pub struct Ponto {
    pub id: i64,
    pub ts: String,
    pub commit_sha: Option<String>,
    pub valor: f64,
}

/// Histórico do repositório; abra um por operação e descarte.
pub struct Store {
    conn: Connection,
}

impl Store {
    /// Abre (criando) `<raiz>/.code-health/health.db` e migra o esquema.
    pub fn open(root: &Root) -> anyhow::Result<Self> {
        let caminho = root.data_dir()?.join("health.db");
        let conn = Connection::open(&caminho)?;
        conn.busy_timeout(Duration::from_secs(5))?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        let mut loja = Self { conn };
        loja.migrar()?;
        Ok(loja)
    }

    /// `PRAGMA user_version` atual (1 depois de `open`).
    pub fn user_version(&self) -> anyhow::Result<u32> {
        Ok(self
            .conn
            .query_row("PRAGMA user_version", [], |l| l.get::<_, u32>(0))?)
    }

    fn migrar(&mut self) -> anyhow::Result<()> {
        let versao: u32 = self
            .conn
            .query_row("PRAGMA user_version", [], |l| l.get(0))?;
        if versao < 1 {
            self.conn.execute_batch(
                "CREATE TABLE IF NOT EXISTS snapshots (id INTEGER PRIMARY KEY, ts TEXT NOT NULL, commit_sha TEXT, branch TEXT, label TEXT, dirty INTEGER NOT NULL);
                 CREATE TABLE IF NOT EXISTS metrics (snapshot_id INTEGER NOT NULL REFERENCES snapshots(id), scope TEXT NOT NULL, scope_name TEXT NOT NULL, key TEXT NOT NULL, value REAL NOT NULL,
                   PRIMARY KEY (snapshot_id, scope, scope_name, key));
                 CREATE TABLE IF NOT EXISTS units (hash TEXT NOT NULL, lang TEXT NOT NULL, path TEXT NOT NULL, name TEXT, kind TEXT NOT NULL, start_line INTEGER, end_line INTEGER, loc INTEGER, ast_nodes INTEGER,
                   signature TEXT, normalized TEXT NOT NULL DEFAULT '', parent INTEGER, excluded INTEGER NOT NULL DEFAULT 0, is_test INTEGER NOT NULL DEFAULT 0, PRIMARY KEY (hash, path, start_line));
                 CREATE TABLE IF NOT EXISTS embeddings (hash TEXT NOT NULL, model TEXT NOT NULL, dim INTEGER NOT NULL, vector BLOB NOT NULL, PRIMARY KEY (hash, model));
                 CREATE TABLE IF NOT EXISTS clusters (id INTEGER PRIMARY KEY, snapshot_id INTEGER, members_key TEXT NOT NULL, similarity REAL, status TEXT NOT NULL DEFAULT 'aberto', reason TEXT, created TEXT);
                 CREATE TABLE IF NOT EXISTS cluster_members (cluster_id INTEGER NOT NULL REFERENCES clusters(id), unit_hash TEXT NOT NULL, path TEXT NOT NULL, start_line INTEGER);
                 CREATE TABLE IF NOT EXISTS file_hashes (path TEXT PRIMARY KEY, hash TEXT NOT NULL, mtime INTEGER, size INTEGER);",
            )?;
            self.conn
                .pragma_update(None, "user_version", VERSAO_ESQUEMA)?;
            return Ok(());
        }
        // v1 → v2 (P10): normalização e marcas das unidades.
        if versao < 2 {
            self.conn.execute_batch(
                "ALTER TABLE units ADD COLUMN normalized TEXT NOT NULL DEFAULT '';
                 ALTER TABLE units ADD COLUMN parent INTEGER;
                 ALTER TABLE units ADD COLUMN excluded INTEGER NOT NULL DEFAULT 0;
                 ALTER TABLE units ADD COLUMN is_test INTEGER NOT NULL DEFAULT 0;",
            )?;
            self.conn
                .pragma_update(None, "user_version", VERSAO_ESQUEMA)?;
        }
        Ok(())
    }

    /// O snapshot mais recente (id maior), se houver.
    pub fn ultimo_snapshot(&self) -> anyhow::Result<Option<Snapshot>> {
        Ok(self
            .conn
            .query_row(
                "SELECT id, ts, commit_sha, branch, label, dirty FROM snapshots ORDER BY id DESC LIMIT 1",
                [],
                ler_snapshot,
            )
            .optional()?)
    }

    /// Snapshots do mais recente ao mais antigo (para achar o anterior ao
    /// HEAD); `limite` 0 = todos.
    pub fn snapshots_recentes(&self, limite: usize) -> anyhow::Result<Vec<Snapshot>> {
        let sql = if limite == 0 {
            "SELECT id, ts, commit_sha, branch, label, dirty FROM snapshots ORDER BY id DESC"
                .to_string()
        } else {
            format!(
                "SELECT id, ts, commit_sha, branch, label, dirty FROM snapshots ORDER BY id DESC LIMIT {limite}"
            )
        };
        let mut stmt = self.conn.prepare(&sql)?;
        let lista = stmt
            .query_map([], ler_snapshot)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(lista)
    }

    /// Grava o snapshot + métricas numa transação; devolve o id.
    pub fn gravar_snapshot(
        &mut self,
        ts: &str,
        commit_sha: Option<&str>,
        branch: Option<&str>,
        label: Option<&str>,
        dirty: bool,
        metricas: &[Metrica],
    ) -> anyhow::Result<i64> {
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO snapshots (ts, commit_sha, branch, label, dirty) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![ts, commit_sha, branch, label, i64::from(dirty)],
        )?;
        let id = tx.last_insert_rowid();
        {
            let mut stmt = tx.prepare(
                "INSERT INTO metrics (snapshot_id, scope, scope_name, key, value) VALUES (?1, ?2, ?3, ?4, ?5)",
            )?;
            for m in metricas {
                stmt.execute(params![id, m.scope, m.scope_name, m.key, m.value])?;
            }
        }
        tx.commit()?;
        Ok(id)
    }

    /// Série da métrica nos últimos `last_n` snapshots (do mais antigo ao    /// mais recente, para o texto sair em ordem).
    pub fn serie(
        &self,
        metrica: &str,
        scope: &str,
        scope_name: &str,
        last_n: usize,
    ) -> anyhow::Result<Vec<Ponto>> {
        let mut stmt = self.conn.prepare(
            "SELECT s.id, s.ts, s.commit_sha, m.value FROM metrics m JOIN snapshots s ON s.id = m.snapshot_id
             WHERE m.scope = ?1 AND m.scope_name = ?2 AND m.key = ?3 ORDER BY s.id DESC LIMIT ?4",
        )?;
        let mut pontos = stmt
            .query_map(params![scope, scope_name, metrica, last_n as i64], |l| {
                Ok(Ponto {
                    id: l.get(0)?,
                    ts: l.get(1)?,
                    commit_sha: l.get(2)?,
                    valor: l.get(3)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        pontos.reverse();
        Ok(pontos)
    }

    /// Todas as métricas de um snapshot: `(scope, scope_name, key) → value`.
    pub fn metricas_do_snapshot(
        &self,
        snapshot_id: i64,
    ) -> anyhow::Result<std::collections::HashMap<(String, String, String), f64>> {
        let mut stmt = self
            .conn
            .prepare("SELECT scope, scope_name, key, value FROM metrics WHERE snapshot_id = ?1")?;
        let mapa = stmt
            .query_map(params![snapshot_id], |l| {
                let scope: String = l.get(0)?;
                let nome: String = l.get(1)?;
                let key: String = l.get(2)?;
                let value: f64 = l.get(3)?;
                Ok(((scope, nome, key), value))
            })?
            .collect::<Result<_, _>>()?;
        Ok(mapa)
    }

    /// Chaves de métrica que existem (para a mensagem de métrica
    /// desconhecida); com `scope`, só as dele.
    pub fn chaves(&self, scope: Option<&str>) -> anyhow::Result<Vec<String>> {
        let mut stmt = match scope {
            Some(_) => self
                .conn
                .prepare("SELECT DISTINCT key FROM metrics WHERE scope = ?1 ORDER BY key")?,
            None => self
                .conn
                .prepare("SELECT DISTINCT key FROM metrics ORDER BY key")?,
        };
        let lista = match scope {
            Some(s) => stmt
                .query_map(params![s], |l| l.get(0))?
                .collect::<Result<Vec<String>, _>>()?,
            None => stmt
                .query_map([], |l| l.get(0))?
                .collect::<Result<Vec<String>, _>>()?,
        };
        Ok(lista)
    }

    /// `file_hashes`: `path → hash` (para o incremental do P10).
    pub fn hashes_arquivos(&self) -> anyhow::Result<std::collections::HashMap<String, String>> {
        let mut stmt = self.conn.prepare("SELECT path, hash FROM file_hashes")?;
        let mapa = stmt
            .query_map([], |l| {
                let path: String = l.get(0)?;
                let hash: String = l.get(1)?;
                Ok((path, hash))
            })?
            .collect::<Result<_, _>>()?;
        Ok(mapa)
    }

    /// Troca as unidades dos arquivos mudados e apaga as dos sumidos, tudo
    /// numa transação só (o `refresh_units` do P10 chama uma vez por rodada).
    pub fn gravar_unidades(
        &mut self,
        trocas: &[TrocaUnidades],
        removidos: &[String],
    ) -> anyhow::Result<()> {
        let tx = self.conn.transaction()?;
        {
            let mut apaga_units = tx.prepare("DELETE FROM units WHERE path = ?1")?;
            let mut apaga_hash = tx.prepare("DELETE FROM file_hashes WHERE path = ?1")?;
            let mut poe_hash =
                tx.prepare("INSERT OR REPLACE INTO file_hashes (path, hash, mtime, size) VALUES (?1, ?2, ?3, ?4)")?;
            let mut poe_unit = tx.prepare(
                "INSERT OR REPLACE INTO units (hash, lang, path, name, kind, start_line, end_line, loc, ast_nodes, signature, normalized, parent, excluded, is_test)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            )?;
            for t in trocas {
                apaga_units.execute(params![t.path])?;
                for u in &t.unidades {
                    poe_unit.execute(params![
                        u.hash,
                        u.lang,
                        u.path,
                        u.name,
                        u.kind,
                        u.start_line,
                        u.end_line,
                        u.loc,
                        u.ast_nodes,
                        u.signature,
                        u.normalized,
                        u.parent,
                        i64::from(u.excluded),
                        i64::from(u.is_test),
                    ])?;
                }
                poe_hash.execute(params![t.path, t.hash, t.mtime, t.size])?;
            }
            for p in removidos {
                apaga_units.execute(params![p])?;
                apaga_hash.execute(params![p])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Funções e métodos (`kind` function/method), em ordem de gravação
    /// (`rowid`: a mesma da extração, onde o `parent` é índice).
    pub fn funcoes(&self) -> anyhow::Result<Vec<UnidadeGravada>> {
        let mut stmt = self.conn.prepare(
            "SELECT hash, lang, path, name, kind, start_line, end_line, loc, ast_nodes, signature, normalized, parent, excluded, is_test
             FROM units WHERE kind IN ('function', 'method') ORDER BY rowid",
        )?;
        let lista = stmt
            .query_map([], ler_unidade)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(lista)
    }

    /// Total de linhas em `units`.
    pub fn contar_unidades(&self) -> anyhow::Result<usize> {
        let n: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM units", [], |l| l.get(0))?;
        Ok(n as usize)
    }

    /// Hashes que já têm vetor para este modelo (o cache do P11).
    pub fn vetores_presentes(
        &self,
        model: &str,
    ) -> anyhow::Result<std::collections::HashSet<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT hash FROM embeddings WHERE model = ?1")?;
        let lista = stmt
            .query_map(rusqlite::params![model], |l| l.get(0))?
            .collect::<Result<_, _>>()?;
        Ok(lista)
    }

    /// Grava um lote de vetores (`f32` little-endian) numa transação só.
    pub fn gravar_vetores(
        &mut self,
        model: &str,
        vetores: &[(&str, &[f32])],
    ) -> anyhow::Result<()> {
        let tx = self.conn.transaction()?;
        {
            let mut stmt = tx.prepare(
                "INSERT OR REPLACE INTO embeddings (hash, model, dim, vector) VALUES (?1, ?2, ?3, ?4)",
            )?;
            for (hash, v) in vetores {
                let mut bytes = Vec::with_capacity(v.len() * 4);
                for x in *v {
                    bytes.extend_from_slice(&x.to_le_bytes());
                }
                stmt.execute(rusqlite::params![hash, model, v.len() as i64, bytes])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Um vetor do cache (`dim` + `f32` decodificados), se existir.
    pub fn vetor(&self, hash: &str, model: &str) -> anyhow::Result<Option<(i64, Vec<f32>)>> {
        let linha: Option<(i64, Vec<u8>)> = self
            .conn
            .query_row(
                "SELECT dim, vector FROM embeddings WHERE hash = ?1 AND model = ?2",
                rusqlite::params![hash, model],
                |l| Ok((l.get(0)?, l.get(1)?)),
            )
            .optional()?;
        Ok(linha.map(|(dim, bytes)| {
            let (inteiros, resto) = bytes.as_chunks::<4>();
            debug_assert!(resto.is_empty(), "BLOB de vetor quebrado");
            let nums = inteiros.iter().map(|c| f32::from_le_bytes(*c)).collect();
            (dim, nums)
        }))
    }

    /// Todos os vetores de um modelo (`hash → vetor`), para o
    /// todos-contra-todos do P12/P13 (a `dim` fica implícita; pares com
    /// dims diferentes são pulados pelo chamador).
    pub fn vetores_modelo(
        &self,
        model: &str,
    ) -> anyhow::Result<std::collections::HashMap<String, Vec<f32>>> {
        let mut stmt = self
            .conn
            .prepare("SELECT hash, vector FROM embeddings WHERE model = ?1")?;
        let linhas = stmt.query_map(rusqlite::params![model], |l| {
            let hash: String = l.get(0)?;
            let bytes: Vec<u8> = l.get(1)?;
            Ok((hash, bytes))
        })?;
        let mut mapa = std::collections::HashMap::new();
        for linha in linhas {
            let (hash, bytes) = linha?;
            let (inteiros, resto) = bytes.as_chunks::<4>();
            debug_assert!(resto.is_empty(), "BLOB de vetor quebrado");
            let nums = inteiros.iter().map(|c| f32::from_le_bytes(*c)).collect();
            mapa.insert(hash, nums);
        }
        Ok(mapa)
    }

    /// Por `(modelo, dim)`: quantos vetores e quantos bytes de BLOB.
    pub fn resumo_vetores(&self) -> anyhow::Result<Vec<ResumoVetores>> {
        let mut stmt = self.conn.prepare(
            "SELECT model, dim, COUNT(*), COALESCE(SUM(LENGTH(vector)), 0) FROM embeddings GROUP BY model, dim ORDER BY model, dim",
        )?;
        let lista = stmt
            .query_map([], |l| {
                Ok(ResumoVetores {
                    model: l.get(0)?,
                    dim: l.get(1)?,
                    vetores: l.get(2)?,
                    bytes: l.get(3)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(lista)
    }

    /// Tamanho do `health.db` em bytes (`page_count × page_size`).
    pub fn tamanho_banco(&self) -> anyhow::Result<u64> {
        let paginas: i64 = self.conn.query_row("PRAGMA page_count", [], |l| l.get(0))?;
        let pagina: i64 = self.conn.query_row("PRAGMA page_size", [], |l| l.get(0))?;
        Ok(paginas as u64 * pagina as u64)
    }
}

/// Uma linha do `resumo_vetores`: um `(modelo, dim)` do cache.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumoVetores {
    pub model: String,
    pub dim: i64,
    pub vetores: i64,
    pub bytes: i64,
}

fn ler_unidade(l: &rusqlite::Row<'_>) -> rusqlite::Result<UnidadeGravada> {
    Ok(UnidadeGravada {
        hash: l.get(0)?,
        lang: l.get(1)?,
        path: l.get(2)?,
        name: l.get(3)?,
        kind: l.get(4)?,
        start_line: l.get(5)?,
        end_line: l.get(6)?,
        loc: l.get(7)?,
        ast_nodes: l.get(8)?,
        signature: l.get(9)?,
        normalized: l.get(10)?,
        parent: l.get(11)?,
        excluded: l.get::<_, i64>(12)? != 0,
        is_test: l.get::<_, i64>(13)? != 0,
    })
}

/// Arquivo com as unidades novas (uma entrada por arquivo mudado).
pub struct TrocaUnidades {
    pub path: String,
    pub hash: String,
    pub mtime: i64,
    pub size: i64,
    pub unidades: Vec<UnidadeGravada>,
}

/// Uma linha de `units` (P10 grava; P11 lê o `normalized`).
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct UnidadeGravada {
    pub hash: String,
    pub lang: String,
    pub path: String,
    pub name: Option<String>,
    pub kind: String,
    pub start_line: i64,
    pub end_line: i64,
    pub loc: i64,
    pub ast_nodes: i64,
    pub signature: Option<String>,
    pub normalized: String,
    pub parent: Option<i64>,
    pub excluded: bool,
    pub is_test: bool,
}

fn ler_snapshot(l: &rusqlite::Row<'_>) -> rusqlite::Result<Snapshot> {
    Ok(Snapshot {
        id: l.get(0)?,
        ts: l.get(1)?,
        commit_sha: l.get(2)?,
        branch: l.get(3)?,
        label: l.get(4)?,
        dirty: l.get::<_, i64>(5)? != 0,
    })
}

/// Uma linha de `metrics`: `(scope, scope_name, key, value)`.
#[derive(Debug, Clone, PartialEq)]
pub struct Metrica {
    pub scope: String,
    pub scope_name: String,
    pub key: String,
    pub value: f64,
}

impl Metrica {
    pub fn nova(scope: &str, scope_name: &str, key: &str, value: f64) -> Self {
        Self {
            scope: scope.to_string(),
            scope_name: scope_name.to_string(),
            key: key.to_string(),
            value,
        }
    }
}

/// Agora em RFC3339 UTC (`2026-12-05T01:23:45+00:00`) + epoch em segundos.
pub fn agora() -> (String, u64) {
    let epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_secs();
    (rfc3339(epoch), epoch)
}

/// `epoch` (UTC) em RFC3339, sem dependência externa (algoritmo dias→civil).
pub fn rfc3339(epoch: u64) -> String {
    let (ano, mes, dia) = civil_da_epoch(epoch / 86_400);
    let resto = epoch % 86_400;
    format!(
        "{ano:04}-{mes:02}-{dia:02}T{:02}:{:02}:{:02}+00:00",
        resto / 3_600,
        resto % 3_600 / 60,
        resto % 60,
    )
}

/// Dias desde 1970-01-01 → `(ano, mês, dia)` (algoritmo de Howard Hinnant).
fn civil_da_epoch(dias: u64) -> (i64, u64, u64) {
    let z = dias as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m as u64, d as u64)
}

/// `2026-12-05T01:23:45+00:00` → epoch (inverso do `rfc3339`; `None` se o
/// formato não é o que o `agora` gera).
pub fn parse_ts(ts: &str) -> Option<u64> {
    let (data, hora) = ts.split_once('T')?;
    let hora = hora.strip_suffix("+00:00")?;
    let mut d = data.split('-');
    let (ano, mes, dia): (i64, i64, i64) = (
        d.next()?.parse().ok()?,
        d.next()?.parse().ok()?,
        d.next()?.parse().ok()?,
    );
    let mut h = hora.split(':');
    let (hh, mm, ss): (u64, u64, u64) = (
        h.next()?.parse().ok()?,
        h.next()?.parse().ok()?,
        h.next()?.parse().ok()?,
    );
    if d.next().is_some() || h.next().is_some() {
        return None;
    }
    let y = if mes <= 2 { ano - 1 } else { ano };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = (mes + 9) % 12;
    let doy = (153 * mp + 2) / 5 + dia - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let dias = era * 146_097 + doe - 719_468;
    if dias < 0 {
        return None;
    }
    Some(dias as u64 * 86_400 + hh * 3_600 + mm * 60 + ss)
}

/// `há 3 dias` / `há 2 h` / `há 5 min` a partir de dois epochs.
pub fn idade_humana_entre(agora_epoch: u64, entao_epoch: u64) -> String {
    let delta = agora_epoch.saturating_sub(entao_epoch);
    if delta < 60 {
        "agora".to_string()
    } else if delta < 3_600 {
        let min = delta / 60;
        if min == 1 {
            "há 1 min".to_string()
        } else {
            format!("há {min} min")
        }
    } else if delta < 86_400 {
        let h = delta / 3_600;
        if h == 1 {
            "há 1 h".to_string()
        } else {
            format!("há {h} h")
        }
    } else {
        let d = delta / 86_400;
        if d == 1 {
            "há 1 dia".to_string()
        } else {
            format!("há {d} dias")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raiz_tmp() -> (tempfile::TempDir, Root) {
        let tmp = tempfile::tempdir().unwrap();
        let root = Root::new(tmp.path());
        (tmp, root)
    }

    #[test]
    fn migracao_idempotente_e_versao() {
        let (_tmp, root) = raiz_tmp();
        let loja = Store::open(&root).unwrap();
        assert_eq!(loja.user_version().unwrap(), VERSAO_ESQUEMA);
        drop(loja);
        // Abrir de novo não falha nem migra de novo.
        let loja2 = Store::open(&root).unwrap();
        assert_eq!(loja2.user_version().unwrap(), VERSAO_ESQUEMA);
    }

    /// Duas conexões fazem operações curtas sem `database is locked`.
    #[test]
    fn duas_conexoes_sem_lock() {
        let (_tmp, root) = raiz_tmp();
        let mut a = Store::open(&root).unwrap();
        let b = Store::open(&root).unwrap();
        let (ts, _) = agora();
        let id = a
            .gravar_snapshot(
                &ts,
                Some("abc"),
                Some("main"),
                None,
                false,
                &[Metrica::nova("repo", ".", "code", 10.0)],
            )
            .unwrap();
        assert_eq!(id, 1);
        // A outra conexão lê na hora, sem lock.
        let ultimo = b.ultimo_snapshot().unwrap().expect("snapshot");
        assert_eq!(ultimo.id, 1);
        assert_eq!(ultimo.commit_sha.as_deref(), Some("abc"));
        let serie = b.serie("code", "repo", ".", 10).unwrap();
        assert_eq!(serie.len(), 1);
        assert_eq!(serie[0].valor, 10.0);
    }

    #[test]
    fn serie_em_ordem_e_chaves() {
        let (_tmp, root) = raiz_tmp();
        let mut loja = Store::open(&root).unwrap();
        for (i, v) in [100.0, 110.0, 121.0].into_iter().enumerate() {
            let (ts, _) = agora();
            loja.gravar_snapshot(
                &ts,
                Some(&format!("sha{i}")),
                Some("main"),
                None,
                false,
                &[Metrica::nova("repo", ".", "code", v)],
            )
            .unwrap();
        }
        let serie = loja.serie("code", "repo", ".", 2).unwrap();
        assert_eq!(serie.len(), 2);
        assert_eq!(serie[0].valor, 110.0);
        assert_eq!(serie[1].valor, 121.0);
        assert_eq!(serie[0].id + 1, serie[1].id);
        // Métrica que não existe volta vazia; `chaves` lista a que existe.
        assert!(loja.serie("x", "repo", ".", 10).unwrap().is_empty());
        assert_eq!(loja.chaves(Some("repo")).unwrap(), vec!["code".to_string()]);
    }

    #[test]
    fn vetores_ida_e_volta() {
        let (_tmp, root) = raiz_tmp();
        let mut loja = Store::open(&root).unwrap();
        assert!(loja.vetores_presentes("m").unwrap().is_empty());
        assert!(loja.resumo_vetores().unwrap().is_empty());
        loja.gravar_vetores("m", &[("h1", &[0.6, 0.8]), ("h2", &[1.0, 0.0, 0.0])])
            .unwrap();
        let (dim, v) = loja.vetor("h1", "m").unwrap().expect("h1");
        assert_eq!(dim, 2);
        assert_eq!(v, vec![0.6, 0.8]);
        assert!(loja.vetor("h1", "outro").unwrap().is_none());
        let mut presentes = loja.vetores_presentes("m").unwrap();
        assert_eq!(presentes.len(), 2);
        presentes.remove("h1");
        assert_eq!(presentes.into_iter().collect::<Vec<_>>(), vec!["h2"]);
        let resumo = loja.resumo_vetores().unwrap();
        assert_eq!(resumo.len(), 2); // dims diferentes: uma linha por (modelo, dim)
        assert!(loja.tamanho_banco().unwrap() > 0);
    }

    #[test]
    fn rfc3339_ida_e_volta() {
        for epoch in [0, 1_767_830_400, 1_796_918_400] {
            let ts = rfc3339(epoch);
            assert_eq!(parse_ts(&ts), Some(epoch), "{ts}");
        }
        assert_eq!(rfc3339(1_767_830_400), "2026-01-08T00:00:00+00:00");
        assert!(parse_ts("nada").is_none());
    }

    #[test]
    fn idade_humana() {
        assert_eq!(idade_humana_entre(100, 100), "agora");
        assert_eq!(idade_humana_entre(200, 100), "há 1 min");
        assert_eq!(idade_humana_entre(600, 100), "há 8 min");
        assert_eq!(idade_humana_entre(7_300, 100), "há 2 h");
        assert_eq!(idade_humana_entre(90_000, 100), "há 1 dia");
        assert_eq!(idade_humana_entre(300_000, 100), "há 3 dias");
    }
}
