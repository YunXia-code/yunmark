/// File: incremental_library_api.rs
/// Created: /
/// Version: 0.1.2
/// 
/// ### Description
/// 
/// 1. 增量解析入口

use std::sync::Arc;

use crate::utils::error_handle::error::ParserResult;
use crate::cores::{
    block_type::Block,
    traits::ParsingContext,
    block::dispatch::coarse_analyser_incremental,
    inline::dispatch::fine_analyser
};

 /// ### 增量解析接口，输入文本块和状态上下文，输出解析结果
 /// - raw_text: 输入的文本块，可以是完整行或不完整行
 /// - is_final: 是否为最后一个文本块，表示输入结束
 /// - context: 解析状态上下文，包含缓冲区和其他状态信息
 /// 
 /// ### 机制
 /// 1. 每次调用输入一个文本块，进行上下文缓冲，尝试从缓冲中提取完整行进行块级解析得到初步块结构，再进行细化分析得到内联结构，最后生成输出格式
 /// 2. 状态上下文包含partial_buffer用于缓冲不完整行，解析过程中会持续更新该缓冲区，直到接收到is_final信号表示输入结束，此时会将缓冲区剩余内容作为最后一行进行处理
 /// 3. 通过while let持续快速输出块级解析结果
 /// 
 /// ### 注意
 /// - 增量解析需要维护状态上下文，确保每次调用都能正确处理文本块和缓冲区，最终在接收到is_final信号时完成所有文本的解析
pub fn parser_md_incremental(raw_text: &str, is_final: bool, context: &mut ParsingContext ) -> ParserResult<Vec<Block>> {
    // 先对数据进行清洗，再进行缓冲
    // 1.去除行尾\r
    // 2.将文本块追加到上下文的partial_buffer中，等待形成完整逻辑行再进行解析
    let cleanr = raw_text.replace("\r\n", "\n").replace('\r', "\n");
    context.partial_buffer.push_str(&cleanr);
    
    // 触发策略
    // 减低了解析次数
    const MIN_CHUNK_CHARS: usize = 16;
    let should_flush = is_final || context.partial_buffer.contains('\n') || context.partial_buffer.len() >= MIN_CHUNK_CHARS;
    
    if !should_flush {
        return Ok(vec![]);
    }

    // 生成结构块存储
    let mut new_blocks: Vec<Block> = vec![];

    // 从partial_buffer中持续提取完整行进行解析，直到没有完整行为止
    // 在.drain(..=pos)中必须是包含换行符的，如果改为..pos的话就会导致context.partial_buffer一直保留\n在缓冲区，会造成死循环
    while let Some(pos) = context.partial_buffer.find('\n') {
        let mut line = context.partial_buffer.drain(..=pos).collect::<String>();
        if line.ends_with('\n') {
            line.pop();
        }
        
        let lines = vec![Arc::<str>::from(line)];
        coarse_analyser_incremental(&lines, context, &mut new_blocks)?;
    }

    // 处理传输信号结束
    if is_final && !context.partial_buffer.is_empty() {
        let mut line = context.partial_buffer.drain(..).collect::<String>();
        if line.ends_with('\n') {
            line.pop();
        }
        let lines = vec![Arc::<str>::from(line)];
        coarse_analyser_incremental(&lines, context, &mut new_blocks)?;
    }

    // 对块结构存储进行处理
    if new_blocks.is_empty() {
        return Ok(vec![]);
    }
    
    fine_analyser(new_blocks)
}
