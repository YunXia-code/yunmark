#![allow(dead_code)]
/// File: inline.rs
/// Created: /
/// Version: 0.1.2
/// 
/// ### Description
/// 
/// 1. 内联解析器注册表

use std::sync::Arc;
use once_cell::sync::Lazy;
use parking_lot::RwLock;

use crate::cores::traits::InlineParser;

/// ### 内联静态声明
static INLINE_BLOCK_REGISTRY: Lazy<Arc<RwLock<InlineParserRegistry>>> = Lazy::new(
    || Arc::new(RwLock::new(InlineParserRegistry::new()))
);

/// ### 内联解析器注册表条目
/// ### Fields
/// - parser: 内联解析器实例
/// - trigger_bytes: 触发字节列表，当解析器需要特定的触发字符时使用
pub struct InlineParserEntry {
    pub parser: Arc<dyn InlineParser>,
    pub trigger_bytes: &'static [u8]
}

pub struct InlineParserSnapshot {
    pub buckets: [Vec<Arc<dyn InlineParser>>; 256],
    pub fallback: Vec<Arc<dyn InlineParser>>,
}

impl Default for InlineParserSnapshot {
    fn default() -> Self {
        Self {
            buckets: std::array::from_fn(|_| Vec::new()),
            fallback: Vec::new()
        }
    }
}

/// ### 内联解析器注册表结构
/// ### Fields
/// - parsers 存储所有注册的内联解析器条目
/// - enabled 存储每个解析器的启用状态
#[derive(Default)]
pub struct InlineParserRegistry {
    pub parsers: Vec<InlineParserEntry>,
    pub enabled: Vec<bool>,
    inline_parser_snapshot_cache: Arc<InlineParserSnapshot>
}

impl InlineParserRegistry {
    /// #### 创建默认内联解析器实例
    pub fn new() -> Self {
        Self::default()
    }
    
    /// #### 重建内联解析器快照缓存
    fn rebuild_cache(&mut self) {
        let mut inline_snapshot = InlineParserSnapshot::default();
        
        for (i, e) in self.parsers.iter().enumerate() {
            if !self.enabled[i] {
                continue;
            }
            
            if e.trigger_bytes.is_empty() {
                inline_snapshot.fallback.push(Arc::clone(&e.parser));
            } else {
                for &b in e.trigger_bytes {
                    inline_snapshot.buckets[b as usize].push(Arc::clone(&e.parser));
                }
            }
        }
        
        self.inline_parser_snapshot_cache = Arc::new(inline_snapshot);
    }

    /// #### 注册内联解析器
    /// - parser 需要注册的内联解析器实例
    /// - trigger_bytes 触发字节列表
    /// #### Returns
    /// * usize 返回注册的解析器ID（索引）
    pub fn register(&mut self, parser: Box<dyn InlineParser>, trigger_bytes: &'static [u8]) -> usize {
        self.parsers.push(InlineParserEntry { parser: Arc::from(parser), trigger_bytes });
        self.enabled.push(true);
        let id = self.parsers.len() - 1;
        self.rebuild_cache();
        id
    }
    
    /// #### 获取所有启用的解析器（新接口）
    /// #### Returns
    /// * Arc<InlineParserSnapshot> 返回当前启用的内联解析器快照
    pub fn get_enable_parsers_snapshort(&self) -> Arc<InlineParserSnapshot> {
        Arc::clone(&self.inline_parser_snapshot_cache)
    }
}

// === 全局内联注册表访问函数
pub fn global_inline_registry() -> Arc<RwLock<InlineParserRegistry>> {
    INLINE_BLOCK_REGISTRY.clone()
}

