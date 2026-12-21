// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-array-iterator.cc, src/interpreter/bytecode-array-iterator.h
// What libv8.so has in another form than src/interpreter/bytecode_array_iterator.rs, or alone.

use super::*;

impl BytecodeArrayIterator {
    pub unsafe extern "C" fn update_pointers_callback_c(p0: *mut rt::c_void) {
        Self::update_pointers_callback(Ptr::new(p0))
    }
}

impl BytecodeArrayIterator {
    pub unsafe fn construct(&self, bytecode_array: Handle_2<BytecodeArray>, initial_offset: i32) {
        self.m().bytecode_array = bytecode_array;
        self.m().start = Ptr::new(self.bytecode_array.get_first_bytecode_address() as *mut u8);
        self.m().end = self.start.offset(self.bytecode_array.length() as isize);
        self.m().cursor = self.start;
        self.m().operand_scale = operand_scale::SINGLE;
        self.m().prefix_size = 0;
        self.m().local_heap = if !LocalHeap::current().is_null() {
            LocalHeap::current()
        } else {
            Isolate::Current().main_thread_local_heap()
        };
        self.local_heap.add_gc_epilogue_callback(
            Some(Self::update_pointers_callback_c),
            self.p().cast(),
            GCCallbacksInSafepoint::ALL,
        );
        self.update_current_bytecode();
        if initial_offset != 0 {
            self.advance_to(initial_offset);
        }
    }

    pub unsafe fn destroy(&self) {
        if !self.local_heap.is_null() {
            self.local_heap.remove_gc_epilogue_callback(Some(Self::update_pointers_callback_c), self.p().cast());
        }
    }
}
