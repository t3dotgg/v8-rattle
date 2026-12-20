// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/collector.h

use crate::src::base::unique_array::{UniqueArray_i32, UniqueArray_i8};
use crate::src::base::vector::{Vector_const_i8, Vector_i32, Vector_i8};
use crate::test_::common::collector::{Collector_i8, Collector_i8_Chunk};
use crate::test_::shared::copies::lib::__vector::vector::vector_Chunk;
use crate::test_::unittests::copies::lib::__vector::vector::__Cr_vector_Chunk_1a7d1;

// A class that collects values into a backing store.
// Specialized versions of the class can allow access to the backing store
// in different ways.
// There is no guarantee that the backing store is contiguous (and, as a
// consequence, no guarantees that consecutively added elements are adjacent
// in memory). The collector may move elements unless it has guaranteed not
// to.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Collector_i32_vtable {
    pub destroy: unsafe fn(*mut Collector_i32),
    pub delete: unsafe fn(*mut Collector_i32),
    pub Reset: unsafe fn(*mut Collector_i32),
    pub NewChunk: unsafe fn(*mut Collector_i32, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Collector_i32 {
    pub vptr: *const rt::Table,
    pub chunks_: __Cr_vector_Chunk_1a7d1,
    pub current_chunk_: UniqueArray_i32,
    pub index_: i32,
    pub size_: i32,
}

impl rt::Destroy for Collector_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Collector_i32) { Collector_i32::dtor(this) }
}

pub static Collector_i32_VTABLE: rt::Const<(rt::VTable<Collector_i32_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Collector_i32_vtable {
        destroy: Collector_i32::dtor,
        delete: |p0| unsafe {
            Collector_i32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Reset: Collector_i32::Reset,
        NewChunk: Collector_i32::NewChunk,
    },
},));

impl Collector_i32 {
    #[inline]
    pub unsafe fn new(initial_capacity: i32) -> Self {
        let mut this = Self {
            vptr: &raw const Collector_i32_VTABLE.0.0.slots as *const rt::Table,
            chunks_: __Cr_vector_Chunk_1a7d1::new(),
            current_chunk_: rt::room!(UniqueArray_i32),
            index_: 0,
            size_: 0,
        };
        UniqueArray_i32::NewForOverwrite(&raw mut this.current_chunk_, initial_capacity as usize);
        this.index_ = 0;
        this.size_ = 0;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const Collector_i32_VTABLE.0.0.slots as *const rt::Table;
        UniqueArray_i32::dtor(&raw mut (*this).current_chunk_);
        __Cr_vector_Chunk_1a7d1::dtor(&raw mut (*this).chunks_);
    }
}

impl Collector_i8 {
    // Add a single element.
    #[inline]
    pub unsafe fn Add(this: *mut Self, value: i8) {
        if (*this).index_ >= UniqueArray_i8::size(&raw const (*this).current_chunk_) as i32 {
            Self::Grow(this, 1);
        }
        *UniqueArray_i8::op_index(&raw const (*this).current_chunk_, (*this).index_ as usize) = value;
        (*this).index_ = (*this).index_.wrapping_add(1);
        (*this).size_ = (*this).size_.wrapping_add(1);
    }
}

impl Collector_i32 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, value: i32) {
        if (*this).index_ >= UniqueArray_i32::size(&raw const (*this).current_chunk_) as i32 {
            Self::Grow(this, 1);
        }
        *UniqueArray_i32::op_index(&raw const (*this).current_chunk_, (*this).index_ as usize) = value;
        (*this).index_ = (*this).index_.wrapping_add(1);
        (*this).size_ = (*this).size_.wrapping_add(1);
    }

    // Add a block of contiguous elements and return a Vector backed by the
    // memory area.
    // A basic Collector will keep this vector valid as long as the Collector
    // is alive.
    #[inline]
    pub unsafe fn AddBlock(this: *mut Self, size: i32, initial_value: i32) -> Vector_i32 {
        if size > (UniqueArray_i32::size(&raw const (*this).current_chunk_) as i32).wrapping_sub((*this).index_) {
            Self::Grow(this, size);
        }
        let position: *mut i32 =
            UniqueArray_i32::begin(&raw const (*this).current_chunk_).offset((*this).index_ as isize);
        (*this).index_ = (*this).index_.wrapping_add(size);
        (*this).size_ = (*this).size_.wrapping_add(size);
        for i in 0..size {
            *position.offset(i as isize) = initial_value;
        }
        Vector_i32::new_i32_ptr(position, size as usize)
    }
}

