# fractic-aws-cognito

Thin wrapper over the AWS Cognito SDK: `CognitoUtil` (operations on a
user's attributes), `CognitoCtxView` (the env vars a consumer provides),
typed errors.

- `src/hdr/mod.rs` is the public interface: it names every export, and
  clients import them from the crate root. `README.md` is also the rustdoc
  front page, so `cargo test` compiles its examples.
- `CognitoBackend` in `src/util.rs` is the only code that calls the SDK, and
  the part a test replaces. Keep it as close to
  `aws_sdk_cognitoidentityprovider::Client` as possible; logic goes in
  `CognitoUtil`.
