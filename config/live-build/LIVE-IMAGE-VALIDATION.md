# Veyra live image validation checklist

This checklist applies to the amd64 live ISO. It is a test plan, not evidence
that every test has passed.

## 1. Artifact integrity

- Confirm the workflow completed successfully.
- Download the `veyra-live-amd64` artifact.
- Check the ISO digest against `SHA256SUMS`.
- Read `BUILD-INFO.txt` and record the source commit and image size.

## 2. Automated QEMU kernel/userspace smoke test

The ISO workflow runs `scripts/test-live-kernel-boot.sh` with QEMU TCG.
It boots the ISO's actual live kernel and initramfs, waits for
`graphical.target`, checks greetd startup, and waits for a guest-side resource
report emitted to the serial console.

The test profile allocates 4 GiB RAM, presents 2 virtual CPU cores with 2
threads per core (4 logical CPUs), and attaches a disposable 32 GiB QCOW2 disk
with combined read/write throughput limited to 50,000,000 bytes per second.
The memory capacity and CPU topology are configured; DDR3L voltage (1.2 V)
and 1600 MT/s memory timings are not electrically or temporally emulated.
QEMU TCG cannot guarantee a hard 1.9 GHz execution-frequency ceiling.

The guest report records total, available and used RAM, a five-second guest
CPU busy percentage sample, and the largest processes by resident memory.
The test also records peak host-side QEMU RSS and host scheduler CPU percentage.
Host QEMU RSS is not the same as guest-used RAM, and host CPU percentage is not
the guest CPU busy percentage. These are startup-time samples, not a full
idle-session benchmark; the report runs shortly after the graphical target
starts and should not be presented as settled desktop idle usage.

The test deliberately loads the kernel/initramfs directly, so it does **not**
exercise the ISO bootloader or firmware path and does not prove that the
graphical session is visually usable. A passing result is only a kernel and
userspace smoke test with resource snapshots.

## 3. Virtual-machine boot

Use a disposable virtual machine with no physical disks or shared host folders
attached. Test both UEFI and legacy BIOS boot if supported.

- Confirm the ISO reaches the Debian live boot environment.
- Confirm greetd starts the Veyra session.
- Confirm the Veyra panel, dock and launcher appear.
- Open and close Foot and PCManFM.
- Open Settings and check notifications and workspaces.
- Test network status, logout, reboot and shutdown.

## 4. Safety and limits

- Do not attach a real laptop disk to the VM.
- Do not test installation or partitioning; the Debian installer is disabled.
- Do not treat a successful VM boot as proof of real-hardware compatibility.
- Record graphics, audio, network, suspend and shutdown limitations separately.
- For a true idle-RAM benchmark, wait at least two minutes after the full desktop
  appears and measure guest memory and CPU over a separate sustained interval.

## 5. Release gate

The image is not a Veyra OS release until the artifact is reproducible, the
virtual-machine checklist has been completed, critical defects are fixed, and
hardware testing has been performed separately. A successful CI package build
or ISO creation alone does not satisfy this gate.
