/// File: list.rs
/// Created: /
/// Version: 0.1.0
/// 
/// ### Description
/// 
/// 1. 块列表解析器

use std::sync::Arc;
use std::collections::{ HashMap, HashSet };

use crate::cores::{
    block_type::{ Line, Block, ParagraphBlock, ListBlock, ListType, ListItem, ListItemChild, UltimatelyListItem, UltimatelyListItemChild },
    traits::{ BlockParser, ParseStrategy, ParserData, ParsingContext }
};
use crate::utils::string_pool::intern;
use crate::cores::block::parsers::code::CodeParser;

fn count_indent_bytes(line: &str) -> usize {
    let bytes = line.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b' ' | b'\t' => i += 1,
            _ => break
        }
    }
    i
}

/// ### 列表行解析函数
/// - line - 当前行文本引用
/// ### Returns
/// * Option<(ListType, Marker, Content, Indent)> - 如果成功解析出列表行，则返回列表类型、标记符、内容和缩进；否则返回None
/// ### 机制：
/// 1. 先是计数前导空白数量确定缩进值
/// 2. 判断无序列表，如符号后没有空白就返None，然后索引跳到内容开始位置，提取内容
/// 3. 判断有序列表，先是记录数字部分起始位置，然后索引越过数字部分，判断后面是否存在点号和空白，最后提取符号和内容
fn parse_list_line(line: &Line) -> Option<(ListType, String, String, usize)> {
    let bytes = line.as_bytes();
    // 拿到空行的索引
    let indent = count_indent_bytes(line);
    let mut i = indent;

    if i >= bytes.len() { return None; }

    if matches!(bytes[i], b'-' | b'*' | b'+') {
        let marker = bytes[i] as char;
        i += 1;
        if i >= bytes.len() || !bytes[i].is_ascii_whitespace() { return None; }
        while i < bytes.len() && bytes[i].is_ascii_whitespace() { i += 1; }
        
        let content = line[i..].to_string();
        return Some((ListType::Unordered, marker.to_string(), content, indent));
    }

    if bytes[i].is_ascii_digit() {
        let start = i;
        
        while i < bytes.len() && bytes[i].is_ascii_digit() { i += 1; }
        
        if i >= bytes.len() || bytes[i] != b'.' { return None; }
        i += 1;
        if i >= bytes.len() || !bytes[i].is_ascii_whitespace() { return None; }
        while i < bytes.len() && bytes[i].is_ascii_whitespace() { i += 1; }
        
        let marker = core::str::from_utf8(&bytes[start..i]).ok()?.trim_end().to_string();
        
        let content = line[i..].to_string();
        return Some((ListType::Ordered, marker, content, indent));
    }

    None
}

/// ### 构建索引映射和树形结构
/// - items - 扁平化的列表项集合
/// ### Returns
/// * Vec<UltimatelyListItem> - 构建好的树形结构列表项集合
/// ### Description
/// 1. 通过识别子项引用找出根节点
/// ### 机制
/// 1. 通过迭代器及相关操作构建索引映射表
/// 2. 创建哈希集合存储被作为子项的索引
/// 3. 创建节点规则，遍历所有项，收集被引用的索引
/// 4. 寻找根节点(寻找顶层)，通过过滤索引映射表的键，找出不在被引用集合中的索引，得到根节点索引列表
/// 5. 对根节点索引进行排序，保持原有顺序
/// 6. 构建递归树，遍历根节点索引列表，调用递归函数构建树形结构
fn build_mapping_and_rules(items: Vec<ListItem>) -> Vec<UltimatelyListItem> {
    let item_map: HashMap<usize, ListItem> = items.into_iter()
        .enumerate()
        .map(|(idx, item)| (idx, item))
        .collect();

    let mut referenced_indices: HashSet<usize> = HashSet::new();
    for item in item_map.values() {
        for child in &item.children {
            if let ListItemChild::ListItem(index) = child {
                referenced_indices.insert(*index);
            }
        }
    }

    // 寻找根节点（寻找顶层）
    let mut top_level_indices: Vec<usize> = item_map
        .keys()
        .filter(|&index| !referenced_indices.contains(index))
        // 将不属于被引用的项在item_map的索引转换为克隆值
        .cloned()
        .collect();
    top_level_indices.sort();

    let mut temp_tree = vec![];
    for &top_index in &top_level_indices {
        if let Some(nested_root) = recursion_parse_item(top_index, &item_map) {
            temp_tree.push(nested_root);
        } else {
            eprintln!("Error in building list tree.");
        }
    }

    temp_tree
}

