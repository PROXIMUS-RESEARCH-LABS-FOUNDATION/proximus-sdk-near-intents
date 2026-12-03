import {readFileSync} from "node:fs";
import {test} from "node:test";
import assert from "node:assert/strict";
import {nearIntentAction} from "../dist/esm/index.js";
const aliases={"request_id": "requestId", "origin": "origin", "origin_asset": "originAsset", "destination_asset": "destinationAsset", "amount": "amount", "recipient": "recipient", "refund_to": "refundTo", "deposit_address": "depositAddress", "deadline": "deadline", "slippage_bps": "slippageBps"};
const build=input=>nearIntentAction(Object.fromEntries(Object.entries(input).map(([k,v])=>[aliases[k]??k,v])));
const fixture=JSON.parse(readFileSync(new URL("./fixtures/language-contract.json",import.meta.url)));
for(const c of fixture.cases)test(c.name,()=>assert.deepEqual(build(c.input),c.expected));
for(const c of fixture.invalid)test(c.name,()=>assert.throws(()=>build(c.input)));
