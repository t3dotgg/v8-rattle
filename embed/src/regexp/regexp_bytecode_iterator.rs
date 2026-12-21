// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-bytecode-iterator-inl.h, src/regexp/regexp-bytecode-iterator.cc, src/regexp/regexp-bytecode-iterator.h
// What libv8.so has in another form than src/regexp/regexp_bytecode_iterator.rs, or alone.

use super::*;

impl BytecodeIterator {
    pub unsafe extern "C" fn update_pointers_callback_c(p0: *mut rt::c_void) {
        Self::update_pointers_callback(Ptr::new(p0))
    }

    pub unsafe fn construct_with_offset(&self, bytecode: DirectHandle<TrustedByteArray>, offset: u32) {
        self.m().bytecode = bytecode;
        self.m().start = bytecode.begin();
        self.m().end = bytecode.end();
        self.m().cursor = self.start.offset(offset as isize);
        Isolate::Current().main_thread_local_heap().add_gc_epilogue_callback(
            Some(Self::update_pointers_callback_c),
            self.p().cast(),
            GCCallbacksInSafepoint::ALL,
        );
    }

    pub unsafe fn destroy(&self) {
        Isolate::Current()
            .main_thread_local_heap()
            .remove_gc_epilogue_callback(Some(Self::update_pointers_callback_c), self.p().cast());
    }
}
