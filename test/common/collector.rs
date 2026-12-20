// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/collector.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::{__Cr_vector_Chunk_8ef84, __Cr_vector_a38e9};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::base_Vector_02473;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::test_::common::collector::kNoSequence;

/// A class that collects values into a backing store.
/// Specialized versions of the class can allow access to the backing store
/// in different ways.
/// There is no guarantee that the backing store is contiguous (and, as a
/// consequence, no guarantees that consecutively added elements are adjacent
/// in memory). The collector may move elements unless it has guaranteed not
/// to.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Collector_vtable<T> {
    pub destroy: unsafe fn(*mut Collector<T>),
    pub delete: unsafe fn(*mut Collector<T>),
    pub Reset: unsafe fn(*mut Collector<T>),
    pub NewChunk: unsafe fn(*mut Collector<T>, i32),
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Collector<T> {
    pub vptr: *const rt::Table,
    pub chunks_: __Cr_vector_a38e9<Collector_Chunk<T>, allocator<Collector_Chunk<T>>>,
    /// Block of memory currently being written into.
    pub current_chunk_: UniqueArray<T>,
    /// Current index in current chunk.
    pub index_: i32,
    /// Total number of elements in collector.
    pub size_: i32,
    pub _of: std::marker::PhantomData<T>,
}

pub static Collector_i8_VTABLE: rt::Const<(rt::VTable<Collector_vtable<i8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Collector_vtable::<i8> {
        destroy: Collector::<i8>::internal_dtor_54dc9,
        delete: |p0| unsafe {
            Collector::<i8>::internal_dtor_54dc9(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Reset: Collector::<i8>::internal_Reset_0162d,
        NewChunk: Collector::<i8>::internal_NewChunk_i32_f835e,
        _of: std::marker::PhantomData,
    },
},));

impl Collector<i8> {
    #[inline]
    pub unsafe fn internal_new_i32_d1d3e(initial_capacity: i32) -> Self {
        let mut this = Self {
            vptr: &raw const Collector_i8_VTABLE.0.0.slots as *const rt::Table,
            chunks_: __Cr_vector_Chunk_8ef84::new(),
            current_chunk_: rt::room!(UniqueArray<i8>),
            index_: 0,
            size_: 0,
            _of: std::marker::PhantomData,
        };
        <UniqueArray<i8>>::base_NewForOverwrite_usize_e4919(&raw mut this.current_chunk_, initial_capacity as usize);
        this.index_ = 0;
        this.size_ = 0;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_54dc9(this: *mut Self) {
        (*this).vptr = &raw const Collector_i8_VTABLE.0.0.slots as *const rt::Table;
        <UniqueArray<i8>>::base_dtor_4cf7b(&raw mut (*this).current_chunk_);
        __Cr_vector_Chunk_8ef84::__Cr_dtor_de261(&raw mut (*this).chunks_);
    }

    /// Resets the collector to be empty.
    #[inline]
    pub unsafe fn internal_Reset_0162d(this: *mut Self) {
        __Cr_vector_Chunk_8ef84::__Cr_clear_fb903(&raw mut (*this).chunks_);
        (*this).index_ = 0;
        (*this).size_ = 0;
    }

    /// Before replacing the current chunk, give a subclass the option to move
    /// some of the current data into the new chunk. The function may update
    /// the current index_ value to represent data no longer in the current chunk.
    /// Returns the initial index of the new chunk (after copied data).
    #[inline]
    pub unsafe fn internal_NewChunk_i32_f835e(this: *mut Self, new_capacity: i32) {
        let mut new_chunk = rt::room!(UniqueArray<i8>);
        <UniqueArray<i8>>::base_NewForOverwrite_usize_e4919(&raw mut new_chunk, new_capacity as usize);
        let _new_chunk = rt::guard(&raw mut new_chunk);
        if (*this).index_ > 0 {
            {
                rt::temp!(t_1, Collector_Chunk<i8>);
                let v_2 = t_1.p();
                <UniqueArray<i8>>::base_ctor_T_79_06f03(&raw mut (*v_2).data, &raw mut (*this).current_chunk_);
                (*v_2).length = (*this).index_;
                __Cr_vector_Chunk_8ef84::push_back_Chunk_ref(&raw mut (*this).chunks_, t_1.live());
            }
        }
        <UniqueArray<i8>>::base_op_assign_T_85_a9415(&raw mut (*this).current_chunk_, &raw mut new_chunk);
        (*this).index_ = 0;
    }
}

impl<T: Copy> Collector<T> {
    /// Add a single element.
    #[inline]
    pub unsafe fn Add(this: *mut Self, value: T) {
        if (*this).index_ >= <UniqueArray<T>>::size(&raw const (*this).current_chunk_) as i32 {
            Self::Grow(this, 1);
        }
        *<UniqueArray<T>>::base_op_index_usize_const_9276d(
            &raw const (*this).current_chunk_,
            (*this).index_ as usize,
        ) = value;
        (*this).index_ = (*this).index_.wrapping_add(1);
        (*this).size_ = (*this).size_.wrapping_add(1);
    }

