use std::{fs, path::Path};

use anyhow::{Context, Result};
use tracing_subscriber::EnvFilter;

use rdatafusion::config;

mod datafusion;
mod parquet;
mod postgres;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();
    tracing::info!("Starting PostgreSQL export");

    let config = config::postgres_config()?;
    let client = postgres::connect(&config).await?;

    let output_dir = Path::new("parquet");
    fs::create_dir_all(output_dir).context("could not create parquet output directory")?;
    tracing::info!(output = %output_dir.display(), "Created output directory");

    let tables = postgres::list_tables(&client).await?;
    tracing::info!(
        table_count = tables.len(),
        "Found PostgreSQL tables to export"
    );

    for table in tables {
        let schema_name: String = table.get("schemaname");
        let table_name: String = table.get("tablename");

        postgres::export_table(&client, &schema_name, &table_name, output_dir).await?;
    }

    tracing::info!("Loading Parquet files into DataFusion");
    datafusion::explore_export("parquet").await?;

    tracing::info!("Program completed successfully");
    Ok(())
}
