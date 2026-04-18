/// File: dispatch.rs
/// Created: /
/// Version: 0.1.1
/// 
/// ### Description
/// 
/// 1. 块级调度器

use std::sync::Arc;

use crate::utils::error_handle::error::{ ParserResult, lock_rwlock_read };
use crate::utils::string_pool::intern;
use crate::parserregister::block::global_block_registry;
use crate::cores::{
    block_type::{ Line, Block, ParagraphBlock },
    traits::{ ParseStrategy, ParsingContext },
};

// =============== 块级调度器(同步版) ==============
/// ### 全量解析调度器
pub fn coarse_analyser_full(lines: &[Line], storage_blocks: &mut Vec<Block>) -> ParserResult<()> {
    let mut index = 0;

    let block_registry = global_block_registry();
    let registrys_guard = lock_rwlock_read(Arc::as_ref(&block_registry))?;
    let enabled_parsers = registrys_guard.get_enabled_parsers_snapshot();
    drop(registrys_guard);

    while index < lines.len() {
        let mut parsed = false;

        // 原始展开循环解析
        for parser in enabled_parsers.as_ref() {
            let detected = parser.detect(lines, index);
            if detected {
                if let Some((block, end)) = parser.parse(lines, index) {
                    storage_blocks.push(block);
                    index = end;
                    parsed = true;
                    break;
                }
            }
        }

        if !parsed {
            let line = &lines[index];
            storage_blocks.push(Block::Paragraph(ParagraphBlock { 
                content: intern(line)?,
                lines: None, 
                inline: None 
            }));
            index += 1;
        }
    }

    Ok(())
}


/// ### 增量解析调度器
pub fn coarse_analyser_incremental(lines: &[Line], context: &mut ParsingContext, blocks: &mut Vec<Block>) -> ParserResult<()> {

    let block_registry = global_block_registry();
    let registrys_guard = lock_rwlock_read(Arc::as_ref(&block_registry))?;
    let enabled_parsers = registrys_guard.get_enabled_parsers_snapshot();
    drop(registrys_guard);

    let mut index = 0;

    while index < lines.len() {
        // 优先判断是否需要跳过行
        if let Some(skip_to) = context.skip_to_line.take() {
            index = skip_to;
            continue;
        }

        let open_block_clone = context.open_block.clone();
        if let Some(open_parser) = &open_block_clone {
            if open_parser.can_continue(context) {

                let parse_result = open_parser.continue_parse(context, lines, index);

                match parse_result {
                    Some((block, next_pos)) => {
                        blocks.push(block);
                        index = next_pos;
                        context.open_block = None;
                        context.open_data = None;
                        continue;
                    }
                    None => {
                        index += 1;
                        continue;
                    }
                }
            } else {
                context.open_block = None;
                context.open_data = None;
            }
        }

        let mut parsed = false;
        for parser in enabled_parsers.as_ref() {

            let detected = parser.detect(lines, index);
            if detected {
                match parser.parse_strategy_ability() {
                    ParseStrategy::Direct | ParseStrategy::Both => {
                        let parse_result = parser.parse(lines, index);

                        if let Some((block, next_pos)) = parse_result {
                            blocks.push(block);
                            index = next_pos;
                            parsed = true;
                            break;
                        }
                    }
                    ParseStrategy::Incremental => {

                        let start_data_result = parser.start_data(lines, index);

                        if let Some((start_data, return_line)) = start_data_result {
                            if let Some(line_content) = return_line {
                                blocks.push(Block::Paragraph(ParagraphBlock {
                                    content: intern(&line_content)?,
                                    lines: None,
                                    inline: None
                                }));
                            }

                            context.open_block = Some(parser.clone());
                            context.open_data = Some(start_data);
                            index += 1;
                            parsed = true;
                            break;
                        }
                    }
                }
            }
        }

        if !parsed {
            blocks.push(Block::Paragraph(ParagraphBlock {
                content: intern(&lines[index])?,
                lines: None,
                inline: None
            }));
            index += 1;
        }
    }

    Ok(())
}

