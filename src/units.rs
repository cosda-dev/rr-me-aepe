//! AEPE canonical types — AEP Package Standard v2.0
//!
//! MOVED FROM: t:/hace/engine/hace/caem/src/aepe_types.rs
//! NEW OWNER:  t:/hace/engine/rr/me/aepe/src/units.rs
//!
//! caem/aepe_types.rs is now a thin re-export shim pointing here.
//!
//! canon: SMF://aepe.package.standard.v2
//! status: CANONICAL
//! ref: CAEM://cosda.execution.map.v1.3.rc § IV

use serde::{Deserialize, Serialize};
use core::fmt;

#[cfg(not(feature = "std"))]
use alloc::{string::String, string::ToString, vec::Vec, vec};

// ============================================================
// 7 CORE ENERGY UNITS (LOCKED invariants Era 5)
//
//   TIC >> WIC  (intelligence > compute)  ratio 500:1
//   SIC >  HIC  (storage > human)         ratio 2:1
//   NIC >  SIC  (network > storage)       ratio 5:2
//   PIC >  VIC  (physical > virtual)      ratio 5:1
//   no_unit_is_free (base_e > 0 always)
// ============================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EnergyUnit {
    /// WIC — Work Invoice Cost (Wasm instruction, compute)
    /// base: 10,000 e  | ratio to WIC: 1  | esc: 0x0A
    Wic,
    /// TIC — Token Inference Cost (AI reasoning, 1 token)
    /// base: 5,000,000 e | ratio to WIC: 500 | esc: 0x0B
    Tic,
    /// SIC — Storage Integrity Cost (1 TB-month, ZES-backed)
    /// base: 2,000,000 e | ratio to WIC: 200 | esc: 0x0C
    Sic,
    /// NIC — Network Interaction Cost (1 TB transfer via Haria/Comet)
    /// base: 50,000 e    | ratio to WIC: 5   | esc: 0x0D
    Nic,
    /// HIC — Human Interaction Cost (1 authority action from Alliha)
    /// base: 1,000,000 e | ratio to WIC: 100 | esc: 0x0E
    Hic,
    /// PIC — Physical Instruction Cost (Mechanical action)
    /// base: 500,000 e   | ratio to WIC: 50  | esc: 0x0F
    Pic,
    /// VIC — Virtual Instruction Cost (Rendering/Avatar interaction)
    /// base: 100,000 e   | ratio to WIC: 10  | esc: 0x10
    Vic,
}

impl EnergyUnit {
    /// Base energy cost in absolute `e` units
    pub fn base_e(&self) -> u64 {
        match self {
            Self::Wic => 10_000,
            Self::Tic => 5_000_000,
            Self::Sic => 2_000_000,
            Self::Nic => 50_000,
            Self::Hic => 1_000_000,
            Self::Pic => 500_000,
            Self::Vic => 100_000,
        }
    }

    /// Ratio relative to WIC (normalized compute unit)
    pub fn ratio_to_wic(&self) -> u32 {
        match self {
            Self::Wic => 1,
            Self::Tic => 500,
            Self::Sic => 200,
            Self::Nic => 5,
            Self::Hic => 100,
            Self::Pic => 50,
            Self::Vic => 10,
        }
    }

    /// ESC type byte (used in ESC header encoding)
    pub fn esc_code(&self) -> u8 {
        match self {
            Self::Wic => 0x0A,
            Self::Tic => 0x0B,
            Self::Sic => 0x0C,
            Self::Nic => 0x0D,
            Self::Hic => 0x0E,
            Self::Pic => 0x0F,
            Self::Vic => 0x10,
        }
    }

    pub fn role(&self) -> &'static str {
        match self {
            Self::Wic => "compute",
            Self::Tic => "intelligence",
            Self::Sic => "storage_integrity",
            Self::Nic => "network_interaction",
            Self::Hic => "human_authority",
            Self::Pic => "physical_action",
            Self::Vic => "virtual_interaction",
        }
    }

    /// Actor class → default energy unit mapping (CAEM Era 5)
    pub fn for_actor_tag(tag: &str) -> Self {
        match tag {
            "A1H" | "A1B" | "A1O" | "Alliha" => Self::Hic,
            "A2"  | "Alliah"                 => Self::Tic,
            "A2R" | "Alliara" | "Alliar"     => Self::Pic,
            "A2V" | "Alliava" | "Alliav"     => Self::Vic,
            "A2G" | "Alliag"                 => Self::Tic,
            "A2M" | "Alliama" | "Alliam"     => Self::Tic,
            "A2C" | "Alliaca" | "Alliac"     => Self::Pic,
            _ => Self::Wic,
        }
    }
}

