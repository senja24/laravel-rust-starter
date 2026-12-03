use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.uuid("passkey_user_handle").nullable().unique();
        })
        .await?;

    tx.schema()
        .create("passkeys", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name").length(100);
            table.text("credential_id").unique();
            table.jsonb("credential");
            table.big_integer("sign_count").default(0);
            table.timestamp("last_used_at").nullable();
            table.timestamps();

            table.index("user_id");
        })
        .await
}
