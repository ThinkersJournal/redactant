# redactant

Keep secrets out of logs, errors and config dumps. A `Secret<T>` prints as `<redacted>`, has one explicit way to get the
value out (`expose()`, easy to grep for), and wipes its memory when dropped. Around it: a scrubber that removes known
secrets from error messages, a keyed fingerprint that hints whether two secrets are the same without revealing them, and opt-in
`serde` and `derive` features. Early releases (0.x): a breaking change raises the second number (0.1 to 0.2), and each change is in the CHANGELOG.
Needs Rust 1.88 or newer.

```toml
[dependencies]
redactant = { version = "0.1", features = ["serde"] } # `serde`, `derive`, both or neither
```

The `serde` feature is what makes `Secret<T>` implement `Serialize` and `Deserialize`; without it, a struct holding a
`Secret` that derives them will not compile.

The whole idea:

```rust
use redactant::Secret;

let token = Secret::new(String::from("s3cr3t-token"));
assert_eq!(token.to_string(), "<redacted>");
assert_eq!(format!("{token:?}"), "Secret(<redacted>)");
assert_eq!(token.expose(), "s3cr3t-token"); // the only way to the value
```

There is deliberately no `Deref`, `AsRef` or `Into<T>` on `Secret`: each would let the value out without the word
`expose` appearing. There is no `Clone` either, so a second copy of a secret is something you write yourself, with
`expose()`. `Secret` has no `==` either, and this crate offers no constant-time comparison: to check an incoming
token against a secret, use a crate made for that on the two byte slices.

## Use the value

`expose()` returns a reference to what you stored:

```rust
use redactant::Secret;

let token = Secret::new(String::from("s3cr3t-token"));
let header = format!("Bearer {}", token.expose()); // goes to the wire, not to a log
assert_eq!(header, "Bearer s3cr3t-token");
```

`Secret<T>` needs `T: zeroize::Zeroize`, so that it can wipe the value: `String`, `Vec<u8>`, byte arrays and your own type
that implements it all qualify. Code that is generic over a secret must repeat that bound (add `zeroize = "1"` to name it):

```rust
use redactant::Secret;
use zeroize::Zeroize;

fn length<T: Zeroize + AsRef<[u8]>>(secret: &Secret<T>) -> usize {
    secret.expose().as_ref().len()
}

assert_eq!(length(&Secret::new(String::from("s3cr3t-token"))), 12);
```

## Scrub an error message

A library error often quotes the very value that was wrong. Register your secrets once, then clean anything you are about to
log:

```rust
use redactant::{Scrubber, Secret};

let token = Secret::new(String::from("s3cr3t-token"));
let mut scrubber = Scrubber::new();
scrubber.register(&token).expect("a usable secret");

let err = std::io::Error::other("401 for Bearer s3cr3t-token");
assert_eq!(scrubber.clean_error(&err), "401 for Bearer <redacted>");
assert_eq!(scrubber.clean("token=s3cr3t-token"), "token=<redacted>");
```

- `clean_error` renders the error and every `source()` below it joined with `": "` (`connect failed: bad token <redacted>`)
  and cleans the result; `clean_debug` cleans the `{:?}` rendering (not `{:#?}`).
- `register` takes a `Secret<String>`, a `Secret<Vec<u8>>`, or any `Secret<T>` where `T: Zeroize + AsRef<[u8]>` and
  the bytes are valid UTF-8. The scrubber keeps its own copy, wiped when the scrubber is dropped. `RegisterError` implements
  `std::error::Error`, so `?` works. `register` returns `Result<(), RegisterError>`; the error has exactly the variants `Empty`, `TooShort { len }` and `NotUtf8`. Its message never includes the refused value.
