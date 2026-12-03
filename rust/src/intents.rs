// SPDX-License-Identifier: Apache-2.0
use crate::core::*;
use serde::{Deserialize, Serialize};
use serde_json::json;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NearIntent {
    pub request_id: String,
    pub origin: String,
    pub origin_asset: String,
    pub destination_asset: String,
    pub amount: String,
    pub recipient: String,
    pub refund_to: String,
    pub deposit_address: String,
    pub deadline: String,
    pub slippage_bps: u16,
}
fn deadline_seconds(value: &str) -> Result<u64> {
    let b = value.as_bytes();
    if b.len() != 20
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
        || b[19] != b'Z'
        || !b
            .iter()
            .enumerate()
            .all(|(i, c)| matches!(i, 4 | 7 | 10 | 13 | 16 | 19) || c.is_ascii_digit())
    {
        return Err(invalid("Invalid UTC deadline."));
    }
    let n = |start: usize, end: usize| {
        value[start..end]
            .parse::<i64>()
            .map_err(|_| invalid("Invalid UTC deadline."))
    };
    let (year, month, day, hour, minute, second) = (
        n(0, 4)?,
        n(5, 7)?,
        n(8, 10)?,
        n(11, 13)?,
        n(14, 16)?,
        n(17, 19)?,
    );
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    if year < 1970
        || !(1..=12).contains(&month)
        || day < 1
        || day
            > [
                31,
                if leap { 29 } else { 28 },
                31,
                30,
                31,
                30,
                31,
                31,
                30,
                31,
                30,
                31,
            ][(month - 1) as usize]
        || hour > 23
        || minute > 59
        || second > 59
    {
        return Err(invalid("Invalid UTC deadline."));
    }
    let mut days = 0i64;
    for y in 1970..year {
        days += if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) {
            366
        } else {
            365
        };
    }
    for m in 1..month {
        days += [
            31,
            if leap { 29 } else { 28 },
            31,
            30,
            31,
            30,
            31,
            31,
            30,
            31,
            30,
            31,
        ][(m - 1) as usize];
    }
    Ok(((days + day - 1) * 86400 + hour * 3600 + minute * 60 + second) as u64)
}
pub fn near_intent_action(p: &NearIntent) -> Result<Action> {
    integer(&p.amount, None)?;
    deadline_seconds(&p.deadline)?;
    if p.amount == "0" || p.slippage_bps > 10000 {
        return Err(invalid("Invalid amount or slippage."));
    }
    for value in [
        &p.origin_asset,
        &p.destination_asset,
        &p.recipient,
        &p.refund_to,
        &p.deposit_address,
    ] {
        text(value, 256)?;
    }
    action(
        json!({"request_id":p.request_id,"origin":p.origin,"network":"agent","action_type":"agent_action","payload":{"protocol":"near_intents","operation":"deposit","origin_asset":p.origin_asset,"destination_asset":p.destination_asset,"amount":p.amount,"recipient":p.recipient,"refund_to":p.refund_to,"deposit_address":p.deposit_address,"deadline":p.deadline,"slippage_bps":p.slippage_bps}}),
    )
}
impl Client {
    pub fn review_intent(&self, p: &NearIntent, cancel: &Cancellation) -> Result<Review> {
        self.review(&near_intent_action(p)?, cancel)
    }
}
pub fn review_and_submit_intent<T>(
    p: &NearIntent,
    reviewer: impl FnOnce(&Action) -> Result<Review>,
    submit: impl FnOnce(&Action) -> Result<T>,
    cancel: &Cancellation,
) -> Result<(Review, T)> {
    review_and_execute(
        &near_intent_action(p)?,
        reviewer,
        |a, _| {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|_| invalid("Invalid clock."))?
                .as_secs();
            if deadline_seconds(
                a.payload["deadline"]
                    .as_str()
                    .ok_or_else(|| invalid("Missing deadline."))?,
            )? <= now
            {
                return Err(invalid("Quote expired. Request and review a new quote."));
            }
            submit(a)
        },
        cancel,
    )
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct NearTransfer {
    pub request_id: String,
    pub origin: String,
    pub network: String,
    pub sender: String,
    pub recipient: String,
    pub yocto_near: String,
}
pub fn near_transfer_action(input: &NearTransfer) -> Result<Action> {
    let valid_account = |s: &str| {
        s.len() >= 2
            && s.len() <= 64
            && s.split(['.', '-', '_']).all(|part| {
                !part.is_empty()
                    && part
                        .bytes()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
            })
    };
    if !matches!(input.network.as_str(), "mainnet" | "testnet")
        || !valid_account(&input.sender)
        || !valid_account(&input.recipient)
        || input.yocto_near == "0"
    {
        return Err(invalid("Invalid native NEAR transfer."));
    }
    integer(&input.yocto_near, None)?;
    action(
        serde_json::json!({"request_id":input.request_id,"origin":input.origin,"network":"agent","action_type":"agent_action","account":input.sender,"context":{"near_network":input.network},"payload":{"protocol":"near_transfer","recipient":input.recipient,"amount":input.yocto_near}}),
    )
}
