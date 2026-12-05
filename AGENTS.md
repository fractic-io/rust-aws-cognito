# fractic-aws-cognito

Thin wrapper over the AWS Cognito SDK: `CognitoUtil` (operations on a
user's attributes), `CognitoCtxView` (the env vars a consumer provides),
typed errors. `src/lib.rs` → `context.rs` (`define_ctx_view!`), `errors.rs`,
`util.rs`.
