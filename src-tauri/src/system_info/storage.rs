use sysinfo::{DiskRefreshKind, Disks};

pub fn get_storage_info() -> String {
    let disks =
        match Disks::new_with_refreshed_list_specifics(DiskRefreshKind::nothing().with_storage()) {
            Ok(disks) => disks,
            Err(_) => return "0GB".to_string(),
        };
    let total_storage: u64 = disks.iter().map(|d| d.total_space()).sum();
    let storage_gb = total_storage / 1024 / 1024 / 1024;
    format!("{}GB", storage_gb)
}
