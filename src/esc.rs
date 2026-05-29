//! ESC v2.0 PLME integration helpers
//!
//! path: t:/hace/engine/rr/me/aepe/src/esc.rs
//! canon: CAEM://cosda.execution.map.v1.3.rc § IV.aepe_hookpoints HP-E5

use crate::units::{EnergyPackage, EnergySource, EnergyUnit, EscStatus, EscV2};

/// Create a new ESC from package purchase
pub fn mint_esc(
    owner: &str,
    node_id: &str,
    package: EnergyPackage,
    qty: u64,
    source: EnergySource,
    epoch: u64,
) -> EscV2 {
    let amount_e = package.base_e() * qty;
    // Stub ID — production: blake3(owner + amount + epoch + node)
    let id = alloc::format!("esc://{}-{}-{}", owner, epoch, amount_e);
    EscV2 {
        id,
        owner: owner.to_string(),
        unit: package.unit(),
        amount_e,
        package: Some(package),
        pkg_qty: Some(qty),
        source,
        multiplier: source.market_multiplier(),
        lineage_parent: None,
        origin_node: node_id.to_string(),
        status: EscStatus::Active,
        remaining_e: amount_e,
        epoch,
        policy_ids: alloc::vec![],
    }
}

/// Partial burn — returns (burned_esc, Option<remainder_esc>)
pub fn burn_partial(esc: EscV2, cost_e: u64, node_id: &str, epoch: u64)
    -> Result<(EscV2, Option<EscV2>), &'static str>
{
    if !esc.is_valid() { return Err("ESC not valid"); }
    if esc.remaining_e < cost_e { return Err("Insufficient ESC balance"); }

    let mut burned = esc.clone();
    burned.remaining_e = 0;
    burned.status = EscStatus::Used;

    let remainder = if esc.remaining_e > cost_e {
        let rem_e = esc.remaining_e - cost_e;
        Some(EscV2 {
            id: alloc::format!("esc://rem-{}-{}", epoch, rem_e),
            owner: esc.owner.clone(),
            unit: esc.unit,
            amount_e: rem_e,
            package: None,
            pkg_qty: None,
            source: esc.source,
            multiplier: esc.multiplier,
            lineage_parent: Some(esc.id.clone()),
            origin_node: node_id.to_string(),
            status: EscStatus::Active,
            remaining_e: rem_e,
            epoch,
            policy_ids: esc.policy_ids.clone(),
        })
    } else { None };

    Ok((burned, remainder))
}

extern crate alloc;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::EnergyPackage;

    #[test]
    fn mint_and_burn() {
        let esc = mint_esc("aid://user1", "node-01", EnergyPackage::Act, 1, EnergySource::Human, 100);
        assert_eq!(esc.remaining_e, 1_000_000);
        assert!(esc.is_valid());

        let (burned, rem) = burn_partial(esc, 400_000, "node-01", 101).unwrap();
        assert_eq!(burned.status, EscStatus::Used);
        let rem = rem.unwrap();
        assert_eq!(rem.remaining_e, 600_000);
        assert!(rem.lineage_parent.is_some());
    }
}
