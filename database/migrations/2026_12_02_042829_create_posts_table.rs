use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.foreign_id("user_id").constrained().restrict_on_delete();
            table.foreign_id("category_id").constrained().restrict_on_delete();
            table.string("title");
            table.string("slug").unique();
            table.string("excerpt").length(300).nullable();
            table.long_text("body_html");
            table.enumeration("language", ["id", "en"]).default("id");
            table.enumeration("status", ["draft", "published"]).default("draft");
            table.timestamp("published_at").nullable();
            table.string("featured_image_path").nullable();
            table.timestamps();

            table.index(["status", "published_at"]);
            table.index("category_id");
            table.index("user_id");
        })
        .await
}
