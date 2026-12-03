use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table
                .enumeration("role", ["admin", "editor", "writer", "member"])
                .default("member");

            table.index("role");
        })
        .await
}
