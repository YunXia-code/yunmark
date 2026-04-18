#![allow(dead_code)]
/// File: pipeline_struct.rs
/// Created: /
/// Version: 0.1.0
/// 
/// ### Description
/// 
/// 1. 输入分片序号模型结构


// =============== 管道结构声明 ===============
use std::{
    collections::{ HashMap, BTreeMap },
    sync::{ Arc, Mutex, mpsc }
};


/// 解析流载荷
#[derive(serde::Deserialize)]
pub struct ParserChunkPayload {
    pub msg_id: String,
    pub chunk: String,
    #[serde(rename = "isFinal")]
    pub is_final: bool,
    pub seq: u32
}

/// 任务块
pub struct ChunkTask {
    pub msg_id: String,
    pub raw_text: String,
    pub is_final: bool,
    pub seq: u32
}

/// ### 序列状态 - 保证流顺序
/// 
/// - pending_chunks: 存储已接收但未处理的片段，key为序号，value为文本内容
/// - next_expected_seq: 下一个期望的序号，初始为0，每处理一个片段后递增
/// - received_final: 是否收到最终片段的标志，初始为false，收到最终片段后设为true
/// - max_storage_size: 存储的最大片段数，超过后将触发清理机制，默认1000
/// - cleaup_threshold: 清理边界，当存储的片段数超过该值
pub struct SequenceState {
    // 用BTreeMap自动按序号排序
    pub pending_chunks: BTreeMap<u32, String>,
    // 下一个入队序号
    pub next_alloc_seq: u32,
    // 下一个消费序号
    pub next_expected_seq: u32,
    // 是否收到最终片段
    pub received_final: bool,
    // 最大存储大小
    pub max_storage_size: usize,
    // 清理边界
    pub cleaup_threshold: usize
}

// 默认方法
impl Default for SequenceState {
    fn default() -> Self {
        Self {
            pending_chunks: BTreeMap::new(),
            next_alloc_seq: 0,
            next_expected_seq: 0,
            received_final: false,
            max_storage_size: 1000,
            cleaup_threshold: 700
        }
    }
}


/// ### 管道管理器
/// - 目前主要负责管理增量解析的任务队列和序列状态，提供接口供系统入口调用
/// 
/// ### Notice
/// 1. 同一个ID只能处理自身的流片段，使用mpsc向队列推送片段
/// 2. 后续架构升级可能需要考虑到这里，增加对全量解析的管理，以及更复杂的状态管理（如多线程安全、错误重试等）
pub struct PipelineManager {
    pub task_queues: Arc<Mutex<HashMap<String, mpsc::Sender<ChunkTask>>>>,
    pub sequence_states: Arc<Mutex<HashMap<String, SequenceState>>>
}

impl Default for PipelineManager {
    fn default() -> Self {
        Self {
            task_queues: Arc::new(Mutex::new(HashMap::new())),
            sequence_states: Arc::new(Mutex::new(HashMap::new()))
        }
    }
}