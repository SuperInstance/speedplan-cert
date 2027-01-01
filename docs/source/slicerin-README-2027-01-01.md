# slicerin README facts

**Fetched:** 2027-01-01
**Labels:** [verified-by-fetch] for the sentences quoted here. Sentences about slicerin's own maturity and certificates are [vendor-claim].

## GitHub README

**URL:** `https://raw.githubusercontent.com/printhor-labs/slicerin/main/README.md`
**Raw copy:** `slicerin-README-github-2027-01-01.md`
**sha256:** `dab803ba3311aa5e83c4bb94528d268161199aef3ec120ee3568279b05c82620`
**Bytes:** 37536

Quoted vendor sentences:

- "Slicerin is a beta for 3D printing (FDM), and an alpha for lasers and CNC milling."
- "Parts have been printed with the firmware Printhor, but none has been cut or milled yet."
- Status table: CNC (milling) = Alpha.
- "Verified motion | Plans speeds within the limits of speed, acceleration and jerk (S-curves) of the machine, and checks each program before it writes G-code | Beta"
- "Milling with three axes | Roughing, also with an even load of the cutter, pockets, contours, drilling and 3D finishing, with simulated material and collisions | Alpha"
- "collisions with the frame of the machine are not checked yet"
- "STEP cannot be read or written yet" appears in the exact-geometry row of the same README.

The GitHub README fetched on 2027-01-01 does not contain the word "certificate". [measured] by search of the raw copy.

## crates.io 0.2.0 readme

**URL:** `https://crates.io/api/v1/crates/slicerin-kernel/0.2.0/readme` (followed to `https://static.crates.io/readmes/slicerin-kernel/slicerin-kernel-0.2.0.html`)
**Raw copy:** `slicerin-kernel-0.2.0-crates-readme-2027-01-01.html`
**sha256:** `bc3b9166aca90c6909b3521c0756f09f859c6f98243e4ae3500d305f4608850c`

Quoted vendor sentence from that HTML:

- "Speed plans with limits of speed, acceleration and jerk (S-curves) for each axis, together with a certificate of the finished plan"

That certificate sentence is a [vendor-claim]. The crates.io readme and the GitHub README are different documents on 2027-01-01. This crate does not treat either sentence as an independently checked milling result.

## What this crate does not take from those pages

- No physical cut or mill is claimed here. The vendor page says none has been cut or milled yet.
- The Beta "verified motion" row is a vendor maturity label.
- speedplan-cert 0.1.0 does not parse slicerin plans.
