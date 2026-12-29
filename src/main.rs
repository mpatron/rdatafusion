use std::{
    fs,
    io::{self, IsTerminal},
    path::Path,
};

use anyhow::{Context, Result};
use tokio::sync::mpsc::UnboundedSender;
use tracing_subscriber::EnvFilter;

use rdatafusion::config;

mod datafusion;
mod parquet;
mod postgres;
mod tui;

use tui::ProgressEvent;

#[tokio::main]
async fn main() -> Result<()> {
    let tui_requested = std::env::args().any(|argument| argument == "--tui");
    let use_tui = tui_requested && io::stdout().is_terminal() && io::stdin().is_terminal();
    if !use_tui {
        tracing_subscriber::fmt()
            .with_env_filter(
                EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
            )
            .init();
    }

    if use_tui {
        let (progress, events) = tokio::sync::mpsc::unbounded_channel();
        let task = tokio::spawn(run_pipeline(Some(progress), true));
        tui::run(events, task).await?;
    } else {
        run_pipeline(None, false).await?;
    }

    Ok(())
}

async fn run_pipeline(
    progress: Option<UnboundedSender<ProgressEvent>>,
    tui_enabled: bool,
) -> Result<datafusion::QueryResults> {
    tracing::info!("Starting PostgreSQL export");

    report(&progress, ProgressEvent::Connecting)?;
    let config = config::postgres_config()?;
    let client = postgres::connect(&config).await?;
    report(&progress, ProgressEvent::Connected)?;

    let output_dir = Path::new("parquet");
    fs::create_dir_all(output_dir).context("could not create parquet output directory")?;
    tracing::info!(output = %output_dir.display(), "Created output directory");

    let tables = postgres::list_tables(&client).await?;
    tracing::info!(
        table_count = tables.len(),
        "Found PostgreSQL tables to export"
    );
    report(
        &progress,
        ProgressEvent::ExportStarted {
            total: tables.len(),
        },
    )?;

    for table in tables {
        let schema_name: String = table.get("schemaname");
        let table_name: String = table.get("tablename");
        report(
            &progress,
            ProgressEvent::TableStarted {
                schema: schema_name.clone(),
                table: table_name.clone(),
            },
        )?;

        let rows = postgres::export_table(&client, &schema_name, &table_name, output_dir).await?;
        report(
            &progress,
            ProgressEvent::TableCompleted {
                schema: schema_name,
                table: table_name,
                rows,
            },
        )?;
    }

    tracing::info!("Loading Parquet files into DataFusion");
    report(&progress, ProgressEvent::Querying)?;
    let results = datafusion::explore_export("parquet").await?;
    if !tui_enabled {
        println!("{}", results.pretty);
    }
    tracing::info!("End DataFusion query");

    tracing::info!("Program completed successfully");
    Ok(results)
}

fn report(progress: &Option<UnboundedSender<ProgressEvent>>, event: ProgressEvent) -> Result<()> {
    if let Some(progress) = progress {
        progress
            .send(event)
            .context("TUI progress receiver disconnected")?;
    }
    Ok(())
}
