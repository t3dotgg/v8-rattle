// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/collector.h

use crate::lib::vector::VectorCollectorChunk_2;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{ConstVector, Vector};
use crate::test_::common::collector::{Collector, CollectorVtable, SequenceCollector, SequenceCollectorVtable};

impl Collector<i32> {
    #[inline]
    pub unsafe fn new(initial_capacity: i32) -> Self {
        let mut this = Self {
            vptr: rt::table!(COLLECTOR_VTABLE),
            chunks: VectorCollectorChunk_2::new(),
            current_chunk: rt::room!(UniqueArray<i32>),
            index: 0,
            size: 0,
            _of: std::marker::PhantomData,
        };
        <UniqueArray<i32>>::new_for_overwrite(&raw mut this.current_chunk, initial_capacity as usize);
        this.index = 0;
        this.size = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(COLLECTOR_VTABLE);
        <UniqueArray<i32>>::destroy(&raw mut (*this).current_chunk);
        VectorCollectorChunk_2::destroy_2(&raw mut (*this).chunks);
    }

    /// Allocate a single contiguous vector, copy all the collected
    /// elements to the vector, and return it.
    #[inline]
    pub unsafe fn to_vector(ret: *mut UniqueArray<i32>, this: *mut Self) {
        <UniqueArray<i32>>::new_for_overwrite(ret, (*this).size as usize);
        let _new_store = rt::guard(ret);
        Self::write_to(this, Vector::<i32>::from_span(<UniqueArray<i32>>::as_span(ret)));
        core::mem::forget(_new_store);
    }

    /// Resets the collector to be empty.
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        VectorCollectorChunk_2::clear_2(&raw mut (*this).chunks);
        (*this).index = 0;
        (*this).size = 0;
    }

    pub unsafe fn new_chunk_by_pointer(this: *mut Self, new_capacity: i32) { Self::new_chunk(this, new_capacity) }
}

impl Collector<i8> {
    /// Add a contiguous block of elements and return a vector backed
    /// by the added block.
    /// A basic Collector will keep this vector valid as long as the Collector
    /// is alive.
    #[inline]
    pub unsafe fn add_block(this: *mut Self, source: ConstVector<i8>) -> Vector<i8> {
        if source.length()
            > (<UniqueArray<i8>>::size(&raw const (*this).current_chunk) as i32).wrapping_sub((*this).index)
        {
            Self::grow(this, source.length());
        }
        let position = <UniqueArray<i8>>::begin(&raw const (*this).current_chunk).offset((*this).index as isize);
        (*this).index = (*this).index.wrapping_add(source.length());
        (*this).size = (*this).size.wrapping_add(source.length());
        let mut i: i32 = 0;
        while i < source.length() {
            *position.offset(i as isize) = *source.index(i as usize);
            i += 1;
        }
        Vector::with_data(position, source.length() as usize)
    }
}

/// A class that collects values into a backing store.
/// Specialized versions of the class can allow access to the backing store
/// in different ways.
/// There is no guarantee that the backing store is contiguous (and, as a
/// consequence, no guarantees that consecutively added elements are adjacent
/// in memory). The collector may move elements unless it has guaranteed not
/// to.
impl rt::Destroy for Collector<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Collector<i32>) { Collector::<i32>::destroy(this) }
}

pub static COLLECTOR_VTABLE: rt::Const<(rt::VTable<CollectorVtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CollectorVtable::<i32> {
        destroy: Collector::<i32>::destroy,
        delete: |p0| unsafe {
            Collector::<i32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reset: Collector::<i32>::reset,
        new_chunk: Collector::<i32>::new_chunk_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

impl SequenceCollector<i8> {
    #[inline]
    pub unsafe fn new(initial_capacity: i32) -> Self {
        let mut this = Self {
            base: Collector::<i8>::new(initial_capacity),
            sequence_start: NO_SEQUENCE,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(SEQUENCE_COLLECTOR_I8_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Collector::<i8>::destroy(this as *mut Collector<i8>); }

    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        (*this).sequence_start = NO_SEQUENCE;
        Collector::<i8>::reset(this as *mut Collector<i8>);
    }

    pub unsafe fn new_chunk_by_pointer(this: *mut Self, new_capacity: i32) { Self::new_chunk(this, new_capacity) }
}

impl SequenceCollector<i32> {
    #[inline]
    pub unsafe fn new(initial_capacity: i32) -> Self {
        let mut this = Self {
            base: Collector::<i32>::new(initial_capacity),
            sequence_start: NO_SEQUENCE,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(SEQUENCE_COLLECTOR_I32_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Collector::<i32>::destroy(this as *mut Collector<i32>); }

    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        (*this).sequence_start = NO_SEQUENCE;
        Collector::<i32>::reset(this as *mut Collector<i32>);
    }

    pub unsafe fn new_chunk_by_pointer(this: *mut Self, new_capacity: i32) { Self::new_chunk(this, new_capacity) }
}

pub const NO_SEQUENCE: i32 = -1;

/// A collector that allows sequences of values to be guaranteed to
/// stay consecutive.
/// If the backing store grows while a sequence is active, the current
/// sequence might be moved, but after the sequence is ended, it will
/// not move again.
/// NOTICE: Blocks allocated using Collector::add_block(int) can move
/// as well, if inside an active sequence where another element is added.
impl rt::Destroy for SequenceCollector<i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceCollector<i8>) { SequenceCollector::<i8>::destroy(this) }
}

pub static SEQUENCE_COLLECTOR_I8_VTABLE: rt::Const<(rt::VTable<SequenceCollectorVtable<i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SequenceCollectorVtable::<i8> {
            destroy: SequenceCollector::<i8>::destroy,
            delete: |p0| unsafe {
                SequenceCollector::<i8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reset: SequenceCollector::<i8>::reset,
            new_chunk: SequenceCollector::<i8>::new_chunk_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for SequenceCollector<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceCollector<i32>) { SequenceCollector::<i32>::destroy(this) }
}

pub static SEQUENCE_COLLECTOR_I32_VTABLE: rt::Const<(rt::VTable<SequenceCollectorVtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SequenceCollectorVtable::<i32> {
            destroy: SequenceCollector::<i32>::destroy,
            delete: |p0| unsafe {
                SequenceCollector::<i32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reset: SequenceCollector::<i32>::reset,
            new_chunk: SequenceCollector::<i32>::new_chunk_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));
