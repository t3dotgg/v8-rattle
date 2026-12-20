// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-array-random-iterator.cc, src/interpreter/bytecode-array-random-iterator.h

use crate::src::handles::handles::Handle;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

impl BytecodeArrayRandomIterator {
    pub unsafe fn ctor(this: *mut Self, bytecode_array: Handle<BytecodeArray>, zone: *mut Zone) {
        BytecodeArrayIterator::ctor(this as *mut BytecodeArrayIterator, bytecode_array, 0);
        (*this).offsets_ = ZoneVector::<i32>::new(zone);
        ZoneVector::<i32>::internal_reserve_usize_5e1d3(
            &raw mut (*this).offsets_,
            (BytecodeArray::length(bytecode_array.internal_op_arrow_const_e867b().op_arrow()) / 2) as usize,
        );
        Self::Initialize(this);
    }

    pub unsafe fn Initialize(this: *mut Self) {
        // Run forwards through the bytecode array to determine the offset of each
        // bytecode.
        while !BytecodeArrayIterator::done(this as *const BytecodeArrayIterator) {
            ZoneVector::<i32>::internal_push_back_T_ed28d(
                &raw mut (*this).offsets_,
                &mut BytecodeArrayIterator::current_offset(this as *const BytecodeArrayIterator),
            );
            BytecodeArrayIterator::Advance(this as *mut BytecodeArrayIterator);
        }
        Self::GoToStart(this);
    }

    pub unsafe fn IsValid(this: *const Self) -> bool {
        (*this).current_index_ >= 0
            && ((*this).current_index_ as usize) < ZoneVector::<i32>::size(&raw const (*this).offsets_)
    }

    pub unsafe fn UpdateOffsetFromIndex(this: *mut Self) {
        if Self::IsValid(this) {
            BytecodeArrayIterator::SetOffsetUnchecked(
                this as *mut BytecodeArrayIterator,
                *ZoneVector::<i32>::op_index(&raw mut (*this).offsets_, (*this).current_index_ as usize),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIterator {
    pub base: BytecodeArrayIterator,
    pub offsets_: ZoneVector<i32>,
    pub current_index_: i32,
}

impl rt::Destroy for BytecodeArrayRandomIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeArrayRandomIterator) { BytecodeArrayRandomIterator::dtor(this) }
}

impl BytecodeArrayRandomIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeArrayIterator::dtor(this as *mut BytecodeArrayIterator); }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current_index_ = (*this).current_index_.wrapping_add(1);
        Self::UpdateOffsetFromIndex(this);
        this
    }

    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).current_index_ = (*this).current_index_.wrapping_sub(1);
        Self::UpdateOffsetFromIndex(this);
        this
    }

    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, offset: i32) -> *mut Self {
        (*this).current_index_ = (*this).current_index_.wrapping_add(offset);
        Self::UpdateOffsetFromIndex(this);
        this
    }

    #[inline]
    pub unsafe fn op_sub_assign(this: *mut Self, offset: i32) -> *mut Self {
        (*this).current_index_ = (*this).current_index_.wrapping_sub(offset);
        Self::UpdateOffsetFromIndex(this);
        this
    }

    #[inline]
    pub unsafe fn current_index(this: *const Self) -> i32 { (*this).current_index_ }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { ZoneVector::<i32>::size(&raw const (*this).offsets_) as i32 }

    #[inline]
    pub unsafe fn GoToIndex(this: *mut Self, index: i32) {
        (*this).current_index_ = index;
        Self::UpdateOffsetFromIndex(this);
    }

    #[inline]
    pub unsafe fn GoToStart(this: *mut Self) {
        (*this).current_index_ = 0;
        Self::UpdateOffsetFromIndex(this);
    }

    #[inline]
    pub unsafe fn GoToEnd(this: *mut Self) {
        (*this).current_index_ = Self::size(this).wrapping_sub(1);
        Self::UpdateOffsetFromIndex(this);
    }
}
