# SPDX-License-Identifier: Apache-2.0
from dataclasses import dataclass
from datetime import datetime, timezone
from .core import Action, Client, integer, invalid, text, review_and_execute

@dataclass
class NearIntent:
    request_id: str
    origin: str
    origin_asset: str
    destination_asset: str
    amount: str
    recipient: str
    refund_to: str
    deposit_address: str
    deadline: str
    slippage_bps: int

def near_intent_action(p: NearIntent) -> Action:
    amount = integer(p.amount, "amount")
    if amount == "0" or type(p.slippage_bps) is not int or not 0 <= p.slippage_bps <= 10000:
        invalid("Invalid amount or slippage.")
    try:
        deadline = datetime.strptime(p.deadline, "%Y-%m-%dT%H:%M:%SZ")
        if deadline.year < 1970 or deadline.strftime("%Y-%m-%dT%H:%M:%SZ") != p.deadline:
            raise ValueError()
    except (ValueError, TypeError):
        invalid("Use a UTC deadline in YYYY-MM-DDTHH:MM:SSZ format.")
    payload = {"protocol": "near_intents", "operation": "deposit", "amount": amount, "deadline": p.deadline, "slippage_bps": p.slippage_bps}
    for key in ("origin_asset", "destination_asset", "recipient", "refund_to", "deposit_address"):
        payload[key] = text(getattr(p, key), key)
    return Action(p.request_id, "agent", "agent_action", p.origin, payload).validated()

def review_and_submit_intent(p: NearIntent, reviewer, submit, *, cancel=None):
    def execute(action, review):
        deadline = datetime.strptime(action.payload["deadline"], "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=timezone.utc)
        if deadline <= datetime.now(timezone.utc):
            invalid("Quote expired. Request and review a new quote.")
        return submit(action)
    return review_and_execute(near_intent_action(p), reviewer, execute, cancel=cancel)

class NearIntentsClient(Client):
    def review_intent(self, p: NearIntent, *, cancel=None):
        return self.review(near_intent_action(p), cancel=cancel)


def near_transfer_action(*, request_id, origin, network, sender, recipient, yocto_near):
    import re
    if network not in ("mainnet", "testnet") or not all(isinstance(a, str) and 2 <= len(a) <= 64 and re.fullmatch(r"(?:[a-z0-9]+[-_.])*[a-z0-9]+", a) for a in (sender, recipient)):
        invalid("Invalid NEAR account or network.")
    amount = integer(yocto_near, "yoctoNEAR")
    if amount == "0":
        invalid("Transfer amount must be positive.")
    return Action(request_id, "agent", "agent_action", origin, {"protocol": "near_transfer", "recipient": recipient, "amount": amount}, account=sender, context={"near_network": network}).validated()
