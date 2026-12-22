//! PDH 性能计数器的薄封装：一个查询、若干带通配符的计数器，逐实例取值。

use windows::Win32::System::Performance::{
    PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY, PdhAddEnglishCounterW,
    PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW,
};
use windows::core::HSTRING;

pub struct Query<const N: usize> {
    query: PDH_HQUERY,
    counters: [PDH_HCOUNTER; N],
    buf: Vec<u64>,
}

impl<const N: usize> Query<N> {
    /// 用英文路径（不受系统语言影响）建立查询，并采第一次样作为速率类计数器的基线。
    /// 任何一个计数器不可用（性能计数器被禁用等）时返回 None。
    pub fn new(paths: [&str; N]) -> Option<Self> {
        let mut query = PDH_HQUERY::default();
        if unsafe { PdhOpenQueryW(None, 0, &mut query) } != 0 {
            return None;
        }
        // 先构造出来，后面提前返回时由 Drop 关闭查询。
        let mut this = Self {
            query,
            counters: [PDH_HCOUNTER::default(); N],
            buf: Vec::new(),
        };
        for (counter, path) in this.counters.iter_mut().zip(paths) {
            if unsafe { PdhAddEnglishCounterW(query, &HSTRING::from(path), 0, counter) } != 0 {
                return None;
            }
        }
        this.collect();
        Some(this)
    }

    /// 采一次样；没有数据时返回 false。
    pub fn collect(&mut self) -> bool {
        unsafe { PdhCollectQueryData(self.query) == 0 }
    }

    /// 对第 `index` 个计数器的每个有效实例调用 `f(实例名, 值)`；读不到时返回 false。
    /// 同名实例会各出现一次。
    pub fn for_each(&mut self, index: usize, mut f: impl FnMut(&str, f64)) -> bool {
        let counter = self.counters[index];
        let (mut size, mut count) = (0u32, 0u32);
        unsafe {
            PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut size, &mut count, None)
        };
        if size == 0 {
            return false;
        }
        // 用 u64 保证 8 字节对齐。
        self.buf.resize((size as usize).div_ceil(8), 0);
        let items = self.buf.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
        if unsafe {
            PdhGetFormattedCounterArrayW(
                counter,
                PDH_FMT_DOUBLE,
                &mut size,
                &mut count,
                Some(items),
            )
        } != 0
        {
            return false;
        }
        for item in unsafe { std::slice::from_raw_parts(items, count as usize) } {
            if item.FmtValue.CStatus != 0 {
                continue;
            }
            let name = unsafe { item.szName.to_string() }.unwrap_or_default();
            f(&name, unsafe { item.FmtValue.Anonymous.doubleValue });
        }
        true
    }
}

impl<const N: usize> Drop for Query<N> {
    fn drop(&mut self) {
        unsafe { PdhCloseQuery(self.query) };
    }
}
