use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("shops", |table| {
            table.id();
            table.string("name");
            table.timestamp("day");
        })
        .await?;
    tx.schema()
        .create("invoices", |table| {
            table.id();
            table.big_integer("shop_id").nullable();
            table.date("day");
            table.date("until").nullable();
            table.timestamp("paid_at");
            table.timestamp_tz("seen_at").nullable();
            table.timestamps();
        })
        .await
}