impl Collector_i8 {
    // Add a contiguous block of elements and return a vector backed
    // by the added block.
    // A basic Collector will keep this vector valid as long as the Collector
    // is alive.
    #[inline]
    pub unsafe fn AddBlock(this: *mut Self, source: Vector_const_i8) -> Vector_i8 {
        if source.length()
            > (UniqueArray_i8::size(&raw const (*this).current_chunk_) as i32).wrapping_sub((*this).index_)
        {
            Self::Grow(this, source.length());
        }
        let position: *mut i8 =
            UniqueArray_i8::begin(&raw const (*this).current_chunk_).offset((*this).index_ as isize);
        (*this).index_ = (*this).index_.wrapping_add(source.length());
        (*this).size_ = (*this).size_.wrapping_add(source.length());
        let mut i: i32 = 0;
        while i < source.length() {
            *position.offset(i as isize) = *source.op_index(i as usize);
            i = i.wrapping_add(1);
        }
        Vector_i8::new_i8_ptr(position, source.length() as usize)
    }
}

impl Collector_i32 {
    // Write the contents of the collector into the provided vector.
    #[inline]
    pub unsafe fn WriteTo(this: *mut Self, destination: Vector_i32) {
        let mut position: i32 = 0;
        for chunk in rt::each(
            __Cr_vector_Chunk_1a7d1::begin(&raw mut (*this).chunks_).__i_,
            __Cr_vector_Chunk_1a7d1::end(&raw mut (*this).chunks_).__i_,
        ) {
            let mut j: i32 = 0;
            while j < (*chunk).length {
                *destination.op_index(position as usize) =
                    *UniqueArray_i32::op_index(&raw const (*chunk).data, j as usize);
                position = position.wrapping_add(1);
                j = j.wrapping_add(1);
            }
        }
        let mut i: i32 = 0;
        while i < (*this).index_ {
            *destination.op_index(position as usize) =
                *UniqueArray_i32::op_index(&raw const (*this).current_chunk_, i as usize);
            position = position.wrapping_add(1);
            i = i.wrapping_add(1);
        }
    }

    // Allocate a single contiguous vector, copy all the collected
    // elements to the vector, and return it.
    #[inline]
    pub unsafe fn ToVector(ret: *mut UniqueArray_i32, this: *mut Self) {
        UniqueArray_i32::NewForOverwrite(ret, (*this).size_ as usize);
        let _new_store = rt::guard(ret);
        Self::WriteTo(this, Vector_i32::new_i32_18446744073709551615(UniqueArray_i32::as_span(ret)));
        _new_store.forget();
    }

    // Resets the collector to be empty.
    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        __Cr_vector_Chunk_1a7d1::clear(&raw mut (*this).chunks_);
        (*this).index_ = 0;
        (*this).size_ = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Collector_i32_Chunk {
    pub data: UniqueArray_i32,
    pub length: i32,
}

impl rt::Destroy for Collector_i32_Chunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut Collector_i32_Chunk) { Collector_i32_Chunk::dtor(this) }
}

impl Collector_i32_Chunk {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        UniqueArray_i32::ctor_i32(&raw mut (*this).data, &raw mut (*p1).data);
        (*this).length = (*p1).length;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UniqueArray_i32::dtor(&raw mut (*this).data); }
}

impl Collector_i32 {
    pub const kMinCapacity: i32 = 16;

    // Creates a new current chunk, and stores the old chunk in the chunks_ list.
    #[inline]
    pub unsafe fn Grow(this: *mut Self, min_capacity: i32) {
        let mut new_capacity: i32 = 0;
        let current_length = UniqueArray_i32::size(&raw const (*this).current_chunk_) as i32;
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
        ((**(this as *const *const Collector_i32_vtable)).NewChunk)(this, new_capacity);
    }

    // Before replacing the current chunk, give a subclass the option to move
    // some of the current data into the new chunk. The function may update
    // the current index_ value to represent data no longer in the current chunk.
    // Returns the initial index of the new chunk (after copied data).
    #[inline]
    pub unsafe fn NewChunk(this: *mut Self, new_capacity: i32) {
        let mut new_chunk = rt::room!(UniqueArray_i32);
        UniqueArray_i32::NewForOverwrite(&raw mut new_chunk, new_capacity as usize);
        let _new_chunk = rt::guard(&raw mut new_chunk);
        if (*this).index_ > 0 {
            {
                rt::temp!(t_1, Collector_i32_Chunk);
                let v_2 = t_1.p();
                UniqueArray_i32::ctor_i32(&raw mut (*v_2).data, &raw mut (*this).current_chunk_);
                (*v_2).length = (*this).index_;
                __Cr_vector_Chunk_1a7d1::push_back(&raw mut (*this).chunks_, t_1.live());
            }
        }
        UniqueArray_i32::op_assign_i32(&raw mut (*this).current_chunk_, &raw mut new_chunk);
        (*this).index_ = 0;
    }
}

