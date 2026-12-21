// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/collector.h

use std::ptr;
use crate::lib::vector::VectorCollectorChunk_2;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::Vector;
use crate::test_::common::collector::{Collector, CollectorVtable, SequenceCollector, SequenceCollectorVtable};
use rt::{Place as _, Ptr, Text as _};

impl Collector<i32> {
    #[inline]
    pub unsafe fn new(initial_capacity: i32) -> Self {
        let mut this = Self {
            vptr: Ptr::new(rt::table!(COLLECTOR_VTABLE)),
            chunks: VectorCollectorChunk_2::new(),
            current_chunk: rt::room!(UniqueArray<i32>),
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

    /// Allocate a single contiguous vector, copy all the collected
    /// elements to the vector, and return it.
    #[inline]
    pub unsafe fn to_vector(&self, ret: Ptr<UniqueArray<i32>>) {
        UniqueArray::new_for_overwrite(ret, self.size as usize);
        let _new_store = rt::guard(ret);
        self.write_to(Vector::from_span(ret.as_span()));
        core::mem::forget(_new_store);
    }
}

impl Collector<i8> {
    /// Add a contiguous block of elements and return a vector backed
    /// by the added block.
    /// A basic Collector will keep this vector valid as long as the Collector
    /// is alive.
    #[inline]
    pub unsafe fn add_block(&self, source: Vector<i8>) -> Vector<i8> {
        if source.length() > (self.current_chunk.size() as i32).wrapping_sub(self.index) {
            self.grow(source.length());
        }
        let position = self.current_chunk.begin().offset(self.index as isize);
        self.m().index = self.index.wrapping_add(source.length());
        self.m().size = self.size.wrapping_add(source.length());
        let mut i: i32 = 0;
        while i < source.length() {
            *position.offset(i as isize).m() = *source.index(i as usize);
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
    unsafe fn destroy(this: *mut Collector<i32>) { Collector::<i32>::destroy(&*this) }
}

pub static COLLECTOR_VTABLE: rt::Const<(rt::VTable<CollectorVtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CollectorVtable::<i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        reset: |p0| unsafe { (*p0).reset() },
        new_chunk: |p0, p1| unsafe { (*p0).new_chunk(p1) },
    },
},));

impl SequenceCollector<i8> {
    #[inline]
    pub unsafe fn new(initial_capacity: i32) -> Self {
        let mut this = Self { base: Collector::<i8>::new(initial_capacity), sequence_start: NO_SEQUENCE };
        this.vptr = Ptr::new(rt::table!(SEQUENCE_COLLECTOR_I8_VTABLE));
        this
    }
}

impl SequenceCollector<i32> {
    #[inline]
    pub unsafe fn new(initial_capacity: i32) -> Self {
        let mut this = Self { base: Collector::<i32>::new(initial_capacity), sequence_start: NO_SEQUENCE };
        this.vptr = Ptr::new(rt::table!(SEQUENCE_COLLECTOR_I32_VTABLE));
        this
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
pub static SEQUENCE_COLLECTOR_I8_VTABLE: rt::Const<(rt::VTable<SequenceCollectorVtable<i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SequenceCollectorVtable::<i8> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            reset: |p0| unsafe { (*p0).reset() },
            new_chunk: |p0, p1| unsafe { (*p0).new_chunk(p1) },
        },
    },));

pub static SEQUENCE_COLLECTOR_I32_VTABLE: rt::Const<(rt::VTable<SequenceCollectorVtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SequenceCollectorVtable::<i32> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            reset: |p0| unsafe { (*p0).reset() },
            new_chunk: |p0, p1| unsafe { (*p0).new_chunk(p1) },
        },
    },));
