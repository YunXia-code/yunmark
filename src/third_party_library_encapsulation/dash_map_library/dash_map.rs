
use std::sync::{Arc, Mutex};
use dashmap::DashMap;

/**
 * DashMap提供并发安全键值存储，状态存储接口，支持多线程安全访问
 * Send: 类型可以安全跨线程发送
 * Sync: 类型可以安全跨线程共享
 * 'static: 类型的生命周期是静态的，可以存活整个程序运行期间
 * ======================================================
 * 多层嵌套：
 * Mutex<V>: 提供内部可变性，允许安全修改V
 * Arc<Mutex<V>>: 允许克隆引用在线程间共享使用
 * 多个线程可以同时持有同一个数据的引用，但是需要通过锁来访问和修改数据
 * ======================================================
 * DashMap(K,V) -> DashMap(String, Arc<Mutex<V>>) : V为需要存储的任意类型数据
 * ======================================================
 * get_or_insert(..)提供了一个惰性初始化闭包，只有在键不存在时才会调用该闭包来创建新值
 * remove(..)用于删除指定键及其对应的值
 */


/**
 * 状态存储接口，定义了获取或插入值以及删除值的方法
 * V: 存储的值类型，必须满足Send、Sync和'static
 */
#[allow(dead_code)]
pub trait StateStore<V: Send + Sync + 'static>: Send + Sync {
    fn get_or_insert(&self, k: &str, init: impl FnOnce() -> V) -> Arc<Mutex<V>>;
    fn remove(&self, k: &str);
}

/**
 * DashMapStateStore是基于DashMap实现的状态存储结构，支持并发安全的键值存储
 */
#[allow(dead_code)]
pub struct DashMapStateStore<V: Send + Sync + 'static> {
    inner: DashMap<String, Arc<Mutex<V>>>,
}

/**
 * 实现DashMapStateStore的构造函数和StateStore接口方法
 */
#[allow(dead_code)]
impl<V: Send + Sync + 'static> DashMapStateStore<V>  {
    pub fn new() -> Self {
        Self { inner: DashMap::new() }
    }
}

/**
 * 实现StateStore接口，提供获取或插入值以及删除值的方法
 */
impl<V: Send + Sync + 'static> StateStore<V> for DashMapStateStore<V> {
    /**
     * 获取指定键的值，如果键不存在则使用提供的初始化闭包创建新值并插入到存储中
     * @param k: 键，类型为字符串切片
     * @param init: 初始化闭包，用于创建新值，只有在键不存在时才会调用
     * @returns Arc<Mutex<V>>: 返回一个线程安全的引用计数指针，指向存储的值
     */
    fn get_or_insert(&self, k: &str, init: impl FnOnce() -> V) -> Arc<Mutex<V>> {
        use dashmap::mapref::entry::Entry;
        match self.inner.entry(k.to_string()) {
            Entry::Occupied(o) => o.get().clone(),
            Entry::Vacant(v) => {
                let a = Arc::new(Mutex::new(init()));
                v.insert(a.clone());
                a
            }
        }
    }

    /**
     * 删除指定键及其对应的值
     * @param k: 键，类型为字符串切片
     */
    fn remove(&self, k: &str) {
        self.inner.remove(k);
    }
}