use std::collections::HashMap;
use crate::common::config::{PAGE_SIZE, POOL_SIZE};
use crate::storage::disk_manager::DiskManager;
use crate::storage::page::Page;

/// One frame in the buffer pool — holds one cached page + metadata
struct Frame {
    page: Option<Page>,
    is_dirty: bool,
    page_id: Option<u32>,
}

impl Frame {
    fn empty() -> Self {
        Frame {
            page: None,
            is_dirty: false,
            page_id: None,
        }
    }
}

/// Buffer Pool Manager
/// Caches pages in memory — like Oracle's Buffer Cache
/// Reads from / writes to disk via DiskManager
pub struct BufferPool {
    frames: Vec<Frame>,
    page_table: HashMap<u32, usize>, // page_id → frame index
    next_page_id: u32,
    disk: DiskManager,
}

impl BufferPool {
    pub fn new() -> Self {
        Self::with_disk(DiskManager::new())
    }

    pub fn with_disk(disk: DiskManager) -> Self {
        let mut frames = Vec::with_capacity(POOL_SIZE);
        for _ in 0..POOL_SIZE {
            frames.push(Frame::empty());
        }
        let next_page_id = disk.page_count();
        BufferPool {
            frames,
            page_table: HashMap::new(),
            next_page_id,
            disk,
        }
    }

    /// Total number of pages (on disk + newly allocated)
    pub fn num_pages(&self) -> u32 {
        self.next_page_id
    }

    /// Allocate a brand new page
    pub fn new_page(&mut self) -> u32 {
        let page_id = self.next_page_id;
        self.next_page_id += 1;

        let page = Page::new(page_id);
        let frame_idx = self.find_free_frame();
        self.frames[frame_idx].page = Some(page);
        self.frames[frame_idx].page_id = Some(page_id);
        self.frames[frame_idx].is_dirty = true;
        self.page_table.insert(page_id, frame_idx);
        page_id
    }

    /// Get a mutable reference to a page (loads from disk if needed)
    pub fn get_page_mut(&mut self, page_id: u32) -> Option<&mut Page> {
        if !self.page_table.contains_key(&page_id) {
            self.load_page_from_disk(page_id);
        }
        let frame_idx = *self.page_table.get(&page_id)?;
        self.frames[frame_idx].is_dirty = true;
        self.frames[frame_idx].page.as_mut()
    }

    /// Get an immutable reference to a page
    pub fn get_page(&mut self, page_id: u32) -> Option<&Page> {
        if !self.page_table.contains_key(&page_id) {
            self.load_page_from_disk(page_id);
        }
        let frame_idx = *self.page_table.get(&page_id)?;
        self.frames[frame_idx].page.as_ref()
    }

    /// Flush all dirty pages to disk
    pub fn flush_all(&mut self) {
        for frame_idx in 0..POOL_SIZE {
            if self.frames[frame_idx].is_dirty {
                if let (Some(page), Some(page_id)) = (
                    self.frames[frame_idx].page.as_ref(),
                    self.frames[frame_idx].page_id,
                ) {
                    let _ = self.disk.write_page(page_id, &page.data);
                    self.frames[frame_idx].is_dirty = false;
                }
            }
        }
    }

    /// Find a free frame — or evict frame 0 if all full
    /// Phase 3 will replace eviction with LRU
    fn find_free_frame(&mut self) -> usize {
        for i in 0..POOL_SIZE {
            if self.frames[i].page.is_none() {
                return i;
            }
        }

        // All frames full — evict frame 0 (simple strategy for Phase 2)
        let evict_idx = 0;
        if self.frames[evict_idx].is_dirty {
            if let (Some(page), Some(page_id)) = (
                self.frames[evict_idx].page.as_ref(),
                self.frames[evict_idx].page_id,
            ) {
                let _ = self.disk.write_page(page_id, &page.data);
            }
        }
        if let Some(old_page_id) = self.frames[evict_idx].page_id {
            self.page_table.remove(&old_page_id);
        }
        self.frames[evict_idx].page = None;
        self.frames[evict_idx].is_dirty = false;
        self.frames[evict_idx].page_id = None;

        evict_idx
    }

    /// Load a page from disk into a free frame
    fn load_page_from_disk(&mut self, page_id: u32) {
        let mut buf = [0u8; PAGE_SIZE];
        let _ = self.disk.read_page(page_id, &mut buf);
        let page = Page::from_bytes(&buf);
        let frame_idx = self.find_free_frame();
        self.frames[frame_idx].page = Some(page);
        self.frames[frame_idx].page_id = Some(page_id);
        self.frames[frame_idx].is_dirty = false;
        self.page_table.insert(page_id, frame_idx);
    }
}