    /// Add a block of contiguous elements and return a Vector backed by the
    /// memory area.
    /// A basic Collector will keep this vector valid as long as the Collector
    /// is alive.
    #[inline]
    pub unsafe fn AddBlock_i32(this: *mut Self, size: i32, initial_value: T) -> base_Vector_02473<T> {
        if size > (<UniqueArray<T>>::size(&raw const (*this).current_chunk_) as i32).wrapping_sub((*this).index_) {
            Self::Grow(this, size);
        }
        let position = <UniqueArray<T>>::begin(&raw const (*this).current_chunk_).offset((*this).index_ as isize);
        (*this).index_ = (*this).index_.wrapping_add(size);
        (*this).size_ = (*this).size_.wrapping_add(size);
        for i in 0..size {
            *position.offset(i as isize) = initial_value;
        }
        base_Vector_02473::<T>::new_T_usize(position, size as usize)
    }

    /// Write the contents of the collector into the provided vector.
    #[inline]
    pub unsafe fn WriteTo(this: *mut Self, destination: base_Vector_02473<T>) {
        let mut position: i32 = 0;
        for chunk in rt::each(
            __Cr_vector_a38e9::<Collector_Chunk<T>, allocator<Collector_Chunk<T>>>::begin(&raw mut (*this).chunks_)
                .__i_,
            __Cr_vector_a38e9::<Collector_Chunk<T>, allocator<Collector_Chunk<T>>>::end(&raw mut (*this).chunks_).__i_,
        ) {
            let mut j: i32 = 0;
            while j < (*chunk).length {
                *destination.op_index(position as usize) =
                    *<UniqueArray<T>>::base_op_index_usize_const_9276d(&raw const (*chunk).data, j as usize);
                position = position.wrapping_add(1);
                j = j.wrapping_add(1);
            }
        }
        let mut i: i32 = 0;
        while i < (*this).index_ {
            *destination.op_index(position as usize) =
                *<UniqueArray<T>>::base_op_index_usize_const_9276d(&raw const (*this).current_chunk_, i as usize);
            position = position.wrapping_add(1);
            i = i.wrapping_add(1);
        }
    }

    /// Creates a new current chunk, and stores the old chunk in the chunks_ list.
    #[inline]
    pub unsafe fn Grow(this: *mut Self, min_capacity: i32) {
        let current_length = <UniqueArray<T>>::size(&raw const (*this).current_chunk_) as i32;
        let mut new_capacity: i32;
        if current_length < kMinCapacity {
            // The collector started out as empty.
            new_capacity = min_capacity.wrapping_mul(2);
            if new_capacity < kMinCapacity {
                new_capacity = kMinCapacity;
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
        ((**(this as *const *const Collector_vtable<T>)).NewChunk)(this, new_capacity);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Collector_Chunk<T> {
    pub data: UniqueArray<T>,
    pub length: i32,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> rt::Destroy for Collector_Chunk<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Collector_Chunk<T>) { Collector_Chunk::<T>::dtor(this) }
}

impl<T: Copy> Collector_Chunk<T> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        <UniqueArray<T>>::base_ctor_T_79_06f03(&raw mut (*this).data, &raw mut (*p1).data);
        (*this).length = (*p1).length;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <UniqueArray<T>>::base_dtor_4cf7b(&raw mut (*this).data); }
}

pub const kMinCapacity: i32 = 16;

/// A collector that allows sequences of values to be guaranteed to
/// stay consecutive.
/// If the backing store grows while a sequence is active, the current
/// sequence might be moved, but after the sequence is ended, it will
/// not move again.
/// NOTICE: Blocks allocated using Collector::AddBlock(int) can move
/// as well, if inside an active sequence where another element is added.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceCollector<T> {
    pub base: Collector<T>,
    pub sequence_start_: i32,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceCollector_vtable<T> {
    pub destroy: unsafe fn(*mut SequenceCollector<T>),
    pub delete: unsafe fn(*mut SequenceCollector<T>),
    pub Reset: unsafe fn(*mut SequenceCollector<T>),
    pub NewChunk: unsafe fn(*mut SequenceCollector<T>, i32),
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> SequenceCollector<T> {
    #[inline]
    pub unsafe fn StartSequence(this: *mut Self) { (*this).sequence_start_ = (*this).base.index_; }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn EndSequence(this: *mut Self) -> base_Vector_02473<T> {
        let sequence_start = (*this).sequence_start_;
        (*this).sequence_start_ = kNoSequence;
        if sequence_start == (*this).base.index_ {
            return base_Vector_02473::<T>::new();
        }
        base_Vector_02473::<T>::new_T_59(<UniqueArray<T>>::base_subspan_usize_usize_const_a4915(
            &raw const (*this).base.current_chunk_,
            sequence_start as usize,
            (*this).base.index_.wrapping_sub(sequence_start) as usize,
        ))
    }
}
