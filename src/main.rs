mod sql;

use rusqlite::Result;
use sql::Sql;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;
use zbus::Variant;
use zbus::{Connection, interface};

struct MyInterface {
    sql: Arc<Mutex<Sql>>,
}

impl MyInterface {
    pub fn new(sql: Sql) -> Self {
        MyInterface {
            sql: Arc::new(Mutex::new(sql)),
        }
    }
}

#[interface(name = "org.gnome.Shell.SearchProvider2")]
impl MyInterface {
    async fn get_initial_result_set(&mut self, argument: Vec<String>) -> Vec<String> {
        for a in argument.iter() {
            println!("Initial search query: {}", a)
        }
        let sql = self.sql.lock().await;
        let result = sql.get_results(argument).unwrap_or_else(|e| {
            eprintln!("get_results failed: {e}");
            Vec::new()
        });
        for res in result.clone() {
            println!("Initial ID results: {}", res);
        }
        result
    }

    async fn get_subsearch_result_set(
        &mut self,
        _previous_results: Vec<String>,
        arguments: Vec<String>,
    ) -> Vec<String> {
        for a in arguments.iter() {
            println!("Subsearch query: {}", a)
        }
        let sql = self.sql.lock().await;
        let result = sql.get_results(arguments).unwrap_or_else(|e| {
            eprintln!("get_results failed: {e}");
            Vec::new()
        });
        for res in result.clone() {
            println!("Subsearch result: {}", res);
        }
        result
    }

    async fn get_result_metas(
        &mut self,
        argument: Vec<String>,
    ) -> Vec<HashMap<String, Variant<'_>>> {
        for a in argument.iter() {
            println!("Metas query: {}", a)
        }
        let sql = self.sql.lock().await;
        let result = sql.get_metas(argument).unwrap_or_default();

        let res = result
            .into_iter()
            .map(|dict| {
                dict.into_iter()
                    .map(|(key, val)| (key, Variant::from(val)))
                    .collect()
            })
            .collect();

        for r in &res {
            println!("Metas results: {:?}", r)
        }
        res
    }

    async fn activate_result(&mut self, id: &str, _terms: Vec<String>, _timestamp: u32) {
        let sql = self.sql.lock().await;

        let table = sql.get_type(id).ok().flatten();

        let tp = match table.as_deref() {
            Some("notes") => "openNote",
            Some("tags") => "openTag",
            Some("folders") => "openFolder",
            _ => "",
        };

        if !tp.is_empty() {
            std::process::Command::new("xdg-open")
                .arg(format!("joplin://x-callback-url/{}?id={}", tp, id))
                .spawn()
                .ok();
        }
    }

    async fn launch_search(&mut self, _terms: Vec<String>, _timestamp: u32) {
        std::process::Command::new("xdg-open")
            .arg("joplin://")
            .spawn()
            .ok();
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sql = Sql::conn()?;
    let my_interface = MyInterface::new(sql);
    let connection = Connection::session().await?;
    connection
        .request_name("io.github.hans4.JoplinSearchProvider")
        .await?;
    connection
        .object_server()
        .at("/io/github/hans4/JoplinSearchProvider", my_interface)
        .await?;

    loop {
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}
