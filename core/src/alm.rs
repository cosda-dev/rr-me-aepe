//! Asset Lifecycle Manager (ALM) — MADA Canon v2.0 Asset Edition
//!
//! Handles:
//!   - Depreciation Burn (Automated)
//!   - Existence Tax (Alliah Soul Lease)
//!   - Soul Liquidation Logic
//!
//! Epoch Standard: 1 EP = 1 Hour

use rr_me_aepe_abi::{AssetClass, AssetLifecycle, AssetStatus, Energy};

/// 1 HIC (Human Instruction Cost) = 1,000,000 e
pub const HIC_TO_AEP: u64 = 1_000_000;

/// Alliah existence tax: 360 HIC per epoch (hour)
pub const ALLIAH_EXISTENCE_TAX_HIC_EP: u64 = 360;

pub struct AlmProcessor;

impl AlmProcessor {
    /// Calculate total AEP particles to be burned this epoch for a given asset.
    pub fn calculate_epoch_burn(asset: &AssetLifecycle) -> Energy {
        // 1. Depreciation Burn (COST_DEPR)
        // Formula: COST_INIT * depreciation_rate_epoch
        let depr_burn = (asset.kinetics.cost_init_total as f64 * asset.kinetics.depreciation_rate_epoch) as u64;

        // 2. Existence Tax (Soul Lease)
        // Applied to Alliah and its variants (hybrid souls)
        let tax_burn = match asset.class {
            AssetClass::Alliah 
            | AssetClass::Alliara 
            | AssetClass::Alliava 
            | AssetClass::Alliama 
            | AssetClass::Alliaca => {
                ALLIAH_EXISTENCE_TAX_HIC_EP.saturating_mul(HIC_TO_AEP)
            }
            _ => 0,
        };

        depr_burn.saturating_add(tax_burn)
    }

    /// Determine the next status of an asset based on its available energy.
    pub fn evaluate_status(
        current_status: AssetStatus,
        available_energy: Energy,
        required_burn: Energy,
    ) -> AssetStatus {
        if available_energy < required_burn {
            match current_status {
                AssetStatus::Active => AssetStatus::Depreciating,
                AssetStatus::Depreciating => AssetStatus::Decayed,
                AssetStatus::Decayed => AssetStatus::Liquidated,
                AssetStatus::Liquidated => AssetStatus::Liquidated,
            }
        } else {
            AssetStatus::Active
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rr_me_aepe_abi::AssetKinetics;

    #[test]
    fn test_alliah_burn_calculation() {
        let kinetics = AssetKinetics {
            cost_init_total: 60_000_000_000, // 60B e
            depreciation_rate_epoch: 0.0000057, // ~5% per year
            maintenance_interval_epoch: 720,
        };
        let asset = AssetLifecycle {
            asset_id: "alliah-test",
            class: AssetClass::Alliah,
            owner_header: "owner-1",
            kinetics,
            status: AssetStatus::Active,
        };

        let burn = AlmProcessor::calculate_epoch_burn(&asset);
        // depr = 60B * 0.0000057 = 342,000
        // tax = 360 * 1M = 360,000,000
        // total = 360,342,000
        assert_eq!(burn, 360_342_000);
    }

    #[test]
    fn test_robot_burn_calculation() {
        let kinetics = AssetKinetics {
            cost_init_total: 5_000_000_000, // 5B e
            depreciation_rate_epoch: 0.0000114, // ~10% per year
            maintenance_interval_epoch: 720,
        };
        let asset = AssetLifecycle {
            asset_id: "alliar-test",
            class: AssetClass::Alliar,
            owner_header: "owner-1",
            kinetics,
            status: AssetStatus::Active,
        };

        let burn = AlmProcessor::calculate_epoch_burn(&asset);
        // depr = 5B * 0.0000114 = 57,000
        // tax = 0
        assert_eq!(burn, 57_000);
    }
}