- `clean(&str)`, `clean_error(&(dyn Error + 'static))` and `clean_debug(&value)` each return a new `String`. They take `&self` and a `Scrubber` is `Send + Sync`, so register first, then share it (in an `Arc`, say).
- `{:?}` of a `Scrubber` prints only how many secrets it holds, `{:?}` of a `FingerprintKey` is blank, and a `KeyError`
  carries the key's length, never its bytes. A `FingerprintKey` wipes its copy of the key when dropped.
- A refused secret is **not** scrubbed: if you log the refusal and carry on, text that quotes that secret passes through.
- **It refuses what it cannot do safely, by name, and keeps what you registered before:** an empty secret, one under 4 bytes
  (it would blank ordinary words), or non-UTF-8 bytes. Decide whether a refusal should fail startup or just be logged:

```rust
use redactant::{RegisterError, Scrubber, Secret};

let mut scrubber = Scrubber::new();
let short = Secret::new(String::from("abc"));
assert_eq!(scrubber.register(&short), Err(RegisterError::TooShort { len: 3 }));
assert!(scrubber.is_empty()); // nothing was registered, and the scrubber is still usable
```

- It finds each registered secret as written and in its Rust `Debug`-escaped form (`"` as `\"`, a newline as `\n`).
- **Limit:** it finds only those two forms of a secret you registered. A secret that was base64- or URL-encoded, truncated or split
  across lines before it reached the text is not found. It cannot redact a value it was never told about.
- If you would rather drop a whole message than edit it, `clean_or_drop(&str)` returns a `String`: the message unchanged when no secret is in it,
  and `<redacted>: the message quoted a secret value` when one is.
- **Binary secrets** (bytes that are not valid UTF-8) are refused with `RegisterError::NotUtf8`: the scrubber cleans text, so it
  could never find them as written. If such a secret reaches your logs as hex or base64, register that encoded form as its own
  `Secret<String>`.

A startup pattern that registers several secrets and keeps going when one is refused:

```rust
use redactant::{Scrubber, Secret};

let secrets = [
    Secret::new(String::from("s3cr3t-token")),
    Secret::new(String::from("abc")), // too short
    Secret::new(String::from("another-long-secret")),
];
let mut scrubber = Scrubber::new();
let mut problems = Vec::new();
for (i, secret) in secrets.iter().enumerate() {
    if let Err(e) = scrubber.register(secret) {
        problems.push(format!("secret #{i}: {e}")); // `RegisterError` implements Display and Debug
    }
}
assert_eq!(scrubber.len(), 2);
assert_eq!(problems.len(), 1);
```

## Tell two log lines apart without showing the secret

A fingerprint is a short, keyed tag (the first 4 bytes of HMAC-SHA-256): the same secret under the same key gives the
same tag.

```rust
use redactant::{FingerprintKey, Secret};

// EXAMPLE ONLY: do not copy this literal. Load your real key at startup (see below).
let key = FingerprintKey::new(b"a-key-of-at-least-16-bytes").expect("key long enough");
let a = Secret::new(String::from("s3cr3t-token"));
let b = Secret::new(String::from("s3cr3t-token"));
assert_eq!(a.fingerprint(&key), b.fingerprint(&key));
assert_eq!(a.fingerprint(&key).to_string().len(), 11); // "fp:" and 8 hex characters
```

`fingerprint` needs a `Secret<T>` whose `T` is bytes (`AsRef<[u8]>`, such as `String` or `Vec<u8>`).

- `FingerprintKey::new` takes the key as `&[u8]` and returns `Result<FingerprintKey, KeyError>` (`KeyError` implements `std::error::Error`), and
  `fingerprint` returns a `Fingerprint` that you can print and compare with `==`. The key bytes are used as written:
  no hex decoding and no trimming.
- `key.tag(bytes)` gives the same tag as `fingerprint` on a `Secret` holding those bytes.
- The key must be at least 16 bytes and must stay the same across restarts if you want tags to match across time. Different
  keys give different tags, so tags do not link across systems.
