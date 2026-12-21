// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base-page-inl.h, src/heap/base-page.cc, src/heap/base-page.h
// What libv8.so has in another form than src/heap/base_page.rs, or alone.

use super::*;
use crate::lib::atomic::__cxx_atomic_base_impl;

/// Base class for all pages of any size or type on the heap.
///
/// For the purpose of the V8 sandbox the a page always resides in trusted
/// memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasePage {
    /// If the chunk needs to remember its memory reservation, it is stored here.
    pub reservation: VirtualMemory,
    /// Byte allocated on the page, which includes all objects on the page and the
    /// linear allocation area.
    pub allocated_bytes: usize,
    /// Freed memory that was not added to the free list.
    pub wasted_memory: usize,
    /// Assuming the initial allocation on a page is sequential, count highest
    /// number of bytes ever allocated on the page.
    pub high_water_mark: atomic<isize, __atomic_base<isize>>,
    /// Overall size of the chunk, including the header and guards.
    pub size: usize,
    pub area_end: usize,
    // The most accessed fields start at heap and end at
    // MutablePage::slot_set. See MutablePage::MutablePage() for details.
    /// The heap this chunk belongs to. May be null for read-only chunks.
    pub heap: Ptr<Heap>,
    /// Start and end of allocatable memory on this chunk.
    pub area_start: usize,
    /// The space owning this memory chunk.
    pub owner: AtomicPtr<Ptr<BaseSpace>, __cxx_atomic_base_impl<Ptr<BaseSpace>>>,
    pub flags: u32,
}
