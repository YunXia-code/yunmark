/// File: heading.rs
/// Created: /
/// 
/// ### Description
/// 
/// 1. 块标题解析器

use crate::cores::{
    block_type::{ Line, Block, HeadingBlock },
    traits::{ BlockParser, ParseStrategy, ParserData, ParsingContext },
};
use crate::utils::string_pool::intern;

/// ### 解析标题行
/// - line 输入行文本引用
/// ### Returns
/// * Option<(u8, &str)> 返回标题级别和内容，如果不是标题行则返回None
/// ### 机制：
/// 1. 首先将输入行转换为字节数组以便于处理
/// 2. (截断)检查行是否为空，如果是则返回None
/// 3. 使用一个计数器i来统计连续的#字符，最多允许6个
/// 4. 如果#字符为0/超过6个，则返回None
/// 5. (截断)检查#字符后是否跟着一个空格，如果没有则返回None
/// 6. 确定标题内容的起始位置，跳过空格
/// 7. 对特殊情况进行处理，此if针对的是(`## heading_ #_`，_为空格)这种情况，就仅保留heading作为内容，其余情况视为标题内容的一部分
/// 8. 最后对内容进行简单清理，并返回值
fn parse_heading_line(line: &str) -> Option<(u8, &str)> {
    let bytes = line.as_bytes();

    if bytes.is_empty() {
        return None;
    }

    let mut i = 0;
    while i < bytes.len() && bytes[i] == b'#' && i < 6 {
        i += 1;
    }

    if i == 0 || i > 6 {
        return None;
    }

    if i < bytes.len() && bytes[i] != b' ' {
        return None;
    }

    let mut start = i;
    if start < bytes.len() && bytes[start] == b' ' {
        start += 1;
    }

    let mut content = &line[start..];
    if let Some(pos) = content.rfind('#') {
        let (head_part, detail_part) = content.split_at(pos);
        if head_part.ends_with(' ') && detail_part.trim_matches('#').is_empty() {
            content = head_part.trim_end();
        }
    }

    let trimmed = content.trim();
    if trimmed.is_empty() {
        return None;
    } else {
        Some((i as u8, trimmed))
    }
}


// =============== 实现 ==============
pub struct HeadingParser;

impl BlockParser for HeadingParser {
    fn parse_strategy_ability(&self) -> ParseStrategy {
        ParseStrategy::Direct
    }

    fn detect(&self, lines: &[Line], start: usize) -> bool {
        lines.get(start).and_then(|f| parse_heading_line(f)).is_some()
    }

    fn start_data(&self, _lines: &[Line], _start: usize) -> Option<(ParserData, Option<String>)> {
        None
    }

    fn can_continue(&self, _context: &ParsingContext) -> bool {
        false
    }

    fn continue_parse(&self, _: &mut ParsingContext, lines: &[Line], start: usize) -> Option<(Block, usize)> {
        if let Some(line) = lines.get(start) {
            if let Some((level, content)) = parse_heading_line(line) {
                let block = Block::Heading(HeadingBlock {
                    level: level as usize,
                    content: intern(content).ok()?.to_string(),
                    lines: vec![line.clone()],
                    inline: None
                });
                return Some((block, start + 1));
            }
        }
        None
    }

    fn parse(&self, lines: &[Line], start: usize) -> Option<(Block, usize)> {
        if let Some(line) = lines.get(start) {
            if let Some((level, content)) = parse_heading_line(line) {
                let block = HeadingBlock {
                    level: level as usize,
                    content: intern(content).ok()?.to_string(),
                    lines: vec![line.clone()],
                    inline: None
                };
                return Some((Block::Heading(block), start + 1));
            }
        }
        None
    }

}