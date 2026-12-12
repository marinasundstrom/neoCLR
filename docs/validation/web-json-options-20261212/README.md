# Application JSON settings — 2026-12-12

The native Neo.Web tests exercised two applications with alternating requests.
Ordered configuration callbacks enabled indentation in one application while
the other retained compact defaults. The isolation test passed on both runs.

Built with stable Raven main `544e0ed8a0f142596aad375d36778e46787817e0`
and the native capacity change in 09903f079 after the previous selection limit
blocked compilation. Used `scripts/validate-neo-web.py --mode native --component tests`
with local compilation timeouts extended to 2,400 seconds overall and 2,100
seconds per build command. The API snapshot check passed.

The [first execution](initial.log) passed 16 of 17 tests. The live HTTP text
request timed out. Running the same executable with
`env -i PATH=/usr/bin:/bin DOTNET_ENVIRONMENT=Production target/web-json-20261212/v3/tests/app`
[passed all 17](retry.log). The cause of the timeout remains unconfirmed.

Executable SHA-256 `87e990f65690c9a94ae66447fe360845de54d91b44d3cb1f7bfc0254d9547a06`.