- **Where the key comes from:** generate it once from a cryptographic random source (for example `openssl rand -hex 32`; any
  bytes work, this crate does not interpret them), keep it in an environment variable or your secret store, and never commit
  it. Read it into a `Secret` first, so it is blank in your own logs too, and pass its bytes to `FingerprintKey::new`.
- **Rotation:** changing the key changes every tag, so lines logged before and after a rotation will not match. Rotate on a
  schedule you can live with, or not at all.
- The tag is 4 bytes on purpose, so **two different secrets can share a tag**: "same tag" is a hint, not proof, and the tag
  is not a security boundary. Keyed, so a leaked log cannot be tested against guesses without the key.

## Show a whole record, field by field

Enable the feature: `redactant = { version = "0.1", features = ["derive"] }` (features combine: `["serde", "derive"]`).
`#[derive(Redact)]` works on structs
(named, tuple or unit), enums and generic types, not unions. It changes only what `redacted()` prints: it does not touch
`Debug` or `Serialize`, so deriving those on the same type still shows every field that is not a `Secret`. It asks every field to
say what it may reveal, and `redacted()` then prints the record safely:

(In the examples below, lines that start with `# ` only let this README run as a test: leave them out of your code.)

```rust
# #[cfg(feature = "derive")]
# fn main() {
use redactant::{Redact, Secret};

#[derive(Redact)]
struct Login {
    #[redact(keep)]
    role: String,
    #[redact(fingerprint)]
    email: String,
    #[redact]
    note: String,
    password: Secret<String>, // a `Secret` field needs no attribute
}

let login = Login {
    role: "admin".into(),
    email: "a@example.com".into(),
    note: "called twice".into(),
    password: Secret::new("s3cr3t-token".into()),
};
assert_eq!(
    login.redacted().to_string(),
    r#"role="admin", email=<redacted>, note=<redacted>, password=<redacted>"#
);
# }
# #[cfg(not(feature = "derive"))]
# fn main() {}
```

- `keep` shows the value, printed with `Debug` (`id=42`, `roles=["admin"]`, and `Some("x")` or `None` for a kept `Option`). The type must implement the marker trait `Keep`:
  primitives and `String` do, so do `Option`, `Vec`, arrays, references and tuples (up to four) of them, `Secret<T>` never
  does, and your own type opts in with `impl redactant::Keep for MyId {}` (it must be `Debug`, and with the `serde`
  feature also `Serialize`; any crate in your build that turns `serde` on adds that requirement). Fields print in the order they are declared.
- `fingerprint` shows the keyed tag when you print with `redacted_with(Context::with_key(&key))`, and `<redacted>` without a
  key. The field's type must be bytes (`AsRef<[u8]>`, such as `String`), which a `Secret` is not: `fingerprint` on a
  `Secret<..>` field does not compile. Nor does it compile on any other field that is not bytes, such as a `u64` or a
  `Vec<String>`, whether the field's attribute or the struct default asks for it.
- To show a secret's tag, give the record a `redactant::Fingerprint` field, fill it with `secret.fingerprint(&key)` and
  mark it `#[redact(nested)]` (`Fingerprint` implements `Redact`). Unlike a `fingerprint` field, that stored tag prints
  even without a key (plain `redacted()` shows it), and it does not follow a later change to the secret.
- `redact` withholds the value, whatever its type.
- On an enum the variant name is always printed, as part of the field's path, so do not put anything secret in a name. Put
  the attributes on each variant's fields; `#[redact(default = ...)]` can go on a variant too. A default never applies to a
  field written as `Secret<..>`, which stays `<redacted>` (an `Option` or `Vec` of secrets is different; see `nested` below).
