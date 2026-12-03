# Changelog

## 0.2.0-alpha.5 - 2026-12-03

- Add matching payment fee estimates and guarded provider execution in Python, Go and Rust.
- Verify exact cross-language amounts, quote expiry, reserve limits and one-time execution with shared fixtures.

- Add `estimatePaymentFees` with exact atomic-unit totals, a decreasing effective service fee, partner fees and a network-cost reserve.
- Add `prepareAndExecutePayment` to compose a payment with an existing provider, review the final action and invoke execution once after authorization. Expired provider quotes, incomplete checks and changed actions stop execution.
- Add `reconcilePaymentGas` to calculate the unused reserve. Collection and refunds remain the payment provider's responsibility.

## 0.2.0-alpha.4

- Require bound decisions and one-time execution claims in every signing and payment helper.
- Add backend authorization and current security capabilities in all four languages.
- Require chain-state coverage by default for Solana protected execution.
- Clarify copyright and integration rights.


## 0.2.0-alpha.3

- Simplified installation and protected execution guidance across all languages.
- Added contributor links and removed internal release notes from package documentation.
- JavaScript packages use the `@proximuslabs` npm scope.

## 0.2.0-alpha.2

Initial NEAR Intents deposit review helpers in four languages.

## 0.2.0-alpha.2

- Add protected execution claims, binding and expiry checks in four languages
- Add fee capability, quote, settlement and execution report methods
- Preserve backend context and add regression coverage for failed authorization
