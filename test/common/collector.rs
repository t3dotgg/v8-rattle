// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/collector.h

use std::ptr;
use crate::lib::memory::{CallI8, DefaultDeleteArray, UniquePtrArray, allocator};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::vector::{VectorCollectorChunk, vector};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::Vector;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::test_::common::collector::NO_SEQUENCE;
use rt::{Place as _, Ptr, Text as _};

/// A class that collects values into a backing store.
/// Specialized versions of the class can allow access to the backing store
/// in different ways.
/// There is no guarantee that the backing store is contiguous (and, as a
/// consequence, no guarantees that consecutively added elements are adjacent
/// in memory). The collector may move elements unless it has guaranteed not
/// to.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Collector<T> {
    pub vptr: Ptr<rt::Table>,
    pub chunks: vector<CollectorChunk<T>, allocator<CollectorChunk<T>>>,
    /// Block of memory currently being written into.
    pub current_chunk: UniqueArray<T>,
    /// Current index in current chunk.
    pub index: i32,
    /// Total number of elements in collector.
    pub size: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectorChunk<T> {
    pub data: UniqueArray<T>,
    pub length: i32,
}

impl<T: Copy> rt::Destroy for CollectorChunk<T>
where
    DefaultDeleteArray<[T; 0]>: CallI8<T>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut CollectorChunk<T>) { CollectorChunk::<T>::destroy(&*this) }
}

impl Collector<i8> {
    #[inline]
    pub unsafe fn new(initial_capacity: i32) -> Self {
        let mut this = Self {
            vptr: Ptr::new(rt::table!(COLLECTOR_VTABLE)),
            chunks: VectorCollectorChunk::new(),
            current_chunk: rt::room!(UniqueArray<i8>),
            index: 0,
            size: 0,
        };
        UniqueArray::new_for_overwrite(this.current_chunk.p(), initial_capacity as usize);
        this.index = 0;
        this.size = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(COLLECTOR_VTABLE));
        self.current_chunk.destroy();
        self.chunks.destroy_2();
    }
}

impl<T: Copy> Collector<T> {
    /// Add a single element.
    #[inline]
    pub unsafe fn add(&self, value: T) {
        if self.index >= self.current_chunk.size() as i32 {
            self.grow(1);
        }
        *self.current_chunk.index(self.index as usize).m() = value;
        self.m().index = self.index.wrapping_add(1);
        self.m().size = self.size.wrapping_add(1);
    }

    /// Add a block of contiguous elements and return a Vector backed by the
    /// memory area.
    /// A basic Collector will keep this vector valid as long as the Collector
    /// is alive.
    #[inline]
    pub unsafe fn add_block_i32(&self, size: i32, initial_value: T) -> Vector<T> {
        // DCHECK_GT(size, 0);
        if size > (self.current_chunk.size() as i32).wrapping_sub(self.index) {
            self.grow(size);
        }
        let position = self.current_chunk.begin().offset(self.index as isize);
        self.m().index = self.index.wrapping_add(size);
        self.m().size = self.size.wrapping_add(size);
        for i in 0..size {
            *position.offset(i as isize).m() = initial_value;
        }
        Vector::with_data(position, size as usize)
    }

    /// Write the contents of the collector into the provided vector.
    #[inline]
    pub unsafe fn write_to(&self, destination: Vector<T>) {
        // DCHECK(size <= destination.length());
        let mut position: i32 = 0;
        for chunk in rt::each(self.chunks.begin_mut().__i, self.chunks.end_mut().__i) {
            let mut j: i32 = 0;
            while j < chunk.length {
                *destination.index(position as usize).m() = *chunk.data.index(j as usize);
                position = position.wrapping_add(1);
                j += 1;
            }
        }
        let mut i: i32 = 0;
        while i < self.index {
            *destination.index(position as usize).m() = *self.current_chunk.index(i as usize);
            position = position.wrapping_add(1);
            i += 1;
        }
    }

    /// Resets the collector to be empty.
    #[inline]
    pub unsafe fn reset(&self)
    where
        DefaultDeleteArray<[T; 0]>: CallI8<T>,
    {
        self.chunks.clear_2();
        self.m().index = 0;
        self.m().size = 0;
    }

    /// Creates a new current chunk, and stores the old chunk in the chunks list.
    #[inline]
    pub unsafe fn grow(&self, min_capacity: i32) {
        // DCHECK_GT(growth_factor, 1);
        let current_length = self.current_chunk.size() as i32;
        let mut new_capacity: i32;
        if current_length < MIN_CAPACITY {
            // The collector started out as empty.
            new_capacity = min_capacity.wrapping_mul(2);
            if new_capacity < MIN_CAPACITY {
                new_capacity = MIN_CAPACITY;
            }
        } else {
            let mut growth = current_length.wrapping_mul(2 - 1);
            if growth > 1048576 {
                growth = 1048576;
            }
            new_capacity = current_length.wrapping_add(growth);
            if new_capacity < min_capacity {
                new_capacity = min_capacity.wrapping_add(growth);
            }
        }
        self.dyn_new_chunk(new_capacity);
        // DCHECK(index + min_capacity <= static_cast<int>(current_chunk.size()));
    }

    #[inline(always)]
    pub unsafe fn dyn_new_chunk(&self, new_capacity: i32) {
        ((*self.p().cast::<Ptr<CollectorVtable<T>>>()).new_chunk)(self.p().raw(), new_capacity)
    }