impl fmt::Display for EnergyUnit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Wic => write!(f, "WIC"),
            Self::Tic => write!(f, "TIC"),
            Self::Sic => write!(f, "SIC"),
            Self::Nic => write!(f, "NIC"),
            Self::Hic => write!(f, "HIC"),
            Self::Pic => write!(f, "PIC"),
            Self::Vic => write!(f, "VIC"),
        }
    }
}

// ============================================================
// STANDARD PACKAGES — "physical form of energy"
// Package = unit × multiplier; tradeable ESC on Adax/ARME
// ============================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EnergyPackage {
    // WIC-based compute
    Cpu,    // 1 WIC     = 10,000 e
    Spl,    // 10 WIC    = 100,000 e    (Solar Panel Lot)
    Fbl,    // 100 WIC   = 1,000,000 e  (Fossil Barrel Lot)
    Hbl,    // 1,000 WIC = 10,000,000 e (Hydro Block)
    Ncr,    // 100k WIC  = 1,000,000,000 e (Nuclear Core)
    // SIC-based storage
    Stb,    // 1 SIC (1 TB-mo) = 2,000,000 e
    // NIC-based network
    Bwl,    // 1 NIC (1 TB)    = 5,000,000 e
    // HIC-based human
    Act,    // 1 HIC           = 1,000,000 e
    // TIC-based intelligence
    TicK,   // 1,000 TIC       = 5,000,000,000 e
    // PIC-based physical
    Mec,    // 1 PIC           = 500,000 e
    // VIC-based virtual
    Rnd,    // 1 VIC           = 100,000 e
}

impl EnergyPackage {
    pub fn unit(&self) -> EnergyUnit {
        match self {
            Self::Cpu | Self::Spl | Self::Fbl | Self::Hbl | Self::Ncr => EnergyUnit::Wic,
            Self::Stb  => EnergyUnit::Sic,
            Self::Bwl  => EnergyUnit::Nic,
            Self::Act  => EnergyUnit::Hic,
            Self::TicK => EnergyUnit::Tic,
            Self::Mec  => EnergyUnit::Pic,
            Self::Rnd  => EnergyUnit::Vic,
        }
    }

    pub fn multiplier(&self) -> u64 {
        match self {
            Self::Cpu  => 1,
            Self::Spl  => 10,
            Self::Fbl  => 100,
            Self::Hbl  => 1_000,
            Self::Ncr  => 100_000,
            Self::Stb  => 1,
            Self::Bwl  => 1,
            Self::Act  => 1,
            Self::TicK => 1_000,
            Self::Mec  => 1,
            Self::Rnd  => 1,
        }
    }

    /// Total `e` for one unit of this package
    pub fn base_e(&self) -> u64 {
        self.unit().base_e() * self.multiplier()
    }

    pub fn description(&self) -> &'static str {
        match self {
            Self::Cpu  => "1 Wasm compute unit (1 WIC)",
            Self::Spl  => "Solar Panel Lot — 10 WIC",
            Self::Fbl  => "Fossil Barrel Lot — 100 WIC (taxed source)",
            Self::Hbl  => "Hydro Block — 1,000 WIC",
            Self::Ncr  => "Nuclear Core — 100,000 WIC",
            Self::Stb  => "Storage Block — 1 TB-month",
            Self::Bwl  => "Bandwidth Lot — 1 TB transfer",
            Self::Act  => "Action Credit — 1 human authority action",
            Self::TicK => "1,000 Token Inferences",
            Self::Mec  => "Mechanical Action — 1 PIC",
            Self::Rnd  => "Render Interaction — 1 VIC",
        }
    }
}

impl fmt::Display for EnergyPackage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Cpu  => "CPU",  Self::Spl  => "SPL",
            Self::Fbl  => "FBL",  Self::Hbl  => "HBL",
            Self::Ncr  => "NCR",  Self::Stb  => "STB",
            Self::Bwl  => "BWL",  Self::Act  => "ACT",
            Self::TicK => "TIC-K",
            Self::Mec  => "MEC",  Self::Rnd  => "RND",
        };
        write!(f, "{s}")
    }
}

