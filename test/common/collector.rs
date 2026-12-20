// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/collector.h

use crate::src::base::unique_array::UniqueArray_i8;
use crate::test_::shared::copies::lib::__vector::vector::vector_Chunk;

// A class that collects values into a backing store.
// Specialized versions of the class can allow access to the backing store
// in different ways.
// There is no guarantee that the backing store is contiguous (and, as a
// consequence, no guarantees that consecutively added elements are adjacent
// in memory). The collector may move elements unless it has guaranteed not
// to.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Collector_i8_vtable {
    pub destroy: unsafe fn(*mut Collector_i8),
    pub delete: unsafe fn(*mut Collector_i8),
    pub Reset: unsafe fn(*mut Collector_i8),
    pub NewChunk: unsafe fn(*mut Collector_i8, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Collector_i8 {
    pub vptr: *const rt::Table,
    pub chunks_: vector_Chunk,
    pub current_chunk_: UniqueArray_i8,
    pub index_: i32,
    pub size_: i32,
}

pub static Collector_i8_VTABLE: rt::Const<(rt::VTable<Collector_i8_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Collector_i8_vtable {
        destroy: Collector_i8::dtor,
        delete: |p0| unsafe {
            Collector_i8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Reset: Collector_i8::Reset,
        NewChunk: Collector_i8::NewChunk,
    },
},));

impl Collector_i8 {
    #[inline]
    pub unsafe fn new(initial_capacity: i32) -> Self {
        let mut this = Self {
            vptr: &raw const Collector_i8_VTABLE.0.0.slots as *const rt::Table,
            chunks_: vector_Chunk::new(),
            current_chunk_: rt::room!(UniqueArray_i8),
            index_: 0,
            size_: 0,
        };
        UniqueArray_i8::NewForOverwrite(&raw mut this.current_chunk_, initial_capacity as usize);
        this.index_ = 0;
        this.size_ = 0;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const Collector_i8_VTABLE.0.0.slots as *const rt::Table;
        UniqueArray_i8::dtor(&raw mut (*this).current_chunk_);
        vector_Chunk::dtor(&raw mut (*this).chunks_);
    }

    // Resets the collector to be empty.
    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        vector_Chunk::clear(&raw mut (*this).chunks_);
        (*this).index_ = 0;
        (*this).size_ = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Collector_i8_Chunk {
    pub data: UniqueArray_i8,
    pub length: i32,
}

impl rt::Destroy for Collector_i8_Chunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut Collector_i8_Chunk) { Collector_i8_Chunk::dtor(this) }
}

impl Collector_i8_Chunk {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        UniqueArray_i8::ctor_i8(&raw mut (*this).data, &raw mut (*p1).data);
        (*this).length = (*p1).length;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UniqueArray_i8::dtor(&raw mut (*this).data); }
}

impl Collector_i8 {
    pub const kMinCapacity: i32 = 16;

    // Creates a new current chunk, and stores the old chunk in the chunks_ list.
    #[inline]
    pub unsafe fn Grow(this: *mut Self, min_capacity: i32) {
        let mut new_capacity: i32 = 0;
        let current_length = UniqueArray_i8::size(&raw const (*this).current_chunk_) as i32;
        if current_length < Self::kMinCapacity {
            // The collector started out as empty.
            new_capacity = min_capacity.wrapping_mul(2);
            if new_capacity < Self::kMinCapacity {
                new_capacity = Self::kMinCapacity;
            }
        } else {
            let mut growth: i32 = current_length.wrapping_mul(2 - 1);
            if growth > 1048576 {
                growth = 1048576;
            }
            new_capacity = current_length.wrapping_add(growth);
            if new_capacity < min_capacity {
                new_capacity = min_capacity.wrapping_add(growth);
            }
        }
        ((**(this as *const *const Collector_i8_vtable)).NewChunk)(this, new_capacity);
    }

    // Before replacing the current chunk, give a subclass the option to move
    // some of the current data into the new chunk. The function may update
    // the current index_ value to represent data no longer in the current chunk.
    // Returns the initial index of the new chunk (after copied data).
    #[inline]
    pub unsafe fn NewChunk(this: *mut Self, new_capacity: i32) {
        let mut new_chunk = rt::room!(UniqueArray_i8);
        UniqueArray_i8::NewForOverwrite(&raw mut new_chunk, new_capacity as usize);
        let _new_chunk = rt::guard(&raw mut new_chunk);
        if (*this).index_ > 0 {
            {
                rt::temp!(t_1, Collector_i8_Chunk);
                let v_2 = t_1.p();
                UniqueArray_i8::ctor_i8(&raw mut (*v_2).data, &raw mut (*this).current_chunk_);
                (*v_2).length = (*this).index_;
                vector_Chunk::push_back(&raw mut (*this).chunks_, t_1.live());
            }
        }
        UniqueArray_i8::op_assign_i8(&raw mut (*this).current_chunk_, &raw mut new_chunk);
        (*this).index_ = 0;
    }
}
