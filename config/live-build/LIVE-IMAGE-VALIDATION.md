# Veyra live image validation checklist

This checklist applies to the first amd64 live ISO. It is a test plan, not
evidence that any test has passed.

## 1. Artifact integrity

- Confirm the workflow completed successfully.
- Download the `veyra-live-amd64` artifact.
- Check that the ISO is non-empty.
- Compare the ISO digest with `SHA256SUMS`.
- Read `BUILD-INFO.txt` and record the source commit and exact image size.

## 2. Automated QEMU kernel/userspace smoke test

The ISO workflow runs `scripts/test-live-kernel-boot.sh` with QEMU TCG.
It boots the ISO's actual live kernel and initramfs, waits for
`graphical.target`, and checks that greetd starts. This catches failures in
kernel startup, live-media discovery, systemd startup and the display-manager
service.

This test deliberately loads the kernel/initramfs directly, so it does **not**
exercise the ISO bootloader or firmware path and does not prove that the
graphical session is visually usable. A passing result is only a kernel and
userspace smoke test.

## 3. Virtual-machine boot

Use a disposable virtual machine with no physical disks or shared host folders
attached. Start with modest resources (2 virtual CPUs and 2–3 GiB RAM) and test
both UEFI and legacy BIOS boot if the VM supports both.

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
