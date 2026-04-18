/// File: setup.rs
/// Created: /
/// Version: 0.1.0
/// 
/// ### Description
/// 
/// 1. 块级解析器注册

use std::sync::Arc;
use ctor::ctor;

use crate::parserregister::{
    block::global_block_registry,
    inline::global_inline_registry
};
use crate::utils::error_handle::error::{ ParserResult, lock_rwlock_write };

use crate::cores::block::parsers::{
    heading::HeadingParser,
    code::CodeParser,
    latex::LatexParser,
    quote::QuoteParser,
    thematic::ThematicParser,
    list::ListParser,
    blank::BlankParser
};

use crate::cores::inline::parsers::{
    code_inline::CodeInlineParser,
    latex_inline::LatexInlineParser,
    link_inline::LinkInlineParser,
    image_inline::ImageInlineParser,
    em_inline::EmInlineParser,
    strong_inline::StrongInlineParser
};

/// 注册块级解析器，优先级数值越大优先级越高
fn setup_block_parsers() -> ParserResult<()> {
    let registry = global_block_registry();
    let mut registrys = lock_rwlock_write(&registry)?;

    registrys.register_with_priority(Arc::new(HeadingParser), 90);
    registrys.register_with_priority(Arc::new(ListParser), 80);
    registrys.register_with_priority(Arc::new(CodeParser), 70);
    registrys.register_with_priority(Arc::new(QuoteParser), 60);
    registrys.register_with_priority(Arc::new(LatexParser), 50);
    registrys.register_with_priority(Arc::new(ThematicParser), 40);
    registrys.register_with_priority(Arc::new(BlankParser), 30);

    Ok(())
}

/// 注册内联解析器，优先级数值越大优先级越高，同时传入触发字节表
fn setup_inline_parsers() -> ParserResult<()> {
    let registry = global_inline_registry();
    let mut registrys = lock_rwlock_write(Arc::as_ref(&registry))?;

    registrys.register(Box::new(StrongInlineParser), b"*");
    registrys.register(Box::new(CodeInlineParser), b"`");
    registrys.register(Box::new(LatexInlineParser), b"$");
    registrys.register(Box::new(EmInlineParser), b"*");
    registrys.register(Box::new(LinkInlineParser), b"[");
    registrys.register(Box::new(ImageInlineParser), b"!");

    Ok(())
}

/// 集成注册器(手动注册默认的块级解析器和内联解析器)
pub fn setup_default_parsers() -> ParserResult<()> {
    setup_block_parsers()?;
    setup_inline_parsers()?;
    Ok(())
}

/// 使用ctor自动调用注册函数，确保在程序启动时默认解析器已注册
#[ctor]
fn __auto_setup_default_parsers() {
    let _ = setup_default_parsers();
}