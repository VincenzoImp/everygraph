//! A page-aligned buffer for O_DIRECT reads and writes.

pub struct AlignedBuf {
    ptr: *mut u8,
    cap: usize,
}
unsafe impl Send for AlignedBuf {}
impl AlignedBuf {
    pub fn new(cap: usize) -> AlignedBuf {
        let cap = cap.max(4096).next_multiple_of(4096);
        let ptr = unsafe { std::alloc::alloc(std::alloc::Layout::from_size_align(cap, 4096).unwrap()) };
        assert!(!ptr.is_null());
        AlignedBuf { ptr, cap }
    }
    pub fn cap(&self) -> usize {
        self.cap
    }
    pub fn slice_mut(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.ptr, self.cap) }
    }
}
impl Drop for AlignedBuf {
    fn drop(&mut self) {
        unsafe { std::alloc::dealloc(self.ptr, std::alloc::Layout::from_size_align(self.cap, 4096).unwrap()) }
    }
}