    /// Before replacing the current chunk, give a subclass the option to move
    /// some of the current data into the new chunk. The function may update
    /// the current index value to represent data no longer in the current chunk.
    /// Returns the initial index of the new chunk (after copied data).
    #[inline]
    pub unsafe fn new_chunk(&self, new_capacity: i32)
    where
        UniquePtrArray<DefaultDeleteArray<[T; 0]>, T>: rt::Destroy,
        __split_buffer<CollectorChunk<T>>: rt::Destroy,
        UniqueArray<T>: rt::Destroy,
        CollectorChunk<T>: rt::Destroy,
        DefaultDeleteArray<[T; 0]>: CallI8<T>,
    {
        rt::object!(mut new_chunk = UniqueArray::<T>::new_for_overwrite(new_capacity as usize));
        if self.index > 0 {
            rt::temp!(t, CollectorChunk<T>);
            self.chunks.push_back_move_2({
                let v = t.p();
                v.data.construct(self.current_chunk.p());
                v.m().length = self.index;
                t.live()
            });
        }
        self.current_chunk.assign(new_chunk.p());
        self.m().index = 0;
    }
}

impl<T: Copy> CollectorChunk<T> {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        DefaultDeleteArray<[T; 0]>: CallI8<T>,
    {
        self.data.construct(other.data.p());
        self.m().length = other.length;
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        DefaultDeleteArray<[T; 0]>: CallI8<T>,
    {
        self.data.destroy();
    }
}

pub const MIN_CAPACITY: i32 = 16;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectorVtable<T> {
    pub destroy: unsafe fn(*mut Collector<T>),
    pub delete: unsafe fn(*mut Collector<T>),
    pub reset: unsafe fn(*mut Collector<T>),
    pub new_chunk: unsafe fn(*mut Collector<T>, i32),
}

pub static COLLECTOR_VTABLE: rt::Const<(rt::VTable<CollectorVtable<i8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CollectorVtable::<i8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        reset: |p0| unsafe { (*p0).reset() },
        new_chunk: |p0, p1| unsafe { (*p0).new_chunk(p1) },
    },
},));

rt::forward!(Collector<i8> as Destroy: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(Collector<i32> as Destroy: destroy(&self) = Self::destroy);

/// A collector that allows sequences of values to be guaranteed to
/// stay consecutive.
/// If the backing store grows while a sequence is active, the current
/// sequence might be moved, but after the sequence is ended, it will
/// not move again.
/// NOTICE: Blocks allocated using Collector::add_block(int) can move
/// as well, if inside an active sequence where another element is added.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceCollector<T> {
    pub base: Collector<T>,
    pub sequence_start: i32,
}

rt::derives!([T: Copy] SequenceCollector<T>, base: Collector<T>);

impl<T: Copy> SequenceCollector<T> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        Collector<T>: Destroy,
    {
        <Collector<T> as Destroy>::destroy(self);
    }

    #[inline]
    pub unsafe fn start_sequence(&self) {
        // DCHECK_EQ(sequence_start, NO_SEQUENCE);
        self.m().sequence_start = self.index;
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn end_sequence(&self) -> Vector<T> {
        // DCHECK_NE(sequence_start, NO_SEQUENCE);
        let sequence_start = self.sequence_start;
        self.m().sequence_start = NO_SEQUENCE;
        if sequence_start == self.index {
            return Vector::new();
        }
        Vector::from_span(
            self.current_chunk.subspan(sequence_start as usize, self.index.wrapping_sub(sequence_start) as usize),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn reset(&self)
    where
        DefaultDeleteArray<[T; 0]>: CallI8<T>,
    {
        self.m().sequence_start = NO_SEQUENCE;
        Collector::<T>::reset(self);
    }

    /// Move the currently active sequence to the new chunk.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_chunk(&self, new_capacity: i32)
    where
        UniquePtrArray<DefaultDeleteArray<[T; 0]>, T>: rt::Destroy,
        __split_buffer<CollectorChunk<T>>: rt::Destroy,
        UniqueArray<T>: rt::Destroy,
        CollectorChunk<T>: rt::Destroy,
        DefaultDeleteArray<[T; 0]>: CallI8<T>,
    {
        if self.sequence_start == NO_SEQUENCE {
            // Fall back on default behavior if no sequence has been started.
            Collector::<T>::new_chunk(self, new_capacity);
            return;
        }
        let sequence_length = self.index.wrapping_sub(self.sequence_start);
        rt::object!(mut new_chunk = UniqueArray::<T>::new_for_overwrite(sequence_length.wrapping_add(new_capacity) as usize));
        // DCHECK(sequence_length < static_cast<int>(new_chunk.size()));
        for i in 0..sequence_length {
            *new_chunk.index(i as usize).m() = *self.current_chunk.index(self.sequence_start.wrapping_add(i) as usize);
        }
        if self.sequence_start > 0 {
            rt::temp!(t, CollectorChunk<T>);
            self.chunks.push_back_move_2({
                let v = t.p();
                v.data.construct(self.current_chunk.p());
                v.m().length = self.sequence_start;
                t.live()
            });
        }
        self.current_chunk.assign(new_chunk.p());
        self.m().index = sequence_length;
        self.m().sequence_start = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceCollectorVtable<T> {
    pub destroy: unsafe fn(*mut SequenceCollector<T>),
    pub delete: unsafe fn(*mut SequenceCollector<T>),
    pub reset: unsafe fn(*mut SequenceCollector<T>),
    pub new_chunk: unsafe fn(*mut SequenceCollector<T>, i32),
}

impl<T: Copy> rt::Destroy for SequenceCollector<T>
where
    Collector<T>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceCollector<T>) { SequenceCollector::<T>::destroy(&*this) }
}

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
}
