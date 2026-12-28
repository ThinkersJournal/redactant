use redactant::Secret;

fn main() {
    let token = Secret::new(String::from("s3cr3t-token"));
    assert_eq!(token.to_string(), "<redacted>");
    assert_eq!(format!("{token:?}"), "Secret(<redacted>)");
    assert_eq!(token.expose(), "s3cr3t-token"); // the only way to the value
}
