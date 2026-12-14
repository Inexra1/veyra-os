# Veyra live image validation checklist

This checklist applies to the first amd64 live ISO. It is a test plan, not
evidence that any test has passed.

## 1. ISO structure and artifact integrity

The workflow runs `scripts/verify-live-image.sh` before QEMU. It inspects the
ISO's BIOS and UEFI El Torito entries, live kernel/initramfs, embedded
SquashFS, Veyra executables and greetd configuration. This verifies ISO
contents, not that firmware can boot it.

- Confirm the workflow completed successfully.
- Download the `veyra-live-amd64` artifact.
- Check that the ISO is non-empty.
- Compare the ISO digest with `SHA256SUMS`.
- Read `BUILD-INFO.txt` and record the source commit and exact image size.

## 2. Automated QEMU graphical-session smoke test

The ISO workflow runs `scripts/test-live-kernel-boot.sh`. It boots the ISO's
kernel and initramfs with a virtio display and VNC framebuffer, then requires a
connected DRM output, the live `user` account, active `graphical.target` and
greetd, labwc, a Wayland socket, the Veyra session identity, and live panel,
dock, and Mako processes. It captures and checks a nonblank framebuffer; a text
greeter or `graphical.target` alone cannot pass. The guest reporter waits two
minutes after session readiness before sampling guest RAM and CPU. Host QEMU
RSS and CPU are sampled separately.

The QEMU test sizes guest RAM and vCPU count from the host resources
available to the runner (leaving headroom for the host OS and test harness),
uses QEMU TCG with virtio devices, and boots the live image without attaching
an extra test disk or applying artificial CPU, RAM, disk, or I/O limits. TCG
does not emulate a fixed guest CPU frequency or physical RAM timings. These are
startup/settled-session smoke-test measurements, not physical-laptop results.

This test boots the extracted kernel/initramfs directly. It **does not** test
the ISO bootloader, BIOS or UEFI paths, or interactive mouse/keyboard behavior.
Those remain separate manual acceptance tests.

## 3. Full ISO virtual-machine boot

Use a disposable virtual machine with no physical disks or shared host folders
attached. Test both UEFI and legacy BIOS boot if the VM supports both.

- Confirm that the ISO reaches the Debian live boot environment.
- Confirm that the expected live account is `user`.
- Confirm that greetd starts the Veyra session without requiring a password.
- Confirm that the Veyra panel, dock and launcher appear.
- Open and close Foot and PCManFM.
- Open Settings and the system monitor.
- Check that notifications and workspace shortcuts respond.
- Check that network status is visible when a virtual network adapter is enabled.
- Log out or end the session and confirm the fallback greeter appears.
- Reboot and shut down from the desktop; confirm the VM responds correctly.

## 4. Safety and limits

- Do not attach a real laptop disk to the VM.
- Do not test installation or partitioning; the Debian installer is disabled.
- Do not treat a successful VM boot as proof of real-hardware compatibility.
- Record graphics, audio, network, suspend and shutdown limitations separately.
- Measure idle RAM only after the desktop has settled, and record the VM memory
  allocation and measurement method.

## 5. Release gate

The image is not a Veyra OS release until the artifact is reproducible, the
virtual-machine checklist has been completed, critical defects are fixed, and
hardware testing has been performed separately. A successful CI package build
or ISO creation alone does not satisfy this gate.
