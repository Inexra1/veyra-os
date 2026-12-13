# Veyra live image

The live image is the next packaging milestone. The current configuration is
an initial amd64 Debian stable live-build setup, not yet a validated release
image.

## Build

On a Debian development system, install `live-build` and the build dependencies
required by the selected Debian release. From the repository root:

```sh
sh packaging/build-deb.sh
sudo sh scripts/build-live-image.sh
```

The script creates its working tree under `target/live-build`, copies the
Veyra application package into the local chroot package pool, configures
Debian live-build to use the moving `stable` suite, and invokes `lb build`.
The ISO output remains inside that build directory.

## Current limits

- amd64 only; other architectures are not configured.
- The Debian suite is `stable`, so rebuilds can change as Debian stable moves.
- Package availability and all dependency names still require validation on
  the actual target release.
- The live session's greetd configuration, default live user, persistence,
  installer flow, graphics drivers and shutdown behavior are not yet
  configured or validated.
- The script does not write to disks, install to a computer, or change the
  host system's boot configuration.
- An ISO build succeeding does not prove that it boots or works on hardware.
