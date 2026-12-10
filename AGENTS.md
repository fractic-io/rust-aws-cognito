# fractic-aws-cognito

Thin wrapper over the AWS Cognito SDK: `CognitoUtil` (operations on a
user's attributes), `CognitoCtxView` (the env vars a consumer provides),
typed errors.

- `src/hdr/mod.rs` is the public interface: it lists every name a client can
  import, and `lib.rs` re-exports it at the crate root. Code can move behind
  it freely; a name added, renamed or removed there changes the interface.
- `README.md` is also the crate's rustdoc front page, and its examples run
  as doctests.
- `CognitoBackend` in `src/util.rs` is the only code that calls the SDK, and
  the part a test replaces. Keep it as close to
  `aws_sdk_cognitoidentityprovider::Client` as possible; logic goes in
  `CognitoUtil`.
