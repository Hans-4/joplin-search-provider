use rusqlite::{Connection as SqliteConnection, OpenFlags, Result};
use std::collections::HashMap;

pub struct Sql {
    conn: SqliteConnection,
    _db_path: String,
}
impl Sql {
    pub fn conn() -> Result<Self> {
        let _db_path = std::env::var("JOPLIN_DB_PATH").unwrap_or_else(|_| {
            let home = std::env::var("HOME").expect("HOME not set");
            format!("{}/.config/joplin-desktop/database.sqlite", home)
        });
        let conn = SqliteConnection::open_with_flags(&_db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        Ok(Sql { conn, _db_path })
    }

    pub fn get_results(
        &self,
        arguments: Vec<String>,
        previous_ids: Vec<String>,
    ) -> Result<Vec<String>> {
        ///Cuts sql characters from user input
        fn escape_like(s: &str) -> String {
            s.replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_")
        }

        if arguments.is_empty() {
            return Ok(Vec::new());
        }

        let (id_filter, param_offset) = if previous_ids.is_empty() {
            (String::new(), 0) // initial search: full scan
        } else {
            let placeholders: Vec<String> =
                (1..=previous_ids.len()).map(|i| format!("?{i}")).collect();
            (
                format!("WHERE id IN ({})", placeholders.join(", ")),
                previous_ids.len(),
            )
        };

        let mut params: Vec<String> = previous_ids.clone();
        let mut title_cases: Vec<String> = Vec::new();
        let mut body_cases: Vec<String> = Vec::new();
        for (i, arg) in arguments.iter().enumerate() {
            let exact = param_offset + i * 3 + 1; //1, 4, 7, ...
            let escaped = param_offset + i * 3 + 2; //2, 5, 8, ...
            let pattern = param_offset + i * 3 + 3; //3, 6, 9, ...

            let escaped_arg = escape_like(arg);

            //Example input: "hi"
            params.push(arg.clone()); //Matches: hi, HI
            params.push(escaped_arg.clone()); //Matches: hi, his, hi there
            params.push(format!("%{}%", escaped_arg)); //Matches: hi, his, this

            //Weights different types of results:
            // 1. exact match
            // 2. starts with term
            // 3. starts after a space
            // 4. starts mid-word
            title_cases.push(format!(
                "CASE \
                 WHEN title COLLATE NOCASE = ?{exact} THEN 100 \
                 WHEN title COLLATE NOCASE LIKE ?{escaped} || '%' ESCAPE '\\' THEN 80 \
                 WHEN title COLLATE NOCASE LIKE '% ' || ?{escaped} || '%' ESCAPE '\\' THEN 70 \
                 WHEN title COLLATE NOCASE LIKE ?{pattern} ESCAPE '\\' THEN 50 \
                 ELSE 0 END"
            ));

            //Worth less than matches in title
            body_cases.push(format!(
                "CASE \
                 WHEN body LIKE ?{escaped} || '%' ESCAPE '\\' THEN 70 \
                 WHEN body LIKE '% ' || ?{escaped} || '%' ESCAPE '\\' THEN 60 \
                 WHEN body LIKE ?{pattern} ESCAPE '\\' THEN 40 \
                 ELSE 0 END"
            ));
        }

        let note = format!(
            "SELECT id FROM (SELECT id, ({} + {}) AS score FROM notes {}) \
            WHERE score > 0 ORDER BY score DESC",
            title_cases.join(" + "),
            body_cases.join(" + "),
            id_filter
        );
        let folder = format!(
            "SELECT id FROM (SELECT id, ({}) AS score FROM folders {}) \
                    WHERE score > 0 ORDER BY score DESC",
            title_cases.join(" + "),
            id_filter
        );
        let tag = format!(
            "SELECT id FROM (SELECT id, ({}) AS score FROM tags {}) \
                 WHERE score > 0 ORDER BY score DESC",
            title_cases.join(" + "),
            id_filter
        );

        let queries = [folder, note, tag];

        let mut result = Vec::new();
        for query in queries {
            let mut stmt = self.conn.prepare(&query)?;

            let rows = stmt.query_map(rusqlite::params_from_iter(params.iter()), |row| {
                row.get::<_, String>(0)
            })?;

            for row in rows {
                result.push(row?);
            }
        }
        Ok(result)
    }

    pub fn get_metas(
        &self,
        ids: Vec<String>,
        search_terms: Vec<String>,
    ) -> Result<Vec<HashMap<String, String>>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }

