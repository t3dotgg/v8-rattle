// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/collector.h

use crate::lib::__vector::vector::{__Cr_vector_Chunk_1a7d1, __Cr_vector_Chunk_8ef84};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::test_::common::collector::{
    Collector, Collector_Chunk, Collector_vtable, SequenceCollector, SequenceCollector_vtable,
};

/// A class that collects values into a backing store.
/// Specialized versions of the class can allow access to the backing store
/// in different ways.
/// There is no guarantee that the backing store is contiguous (and, as a
/// consequence, no guarantees that consecutively added elements are adjacent
/// in memory). The collector may move elements unless it has guaranteed not
/// to.
impl rt::Destroy for Collector<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Collector<i32>) { Collector::<i32>::internal_dtor_4f1d1(this) }
}

pub static Collector_i32_VTABLE: rt::Const<(rt::VTable<Collector_vtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Collector_vtable::<i32> {
        destroy: Collector::<i32>::internal_dtor_4f1d1,
        delete: |p0| unsafe {
            Collector::<i32>::internal_dtor_4f1d1(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Reset: Collector::<i32>::internal_Reset_7381a,
        NewChunk: Collector::<i32>::internal_NewChunk_i32_3a978,
    },
},));

impl Collector<i32> {
    #[inline]
    pub unsafe fn internal_new_i32_374e8(initial_capacity: i32) -> Self {
        let mut this = Self {
            vptr: &raw const Collector_i32_VTABLE.0.0.slots as *const rt::Table,
            chunks_: __Cr_vector_Chunk_1a7d1::new(),
            current_chunk_: rt::room!(UniqueArray<i32, *mut i32>),
            index_: 0,
            size_: 0,
        };
        UniqueArray::<i32, *mut i32>::base_NewForOverwrite_usize_e4919(
            &raw mut this.current_chunk_,
            initial_capacity as usize,
        );
        this.index_ = 0;
        this.size_ = 0;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_4f1d1(this: *mut Self) {
        (*this).vptr = &raw const Collector_i32_VTABLE.0.0.slots as *const rt::Table;
        UniqueArray::<i32, *mut i32>::base_dtor_4cf7b(&raw mut (*this).current_chunk_);
        __Cr_vector_Chunk_1a7d1::__Cr_dtor_de261(&raw mut (*this).chunks_);
    }

    /// Allocate a single contiguous vector, copy all the collected
    /// elements to the vector, and return it.
    #[inline]
    pub unsafe fn ToVector(ret: *mut UniqueArray<i32, *mut i32>, this: *mut Self) {
        UniqueArray::<i32, *mut i32>::base_NewForOverwrite_usize_e4919(ret, (*this).size_ as usize);
        let _new_store = rt::guard(ret);
        Self::WriteTo(
            this,
            base_Vector_02473::<i32>::new_T_59(UniqueArray::<i32, *mut i32>::base_as_span_const_05b4d(ret)),
        );
        core::mem::forget(_new_store);
    }

    /// Resets the collector to be empty.
    #[inline]
    pub unsafe fn internal_Reset_7381a(this: *mut Self) {
        __Cr_vector_Chunk_1a7d1::__Cr_clear_fb903(&raw mut (*this).chunks_);
        (*this).index_ = 0;
        (*this).size_ = 0;
    }

    /// Before replacing the current chunk, give a subclass the option to move
    /// some of the current data into the new chunk. The function may update
    /// the current index_ value to represent data no longer in the current chunk.
    /// Returns the initial index of the new chunk (after copied data).
    #[inline]
    pub unsafe fn internal_NewChunk_i32_3a978(this: *mut Self, new_capacity: i32) {
        let mut new_chunk = rt::room!(UniqueArray<i32, *mut i32>);
        UniqueArray::<i32, *mut i32>::base_NewForOverwrite_usize_e4919(&raw mut new_chunk, new_capacity as usize);
        let _new_chunk = rt::guard(&raw mut new_chunk);
        if (*this).index_ > 0 {
            {
                rt::temp!(t_1, Collector_Chunk<i32>);
                let v_2 = t_1.p();
                UniqueArray::<i32, *mut i32>::base_ctor_T_79_06f03(
                    &raw mut (*v_2).data,
                    &raw mut (*this).current_chunk_,
                );
                (*v_2).length = (*this).index_;
                __Cr_vector_Chunk_1a7d1::push_back_Chunk_ref(&raw mut (*this).chunks_, t_1.live());
            }
        }
        UniqueArray::<i32, *mut i32>::base_op_assign_T_85_a9415(&raw mut (*this).current_chunk_, &raw mut new_chunk);
        (*this).index_ = 0;
    }
}

impl Collector<i8> {
    /// Add a contiguous block of elements and return a vector backed
    /// by the added block.
    /// A basic Collector will keep this vector valid as long as the Collector
    /// is alive.
    #[inline]
    pub unsafe fn AddBlock(this: *mut Self, source: base_Vector_d161b<i8>) -> base_Vector_02473<i8> {
        if source.length()
            > (UniqueArray::<i8, *mut i8>::size(&raw const (*this).current_chunk_) as i32).wrapping_sub((*this).index_)
        {
            Self::Grow(this, source.length());
        }
        let position =
            UniqueArray::<i8, *mut i8>::begin(&raw const (*this).current_chunk_).offset((*this).index_ as isize);
        (*this).index_ = (*this).index_.wrapping_add(source.length());
        (*this).size_ = (*this).size_.wrapping_add(source.length());
        let mut i: i32 = 0;
        while i < source.length() {
            *position.offset(i as isize) = *source.op_index(i as usize);
            i = i.wrapping_add(1);
        }
        base_Vector_02473::<i8>::new_T_usize(position, source.length() as usize)
    }
}

/// A collector that allows sequences of values to be guaranteed to
/// stay consecutive.
/// If the backing store grows while a sequence is active, the current
/// sequence might be moved, but after the sequence is ended, it will
/// not move again.
/// NOTICE: Blocks allocated using Collector::AddBlock(int) can move
/// as well, if inside an active sequence where another element is added.
impl rt::Destroy for SequenceCollector<i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceCollector<i8>) { SequenceCollector::<i8>::internal_dtor_9f342(this) }
}

