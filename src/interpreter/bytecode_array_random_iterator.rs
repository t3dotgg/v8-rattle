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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIterator {
    pub base: BytecodeArrayIterator,
    pub offsets: ZoneVector<i32>,
    pub current_index: i32,
}

impl BytecodeArrayRandomIterator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeArrayIterator::destroy(this as *mut BytecodeArrayIterator); }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).current_index = (*this).current_index.wrapping_add(1);
        Self::update_offset_from_index(this);
        this
    }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        (*this).current_index = (*this).current_index.wrapping_sub(1);
        Self::update_offset_from_index(this);
        this
    }

    #[inline]
    pub unsafe fn add_assign(this: *mut Self, offset: i32) -> *mut Self {
        (*this).current_index = (*this).current_index.wrapping_add(offset);
        Self::update_offset_from_index(this);
        this
    }

    #[inline]
    pub unsafe fn sub_assign(this: *mut Self, offset: i32) -> *mut Self {
        (*this).current_index = (*this).current_index.wrapping_sub(offset);
        Self::update_offset_from_index(this);
        this
    }

    #[inline]
    pub unsafe fn current_index(this: *const Self) -> i32 { (*this).current_index }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { ZoneVector::<i32>::size(&raw const (*this).offsets) as i32 }

    #[inline]
    pub unsafe fn go_to_index(this: *mut Self, index: i32) {
        (*this).current_index = index;
        Self::update_offset_from_index(this);
    }

    #[inline]
    pub unsafe fn go_to_start(this: *mut Self) {
        (*this).current_index = 0;
        Self::update_offset_from_index(this);
    }

    #[inline]
    pub unsafe fn go_to_end(this: *mut Self) {
        (*this).current_index = Self::size(this).wrapping_sub(1);
        Self::update_offset_from_index(this);
    }
}

impl rt::Destroy for BytecodeArrayRandomIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeArrayRandomIterator) { BytecodeArrayRandomIterator::destroy(this) }
}

impl BytecodeArrayRandomIterator {
    pub unsafe fn construct(this: *mut Self, bytecode_array: Handle<BytecodeArray>, zone: *mut Zone) {
        BytecodeArrayIterator::construct(this as *mut BytecodeArrayIterator, bytecode_array, 0);
        (*this).offsets = ZoneVector::<i32>::new(zone);
        ZoneVector::<i32>::reserve(
            &raw mut (*this).offsets,
            (BytecodeArray::length(bytecode_array.arrow().arrow()) / 2) as usize,
        );
        Self::initialize(this);
    }

    pub unsafe fn initialize(this: *mut Self) {
        // Run forwards through the bytecode array to determine the offset of each
        // bytecode.
        while !BytecodeArrayIterator::done(this as *const BytecodeArrayIterator) {
            ZoneVector::<i32>::push_back_move(
                &raw mut (*this).offsets,
                &mut BytecodeArrayIterator::current_offset(this as *const BytecodeArrayIterator),
            );
            BytecodeArrayIterator::advance(this as *mut BytecodeArrayIterator);
        }
        Self::go_to_start(this);
    }

    pub unsafe fn is_valid(this: *const Self) -> bool {
        (*this).current_index >= 0
            && ((*this).current_index as usize) < ZoneVector::<i32>::size(&raw const (*this).offsets)
    }

    pub unsafe fn update_offset_from_index(this: *mut Self) {
        if Self::is_valid(this) {
            BytecodeArrayIterator::set_offset_unchecked(
                this as *mut BytecodeArrayIterator,
                *ZoneVector::<i32>::index(&raw mut (*this).offsets, (*this).current_index as usize),
            );
        }
    }
}
