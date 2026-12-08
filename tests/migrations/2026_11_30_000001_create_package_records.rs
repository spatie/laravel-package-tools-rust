pub async fn migrate(tx: &mut laravel::db::Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("package_records", |table| { table.id(); }).await
}
