# RR-ME-AEPE

**Reality Reactor - Feature Execute Module - Asset Energy Power Engine**

## Overview
AEPE is the core energy accounting and asset lifecycle management engine for the OLYM VM (Era 5). It implements the MADA Canon v2.0 Asset Edition, providing high-granularity energy metering (AEP) and automated asset lifecycle processing.

## Core Features
- **7 Core Energy Units (Era 5)**: WIC, TIC, SIC, NIC, HIC, PIC, VIC.
- **High Granularity**: 1 WIC = 10,000 AEP particles (Anti-DoS).
- **Asset Lifecycle Manager (ALM)**: 
  - Epoch Standard: 1 Hour.
  - Automated Depreciation Burn.
  - Alliah Existence Tax (Soul Lease).
  - Soul Liquidation Logic.
- **Actor Taxonomy**: Support for Alliha, Alliah, Alliara, Alliava, Alliama, Alliaca, and pure machine/robot entities.

## Architecture
- `abi/`: Contract interface types and constants.
- `core/`: ALM logic, IPO processing, and energy kinetics.
- `src/`: Energy units, packages, and metering session logic.

## License
Part of the HACE Ecosystem. Proprietary.
