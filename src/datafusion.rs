use anyhow::Result;
use datafusion::{arrow::util::pretty::pretty_format_batches, common::ScalarValue, prelude::*};

#[derive(Clone, Debug)]
pub struct QueryResults {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub pretty: String,
}

pub async fn explore_export(output_dir: &str) -> Result<QueryResults> {
    let ctx = SessionContext::new();

    tracing::info!("Registering Parquet files");
    ctx.register_parquet(
        "actor",
        &format!("{output_dir}/public/actor.parquet"),
        ParquetReadOptions::default(),
    )
    .await?;
    ctx.register_parquet(
        "film_actor",
        &format!("{output_dir}/public/film_actor.parquet"),
        ParquetReadOptions::default(),
    )
    .await?;
    ctx.register_parquet(
        "film",
        &format!("{output_dir}/public/film.parquet"),
        ParquetReadOptions::default(),
    )
    .await?;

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
    let batches = df.collect().await?;
    let headers = batches
        .first()
        .map(|batch| {
            batch
                .schema()
                .fields()
                .iter()
                .map(|field| field.name().clone())
                .collect()
        })
        .unwrap_or_default();
    let mut rows = Vec::new();
    for batch in &batches {
        for row_index in 0..batch.num_rows() {
            let mut row = Vec::with_capacity(batch.num_columns());
            for column in batch.columns() {
                row.push(ScalarValue::try_from_array(column, row_index)?.to_string());
            }
            rows.push(row);
        }
    }

    Ok(QueryResults {
        headers,
        rows,
        pretty: pretty_format_batches(&batches)?.to_string(),
    })
}