/// ### 递归解析项函数
/// - index - 当前项在索引映射表中的索引
/// - item_map - 索引映射表
/// ### Returns
/// * Option<UltimatelyListItem> - 构建好的树形结构列表项
/// ### Description
/// 1. 使用深度优先搜索(DFS)
/// 2. 从根节点开始，逐层构建，直至叶子节点
/// ### 机制
/// 1. 获取当前项的所有权，克隆以便后续修改和返回
/// 2. 创建一个新的子项列表，容量预设为原项的子项数量
/// 3. 遍历当前项的子列表，判断子项类型，若为列表项则递归调用自身构建子树，若为代码块或者段落块则转为终态子项类型
fn recursion_parse_item(index: usize, item_map: &HashMap<usize, ListItem>) -> Option<UltimatelyListItem> {
    let original_item = item_map.get(&index)?.clone();
    let mut new_children = Vec::with_capacity(original_item.children.len());

    for child in original_item.children.into_iter() {
        match child {
            ListItemChild::ListItem(child_index) => {
                if let Some(build_child) = recursion_parse_item(child_index, item_map) {
                    new_children.push(UltimatelyListItemChild::ListItem(Box::new(build_child)));
                } else {
                    eprintln!("Error");
                }
            },
            ListItemChild::Code(code) => {
                new_children.push(UltimatelyListItemChild::Code(code));
            },
            ListItemChild::Paragraph(p) => {
                new_children.push(UltimatelyListItemChild::Paragraph(p));
            }
        }
    }

    Some(UltimatelyListItem {
        list_type: original_item.list_type,
        indent: original_item.indent,
        marker: original_item.marker,
        content: original_item.content,
        children: new_children,
        inline: original_item.inline
    })
}

// =============== 实现 ==============
pub struct ListParser;

impl BlockParser for ListParser {
    fn parse_strategy_ability(&self) -> ParseStrategy {
        ParseStrategy::Incremental
    }

    fn detect(&self, lines: &[Line], start: usize) -> bool {
        lines.get(start).and_then(parse_list_line).is_some()
    }

    fn start_data(&self, lines: &[Line], start: usize) -> Option<(ParserData, Option<String>)> {
        let line = &lines[start];
        
        // stack存储的是第一个父项以及父项的缩进(仅仅识别出一行作为一个ListItem用来开块)
        // items存放的是所有项数据
        // stack存放的是父项
        if let Some((list_type, marker, content, indent)) = parse_list_line(line) {
            let item = ListItem {
                list_type,
                indent,
                marker,
                content,
                children: vec![],
                inline: None
            };

            let item_index = 0;
            let items = vec![item];
            let stack = vec![(item_index, indent)];
            Some((ParserData::List {
                items, stack
            }, None))
        } else { 
            None 
        }
    }

    fn can_continue(&self, context: &ParsingContext) -> bool {
        matches!(context.open_data, Some(ParserData::List { .. }))
    }

