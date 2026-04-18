/// File: system_api.rs
/// Created: /
/// Version: 0.1.3
/// 
/// ### Description
/// 
/// 1. 解析系统入口API

use std::sync::{ Arc, Once };

use crate::parserregister::setup::setup_default_parsers;
use crate::cores::traits::ParsingContext;
use crate::datapipeline::pipeline_struct::SequenceState;
use crate::entry::library_entry::{ full_library_api::parser_md_full, incremental_library_api::parser_md_incremental };
use crate::third_party_library_encapsulation::dash_map_library::dash_map::{ DashMapStateStore, StateStore };
use crate::utils::error_handle::error::{ ParserResult, lock_arc_mutex };
use crate::typeoutput::output_json;

/**
 * 系统入口API，提供增量解析和全量解析的统一接口（同步接口）
 */

/// 增量解析系统入口(imcremental parse system entry)
struct IncrementalSystem {
    sequence_state: Arc<DashMapStateStore<SequenceState>>,
    parsing_contexts: Arc<DashMapStateStore<ParsingContext>>,
    blocks_nums: Arc<DashMapStateStore<Vec<serde_json::Value>>>,
}

impl IncrementalSystem {
    pub fn new() -> Self {
        Self {
            sequence_state: Arc::new(DashMapStateStore::new()),
            parsing_contexts: Arc::new(DashMapStateStore::new()),
            blocks_nums: Arc::new(DashMapStateStore::new()),
        }
    }

    pub fn incremental_to_json_process(&self, msg_id: &str, chunk: &str, is_final: bool) -> ParserResult<Option<serde_json::Value>> {
        let state_arc = self.sequence_state.get_or_insert(msg_id, || SequenceState::default());

        // 待解析chunk列表
        let mut chunks_process_set = Vec::<String>::new();
        let mut is_cleanup = false;
        
        {
            let mut states = lock_arc_mutex(&state_arc)?;
            
            if is_final {
                states.received_final = true;
            }
            
            let added_chunk = if states.add_chunk_auto(chunk.to_string()).is_err() {
                states.cleanup_old_chunks();
                states.add_chunk_auto(chunk.to_string()).is_ok()
            } else {
                true
            };
            
            if added_chunk {
                while let Some(next_chunk) = states.get_next_chunk() {
                    chunks_process_set.push(next_chunk);
                }
            }
            
            if states.received_final && states.pending_chunks.is_empty() {
                is_cleanup = true;
            }
        }

        let context_arc = self.parsing_contexts.get_or_insert(msg_id, || ParsingContext::default());
        let mut context = lock_arc_mutex(&context_arc)?;
        let mut total_blocks = Vec::new();
        
        for chunk in chunks_process_set {
            let mut blocks = parser_md_incremental(&chunk, false, &mut *context)?;
            total_blocks.append(&mut blocks);
        }

        if is_final {
            let mut blocks = parser_md_incremental("", true, &mut *context)?;
            total_blocks.append(&mut blocks);
        }
        
        let final_result = if total_blocks.is_empty() {
            None
        } else {
            Some(output_json::to_json_incremental_block(msg_id, total_blocks)?)
        };
        
        drop(context);
        
        // 信号结束且无待处理块，清理状态
        if is_cleanup && is_final {
            self.sequence_state.remove(msg_id);
            self.parsing_contexts.remove(msg_id);
            self.blocks_nums.remove(msg_id);
        }
        
        Ok(final_result)
    }
}

/// 全量解析系统入口(full parse system entry)
struct FullSystem;

impl FullSystem {
    pub fn new() -> Self {
        Self
    }
    
    pub fn full_to_json_process(&self, block: &str) -> ParserResult<Option<serde_json::Value>> {
        let blocks = parser_md_full(block)?;
        let json = output_json::to_json_block(blocks)?;
        Ok(Some(json))
    }
}

/// 解析会话入口(parse session entry API)
pub struct ParserSession {
    incremental_system: IncrementalSystem,
    full_system: FullSystem,
}

static INIT: Once = Once::new();

impl ParserSession {
    pub fn new() -> Self {
        INIT.call_once(|| {
            let _ = setup_default_parsers();
        });
        
        Self {
            incremental_system: IncrementalSystem::new(),
            full_system: FullSystem::new(),
        }
    }

    pub fn incremental_to_json(&self, msg_id: &str, chunk: &str, is_final: bool) -> ParserResult<Option<serde_json::Value>> {
        self.incremental_system.incremental_to_json_process(msg_id, chunk, is_final)
    }
    
    pub fn full_to_json(&self, block: &str) -> ParserResult<Option<serde_json::Value>> {
        self.full_system.full_to_json_process(block)
    }
}
