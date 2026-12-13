# Optional education, office and web applications

Veyra keeps large third-party programs out of the minimal live image. On a
Debian 13 Trixie **amd64** installation, the optional application bundle can be
prepared and installed explicitly:

```sh
sh scripts/prepare-third-party-apps.sh
sudo sh scripts/install-third-party-apps.sh
```

The first command downloads the pinned official GitHub release assets in
[`packaging/third-party-apps.json`](../packaging/third-party-apps.json), checks
the committed SHA-256 digest and byte size, and checks each Debian package's
name, version and architecture. It also stages Brave's official APT archive
keyring below the ignored `target/` directory and verifies its committed
SHA-256 digest and byte size. No packages are installed by this command.

The second command verifies the cached app-package hashes again, asks for
confirmation, installs Debian's `default-jdk`, configures Brave's stable APT
source with a repository-scoped `Signed-By` keyring, and lets APT resolve the
vendor dependencies. The Brave keyring is fetched from Brave's official HTTPS
endpoint and checked against the committed size and SHA-256 pin; APT then
validates repository metadata against that key. This adds the official Brave
source for future browser updates. The installer requires working Debian APT
configuration and network access. The optional bundle is not built into the
live ISO by default.

After installation, the applications' official desktop entries are discovered
by Veyra Launcher and can be pinned in **Veyra Settings → Dock favourites**.
The dock launches applications through GIO desktop application records rather
than a Veyra-maintained list of executable aliases.

## Pinned upstream packages

The manifest pins official x86_64/amd64 release assets and records the package
identity and principal licensing terms:

| Application | Pinned version | Debian package | Principal license / notices |
| --- | --- | --- | --- |
| WordCraft | 0.21.0 | `wordcraft` | MIT OR Apache-2.0; upstream `NOTICE`, `ATTRIBUTION.md`, fonts and bundled third-party notices are retained |
| GridCraft | 0.20.0 | `gridcraft` | MIT OR Apache-2.0; upstream `NOTICE`, `ATTRIBUTION.md` and bundled notices are retained |
| DeckCraft | 0.20.0 | `deckcraft` | MIT OR Apache-2.0; upstream `NOTICE`, `ATTRIBUTION.md` and bundled notices are retained |
| BlueJ | 6.0.1 | `bluej` | GPL version 2 with Classpath Exception; upstream third-party license text is retained |
| Brave Browser | 1.101.63 | `brave-browser` | MPL-2.0 source with separate Chromium/bundled-component notices; upstream Debian copyright file is retained |
| OpenJDK | Debian Trixie `default-jdk` | Debian APT | Installed from the configured Debian archive; BlueJ's bundled runtime is separate |

Craft packages are large (about 355 MB combined). BlueJ and Brave add a further
roughly 464 MB of download data. A Java development kit and recommended graphics
libraries also use disk space. These applications run only when launched; Veyra
does not start them as background services.

WordCraft's upstream Debian metadata declares `libc6 (>= 2.35)`, `libgcc-s1`,
`libxkbcommon0`, and `libvulkan1 | libegl1` as hard dependencies. The related
GridCraft and DeckCraft packages have comparable graphics/runtime dependencies;
DeckCraft also declares an ALSA runtime alternative. The packages recommend
Wayland/X11 integration, Mesa, portals, and (for WordCraft) speech support. The
actual release package control data and Debian 13 dependency resolution are
checked by CI, rather than inferred from the source metadata alone. BlueJ's
pinned official package bundles a JDK and JavaFX distribution; the separate
`default-jdk` package supplies the system Java compiler and runtime. Brave's
pinned browser package requires `brave-keyring`; APT resolves that supporting
package from Brave's stable repository after the integration test installs its
source-scoped keyring. The keyring package version is currently resolved by
APT rather than pinned in the app manifest. Brave's package control metadata,
installation effects, and signed APT source scope are reported by the
integration job.

## Verification performed by CI

The `optional-apps` job in Rust CI is configured to run in a clean
`debian:trixie-slim` container. It disables the base image's `/usr/share/doc`
exclusion before installing vendor packages so upstream license files are
actually present for inspection. It records package dependency fields and
installed versions, checks all manifest-listed license/notice files and desktop
entries, validates desktop files, compiles and runs a small OpenJDK program,
compiles Veyra's GLib/GIO application-catalog bridge, and exercises catalog
discovery and launch requests for all five vendor apps. It also checks that the
Brave repository uses `Signed-By` and that its key is not left globally trusted.
The job then checks that the four GTK/Java desktop programs remain alive in a
temporary Xvfb session and runs Brave's local headless renderer. GNU `time`
reports per-app peak RSS and elapsed smoke-test time; these are CI-container
measurements, **not** target-laptop benchmarks. The report and console log are
uploaded even when a test fails.

App-package SHA-256 values are checked against the pinned release-asset
metadata; the Brave keyring is pinned by its observed official HTTPS asset size
and SHA-256. The workflow does not currently verify detached OpenPGP signatures
for the downloaded app packages. A successful package/launch smoke test is not
a substitute for interactive document editing, BlueJ project workflows, media
playback, hardware GPU testing, or a full graphical session test.

Before updating a pin, review the vendor release, package control fields,
dependency set, license and notices, desktop entry, package scripts, keyring or
APT-source changes, and launch/resource report. Do not silently float to an
unreviewed latest release.
