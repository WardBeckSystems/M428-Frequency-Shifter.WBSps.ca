# MIDI 2.0 profile: Frequency-Shifter.WBSps.ca

Draft, under the development manufacturer identifier 7D. Written by `tools/midi2_profiles.py`; do not edit by hand.

## Profile messages (universal System Exclusive sub-ID 2)

| Sub-ID | Message |
|---|---|
| `20` | Profile Inquiry |
| `21` | Reply to Profile Inquiry |
| `22` | Set Profile On |
| `23` | Set Profile Off |
| `24` | Profile Enabled Report |
| `25` | Profile Disabled Report |

## racks (bucket CONTROL, 19)

Profile `7D 00 00 13 01`. Resources: ResourceList, DeviceInfo, State, X-Blocks.

Blocks and connections: [BLOCKS.md](../BLOCKS.md).

| Parameter | Kind |
|---|---|
| `racks/m428/insert` | bool |
| `racks/m428/mix_pct` | number |
| `racks/m428/on` | bool |
| `racks/m428/out_db` | number |
| `racks/m428/out_drive` | number |
| `racks/m428/pre_drive` | number |
| `racks/m428/pre_gain_db` | number |
| `racks/m428/shift_hz` | number |

A further copy of a rack module is `racks/<module>-<number>/...`, with the same parameters.
