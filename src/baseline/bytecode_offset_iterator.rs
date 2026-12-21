// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/baseline/bytecode-offset-iterator.cc, src/baseline/bytecode-offset-iterator.h

use crate::lib::optional::optional_3;
use crate::src::base::vlq::vlq_decode_unsigned_str;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::FUNCTION_ENTRY_BYTECODE_OFFSET;
use crate::src::handles::handles::Handle_2;
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::tagged::Tagged;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOffsetIterator {
    pub mapping_table: Handle_2<TrustedByteArray>,
    pub data_start_address: Ptr<u8>,
    pub data_length: u32,
    pub current_index: u32,
    pub current_pc_start_offset: usize,
    pub current_pc_end_offset: usize,
    pub current_bytecode_offset: i32,
    pub bytecode_handle_storage: Tagged<BytecodeArray>,
    pub bytecode_iterator: BytecodeArrayIterator,
    pub local_heap: Ptr<LocalHeap>,
    pub no_gc: optional_3<DisallowGarbageCollection>,
}

impl BytecodeOffsetIterator {
    #[inline]
    pub unsafe fn advance(&self) {
        rt::dcheck!(!self.done());
        self.m().current_pc_start_offset = self.current_pc_end_offset;
        let v = self.read_position() as usize;
        self.m().current_pc_end_offset = self.current_pc_end_offset.wrapping_add(v);
        self.m().current_bytecode_offset = self.bytecode_iterator.current_offset();
        self.bytecode_iterator.advance();
    }

    #[inline]
    pub unsafe fn advance_to_bytecode_offset(&self, bytecode_offset: i32) {
        while self.current_bytecode_offset() < bytecode_offset {
            self.advance();
        }
        rt::dcheck!(bytecode_offset == self.current_bytecode_offset());
    }

    #[inline]
    pub unsafe fn advance_to_pc_offset(&self, pc_offset: usize) {
        // The caller bounds pc_offset to instruction_size, which is rounded up to
        // METADATA_ALIGNMENT past the last table-mapped PC. Advance() only guards
        // against walking past done() under DCHECK, so check done() here in release
        // builds too -- otherwise an offset in the alignment padding over-reads the
        // table.
        while !self.done() && self.current_pc_end_offset() < pc_offset {
            self.advance();
        }
        rt::dcheck!(pc_offset > self.current_pc_start_offset());
        rt::dcheck!(pc_offset <= self.current_pc_end_offset());
    }

    /// For this iterator, done() means that it is not safe to Advance().
    /// Values are cached, so reads are always allowed.
    #[inline]
    pub unsafe fn done(&self) -> bool { self.current_index >= self.data_length }

    #[inline]
    pub unsafe fn current_pc_start_offset(&self) -> usize { self.current_pc_start_offset }

    #[inline]
    pub unsafe fn current_pc_end_offset(&self) -> usize { self.current_pc_end_offset }

    #[inline]
    pub unsafe fn current_bytecode_offset(&self) -> i32 { self.current_bytecode_offset }

    #[inline]
    pub unsafe fn update_pointers_callback(iterator: Ptr<rt::c_void>) { iterator.cast::<Self>().update_pointers(); }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn update_pointers_callback_plain(p0: *mut rt::c_void) { Self::update_pointers_callback(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn read_position(&self) -> u32 {
        vlq_decode_unsigned_str(self.data_start_address, self.current_index.p().cast())
    }
}

impl rt::Destroy for BytecodeOffsetIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeOffsetIterator) { BytecodeOffsetIterator::destroy(&*this) }
}

impl BytecodeOffsetIterator {
    #[cfg(not(feature = "libv8.so"))]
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
            Some(Self::update_pointers_callback_plain),
            self.p().cast(),
            GCCallbacksInSafepoint::ALL,
        );
        self.initialize();
    }

    /// Non-handlified version for use when no GC can happen.
    pub unsafe fn construct_tagged(&self, mapping_table: Tagged<TrustedByteArray>, bytecodes: Tagged<BytecodeArray>) {
        self.m().mapping_table = Handle_2::<TrustedByteArray>::new();
        self.m().data_start_address = mapping_table.begin();
        self.m().data_length = *Ptr::to(&mut mapping_table.ulength()).value_move();
        self.m().current_index = 0;
        self.m().bytecode_handle_storage = bytecodes;
        self.bytecode_iterator.construct(Handle_2::with_location(self.bytecode_handle_storage.p().cast()), 0);
        self.m().local_heap = Ptr::null();
        self.m().no_gc = optional_3::<DisallowGarbageCollection>::new();
        self.no_gc.emplace_2();
        self.initialize();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(&self) {
        if !self.local_heap.is_null() {
            self.local_heap.remove_gc_epilogue_callback(Some(Self::update_pointers_callback_plain), self.p().cast());
        }
        self.bytecode_iterator.destroy();
    }

    pub unsafe fn initialize(&self) {
        // Initialize values for the prologue.
        // The first recorded position is at the start of the first bytecode.
        self.m().current_pc_start_offset = 0;
        self.m().current_pc_end_offset = self.read_position() as usize;
        self.m().current_bytecode_offset = FUNCTION_ENTRY_BYTECODE_OFFSET;
    }

    pub unsafe fn update_pointers(&self) {
        rt::dcheck!(!self.mapping_table.base.is_null());
        self.m().data_start_address = self.mapping_table.begin();
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/baseline/bytecode_offset_iterator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
