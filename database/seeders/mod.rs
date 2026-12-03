use laravel::config::app::Environment;
use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Category, Language, Post, PostStatus, Role, Tag, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // User::factory().count(10).create().await?;

    // The demo accounts have known passwords; production admins come from `user:promote`.
    let config = laravel::config();
    let environment = &config.app.env;
    if !matches!(environment, Environment::Local | Environment::Testing) {
        tracing::warn!(
            environment = environment.as_str(),
            "Skipping the demo users and sample content outside local and testing"
        );

        return Ok(());
    }

    create!(User::factory() {
        name: "Admin",
        email: "admin@example.com",
        role: Role::Admin,
    })
    .await?;

    let editor = create!(User::factory() {
        name: "Editor",
        email: "editor@example.com",
        role: Role::Editor,
    })
    .await?;

    let writer = create!(User::factory() {
        name: "Writer",
        email: "writer@example.com",
        role: Role::Writer,
    })
    .await?;

    let categories = create!([
        Category::factory() { name: "Company News", slug: "company-news" },
        Category::factory() { name: "Product Updates", slug: "product-updates" },
        Category::factory() { name: "Engineering", slug: "engineering" },
        Category::factory() { name: "Customer Stories", slug: "customer-stories" },
    ])
    .await?;

    let tags = create!([
        Tag::factory() { name: "Announcement", slug: "announcement" },
        Tag::factory() { name: "Release", slug: "release" },
        Tag::factory() { name: "Rust", slug: "rust" },
        Tag::factory() { name: "Security", slug: "security" },
        Tag::factory() { name: "Culture", slug: "culture" },
        Tag::factory() { name: "Case Study", slug: "case-study" },
    ])
    .await?;

    for sample in SAMPLE_POSTS {
        let author = if sample.by_writer { &writer } else { &editor };
        let status = if sample.published {
            PostStatus::Published
        } else {
            PostStatus::Draft
        };

        let post = create!(Post::factory() {
            user: author,
            category: &categories[sample.category],
            title: sample.title,
            slug: sample.slug,
            excerpt: sample.excerpt,
            language: sample.language,
            status: status,
            published_at: sample.published.then(laravel::now),
            body_html: sample.body_html,
        })
        .await?;

        let post_tags: Vec<&Tag> = sample.tags.iter().map(|&index| &tags[index]).collect();
        post.tags().attach(post_tags).await?;
    }

    Ok(())
}

struct SamplePost {
    title: &'static str,
    slug: &'static str,
    excerpt: &'static str,
    language: Language,
    published: bool,
    by_writer: bool,
    category: usize,
    tags: &'static [usize],
    body_html: &'static str,
}

const SAMPLE_POSTS: [SamplePost; 8] = [
    SamplePost {
        title: "Welcome to our new website",
        slug: "welcome-to-our-new-website",
        excerpt: "A fresh home for our news, products and stories.",
        language: Language::En,
        published: true,
        by_writer: false,
        category: 0,
        tags: &[0, 4],
        body_html: "<h2>A fresh start</h2><p>We rebuilt our website from the ground up to make it <strong>faster</strong> and easier to read.</p><ul><li>Bilingual pages in Indonesian and English</li><li>A blog with regular updates</li><li>Clear product information</li></ul><p>Questions? <a href=\"mailto:hello@example.com\">Send us an email</a>.</p>",
    },
    SamplePost {
        title: "Selamat datang di situs baru kami",
        slug: "selamat-datang-di-situs-baru-kami",
        excerpt: "Rumah baru untuk kabar, produk, dan cerita kami.",
        language: Language::Id,
        published: true,
        by_writer: false,
        category: 0,
        tags: &[0],
        body_html: "<h2>Awal yang baru</h2><p>Kami membangun ulang situs ini agar lebih <em>cepat</em> dan mudah dibaca.</p><ol><li>Halaman dalam dua bahasa</li><li>Blog yang rutin diperbarui</li><li>Informasi produk yang jelas</li></ol><blockquote>Terima kasih telah bersama kami.</blockquote>",
    },
    SamplePost {
        title: "Release 2.0: faster dashboards",
        slug: "release-2-0-faster-dashboards",
        excerpt: "Dashboards now load in under a second.",
        language: Language::En,
        published: true,
        by_writer: true,
        category: 1,
        tags: &[1, 0],
        body_html: "<h2>What changed</h2><p>Version 2.0 rewrites the reporting engine. Dashboards that took seconds now load almost instantly.</p><h3>Highlights</h3><ul><li>Cached summaries</li><li>Smaller payloads</li><li><s>Manual refresh</s> automatic refresh</li></ul><p>Read the full notes on <a href=\"https://example.com/changelog\">our changelog</a>.</p>",
    },
    SamplePost {
        title: "Pembaruan keamanan bulan ini",
        slug: "pembaruan-keamanan-bulan-ini",
        excerpt: "Ringkasan perbaikan keamanan terbaru.",
        language: Language::Id,
        published: true,
        by_writer: false,
        category: 1,
        tags: &[3, 1],
        body_html: "<h2>Ringkasan</h2><p>Kami memperbarui pustaka pihak ketiga dan memperketat kebijakan kata sandi.</p><ul><li>Pembaruan dependensi</li><li>Pembatasan percobaan masuk</li></ul><p><u>Tidak ada tindakan</u> yang perlu Anda lakukan.</p>",
    },
    SamplePost {
        title: "Why we write our backend in Rust",
        slug: "why-we-write-our-backend-in-rust",
        excerpt: "Safety and speed without a garbage collector.",
        language: Language::En,
        published: true,
        by_writer: false,
        category: 2,
        tags: &[2],
        body_html: "<h2>Reliability first</h2><p>Rust catches whole classes of bugs at compile time.</p><pre><code>fn main() {\n    println!(\"Hello, world!\");\n}</code></pre><p>The <code>cargo</code> toolchain keeps builds reproducible.</p><hr><p>More engineering posts are coming soon.</p>",
    },
    SamplePost {
        title: "Cerita pelanggan: toko roti yang tumbuh",
        slug: "cerita-pelanggan-toko-roti-yang-tumbuh",
        excerpt: "Bagaimana sebuah toko roti lokal memperluas usahanya.",
        language: Language::Id,
        published: false,
        by_writer: true,
        category: 3,
        tags: &[5],
        body_html: "<h2>Latar belakang</h2><p>Toko roti ini mulai dengan satu cabang.<br>Kini mereka punya lima.</p><blockquote>Laporan harian membantu kami mengambil keputusan.</blockquote>",
    },
    SamplePost {
        title: "Our hiring principles",
        slug: "our-hiring-principles",
        excerpt: "How we look for people who share our values.",
        language: Language::En,
        published: false,
        by_writer: true,
        category: 0,
        tags: &[4],
        body_html: "<h2>What we value</h2><ol><li>Curiosity</li><li>Clear writing</li><li>Kindness in review</li></ol><p>We are <strong>always</strong> happy to hear from you.</p>",
    },
    SamplePost {
        title: "Case study: logistics at scale",
        slug: "case-study-logistics-at-scale",
        excerpt: "A logistics partner cut delivery delays by a third.",
        language: Language::En,
        published: false,
        by_writer: false,
        category: 3,
        tags: &[5, 2],
        body_html: "<h2>The challenge</h2><p>Routing thousands of parcels a day without delays.</p><h3>The result</h3><p>Delays dropped by <em>thirty percent</em> in three months.</p>",
    },
];
