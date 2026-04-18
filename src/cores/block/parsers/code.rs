/// File: code.rs
/// Created: /
/// 
/// ### Description
/// 
/// 1. 块代码解析器

use std::sync::Arc;

use crate::cores::{
    block_type::{ Line, Lines, Block, CodeBlock },
    traits::{ BlockParser, ParseStrategy, ParserData, ParsingContext },
};


/// ### 手动扫描代码围栏(Manually scan the code fence)
/// - line 输入行文本引用
/// ### Returns
/// * Option<(usize, Option<String>)> 返回代码围栏长度和可选的语言标识，如果不是代码围栏则返回None
/// ### 机制：
/// 1. 去除首位空白字符
/// 2. 第一处if提前剪枝，第一处while结束信号为遇到非反引号字符或者到达行尾
/// 3. 第二处if再次剪枝，确保反引号数量满足要求[3, maxValue]，第二处while结束信号为遇到第一个非空白字符或者到达行尾
/// 4. 如果存在非空白字符，继续扫描直到遇到空格、制表符或反引号，提取这部分文本作为语言标识
/// 5. 返回反引号的数量和可选的语言标识
fn parse_code_fence(line: &str) -> Option<(usize, Option<String>)> {
    let trimmed = line.trim();
    let bytes = trimmed.as_bytes();

    if bytes.len() < 3 || bytes[0] != b'`' {
        return None;
    }

    let mut i = 0;
    while i < bytes.len() && bytes[i] == b'`' {
        i += 1;
    }

    if i < 3 {
        return None;
    }

    let mut j = i;
    while j < bytes.len() && (bytes[j] == b' ' || bytes[j] == b'\t') {
        j += 1;
    }

    let lang = if j < bytes.len() {
        Some(trimmed[j..].to_string())
    } else {
        None
    };

    Some((i, lang))

}

/// ### 检测代码闭合围栏(Detect code closing fence)
/// - line 输入行文本引用
/// - open_len 开启围栏的反引号数量
/// ### Returns
/// * bool 返回是否为代码闭合围栏
/// ### 机制：
/// 1. 首先对输入行进行修剪，去除前后空白字符
/// 2. 检查修剪后的行是否至少包含大于等于开启围栏的反引号数量，并且所有字符都是反引号，如果满足条件则返回true，否则返回false
fn is_code_closing_fence(line: &str, open_len: usize) -> bool {
    let t = line.trim();
    t.len() >= open_len && t.as_bytes().iter().all(|b| *b == b'`')
}

// =============== 实现 ==============
#[derive(Debug, Clone)]
pub struct CodeParser;

impl BlockParser for CodeParser {
    fn parse_strategy_ability(&self) -> ParseStrategy {
        ParseStrategy::Incremental
    }

    fn detect(&self, lines: &[Line], start: usize) -> bool {
        lines.get(start).and_then(|f| parse_code_fence(f)).is_some()
    }

    fn start_data(&self, lines: &[Line], start: usize) -> Option<(ParserData, Option<String>)> {
        let line = lines.get(start)?;
        let (open_len, lang) = parse_code_fence(line)?;
        let before = line.find("```").map(|i| line[..i].to_string());
        Some((ParserData::Code { language: lang, lines: vec![], open_len }, before))
    }

    fn can_continue(&self, context: &ParsingContext) -> bool {
        matches!(context.open_data, Some(ParserData::Code { .. }))
    }

    fn continue_parse(&self, context: &mut ParsingContext, lines: &[Line], mut start: usize) -> Option<(Block, usize)> {
        let ParserData::Code { 
            language, 
            lines: code_lines ,
            open_len
        } = context.open_data.as_mut()? else { return None; };

        while start < lines.len() {
            let line = &lines[start];
            if is_code_closing_fence(line, *open_len) {
                let block = Block::Code(CodeBlock { 
                    language: language.clone(), 
                    lines: std::mem::take(code_lines) 
                });
                context.open_block = None;
                context.open_data = None;

                return Some((block, start + 1));
            }
            code_lines.push(line.clone());
            start += 1;
        }

        None
    }

    fn parse(&self, lines: &[Line], start: usize) -> Option<(Block, usize)> {
        let line = lines.get(start)?;
        let (open_len, lang) = parse_code_fence(line)?;
        let mut code_lines: Lines = vec![];
        let mut end_line_index = start + 1;

        while end_line_index < lines.len() {
            let current_line = &lines[end_line_index];
            if is_code_closing_fence(current_line, open_len) {
                break;
            }
            code_lines.push(current_line.clone());
            end_line_index += 1;
        }

        // 去除公共缩进
        let min_indent = code_lines
            .iter().filter(|f| !f.trim().is_empty())
            .map(|f| f.chars().take_while(|c| *c == ' ').count())
            .min().unwrap_or(0);

        if min_indent > 0 {
            code_lines = code_lines
                .into_iter()
                .map(|f| {
                    let leading = f.chars().take_while(|c| c.is_whitespace()).count();
                    let skip = leading.min(min_indent);
                    let new_str: String = f.chars().skip(skip).collect();
                    Arc::from(new_str.as_str())
                })
                .collect();
        }

        Some((Block::Code(CodeBlock { 
            language: lang, 
            lines: code_lines
        }), end_line_index.saturating_add(1)))
    }

}
