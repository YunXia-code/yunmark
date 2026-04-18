/// File: thematic.rs
/// Created: /
/// 
/// ### Description
/// 
/// 1. 块分割线解析器

// 分割线解析器
use crate::cores::{
    block_type::{ Line, Block, ThematicBlock },
    traits::{ BlockParser, ParseStrategy, ParserData, ParsingContext }
};

/// ### 解析分割线行
/// - bytes 输入行的字节数组
/// ### Returns
/// * bool 返回是否为分割线行
/// ### 机制：
/// 1. 首先跳过行首的空格和制表符
/// 2. 统计行中连续的-、_或*字符，允许它们之间有空格或制表符，但不允许其他字符出现，但必须符合单一字符性
/// 3. 最后检查统计的字符数量是否至少为3，如果是则返回true，否则返回false
fn parse_thematic_line(bytes: &[u8]) -> bool {
    let mut i = 0;
    while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
        i += 1;
    }

    let mut count = 0;
    let mut symbol: Option<u8> = None;
    while i < bytes.len() {
        match bytes[i] {
            b'-' | b'_' | b'*' => {
                match symbol {
                    Some(s) if s != bytes[i] => return false,
                    None => symbol = Some(bytes[i]),
                    _ => {}
                }

                count += 1;
                i += 1;

                while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
                    i += 1;
                }
            }
            _ => return false,
        }
    }
    count >= 3
}

// =============== 实现 ==============
pub struct ThematicParser;

impl BlockParser for ThematicParser {
    fn parse_strategy_ability(&self) -> ParseStrategy {
        ParseStrategy::Direct
    }

    fn detect(&self, lines: &[Line], start: usize) -> bool {
        lines.get(start).map(|t| {
            let bytes = t.as_bytes();
            parse_thematic_line(bytes)
        }).unwrap_or(false)
    }

    fn start_data(&self, _lines: &[Line], _start: usize) -> Option<(ParserData, Option<String>)> {
        None
    }

    fn can_continue(&self, _context: &ParsingContext) -> bool {
        false
    }

    fn continue_parse(&self, _context: &mut ParsingContext, _lines: &[Line], _start: usize) -> Option<(Block, usize)> {
        None
    }

    fn parse(&self, lines: &[Line], start: usize) -> Option<(Block, usize)> {
        let line = lines.get(start)?;
        let bytes = line.as_bytes();

        if parse_thematic_line(bytes) {
            let block = ThematicBlock {
                lines: vec![line.clone()]
            };

            Some((Block::Thematic(block), start + 1))
        } else { 
            None
        }
    }

}