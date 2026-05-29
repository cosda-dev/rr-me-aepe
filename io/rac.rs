#![allow(dead_code)]

use rr_me_aepe_abi::Energy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AepeRacRequest<'a> {
    pub actor_id: &'a str,
    pub action: &'a str,
    pub amount_e: Energy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AepeRacResponse<'a> {
    pub accepted: bool,
    pub verdict_ref: &'a str,
}
