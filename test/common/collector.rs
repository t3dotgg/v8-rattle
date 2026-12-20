// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/collector.h

use crate::include::v8_maybe::Destroy;
use crate::lib::memory::{UniquePtrArray_2, allocator};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::vector::{VectorCollectorChunk, vector};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::Vector;
use crate::src::heap::memory_pool::ConstructMove;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::test_::common::collector::NO_SEQUENCE;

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
    pub vptr: *const rt::Table,
    pub chunks: vector<CollectorChunk<T>, allocator<CollectorChunk<T>>>,
    /// Block of memory currently being written into.
    pub current_chunk: UniqueArray<T>,
    /// Current index in current chunk.
    pub index: i32,
    /// Total number of elements in collector.
    pub size: i32,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectorChunk<T> {
    pub data: UniqueArray<T>,
    pub length: i32,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> rt::Destroy for CollectorChunk<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CollectorChunk<T>) { CollectorChunk::<T>::destroy(this) }
}

impl Collector<i8> {
    #[inline]
    pub unsafe fn new(initial_capacity: i32) -> Self {
        let mut this = Self {
            vptr: rt::table!(COLLECTOR_VTABLE),
            chunks: VectorCollectorChunk::new(),
            current_chunk: rt::room!(UniqueArray<i8>),
            index: 0,
            size: 0,
            _of: std::marker::PhantomData,
        };
        <UniqueArray<i8>>::new_for_overwrite(&raw mut this.current_chunk, initial_capacity as usize);
        this.index = 0;
        this.size = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(COLLECTOR_VTABLE);
        <UniqueArray<i8>>::destroy(&raw mut (*this).current_chunk);
        VectorCollectorChunk::destroy_2(&raw mut (*this).chunks);
    }

    /// Resets the collector to be empty.
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        VectorCollectorChunk::clear_2(&raw mut (*this).chunks);
        (*this).index = 0;
        (*this).size = 0;
    }

    pub unsafe fn new_chunk_by_pointer(this: *mut Self, new_capacity: i32) { Self::new_chunk(this, new_capacity) }
}

impl<T: Copy> Collector<T> {
    /// Add a single element.
    #[inline]
    pub unsafe fn add(this: *mut Self, value: T) {
        if (*this).index >= <UniqueArray<T>>::size(&raw const (*this).current_chunk) as i32 {
            Self::grow(this, 1);
        }
        *<UniqueArray<T>>::index(&raw const (*this).current_chunk, (*this).index as usize) = value;
        (*this).index = (*this).index.wrapping_add(1);
        (*this).size = (*this).size.wrapping_add(1);
    }

    /// Add a block of contiguous elements and return a Vector backed by the
    /// memory area.
    /// A basic Collector will keep this vector valid as long as the Collector
    /// is alive.
    #[inline]
    pub unsafe fn add_block_i32(this: *mut Self, size: i32, initial_value: T) -> Vector<T> {
        if size > (<UniqueArray<T>>::size(&raw const (*this).current_chunk) as i32).wrapping_sub((*this).index) {
            Self::grow(this, size);
        }
        let position = <UniqueArray<T>>::begin(&raw const (*this).current_chunk).offset((*this).index as isize);
        (*this).index = (*this).index.wrapping_add(size);
        (*this).size = (*this).size.wrapping_add(size);
        for i in 0..size {
            *position.offset(i as isize) = initial_value;
        }
        Vector::with_data(position, size as usize)
    }

    /// Write the contents of the collector into the provided vector.
    #[inline]
    pub unsafe fn write_to(this: *mut Self, destination: Vector<T>) {
        let mut position: i32 = 0;
        for chunk in rt::each(
            vector::<CollectorChunk<T>, allocator<CollectorChunk<T>>>::begin_mut(&raw mut (*this).chunks).__i,
            vector::<CollectorChunk<T>, allocator<CollectorChunk<T>>>::end_mut(&raw mut (*this).chunks).__i,
        ) {
            let mut j: i32 = 0;
            while j < (*chunk).length {
                *destination.index(position as usize) = *<UniqueArray<T>>::index(&raw const (*chunk).data, j as usize);
                position = position.wrapping_add(1);
                j += 1;
            }
        }
        let mut i: i32 = 0;
        while i < (*this).index {
            *destination.index(position as usize) =
                *<UniqueArray<T>>::index(&raw const (*this).current_chunk, i as usize);
            position = position.wrapping_add(1);
            i += 1;
        }
    }

    /// Creates a new current chunk, and stores the old chunk in the chunks list.
    #[inline]
    pub unsafe fn grow(this: *mut Self, min_capacity: i32) {
        let current_length = <UniqueArray<T>>::size(&raw const (*this).current_chunk) as i32;
        let mut new_capacity: i32;
        if current_length < MIN_CAPACITY {
            // The collector started out as empty.
            new_capacity = min_capacity.wrapping_mul(2);
            if new_capacity < MIN_CAPACITY {
                new_capacity = MIN_CAPACITY;
            }
        } else {
            let mut growth = current_length * (2 - 1);
            if growth > 1048576 {
                growth = 1048576;
            }
            new_capacity = current_length.wrapping_add(growth);
            if new_capacity < min_capacity {
                new_capacity = min_capacity.wrapping_add(growth);
            }
        }
        Self::dyn_new_chunk(this, new_capacity);
    }

    #[inline(always)]
    pub unsafe fn dyn_new_chunk(this: *mut Self, new_capacity: i32) {
        ((**(this as *const *const CollectorVtable<T>)).new_chunk)(this, new_capacity)
    }

