use std::collections::HashMap;
use rusqlite::Connection;
use crate::{database, embedding};
use crate::embedding::Embedder;

pub struct SemanticIndex {
    embedder: Embedder,
    db: Connection,
    map: HashMap<i64, String>,
    i: i64,
}

impl SemanticIndex {
    pub fn new() -> anyhow::Result<Self> {
        let embedder = embedding::load_embedder()?;
        let db = database::init_db()?;
        let index = SemanticIndex { embedder, db, map: HashMap::new(), i: 0 };
        Ok(index)
    }

    pub fn insert(&mut self, doc: &str) -> anyhow::Result<()> {
        let mut stmt = self.db.prepare("INSERT INTO vec_items(rowid, embedding) VALUES (?, ?)")?;
        let embedding = self.embedder.embed(doc);
        self.map.insert(self.i, doc.to_string());
        stmt.execute(rusqlite::params![self.i, embedding.as_bytes()])?;
        self.i += 1;
        Ok(())
    }

    pub fn search(&self, query: &str) -> anyhow::Result<Vec<String>> {
        if query.len() == 0 {
            return Ok(self.map.values().map(|v| v.clone()).take(100).collect());
        }

        let query_embedding = self.embedder.embed(query);
        let result: Vec<(i64, f64)> = self.db
            .prepare(
                r"
          SELECT
            rowid,
            distance
          FROM vec_items
          WHERE embedding MATCH ?1
          ORDER BY distance
          LIMIT 100
        ",
            )?
            .query_map([query_embedding.as_bytes()], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<anyhow::Result<Vec<_>, _>>()?;

        let ordered: Vec<String> = result
            .iter()
            .filter_map(|(i, _)| self.map.get(i))
            .map(|v| v.clone())
            .collect();

        Ok(ordered)
    }
}