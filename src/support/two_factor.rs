use laravel::str;
use qrcode::QrCode;
use qrcode::render::svg;
use totp_rs::{Algorithm, Builder, Secret, Totp};

use crate::support::now_seconds;

const RECOVERY_CODE_COUNT: usize = 8;

pub fn generate_secret() -> String {
    Secret::generate().to_base32()
}

pub fn totp(secret: &str, email: &str) -> laravel::Result<Totp> {
    // The otpauth label rejects ':' in both the issuer and the account name.
    let issuer = laravel::config().app.name.replace(':', "");

    Ok(Builder::new()
        .with_algorithm(Algorithm::SHA1)
        .with_digits(6)
        .with_step_duration(30)
        .with_skew(1)
        .with_secret(Secret::try_from_base32(secret)?)
        .with_issuer(Some(issuer))
        .with_account_name(email.replace(':', ""))
        .build()?)
}

/// The matched time step, which callers persist and compare to reject a replayed code.
pub fn verify(totp: &Totp, code: &str) -> Option<i64> {
    let code: String = code.chars().filter(|c| !c.is_whitespace()).collect();

    totp.check(&code, u64::try_from(now_seconds()).ok()?)
        .and_then(|step| i64::try_from(step).ok())
}

pub fn qr_svg(totp: &Totp) -> laravel::Result<String> {
    let url = totp.to_url()?;
    let svg = QrCode::new(url.as_bytes())?
        .render::<svg::Color>()
        .min_dimensions(200, 200)
        .dark_color(svg::Color("#000000"))
        .light_color(svg::Color("#ffffff"))
        .build();

    // Drop the XML prolog so the markup can be inlined into HTML.
    Ok(match svg.find("<svg") {
        Some(start) => svg[start..].to_owned(),
        None => svg,
    })
}

pub fn recovery_codes() -> Vec<String> {
    (0..RECOVERY_CODE_COUNT)
        .map(|_| format!("{}-{}", str::random(5), str::random(5)).to_lowercase())
        .collect()
}

/// The index of the matching code. Every stored code is compared in constant time, without an
/// early exit, so the response time doesn't reveal how much of a guess matched.
pub fn find_recovery_code(codes: &[String], input: &str) -> Option<usize> {
    let input = normalize_recovery_code(input);

    codes.iter().enumerate().fold(None, |found, (index, code)| {
        let matches = constant_time_eq(code.as_bytes(), input.as_bytes());

        if matches && found.is_none() { Some(index) } else { found }
    })
}

fn normalize_recovery_code(input: &str) -> String {
    input
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_lowercase()
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }

    left.iter().zip(right).fold(0u8, |diff, (a, b)| diff | (a ^ b)) == 0
}
