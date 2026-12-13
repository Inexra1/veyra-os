# Veyra installer preflight

The installer preview is deliberately read-only.

The GTK4 `veyra-installer` application reports boot mode, CPU architecture and installed memory. It uses `lsblk --json` to list whole storage devices with their path, size, model, serial number, WWN, partition-table type (when reported), transport, removable/read-only flags, and child partition filesystems and mount points. Serial/WWN values help distinguish drives with similar model names; they may be unavailable or blank on some devices. Partition rows receive cautious informational labels for EFI System Partitions, likely Windows-related partitions, encrypted containers, swap, mounted partitions and unknown layouts.

The per-device assessment exposes separate counts for EFI, likely Windows-related (heuristic), encrypted, swap, mounted and unknown partitions, alongside the partition-table type and removable/read-only flags. These are independent inventory signals: a partition can match more than one safety concern, and the counts are not a free-space calculation or a proposed partition layout.

Each disk also receives review notes. These flag removable or read-only devices, mounted partitions, EFI System Partitions, possible Windows/data partitions, encrypted storage and unknown partition metadata. Every disk is explicitly marked as review-only: the application never labels a disk or partition safe for installation.

Windows-related labels are heuristics based on available filesystem or partition-type metadata. They are not proof of a Windows installation. Unknown partitions are never treated as empty or safe to use. The display is an inventory and caution report, not a recommendation to modify any disk.

The preview does not require administrator privileges to inspect this information.

The inventory also produces a read-only per-device assessment with partition counts, a count of partitions carrying protected/unknown characteristics, and a live-media mount check for common Debian live mount paths (`/cdrom`, `/run/live/`, and `/lib/live/mount/`). A detected live medium is explicitly excluded from any future target consideration. This detection is best-effort and does not prove that every possible live-media layout has been found. Even when no warning is detected, the assessment does not approve a target: partition planning and installation remain disabled.

The assessment separately identifies partitions mounted as `/`, `/boot`, or `/boot/efi` and explicitly warns that the disk must be excluded from installation targets. This is an additional guardrail, not a complete proof that a disk is safe or unsafe; all mounted partitions remain subject to manual review.

## Explicitly not implemented

- Partition creation, resizing, deletion, or formatting.
- Installing a bootloader or changing EFI boot entries.
- Mounting target partitions or copying the operating system.
- Creating accounts or changing login-manager configuration.
- Automatic dual-boot setup or guaranteed Windows detection.
- Automatic target selection or any operation that writes to storage.

Before any write-capable installation feature is added, it needs a reviewed partition plan, explicit target confirmation, safeguards against selecting the running live medium, Windows/EFI preservation checks, and a recovery path. Testing must cover both UEFI and legacy boot, GPT and MBR, encrypted systems, and failed/interrupted installs.

For the planned Windows dual-boot development setup, do not use this prototype to alter partitions. Back up important files and have an experienced adult review any future partitioning step.
