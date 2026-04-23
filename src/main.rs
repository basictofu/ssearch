use anyhow::Result;
use clap::Parser;

mod cli;
mod database;
mod embedding;
mod interactive;
mod semantic_index;
mod types;


fn main() -> Result<()> {
    let args = cli::Args::parse();

    let mut index = semantic_index::SemanticIndex::new()?;

    let stdin = std::io::stdin();
    for line in stdin.lines() {
        if let Ok(l) = line
            && l.trim().len() > 0
        {
            index.insert(&l)?;
        }
    }

    if args.json {
        let query = &args.query.expect("Must include query for json output.");

        let ordered = index.search(query)?;

        let output = types::Output { ordered };

        let output_json = serde_json::to_string(&output)?;
        println!("{}", output_json);
        Ok(())
    } else {
        interactive::run_interactive(index)?;
        Ok(())
    }
}
