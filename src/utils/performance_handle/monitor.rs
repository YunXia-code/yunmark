#![allow(dead_code)]

/**
 * 使用依赖库：
 * 1.sysinfo = "0.29"
 * 2.chrono = "0.4"
 */

use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::thread;
use std::time::{Duration, Instant};
use sysinfo::{System};
use chrono::Utc;
use std::fs::File;
use std::io::Write;

/**
 * 性能监控器结构体
 * 包含一个原子布尔值用于控制监控状态和一个可选的线程句柄用于停止监控线程
 */
pub(crate) struct PerformanceMonitor {
    monitoring: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<()>>
}

impl PerformanceMonitor {
    /**
     * 启动性能监控器，创建一个新的线程定期记录CPU使用率和内存使用情况到指定文件
     * @param interval_ms 监控间隔时间，单位为毫秒
     * @param out_path 输出文件路径，用于保存性能日志
     * @returns PerformanceMonitor实例
     */
    pub fn start(interval_ms: u64, out_path: &str) -> Self {
        let monitoring = Arc::new(AtomicBool::new(true));
        let r = monitoring.clone();
        let out = out_path.to_string();

        let handle = thread::spawn(move || {
            let mut sys = System::new();
            let current_pid = sysinfo::get_current_pid().ok();
            let mut file = File::create(&out).expect("create perf log");
            writeln!(file, "ts,elapsed_ms,cpu_pct,rss_bytes").ok();

            if let Some(pid) = current_pid {
                sys.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[pid]), true);
            }
            sys.refresh_cpu_all();

            let start = Instant::now();
            while r.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(interval_ms));
                sys.refresh_cpu_all();
                if let Some(pid) = current_pid {
                    sys.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[pid]), true);
                }

                let ts = Utc::now().to_rfc3339();
                let elapsed = start.elapsed().as_millis();
                let (cpu, rss) = if let Some(pid) = current_pid {
                    if let Some(p) = sys.process(pid) {
                        (p.cpu_usage(), p.memory())
                    } else { (0.0, 0) }
                } else { (0.0, 0) };

                writeln!(file, "{},{},{:.4},{}", ts, elapsed, cpu, rss).ok();
                file.flush().ok();
            }
        });

        Self { monitoring, handle: Some(handle) }
    }

    /**
     * 停止性能监控器，设置监控状态为false并等待监控线程结束
     */
    pub fn stop(mut self) {
        self.monitoring.store(false, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}