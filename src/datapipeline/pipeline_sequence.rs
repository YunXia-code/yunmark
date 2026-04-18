/// File: pipeline_sequence.rs
/// Created: /
/// Version: 0.1.1
/// 
/// ### Description
/// 1. 管道状态管理
/// 2. 输入分片重排序模型，管道序列处理
/// 3. 保证同一个msg_id的输入流（chunk）按序输送给解析器
/// 4. 解决网络层/传输层的乱序
/// 
/// ### Notice
/// - 入队序号(next_alloc_seq) 与 消费序号(next_expected_seq)不一定会相等

use crate::datapipeline::pipeline_struct::SequenceState;
use crate::utils::error_handle::error::ChunkError;

impl SequenceState {

    /// ### Add chunk block
    /// 
    /// - seq 流块序列号
    /// - chunk 流块内容
    /// - Result<(), ChunkError> 添加结果，可能包含错误信息
    /// - 内置清理机制，自动清理过期或滞留的流块，确保系统稳定运行
    /// 
    /// (BTreeMap需要拥有chunk的所有权，必须使用String而不是&str，生命周期难保证)
    pub fn add_chunk(&mut self, seq: u32, chunk: String) -> Result<(), ChunkError> {
        // 检查队列？容量
        if self.pending_chunks.len() >= self.max_storage_size {
            return Err(ChunkError::BufferFull { 
                current: self.pending_chunks.len(), 
                max: self.max_storage_size
            });
        }

        // 检查是否重复流块
        if self.pending_chunks.contains_key(&seq) {
            return Err(ChunkError::DuplicateSeq { seq });
        }

        // 检查是否超时
        if seq + 50 < self.next_expected_seq {
            return Err(ChunkError::StaleSeq { 
                seq, 
                expected: self.next_expected_seq
            });
        }

        // 存储 chunk
        self.pending_chunks.insert(seq, chunk);

        // 触发清理
        if self.pending_chunks.len() >= self.cleaup_threshold {
            self.cleanup_old_chunks();
        }

        Ok(())
    }
    
    /// ### 自动分配序号，用于接收到流包的时候，做入队序号
    /// - chunk 流块
    pub fn add_chunk_auto(&mut self, chunk: String) -> Result<u32, ChunkError> {
        let seq = self.next_alloc_seq;
        self.add_chunk(seq, chunk)?;
        self.next_alloc_seq = self.next_alloc_seq.saturating_add(1);
        Ok(seq)
    }

    /// ### 清理过期/滞留的流块
    /// ### Description
    /// * 安全边界：保留一定数量的 chunk 以容错，防止误清理；
    /// * 滞留清理：当滞留 chunk 数量过多时，强制清理一部分，确保系统稳定运行
    pub fn cleanup_old_chunks(&mut self) {
        // 安全边界,保留20个chunk容错
        let safe_boundary = self.next_expected_seq.saturating_sub(20);

        // 移除过期的 chunk
        let remove_chunk: Vec<u32> = self.pending_chunks.range(..safe_boundary)
            .map(|(&k, _)| k).collect();

        for seq in remove_chunk {
            self.pending_chunks.remove(&seq);
        }

        // 滞留过多的 chunk, 强制清理阈值一半的 chunk
        while self.pending_chunks.len() > self.cleaup_threshold / 2 {
            if let Some(old_seq) =  self.pending_chunks.keys().next().copied() {
                // 确保不清理到接近当前处理位置
                if old_seq < self.next_expected_seq.saturating_sub(20) {
                    self.pending_chunks.remove(&old_seq);
                } else {
                    break;
                }
            } else {
                break;
            }
        }
    }

    // [RAnalyzeProblem] 这里为什么又使用String而不是str 【25/10/30】 
    /// ### 获取下一个待处理的流块
    /// ### Returns 
    /// * Option<String> 下一个流块内容，如果没有可处理的流块
    /// ### Notice
    /// * 只有成功消费后才会递增消费序号
    pub fn get_next_chunk(&mut self) -> Option<String> {
        let chunk = self.pending_chunks.remove(&self.next_expected_seq);

        if chunk.is_some() {
            self.next_expected_seq += 1;
        }
        chunk
    }

}