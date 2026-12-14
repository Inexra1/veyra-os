# Desktop plan — implementation and verification map

This matrix maps [`MAC_DESKTOP_PLAN.md`](MAC_DESKTOP_PLAN.md) to the active
branch. It is an implementation map, not a completion statement. Rust CI,
package construction and the direct-kernel graphical QEMU session have passed
in runs 49164813905 and 49164813915 for the recorded baseline revision. Current
uncommitted Monitor worker/UI and interactive-QEMU harness edits have not yet
been built or executed; do not treat their planned assertions as acceptance
evidence. Firmware, interactive and hardware acceptance work remains tracked below.

## Current Monitor candidate validation (working tree at `40b6358`)

| State | Exact result |
| --- | --- |
| Passed | Python compile for `scripts/test-veyra-monitor-qemu.py`; shell syntax checks for `scripts/*.sh`, `scripts/veyra-session`, `scripts/veyra-qemu-graphical-test` and `packaging/build-deb.sh`; `git diff --check`; package-manifest, live-build-config, labwc, greetd, shell-app, session and image-manifest checks; Python extractor tests (4 passed). These are static/integration checks only and do not compile Monitor. |
| Blocked | `cargo fmt --all -- --check` was attempted and could not start: `cargo: command not found`. `rustc`, `rustfmt` and `rustup` are also absent. Clippy, workspace Rust tests/build, Debian package build and Rust-dependent optional-app integration therefore were not run. |
| Blocked | `qemu-system-x86_64`, `qemu-img`, `xorriso` and `tesseract` are absent. ISO construction/structural verification and graphical QEMU interaction cannot run in this checkout environment. `docker`, `podman`, `nerdctl`, `nix`, `virsh` and `multipass` are also absent, so there is no local VM/container fallback. |
| Remote environment unavailable | GitHub CLI authentication works, but `gh codespace create --repo Inexra1/veyra-os --branch arena/01dac408-veyra-os` was rejected with `you cannot create codespaces with that repository`; the Codespaces list is empty. Existing GitHub Actions runs can only test committed refs, not this dirty tree without violating the no-commit constraint. |
| Not run | No Monitor screenshot/OCR, GUI interaction, close/reopen lifecycle evidence, guest/Monitor RAM or CPU measurements, refresh-latency measurement, or desktop post-Monitor verification was produced. Do not infer these from the prior baseline workflows. |

The practical target is a disposable Ubuntu 24.04 VM with this exact working
tree copied into it and the dependencies installed as in the CI/ISO workflows
(stable Rust, GTK build dependencies, QEMU, xorriso and Tesseract). Existing
GitHub Actions links cover only committed baseline revisions; they cannot
validate these uncommitted files.

## Foundations retained (plan decision / explicit non-goal)

| Plan requirement | Active implementation | Dependency / test | Status |
| --- | --- | --- | --- |
| Debian 13 Trixie, systemd, greetd and Debian kernel | Existing live-build scripts, package lists and greetd hooks remain the base | `scripts/check-live-build-config.sh`; dependency-resolution job; real ISO workflow | Build and direct-kernel graphical session passed in runs 49164813905 and 49164813915; firmware boot pending |
| labwc as initial Wayland compositor | `config/labwc/*`, `scripts/veyra-session` | `scripts/check-labwc-config.sh`, `scripts/test-veyra-session.sh`, live session | Configuration checks and QEMU live session passed; interactive window-management behavior pending |
| Rust/GTK4 applications, launcher, settings, monitor and doctor | Existing workspace plus `veyra-appearance` shared integration | `cargo fmt`, Clippy, workspace tests/build and Debian package job | Passed in Rust CI run 49164813905, including monitor filter/sort tests; monitor UI interaction still needs manual acceptance |
| Foot, PCManFM and Mako remain; no heavy compositor replacement | Existing package list and session configuration | package/config checks and live session | Preserved; hardware/session validation pending |
| No copied Apple or third-party brand assets, fake global menu, or mandatory effects | Veyra geometric mark and typed color tokens; no global-menu claims; no blur/continuous animation | docs, source review, package asset checks | Policy reflected in source; visual review pending |

## Phase A — audit and design contract

| Requirement | Mapping | Verification / status |
| --- | --- | --- |
| Map each desktop feature to code, dependencies and tests | This matrix plus `docs/SHELL-LAYOUT.md`, `docs/LAUNCHER.md` and `docs/OPTIONAL-APPLICATIONS.md` | Documented; review after CI is still required |
| Record layout and original visual tokens | `veyra-appearance` palette; panel/dock layout in `veyra-panel` and `veyra-dock` | Source-defined; screenshot/contrast review pending |
| Verify Debian Trixie labwc capabilities before exposing decoration controls | labwc remains unchanged; unsupported decoration controls are deliberately not exposed | No compositor replacement; confirm exact target package/live behavior before adding controls |

