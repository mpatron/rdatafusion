use anyhow::Context;
use rdatafusion::config;
use tokio_postgres::NoTls;

#[tokio::test]
async fn postgres_database_is_up() -> anyhow::Result<()> {
    let config = config::postgres_config()?;
    let (client, connection) = config.connect(NoTls).await.context(
        "could not connect to PostgreSQL; check that it is running and PG* settings are correct",
    )?;
    let connection_task = tokio::spawn(connection);

    let row = client
        .query_one("SELECT 1", &[])
        .await
        .context("PostgreSQL connection succeeded, but the health query failed")?;
    assert_eq!(row.get::<_, i32>(0), 1);

    drop(client);
    connection_task
        .await
        .context("PostgreSQL connection task panicked")?
        .context("PostgreSQL connection closed with an error")?;

    Ok(())
}
