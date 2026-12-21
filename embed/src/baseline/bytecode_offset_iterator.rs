// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/baseline/bytecode-offset-iterator.cc, src/baseline/bytecode-offset-iterator.h
// What libv8.so has in another form than src/baseline/bytecode_offset_iterator.rs, or alone.

use super::*;

impl BytecodeOffsetIterator {
    pub unsafe extern "C" fn update_pointers_callback_c(p0: *mut rt::c_void) {
        Self::update_pointers_callback(Ptr::new(p0))
    }
}

impl BytecodeOffsetIterator {
    pub unsafe fn construct(&self, mapping_table: Handle_2<TrustedByteArray>, bytecodes: Handle_2<BytecodeArray>) {
        self.m().mapping_table = mapping_table;
        self.m().data_start_address = self.mapping_table.begin();
        self.m().data_length = *Ptr::to(&mut self.mapping_table.ulength()).value_move();
        self.m().current_index = 0;
        self.m().bytecode_handle_storage = <Tagged<BytecodeArray>>::new();
        self.bytecode_iterator.construct(bytecodes, 0);
        self.m().local_heap = LocalHeap::current();
        self.m().no_gc = optional_3::<DisallowGarbageCollection>::new();
        self.local_heap.add_gc_epilogue_callback(
            Some(Self::update_pointers_callback_c),
            self.p().cast(),
            GCCallbacksInSafepoint::ALL,
        );
        self.initialize();
    }

    pub unsafe fn destroy(&self) {
        if !self.local_heap.is_null() {
            self.local_heap.remove_gc_epilogue_callback(Some(Self::update_pointers_callback_c), self.p().cast());
        }
        self.bytecode_iterator.destroy();
    }
}
