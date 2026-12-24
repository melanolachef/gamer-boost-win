# Optimization Catalog

**Nothing in this catalog is implemented yet.** It records what is planned, what is rejected, and why.

An optimization starts as *experimental* and needs explicit opt-in. It can be applied automatically only after
a reproducible benchmark shows a benefit.

## Planned

| Optimization | Rationale | Applies when | Revert | Main risk |
|---|---|---|---|---|
| EcoQoS (Windows 11) or below-normal priority (Windows 10) for selected background applications | Gives the game first claim on CPU time | Background applications compete for a busy CPU | Restore the previous value | Slower background work |
| Suggest closing heavy applications | Frees memory without forcing paging | Available memory and commit show real pressure | Cannot be undone; offer to reopen | Unsaved work, so always ask and close normally |
| Temporary power scheme | Avoids a scheme that limits CPU frequency | The current scheme is a limiting factor | Restore the previous scheme | Heat and battery use, especially on laptops |
| High-performance GPU preference | Selects the discrete GPU | More than one GPU; takes effect on the next launch | Restore the previous preference | Battery use |
| Above-normal game priority | Helps when the CPU is contended | CPU contention, and no restrictive anti-cheat | Restore the previous class | Starving other work; off by default |

## Advice only

Game Mode, display refresh rate, memory speed and startup applications will be checked and explained. The
application will not change them.

## Rejected

| Technique | Reason |
|---|---|
| Emptying working sets or the standby list | Causes page faults and discards useful cache |
| Realtime priority | Can starve input, audio and drivers |
| Disabling services in bulk | Breaks features for little or no measurable gain |
| HPET, `bcdedit` and TCP tweaks | System-wide effects without reliable evidence |
| Weakening Defender, Firewall, Windows Update or memory integrity | Security takes precedence over performance |

## Deferred

**Suspending processes** relies on an undocumented API, can hang other applications that wait on the suspended
one, and does not directly free memory. It may return as an experimental option for applications the user picks.
