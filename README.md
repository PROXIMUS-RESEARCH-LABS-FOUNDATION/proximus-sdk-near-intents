# Proximus NEAR Intents SDK

Review NEAR transfers and verified NEAR Intents deposit quotes before moving funds. Create an API key in your PROXIMUS dashboard, install the SDK and connect to the hosted API.

## Install

Version `0.2.0-alpha.5`, Python `0.2.0a5`, Apache-2.0. Create a key in your PROXIMUS dashboard and use the public package instructions in [SDK installation](https://www.proximus.sh/documentation/sdk-installation). Never install an unverified lookalike package.

```sh
npm install @proximuslabs/sdk-near-intents@0.2.0-alpha.5
```

The same release is available directly from PROXIMUS:

```sh
npm install https://www.proximus.sh/sdk/proximuslabs-sdk-near-intents-0.2.0-alpha.5.tgz
```

The installed client connects to `https://api.proximus.sh`. Customers do not deploy the security engine or clone this repository.

## TypeScript and JavaScript

```ts
import { createNearIntentsClient, reviewAndSubmitIntent } from "@proximuslabs/sdk-near-intents";
const client = createNearIntentsClient({ apiKey: process.env.PROXIMUS_API_KEY! });
const intent = {
  requestId: crypto.randomUUID(), origin: "https://your-app.example",
  originAsset: "nep141:wrap.near", destinationAsset: "nep141:eth.omft.near",
  amount: "100000000000000000000000", recipient: "VERIFIED_DESTINATION_ADDRESS",
  refundTo: "alice.near", depositAddress: "VERIFIED_QUOTE_DEPOSIT_ADDRESS",
  deadline: "2099-01-01T00:00:00Z", slippageBps: 100,
};
const review = await client.reviewIntent(intent);
console.log(review.verdict);
// In your backend, use reviewAndSubmitIntent(intent, action => client.authorize(action), submitTransfer).
// submitTransfer must use the reviewed action, independent wallet idempotency,
// your user's approval and current provider quote. Never transfer this example.
```

For Next.js, construct the client inside a server route. Keep the API key out of client components. The browser sends the requested action to your authenticated backend, which derives the final quote and transfer parameters.

## Input fields

| Field | Contract |
| --- | --- |
| requestId / request_id | Stable review ID, 1-128 ASCII letters, digits, underscores or dashes |
| origin | Your application's HTTP(S) origin |
| originAsset / origin_asset | 1Click source asset ID |
| destinationAsset / destination_asset | 1Click destination asset ID |
| amount | Positive decimal integer string in source token base units, maximum 78 digits |
| recipient | Final destination address |
| refundTo / refund_to | Refund address from the verified quote request |
| depositAddress / deposit_address | Deposit address from the verified quote response |
| deadline | UTC timestamp, `YYYY-MM-DDTHH:MM:SSZ`, use the actual quote expiry |
| slippageBps / slippage_bps | Integer from 0 to 10000, 100 is 1 percent |

`nearIntentAction` validates and snapshots the request. `reviewAndSubmitIntent` rejects challenge, block, invalid or mismatched reviews and rechecks expiry before invoking your callback. The callback is not automatically idempotent. Persist your own transfer identity before broadcasting. A returned review is not proof of on-chain execution or successful settlement.

Python exports `NearIntent`, `NearIntentsClient`, `near_intent_action` and `review_and_submit_intent`. Go exports `NearIntent`, `NearIntentAction`, `Client.ReviewIntent` and `ReviewAndSubmitIntent`. Rust exports `NearIntent`, `near_intent_action`, `Client::review_intent` and `review_and_submit_intent`. Native package sources and examples are in `python`, `go` and `rust`.

## Protect an action

Use `protectAndExecute` in JavaScript or TypeScript, `protect_and_execute` in Python or Rust, or `ProtectAndExecute` in Go to review an action before calling your signer or payment provider. The SDK proceeds only when the action is allowed, its required checks completed and its execution authorization is current. Blocked, incomplete and expired reviews stop execution.

Use the returned execution ID for your provider's idempotency key. Retrieve the provider result before retrying an uncertain payment.

See the [integration guide](https://www.proximus.sh/documentation/security-protected-execution) for setup, examples and supported checks. Each review shows which checks completed and whether the action can proceed.

## Transport

Scoped server API keys only. `review:write` submits a review, `reviews:read` retrieves one and `security:execute` authorizes execution. The default origin is `https://api.proximus.sh`. Self-hosted HTTPS origins and local loopback HTTP are supported. Redirects and automatic retries are disabled. Reuse the same review ID and exact body after an uncertain response. Poll the external provider separately for swap settlement.

## Contributing

Bug reports, examples and pull requests are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) to get started and [SECURITY.md](SECURITY.md) to report a vulnerability.

## License

Copyright 2026 PROXIMUS Research Labs Foundation. The SDK is licensed under Apache 2.0, which permits integration, modification and commercial use subject to its terms. The license grants permission to use the code, it does not transfer copyright or grant rights to PROXIMUS trademarks. Hosted services have separate access and pricing terms. See [LICENSE](LICENSE) and [NOTICE](NOTICE).

## Payment fee estimates

Use `estimatePaymentFees` to calculate the PROXIMUS curve, partner fees and a network-cost reserve in exact atomic units. `prepareAndExecutePayment` calls your existing provider to prepare the complete unsigned payment, reviews that final action and invokes execution once after authorization. Include every fee recipient and amount before review.

The same workflow is available as `estimate_payment_fees` and `prepare_and_execute_payment` in Python and Rust, and `EstimatePaymentFees` and `PrepareAndExecutePayment` in Go. Amounts use integer strings. The estimate does not sign a transaction or collect a payment.

See [payment integration](https://www.proximus.sh/documentation/sdk-payment-integration) for arguments, return values, examples and supported execution responsibilities.
