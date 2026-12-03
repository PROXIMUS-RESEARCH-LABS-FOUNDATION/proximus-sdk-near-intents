# Proximus NEAR Intents SDK

Use this Python client to connect your application to the hosted PROXIMUS API. Create a dashboard API key and follow the [installation guide](https://www.proximus.sh/documentation/sdk-installation).

## Protect an action

Review the action before calling your signer or payment provider. The protected execution helper proceeds only when the action is allowed and all required checks completed. Blocked, incomplete and expired reviews stop execution.

See the [integration guide](https://www.proximus.sh/documentation/security-protected-execution) for examples and supported checks. Each review shows which checks completed and whether the action can proceed.

## Contract

This package calls the existing PROXIMUS `/v1/review/action` API using `network: agent` and `action_type: agent_action`. It supplies quote context under `payload.protocol: near_intents`. It does not add a native NEAR transaction decoder, guarantee settlement, validate a provider signature, generate signed intents or perform a transfer.

Obtain the quote directly from the official [1Click API](https://docs.agentsonintents.com/integration/distribution-channels/1click-api/quickstart/making-a-request). The API creates a deposit address for non-dry ORIGIN_CHAIN quotes. Your application must independently authenticate the provider response and bind the actual transfer recipient and amount to the reviewed deposit quote. INTENTS and CONFIDENTIAL_INTENTS signing flows are outside this deposit helper.

## Install

Version `0.2.0-alpha.5`, Python `0.2.0a5`, Apache-2.0. Build this repository or install the verified downloads from [SDK installation](https://www.proximus.sh/documentation/sdk-installation). Never install an unverified lookalike package.

```sh
npm install
npm run build
npm test
npm pack
```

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
// For execution, use a backend reviewer that calls client.authorize with a durable executionId.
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

## Transport

Scoped server API keys only. `review:write` submits a review and `reviews:read` retrieves one. The default origin is `https://api.proximus.sh`. Self-hosted HTTPS origins and local loopback HTTP are supported. Redirects and automatic retries are disabled. Reuse the same review ID and exact body after an uncertain response. Poll the external provider separately for swap settlement.

The shared test suite covers exact request values, cross-language fixtures, allow-only execution, mutation protection, malformed responses, redirects, timeouts and cancellation. Tests use local HTTP fixtures, never live swaps.

## Contributing

Examples, documentation improvements and bug reports are welcome. See the repository's [contribution guide](../CONTRIBUTING.md).
