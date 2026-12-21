// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-bytecode-iterator-inl.h, src/regexp/regexp-bytecode-iterator.cc, src/regexp/regexp-bytecode-iterator.h

use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::regexp::regexp_bytecodes::{Bytecode, Bytecodes};
use crate::src::regexp::regexp_code_generator::CodeGeneratorPreVisitBytecodesClosure_2;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeIterator {
    pub bytecode: DirectHandle<TrustedByteArray>,
    pub start: Ptr<u8>,
    pub end: Ptr<u8>,
    pub cursor: Ptr<u8>,
}

impl BytecodeIterator {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn update_pointers_callback_plain(p0: *mut rt::c_void) { Self::update_pointers_callback(Ptr::new(p0)) }

    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn done(&self) -> bool { self.cursor >= self.end }

    #[inline]
    pub unsafe fn advance(&self) {
        rt::dcheck!(!self.done());
        self.m().cursor = self.cursor.offset(self.current_size() as isize);
    }

    #[inline]
    // DCHECK(!done());
    // DCHECK_LE(cursor + sizeof(uint32_t), end);
    pub unsafe fn current_bytecode(&self) -> Bytecode { Bytecodes::from_ptr(self.cursor.cast()) }

    #[inline]
    // DCHECK(!done());
    pub unsafe fn current_size(&self) -> u8 { Bytecodes::size(self.current_bytecode()) }

    #[inline]
    pub unsafe fn current_offset(&self) -> u32 { rt::ptr_diff(self.cursor, self.start) as u32 }

    #[inline]
    pub unsafe fn current_address(&self) -> Ptr<u8> { self.cursor }

    #[inline]
    pub unsafe fn reset(&self) { self.m().cursor = self.start; }

    /// Calls |fun| templatized by Bytecode for each bytecode in the
    /// Bytecode Array.
    #[inline]
    pub unsafe fn for_each_bytecode(&self, fun: Ptr<CodeGeneratorPreVisitBytecodesClosure_2>) {
        while !self.done() {
            Bytecodes::dispatch_on_bytecode_pre_visit_bytecodes_closure(self.current_bytecode(), fun);
            self.advance();
        }
    }

    pub unsafe fn construct(&self, bytecode: DirectHandle<TrustedByteArray>) {
        self.construct_with_offset(bytecode, 0);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct_with_offset(&self, bytecode: DirectHandle<TrustedByteArray>, offset: u32) {
        self.m().bytecode = bytecode;
        self.m().start = bytecode.begin();
        self.m().end = bytecode.end();
        self.m().cursor = self.start.offset(offset as isize);
        Isolate::Current().main_thread_local_heap().add_gc_epilogue_callback(
            Some(Self::update_pointers_callback_plain),
            self.p().cast(),
            GCCallbacksInSafepoint::ALL,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(&self) {
        Isolate::Current()
            .main_thread_local_heap()
            .remove_gc_epilogue_callback(Some(Self::update_pointers_callback_plain), self.p().cast());
    }

    pub unsafe fn update_pointers_callback(iterator: Ptr<rt::c_void>) { iterator.cast::<Self>().update_pointers(); }

    pub unsafe fn update_pointers(&self) {
        let start = self.bytecode.begin();
        if start != self.start {
            self.m().start = start;
            let end = self.bytecode.end();
            let distance_to_end = rt::ptr_diff(self.end, self.cursor) as usize;
            self.m().cursor = end.offset((distance_to_end as isize).wrapping_neg());
            self.m().end = end;
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/regexp/regexp_bytecode_iterator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