    /// Before replacing the current chunk, give a subclass the option to move
    /// some of the current data into the new chunk. The function may update
    /// the current index value to represent data no longer in the current chunk.
    /// Returns the initial index of the new chunk (after copied data).
    #[inline]
    pub unsafe fn new_chunk(this: *mut Self, new_capacity: i32)
    where
        UniquePtrArray_2<[T; 0], *mut T>: rt::Destroy,
        __split_buffer<CollectorChunk<T>>: rt::Destroy,
        UniqueArray<T>: rt::Destroy,
    {
        let mut new_chunk = rt::room::<UniqueArray<T>>();
        <UniqueArray<T>>::new_for_overwrite(&raw mut new_chunk, new_capacity as usize);
        let _new_chunk = rt::guard(&raw mut new_chunk);
        if (*this).index > 0 {
            {
                rt::temp!(t, CollectorChunk<T>);
                let v = t.p();
                <UniqueArray<T>>::construct(&raw mut (*v).data, &raw mut (*this).current_chunk);
                (*v).length = (*this).index;
                vector::<CollectorChunk<T>, allocator<CollectorChunk<T>>>::push_back_move_2(
                    &raw mut (*this).chunks,
                    t.live(),
                );
            }
        }
        <UniqueArray<T>>::assign(&raw mut (*this).current_chunk, &raw mut new_chunk);
        (*this).index = 0;
    }
}

impl<T: Copy> CollectorChunk<T> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        <UniqueArray<T>>::construct(&raw mut (*this).data, &raw mut (*other).data);
        (*this).length = (*other).length;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <UniqueArray<T>>::destroy(&raw mut (*this).data); }
}

pub const MIN_CAPACITY: i32 = 16;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectorVtable<T> {
    pub destroy: unsafe fn(*mut Collector<T>),
    pub delete: unsafe fn(*mut Collector<T>),
    pub reset: unsafe fn(*mut Collector<T>),
    pub new_chunk: unsafe fn(*mut Collector<T>, i32),
    pub _of: std::marker::PhantomData<T>,
}

pub static COLLECTOR_VTABLE: rt::Const<(rt::VTable<CollectorVtable<i8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CollectorVtable::<i8> {
        destroy: Collector::<i8>::destroy,
        delete: |p0| unsafe {
            Collector::<i8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reset: Collector::<i8>::reset,
        new_chunk: Collector::<i8>::new_chunk_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

impl<T: Copy> ConstructMove<*mut CollectorChunk<T>, 0, (), (), (), (), (), (), (), (), (), ()> for CollectorChunk<T> {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) { CollectorChunk::<T>::construct_move(this, other) }
}

impl<T: Copy> Destroy<(), (), (), 0, 0, 0> for CollectorChunk<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CollectorChunk::<T>::destroy(this) }
}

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
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> SequenceCollector<T> {
    #[inline]
    pub unsafe fn start_sequence(this: *mut Self) { (*this).sequence_start = (*this).base.index; }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn end_sequence(this: *mut Self) -> Vector<T> {
        let sequence_start = (*this).sequence_start;
        (*this).sequence_start = NO_SEQUENCE;
        if sequence_start == (*this).base.index {
            return Vector::new();
        }
        Vector::from_span(<UniqueArray<T>>::subspan(
            &raw const (*this).base.current_chunk,
            sequence_start as usize,
            (*this).base.index.wrapping_sub(sequence_start) as usize,
        ))
    }

    /// Move the currently active sequence to the new chunk.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_chunk(this: *mut Self, new_capacity: i32)
    where
        UniquePtrArray_2<[T; 0], *mut T>: rt::Destroy,
        __split_buffer<CollectorChunk<T>>: rt::Destroy,
        UniqueArray<T>: rt::Destroy,
    {
        if (*this).sequence_start == NO_SEQUENCE {
            // Fall back on default behavior if no sequence has been started.
            Collector::<T>::new_chunk(this as *mut Collector<T>, new_capacity);
            return;
        }
        let sequence_length = (*this).base.index.wrapping_sub((*this).sequence_start);
        let mut new_chunk = rt::room::<UniqueArray<T>>();
        <UniqueArray<T>>::new_for_overwrite(&raw mut new_chunk, sequence_length.wrapping_add(new_capacity) as usize);
        let _new_chunk = rt::guard(&raw mut new_chunk);
        for i in 0..sequence_length {
            *<UniqueArray<T>>::index(&raw const new_chunk, i as usize) = *<UniqueArray<T>>::index(
                &raw const (*this).base.current_chunk,
                (*this).sequence_start.wrapping_add(i) as usize,
            );
        }
        if (*this).sequence_start > 0 {
            {
                rt::temp!(t, CollectorChunk<T>);
                let v = t.p();
                <UniqueArray<T>>::construct(&raw mut (*v).data, &raw mut (*this).base.current_chunk);
                (*v).length = (*this).sequence_start;
                vector::<CollectorChunk<T>, allocator<CollectorChunk<T>>>::push_back_move_2(
                    &raw mut (*this).base.chunks,
                    t.live(),
                );
            }
        }
        <UniqueArray<T>>::assign(&raw mut (*this).base.current_chunk, &raw mut new_chunk);
        (*this).base.index = sequence_length;
        (*this).sequence_start = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceCollectorVtable<T> {
    pub destroy: unsafe fn(*mut SequenceCollector<T>),
    pub delete: unsafe fn(*mut SequenceCollector<T>),
    pub reset: unsafe fn(*mut SequenceCollector<T>),
    pub new_chunk: unsafe fn(*mut SequenceCollector<T>, i32),
    pub _of: std::marker::PhantomData<T>,
}
