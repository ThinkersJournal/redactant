#[derive(serde::Serialize)]
pub struct Holder {
    pub token: redactant::Secret<String>,
}
