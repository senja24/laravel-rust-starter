use laravel::http::UploadedFile;
use laravel::storage;

/// Stores a featured image on the public disk under a server-generated name...
pub async fn store_image(file: &UploadedFile) -> laravel::Result<String> {
    file.store("posts").disk("public").await
}

/// Runs after the database write has committed, so a failure only leaves a stray file behind.
pub async fn delete_image(path: Option<&str>) {
    let Some(path) = path else {
        return;
    };

    let deleted = async { storage::disk("public")?.delete(path).await }.await;

    if let Err(error) = deleted {
        tracing::warn!(path, %error, "The featured image couldn't be deleted");
    }
}