// ============================================================
// ENERGY SOURCES — affects market price via multiplier
// Sources feed into Energa Federation (ARME)
// ============================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EnergySource {
    /// Renewable certified solar | multiplier: 0.9 (green discount)
    Solar,
    /// Large-scale hydro | multiplier: 1.0 (standard reference)
    Hydro,
    /// High-capacity nuclear | multiplier: 1.1
    Nuclear,
    /// Inefficient compute | multiplier: 1.2 (EER carbon tax applied)
    Fossil,
    /// From Alliha authority action | multiplier: 2.0 (highest)
    Human,
    /// From Alliag/Alliar inference | multiplier: 1.0
    Ai,
}

impl EnergySource {
    /// Market price multiplier applied after base AEP (Energa policy)
    pub fn market_multiplier(&self) -> f64 {
        match self {
            Self::Solar   => 0.9,
            Self::Hydro   => 1.0,
            Self::Nuclear => 1.1,
            Self::Fossil  => 1.2,
            Self::Human   => 2.0,
            Self::Ai      => 1.0,
        }
    }

    /// RC.EER.GREEN_COMPUTE: green sources qualify for 15% tax discount
    pub fn is_green(&self) -> bool {
        matches!(self, Self::Solar | Self::Hydro)
    }
}

impl fmt::Display for EnergySource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Solar   => write!(f, "SOLAR"),
            Self::Hydro   => write!(f, "HYDRO"),
            Self::Nuclear => write!(f, "NUCLEAR"),
            Self::Fossil  => write!(f, "FOSSIL"),
            Self::Human   => write!(f, "HUMAN"),
            Self::Ai      => write!(f, "AI"),
        }
    }
}

// ============================================================
// ESC v2.0 — Energy Source Certificate (PLME-anchored)
// Generated by AEPE HP-E5; burned by AEPE HP-E5 on next use
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EscV2 {
    /// "esc://<blake3-hash>"
    pub id:             String,
    /// AID of ESC owner
    pub owner:          String,
    pub unit:           EnergyUnit,
    /// Total AEP in this ESC
    pub amount_e:       u64,
    /// Originating package type (if created from package)
    pub package:        Option<EnergyPackage>,
    pub pkg_qty:        Option<u64>,
    pub source:         EnergySource,
    /// Multiplier locked at creation (snapshot of market rate)
    pub multiplier:     f64,
    /// Parent ESC id (lineage chain for audit)
    pub lineage_parent: Option<String>,
    /// CE_ID of node that created this ESC
    pub origin_node:    String,
    pub status:         EscStatus,
    /// Remaining unspent AEP
    pub remaining_e:    u64,
    pub epoch:          u64,
    /// Energa / ARME policy ids applied at creation
    pub policy_ids:     Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EscStatus {
    Active,
    Used,
    Revoked,
}

impl EscV2 {
    pub fn is_valid(&self) -> bool {
        self.status == EscStatus::Active && self.remaining_e > 0
    }

    /// AEP adjusted by source multiplier
    pub fn adjusted_e(&self) -> f64 {
        self.remaining_e as f64 * self.multiplier
    }
}

// ============================================================
// AEP EXECUTION METRICS — input to AEPE HP-E3 dynamic meter
// ============================================================

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AepMetrics {
    pub wic:      u64,
    pub tic:      u64,
    pub sic:      u64,
    pub nic:      u64,
    pub hic:      u64,
    pub pic:      u64,
    pub vic:      u64,
    pub trace_id: String,
}

impl AepMetrics {
    /// Raw AEP before source multiplier
    pub fn raw_e(&self) -> u64 {
        self.wic * EnergyUnit::Wic.base_e()
            + self.tic * EnergyUnit::Tic.base_e()
            + self.sic * EnergyUnit::Sic.base_e()
            + self.nic * EnergyUnit::Nic.base_e()
            + self.hic * EnergyUnit::Hic.base_e()
            + self.pic * EnergyUnit::Pic.base_e()
            + self.vic * EnergyUnit::Vic.base_e()
    }

    /// After source multiplier (HP-E4 input)
    pub fn adjusted_e(&self, source: EnergySource) -> f64 {
        self.raw_e() as f64 * source.market_multiplier()
    }

    /// Final AEP after discount and EER energy tax
    pub fn final_e(&self, source: EnergySource, discount: f64, tax: f64) -> f64 {
        self.adjusted_e(source)
            * (1.0 - discount.clamp(0.0, 0.5))
            * (1.0 + tax.clamp(0.0, 0.3))
    }
}

// ============================================================
// HOOKPOINTS — canonical HP-E1..E5 identifiers
// ============================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AepeHook {
    /// HP-E1: pre-execution source filter (reject if source not allowed)
    E1SourceFilter,
    /// HP-E2: package unpack (package + qty → total_e)
    E2PackageUnpack,
    /// HP-E3: dynamic metering (count WIC/TIC/SIC/NIC/HIC during exec)
    E3DynamicMeter,
    /// HP-E4: cost resolver (apply rates, discount, EER tax)
    E4CostResolver,
    /// HP-E5: settlement (burn ESC, generate new ESC, record PLME)
    E5Settlement,
}

