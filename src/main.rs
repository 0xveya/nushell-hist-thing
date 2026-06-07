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

    let item = term::run_search(items);
    eprintln!("{:?}", item.unwrap());

    Ok(())
}