    fn continue_parse(&self, context: &mut ParsingContext, lines: &[Line], start: usize) -> Option<(Block, usize)> {
        // items -> 存放所有列表项的大篮子
        // stack -> 栈 存（当前项在篮子的索引， 缩进数）
        let ParserData::List {
            items,
            stack
        } = context.open_data.as_mut()? else { return None; };

        // 当前正在处理的行
        let line = &lines[start];

        // 判断列表项是否结束
        // 如果行为空 || 前行检测不是列表项的话，就结束列表块
        if line.trim().is_empty() || !self.detect(lines, start) {
            // 调用转换函数再输出
            let flat_items = std::mem::take(items);
            let nested_items = build_mapping_and_rules(flat_items);

            let block = Block::List(ListBlock {
                items: nested_items,
                lines: None,
                inline: None
            });

            context.open_data = None;
            context.open_block = None;

            return Some((block, start));
        }

        // 尝试解析当前行为一个列表项
        if let Some((list_type, marker, content, current_indent)) = parse_list_line(line) {
            // 循环检查栈顶，筛选出父项，使栈顶作为新项的父项
            // 只要栈顶的缩进 >= 当前行的缩进，那么栈顶那个就不是父项，弹出栈顶
            while let Some(&(_, last_indent)) = stack.last() {
                if last_indent >= current_indent {
                    stack.pop();
                } else {
                    break;
                }
            }

            let new_item = ListItem {
                list_type,
                indent: current_indent,
                marker,
                content,
                children: vec![],
                inline: None
            };

            // 使用栈对象个数作为下一个要入栈对象的索引
            let new_item_index = items.len();
            items.push(new_item);

            // 这里一定是对父项进行子项的添加
            if let Some(&(parent_index, _)) = stack.last() {
                items[parent_index].children.push(ListItemChild::ListItem(new_item_index));
            }

            stack.push((new_item_index, current_indent));
            return None;
        };

        // 处理非显示子项列表，按缩进进行退栈
        let no_list_indent = count_indent_bytes(line);
        while let Some(&(_, last_indent)) = stack.last() {
            if last_indent >= no_list_indent {
                stack.pop();
            } else {
                break;
            }
        }

        // 这个必须抽出来做扩展器2025/11/20
        if self.detect(lines, start) {
            let code_parser = CodeParser;

            if code_parser.detect(lines, start) {
                if let Some((code_block, end_index)) = code_parser.parse(lines, start) {
                    if let Block::Code(code_block) = code_block {

                        if let Some(&(parent_index, _)) = stack.last() {
                            let code_child = ListItemChild::Code(code_block);
                            items[parent_index].children.push(code_child);
                            context.skip_to_line = Some(end_index);
                            return None;
                        }
                    }
                }
            } else {
                let p_content = line.trim().to_string();

                let paragraph_block = ParagraphBlock {
                    content: intern(&p_content).ok()?,
                    lines: None,
                    inline: None
                };

                let p_child = ListItemChild::Paragraph(paragraph_block);

                if let Some(&(parent_index, _)) = stack.last() {
                    items[parent_index].children.push(p_child);
                }

                return None;
            }
        }

        let flat_items = std::mem::take(items);
        let nested_children = build_mapping_and_rules(flat_items);

        let block = Block::List(ListBlock {
            items: nested_children,
            lines: None,
            inline: None
        });

        context.open_data = None;
        context.open_block = None;

        Some((block, start))
    }

    fn parse(&self, lines: &[Line], start: usize) -> Option<(Block, usize)> {
        if !Self.detect(lines, start) {
            return None;
        }

        let first_line = &lines[start];
        let (first_type, first_marker, first_content, first_indent) = parse_list_line(first_line)?;

        let mut items: Vec<ListItem> = vec![];
        items.push(ListItem {
            list_type: first_type,
            indent: first_indent,
            marker: first_marker,
            content: first_content,
            children: vec![],
            inline: None
        });

        let mut stack: Vec<(usize, usize)> = vec![(0, first_indent)];

        let mut i = start + 1;
        while i < lines.len() {
            let line = &lines[i];

            if line.trim().is_empty() {
                break;
            }

            if let Some((list_type, marker, content, indent)) = parse_list_line(line) {
                while let Some(&(_, last_indent)) = stack.last() {
                    if last_indent >= indent {
                        stack.pop();
                    } else {
                        break;
                    }
                }

                let new_item = ListItem {
                    list_type,
                    indent,
                    marker,
                    content,
                    children: vec![],
                    inline: None
                };

                let new_index = items.len();
                items.push(new_item);

                if let Some(&(parent_index, _)) = stack.last() {
                    items[parent_index].children.push(ListItemChild::ListItem(new_index));
                }

                stack.push((new_index, indent));
                i += 1;
                continue;
            }

            // 处理非显示子项列表，按缩进进行退栈
            let no_list_indent = count_indent_bytes(line);
            while let Some(&(_, last_indent)) = stack.last() {
                if last_indent >= no_list_indent {
                    stack.pop();
                } else {
                    break;
                }
            }

            let code_parser = CodeParser;
            if code_parser.detect(lines, i) {
                if let Some((block, end)) = code_parser.parse(lines, i) {
                    if let Block::Code(code_block) = block {
                        if let Some(&(parent_index, _)) = stack.last() {
                            items[parent_index].children.push(ListItemChild::Code(code_block));
                        }
                        i = end;
                        continue;
                    }
                }
            }

            let p_content = line.trim().to_string();
            let paragraph_block = ParagraphBlock {
                content: match intern(&p_content) {
                    Ok(s) => s,
                    Err(_) => Arc::from(p_content.as_ref())
                },
                lines: None,
                inline: None
            };
            if let Some(&(parent_index, _)) = stack.last() {
                items[parent_index].children.push(ListItemChild::Paragraph(paragraph_block));
            }
            i += 1;
        }

        let flat_items = items;
        let nested = build_mapping_and_rules(flat_items);

        let block = ListBlock {
            items: nested,
            lines: None,
            inline: None
        };

        Some((Block::List(block), i))
    }

}