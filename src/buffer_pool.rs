use crate::page::{Page, PAGE_SIZE};
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};

pub const POOL_SIZE: usize = 8; // number of frames in memory
pub const DB_FILE: &str = "data.db";

/// One frame in the buffer pool — holds one page + metadata
struct Frame {
    page: Option<Page>,
    is_dirty: bool, // has this page been modified since loading?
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
/// Keeps up to POOL_SIZE pages in memory
/// Reads from / writes to disk as needed
pub struct BufferPool {
    frames: Vec<Frame>,
    page_table: HashMap<u32, usize>, // page_id → frame index
    next_page_id: u32,               // tracks how many pages exist on disk
}

impl BufferPool {
    pub fn new() -> Self {
        let mut frames = Vec::with_capacity(POOL_SIZE);
        for _ in 0..POOL_SIZE {
            frames.push(Frame::empty());
        }

        // Count existing pages from file size
        let next_page_id = Self::count_pages_on_disk();

        BufferPool {
            frames,
            page_table: HashMap::new(),
            next_page_id,
        }
    }

    /// How many pages are currently stored in data.db?
    fn count_pages_on_disk() -> u32 {
        if let Ok(meta) = std::fs::metadata(DB_FILE) {
            (meta.len() / PAGE_SIZE as u64) as u32
        } else {
            0
        }
    }

    /// Total number of pages (on disk + newly allocated)
    pub fn num_pages(&self) -> u32 {
        self.next_page_id
    }

    /// Allocate a brand new page — assigns it a page_id and loads into pool
    pub fn new_page(&mut self) -> u32 {
        let page_id = self.next_page_id;
        self.next_page_id += 1;

        let page = Page::new(page_id);
        let frame_idx = self.find_free_frame();
        self.frames[frame_idx].page = Some(page);
        self.frames[frame_idx].page_id = Some(page_id);
        self.frames[frame_idx].is_dirty = true; // new page must be written to disk

        self.page_table.insert(page_id, frame_idx);
        page_id
    }

    /// Get a mutable reference to a page (loads from disk if not in pool)
    pub fn get_page_mut(&mut self, page_id: u32) -> Option<&mut Page> {
        // Load into pool if not already there
        if !self.page_table.contains_key(&page_id) {
            self.load_page_from_disk(page_id);
        }

        let frame_idx = *self.page_table.get(&page_id)?;
        self.frames[frame_idx].is_dirty = true; // assume mutation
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

    /// Write all dirty pages back to disk
    pub fn flush_all(&mut self) {
        for frame_idx in 0..POOL_SIZE {
            if self.frames[frame_idx].is_dirty {
                if let (Some(page), Some(page_id)) = (
                    self.frames[frame_idx].page.as_ref(),
                    self.frames[frame_idx].page_id,
                ) {
                    Self::write_page_to_disk(page_id, &page.data);
                    self.frames[frame_idx].is_dirty = false;
                }
            }
        }
    }

    /// Find a free frame — or evict one if all are full (simple eviction)
    fn find_free_frame(&mut self) -> usize {
        // First look for an empty frame
        for i in 0..POOL_SIZE {
            if self.frames[i].page.is_none() {
                return i;
            }
        }

        // No empty frame — evict frame 0 (simple strategy; Phase 3 will use LRU)
        let evict_idx = 0;
        if self.frames[evict_idx].is_dirty {
            if let (Some(page), Some(page_id)) = (
                self.frames[evict_idx].page.as_ref(),
                self.frames[evict_idx].page_id,
            ) {
                Self::write_page_to_disk(page_id, &page.data);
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
        if let Ok(mut file) = File::open(DB_FILE) {
            let offset = page_id as u64 * PAGE_SIZE as u64;
            if file.seek(SeekFrom::Start(offset)).is_ok() {
                let _ = file.read_exact(&mut buf);
            }
        }

        let page = Page::from_bytes(&buf);
        let frame_idx = self.find_free_frame();
        self.frames[frame_idx].page = Some(page);
        self.frames[frame_idx].page_id = Some(page_id);
        self.frames[frame_idx].is_dirty = false;
        self.page_table.insert(page_id, frame_idx);
    }

    /// Write a single page's bytes to disk at the correct offset
    fn write_page_to_disk(page_id: u32, data: &[u8; PAGE_SIZE]) {
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .open(DB_FILE)
            .unwrap();

        let offset = page_id as u64 * PAGE_SIZE as u64;
        file.seek(SeekFrom::Start(offset)).unwrap();
        file.write_all(data).unwrap();
    }
}
