use std::{env, fs, path::Path, sync::Arc};

use anyhow::{Context, Result};
use datafusion::prelude::*;
use datafusion::{
    arrow::{
        array::{ArrayRef, StringArray},
        datatypes::{DataType, Field, Schema},
        record_batch::RecordBatch,
    },
    parquet::arrow::ArrowWriter,
};
use futures_util::TryStreamExt;
use tokio_postgres::{Config, NoTls, Row};
use tracing_subscriber::EnvFilter;

const ROWS_PER_BATCH: usize = 8_192;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();
    tracing::info!("Starting PostgreSQL export");

    let mut config = Config::new();
    config
        .host(&env::var("PGHOST").unwrap_or_else(|_| "localhost".to_owned()))
        .user(&env::var("PGUSER").unwrap_or_else(|_| "myuser".to_owned()))
        .dbname(&env::var("PGDATABASE").unwrap_or_else(|_| "mydb".to_owned()))
        .password(&env::var("PGPASSWORD").context("PGPASSWORD must be set")?);

    if let Ok(port) = env::var("PGPORT") {
        config.port(port.parse().context("PGPORT must be a valid port number")?);
    }

    tracing::info!("Connecting to PostgreSQL");
    let (client, connection) = config
        .connect(NoTls)
        .await
        .context("could not connect to PostgreSQL")?;
    tracing::info!("Connected to PostgreSQL");
    tokio::spawn(async move {
        if let Err(error) = connection.await {
            tracing::error!(%error, "PostgreSQL connection error");
        }
    });

    let output_dir = Path::new("parquet");
    fs::create_dir_all(output_dir).context("could not create parquet output directory")?;
    tracing::info!(output = %output_dir.display(), "Created output directory");

    let tables = client
        .query(
            "SELECT schemaname, tablename
             FROM pg_catalog.pg_tables
             WHERE schemaname <> 'information_schema'
               AND left(schemaname, 3) <> 'pg_'
             ORDER BY schemaname, tablename",
            &[],
        )
        .await
        .context("could not list PostgreSQL tables")?;
    tracing::info!(
        table_count = tables.len(),
        "Found PostgreSQL tables to export"
    );

    for table in tables {
        let schema_name: String = table.get("schemaname");
        let table_name: String = table.get("tablename");

        export_table(&client, &schema_name, &table_name, output_dir).await?;
    }

    tracing::info!("Loading Parquet files into DataFusion");
    load_parquet_and_expore().await?;

    tracing::info!("Program completed successfully");
    Ok(())
}

