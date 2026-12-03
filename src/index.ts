// SPDX-License-Identifier: Apache-2.0
export * from "./core.js";
export * from "./payment.js";
import { createClient, integer, text, validateAction, reviewAndExecute, ProximusError, type ClientOptions, type RequestOptions, type Reviewer, type ReviewAction } from "./core.js";
export interface NearIntent {
 requestId: string; origin: string; originAsset: string; destinationAsset: string; amount: string | bigint;
 recipient: string; refundTo: string; depositAddress: string; deadline: string; slippageBps: number;
}
/** Review the exact ORIGIN_CHAIN deposit quote before an application submits its transfer. */
export function nearIntentAction(input: NearIntent): ReviewAction {
 const amount = integer(input.amount, "amount");
 if (amount === "0" || !Number.isInteger(input.slippageBps) || input.slippageBps < 0 || input.slippageBps > 10000 || !/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$/.test(input.deadline) || (!Number.isFinite(Date.parse(input.deadline)) || new Date(input.deadline).toISOString().replace(".000Z", "Z") !== input.deadline || Number(input.deadline.slice(0,4)) < 1970)) throw new ProximusError("Invalid amount, slippage or UTC deadline.", "VALIDATION");
 return validateAction({ request_id: input.requestId, origin: input.origin, network: "agent", action_type: "agent_action", payload: {
 protocol: "near_intents", operation: "deposit", origin_asset: text(input.originAsset, "origin asset"), destination_asset: text(input.destinationAsset, "destination asset"), amount,
 recipient: text(input.recipient, "recipient"), refund_to: text(input.refundTo, "refund address"), deposit_address: text(input.depositAddress, "deposit address"), deadline: input.deadline, slippage_bps: input.slippageBps } });
}
export function reviewAndSubmitIntent<T>(input: NearIntent, reviewer: Reviewer, submit: (action: ReviewAction) => Promise<T>, options?: RequestOptions) {
 return reviewAndExecute(nearIntentAction(input), reviewer, action => {
  if (Date.parse(String(action.payload.deadline)) <= Date.now()) throw new ProximusError("Quote expired. Request and review a new quote.", "EXPIRED_QUOTE");
  return submit(action);
 }, options);
}
export function createNearIntentsClient(options: ClientOptions) {
 const client = createClient(options);
 return Object.freeze({ ...client, reviewIntent: (input: NearIntent, options?: RequestOptions) => client.review(nearIntentAction(input), options) });
}

/** Native NEAR transfer intent. The application must submit these exact fields. */
export function nearTransferAction(input: {requestId: string; origin: string; network: "mainnet" | "testnet"; sender: string; recipient: string; yoctoNear: string | bigint}): ReviewAction {
 if (!["mainnet", "testnet"].includes(input.network) || ![input.sender,input.recipient].every(a=>/^(?:[a-z0-9]+[-_.])*[a-z0-9]+$/.test(a)&&a.length>=2&&a.length<=64)) throw new ProximusError("Invalid NEAR account or network.", "VALIDATION");
 const amount=integer(input.yoctoNear,"yoctoNEAR");if(amount==="0")throw new ProximusError("Transfer amount must be positive.","VALIDATION");
 return validateAction({request_id:input.requestId,origin:input.origin,network:"agent",action_type:"agent_action",account:input.sender,context:{near_network:input.network},payload:{protocol:"near_transfer",recipient:input.recipient,amount}});
}
