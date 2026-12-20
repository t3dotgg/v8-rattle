// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-bytecode-iterator-inl.h, src/regexp/regexp-bytecode-iterator.cc, src/regexp/regexp-bytecode-iterator.h
// What libv8.so has in another form than src/regexp/regexp_bytecode_iterator.rs, or alone.

use super::*;

impl BytecodeIterator {
    pub unsafe extern "C" fn update_pointers_callback_c(p0: *mut rt::c_void) { Self::update_pointers_callback(p0) }

    pub unsafe fn construct_with_offset(this: *mut Self, bytecode: DirectHandle<TrustedByteArray>, offset: u32) {
        (*this).bytecode = bytecode;
        (*this).start =
            PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(bytecode.arrow().arrow().arrow()
                as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>);
        (*this).end =
            PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::end(bytecode.arrow().arrow().arrow()
                as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>);
        (*this).cursor = (*this).start.offset(offset as isize);
        LocalHeap::add_gc_epilogue_callback(
            Isolate::main_thread_local_heap(Isolate::Current()),
            Some(Self::update_pointers_callback_c),
            this as *mut rt::c_void,
            GCCallbacksInSafepoint::ALL,
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        LocalHeap::remove_gc_epilogue_callback(
            Isolate::main_thread_local_heap(Isolate::Current()),
            Some(Self::update_pointers_callback_c),
            this as *mut rt::c_void,
        );
    }
}