async fn export_table(
    client: &tokio_postgres::Client,
    schema_name: &str,
    table_name: &str,
    output_dir: &Path,
) -> Result<()> {
    tracing::info!(
        schema = schema_name,
        table = table_name,
        "Starting table export"
    );

    let columns = client
        .query(
            "SELECT column_name
             FROM information_schema.columns
             WHERE table_schema = $1 AND table_name = $2
             ORDER BY ordinal_position",
            &[&schema_name, &table_name],
        )
        .await
        .with_context(|| format!("could not list columns for {schema_name}.{table_name}"))?
        .into_iter()
        .map(|row| row.get::<_, String>("column_name"))
        .collect::<Vec<_>>();

    let selected_columns = columns
        .iter()
        .map(|column| format!("{}::text", quote_identifier(column)))
        .collect::<Vec<_>>()
        .join(", ");
    let query = format!(
        "SELECT {selected_columns} FROM {}.{}",
        quote_identifier(schema_name),
        quote_identifier(table_name)
    );
    let schema = Arc::new(Schema::new(
        columns
            .iter()
            .map(|column| Field::new(column, DataType::Utf8, true))
            .collect::<Vec<_>>(),
    ));
    let table_path = output_dir
        .join(encode_path_component(schema_name))
        .join(format!("{}.parquet", encode_path_component(table_name)));
    let parent = table_path
        .parent()
        .context("output table path has no parent directory")?;
    fs::create_dir_all(parent)
        .with_context(|| format!("could not create output directory {}", parent.display()))?;
    let file = fs::File::create(&table_path)
        .with_context(|| format!("could not create {}", table_path.display()))?;
    let mut writer = ArrowWriter::try_new(file, Arc::clone(&schema), None)
        .with_context(|| format!("could not initialize {}", table_path.display()))?;
    let stream = client
        .query_raw(
            &query,
            std::iter::empty::<&(dyn tokio_postgres::types::ToSql + Sync)>(),
        )
        .await
        .with_context(|| format!("could not read table {schema_name}.{table_name}"))?;
    tokio::pin!(stream);
    let mut column_values =
        vec![Vec::<Option<String>>::with_capacity(ROWS_PER_BATCH); columns.len()];
    let mut row_count = 0;
    let mut total_rows = 0;
    while let Some(row) = stream
        .try_next()
        .await
        .with_context(|| format!("could not read rows from table {schema_name}.{table_name}"))?
    {
        append_row_values(&row, &mut column_values)?;
        row_count += 1;
        total_rows += 1;
        if row_count == ROWS_PER_BATCH {
            writer
                .write(&make_record_batch(&schema, column_values)?)
                .with_context(|| format!("could not write {}", table_path.display()))?;
            tracing::debug!(
                schema = schema_name,
                table = table_name,
                rows = total_rows,
                "Wrote Parquet batch"
            );
            column_values =
                vec![Vec::<Option<String>>::with_capacity(ROWS_PER_BATCH); columns.len()];
            row_count = 0;
        }
    }
    if row_count > 0 {
        writer
            .write(&make_record_batch(&schema, column_values)?)
            .with_context(|| format!("could not write {}", table_path.display()))?;
    }
    writer
        .close()
        .with_context(|| format!("could not finalize {}", table_path.display()))?;

    tracing::info!(
        schema = schema_name,
        table = table_name,
        rows = total_rows,
        output = %table_path.display(),
        "Table export completed"
    );
    Ok(())
}

fn append_row_values(row: &Row, columns: &mut [Vec<Option<String>>]) -> Result<()> {
    for (index, values) in columns.iter_mut().enumerate() {
        values.push(
            row.try_get(index)
                .with_context(|| format!("could not read column at index {index} as text"))?,
        );
    }
    Ok(())
}

fn make_record_batch(
    schema: &Arc<Schema>,
    column_values: Vec<Vec<Option<String>>>,
) -> Result<RecordBatch> {
    let arrays = column_values
        .into_iter()
        .map(|values| Arc::new(StringArray::from(values)) as ArrayRef)
        .collect();
    RecordBatch::try_new(Arc::clone(schema), arrays).context("could not build Arrow record batch")
}

fn quote_identifier(identifier: &str) -> String {
    format!("\"{}\"", identifier.replace('"', "\"\""))
}

fn encode_path_component(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-' {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

async fn load_parquet_and_expore() -> Result<()> {
    let ctx = SessionContext::new();

    // 2. Enregistrer les fichiers Parquet en tant que tables SQL
    // Note : Vous pouvez aussi passer un chemin de dossier (ex: "data/orders/")
    // pour charger automatiquement plusieurs fichiers partitionnés dans une même table.
    tracing::info!("Registering Parquet files");
    ctx.register_parquet(
        "actor",
        "parquet/public/actor.parquet",
        ParquetReadOptions::default(),
    )
    .await?;
    ctx.register_parquet(
        "film_actor",
        "parquet/public/film_actor.parquet",
        ParquetReadOptions::default(),
    )
    .await?;
    ctx.register_parquet(
        "film",
        "parquet/public/film.parquet",
        ParquetReadOptions::default(),
    )
    .await?;

    // 3. Écrire et exécuter la requête SQL entre les deux tables
    let sql = "
      SELECT f.title, COUNT(a.actor_id) as actor_count
      FROM film f
      INNER JOIN film_actor fa ON f.film_id = fa.film_id
      INNER JOIN actor a ON a.actor_id = fa.actor_id
      GROUP BY f.title
      ORDER BY actor_count DESC
      LIMIT 10
    ";

    tracing::info!("Executing DataFusion query");
    let df = ctx.sql(sql).await?;

    // 4. Afficher les résultats dans le terminal
    df.show().await?;
    tracing::info!("End DataFusion query");

    Ok(())
}
