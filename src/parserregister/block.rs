/// File: block.rs
/// Created: /
/// Version: 0.1.2
/// 
/// ### Description
/// 
/// 1. 增量块级解析器注册表
/// 
/// ### Notice
/// 
/// 1. 目前的解析并不启用运行时控制

use std::sync::Arc;
use once_cell::sync::Lazy;
use parking_lot::RwLock;

use crate::cores::traits::BlockParser;


/// ### 块级静态声明(Block-level static declaration)
static INCREMEMTAL_BLOCK_REGISTRY: Lazy<Arc<RwLock<BlockParserRegistry>>> = Lazy::new(
    || Arc::new(RwLock::new(BlockParserRegistry::new()))
);

/// ### 块级解析器注册表结构(Block Parser Registry Structure)
/// - parsers: 存储所有注册的块级解析器
/// - enabled: 存储每个解析器的启用状态
/// - priorities: 存储每个解析器的优先级，数值越大优先级越高
/// - parser_sorted_cache：解析器缓存列表
#[derive(Default)]
pub struct BlockParserRegistry {
    pub parsers: Vec<Arc<dyn BlockParser>>,
    pub enabled: Vec<bool>,
    pub priorities: Vec<u8>,
    parser_sorted_cache: Arc<Vec<Arc<dyn BlockParser>>>
}

impl BlockParserRegistry {
    /// #### 创建默认解析器实例(Create default parser instance)
    pub fn new() -> Self {
        Self::default()
    }
    
    /// 重建已启用的解析器缓存
    fn rebuild_cache(&mut self) {
        let mut enabled: Vec<(u8, Arc<dyn BlockParser>)> = self.parsers.iter().enumerate()
            .filter(|(i, _)| self.enabled[*i])
            // 返回解析器集（带优先级）
            .map(|(i, parser)| (self.priorities[i], Arc::clone(parser)))
            .collect();
        
        // 依据优先级降序处理
        enabled.sort_by_key(|(p, _)| std::cmp::Reverse(*p));
        
        // 收集已启用的解析器，形成缓存
        let snapshot = enabled.into_iter().map(|(_, parser)| parser).collect::<Vec<_>>();
        self.parser_sorted_cache = Arc::new(snapshot);
    }

    /// #### 注册解析器
    /// - parser 需要注册的块级解析器实例
    /// #### Returns
    /// * usize 返回注册的解析器ID（索引）
    fn register(&mut self, parser: Arc<dyn BlockParser>) -> usize {
        self.parsers.push(parser);
        self.enabled.push(true);
        self.priorities.push(50);
        let id = self.parsers.len() - 1;
        self.rebuild_cache();
        id
    }

    /// #### 注册解析器并指定优先级
    /// - parser 需要注册的块级解析器实例
    /// - priority 解析器优先级，数值越大优先级越高，默认50
    /// #### Returns
    /// * usize 返回注册的解析器ID（索引）（用于运行时动态控制）
    pub fn register_with_priority(&mut self, parser: Arc<dyn BlockParser>, priority: u8) -> usize {
        let id = self.register(parser);
        self.priorities[id] = priority;
        self.rebuild_cache();
        id
    }

    /// #### 启用/禁用特定解析器
    /// - id 解析器ID（索引）
    /// - enabled 启用状态，true为启用，false为禁用
    /// #### Returns
    /// * bool 操作是否成功
    #[allow(dead_code)]
    pub fn set_enabled(&mut self, id: usize, enabled: bool) -> bool {
        if id < self.enabled.len() {
            self.enabled[id] = enabled;
            self.rebuild_cache();
            true
        } else {
            false
        }
    }

    /// #### 设置解析器优先级
    /// - id 解析器ID（索引）
    /// - priority 解析器优先级，数值越大优先级越高
    /// #### Returns
    /// * bool 操作是否成功
    #[allow(dead_code)]
    pub fn set_priority(&mut self, id: usize, priority: u8) -> bool {
        if id < self.priorities.len() {
            self.priorities[id] = priority;
            self.rebuild_cache();
            true
        } else {
            false
        }
    }
    
    /// #### 获取所有启用的解析器（新接口）
    /// #### Returns
    /// * Arc<Vec<Arc<dyn BlockParser>>> 返回启用的解析器列表缓存快照
    pub fn get_enabled_parsers_snapshot(&self) -> Arc<Vec<Arc<dyn BlockParser>>> {
        Arc::clone(&self.parser_sorted_cache)
    }
}


/// 全局增量块级注册表访问函数
pub fn global_block_registry() -> Arc<RwLock<BlockParserRegistry>> {
    INCREMEMTAL_BLOCK_REGISTRY.clone()
}
