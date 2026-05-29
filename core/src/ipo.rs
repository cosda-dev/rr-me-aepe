use serde::{Serialize, Deserialize};

use rr_me_aepe_abi::{
    AepeErrorCode, BalanceRequest, BalanceResponse, Energy, MutationResponse, ReserveRequest,
    TopUpRequest, TransferRequest, LifecycleRequest, LifecycleResponse,
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(bound(deserialize = "'de: 'a"))]
pub enum AepeOperation<'a> {
    Balance(BalanceRequest<'a>),
    TopUp(TopUpRequest<'a>),
    Reserve(ReserveRequest<'a>),
    Transfer(TransferRequest<'a>),
    LifecycleEpoch(LifecycleRequest<'a>),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(bound(deserialize = "'de: 'a"))]
pub struct AepeIpoInput<'a> {
    pub operation: AepeOperation<'a>,
    pub tick: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(bound(deserialize = "'de: 'a"))]
pub enum AepeIpoOutput<'a> {
    Balance(BalanceResponse),
    Mutation(MutationResponse<'a>),
    Lifecycle(LifecycleResponse<'a>),
}

pub type Result<T> = core::result::Result<T, AepeErrorCode>;

pub trait AepeRuntime {
    fn balance(&self, actor_id: &str) -> Result<Energy>;
    fn topup<'a>(&self, req: TopUpRequest<'a>) -> Result<MutationResponse<'a>>;
    fn reserve<'a>(&self, req: ReserveRequest<'a>) -> Result<MutationResponse<'a>>;
    fn transfer<'a>(&self, req: TransferRequest<'a>) -> Result<MutationResponse<'a>>;
    fn process_lifecycle<'a>(&self, req: LifecycleRequest<'a>) -> Result<LifecycleResponse<'a>>;
}

pub fn process<'a, R: AepeRuntime>(runtime: &R, input: AepeIpoInput<'a>) -> Result<AepeIpoOutput<'a>> {
    match input.operation {
        AepeOperation::Balance(req) => runtime.balance(req.actor_id).map(|actor_energy| {
            AepeIpoOutput::Balance(BalanceResponse { actor_energy })
        }),
        AepeOperation::TopUp(req) => runtime.topup(req).map(AepeIpoOutput::Mutation),
        AepeOperation::Reserve(req) => runtime.reserve(req).map(AepeIpoOutput::Mutation),
        AepeOperation::Transfer(req) => runtime.transfer(req).map(AepeIpoOutput::Mutation),
        AepeOperation::LifecycleEpoch(req) => runtime.process_lifecycle(req).map(AepeIpoOutput::Lifecycle),
    }
}