- For structured logs (feature `serde`), `serde_view` gives a value you can serialize, for example
  `serde_json::to_string(&value.serde_view(Context::with_key(&key)))`; use `Context::without_key()` if you have no key.
  It is a method of the `redactant::Redact` trait, so `use redactant::Redact;`. The result is one flat map from field
  path to what `redacted_with` the same context would show, with kept fields as their own values. This is why a `Keep`
  type must be `Serialize`. A kept `None` is `null`, a tag is a string, and what prints nothing has no key in the map.
  Keys come out in the order the text prints them. For a record with a kept `Option` field `kept` that is `None` and a
  `fingerprint` field `fp`, printed without a key: `{"kept":null,"fp":"<redacted>"}`.
- `nested` describes a field whose type also implements `Redact`, including an `Option`, `Vec`, array or map of such types,
  and the key reaches the fields inside, which print under the
  field's name (`primary.country`). A field written as `Secret<..>` needs no attribute (the derive goes by the name
  `Secret`, so a type alias or a renamed import needs `#[redact]` or `#[redact(nested)]`); a `Vec<Secret<..>>` or
  `Option<Secret<..>>` needs `#[redact(nested)]`, or else takes the struct default; so does a map whose values are
  secrets (`tokens["north"]=<redacted>`). `Some` prints as the value itself would; `None` and an empty list or map print nothing.
  The maps are `BTreeMap` and `HashMap`: keys are shown (`by_region["north"]`), so the key type must be `Keep` (and also `Ord` for a `BTreeMap`, or
  `Eq + Hash` for a `HashMap`). A `HashMap` prints its entries sorted by the keys' `Debug` text. A map is not `Keep`, and
  a `String` value is not `Redact`, so a map of plain values (labels, say) can be neither `keep` nor `nested`: `redact`
  it, or give its values a type of your own that derives `Redact`.
- Any other field with no attribute is a compile error, unless the struct says `#[redact(default = "redact")]` or
  `#[redact(default = "fingerprint")]`.

With a key, nested records, an `Option` and a map:

```rust
# #[cfg(feature = "derive")]
# fn main() {
use redactant::{Context, Fingerprint, FingerprintKey, Redact, Secret};
use std::collections::BTreeMap;

#[derive(Redact)]
struct Address {
    #[redact(keep)]
    country: String,
    #[redact]
    street: String,
}

#[derive(Redact)]
struct User {
    #[redact(keep)]
    id: u64,
    #[redact(fingerprint)]
    email: String,
    #[redact(nested)]
    addresses: Vec<Address>,
    #[redact(nested)]
    codes: Vec<Secret<String>>,
    password: Secret<String>,
    #[redact(nested)]
    old_password: Option<Secret<String>>,
    #[redact(nested)]
    new_password: Option<Secret<String>>,
    #[redact(nested)]
    by_region: BTreeMap<String, Address>,
    #[redact(keep)]
    reason: Option<String>,
    #[redact(nested)]
    primary: Address,
    #[redact(nested)]
    password_tag: Fingerprint,
}

// EXAMPLE ONLY: load the real key at startup, into a `Secret`, and pass its bytes.
let key_text = Secret::new(String::from("a-key-of-at-least-16-bytes"));
let key = FingerprintKey::new(key_text.expose().as_bytes()).expect("key long enough");

let user = User {
    id: 42,
    email: "a@example.com".into(),
    addresses: vec![Address { country: "NL".into(), street: "1 Example Lane".into() }],
    codes: vec![Secret::new("s3cr3t-code".into())],
    password: Secret::new("s3cr3t-password".into()),
    old_password: Some(Secret::new("s3cr3t-old".into())),
    new_password: None, // prints nothing
    by_region: BTreeMap::from([("north".into(), Address { country: "NO".into(), street: "2 Example Road".into() })]),
    reason: Some("moved".into()),
    primary: Address { country: "SE".into(), street: "3 Example Way".into() },
    password_tag: Secret::new(String::from("s3cr3t-password")).fingerprint(&key),
};
let line = user.redacted_with(Context::with_key(&key)).to_string();
let tag = key.tag(b"a@example.com");
let password_tag = key.tag(b"s3cr3t-password");
assert_eq!(
    line,
    format!(
        r#"id=42, email={tag}, addresses[0].country="NL", addresses[0].street=<redacted>, codes[0]=<redacted>, password=<redacted>, old_password=<redacted>, by_region["north"].country="NO", by_region["north"].street=<redacted>, reason=Some("moved"), primary.country="SE", primary.street=<redacted>, password_tag={password_tag}"#
    )
);
// The stored tag needs no key to print.
assert!(user.redacted().to_string().ends_with(&format!("password_tag={password_tag}")));
# }
# #[cfg(not(feature = "derive"))]
# fn main() {}
```