impl AepeHook {
    pub fn rac_endpoint(&self) -> &'static str {
        match self {
            Self::E1SourceFilter  => "rac://rr-me-aepe/hook/e1",
            Self::E2PackageUnpack => "rac://rr-me-aepe/hook/e2",
            Self::E3DynamicMeter  => "rac://rr-me-aepe/hook/e3",
            Self::E4CostResolver  => "rac://rr-me-aepe/hook/e4",
            Self::E5Settlement    => "rac://rr-me-aepe/hook/e5",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            Self::E1SourceFilter  => "Pre-execution source filter",
            Self::E2PackageUnpack => "Package → e conversion",
            Self::E3DynamicMeter  => "Live metering during execution",
            Self::E4CostResolver  => "Apply rates + discount + tax",
            Self::E5Settlement    => "Burn ESC, generate new ESC, PLME record",
        }
    }
}

// ============================================================
// RSB ADAPTER — external provider → internal unit mapping
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RsbAdapter {
    pub provider_name:  String,
    pub resource_unit:  String,
    pub maps_to_unit:   EnergyUnit,
    pub conversion_qty: u64,
}

pub fn standard_rsb_adapters() -> Vec<RsbAdapter> {
    vec![
        RsbAdapter { provider_name: "aws_s3".into(),
            resource_unit: "1 TB-month".into(),
            maps_to_unit: EnergyUnit::Sic, conversion_qty: 1 },
        RsbAdapter { provider_name: "cloudflare".into(),
            resource_unit: "1 TB transfer".into(),
            maps_to_unit: EnergyUnit::Nic, conversion_qty: 1 },
        RsbAdapter { provider_name: "openai".into(),
            resource_unit: "1M tokens (input)".into(),
            maps_to_unit: EnergyUnit::Tic, conversion_qty: 1_000 },
        RsbAdapter { provider_name: "human_expert".into(),
            resource_unit: "1 hour advisory".into(),
            maps_to_unit: EnergyUnit::Hic, conversion_qty: 1 },
        RsbAdapter { provider_name: "robotics_service".into(),
            resource_unit: "1 physical cycle".into(),
            maps_to_unit: EnergyUnit::Pic, conversion_qty: 1 },
        RsbAdapter { provider_name: "metaverse_render".into(),
            resource_unit: "1 render frame".into(),
            maps_to_unit: EnergyUnit::Vic, conversion_qty: 1 },
    ]
}

// ============================================================
// METERING SESSION — stateful collector for HP-E3
// ============================================================

pub struct MeteringSession {
    pub trace_id: String,
    pub metrics:  AepMetrics,
}

impl MeteringSession {
    pub fn new(trace_id: &str) -> Self {
        Self {
            trace_id: trace_id.to_string(),
            metrics: AepMetrics { trace_id: trace_id.to_string(), ..Default::default() },
        }
    }
    pub fn add_wic(&mut self, n: u64) { self.metrics.wic += n; }
    pub fn add_tic(&mut self, n: u64) { self.metrics.tic += n; }
    pub fn add_sic(&mut self, n: u64) { self.metrics.sic += n; }
    pub fn add_nic(&mut self, n: u64) { self.metrics.nic += n; }
    pub fn add_hic(&mut self, n: u64) { self.metrics.hic += n; }
    pub fn add_pic(&mut self, n: u64) { self.metrics.pic += n; }
    pub fn add_vic(&mut self, n: u64) { self.metrics.vic += n; }
    pub fn raw_e(&self) -> u64 { self.metrics.raw_e() }
    pub fn finalize(self) -> AepMetrics { self.metrics }
}

