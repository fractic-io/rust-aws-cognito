# fractic-aws-cognito

A wrapper over the AWS Cognito SDK. `CognitoUtil` works on one user pool and
has one operation, which deletes the email attribute of a user.

## Use

```rust,no_run
use fractic_aws_cognito::CognitoUtil;

# async fn example(ctx: &dyn fractic_aws_cognito::CognitoCtxView) -> Result<(), fractic_server_error::ServerError> {
let cognito = CognitoUtil::new(ctx).await?;

cognito.delete_email_for_user("0b7c2f6e-41d3-4a58-9e0a-5d1f8c3b2a17").await?;
# Ok(())
# }
```

`ctx` is the application's context (see "Context"). `delete_email_for_user`
takes the value of a user's `sub` attribute. It succeeds without changing
anything when the pool has no user with that value.

### Context

`CognitoUtil::new` takes the context as a `&dyn CognitoCtxView`. The view
needs two environment variables: `COGNITO_REGION`, the AWS region of the user
pool, and `COGNITO_USER_POOL_ID`. A context declared with `define_ctx!` from
`fractic-context` declares the variables and lists the view:

```rust,no_run
use fractic_aws_cognito::CognitoUtil;
use fractic_context::define_ctx;

define_ctx!(
    name: Ctx,
    env {
        COGNITO_REGION: String,
        COGNITO_USER_POOL_ID: String,
    },
    secrets {},
    deps {},
    views {
        fractic_aws_cognito::CognitoCtxView,
    }
);

# async fn example() -> Result<(), fractic_server_error::ServerError> {
let ctx = Ctx::init().await?;
let cognito = CognitoUtil::new(&*ctx).await?;
# Ok(())
# }
```

`Ctx::init` reads the variables from the environment. The SDK client is built
on first use, with the credentials of the default AWS provider chain, and
every `CognitoUtil` built from one context shares it.

`CognitoBackend` is the seam between the util and the SDK, which a test
swaps: in the test builds of the crate that declares the context,
`ctx.override_cognito_backend(..)` takes an `Arc` of another implementation
to use in place of the SDK client.

## Status

Beta. The interface is the crate root: every public name is imported as
`fractic_aws_cognito::<Name>`. It can still change between versions.
