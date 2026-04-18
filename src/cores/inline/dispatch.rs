/// File: dispatch.rs
/// Created: /
/// Version: 0.1.1
/// 
/// ### Description
/// 
/// 1. 内联调度器

use std::sync::Arc;

use crate::cores::{
    block_type::Block
};
use crate::parserregister::inline::global_inline_registry;
use crate::utils::error_handle::error::{ ParserResult, lock_rwlock_read };
use crate::cores::inline::utils::inline_handle_fn::{ 
    contains_inline_markers, handle_all_inlines, handle_list_block
};


/**
 * 内联调度器函数
 * @param blocks 需要进行内联解析的块级元素列表
 * @return 解析结果的块级元素列表，内联元素已经被解析并填充到对应的块级元素中
 * 说明：
 * 1. 从全局内联解析器注册表中获取当前启用的内联解析器列表
 * 2. 预建解析器桶，声明触发字节的将解析器分配到对应的桶中，未声明触发字节的解析器放入备用列表
 * 3. 先是是用contains_inline_markers快速判断是否满足解析条件，再使用处理函数进行处理
 */
#[inline(never)]
pub fn fine_analyser(blocks: Vec<Block>) -> ParserResult<Vec<Block>> {
    let inline_registry = global_inline_registry();
    let enabled_parsers = {
        let registry = lock_rwlock_read(Arc::as_ref(&inline_registry))?;
        registry.get_enable_parsers_snapshort()
    };

    let buckets = &enabled_parsers.buckets;
    let fallback = &enabled_parsers.fallback;

    blocks.into_iter().map(|block| -> ParserResult<Block> {
        match block {
            Block::Paragraph(mut p) => {
                let trimmed_content = p.content.trim();
                if !trimmed_content.is_empty() && contains_inline_markers(trimmed_content) {
                    p.inline = Some(handle_all_inlines(trimmed_content, &buckets, &fallback)?);
                } else {
                    p.inline = None; 
                }

                Ok(Block::Paragraph(p))
            },
            Block::Heading(mut h) => {
                let trimmed_content = h.content.trim();

                if !trimmed_content.is_empty() && contains_inline_markers(trimmed_content) {
                    h.inline = Some(handle_all_inlines(trimmed_content, &buckets, &fallback)?);
                } else {
                    h.inline = None;
                }

                Ok(Block::Heading(h))
            },
            // 现在只是对列表的items数组里面的ListItem>content进行内联解析而已
            Block::List(mut l) => {
                l = handle_list_block(l, &buckets, &fallback)?;
                Ok(Block::List(l))
            },
            other => Ok(other)
        }
    }).collect::<ParserResult<Vec<_>>>()
}
