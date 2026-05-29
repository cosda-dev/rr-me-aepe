#![no_std]

use serde::{Serialize, Deserialize};

pub type Energy = u64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssetClass {
    Alliha,
    Alliah,
    Alliara,
    Alliava,
    Alliama,
    Alliaca,
    Alliar,
    Alliav,
    Alliam,
    Alliac,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssetStatus {
    Active,
    Depreciating,
    Decayed,
    Liquidated,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AssetKinetics {
    pub cost_init_total: Energy,
    pub depreciation_rate_epoch: f64,
    pub maintenance_interval_epoch: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(bound(deserialize = "'de: 'a"))]
pub struct AssetLifecycle<'a> {
    pub asset_id: &'a str,
    pub class: AssetClass,
    pub owner_header: &'a str,
    pub kinetics: AssetKinetics,
    pub status: AssetStatus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(deserialize = "'de: 'a"))]
pub struct BalanceRequest<'a> {
    pub actor_id: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BalanceResponse {
    pub actor_energy: Energy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(deserialize = "'de: 'a"))]
pub struct TopUpRequest<'a> {
    pub actor_id: &'a str,
    pub amount: Energy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(deserialize = "'de: 'a"))]
pub struct ReserveRequest<'a> {
    pub actor_id: &'a str,
    pub amount: Energy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(deserialize = "'de: 'a"))]
pub struct TransferRequest<'a> {
    pub from_actor_id: &'a str,
    pub to_actor_id: &'a str,
    pub amount: Energy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(deserialize = "'de: 'a"))]
pub struct MutationResponse<'a> {
    pub trace_id: &'a str,
    pub success: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(bound(deserialize = "'de: 'a"))]
pub struct LifecycleRequest<'a> {
    pub asset: AssetLifecycle<'a>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(bound(deserialize = "'de: 'a"))]
pub struct LifecycleResponse<'a> {
    pub asset_id: &'a str,
    pub burn_applied: Energy,
    pub next_status: AssetStatus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AepeErrorCode {
    InsufficientEnergy,
    Unauthorized,
    AssetNotFound,
    SystemError,
}
