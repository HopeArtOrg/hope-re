use sysinfo::System;

pub fn get_memory_info() -> String {
    let mut sys = match System::new() {
        Ok(sys) => sys,
        Err(_) => return "0GB".to_string(),
    };
    sys.refresh_memory();

    let memory_gb = sys.total_memory() / 1024 / 1024 / 1024;
    format!("{}GB", memory_gb)
}
