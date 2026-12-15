use gtk::prelude::*;
use gtk::{
    Application, ApplicationWindow, Box as GtkBox, Label, ListBox, ListBoxRow, Orientation,
    ScrolledWindow,
};
use serde_json::Value;
use std::cell::Cell;
use std::process::Command;
use veyra_appearance::watch_settings;

const APP_ID: &str = "org.veyra.Installer";

#[derive(Clone, Debug, PartialEq, Eq)]
struct StorageAssessment {
    partition_count: usize,
    protected_partition_count: usize,
    efi_partition_count: usize,
    windows_heuristic_count: usize,
    encrypted_partition_count: usize,
    swap_partition_count: usize,
    mounted_partition_count: usize,
    unknown_partition_count: usize,
    partition_table: String,
    removable: bool,
    read_only: bool,
    live_media_detected: bool,
    system_mounts: Vec<String>,
    summary: String,
}

fn assess_storage_device(device: &Value) -> StorageAssessment {
    let partitions = device
        .get("children")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let live_media_detected = partitions.iter().any(|partition| {
        partition
            .get("mountpoints")
            .and_then(Value::as_array)
            .is_some_and(|mountpoints| {
                mountpoints
                    .iter()
                    .filter_map(Value::as_str)
                    .any(|mountpoint| {
                        mountpoint == "/cdrom"
                            || mountpoint.starts_with("/run/live/")
                            || mountpoint.starts_with("/lib/live/mount/")
                    })
            })
    });
    let system_mounts = partitions
        .iter()
        .flat_map(|partition| {
            let name = optional_text(partition.get("name"));
            partition
                .get("mountpoints")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .filter(|mountpoint| matches!(*mountpoint, "/" | "/boot" | "/boot/efi"))
                .map(move |mountpoint| format!("{name}:{mountpoint}"))
        })
        .collect::<Vec<_>>();
    let count_matching = |predicate: fn(&Value) -> bool| {
        partitions
            .iter()
            .filter(|partition| predicate(partition))
            .count()
    };
    let efi_partition_count = count_matching(|partition| {
        optional_text(partition.get("parttype"))
            .eq_ignore_ascii_case("c12a7328-f81f-11d2-ba4b-00a0c93ec93b")
    });
    let windows_heuristic_count = count_matching(|partition| {
        let filesystem = optional_text(partition.get("fstype"));
        let part_type = optional_text(partition.get("parttype"));
        filesystem.eq_ignore_ascii_case("ntfs")
            || part_type.eq_ignore_ascii_case("ebd0a0a2-b9e5-4433-87c0-68b6b72699c7")
            || part_type.eq_ignore_ascii_case("de94bba4-06d1-4d40-a16a-bfd50179d6ac")
    });
    let encrypted_partition_count = count_matching(|partition| {
        optional_text(partition.get("fstype")).eq_ignore_ascii_case("crypto_luks")
    });
    let swap_partition_count = count_matching(|partition| {
        optional_text(partition.get("fstype")).eq_ignore_ascii_case("swap")
    });
    let mounted_partition_count = count_matching(has_mountpoint);
    let unknown_partition_count =
        count_matching(|partition| optional_text(partition.get("fstype")) == "—");
    let partition_table = optional_text(device.get("pttype"));
    let removable = device.get("rm").and_then(Value::as_bool).unwrap_or(false);
    let read_only = device.get("ro").and_then(Value::as_bool).unwrap_or(false);
    let protected_partition_count = partitions
        .iter()
        .filter(|partition| classify_partition(partition) != "other data partition")
        .count();
    let summary = if live_media_detected {
        "Live-media mount detected; exclude this device from any future install target.".to_owned()
    } else if !system_mounts.is_empty() {
        format!(
            "Running system/boot mount detected ({}); exclude this disk from install targets.",
            system_mounts.join(", ")
        )
    } else if protected_partition_count > 0 {
        format!(
            "Review required: {protected_partition_count} of {} partitions have protected or unknown characteristics.",
            partitions.len()
        )
    } else {
        "Review required: no partition is approved as an installation target.".to_owned()
    };
    StorageAssessment {
        partition_count: partitions.len(),
        protected_partition_count,
        efi_partition_count,
        windows_heuristic_count,
        encrypted_partition_count,
        swap_partition_count,
        mounted_partition_count,
        unknown_partition_count,
        partition_table,
        removable,
        read_only,
        live_media_detected,
        system_mounts,
        summary,
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Disk {
    name: String,
    path: String,
    size: String,
    model: String,
    serial: String,
    wwn: String,
    partition_table: String,
    transport: String,
    removable: bool,
    read_only: bool,
    filesystem: String,
    mountpoints: String,
    partitions: Vec<String>,
    review_notes: Vec<String>,
    assessment: StorageAssessment,
}

fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1000.0 && unit < UNITS.len() - 1 {
        value /= 1000.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} B", bytes)
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

fn optional_text(value: Option<&Value>) -> String {
    value.and_then(Value::as_str).unwrap_or("—").to_owned()
}

fn parse_disks(contents: &str) -> Result<Vec<Disk>, String> {
    let root: Value = serde_json::from_str(contents).map_err(|error| error.to_string())?;
    let devices = root
        .get("blockdevices")
        .and_then(Value::as_array)
        .ok_or_else(|| "lsblk output has no blockdevices array".to_owned())?;
    let mut disks = Vec::new();
    for device in devices {
        if device.get("type").and_then(Value::as_str) != Some("disk") {
            continue;
        }
        let bytes = device.get("size").and_then(Value::as_u64).unwrap_or(0);
        let mountpoints = device
            .get("mountpoints")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "—".to_owned());
        let review_notes = storage_review_notes(device);
        let assessment = assess_storage_device(device);
        let partitions = device
            .get("children")
            .and_then(Value::as_array)
            .map(|children| {
                children
                    .iter()
                    .map(|partition| {
                        let name = optional_text(partition.get("name"));
                        let size = partition
                            .get("size")
                            .and_then(Value::as_u64)
                            .map(format_bytes)
                            .unwrap_or_else(|| "size unknown".to_owned());
                        let filesystem = optional_text(partition.get("fstype"));
                        let classification = classify_partition(partition);
                        let mounted = partition
                            .get("mountpoints")
                            .and_then(Value::as_array)
                            .map(|items| {
                                items
                                    .iter()
                                    .filter_map(Value::as_str)
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            })
                            .filter(|value| !value.is_empty())
                            .unwrap_or_else(|| "not mounted".to_owned());
                        format!("{name} · {size} · {filesystem} · {classification} · {mounted}")
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        disks.push(Disk {
            name: optional_text(device.get("name")),
            path: optional_text(device.get("path")),
            size: format_bytes(bytes),
            model: optional_text(device.get("model")),
            serial: optional_text(device.get("serial")),
            wwn: optional_text(device.get("wwn")),
            partition_table: optional_text(device.get("pttype")),
            transport: optional_text(device.get("tran")),
            removable: device.get("rm").and_then(Value::as_bool).unwrap_or(false),
            read_only: device.get("ro").and_then(Value::as_bool).unwrap_or(false),
            filesystem: optional_text(device.get("fstype")),
            mountpoints,
            partitions,
            review_notes,
            assessment,
        });
    }
    Ok(disks)
}

fn has_mountpoint(partition: &Value) -> bool {
    partition
        .get("mountpoints")
        .and_then(Value::as_array)
        .is_some_and(|items| {
            items
                .iter()
                .any(|item| item.as_str().is_some_and(|path| !path.is_empty()))
        })
}

fn storage_review_notes(device: &Value) -> Vec<String> {
    let mut notes = Vec::new();
    let children = device
        .get("children")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();

    if device.get("rm").and_then(Value::as_bool) == Some(true) {
        notes.push("Removable device: verify its identity carefully.".to_owned());
    }
    if device.get("ro").and_then(Value::as_bool) == Some(true) {
        notes.push("Device is reported read-only.".to_owned());
    }
    if children.iter().any(has_mountpoint) {
        notes.push("One or more partitions are mounted; manual review is required.".to_owned());
    }
    if children.iter().any(|partition| {
        partition
            .get("parttype")
            .and_then(Value::as_str)
            .is_some_and(|value| value.eq_ignore_ascii_case("c12a7328-f81f-11d2-ba4b-00a0c93ec93b"))
    }) {
        notes.push(
            "EFI System Partition detected; preserve it unless a reviewed plan says otherwise."
                .to_owned(),
        );
    }
    if children.iter().any(|partition| {
        let filesystem = partition
            .get("fstype")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_ascii_lowercase();
        let part_type = partition
            .get("parttype")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_ascii_lowercase();
        filesystem == "ntfs"
            || part_type == "ebd0a0a2-b9e5-4433-87c0-68b6b72699c7"
            || part_type == "de94bba4-06d1-4d40-a16a-bfd50179d6ac"
    }) {
        notes.push(
            "Possible Windows/data partition detected; this is heuristic, not proof.".to_owned(),
        );
    }
    if children.iter().any(|partition| {
        partition
            .get("fstype")
            .and_then(Value::as_str)
            .is_some_and(|value| value.eq_ignore_ascii_case("crypto_luks"))
    }) {
        notes.push("Encrypted storage detected; contents are not inspected or changed.".to_owned());
    }
    if children.iter().any(|partition| {
        partition
            .get("fstype")
            .and_then(Value::as_str)
            .is_none_or(str::is_empty)
    }) {
        notes.push("Unknown partition metadata present; do not assume it is unused.".to_owned());
    }

    notes.push(
        "Review-only inventory: no disk or partition is marked safe for installation.".to_owned(),
    );
    notes
}

fn classify_partition(partition: &Value) -> &'static str {
    let filesystem = partition
        .get("fstype")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    let part_type = partition
        .get("parttype")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    let mounted = partition
        .get("mountpoints")
        .and_then(Value::as_array)
        .is_some_and(|items| {
            items
                .iter()
                .any(|item| item.as_str().is_some_and(|path| !path.is_empty()))
        });

    if mounted {
        "mounted — review before any future use"
    } else if part_type == "c12a7328-f81f-11d2-ba4b-00a0c93ec93b" {
        "EFI System Partition"
    } else if filesystem == "ntfs"
        || part_type == "ebd0a0a2-b9e5-4433-87c0-68b6b72699c7"
        || part_type == "de94bba4-06d1-4d40-a16a-bfd50179d6ac"
    {
        "likely Windows-related — heuristic only"
    } else if filesystem == "crypto_luks" {
        "encrypted container"
    } else if filesystem == "swap" {
        "swap space"
    } else if filesystem.is_empty() {
        "unknown — do not assume unused"
    } else {
        "other data partition"
    }
}

fn total_memory_gib(contents: &str) -> Option<f64> {
    let kib = contents.lines().find_map(|line| {
        let mut fields = line.split_whitespace();
        (fields.next()? == "MemTotal:").then(|| fields.next()?.parse::<u64>().ok())?
    })?;
    Some(kib as f64 / 1_048_576.0)
}

fn read_total_memory_gib() -> Option<f64> {
    let contents = std::fs::read_to_string("/proc/meminfo").ok()?;
    total_memory_gib(&contents)
}

fn read_disks() -> Result<Vec<Disk>, String> {
    let output = Command::new("lsblk")
        .args([
            "--json",
            "--bytes",
            "--tree",
            "--output",
            "NAME,PATH,SIZE,TYPE,MODEL,SERIAL,WWN,PTTYPE,TRAN,RM,RO,FSTYPE,PARTTYPE,MOUNTPOINTS",
        ])
        .output()
        .map_err(|error| format!("Could not run lsblk: {error}"))?;
    if !output.status.success() {
        return Err("lsblk could not inspect storage devices.".to_owned());
    }
    parse_disks(&String::from_utf8_lossy(&output.stdout))
}

fn boot_mode() -> &'static str {
    if std::path::Path::new("/sys/firmware/efi").exists() {
        "UEFI"
    } else {
        "Legacy BIOS (or UEFI details unavailable)"
    }
}

fn main() {
    let app = Application::builder().application_id(APP_ID).build();
    let appearance_watched = Cell::new(false);
    app.connect_activate(move |application| {
        if !appearance_watched.replace(true) {
            watch_settings(application, |_| {});
        }
        build_window(application);
    });
    app.run();
}

fn build_window(app: &Application) {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("Veyra Installer")
        .default_width(720)
        .default_height(620)
        .build();
    let page = GtkBox::new(Orientation::Vertical, 14);
    page.set_margin_top(24);
    page.set_margin_bottom(24);
    page.set_margin_start(26);
    page.set_margin_end(26);

    let title = Label::new(Some("Prepare to install Veyra"));
    title.add_css_class("title-1");
    title.add_css_class("veyra-accent");
    title.set_halign(gtk::Align::Start);
    page.append(&title);

    let intro = Label::new(Some("This preview checks your computer and lists storage devices. It does not install, partition, format, or change your disks."));
    intro.set_wrap(true);
    intro.set_halign(gtk::Align::Start);
    page.append(&intro);

    let boot = Label::new(Some(&format!("Boot mode: {}", boot_mode())));
    boot.set_halign(gtk::Align::Start);
    page.append(&boot);

    let architecture = Label::new(Some(&format!("Architecture: {}", std::env::consts::ARCH)));
    architecture.set_halign(gtk::Align::Start);
    page.append(&architecture);

    let memory = read_total_memory_gib()
        .map(|gib| format!("Installed memory: {gib:.1} GiB"))
        .unwrap_or_else(|| "Installed memory: unavailable".to_owned());
    let memory_label = Label::new(Some(&memory));
    memory_label.set_halign(gtk::Align::Start);
    page.append(&memory_label);

    let disk_title = Label::new(Some("Detected storage devices"));
    disk_title.add_css_class("title-2");
    disk_title.set_halign(gtk::Align::Start);
    page.append(&disk_title);

    let list = ListBox::new();
    list.set_selection_mode(gtk::SelectionMode::None);
    match read_disks() {
        Ok(disks) if disks.is_empty() => {
            append_row(&list, "No physical disks were reported by lsblk.")
        }
        Ok(disks) => {
            for disk in disks {
                let removable = if disk.removable { " · removable" } else { "" };
                let read_only = if disk.read_only { " · read-only" } else { "" };
                let detail = format!(
                    "{}  ·  {}  ·  partition table: {}{}{}",
                    disk.path, disk.size, disk.partition_table, removable, read_only
                );
                let identity = format!(
                    "Hardware identity: serial {} · WWN {}",
                    disk.serial, disk.wwn
                );
                let model = if disk.model == "—" {
                    String::new()
                } else {
                    format!(" · {}", disk.model)
                };
                let transport = if disk.transport == "—" {
                    String::new()
                } else {
                    format!(" · {}", disk.transport)
                };
                let partition_details = if disk.partitions.is_empty() {
                    "Partitions: not reported".to_owned()
                } else {
                    format!("Partitions: {}", disk.partitions.join(" | "))
                };
                append_row(
                    &list,
                    &format!(
                        "{}{}{}\n{}\n{}\nMounted: {} · Filesystem: {}\n{}\nAssessment: {} · partitions: {} · protected: {} · EFI: {} · possible Windows: {} · encrypted: {} · swap: {} · mounted: {} · unknown: {}\nSystem mounts: {} · table: {} · removable: {} · read-only: {}\nReview: {}",
                        disk.name,
                        model,
                        transport,
                        detail,
                        identity,
                        disk.mountpoints,
                        disk.filesystem,
                        partition_details,
                        disk.assessment.summary,
                        disk.assessment.partition_count,
                        disk.assessment.protected_partition_count,
                        disk.assessment.efi_partition_count,
                        disk.assessment.windows_heuristic_count,
                        disk.assessment.encrypted_partition_count,
                        disk.assessment.swap_partition_count,
                        disk.assessment.mounted_partition_count,
                        disk.assessment.unknown_partition_count,
                        disk.assessment.system_mounts.join(", "),
                        disk.assessment.partition_table,
                        disk.assessment.removable,
                        disk.assessment.read_only,
                        disk.review_notes.join(" ")
                    ),
                );
            }
        }
        Err(error) => append_row(&list, &format!("Storage scan unavailable: {error}")),
    }
    let scroll = ScrolledWindow::builder().vexpand(true).child(&list).build();
    page.append(&scroll);

    let warning = Label::new(Some("Installation is not available yet. Disk selection, partition planning, Windows-preserving dual-boot checks, and a recoverable install process must be implemented and tested before this tool can make changes."));
    warning.set_wrap(true);
    warning.set_halign(gtk::Align::Start);
    warning.add_css_class("warning");
    page.append(&warning);

    window.set_child(Some(&page));
    window.present();
}

fn append_row(list: &ListBox, text: &str) {
    let row = ListBoxRow::new();
    let label = Label::new(Some(text));
    label.set_wrap(true);
    label.set_halign(gtk::Align::Start);
    label.set_margin_top(10);
    label.set_margin_bottom(10);
    label.set_margin_start(12);
    label.set_margin_end(12);
    row.set_child(Some(&label));
    list.append(&row);
}

#[cfg(test)]
mod tests {
    use super::{
        assess_storage_device, classify_partition, format_bytes, parse_disks, storage_review_notes,
        total_memory_gib,
    };
    use serde_json::json;

    #[test]
    fn parses_only_whole_disks_and_preserves_partition_details() {
        let sample = r#"{"blockdevices":[{"name":"sda","path":"/dev/sda","size":500107862016,"type":"disk","model":"Example Drive","serial":"SERIAL-123","wwn":"wwn-abc","pttype":"gpt","tran":"sata","rm":false,"ro":false,"fstype":null,"mountpoints":[null],"children":[{"name":"sda1","path":"/dev/sda1","size":1000000,"type":"part","model":null,"tran":null,"rm":false,"ro":false,"fstype":"ntfs","mountpoints":["/mnt/windows"]}]}]}"#;
        let disks = parse_disks(sample).unwrap();
        assert_eq!(disks.len(), 1);
        assert_eq!(disks[0].path, "/dev/sda");
        assert_eq!(disks[0].mountpoints, "—");
        assert_eq!(disks[0].model, "Example Drive");
        assert_eq!(disks[0].serial, "SERIAL-123");
        assert_eq!(disks[0].wwn, "wwn-abc");
        assert_eq!(disks[0].partition_table, "gpt");
        assert_eq!(disks[0].partitions.len(), 1);
        assert!(disks[0].partitions[0].contains("ntfs"));
        assert!(disks[0].partitions[0].contains("/mnt/windows"));
    }

    #[test]
    fn reads_total_memory_from_meminfo() {
        let sample = "MemTotal:       8388608 kB\nMemFree:        1024 kB\n";
        assert_eq!(total_memory_gib(sample), Some(8.0));
    }

    #[test]
    fn rejects_invalid_lsblk_json() {
        assert!(parse_disks("not json").is_err());
    }

    #[test]
    fn classifies_partition_types_without_claiming_certainty() {
        let efi = json!({
            "parttype": "c12a7328-f81f-11d2-ba4b-00a0c93ec93b",
            "fstype": "vfat"
        });
        let windows = json!({"fstype":"ntfs"});
        let encrypted = json!({"fstype":"crypto_LUKS"});
        let swap = json!({"fstype":"swap"});
        let mounted = json!({"fstype": "ext4", "mountpoints": ["/"]});
        let unknown = json!({"fstype": null, "mountpoints": [null]});

        assert_eq!(classify_partition(&efi), "EFI System Partition");
        assert_eq!(
            classify_partition(&windows),
            "likely Windows-related — heuristic only"
        );
        assert_eq!(classify_partition(&encrypted), "encrypted container");
        assert_eq!(classify_partition(&swap), "swap space");
        assert!(classify_partition(&mounted).starts_with("mounted"));
        assert!(classify_partition(&unknown).starts_with("unknown"));
    }

    #[test]
    fn storage_review_never_marks_a_disk_safe() {
        let disk = json!({
            "rm": false,
            "ro": false,
            "children": [
                {"fstype": "ntfs", "mountpoints": [null]},
                {
                    "parttype": "c12a7328-f81f-11d2-ba4b-00a0c93ec93b",
                    "fstype": "vfat",
                    "mountpoints": [null]
                }
            ]
        });
        let notes = storage_review_notes(&disk);
        assert!(notes
            .iter()
            .any(|note| note.contains("EFI System Partition")));
        assert!(notes.iter().any(|note| note.contains("Windows/data")));
        assert!(notes
            .iter()
            .any(|note| note.contains("no disk or partition is marked safe")));
    }

    #[test]
    fn storage_assessment_detects_live_media_without_approving_any_target() {
        let live_disk = json!({
            "children": [
                {"fstype": "iso9660", "mountpoints": ["/run/live/medium"]},
                {"fstype": "vfat", "parttype": "c12a7328-f81f-11d2-ba4b-00a0c93ec93b"}
            ]
        });
        let assessment = assess_storage_device(&live_disk);
        assert_eq!(assessment.partition_count, 2);
        assert_eq!(assessment.protected_partition_count, 2);
        assert_eq!(assessment.efi_partition_count, 1);
        assert_eq!(assessment.unknown_partition_count, 0);
        assert!(assessment.live_media_detected);
        assert!(assessment.summary.contains("exclude this device"));
    }

    #[test]
    fn running_root_and_boot_mounts_are_explicitly_excluded() {
        let disk = json!({
            "children": [
                {"name": "sda2", "fstype": "ext4", "mountpoints": ["/"]},
                {"name": "sda1", "fstype": "vfat", "parttype": "c12a7328-f81f-11d2-ba4b-00a0c93ec93b", "mountpoints": ["/boot/efi"]}
            ]
        });
        let assessment = assess_storage_device(&disk);
        assert_eq!(assessment.system_mounts, vec!["sda2:/", "sda1:/boot/efi"]);
        assert_eq!(assessment.efi_partition_count, 1);
        assert_eq!(assessment.mounted_partition_count, 2);
        assert!(assessment.summary.contains("exclude this disk"));
    }
    #[test]
    fn structured_assessment_counts_each_partition_risk_category() {
        let disk = json!({
            "pttype": "gpt",
            "rm": true,
            "ro": true,
            "children": [
                {"fstype": "vfat", "parttype": "c12a7328-f81f-11d2-ba4b-00a0c93ec93b", "mountpoints": [null]},
                {"fstype": "ntfs", "mountpoints": [null]},
                {"fstype": "crypto_LUKS", "mountpoints": [null]},
                {"fstype": "swap", "mountpoints": [null]},
                {"fstype": "ext4", "mountpoints": ["/data"]},
                {"fstype": null, "mountpoints": [null]}
            ]
        });
        let assessment = assess_storage_device(&disk);
        assert_eq!(assessment.partition_count, 6);
        assert_eq!(assessment.efi_partition_count, 1);
        assert_eq!(assessment.windows_heuristic_count, 1);
        assert_eq!(assessment.encrypted_partition_count, 1);
        assert_eq!(assessment.swap_partition_count, 1);
        assert_eq!(assessment.mounted_partition_count, 1);
        assert_eq!(assessment.unknown_partition_count, 1);
        assert_eq!(assessment.partition_table, "gpt");
        assert!(assessment.removable);
        assert!(assessment.read_only);
    }

    #[test]
    fn empty_storage_inventory_is_not_an_install_recommendation() {
        let disk = json!({"children": []});
        let assessment = assess_storage_device(&disk);
        assert_eq!(assessment.partition_count, 0);
        assert_eq!(assessment.protected_partition_count, 0);
        assert_eq!(assessment.efi_partition_count, 0);
        assert_eq!(assessment.windows_heuristic_count, 0);
        assert_eq!(assessment.encrypted_partition_count, 0);
        assert_eq!(assessment.swap_partition_count, 0);
        assert_eq!(assessment.mounted_partition_count, 0);
        assert_eq!(assessment.unknown_partition_count, 0);
        assert_eq!(assessment.partition_table, "—");
        assert!(!assessment.removable);
        assert!(!assessment.read_only);
        assert!(!assessment.live_media_detected);
        assert!(assessment.summary.contains("no partition is approved"));
    }
    #[test]
    fn formats_disk_sizes() {
        assert_eq!(format_bytes(500_000_000_000), "500.0 GB");
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1_500_000), "1.5 MB");
    }
}
