
// =============== 解析错误类型声明 ===============
#[derive(Debug, thiserror::Error)]
#[allow(dead_code)]
pub enum ParserError {
    #[error("锁操作失败: {details}")]
    LockError {
        details: String
    },

    #[error("序列化失败: {details}")]
    SerializationError {
        details: serde_json::Error
    },

    #[error("通道通信失败: {details}")]
    ChannelError {
        details: String
    },

    #[error("解析失败: {msg}")]
    ParserError {
        msg: String
    }
}

pub type ParserResult<T> = Result<T, ParserError>;

// =============== 锁错误处理 ===============
/**
 * 加锁操作
 * @param mutex 需要加锁的Mutex
 * @returns 加锁成功返回MutexGuard，失败返回ParserError::LockError
 */
pub fn lock_mutex<T>(mutex: &std::sync::Mutex<T>) -> ParserResult<std::sync::MutexGuard<'_, T>> {
    mutex.lock().map_err(|e| ParserError::LockError {
        // [RAnalyzeProblem] 锁失败都会分配新的 String，下面的锁同理 【26/04/08】 
        details: format!("Mutex 锁失败: {}", e)
    })
}

/**
 * Arc加锁操作
 * @param arc_mutex 需要加锁的Arc<Mutex>
 * @returns 加锁成功返回MutexGuard，失败返回ParserError::LockError
 */
pub fn lock_arc_mutex<T>(arc_mutex: &std::sync::Arc<std::sync::Mutex<T>>) -> ParserResult<std::sync::MutexGuard<'_, T>> {
    arc_mutex.lock().map_err(|e| ParserError::LockError { 
        details: format!("Arc<Mutex> 锁失败: {}", e)
    })
}

/**
 * 读锁操作
 * @param rwlock 需要读锁的RwLock
 * @returns 读锁成功返回RwLockReadGuard，失败返回ParserError::LockError
 */
pub fn lock_rwlock_read<T>(rwlock: &parking_lot::RwLock<T>) -> ParserResult<parking_lot::RwLockReadGuard<'_, T>> {
    Ok(rwlock.read())
}

/**
 * 写锁操作
 * @param rwlock 需要写锁的RwLock
 * @returns 写锁成功返回RwLockWriteGuard，失败返回ParserError::LockError
 */
#[allow(dead_code)]
pub fn lock_rwlock_write<T>(rwlock: &parking_lot::RwLock<T>) -> ParserResult<parking_lot::RwLockWriteGuard<'_, T>> {
    Ok(rwlock.write())
}

// =============== 管道错误处理 ===============
use thiserror::Error;

// === 流错误
#[derive(Error, Debug)]
pub enum ChunkError {
    #[error("缓存已满：当前 {current} 个chunk，最大容量 {max}")]
    BufferFull {
        current: usize,
        max: usize
    },
    
    #[error("序号重复: seq={seq}")]
    DuplicateSeq {
        seq: u32
    },

    #[error("序号过时： seq={seq}，当前期望 {expected}")]
    StaleSeq {
        seq: u32,
        expected: u32
    }
}