## Phase B — core shell composition

| Requirement | Mapping | Dependencies / tests | Status |
| --- | --- | --- | --- |
| Veyra menu and active application identification; do not fake global menus | Veyra `MenuButton`; active label from the existing wlroots foreign-toplevel protocol, resolved through installed GIO entries | GTK4, existing `wayland-client`/`wayland-protocols-wlr`, GIO; launcher-core unit test | Implemented in source; Rust/package CI and baseline QEMU session passed; feature-specific interaction pending |
| Center clock and calendar popover | GTK `MenuButton` + `Calendar`; saved locale/12h/24h formats | GTK4/GLib; appearance-core clock unit test | Implemented in source; Rust/package CI passed; keyboard/live interaction pending |
| Network/audio/battery/resource and notification controls | NM editor, pavucontrol, System Monitor, Mako `makoctl`; unavailable controls are disabled/labelled | Existing Debian packages; status unit tests; session/manual tests | Source and package baseline pass; QEMU session smoke passed; hardware/service-specific action checks pending |
| Workspace controls | Existing `ext-workspace-v1` monitor and background activation; popover keeps panel compact | Existing Wayland protocol dependencies; shell-core tests | Source tests and baseline QEMU session passed; compositor-specific interaction remains unverified |
| Dock, launcher handoff, stable pins and running activation | GIO desktop IDs for all installed apps; running-window protocol and activation fallback; pin-file watch | GLib/GIO, existing wlroots protocol; shell-core tests and C catalog integration test | Rust/package CI and catalog integration test passed; end-to-end launcher/pin interaction pending |
| Keyboard focus, names and tooltips | GTK default button focus, launcher arrows/Enter/Escape, accessible labels/tooltips | GTK4; launcher-core tests; keyboard-only manual gate | Source implemented; live accessibility review pending |
| Compact-screen handling | Workspace controls and menu actions are grouped in popovers; dock has a compact density mode | GTK4; settings tests and screenshots | Source implemented; two-resolution screenshot gate pending |

## Phase C — visual consistency

| Requirement | Mapping | Verification / status |
| --- | --- | --- |
| Shared light/dark/system theme and Veyra accent tokens | `veyra-appearance` applies typed per-user settings and updates running GTK apps through a directory monitor | Settings-core serialization tests; GTK package build; live contrast tests | Rust/package CI passed; live contrast and theme propagation review pending |
| Conservative borders, focus, hover and compact dock; no default magnification | Shared GTK CSS; subtle Veyra mark/glyphs; Reduce Motion turns off the short optional hover transition | GTK/theme tests; screenshot review | Implemented in source; visual verification pending |
| Original wallpapers and finished icon artwork | No copied assets are added; existing neutral Veyra glyphs remain | Asset/source review | Finished wallpaper/icon artwork remains future work |
| Labwc titlebar radius/shadows | No new configuration is exposed until target labwc options are tested | Debian package/version and live compositor test required | Not implemented; explicitly not claimed |

## Phase D — settings and system integration

| Requirement | Mapping | Verification / status |
| --- | --- | --- |
| Persist settings safely per user and preserve older motion-only TOML | Typed `DesktopSettings`, safe defaults, atomic `settings.toml` replacement | TOML round-trip/legacy-file tests | Core tests and package build passed in Rust CI; live persistence across logout/login pending |
| Make available settings change the actual shell | GTK theme/accent, clock format, resource-summary visibility, dock density and pin updates | Settings-core tests, file-monitor behavior, live logout/login | Implemented in source; running-session verification pending |
| Expose only implemented controls | Settings UI offers implemented GTK/shell preferences; unsupported blur, transparency, wallpaper and labwc decoration controls are explained, not presented as working | Manual Settings review | Source implemented; visual review pending |
| Real status control surfaces | Network/audio settings tools, System Monitor power controls, Mako dismiss/restore commands | Config tests plus interactive live-session checks | Launch wiring implemented; target behavior pending |
| Keep automatic login explicit to the live image/deployment, not installed defaults | Existing greetd examples and live hook remain separate | greetd checks and image review | Foundation preserved; interactive logout/recovery gate pending |

## Phase E — performance and reliability

