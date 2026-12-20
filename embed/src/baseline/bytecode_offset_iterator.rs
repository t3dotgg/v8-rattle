// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/baseline/bytecode-offset-iterator.cc, src/baseline/bytecode-offset-iterator.h
// What libv8.so has in another form than src/baseline/bytecode_offset_iterator.rs, or alone.

use super::*;

impl BytecodeOffsetIterator {
    pub unsafe extern "C" fn update_pointers_callback_c(p0: *mut rt::c_void) { Self::update_pointers_callback(p0) }
}

impl BytecodeOffsetIterator {
    pub unsafe fn construct(
        this: *mut Self,
        mapping_table: Handle<TrustedByteArray>,
        bytecodes: Handle<BytecodeArray>,
    ) {
        (*this).mapping_table = mapping_table;
        (*this).data_start_address = PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(
            (*this).mapping_table.arrow().arrow()
                as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>,
        );
        (*this).data_length = *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
            (*this).mapping_table.arrow().arrow() as *const TrustedFixedArrayBase,
        ));
        (*this).current_index = 0;
        (*this).bytecode_handle_storage = <Tagged<BytecodeArray>>::new();
        BytecodeArrayIterator::construct(&raw mut (*this).bytecode_iterator, bytecodes, 0);
        (*this).local_heap = LocalHeap::current();
        (*this).no_gc = optional::<DisallowGarbageCollection>::new();
        LocalHeap::add_gc_epilogue_callback(
            (*this).local_heap,
            Some(Self::update_pointers_callback_c),
            this as *mut rt::c_void,
            GCCallbacksInSafepoint::ALL,
        );
        Self::initialize(this);
    }

    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).local_heap.is_null() {
            LocalHeap::remove_gc_epilogue_callback(
                (*this).local_heap,
                Some(Self::update_pointers_callback_c),
                this as *mut rt::c_void,
            );
        }
        BytecodeArrayIterator::destroy(&raw mut (*this).bytecode_iterator);
    }
}
