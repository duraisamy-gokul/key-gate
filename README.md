# keygate

Software licensing for Rust, with an offline root of trust.

keygate licenses *something identified by an id* — a device, a user, a seat, anything.
It gives you:

- **Two-layer key chain** — an offline **root** key signs an **intermediate certificate**;
  the server's intermediate key signs per-id **licence tokens**. The client embeds only the
  root public key and verifies the whole chain offline with `LicenceService::verify`.
- **Licensing engine** — `LicenceService` with register / activate / renew / revoke /
  heartbeat. Give it a database URL (Postgres or SQLite); keygate creates and manages its
  own `keygate_*` tables.
- **Free-form metadata** — attach any key/value data to a registration (server-side only)
  or sign it into the token (`token_meta`).
- **Generic permissions** — a `Perms(u32)` bitset; your app decides what each bit means.
- **Optional device fingerprint** — if you want to bind to hardware, `Fingerprint` hashes
  a quorum of hardware signals into a stable id that tolerates a few hardware changes.

All signatures are Ed25519.

## Install

```toml
[dependencies]
keygate = { git = "https://github.com/duraisamy-gokul/key-gate", tag = "v0.1.0" }
```

keygate is async and expects a Tokio runtime.

## Server

```rust
use keygate::{ActivateRequest, Config, LicenceService, Perms, RegisterRequest};

let svc = LicenceService::connect(Config {
    database_url: "postgres://user:pass@localhost/licences".into(), // or sqlite://file.db?mode=rwc
    product: "MY-APP".into(),
    root_public_key: env("ROOT_PUBLIC_KEY"),
    intermediate_signing_key: env("INTERMEDIATE_SIGNING_KEY"),
    intermediate_cert: env("INTERMEDIATE_CERT"),
    intermediate_kid: env("INTERMEDIATE_KID"),
}).await?;

// `id` is whatever you license. `meta` is free-form, stored server-side only.
svc.register(RegisterRequest {
    id: "202c4dd20e444045".into(),
    meta: [("label".into(), "DESK-1".into()), ("customer".into(), "cust-1".into())].into(),
}, now).await?;

// `token_meta` is signed into the licence and readable by the client — no secrets/PII.
let licence = svc.activate(ActivateRequest {
    id: "202c4dd20e444045".into(),
    perms: Perms::from_bits(0b11),
    validity_secs: 365 * 86_400,
    nonce: "n1".into(),
    token_meta: [("plan".into(), "pro".into())].into(),
}, now).await?;
```

For local development, `LicenceService::connect_dev("sqlite::memory:", "MY-APP")` generates
throwaway keys. Never use it in production: keys change on every start.

## Client

```rust
use keygate::LicenceService;

let verified = LicenceService::verify(&licence, ROOT_PUBLIC_KEY, &my_id, now, &revoked_kids)?;
if verified.claims.perms.contains_bit(1 << 0) { /* feature enabled */ }
```

To bind to hardware, compute the id with `Fingerprint::from_raw(salt, signals).device_id()`.
The salt is supplied by your application at runtime — pick one per product and keep it out
of source control.

## Security model

keygate follows Kerckhoffs's principle: the algorithm is public; the only secret that
matters is the **root private key**, which should live on an offline machine and only be
used to sign intermediate certificates. Compromised intermediates can be revoked by `kid`
(`revoke_intermediate`) and rotated without shipping a new client build.

keygate verifies licences. It does not, by itself, stop someone from patching the check
out of your binary — tamper resistance is the consuming application's responsibility.

**Never commit** root or intermediate private keys, signed production certificates, or
your fingerprint salt.

## License

MIT — see [LICENSE](LICENSE).