| Requirement | Mapping | Verification / status |
| --- | --- | --- |
| Avoid UI-thread waits and high-frequency polling | Existing workspace/toplevel monitors are event-driven. Current Monitor edits move procfs sampling to a worker, drain a bounded channel on GTK's main thread, and signal cooperative worker shutdown on window close | Rust review/tests plus actual GTK/QEMU responsiveness measurements | Worker/UI changes are unbuilt and unmeasured; acceptance pending. Sorting and rendering remain on GTK until measurements establish whether further offloading is needed |
| Measure idle guest and host separately after settling | QEMU guest reporter waits two minutes; host QEMU RSS/CPU sampled independently; framebuffer checked | `scripts/test-live-kernel-boot.sh`, `scripts/veyra-qemu-graphical-test` | Passed in ISO/QEMU run 49164813915; latest baseline values and QEMU limitations are recorded in `ROADMAP.md` |
| Exercise optional app package dependencies and resources | Pinned package manifest, clean Debian 13 dependency install, OpenJDK and GIO discovery/launch, Xvfb smoke, GNU-time RSS reports | `scripts/test-third-party-apps.sh` and CI artifact | Passed in Rust/optional-app CI run 49164813905; interactive app workflows remain pending |
| Fix report/timeout failures before claiming QEMU success | Failure context and QEMU session logs are uploaded; direct-kernel test has a bounded timeout | ISO workflow | The direct-kernel graphical QEMU check passed in run 49164813915; full firmware boot remains a separate test |

## Phase F — release validation

| Requirement | Mapping | Status |
| --- | --- | --- |
| Real build/package, ISO contents and graphical session | CI build plus `scripts/verify-live-image.sh` and `scripts/test-live-kernel-boot.sh`; preserve artifacts | Rust/package CI and ISO structure plus direct-kernel graphical QEMU test passed (runs 49164813905 and 49164813915); full firmware startup and interactive acceptance remain pending |
| Full ISO BIOS and UEFI bootloader paths | Manual VM tests separate from direct kernel test | Pending |
| Monitor launch, metrics, process list, name/PID search, empty/cleared results, all sort directions, resize, refresh responsiveness, close/reopen and resource growth | `scripts/test-veyra-monitor-qemu.py` driven against the live ISO by `scripts/test-live-kernel-boot.sh`; screenshots/OCR and serial measurements are workflow artifacts | Harness added but unvalidated; no interactive evidence or resource measurements exist yet |
| Verify panel, dock, labwc, Wayland and Mako after Monitor lifecycle; visual/interactive input, multi-resolution screenshots, keyboard-only and accessibility review | `scripts/veyra-qemu-graphical-test`, `config/live-build/LIVE-IMAGE-VALIDATION.md` and shell docs | Monitor-lifecycle checks added but not run; remaining visual and accessibility review pending |
| Physical Wi-Fi/audio/Bluetooth/suspend/battery/scaling | Hardware test matrix | Pending |
| Full BlueJ project creation/compile/save/reopen and real document workflows | Optional-app acceptance work | Not covered by process-start smoke; pending |
| Release or product-completion claim | Requires successful build, actual graphical QEMU, BIOS/UEFI, interactive and hardware acceptance | Not claimed |

## Optional vendor application integration

| App | Official source pin | Integration path | Acceptance evidence required |
| --- | --- | --- | --- |
| WordCraft, GridCraft, DeckCraft | `storytold/*` release `.deb` assets, pinned SHA-256 and package metadata in `packaging/third-party-apps.json` | Explicit optional install helper; desktop entries enter GIO launcher/dock catalog | Verify archive digest, control/deps, MIT/Apache licenses + upstream NOTICE/ATTRIBUTION, install, GIO discover/launch, GUI smoke/RSS |
| BlueJ | `k-pet-group/BlueJ-Greenfoot` release `BLUEJ-RELEASE-6.0.1`, official amd64 `.deb` | Optional package with bundled BlueJ JDK; Debian `default-jdk` also installed for system Java | Verify license/third-party docs, package install, Java compile/run and Xvfb startup; full IDE workflow remains manual |
| Brave | `brave/brave-browser` pinned release `.deb` | Optional package installed from its pinned official release; package side-effects are recorded | Verify hash, Debian dependencies, copyright file, desktop/GIO discovery, local headless render and APT/keyring side-effects |
| OpenJDK | Debian 13 `default-jdk` | Debian Trixie APT; not a downloaded vendor package | Compile/run a sample Java program and record package version |

The optional-app SHA-256 values were taken from official GitHub release-asset
metadata and are checked after download. Detached OpenPGP signature validation
is not implemented. No optional package is currently embedded in the minimal
live ISO. Package download, installation, dependency checks and smoke launches
passed in optional-app CI run 49164813905. Full BlueJ project workflows and
other interactive app acceptance remain manual and pending.
