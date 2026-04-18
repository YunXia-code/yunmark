/// File: blank.rs
/// Created: /
/// 
/// ### Description
/// 
/// 1. 空行/空白解析器

use std::sync::Arc;

use crate::cores::{
    block_type::{ Line, Block, BlankBlock },
    traits::{ BlockParser, ParseStrategy, ParserData, ParsingContext },
};

/// ### 检测空行
/// - bytes 输入行的字节数组
/// ### Returns
/// * bool 返回是否为纯空白行
fn parse_blank_line(bytes: &[u8]) -> bool {
    bytes.iter().all(u8::is_ascii_whitespace)
}

// =============== 实现 ==============
pub struct BlankParser;

impl BlockParser for BlankParser {
    fn parse_strategy_ability(&self) -> ParseStrategy {
        ParseStrategy::Incremental
    }

    fn detect(&self, lines: &[Line], start: usize) -> bool {
        lines.get(start).map(|b| {
            let bytes = b.as_bytes();
            parse_blank_line(bytes)
        }).unwrap_or(false)
    }

    fn start_data(&self, lines: &[Line], start: usize) -> Option<(ParserData, Option<String>)> {
        let line = lines.get(start)?;
        let bytes = line.as_bytes();
        if parse_blank_line(bytes) {
            Some((ParserData::Blank { lines: vec![line.clone()] }, None))
        } else {
            None
        }
    }

    fn can_continue(&self, context: &ParsingContext) -> bool {
        matches!(context.open_data, Some(ParserData::Blank { .. }))
    }

    fn continue_parse(&self, context: &mut ParsingContext, lines: &[Line], mut start: usize) -> Option<(Block, usize)> {
        let ParserData::Blank { 
            lines: blank_lines
        } = context.open_data.as_mut()? else { return None; };

        while start < lines.len() {
            let line = &lines[start];
            let bytes = line.as_bytes();

            if parse_blank_line(bytes) {
                blank_lines.push(line.clone());
                start += 1;
            } else {
                let block = Block::Blank(BlankBlock { 
                    lines: std::mem::take(blank_lines)
                });
                context.open_block = None;
                context.open_data = None;
                return Some((block, start));
            }
        }
        None
    }

    // 直接收集整个连续的空行
    fn parse(&self, lines: &[Line], start: usize) -> Option<(Block, usize)> {
        let line = lines.get(start)?;
        let bytes = line.as_bytes();

        if !parse_blank_line(bytes) {
            return None;
        }

        let mut end_index = start + 1;
        while end_index < lines.len() && parse_blank_line(lines[end_index].as_bytes()) {
            end_index += 1;
        }

        let block = BlankBlock {
            lines: lines[start..end_index].iter().map(|b| Arc::clone(b)).collect()
        };
        Some((Block::Blank(block), end_index))
    }

}
