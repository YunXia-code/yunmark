
// 字符串池
// 少量字符且大量重复字符才符合入池条件

use std::sync::{Arc, Mutex};
use once_cell::sync::Lazy;
use std::collections::HashSet;
use crate::utils::error_handle::error::{ ParserResult, lock_mutex };

/// 字符串池实现，使用 HashSet 存储 Arc<str>
#[allow(dead_code)]
static STRING_POOL: Lazy<Mutex<HashSet<Arc<str>>>> = Lazy::new(|| {
    Mutex::new(HashSet::new())
});

/// ### 插入操作
/// - s: 输入的字符串切片
/// ### Returns
/// * ParserResult 包含 Arc<str>，成功时为池中字符串的 Arc<str> 引用，失败时为错误信息
/// ### 机制：
/// 1. 首先检查输入字符串长度，超过200字节的字符串不入池，直接返回 Arc<str> 包装的输入字符串
/// 2. 对于符合条件的字符串，获取池的锁，检查池中是否已存在该字符串的 Arc<str> 引用，如果存在则返回该引用
/// 3. 如果不存在，则将输入字符串转换为 Arc<str>，插入池中，并返回新的 Arc<str> 引用
#[allow(dead_code)]
pub fn intern(s: &str) -> ParserResult<Arc<str>> {

    // 大于200字节不入池
    if s.len() > 200 {
        return Ok(Arc::from(s));
    }

    if s.is_empty() {
        return Ok(Arc::from(""));
    }

    let mut pool = lock_mutex(&STRING_POOL)?;

    // 如果存在则返回已有的Arc<str>
    if let Some(existing) = pool.get(s) {
        return Ok(existing.clone());
    }

    // 插入新值
    let arc_s: Arc<str> = Arc::from(s);
    pool.insert(arc_s.clone());
    Ok(arc_s)
}

