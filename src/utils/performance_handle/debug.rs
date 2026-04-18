
// =============== 解析器Debug模块 ===============
use std::sync::Arc;
use crate::parserregister::{
    block::{ BlockParserRegistry, global_block_registry },
    inline::{ InlineParserRegistry, global_inline_registry }
};
use crate::utils::error_handle::error::{ ParserResult, lock_rwlock_read };

/**
 * 调试信息结构体
 * 包含解析器ID、名称、启用状态和优先级
 */
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct ParserInfo {
    pub id: usize,
    pub name: String,
    pub enabled: bool,
    pub priority: u8
}

/**
 * 解析器信息扩展trait，提供获取所有解析器信息和根据名称查找解析器ID的功能
 */
#[allow(dead_code)]
pub trait ParserInfoExt {
    fn get_all_parser_info(&self) -> Vec<ParserInfo>;
    fn find_parser_by_name(&self, name: &str) -> Option<usize>;
}

// ===== 块级解析器debug实现 =====
impl ParserInfoExt for BlockParserRegistry {
    /**
     * 获取所有块解析器的信息
     * @returns 包含所有块解析器信息的Vec<ParserInfo>
     */
    fn get_all_parser_info(&self) -> Vec<ParserInfo> {
        self.parsers
            .iter().enumerate()
            .map(|(i, parser)| ParserInfo {
                id: i,
                name: std::any::type_name_of_val(&**parser).to_string(),
                enabled: self.enabled[i],
                priority: self.priorities[i]
            }).collect()
    }

    /**
     * 根据解析器名称查找块解析器ID
     * @param name 解析器名称
     * @returns 解析器ID，如果未找到返回None
     */
    fn find_parser_by_name(&self, name: &str) -> Option<usize> {
        self.parsers
            .iter().enumerate()
            .find(|(_, parser)| {
                std::any::type_name_of_val(&**parser).contains(name)
            })
            .map(|(i, _)| i)
    }
}

// ===== 内联解析器debug实现 =====
impl ParserInfoExt for InlineParserRegistry {
    /**
     * 获取所有内联解析器的信息
     * @returns 包含所有内联解析器信息的Vec<ParserInfo>
     */
    fn get_all_parser_info(&self) -> Vec<ParserInfo> {
        self.parsers
            .iter().enumerate()
            .map(|(i, parser)| ParserInfo {
                id: i,
                name: std::any::type_name_of_val(&*parser.parser).to_string(),
                enabled: self.enabled[i],
                priority: 0
            }).collect()
    }

    /**
     * 根据解析器名称查找内联解析器ID
     * @param name 解析器名称
     * @returns 解析器ID，如果未找到返回None
     */
    fn find_parser_by_name(&self, name: &str) -> Option<usize> {
        self.parsers
            .iter().enumerate()
            .find(|(_, parser)| {
                std::any::type_name_of_val(&*parser.parser).contains(name)
            })
            .map(|(i, _)| i)
    }
}


// =============== 解析器状态Debug ===============
/**
 * 打印当前块解析器状态，包括ID、名称、启用状态和优先级
 * @returns ParserResult<()> 如果获取状态失败返回ParserError
 */
#[allow(dead_code)]
pub fn print_block_parser_status() -> ParserResult<()> {
    let block_registry = global_block_registry();
    let block_info = {
        let registrys = lock_rwlock_read(Arc::as_ref(&block_registry))?;
        registrys.get_all_parser_info()
    };

    println!("\n📋 块解析器状态");
    println!("{:<3} {:<40} {:<8} {:<8}", "ID", "名称", "启用", "优先级");
    println!("{}", "-".repeat(70));
    for info in block_info {
        println!("{:<3} {:<40} {:<8} {:<8}",
            info.id,
            info.name,
            if info.enabled {"✅"} else {"❌"},
            info.priority
        );
    }

    Ok(())
}

/**
 * 打印当前内联解析器状态，包括ID、名称和启用状态
 * @returns ParserResult<()> 如果获取状态失败返回ParserError
 */
#[allow(dead_code)]
pub fn print_inline_parser_status() -> ParserResult<()> {
    let inline_registry = global_inline_registry();
    let block_info = {
        let registrys = lock_rwlock_read(Arc::as_ref(&inline_registry))?;
        registrys.get_all_parser_info()
    };

    println!("\n📋 内联解析器状态");
    println!("{:<3} {:<40} {:<8}", "ID", "名称", "启用");
    println!("{}", "-".repeat(60));
    for info in block_info {
        println!("{:<3} {:<40} {:<8}",
            info.id,
            info.name,
            if info.enabled {"✅"} else {"❌"},
        );
    }

    Ok(())
}

// =============== 解析器统计信息 ===============
/**
 * 打印解析器统计信息，包括块解析器和内联解析器的总数、启用数和禁用数
 * @returns ParserResult<()> 如果获取统计信息失败返回ParserError
 */
#[allow(dead_code)]
pub fn print_parser_stats() -> ParserResult<()> {
    let block_registry = global_block_registry();
    let inline_registry = global_inline_registry();

    let block_stats = {
        let registrys = lock_rwlock_read(Arc::as_ref(&block_registry))?;
        let total = registrys.parsers.len();
        let enabled = registrys.enabled.iter().filter(|&&e| e).count();
        (total, enabled)
    };

    let inline_stats = {
        let registrys = lock_rwlock_read(Arc::as_ref(&inline_registry))?;
        let total = registrys.parsers.len();
        let enabled = registrys.enabled.iter().filter(|&&e| e).count();
        (total, enabled)
    };

    println!("\n📊 解析器统计信息");
    println!("{}", "-".repeat(40));
    println!("块解析器: 总数 {} | 启用 {} | 禁用 {}", block_stats.0, block_stats.1, block_stats.0 - block_stats.1);
    println!("内联解析器: 总数 {} | 启用 {} | 禁用 {}", inline_stats.0, inline_stats.1, inline_stats.0 - inline_stats.1);

    Ok(())
}