        let note_icon = "x-office-document".to_string();
        let folder_icon = "folder".to_string();
        let tag_icon = "user-bookmarks".to_string();

        let placeholders = vec!["?"; ids.len()].join(", "); //Place parameter for every id from list into the query
        let mut result = Vec::new();

        let term = search_terms.join(" ");

        let tag_query = format!(
            "SELECT tags.id, tags.title, GROUP_CONCAT(notes.title, ', ')
             FROM tags
             LEFT JOIN note_tags ON tags.id = note_tags.tag_id
             LEFT JOIN notes ON note_tags.note_id = notes.id
             WHERE tags.id IN ({})
             GROUP BY tags.id",
            placeholders
        );

        let note_query = format!(
            "SELECT id, title, SUBSTRING(body, MAX(INSTR(body, ?) - 10, 1), 100)
            FROM notes
            WHERE id IN ({})",
            placeholders
        );

        let mut note_params = vec![term];
        note_params.extend(ids.iter().cloned()); // [term, id1, id2, ...]

        let folder_query = format!(
            "SELECT folders.id, folders.title, GROUP_CONCAT(notes.title, ', ')
             FROM folders
             LEFT JOIN notes ON notes.parent_id = folders.id
             WHERE folders.id IN ({})
             GROUP BY folders.id",
            placeholders
        );

        append_metadata_rows(&self.conn, &tag_query, &ids, &ids, &mut result, &tag_icon)?;
        append_metadata_rows(
            &self.conn,
            &folder_query,
            &ids,
            &ids,
            &mut result,
            &folder_icon,
        )?;
        append_metadata_rows(
            &self.conn,
            &note_query,
            &ids,
            &note_params,
            &mut result,
            &note_icon,
        )?;

        fn append_metadata_rows(
            conn: &SqliteConnection,
            sql_query: &str,
            ids: &[String],
            params: &[String],
            result: &mut Vec<HashMap<String, String>>,
            icon: &str,
        ) -> Result<()> {
            let mut stmt = conn.prepare(sql_query)?;
            let rows = stmt.query_map(
                rusqlite::params_from_iter(params.iter()),
                |row: &rusqlite::Row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, Option<String>>(2)?,
                    ))
                },
            )?;

            let mut by_id: HashMap<String, (String, Option<String>)> = HashMap::new();
            for row in rows {
                let (id, name, description) = row?;
                by_id.insert(id, (name, description));
            }

            for id in ids {
                if let Some((name, description)) = by_id.get(id) {
                    let mut metadata = HashMap::new();
                    metadata.insert("id".to_string(), id.clone());
                    metadata.insert("name".to_string(), name.clone());
                    metadata.insert(
                        "description".to_string(),
                        description.clone().unwrap_or_default(),
                    );
                    metadata.insert("icon".to_string(), icon.to_string());
                    result.push(metadata);
                }
            }

            Ok(())
        }

        fn strip_newline_escapes(
            mut results: Vec<HashMap<String, String>>,
        ) -> Result<Vec<HashMap<String, String>>, String> {
            for result in results.iter_mut() {
                if let Some(description) = result.remove("description") {
                    let formatted = description.replace("\n", " ");
                    result.insert("description".to_string(), formatted);
                }
            }
            Ok(results)
        }

        result = strip_newline_escapes(result).unwrap();

        Ok(result)
    }

    pub fn get_type(&self, id: &str) -> Result<Option<String>> {
        let tables = ["notes", "tags", "folders"];
        for table in tables.iter() {
            let query = format!("SELECT 1 FROM {} WHERE id = ?", table);
            let mut stmt = self.conn.prepare(&query)?;

            if stmt.exists([id])? {
                println!("Found ID in table: {}", table);
                return Ok(Some(table.to_string()));
            }
        }

        Ok(None)
    }
}
