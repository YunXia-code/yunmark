/// File: full_library_api.rs
/// Created: /
/// Version: 0.1.1
/// 
/// ### Description
/// 
/// 1. 全量解析入口

use std::sync::Arc;

use crate::utils::error_handle::error::ParserResult;
use crate::cores::{
    block_type::Block,
    block::dispatch::coarse_analyser_full,
    inline::dispatch::fine_analyser
};


/// ### 全量解析接口，输入完整文本，输出解析结果
/// - 机制：先是去除行尾\r，收集逻辑行，进行块级解析得到初步块结构，再进行细化分析得到内联结构，最后生成输出格式
/// - 注意：全量解析不涉及状态管理，每次调用都是独立的解析过程，
/// - new_blocks和inline_blocks在每次调用时都是新的局部变量，不会跨调用保留状态
pub fn parser_md_full(text: &str) -> ParserResult<Vec<Block>> {
    // 先对数据进行清洗，再进行分割
    // 1.去除行尾\r
    // 2.收集行，将清洗好的cleanr按照Unicode换行符标准lines对字符串进行迭代分割
    // 3.将每行转换为Arc<str>(即每行逻辑行都是原子引用计数)以供后续解析使用，最终收集成Vec<Arc<str>>格式的lines
    let cleanr = text.replace("\r\n", "\n").replace('\r', "\n");
    let lines = cleanr.lines().map(|s| Arc::<str>::from(s)).collect::<Vec<Arc<str>>>();
    
    let mut new_blocks: Vec<Block> = vec![];

    coarse_analyser_full(&lines, &mut new_blocks)?;

    if !new_blocks.is_empty() {
        let inline_blocks = fine_analyser(new_blocks)?;
        
        Ok(inline_blocks)
    } else {
        Ok(vec![])
    }
}