// SPDX-License-Identifier: Apache-2.0
package proximus

type NearTransfer struct {
	RequestID string
	Origin    string
	Network   string
	Sender    string
	Recipient string
	YoctoNear string
}

func NearTransferAction(input NearTransfer) (Action, error) {
	if !oneOf(input.Network, "mainnet", "testnet") || len(input.Sender) < 2 || len(input.Sender) > 64 || len(input.Recipient) < 2 || len(input.Recipient) > 64 || !match(`^(?:[a-z0-9]+[-_.])*[a-z0-9]+$`, input.Sender) || !match(`^(?:[a-z0-9]+[-_.])*[a-z0-9]+$`, input.Recipient) || input.YoctoNear == "0" {
		return Action{}, invalid("Invalid native NEAR transfer.")
	}
	if e := integer(input.YoctoNear, ""); e != nil {
		return Action{}, e
	}
	return (Action{RequestID: input.RequestID, Network: "agent", ActionType: "agent_action", Origin: input.Origin, Account: input.Sender, Payload: map[string]any{"protocol": "near_transfer", "recipient": input.Recipient, "amount": input.YoctoNear}, Context: map[string]any{"near_network": input.Network}}).snapshot()
}
