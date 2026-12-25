# Open All Interiors for PengVIn

Unlocks doors as you walk up to them. A Linux port of [Open All Interiors](https://github.com/AvixWinner/open-all-interiors) V1 by **AvixWinner**, who made the mod. Please report problems with this port here, not to AvixWinner.

> **This mod is designed to work on a NON-OFFICIAL port of GTA VI on PC.**
> It may be unstable or not work properly.
>
> This mod contains:
>
> - No files belonging to Rockstar Games
> - No port or files required for a port
> - No bypassing of anti-piracy protections

## Use

Needs PengVIn with VISE and game version 1.0.2.1. Doors within about 30 m unlock by themselves, and so do the entrances of listed buildings up to 80 m away.

More is in the VISE menu under **Extensions > Open Access**, off at first unless noted:

- **Unlock all story places**: opens places the story keeps closed. Use a separate save for it.
- **Weapons everywhere**: keeps your weapons usable indoors.
- **Hold open doors that stay locked**
- **Pause in story missions** and **Pause near bank vaults**: on at first. Switch them off to open doors there too; that can upset a mission or a robbery mod.
- Teleports to interiors. The one to Delights Cabaret also opens it for the story, so back up your save first.

## What the port changes

- It is a PengVIn mod that hands the scripts to VISE.
- Only unlocking doors near you is on at first. In the original, story places, weapons and holding doors open are on too.
- Doors are left alone during story missions and within 90 m of the eight bank vaults, also the ones you aim at. While you are that close yourself, no door is touched. This keeps bank robbery mods working. Both pauses can be switched off in the menu.
- The self-test touches the story places only when "Unlock all story places" is on.
- No key chords: Ctrl+Shift+W and Ctrl+Shift+D were easy to press while walking.

## Build

    cargo build --release --locked

Copy `mod.toml`, `icon.svg`, `scripts` and `target/release/libopen_all_interiors.so` into a folder `open-all-interiors` in PengVIn's `mods` folder, then switch the mod on in the launcher.

## Licence

GPL-3.0-or-later, as the original, see [LICENSE](LICENSE). `crates/` holds PengVIn's mod SDK and the VISE bridge from pengvin-community-mods (GPL-3.0-or-later) with VISE's headers (MIT, see `licenses/`). Not affiliated with or endorsed by Rockstar Games or Take-Two Interactive.
