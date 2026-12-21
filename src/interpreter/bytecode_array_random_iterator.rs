// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-array-random-iterator.cc, src/interpreter/bytecode-array-random-iterator.h

use crate::src::handles::handles::Handle_2;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::IntVector;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIterator {
    pub base: BytecodeArrayIterator,
    pub offsets: IntVector,
    pub current_index: i32,
}

rt::derives!(BytecodeArrayRandomIterator, base: BytecodeArrayIterator);

impl BytecodeArrayRandomIterator {
    #[inline]
    pub unsafe fn destroy(&self) { BytecodeArrayIterator::destroy(self); }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().current_index = self.current_index.wrapping_add(1);
        self.update_offset_from_index();
        self.p()
    }

    #[inline]
    pub unsafe fn dec(&self) -> Ptr<Self> {
        self.m().current_index = self.current_index.wrapping_sub(1);
        self.update_offset_from_index();
        self.p()
    }

    #[inline]
    pub unsafe fn add_assign(&self, offset: i32) -> Ptr<Self> {
        self.m().current_index = self.current_index.wrapping_add(offset);
        self.update_offset_from_index();
        self.p()
    }

    #[inline]
    pub unsafe fn sub_assign(&self, offset: i32) -> Ptr<Self> {
        self.m().current_index = self.current_index.wrapping_sub(offset);
        self.update_offset_from_index();
        self.p()
    }

    #[inline]
    pub unsafe fn current_index(&self) -> i32 { self.current_index }

    #[inline]
    pub unsafe fn size(&self) -> i32 { self.offsets.size() as i32 }

    #[inline]
    pub unsafe fn go_to_index(&self, index: i32) {
        self.m().current_index = index;
        self.update_offset_from_index();
    }

    #[inline]
    pub unsafe fn go_to_start(&self) {
        self.m().current_index = 0;
        self.update_offset_from_index();
    }

    #[inline]
    pub unsafe fn go_to_end(&self) {
        self.m().current_index = self.size().wrapping_sub(1);
        self.update_offset_from_index();
    }
}

impl rt::Destroy for BytecodeArrayRandomIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeArrayRandomIterator) { BytecodeArrayRandomIterator::destroy(&*this) }
}

impl BytecodeArrayRandomIterator {
    pub unsafe fn construct(&self, bytecode_array: Handle_2<BytecodeArray>, zone: Ptr<Zone>) {
        BytecodeArrayIterator::construct(self, bytecode_array, 0);
        self.m().offsets = IntVector::new(zone);
        self.offsets.reserve((bytecode_array.length() / 2) as usize);
        self.initialize();
    }

    pub unsafe fn initialize(&self) {
        // Run forwards through the bytecode array to determine the offset of each
        // bytecode.
        while !self.done() {
            self.offsets.push_back(Ptr::to(&mut self.current_offset()));
            self.advance();
        }
        self.go_to_start();
    }

    pub unsafe fn is_valid(&self) -> bool {
        self.current_index >= 0 && (self.current_index as usize) < self.offsets.size()
    }

    pub unsafe fn update_offset_from_index(&self) {
        if self.is_valid() {
            self.set_offset_unchecked(*self.offsets.index_mut(self.current_index as usize));
        }
    }
}