pub static SequenceCollector_i8_VTABLE: rt::Const<(rt::VTable<SequenceCollector_vtable<i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SequenceCollector_vtable::<i8> {
            destroy: SequenceCollector::<i8>::internal_dtor_9f342,
            delete: |p0| unsafe {
                SequenceCollector::<i8>::internal_dtor_9f342(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Reset: SequenceCollector::<i8>::internal_Reset_5e007,
            NewChunk: SequenceCollector::<i8>::internal_NewChunk_i32_771b6,
        },
    },));

impl rt::Destroy for SequenceCollector<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceCollector<i32>) { SequenceCollector::<i32>::internal_dtor_cf682(this) }
}

pub static SequenceCollector_i32_VTABLE: rt::Const<(rt::VTable<SequenceCollector_vtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SequenceCollector_vtable::<i32> {
            destroy: SequenceCollector::<i32>::internal_dtor_cf682,
            delete: |p0| unsafe {
                SequenceCollector::<i32>::internal_dtor_cf682(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Reset: SequenceCollector::<i32>::internal_Reset_ad130,
            NewChunk: SequenceCollector::<i32>::internal_NewChunk_i32_2402c,
        },
    },));

impl SequenceCollector<i8> {
    #[inline]
    pub unsafe fn internal_new_i32_e0720(initial_capacity: i32) -> Self {
        let mut this =
            Self { base: Collector::<i8>::internal_new_i32_d1d3e(initial_capacity), sequence_start_: kNoSequence };
        this.base.vptr = &raw const SequenceCollector_i8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_9f342(this: *mut Self) {
        Collector::<i8>::internal_dtor_54dc9(this as *mut Collector<i8>);
    }

    #[inline]
    pub unsafe fn internal_Reset_5e007(this: *mut Self) {
        (*this).sequence_start_ = kNoSequence;
        Collector::<i8>::internal_Reset_0162d(this as *mut Collector<i8>);
    }

    /// Move the currently active sequence to the new chunk.
    #[inline]
    pub unsafe fn internal_NewChunk_i32_771b6(this: *mut Self, new_capacity: i32) {
        if (*this).sequence_start_ == kNoSequence {
            // Fall back on default behavior if no sequence has been started.
            Collector::<i8>::internal_NewChunk_i32_f835e(this as *mut Collector<i8>, new_capacity);
            return;
        }
        let sequence_length = (*this).base.index_.wrapping_sub((*this).sequence_start_);
        let mut new_chunk = rt::room!(UniqueArray<i8, *mut i8>);
        UniqueArray::<i8, *mut i8>::base_NewForOverwrite_usize_e4919(
            &raw mut new_chunk,
            sequence_length.wrapping_add(new_capacity) as usize,
        );
        let _new_chunk = rt::guard(&raw mut new_chunk);
        for i in 0..sequence_length {
            *UniqueArray::<i8, *mut i8>::base_op_index_usize_const_9276d(&raw const new_chunk, i as usize) =
                *UniqueArray::<i8, *mut i8>::base_op_index_usize_const_9276d(
                    &raw const (*this).base.current_chunk_,
                    (*this).sequence_start_.wrapping_add(i) as usize,
                );
        }
        if (*this).sequence_start_ > 0 {
            {
                rt::temp!(t_1, Collector_Chunk<i8>);
                let v_2 = t_1.p();
                UniqueArray::<i8, *mut i8>::base_ctor_T_79_06f03(
                    &raw mut (*v_2).data,
                    &raw mut (*this).base.current_chunk_,
                );
                (*v_2).length = (*this).sequence_start_;
                __Cr_vector_Chunk_8ef84::push_back_Chunk_ref(&raw mut (*this).base.chunks_, t_1.live());
            }
        }
        UniqueArray::<i8, *mut i8>::base_op_assign_T_85_a9415(&raw mut (*this).base.current_chunk_, &raw mut new_chunk);
        (*this).base.index_ = sequence_length;
        (*this).sequence_start_ = 0;
    }
}

impl SequenceCollector<i32> {
    #[inline]
    pub unsafe fn internal_new_i32_6eeca(initial_capacity: i32) -> Self {
        let mut this =
            Self { base: Collector::<i32>::internal_new_i32_374e8(initial_capacity), sequence_start_: kNoSequence };
        this.base.vptr = &raw const SequenceCollector_i32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_cf682(this: *mut Self) {
        Collector::<i32>::internal_dtor_4f1d1(this as *mut Collector<i32>);
    }

    #[inline]
    pub unsafe fn internal_Reset_ad130(this: *mut Self) {
        (*this).sequence_start_ = kNoSequence;
        Collector::<i32>::internal_Reset_7381a(this as *mut Collector<i32>);
    }

    #[inline]
    pub unsafe fn internal_NewChunk_i32_2402c(this: *mut Self, new_capacity: i32) {
        if (*this).sequence_start_ == kNoSequence {
            // Fall back on default behavior if no sequence has been started.
            Collector::<i32>::internal_NewChunk_i32_3a978(this as *mut Collector<i32>, new_capacity);
            return;
        }
        let sequence_length = (*this).base.index_.wrapping_sub((*this).sequence_start_);
        let mut new_chunk = rt::room!(UniqueArray<i32, *mut i32>);
        UniqueArray::<i32, *mut i32>::base_NewForOverwrite_usize_e4919(
            &raw mut new_chunk,
            sequence_length.wrapping_add(new_capacity) as usize,
        );
        let _new_chunk = rt::guard(&raw mut new_chunk);
        for i in 0..sequence_length {
            *UniqueArray::<i32, *mut i32>::base_op_index_usize_const_9276d(&raw const new_chunk, i as usize) =
                *UniqueArray::<i32, *mut i32>::base_op_index_usize_const_9276d(
                    &raw const (*this).base.current_chunk_,
                    (*this).sequence_start_.wrapping_add(i) as usize,
                );
        }
        if (*this).sequence_start_ > 0 {
            {
                rt::temp!(t_1, Collector_Chunk<i32>);
                let v_2 = t_1.p();
                UniqueArray::<i32, *mut i32>::base_ctor_T_79_06f03(
                    &raw mut (*v_2).data,
                    &raw mut (*this).base.current_chunk_,
                );
                (*v_2).length = (*this).sequence_start_;
                __Cr_vector_Chunk_1a7d1::push_back_Chunk_ref(&raw mut (*this).base.chunks_, t_1.live());
            }
        }
        UniqueArray::<i32, *mut i32>::base_op_assign_T_85_a9415(
            &raw mut (*this).base.current_chunk_,
            &raw mut new_chunk,
        );
        (*this).base.index_ = sequence_length;
        (*this).sequence_start_ = 0;
    }
}

pub const kNoSequence: i32 = -1;
