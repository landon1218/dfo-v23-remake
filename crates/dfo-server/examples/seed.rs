//! Puts an account with one character into a database, to test things that take long to reach:
//!   seed DATABASE NAME PASSWORD '{"job":0,"exp":100000,"gold":5000,"bag":[[1001,30]]}'
//! Whatever the text leaves out is as for someone new in Elvenguard.

use anyhow::{Context, Result};
use serde_json::{Value, json};

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let mut next = |what: &str| args.next().with_context(|| format!("missing: {what}"));
    let (database, name, password) = (next("database")?, next("name")?, next("password")?);
    let mut save = json!({"name": name, "job": 0, "town": 1, "area": 0, "worn": {}});
    let Value::Object(wanted) = serde_json::from_str(&next("character")?)? else { anyhow::bail!("not an object") };
    for (key, value) in wanted {
        save[&key] = value;
    }
    let db = dfo_server::db::Db::open(database.as_ref())?;
    let account = db.register(&name, &password)?;
    db.create(account, &serde_json::from_value(save)?)?;
    Ok(())
}
