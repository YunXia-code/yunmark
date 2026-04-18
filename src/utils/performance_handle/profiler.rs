
/// 解析器性能分析器
use std::{
    collections::HashMap,
    time::{Duration},
    sync::{Arc, Mutex}
};
use once_cell::sync::Lazy;
use crate::utils::error_handle::error::ParserResult;


/// 全局性能分析器
#[allow(dead_code)]
static PROFILER: Lazy<Arc<Mutex<ParserProfiler>>> = 
    Lazy::new(|| Arc::new(Mutex::new(ParserProfiler::new())));

/// 解析标准信息结构体
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct ParseMetrics {
    // 调用次数
    pub call_count: u32,
    // 总花费时间
    pub total_time: Duration,
    // 平均花费时间
    pub avg_time: Duration,
    // 最快时间
    pub max_time: Duration,
    // 最慢时间
    pub min_time: Duration,
}

/// 解析性能分析器结构体
#[derive(Default)]
#[allow(dead_code)]
pub struct ParserProfiler {
    // 解析器 ：值
    timings: HashMap<&'static str, Vec<Duration>>,
    // 开关，可以关闭记录
    enabled: bool,
}

#[allow(dead_code)]
impl ParserProfiler {
    pub fn new() -> Self {
        Self {
            enabled: true,
            ..Default::default()
        }
    }
    
    // 感觉暂时没用上
    pub fn _enable(&mut self) {
        self.enabled = true;
    }
    pub fn _disable(&mut self) {
        self.enabled = false;
    }
    
    // 开关记录功能
    pub fn record_time(&mut self, parser_name: &'static str, duration: Duration) -> ParserResult<()> {
        if !self.enabled {
            return Ok(());
        }
        // 若不存在则新建
        self.timings.entry(parser_name).or_insert_with(Vec::new).push(duration);
        Ok(())
    }
    
    // 计算某个解析器的统计指标
    pub fn get_metrics(&self, parser_name: &str) -> Option<ParseMetrics> {
        let times = self.timings.get(parser_name)?;
        
        if times.is_empty() {
            return None;
        }
        
        let call_count = times.len() as u32;
        let total_time = times.iter().sum();
        let avg_time = total_time / call_count;
        let max_time = times.iter().max().copied().unwrap_or(Duration::ZERO);
        let min_time = times.iter().min().copied().unwrap_or(Duration::ZERO);
        
        Some(ParseMetrics {
            call_count,
            total_time,
            avg_time,
            max_time,
            min_time,
        })
    }
    
    // 日志输出格式
    pub fn print_summary(&self) -> ParserResult<()> {
        if !self.enabled || self.timings.is_empty() {
            return Ok(());
        }
        
        println!("\n========== 解析器性能分析报告 ==========");
        println!("{:<15} {:<15} {:<12} {:<12} {:<12} {:<12}", 
                 "解析器", "总时间", "调用次数", "平均时间", "最长时间", "最短时间");
        println!("{}", "-".repeat(70));
        
        let mut entries: Vec<_> = self.timings.iter().collect();
        // 耗时从小到大排序, 第一次迭代
        entries.sort_by_key(|(_, times)| times.iter().sum::<Duration>());
        
        // 反转耗时，从大到小排序， 第二次迭代
        for (name, _) in entries.iter().rev() {
            if let Some(metrics) = self.get_metrics(name) {
                println!("{:<15} {:<15?} {:<12} {:<12?} {:<12?} {:<12?}", 
                        name,
                        metrics.total_time,
                        metrics.call_count,
                        metrics.avg_time,
                        metrics.max_time,
                        metrics.min_time);
            }
        }
        println!("=============================================\n");

        Ok(())
    }
    
    // 重置哈希表
    pub fn reset(&mut self) -> ParserResult<()> {
        self.timings.clear();
        Ok(())
    }
}


// === 用于自动测量执行时间的宏
// :expr 表达式 | :ident 标识符 | :ty 类型 | :block 代码块
// #[macro_export]
// macro_rules! measure_time {
//     ($profiler:expr, $parser_name:expr, $code:block) => {{
//         let start = std::time::Instant::now();
//         let result = { $code };
//         let duration = start.elapsed();
        
//         if let Ok(mut profiler) = $profiler.lock() {
//             let _ = profiler.record_time($parser_name, duration);
//         }
        
//         result
//     }};
// }


// =============== 全局统一访问函数 ===============
// === 获取全局性能分析器实例
#[allow(dead_code)]
pub fn global_profiler() -> Arc<Mutex<ParserProfiler>> {
    PROFILER.clone()
}

// === 打印全局摘要
#[allow(dead_code)]
pub fn print_global_summary() {
    if let Ok(profiler) = PROFILER.lock() {
        let _ = profiler.print_summary();
    }
}

// === 重置全局实例
#[allow(dead_code)]
pub fn reset_global_profiler() {
    if let Ok(mut profiler) = PROFILER.lock() {
        let _ = profiler.reset();
    }
}
