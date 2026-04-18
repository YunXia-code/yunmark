#![allow(unused_variables)]
#![allow(unused_imports)]
#![allow(dead_code)]

/// File: traits.rs
/// Created: 2026/04/09
/// 
/// ### Description
/// 
/// 1. 解析器特性定义

use std::sync::{ Arc };
use super::block_type::{ ListItem, LatexBlock, LatexFenceKind, Block };
use super::inline_type::{ Inline };

/// ### 解析策略枚举
#[derive(Clone)]
#[allow(dead_code)]
pub enum ParseStrategy {
    Direct,
    Incremental,
    Both
}

/// ### （状态声明）
/// ### 解析器数据枚举，用于存储解析过程中需要维护的未闭合临时数据
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum ParserData {
    Code { 
        language: Option<String>, 
        lines: Vec<Arc<str>>,
        open_len: usize
    },
    Latex { 
        lines: Vec<Arc<str>>,
        value: Option<LatexBlock>,
        fence: LatexFenceKind
    },
    List { items: Vec<ListItem>, stack: Vec<(usize, usize)> },
    Quote { lines: Vec<Arc<str>> },
    Blank { lines: Vec<Arc<str>> },
    None
}

/// ### （上下文声明）
/// - open_block 存储当前正在处理的解析器,Arc共享所有权
/// - open_data 存储某个解析器对应的临时数据
/// - last_line 记录上一行
/// - partial_buffer 存储部分行内容
/// - skip_to_line 需要跳过行数
#[derive(Clone)]
#[allow(dead_code)]
pub struct ParsingContext {
    pub open_block: Option<Arc<dyn BlockParser>>,
    pub open_data: Option<ParserData>,
    pub last_line: String,
    pub partial_buffer: String,
    pub skip_to_line: Option<usize>  
}

/// ### ParsingContext 的默认实现，初始化所有字段为 None 或 空值
impl Default for ParsingContext {
    fn default() -> Self {
        Self { 
            open_block: None, 
            open_data: None, 
            last_line: String::new(),
            partial_buffer: String::new(),
            skip_to_line: None
        }
    }
}

/// ### 块解析器trait
/// - detect 判断是否开启一个新块，用于主循环中判断是否需要启动一个新解析器
/// - can_continue 判断是否还是处于某个块中，以及是否需要续写
/// - continue_parse 续写解析，返回None则代表当前行属于当前块的一部分，但是块没有结束，会跳索引
/// - start_data 初始化块数据，提供给 continue_parse 使用
/// - parse_strategy_ability 解析策略选择
/// - parse 全量解析
/// 
/// #### 特性：返回非特征行，用于提前合成段落块
/// 
/// #### 注意：
/// 1. start_data函数后期需要修改返回值，改为ParserResult<Option<(ParserData, Option<String>)>>，以消除panic
#[allow(dead_code)]
pub trait BlockParser: Send + Sync {
    fn detect(&self, lines: &[Arc<str>], start: usize) -> bool;
    fn start_data(&self, lines: &[Arc<str>], start: usize) -> Option<(ParserData, Option<String>)>; 
    fn can_continue(&self, context: &ParsingContext) -> bool;
    fn continue_parse(&self, context: &mut ParsingContext, lines: &[Arc<str>], start: usize) -> Option<(Block, usize)>;
    fn parse_strategy_ability(&self) -> ParseStrategy;
    fn parse(&self, lines: &[Arc<str>], start: usize) -> Option<(Block, usize)>;
}

/// ### 内联解析器trait
/// - parse 内联全量解析
#[allow(dead_code)]
pub trait InlineParser: Send + Sync {
    fn parse(&self, content: &str) -> Option<(Vec<Inline>, usize)>;
}