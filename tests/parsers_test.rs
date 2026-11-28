use syspulse_rs::collector::linux::{parse_df_output, parse_loadavg, parse_meminfo, parse_net_dev, parse_uptime};
use syspulse_rs::collector::windows::{parse_disk_csv, parse_key_value_mem};

#[test]
fn test_linux_meminfo_parser() {
    let sample = "MemTotal:       16384000 kB
MemFree:         2048000 kB
MemAvailable:    8192000 kB
";
    let mem = parse_meminfo(sample);
    assert_eq!(mem.total_mb, 16000);
    assert_eq!(mem.free_mb, 8000);
    assert_eq!(mem.used_mb, 8000);
    assert!((mem.usage_percent() - 50.0).abs() < 0.01);
}

#[test]
fn test_linux_loadavg_and_uptime() {
    assert!((parse_loadavg("1.45 1.12 0.98 2/412 19234") - 1.45).abs() < 0.001);
    assert_eq!(parse_uptime("3661.42 12450.11"), 3661);
}

#[test]
fn test_linux_net_dev_parser() {
    let sample = "Inter-|   Receive
 face |bytes    packets errs drop fifo frame compressed multicast|bytes    packets
    lo: 1000 10 0 0 0 0 0 0 1000 10 0 0 0 0 0 0
  eth0: 524288 400 0 0 0 0 0 0 1048576 300 0 0 0 0 0 0
";
    let nets = parse_net_dev(sample);
    assert_eq!(nets.len(), 1);
    assert_eq!(nets[0].interface, "eth0");
    assert_eq!(nets[0].rx_bytes, 524288);
    assert_eq!(nets[0].tx_bytes, 1048576);
}

#[test]
fn test_linux_df_parser() {
    let sample = "Filesystem 1024-blocks Used Available Capacity Mounted on
/dev/sda1 104857600 52428800 52428800 50% /
";
    let disks = parse_df_output(sample);
    assert_eq!(disks.len(), 1);
    assert_eq!(disks[0].mount, "/");
    assert_eq!(disks[0].total_gb, 100);
    assert_eq!(disks[0].used_gb, 50);
}

#[test]
fn test_windows_mem_and_disk_parsers() {
    let mem = parse_key_value_mem("TotalVisibleMemorySize=33554432
FreePhysicalMemory=8388608
");
    assert_eq!(mem.total_mb, 32768);
    assert_eq!(mem.free_mb, 8192);
    assert_eq!(mem.used_mb, 24576);

    let disks = parse_disk_csv("C:,536870912000,107374182400
");
    assert_eq!(disks.len(), 1);
    assert_eq!(disks[0].mount, "C:");
    assert_eq!(disks[0].total_gb, 500);
    assert_eq!(disks[0].used_gb, 400);
}
