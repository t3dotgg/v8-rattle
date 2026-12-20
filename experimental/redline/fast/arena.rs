// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/arena.cc, experimental/redline/fast/arena.h

use crate::lib::iterator::{__wrap_iter, ne_wrap_iter, reverse_iterator};
use crate::lib::memory::allocator;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::string_fortified::memcpy;

/// A bump allocator owning every node of one program. Objects allocated here
/// live as long as the arena; objects with non-trivial destructors are
/// destroyed when the arena dies (in reverse allocation order). Mutators are
/// therefore free to detach subtrees and forget about them.
///
/// Memory comes in fixed-size segments that are recycled through a per-thread
/// pool (see arena.cc): a fuzzing worker creates and drops thousands of trees
/// per second, and with the pool a tree costs bump allocation only, no trips
/// to malloc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena {
    pub segments: vector<ArenaSegment, allocator<ArenaSegment>>,
    pub destructors: vector<ArenaDestructor, allocator<ArenaDestructor>>,
    pub cursor: *mut i8,
    pub limit: *mut i8,
    pub bytes_allocated: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArenaDestructor {
    pub object: *mut rt::c_void,
    pub destroy: Option<unsafe fn(*mut rt::c_void)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArenaSegment {
    pub memory: *mut i8,
    pub size: usize,
}

impl Arena {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            segments: vector::<ArenaSegment, allocator<ArenaSegment>>::new(),
            destructors: vector::<ArenaDestructor, allocator<ArenaDestructor>>::new(),
            cursor: std::ptr::null_mut::<i8>(),
            limit: std::ptr::null_mut::<i8>(),
            bytes_allocated: 0,
        }
    }

    #[inline]
    pub unsafe fn make_4<T: Copy>(this: *mut Self, args: *const T) -> *mut T
    where
        T: NewCopy + Destroy,
    {
        let memory = Self::allocate(this, size_of::<T>(), align_of::<T>());
        let object = rt::new_at(memory as *mut T, <T as NewCopy>::new_copy(args));
        vector::<ArenaDestructor, allocator<ArenaDestructor>>::push_back_move(
            &raw mut (*this).destructors,
            ArenaDestructor {
                object: object as *mut rt::c_void,
                destroy: Some(|p: *mut rt::c_void| {
                    <T as Destroy>::destroy(p as *mut T);
                }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn make_3<T: Copy>(this: *mut Self) -> *mut T
    where
        T: New_2 + Destroy,
    {
        let memory = Self::allocate(this, size_of::<T>(), align_of::<T>());
        let object = rt::new_at(memory as *mut T, <T as New_2>::new());
        vector::<ArenaDestructor, allocator<ArenaDestructor>>::push_back_move(
            &raw mut (*this).destructors,
            ArenaDestructor {
                object: object as *mut rt::c_void,
                destroy: Some(|p: *mut rt::c_void| {
                    <T as Destroy>::destroy(p as *mut T);
                }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn make<T: Copy>(this: *mut Self, args: *const T) -> *mut T {
        let memory = Self::allocate(this, size_of::<T>(), align_of::<T>());
        let object = rt::new_at(memory as *mut T, *args);
        object
    }

    #[inline]
    pub unsafe fn make_2<T: Copy>(this: *mut Self) -> *mut T
    where
        T: New,
    {
        let memory = Self::allocate(this, size_of::<T>(), align_of::<T>());
        let object = rt::new_at(memory as *mut T, <T as New>::new());
        object
    }

    /// Size of a pooled segment; requests larger than this get a segment of
    /// their own that is not pooled.
    pub const SEGMENT_SIZE: usize = 64 * 1024;
}

pub trait NewCopy: Sized {
    unsafe fn new_copy(other: *const Self) -> Self;
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

pub trait New_2: Sized {
    unsafe fn new() -> Self;
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

/// Segments of SEGMENT_SIZE released by dead arenas, kept for reuse by the
/// thread that freed them. Bounded so that a thread which only frees (e.g. the
/// coordinator evicting corpus programs) cannot hoard memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentPool {
    pub free: vector<*mut i8, allocator<*mut i8>>,
}

impl SegmentPool {
    #[inline]
    pub unsafe fn new() -> Self { Self { free: vector::<*mut i8, allocator<*mut i8>>::new() } }

    /// 4 MB per thread
    pub const MAX_SEGMENTS: usize = 64;

    #[inline]
    pub unsafe fn take(this: *mut Self) -> *mut i8 {
        if vector::<*mut i8, allocator<*mut i8>>::empty(&raw const (*this).free) {
            return rt::operator_new_array(Arena::SEGMENT_SIZE * size_of::<i8>()) as *mut i8;
        }
        let segment = *vector::<*mut i8, allocator<*mut i8>>::back_mut(&raw mut (*this).free);
        vector::<*mut i8, allocator<*mut i8>>::pop_back(&raw mut (*this).free);
        segment
    }

    #[inline]
    pub unsafe fn give(this: *mut Self, segment: *mut i8) {
        if vector::<*mut i8, allocator<*mut i8>>::size(&raw const (*this).free) >= Self::MAX_SEGMENTS {
            if !segment.is_null() {
                rt::operator_delete_array(segment as *mut rt::c_void);
            }
            return;
        }
        vector::<*mut i8, allocator<*mut i8>>::push_back_copy(&raw mut (*this).free, segment);
    }
}

pub unsafe fn thread_pool() -> *mut SegmentPool {
    // Deliberately leaked: an arena with static storage duration may be
    // destroyed after the thread's thread_local objects, and must still find
    // a live pool. Threads are long-lived in redline, so nothing accumulates.
    if !*THREAD_POOL_POOL_GUARD.p() {
        *THREAD_POOL_POOL.p() =
            rt::new_at(rt::operator_new(size_of::<SegmentPool>()) as *mut SegmentPool, SegmentPool::new());
        *THREAD_POOL_POOL_GUARD.p() = true;
    }
    *THREAD_POOL_POOL.p()
}

/// Deliberately leaked: an arena with static storage duration may be
/// destroyed after the thread's thread_local objects, and must still find
/// a live pool. Threads are long-lived in redline, so nothing accumulates.
rt::thread_local! { pub static THREAD_POOL_POOL: *mut SegmentPool; }

rt::thread_local! { pub static THREAD_POOL_POOL_GUARD: bool; }

impl Arena {
    pub unsafe fn destroy(this: *mut Self) {
        let mut it = vector::<ArenaDestructor, allocator<ArenaDestructor>>::rbegin_mut(&raw mut (*this).destructors);
        while ne_wrap_iter::<*mut ArenaDestructor>(
            it,
            vector::<ArenaDestructor, allocator<ArenaDestructor>>::rend_mut(&raw mut (*this).destructors),
        ) {
            rt::known((*it.arrow()).destroy)((*it.arrow()).object);
            reverse_iterator::<__wrap_iter<*mut ArenaDestructor>>::inc_2(&raw mut it);
        }
        for segment in rt::each(
            vector::<ArenaSegment, allocator<ArenaSegment>>::begin_mut(&raw mut (*this).segments).__i,
            vector::<ArenaSegment, allocator<ArenaSegment>>::end_mut(&raw mut (*this).segments).__i,
        ) {
            if (*segment).size == Self::SEGMENT_SIZE {
                SegmentPool::give(thread_pool(), (*segment).memory);
            } else if !(*segment).memory.is_null() {
                rt::operator_delete_array((*segment).memory as *mut rt::c_void);
            }
        }
        vector::<ArenaDestructor, allocator<ArenaDestructor>>::destroy(&raw mut (*this).destructors);
        vector::<ArenaSegment, allocator<ArenaSegment>>::destroy(&raw mut (*this).segments);
    }

    pub unsafe fn allocate(this: *mut Self, mut size: usize, alignment: usize) -> *mut rt::c_void {
        if size == 0 {
            size = 1;
        }
        let mut aligned =
            ((*this).cursor as usize).wrapping_add(alignment).wrapping_sub(1) & !alignment.wrapping_sub(1);
        if (*this).cursor.is_null() || aligned.wrapping_add(size) > (*this).limit as usize {
            let segment: ArenaSegment = if size.wrapping_add(alignment) <= Self::SEGMENT_SIZE {
                ArenaSegment { memory: SegmentPool::take(thread_pool()), size: Self::SEGMENT_SIZE }
            } else {
                ArenaSegment {
                    memory: rt::operator_new_array(rt::array_size::<i8>(size.wrapping_add(alignment), 0)) as *mut i8,
                    size: size.wrapping_add(alignment),
                }
            };
            vector::<ArenaSegment, allocator<ArenaSegment>>::push_back_copy(&raw mut (*this).segments, segment);
            (*this).cursor = segment.memory;
            (*this).limit = (*this).cursor.add(segment.size);
            aligned = ((*this).cursor as usize).wrapping_add(alignment).wrapping_sub(1) & !alignment.wrapping_sub(1);
        }
        // Pointer arithmetic on an aligned bump allocator: the alignment is
        // computed on the integer value of the cursor, so the round-trip through
        // uintptr_t is intentional.
        (*this).cursor = aligned.wrapping_add(size) as *mut i8; // NOLINT(performance-no-int-to-ptr)
        (*this).bytes_allocated = (*this).bytes_allocated.wrapping_add(size);
        // NOLINT(performance-no-int-to-ptr)
        aligned as *mut rt::c_void
    }

    /// Copies `text` into the arena; the returned view lives as long as it.
    pub unsafe fn copy_string(this: *mut Self, text: string_view) -> string_view {
        if text.empty() {
            return string_view::new();
        }
        let memory = Self::allocate(this, text.size(), 1) as *mut i8;
        memcpy(memory as *mut rt::c_void, text.data() as *const rt::c_void, text.size());
        string_view::with_s(memory, text.size())
    }
}