// A collector that allows sequences of values to be guaranteed to
// stay consecutive.
// If the backing store grows while a sequence is active, the current
// sequence might be moved, but after the sequence is ended, it will
// not move again.
// NOTICE: Blocks allocated using Collector::AddBlock(int) can move
// as well, if inside an active sequence where another element is added.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceCollector_i8 {
    pub base: Collector_i8,
    pub sequence_start_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceCollector_i8_vtable {
    pub destroy: unsafe fn(*mut SequenceCollector_i8),
    pub delete: unsafe fn(*mut SequenceCollector_i8),
    pub Reset: unsafe fn(*mut SequenceCollector_i8),
    pub NewChunk: unsafe fn(*mut SequenceCollector_i8, i32),
}

impl rt::Destroy for SequenceCollector_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceCollector_i8) { SequenceCollector_i8::dtor(this) }
}

pub static SequenceCollector_i8_VTABLE: rt::Const<(rt::VTable<SequenceCollector_i8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SequenceCollector_i8_vtable {
            destroy: SequenceCollector_i8::dtor,
            delete: |p0| unsafe {
                SequenceCollector_i8::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Reset: SequenceCollector_i8::Reset,
            NewChunk: SequenceCollector_i8::NewChunk,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceCollector_i32 {
    pub base: Collector_i32,
    pub sequence_start_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceCollector_i32_vtable {
    pub destroy: unsafe fn(*mut SequenceCollector_i32),
    pub delete: unsafe fn(*mut SequenceCollector_i32),
    pub Reset: unsafe fn(*mut SequenceCollector_i32),
    pub NewChunk: unsafe fn(*mut SequenceCollector_i32, i32),
}

impl rt::Destroy for SequenceCollector_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceCollector_i32) { SequenceCollector_i32::dtor(this) }
}

pub static SequenceCollector_i32_VTABLE: rt::Const<(rt::VTable<SequenceCollector_i32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SequenceCollector_i32_vtable {
            destroy: SequenceCollector_i32::dtor,
            delete: |p0| unsafe {
                SequenceCollector_i32::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Reset: SequenceCollector_i32::Reset,
            NewChunk: SequenceCollector_i32::NewChunk,
        },
    },));

impl SequenceCollector_i8 {
    #[inline]
    pub unsafe fn new(initial_capacity: i32) -> Self {
        let mut this = Self { base: Collector_i8::new(initial_capacity), sequence_start_: Self::kNoSequence };
        this.base.vptr = &raw const SequenceCollector_i8_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SequenceCollector_i32 {
    #[inline]
    pub unsafe fn new(initial_capacity: i32) -> Self {
        let mut this = Self { base: Collector_i32::new(initial_capacity), sequence_start_: Self::kNoSequence };
        this.base.vptr = &raw const SequenceCollector_i32_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SequenceCollector_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Collector_i8::dtor(this as *mut Collector_i8); }
}

impl SequenceCollector_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Collector_i32::dtor(this as *mut Collector_i32); }
}

impl SequenceCollector_i8 {
    #[inline]
    pub unsafe fn StartSequence(this: *mut Self) { (*this).sequence_start_ = (*this).base.index_; }
}

impl SequenceCollector_i32 {
    #[inline]
    pub unsafe fn StartSequence(this: *mut Self) { (*this).sequence_start_ = (*this).base.index_; }
}

impl SequenceCollector_i8 {
    #[inline]
    pub unsafe fn EndSequence(this: *mut Self) -> Vector_i8 {
        let sequence_start = (*this).sequence_start_;
        (*this).sequence_start_ = Self::kNoSequence;
        if sequence_start == (*this).base.index_ {
            return Vector_i8::new();
        }
        Vector_i8::new_i8_18446744073709551615(UniqueArray_i8::subspan(
            &raw const (*this).base.current_chunk_,
            sequence_start as usize,
            (*this).base.index_.wrapping_sub(sequence_start) as usize,
        ))
    }
}

impl SequenceCollector_i32 {
    #[inline]
    pub unsafe fn EndSequence(this: *mut Self) -> Vector_i32 {
        let sequence_start = (*this).sequence_start_;
        (*this).sequence_start_ = Self::kNoSequence;
        if sequence_start == (*this).base.index_ {
            return Vector_i32::new();
        }
        Vector_i32::new_i32_18446744073709551615(UniqueArray_i32::subspan(
            &raw const (*this).base.current_chunk_,
            sequence_start as usize,
            (*this).base.index_.wrapping_sub(sequence_start) as usize,
        ))
    }
}

impl SequenceCollector_i8 {
    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        (*this).sequence_start_ = Self::kNoSequence;
        Collector_i8::Reset(this as *mut Collector_i8);
    }
}

