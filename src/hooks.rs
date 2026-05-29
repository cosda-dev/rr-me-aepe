//! AEPE HP-E1..E5 Hook Implementations (Phase 2 stubs)
//!
//! path: t:/hace/engine/rr/me/aepe/src/hooks.rs
//! canon: CAEM://cosda.execution.map.v1.3.rc § IV.aepe_hookpoints
//!
//! Hook pipeline per execution:
//!   HP-E1 → HP-E2 → (execution) → HP-E3 → HP-E4 → HP-E5
//!
//! Production: each hook dispatches via RAC to hacex-aepe-* providers.
//! Stub: inline deterministic computation for dev/test.

use crate::units::{
    AepMetrics, AepeHook, EnergyPackage, EnergySource,
    EscStatus, EscV2, MeteringSession,
    satisfies_green_policy, resolve_cost, unpack_package,
};

#[cfg(not(feature = "std"))]
use alloc::string::String;

// ─── HP-E1: Source Filter ────────────────────────────────────────────────────

pub struct E1SourceFilter;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum E1Result {
    Allowed,
    Denied { reason: &'static str },
}

impl E1SourceFilter {
    /// Accept or reject execution based on energy source policy.
    /// RC.EER.GREEN_COMPUTE: green_only = true rejects Fossil/Nuclear.
    pub fn check(source: EnergySource, green_only: bool) -> E1Result {
        if satisfies_green_policy(source, green_only) {
            E1Result::Allowed
        } else {
            E1Result::Denied { reason: "Source not green — RC.EER.GREEN_COMPUTE" }
        }
    }
}

// ─── HP-E2: Package Unpack ───────────────────────────────────────────────────

pub struct E2PackageUnpack;

#[derive(Debug, Clone)]
pub struct E2Input {
    pub package: EnergyPackage,
    pub qty:     u64,
    pub source:  EnergySource,
}

#[derive(Debug, Clone)]
pub struct E2Output {
    pub total_e:    u64,    // raw e before multiplier
    pub adjusted_e: f64,   // after source multiplier
}

impl E2PackageUnpack {
    pub fn unpack(input: &E2Input) -> E2Output {
        let total_e = unpack_package(input.package, input.qty);
        let adjusted_e = total_e as f64 * input.source.market_multiplier();
        E2Output { total_e, adjusted_e }
    }
}

// ─── HP-E3: Dynamic Metering ─────────────────────────────────────────────────

/// Session accumulates real-time counters during execution.
/// Production: instrumentation hooks inside WASM/CESI executor.
pub use crate::units::MeteringSession as E3Meter;

// ─── HP-E4: Cost Resolver ────────────────────────────────────────────────────

pub struct E4CostResolver;

#[derive(Debug, Clone)]
pub struct E4Input {
    pub metrics:  AepMetrics,
    pub source:   EnergySource,
    /// Green Compute discount (0.0..0.5; 0.15 if EER certified)
    pub discount: f64,
    /// EER energy tax (0.0..0.3; 0.0 for green, up to 0.20 for Fossil)
    pub tax:      f64,
}

#[derive(Debug, Clone)]
pub struct E4Output {
    pub final_e:    u64,
    pub breakdown:  String,
}

impl E4CostResolver {
    pub fn resolve(input: &E4Input) -> E4Output {
        let final_e = resolve_cost(&input.metrics, input.source, input.discount, input.tax);
        let breakdown = alloc::format!(
            "wic={} tic={} sic={} nic={} hic={} pic={} vic={} src={} disc={:.2} tax={:.2} → {}e",
            input.metrics.wic, input.metrics.tic, input.metrics.sic,
            input.metrics.nic, input.metrics.hic, input.metrics.pic, input.metrics.vic,
            input.source, input.discount, input.tax, final_e
        );
        E4Output { final_e, breakdown }
    }
}

// ─── HP-E5: Settlement ───────────────────────────────────────────────────────

pub struct E5Settlement;

#[derive(Debug, Clone)]
pub struct E5Input<'a> {
    pub actor_id:  &'a str,
    pub node_id:   &'a str,
    pub cost_e:    u64,
    pub source:    EnergySource,
    pub epoch:     u64,
    /// Existing ESC to burn (partial burn if sufficient)
    pub esc_id:    &'a str,
}

#[derive(Debug, Clone)]
pub struct E5Output {
    /// New ESC id generated (remainder if esc was partially used)
    pub new_esc_id:    Option<String>,
    /// AEP remaining after settlement
    pub remaining_e:   u64,
    /// PLME record hash (blake3 stub)
    pub plme_hash:     [u8; 32],
    pub settled:       bool,
}

impl E5Settlement {
    /// Settle execution cost: burn from ESC + generate remainder ESC.
    /// Production: calls PLME append + ESC registry update via RAC.
    pub fn settle(input: &E5Input<'_>, esc: &EscV2) -> E5Output {
        if !esc.is_valid() || esc.remaining_e < input.cost_e {
            return E5Output {
                new_esc_id:  None,
                remaining_e: esc.remaining_e,
                plme_hash:   [0u8; 32],
                settled:     false,
            };
        }
        let remaining_e = esc.remaining_e - input.cost_e;
        // Stub PLME hash: XOR fold of actor + cost + epoch
        let mut h = [0u8; 32];
        for (i, b) in input.actor_id.bytes().enumerate() { h[i % 16] ^= b; }
        for (i, b) in input.cost_e.to_le_bytes().iter().enumerate() { h[16 + i] ^= b; }
        for (i, b) in input.epoch.to_le_bytes().iter().enumerate() { h[(8 + i) % 32] ^= b; }

        let new_esc_id = if remaining_e > 0 {
            Some(alloc::format!("esc://{:x?}", &h[..8]))
        } else {
            None
        };

        E5Output { new_esc_id, remaining_e, plme_hash: h, settled: true }
    }
}

extern crate alloc;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::{EnergyUnit, EscStatus};

    #[test]
    fn e1_green_filter() {
        assert_eq!(E1SourceFilter::check(EnergySource::Solar, true), E1Result::Allowed);
        assert_eq!(E1SourceFilter::check(EnergySource::Fossil, true),
            E1Result::Denied { reason: "Source not green — RC.EER.GREEN_COMPUTE" });
        assert_eq!(E1SourceFilter::check(EnergySource::Fossil, false), E1Result::Allowed);
    }

    #[test]
    fn e2_unpack() {
        let out = E2PackageUnpack::unpack(&E2Input {
            package: EnergyPackage::Act,
            qty: 1,
            source: EnergySource::Human,
        });
        assert_eq!(out.total_e, 1_000_000);
        assert!((out.adjusted_e - 2_000_000.0).abs() < 1.0);
    }

    #[test]
    fn e4_resolve() {
        let m = AepMetrics { wic: 1, ..Default::default() };
        let out = E4CostResolver::resolve(&E4Input {
            metrics: m, source: EnergySource::Solar,
            discount: 0.15, tax: 0.0,
        });
        // 10_000 * 0.9 * (1 - 0.15) = 7_650
        assert_eq!(out.final_e, 7_650);
    }
}
