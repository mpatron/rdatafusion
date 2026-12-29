use std::{fs, path::Path, sync::Arc};

use anyhow::{Context, Result};
use datafusion::parquet::arrow::ArrowWriter;
use futures_util::TryStreamExt;
use tokio_postgres::{Client, NoTls, Row};

use crate::parquet::{
    append_row_values, encode_path_component, make_record_batch, quote_identifier, table_schema,
};

const ROWS_PER_BATCH: usize = 8_192;

pub async fn connect(config: &tokio_postgres::Config) -> Result<Client> {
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

    Ok(client)
}

pub async fn list_tables(client: &Client) -> Result<Vec<Row>> {
    client
        .query(
            "SELECT schemaname, tablename
             FROM pg_catalog.pg_tables
             WHERE schemaname <> 'information_schema'
               AND left(schemaname, 3) <> 'pg_'
             ORDER BY schemaname, tablename",
            &[],
        )
        .await
        .context("could not list PostgreSQL tables")
}

fn export_select_query(schema_name: &str, table_name: &str, columns: &[String]) -> String {
    let selected_columns = columns
        .iter()
        .map(|column| format!("{}::text", quote_identifier(column)))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "SELECT {selected_columns} FROM {}.{}",
        quote_identifier(schema_name),
        quote_identifier(table_name)
    )
}

fn table_output_path(output_dir: &Path, schema_name: &str, table_name: &str) -> std::path::PathBuf {
    output_dir
        .join(encode_path_component(schema_name))
        .join(format!("{}.parquet", encode_path_component(table_name)))
}

pub async fn export_table(
    client: &Client,
    schema_name: &str,
    table_name: &str,
    output_dir: &Path,
) -> Result<u64> {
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

    let query = export_select_query(schema_name, table_name, &columns);
    let schema = table_schema(&columns);
    let table_path = table_output_path(output_dir, schema_name, table_name);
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
    Ok(total_rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_export_query_with_quoted_identifiers() {
        let query = export_select_query(
            "odd schema",
            "film\"list",
            &["title".to_owned(), "odd\"column".to_owned()],
        );
        assert_eq!(
            query,
            "SELECT \"title\"::text, \"odd\"\"column\"::text FROM \"odd schema\".\"film\"\"list\""
        );
    }

    #[test]
    fn builds_encoded_table_output_path() {
        let path = table_output_path(Path::new("parquet"), "odd schema", "film/list");
        assert_eq!(path, Path::new("parquet/odd%20schema/film%2Flist.parquet"));
    }

    #[test]
    fn builds_empty_export_query_for_zero_columns() {
        let query = export_select_query("public", "empty", &[]);
        assert_eq!(query, "SELECT  FROM \"public\".\"empty\"");
    }
}
