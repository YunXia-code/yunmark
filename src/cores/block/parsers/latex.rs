/// File: latex.rs
/// Created: /
/// 
/// ### Description
/// 
/// 1. 块公式解析器

use crate::cores::{
    block_type::{ Line, Lines, Block, LatexBlock, LatexFenceKind },
    traits::{ BlockParser, ParseStrategy, ParserData, ParsingContext }
};


/// ### 解析多行公式围栏
/// - bytes 输入行的字节数组
/// ### Returns
/// * Option<LatexFenceKind> 返回围栏类型
/// ### 机制：
/// 1. 首先跳过行首的空格和制表符
/// 2. 统计连续的$字符
/// 3. 对 $$ 围栏进行处理，跳过行尾的空格和制表符，并且达到行尾时判定结束
/// 4. 对 \[\] 围栏进行处理，同理
fn parse_latex_multi_line_fence(bytes: &[u8]) -> Option<LatexFenceKind> {
    let mut i = 0;
    while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
        i += 1;
    }

    if i + 1 >= bytes.len() {
        return None;
    }

    if bytes[i] == b'$' && bytes.get(i + 1) == Some(&b'$') {
        i += 2;
        while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
            i += 1;
        }
        return (i == bytes.len()).then_some(LatexFenceKind::Dollar);
    }

    if bytes[i] == b'\\' && bytes.get(i + 1) == Some(&b'[') || bytes.get(i + 1) == Some(&b']') {
        i += 2;
        while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
            i += 1;
        }
        return (i == bytes.len()).then_some(LatexFenceKind::Bracket);
    }

    None
}

/// ### 解析单行公式围栏
/// - bytes 输入行的字节数组
/// ### Returns
/// * Option<(LatexFenceKind, &str)> 如果匹配成功则返回围栏类型和公式内容，否则返回None
/// ### 机制：
/// 1. 首先检查输入行的长度是否至少为4个字符，如果不足则返回None
/// 2. 检查行首和行尾是否分别有两个$字符或者\[\]，如果不满足则返回None
/// 3. 如果满足条件，则取出首尾间内容
fn parse_latex_single_line_fence(bytes: &[u8]) -> Option<(LatexFenceKind, &str)> {
    if bytes.len() < 4 {
        return None;
    }

    if bytes.starts_with(b"$$") && bytes.ends_with(b"$$") && bytes.len() > 4 {
        let content = core::str::from_utf8(bytes).ok()?;
        return Some((LatexFenceKind::Dollar, &content[2..content.len() - 2]));
    }

    if bytes.starts_with(br"\[") && bytes.ends_with(br"\]") && bytes.len() > 4 {
        let content = core::str::from_utf8(bytes).ok()?;
        return Some((LatexFenceKind::Bracket, &content[2..content.len() - 2]));
    }

    None
}

// =============== 实现 ==============
pub struct LatexParser;

impl BlockParser for LatexParser {
    fn parse_strategy_ability(&self) -> ParseStrategy {
        ParseStrategy::Incremental
    }

    fn detect(&self, lines: &[Line], start: usize) -> bool {
        lines.get(start).map(|c| {
            let bytes = c.as_bytes();
            parse_latex_multi_line_fence(bytes).is_some() || parse_latex_single_line_fence(bytes).is_some()
        }).unwrap_or(false)
    }

    fn start_data(&self, lines: &[Line], start: usize) -> Option<(ParserData, Option<String>)> {
        let line = lines.get(start)?;
        let bytes = line.as_bytes();

        if let Some((kind, c)) = parse_latex_single_line_fence(bytes) {
            let block = LatexBlock {
                value: c.to_string(),
                lines: vec![line.clone()]
            };
            return Some((ParserData::Latex { lines: vec![line.clone()], value: Some(block), fence: kind }, None));
        }

        if let Some(kind) = parse_latex_multi_line_fence(bytes) {
            Some((ParserData::Latex { lines: vec![line.clone()], value: None, fence: kind }, None))
        } else {
            None
        }
    }

    fn can_continue(&self, context: &ParsingContext) -> bool {
        matches!(context.open_data, Some(ParserData::Latex { .. }))
    }

    fn continue_parse(&self, context: &mut ParsingContext, lines: &[Line], start: usize) -> Option<(Block, usize)> {
        let ParserData::Latex { 
            lines: latex_lines,
            value,
            fence
        } = context.open_data.as_mut()? else { return None; };

        // 如果value有值(单行公式)，则直接返回结果
        if let Some(block) = value.take() {
            context.open_block = None;
            context.open_data = None;
            return Some((Block::Latex(block), start));
        }

        let line = lines.get(start)?;
        let bytes = line.as_bytes();
        latex_lines.push(line.clone());

        // 围栏符号枚举匹配
        if parse_latex_multi_line_fence(bytes) == Some(*fence) {
            let val = latex_lines[1..latex_lines.len().saturating_sub(1)].join("\n");
            let block = LatexBlock {
                value: val,
                lines: latex_lines.clone()
            };
            context.open_block = None;
            context.open_data = None;
            return Some((Block::Latex(block), start + 1));
        }
        None
    }

    fn parse(&self, lines: &[Line], start: usize) -> Option<(Block, usize)> {
        let line = lines.get(start)?;
        let bytes = line.as_bytes();

        // 优先尝试单行公式围栏，如果成功则直接返回结果
        if let Some((_kind, c)) = parse_latex_single_line_fence(bytes) {
            let block = LatexBlock {
                value: c.to_string(),
                lines: vec![line.clone()]
            };
            return Some((Block::Latex(block), start + 1));
        }

        // 多行公式围栏
        // 此时的start行是$$ || \[
        let fence = parse_latex_multi_line_fence(bytes)?;
        let mut latex_lines: Lines = vec![line.clone()];
        let mut end_line_index = start + 1;
        while end_line_index < lines.len() {
            let current = &lines[end_line_index];
            latex_lines.push(current.clone());
            if parse_latex_multi_line_fence(current.as_bytes()) == Some(fence) { break; }
            end_line_index += 1;
        }

        if end_line_index >= lines.len() {
            return None;
        }

        // 拿到的是中间的内容
        let val = latex_lines[1..latex_lines.len().saturating_sub(1)].join("\n");
        let block = LatexBlock {
            value: val,
            lines: latex_lines
        };
        Some((Block::Latex(block), end_line_index + 1))
    }

}
