// SPDX-License-Identifier: Apache-2.0
package proximus

import (
	"context"
	"time"
)

type NearIntent struct {
	RequestID        string `json:"request_id"`
	Origin           string `json:"origin"`
	OriginAsset      string `json:"origin_asset"`
	DestinationAsset string `json:"destination_asset"`
	Amount           string `json:"amount"`
	Recipient        string `json:"recipient"`
	RefundTo         string `json:"refund_to"`
	DepositAddress   string `json:"deposit_address"`
	Deadline         string `json:"deadline"`
	SlippageBps      int    `json:"slippage_bps"`
}

func NearIntentAction(p NearIntent) (Action, error) {
	if e := integer(p.Amount, ""); e != nil {
		return Action{}, e
	}
	deadline, e := time.Parse("2006-01-02T15:04:05Z", p.Deadline)
	if e != nil || deadline.Year() < 1970 || deadline.Format("2006-01-02T15:04:05Z") != p.Deadline || p.Amount == "0" || p.SlippageBps < 0 || p.SlippageBps > 10000 {
		return Action{}, invalid("Invalid amount, slippage or UTC deadline.")
	}
	payload := map[string]any{"protocol": "near_intents", "operation": "deposit", "amount": p.Amount, "deadline": p.Deadline, "slippage_bps": p.SlippageBps}
	for key, value := range map[string]string{"origin_asset": p.OriginAsset, "destination_asset": p.DestinationAsset, "recipient": p.Recipient, "refund_to": p.RefundTo, "deposit_address": p.DepositAddress} {
		if e := text(value, key, 256); e != nil {
			return Action{}, e
		}
		payload[key] = value
	}
	return (Action{RequestID: p.RequestID, Origin: p.Origin, Network: "agent", ActionType: "agent_action", Payload: payload}).snapshot()
}
func (c *Client) ReviewIntent(ctx context.Context, p NearIntent) (Review, error) {
	a, e := NearIntentAction(p)
	if e != nil {
		return Review{}, e
	}
	return c.Review(ctx, a)
}
func ReviewAndSubmitIntent[T any](ctx context.Context, p NearIntent, reviewer Reviewer, submit func(context.Context, Action) (T, error)) (Review, T, error) {
	a, e := NearIntentAction(p)
	if e != nil {
		var zero T
		return Review{}, zero, e
	}
	return ReviewAndExecute(ctx, a, reviewer, func(ctx context.Context, a Action, _ Review) (T, error) {
		deadline, e := time.Parse("2006-01-02T15:04:05Z", a.Payload["deadline"].(string))
		if e != nil || !deadline.After(time.Now()) {
			var zero T
			return zero, invalid("Quote expired. Request and review a new quote.")
		}
		return submit(ctx, a)
	})
}