impl SequenceCollector_i32 {
    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        (*this).sequence_start_ = Self::kNoSequence;
        Collector_i32::Reset(this as *mut Collector_i32);
    }
}

impl SequenceCollector_i8 {
    pub const kNoSequence: i32 = -1;
}

impl SequenceCollector_i32 {
    pub const kNoSequence: i32 = -1;
}

impl SequenceCollector_i8 {
    // Move the currently active sequence to the new chunk.
    #[inline]
    pub unsafe fn NewChunk(this: *mut Self, new_capacity: i32) {
        if (*this).sequence_start_ == Self::kNoSequence {
            // Fall back on default behavior if no sequence has been started.
            Collector_i8::NewChunk(this as *mut Collector_i8, new_capacity);
            return;
        }
        let sequence_length: i32 = (*this).base.index_.wrapping_sub((*this).sequence_start_);
        let mut new_chunk = rt::room!(UniqueArray_i8);
        UniqueArray_i8::NewForOverwrite(&raw mut new_chunk, sequence_length.wrapping_add(new_capacity) as usize);
        let _new_chunk = rt::guard(&raw mut new_chunk);
        for i in 0..sequence_length {
            *UniqueArray_i8::op_index(&raw const new_chunk, i as usize) = *UniqueArray_i8::op_index(
                &raw const (*this).base.current_chunk_,
                (*this).sequence_start_.wrapping_add(i) as usize,
            );
        }
        if (*this).sequence_start_ > 0 {
            {
                rt::temp!(t_1, Collector_i8_Chunk);
                let v_2 = t_1.p();
                UniqueArray_i8::ctor_i8(&raw mut (*v_2).data, &raw mut (*this).base.current_chunk_);
                (*v_2).length = (*this).sequence_start_;
                vector_Chunk::push_back(&raw mut (*this).base.chunks_, t_1.live());
            }
        }
        UniqueArray_i8::op_assign_i8(&raw mut (*this).base.current_chunk_, &raw mut new_chunk);
        (*this).base.index_ = sequence_length;
        (*this).sequence_start_ = 0;
    }
}

impl SequenceCollector_i32 {
    #[inline]
    pub unsafe fn NewChunk(this: *mut Self, new_capacity: i32) {
        if (*this).sequence_start_ == Self::kNoSequence {
            // Fall back on default behavior if no sequence has been started.
            Collector_i32::NewChunk(this as *mut Collector_i32, new_capacity);
            return;
        }
        let sequence_length: i32 = (*this).base.index_.wrapping_sub((*this).sequence_start_);
        let mut new_chunk = rt::room!(UniqueArray_i32);
        UniqueArray_i32::NewForOverwrite(&raw mut new_chunk, sequence_length.wrapping_add(new_capacity) as usize);
        let _new_chunk = rt::guard(&raw mut new_chunk);
        for i in 0..sequence_length {
            *UniqueArray_i32::op_index(&raw const new_chunk, i as usize) = *UniqueArray_i32::op_index(
                &raw const (*this).base.current_chunk_,
                (*this).sequence_start_.wrapping_add(i) as usize,
            );
        }
        if (*this).sequence_start_ > 0 {
            {
                rt::temp!(t_1, Collector_i32_Chunk);
                let v_2 = t_1.p();
                UniqueArray_i32::ctor_i32(&raw mut (*v_2).data, &raw mut (*this).base.current_chunk_);
                (*v_2).length = (*this).sequence_start_;
                __Cr_vector_Chunk_1a7d1::push_back(&raw mut (*this).base.chunks_, t_1.live());
            }
        }
        UniqueArray_i32::op_assign_i32(&raw mut (*this).base.current_chunk_, &raw mut new_chunk);
        (*this).base.index_ = sequence_length;
        (*this).sequence_start_ = 0;
    }
}
