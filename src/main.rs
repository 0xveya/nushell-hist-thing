mod term;
use anyhow::Result;
use clap::Parser;
use sqlx::SqlitePool;

#[derive(Parser, Debug)]
struct Args {
    #[arg(long)]
    db: String,

    #[arg(long)]
    session: i64,

    #[arg(long, default_value = "(forward-i-search)")]
    forward_format: String,

    #[arg(long, default_value = "(reverse-i-search)")]
    backward_format: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    let pool = SqlitePool::connect(&format!("sqlite://{}", args.db)).await?;

    let items: Vec<String> = sqlx::query_scalar(
        r#"
        SELECT command_line
        FROM history
        WHERE session_id = ?
        GROUP BY command_line
        ORDER BY MAX(id) DESC
        "#,
    )
    .bind(args.session)
    .fetch_all(&pool)
    .await?;

    let cfg = term::SearchCfg {
        forward_format: args.forward_format,
        backward_format: args.backward_format,
    };

    if let Some(item) = term::run_search(items, cfg) {
        eprintln!("{}", item);
    }

    Ok(())
}
