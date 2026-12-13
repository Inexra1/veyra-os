# Veyra installer preflight

The first installer milestone is deliberately read-only.

The GTK4 `veyra-installer` application reports the boot mode, CPU architecture and installed memory. It uses `lsblk --json` to list whole storage devices with their path, size, model, transport, removable/read-only flags, and child partition filesystems and mount points when reported. These are informational checks, not a claim that a machine meets a final minimum specification. It does not need administrator privileges to inspect this information.

## Explicitly not implemented

- Partition creation, resizing, deletion, or formatting.
- Installing a bootloader or changing EFI boot entries.
- Mounting target partitions or copying the operating system.
- Creating accounts or changing login-manager configuration.
- Automatic dual-boot setup or Windows partition detection guarantees.

The display is an inventory aid, not a promise that a disk is safe to modify. The installer must not infer that an unmounted disk is empty or disposable. Before any write-capable installation feature is added, it needs a reviewed partition plan, explicit target confirmation, safeguards against selecting the running live medium, Windows/EFI preservation checks, and a recovery path. Testing must cover both UEFI and legacy boot, GPT and MBR, encrypted systems, and failed/interrupted installs.

For the planned Windows dual-boot development setup, do not use this prototype to alter partitions. Back up important files and have an experienced adult review any future partitioning step.