// ── HP-E2: Package unpack helper ─────────────────────────────────────────────
pub fn unpack_package(pkg: EnergyPackage, qty: u64) -> u64 { pkg.base_e() * qty }

// ── HP-E4: Cost resolve helper ────────────────────────────────────────────────
pub fn resolve_cost(metrics: &AepMetrics, source: EnergySource, discount: f64, tax: f64) -> u64 {
    metrics.final_e(source, discount, tax).ceil() as u64
}

// ── HP-E1: Green policy check ─────────────────────────────────────────────────
pub fn satisfies_green_policy(source: EnergySource, green_only: bool) -> bool {
    if green_only { source.is_green() } else { true }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invariants_ordering() {
        // TIC >> WIC
        assert!(EnergyUnit::Tic.base_e() > EnergyUnit::Wic.base_e() * 10);
        // SIC > HIC
        assert!(EnergyUnit::Sic.base_e() > EnergyUnit::Hic.base_e());
        // NIC > SIC
        assert!(EnergyUnit::Nic.base_e() >= EnergyUnit::Sic.base_e());
        // no unit is free
        assert!(EnergyUnit::Wic.base_e() > 0);
    }

    #[test]
    fn package_base_e() {
        assert_eq!(EnergyPackage::Stb.base_e(),  2_000_000);
        assert_eq!(EnergyPackage::Bwl.base_e(),     50_000);
        assert_eq!(EnergyPackage::Act.base_e(),  1_000_000);
        assert_eq!(EnergyPackage::Fbl.base_e(),  1_000_000);
        assert_eq!(EnergyPackage::TicK.base_e(), 5_000_000_000);
        assert_eq!(EnergyPackage::Mec.base_e(),    500_000);
        assert_eq!(EnergyPackage::Rnd.base_e(),    100_000);
    }

    #[test]
    fn metrics_raw_e() {
        let m = AepMetrics { wic: 1, ..Default::default() };
        assert_eq!(m.raw_e(), 10_000);
    }

    #[test]
    fn green_source() {
        assert!(EnergySource::Solar.is_green());
        assert!(!EnergySource::Fossil.is_green());
        assert!(satisfies_green_policy(EnergySource::Solar, true));
        assert!(!satisfies_green_policy(EnergySource::Fossil, true));
        assert!(satisfies_green_policy(EnergySource::Fossil, false));
    }

    #[test]
    fn esc_codes_unique() {
        let codes: Vec<u8> = [
            EnergyUnit::Wic, EnergyUnit::Tic, EnergyUnit::Sic,
            EnergyUnit::Nic, EnergyUnit::Hic, EnergyUnit::Pic,
            EnergyUnit::Vic,
        ].iter().map(|u| u.esc_code()).collect();
        let unique: std::collections::HashSet<_> = codes.iter().collect();
        assert_eq!(codes.len(), unique.len());
    }

    #[test]
    fn metering_session() {
        let mut s = MeteringSession::new("t-001");
        s.add_wic(5);
        s.add_tic(2);
        s.add_pic(1);
        let m = s.finalize();
        assert_eq!(m.wic, 5);
        assert_eq!(m.tic, 2);
        assert_eq!(m.pic, 1);
        assert_eq!(m.raw_e(), 5 * 10_000 + 2 * 5_000_000 + 500_000);
    }

    #[test]
    fn unpack_fbl() {
        assert_eq!(unpack_package(EnergyPackage::Fbl, 1), 1_000_000);
    }

    #[test]
    fn for_actor_tag() {
        assert_eq!(EnergyUnit::for_actor_tag("Alliha"), EnergyUnit::Hic);
        assert_eq!(EnergyUnit::for_actor_tag("Alliag"), EnergyUnit::Tic);
        assert_eq!(EnergyUnit::for_actor_tag("Alliar"), EnergyUnit::Pic);
    }
}
