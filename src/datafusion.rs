use anyhow::Result;
use datafusion::prelude::*;

pub async fn explore_export(output_dir: &str) -> Result<()> {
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
    df.show().await?;
    tracing::info!("End DataFusion query");

    Ok(())
}
