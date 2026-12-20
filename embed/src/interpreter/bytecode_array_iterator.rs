// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-array-iterator.cc, src/interpreter/bytecode-array-iterator.h
// What libv8.so has in another form than src/interpreter/bytecode_array_iterator.rs, or alone.

use super::*;

impl BytecodeArrayIterator {
    pub unsafe extern "C" fn update_pointers_callback_c(p0: *mut rt::c_void) { Self::update_pointers_callback(p0) }
}

impl BytecodeArrayIterator {
    pub unsafe fn construct(this: *mut Self, bytecode_array: Handle<BytecodeArray>, initial_offset: i32) {
        (*this).bytecode_array = bytecode_array;
        (*this).start = BytecodeArray::get_first_bytecode_address((*this).bytecode_array.arrow().arrow()) as *mut u8;
        (*this).end = (*this).start.offset(BytecodeArray::length((*this).bytecode_array.arrow().arrow()) as isize);
        (*this).cursor = (*this).start;
        (*this).operand_scale = operand_scale::SINGLE;
        (*this).prefix_size = 0;
        (*this).local_heap = if !LocalHeap::current().is_null() {
            LocalHeap::current()
        } else {
            Isolate::main_thread_local_heap(Isolate::Current())
        };
        LocalHeap::add_gc_epilogue_callback(
            (*this).local_heap,
            Some(Self::update_pointers_callback_c),
            this as *mut rt::c_void,
            GCCallbacksInSafepoint::ALL,
        );
        Self::update_current_bytecode(this);
        if initial_offset != 0 {
            Self::advance_to(this, initial_offset);
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).local_heap.is_null() {
            LocalHeap::remove_gc_epilogue_callback(
                (*this).local_heap,
                Some(Self::update_pointers_callback_c),
                this as *mut rt::c_void,
            );
        }
    }
}
