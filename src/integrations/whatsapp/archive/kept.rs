use super::{Archive, Result};

impl Archive {
    pub fn set_kept(&self, chat: &str, id: &str, kept: bool) -> Result<bool> {
        self.set_meta(&format!("kept|{chat}|{id}"), if kept { "1" } else { "0" })?;
        Ok(true)
    }

    pub fn is_kept(&self, chat: &str, id: &str) -> Result<bool> {
        Ok(self
            .meta(&format!("kept|{chat}|{id}"))?
            .is_some_and(|value| value == "1"))
    }

    pub fn kept_ids(&self) -> Result<Vec<(String, String)>> {
        let mut statement = self
            .connection
            .prepare("SELECT key FROM meta WHERE key LIKE 'kept|%' AND value = '1'")?;
        let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
        let mut kept = Vec::new();
        for row in rows {
            let key = row?;
            let mut parts = key.splitn(3, '|').skip(1);
            if let (Some(chat), Some(id)) = (parts.next(), parts.next()) {
                kept.push((chat.to_owned(), id.to_owned()));
            }
        }
        Ok(kept)
    }
}
