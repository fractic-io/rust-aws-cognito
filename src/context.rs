use fractic_context::define_ctx_view;

define_ctx_view!(
    name: CognitoCtxView,
    env {
        COGNITO_REGION: String,
        COGNITO_USER_POOL_ID: String,
    },
    secrets {},
    deps_overlay {
        dyn crate::util::CognitoBackend,
    },
    req_impl {}
);

#[cfg(test)]
pub(crate) mod test_ctx {
    use fractic_context::define_ctx;

    define_ctx!(
        name: TestCtx,
        env {
            COGNITO_REGION: String,
            COGNITO_USER_POOL_ID: String,
        },
        secrets {},
        deps {},
        views {
            crate::CognitoCtxView,
        }
    );
}
