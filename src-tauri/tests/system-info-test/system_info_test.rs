use hope_remake_lib::system_info::{
    get_cpu_info, get_memory_info, get_platform_info, get_storage_info,
};

#[test]
fn cpu_info_is_reported() {
    let cpu = get_cpu_info();
    assert!(!cpu.is_empty(), "CPU brand must not be empty");
}

#[test]
fn memory_info_reports_gigabytes() {
    let memory = get_memory_info();
    assert!(memory.ends_with("GB"), "unexpected memory format: {memory}");
}

#[test]
fn storage_info_reports_gigabytes() {
    let storage = get_storage_info();
    assert!(
        storage.ends_with("GB"),
        "unexpected storage format: {storage}"
    );
}

#[test]
fn platform_info_has_os_arch_and_hostname() {
    let platform = get_platform_info();
    assert!(!platform.os.is_empty());
    assert!(!platform.arch.is_empty());
    assert!(!platform.hostname.is_empty());
}
