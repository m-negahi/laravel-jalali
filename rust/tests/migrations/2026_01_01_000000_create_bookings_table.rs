use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("bookings", |table| {
            table.id();
            table.date("starts_on");
            table.date("ends_on").nullable();
            table.timestamp("paid_at");
            table.timestamp("sent_at").nullable();
            table.timestamps();
        })
        .await
}