## serde (opt in)

Enable the feature: `redactant = { version = "0.1", features = ["serde"] }`, and add `serde = { version = "1", features = ["derive"] }` yourself; the
examples also use `serde_json = "1"`. `Deserialize` for a `Secret<T>` needs `T` to be `Deserialize` and bytes (`AsRef<[u8]>`):
a `Secret<String>` reads from a JSON string, a `Secret<Vec<u8>>` from a JSON array of numbers.

- `Serialize` on a `Secret` writes `"<redacted>"`, not the value, so the `Secret` fields of a config struct stay out of
  its JSON. The other fields serialize as usual. To write a real value you must ask for it with `serialize_with`, as below.
- `Deserialize` reads the real value into a `Secret`. The error from reading a `Secret` value never includes the input.
  Errors from the rest of your struct (another field, an unknown field) are the format's own and may quote what they
  read, including a secret pasted into the wrong place. The secrets in that config are not loaded at that point, so a
  `Scrubber` cannot help: log that loading failed and where (file, line, column), not the error's text.
- **A serialize-then-deserialize round trip cannot carry the secret.** Reading the written `"<redacted>"` back is an error (not
  a silent secret whose value is the word `<redacted>`), because the real value was dropped when it was written. Serialize the
  real value yourself with `expose()` if you really need to persist it.

```rust
use redactant::Secret;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Config {
    host: String,
    token: Secret<String>,
}

let cfg: Config = serde_json::from_str(r#"{"host":"h","token":"s3cr3t-token"}"#).unwrap();
let written = serde_json::to_string(&cfg).unwrap();
assert_eq!(written, r#"{"host":"h","token":"<redacted>"}"#);
assert!(serde_json::from_str::<Config>(&written).is_err()); // the round trip fails loudly
```

### Persisting a config that holds a secret

Best: do not. Keep the real secret in an environment variable or secret store, load it at startup, and write the config
without it. If you must write the real value to a file, say so explicitly with `serialize_with` and `expose()`, and protect
that file as you would the secret itself. Never log a struct written this way, and note that the JSON buffer holds the
plaintext and is not wiped for you:

```rust
use redactant::Secret;
use serde::{Deserialize, Serialize};

fn write_real_value<S: serde::Serializer>(secret: &Secret<String>, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(secret.expose()) // the one place this config writes the plaintext
}

#[derive(Serialize, Deserialize)]
struct Stored {
    #[serde(serialize_with = "write_real_value")]
    token: Secret<String>,
}

let stored = Stored { token: Secret::new(String::from("s3cr3t-token")) };
let json = serde_json::to_string(&stored).unwrap();
assert_eq!(json, r#"{"token":"s3cr3t-token"}"#);
let back: Stored = serde_json::from_str(&json).unwrap();
assert_eq!(back.token.expose(), "s3cr3t-token");
```

## What it does not do

Encrypt or store secrets (that is SecretAnt's job), lock memory, guess which strings are secrets, or redact values it was
never told about. Zeroizing on drop wipes the buffer the `Secret` owns; copies you made with `expose()` are yours to manage, and so is
everything that held the value before it reached the `Secret` (the config file text, parser buffers, environment
variables, a `String` that was reallocated while it grew).

Licensed under either of the Apache License, Version 2.0 (`LICENSE-APACHE`) or the MIT licence (`LICENSE-MIT`), at your
option.
