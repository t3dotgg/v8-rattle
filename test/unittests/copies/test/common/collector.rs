// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/collector.h

use crate::lib::vector::{VectorCollectorChunk, VectorCollectorChunk_2};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{ConstVector, Vector};
use crate::test_::common::collector::{
    Collector, CollectorChunk, Collector_2, SequenceCollectorVtable, SequenceCollectorVtable_2,
};

impl Collector<i32> {
    #[inline]
    pub unsafe fn new(initial_capacity: i32) -> Self {
        let mut this = Self {
            vptr: &raw const COLLECTOR_VTABLE.0.0.slots as *const rt::Table,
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
        (*this).vptr = &raw const COLLECTOR_VTABLE.0.0.slots as *const rt::Table;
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

    /// Before replacing the current chunk, give a subclass the option to move
    /// some of the current data into the new chunk. The function may update
    /// the current index value to represent data no longer in the current chunk.
    /// Returns the initial index of the new chunk (after copied data).
    #[inline]
    pub unsafe fn new_chunk(this: *mut Self, new_capacity: i32) {
        let mut new_chunk = rt::room!(UniqueArray<i32>);
        <UniqueArray<i32>>::new_for_overwrite(&raw mut new_chunk, new_capacity as usize);
        let _new_chunk = rt::guard(&raw mut new_chunk);
        if (*this).index > 0 {
            {
                rt::temp!(t, CollectorChunk<i32>);
                let v = t.p();
                <UniqueArray<i32>>::construct(&raw mut (*v).data, &raw mut (*this).current_chunk);
                (*v).length = (*this).index;
                VectorCollectorChunk_2::push_back_move_move_3(&raw mut (*this).chunks, t.live());
            }
        }
        <UniqueArray<i32>>::assign(&raw mut (*this).current_chunk, &raw mut new_chunk);
        (*this).index = 0;
    }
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

pub static COLLECTOR_VTABLE: rt::Const<(rt::VTable<Collector_2<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Collector_2::<i32> {
        destroy: Collector::<i32>::destroy,
        delete: |p0| unsafe {
            Collector::<i32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reset: Collector::<i32>::reset,
        new_chunk: Collector::<i32>::new_chunk,
        _of: std::marker::PhantomData,
    },
},));

impl SequenceCollectorVtable<i8> {
    #[inline]
    pub unsafe fn new(initial_capacity: i32) -> Self {
        let mut this = Self {
            base: Collector::<i8>::new(initial_capacity),
            sequence_start: NO_SEQUENCE,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const SEQUENCE_COLLECTOR_I8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Collector::<i8>::destroy(this as *mut Collector<i8>); }

    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        (*this).sequence_start = NO_SEQUENCE;
        Collector::<i8>::reset(this as *mut Collector<i8>);
    }

    /// Move the currently active sequence to the new chunk.
    #[inline]
    pub unsafe fn new_chunk(this: *mut Self, new_capacity: i32) {
        if (*this).sequence_start == NO_SEQUENCE {
            // Fall back on default behavior if no sequence has been started.
            Collector::<i8>::new_chunk(this as *mut Collector<i8>, new_capacity);
            return;
        }
        let sequence_length = (*this).base.index.wrapping_sub((*this).sequence_start);
        let mut new_chunk = rt::room!(UniqueArray<i8>);
        <UniqueArray<i8>>::new_for_overwrite(&raw mut new_chunk, sequence_length.wrapping_add(new_capacity) as usize);
        let _new_chunk = rt::guard(&raw mut new_chunk);
        for i in 0..sequence_length {
            *<UniqueArray<i8>>::index(&raw const new_chunk, i as usize) = *<UniqueArray<i8>>::index(
                &raw const (*this).base.current_chunk,
                (*this).sequence_start.wrapping_add(i) as usize,
            );
        }
        if (*this).sequence_start > 0 {
            {
                rt::temp!(t, CollectorChunk<i8>);
                let v = t.p();
                <UniqueArray<i8>>::construct(&raw mut (*v).data, &raw mut (*this).base.current_chunk);
                (*v).length = (*this).sequence_start;
                VectorCollectorChunk::push_back_move_move_3(&raw mut (*this).base.chunks, t.live());
            }
        }
        <UniqueArray<i8>>::assign(&raw mut (*this).base.current_chunk, &raw mut new_chunk);
        (*this).base.index = sequence_length;
        (*this).sequence_start = 0;
    }
}

impl SequenceCollectorVtable<i32> {
    #[inline]
    pub unsafe fn new(initial_capacity: i32) -> Self {
        let mut this = Self {
            base: Collector::<i32>::new(initial_capacity),
            sequence_start: NO_SEQUENCE,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const SEQUENCE_COLLECTOR_I32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Collector::<i32>::destroy(this as *mut Collector<i32>); }

    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        (*this).sequence_start = NO_SEQUENCE;
        Collector::<i32>::reset(this as *mut Collector<i32>);
    }

    #[inline]
    pub unsafe fn new_chunk(this: *mut Self, new_capacity: i32) {
        if (*this).sequence_start == NO_SEQUENCE {
            // Fall back on default behavior if no sequence has been started.
            Collector::<i32>::new_chunk(this as *mut Collector<i32>, new_capacity);
            return;
        }
        let sequence_length = (*this).base.index.wrapping_sub((*this).sequence_start);
        let mut new_chunk = rt::room!(UniqueArray<i32>);
        <UniqueArray<i32>>::new_for_overwrite(&raw mut new_chunk, sequence_length.wrapping_add(new_capacity) as usize);
        let _new_chunk = rt::guard(&raw mut new_chunk);
        for i in 0..sequence_length {
            *<UniqueArray<i32>>::index(&raw const new_chunk, i as usize) = *<UniqueArray<i32>>::index(
                &raw const (*this).base.current_chunk,
                (*this).sequence_start.wrapping_add(i) as usize,
            );
        }
        if (*this).sequence_start > 0 {
            {
                rt::temp!(t, CollectorChunk<i32>);
                let v = t.p();
                <UniqueArray<i32>>::construct(&raw mut (*v).data, &raw mut (*this).base.current_chunk);
                (*v).length = (*this).sequence_start;
                VectorCollectorChunk_2::push_back_move_move_3(&raw mut (*this).base.chunks, t.live());
            }
        }
        <UniqueArray<i32>>::assign(&raw mut (*this).base.current_chunk, &raw mut new_chunk);
        (*this).base.index = sequence_length;
        (*this).sequence_start = 0;
    }
}

pub const NO_SEQUENCE: i32 = -1;

/// A collector that allows sequences of values to be guaranteed to
/// stay consecutive.
/// If the backing store grows while a sequence is active, the current
/// sequence might be moved, but after the sequence is ended, it will
/// not move again.
/// NOTICE: Blocks allocated using Collector::add_block(int) can move
/// as well, if inside an active sequence where another element is added.
impl rt::Destroy for SequenceCollectorVtable<i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceCollectorVtable<i8>) { SequenceCollectorVtable::<i8>::destroy(this) }
}

pub static SEQUENCE_COLLECTOR_I8_VTABLE: rt::Const<(rt::VTable<SequenceCollectorVtable_2<i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SequenceCollectorVtable_2::<i8> {
            destroy: SequenceCollectorVtable::<i8>::destroy,
            delete: |p0| unsafe {
                SequenceCollectorVtable::<i8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reset: SequenceCollectorVtable::<i8>::reset,
            new_chunk: SequenceCollectorVtable::<i8>::new_chunk,
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for SequenceCollectorVtable<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceCollectorVtable<i32>) { SequenceCollectorVtable::<i32>::destroy(this) }
}

pub static SEQUENCE_COLLECTOR_I32_VTABLE: rt::Const<(rt::VTable<SequenceCollectorVtable_2<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SequenceCollectorVtable_2::<i32> {
            destroy: SequenceCollectorVtable::<i32>::destroy,
            delete: |p0| unsafe {
                SequenceCollectorVtable::<i32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reset: SequenceCollectorVtable::<i32>::reset,
            new_chunk: SequenceCollectorVtable::<i32>::new_chunk,
            _of: std::marker::PhantomData,
        },
    },));
