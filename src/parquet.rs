use std::sync::Arc;

use anyhow::{Context, Result};
use datafusion::arrow::{
    array::{ArrayRef, StringArray},
    datatypes::{DataType, Field, Schema},
    record_batch::RecordBatch,
};
use tokio_postgres::Row;

pub fn table_schema(columns: &[String]) -> Arc<Schema> {
    Arc::new(Schema::new(
        columns
            .iter()
            .map(|column| Field::new(column, DataType::Utf8, true))
            .collect::<Vec<_>>(),
    ))
}

pub fn append_row_values(row: &Row, columns: &mut [Vec<Option<String>>]) -> Result<()> {
    for (index, values) in columns.iter_mut().enumerate() {
        values.push(
            row.try_get(index)
                .with_context(|| format!("could not read column at index {index} as text"))?,
        );
    }
    Ok(())
}

pub fn make_record_batch(
    schema: &Arc<Schema>,
    column_values: Vec<Vec<Option<String>>>,
) -> Result<RecordBatch> {
    let arrays = column_values
        .into_iter()
        .map(|values| Arc::new(StringArray::from(values)) as ArrayRef)
        .collect();
    RecordBatch::try_new(Arc::clone(schema), arrays).context("could not build Arrow record batch")
}

pub fn quote_identifier(identifier: &str) -> String {
    format!("\"{}\"", identifier.replace('"', "\"\""))
}

pub fn encode_path_component(value: &str) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_identifiers() {
        assert_eq!(quote_identifier("public"), "\"public\"");
        assert_eq!(quote_identifier("odd\"name"), "\"odd\"\"name\"");
    }

    #[test]
    fn encodes_path_components() {
        assert_eq!(encode_path_component("public"), "public");
        assert_eq!(encode_path_component("two words"), "two%20words");
        assert_eq!(encode_path_component("été"), "%C3%A9t%C3%A9");
    }

    #[test]
    fn creates_utf8_schema_and_record_batch() {
        let columns = vec!["title".to_owned(), "actor_id".to_owned()];
        let schema = table_schema(&columns);
        assert_eq!(schema.fields().len(), 2);
        assert_eq!(schema.field(0).name(), "title");
        assert_eq!(schema.field(0).data_type(), &DataType::Utf8);

        let batch = make_record_batch(
            &schema,
            vec![
                vec![Some("First".to_owned()), None],
                vec![Some("10".to_owned()), Some("20".to_owned())],
            ],
        )
        .unwrap();
        assert_eq!(batch.num_rows(), 2);
        assert_eq!(batch.num_columns(), 2);
    }

    #[test]
    fn rejects_mismatched_record_batch_columns() {
        let schema = table_schema(&["title".to_owned(), "actor_id".to_owned()]);
        let error = make_record_batch(&schema, vec![vec![Some("First".to_owned())]]).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("could not build Arrow record batch")
        );
    }
}
