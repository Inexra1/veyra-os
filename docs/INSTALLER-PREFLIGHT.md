# Veyra installer preflight

The installer preview is deliberately read-only.

The GTK4 `veyra-installer` application reports boot mode, CPU architecture and installed memory. It uses `lsblk --json` to list whole storage devices with their path, size, model, transport, removable/read-only flags, and child partition filesystems and mount points when reported. Partition rows receive cautious informational labels for EFI System Partitions, likely Windows-related partitions, encrypted containers, swap, mounted partitions and unknown layouts.

Windows-related labels are heuristics based on available filesystem or partition-type metadata. They are not proof of a Windows installation. Mounted partitions are explicitly marked for review. Unknown partitions are never treated as empty or safe to use. The display is an inventory aid, not a recommendation to modify any disk.

The preview does not require administrator privileges to inspect this information.

## Explicitly not implemented

- Partition creation, resizing, deletion, or formatting.
- Installing a bootloader or changing EFI boot entries.
- Mounting target partitions or copying the operating system.
- Creating accounts or changing login-manager configuration.
- Automatic dual-boot setup or guaranteed Windows detection.
- Automatic target selection or any operation that writes to storage.

Before any write-capable installation feature is added, it needs a reviewed partition plan, explicit target confirmation, safeguards against selecting the running live medium, Windows/EFI preservation checks, and a recovery path. Testing must cover both UEFI and legacy boot, GPT and MBR, encrypted systems, and failed/interrupted installs.

For the planned Windows dual-boot development setup, do not use this prototype to alter partitions. Back up important files and have an experienced adult review any future partitioning step.
