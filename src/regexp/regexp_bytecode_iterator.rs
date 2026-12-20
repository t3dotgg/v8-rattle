// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-bytecode-iterator-inl.h, src/regexp/regexp-bytecode-iterator.cc, src/regexp/regexp-bytecode-iterator.h

use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase, TrustedByteArray};
use crate::src::regexp::regexp_bytecodes::{Bytecode, Bytecodes};
use crate::src::regexp::regexp_code_generator::CodeGeneratorPreVisitBytecodesClosure;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeIterator {
    pub bytecode: DirectHandle<TrustedByteArray>,
    pub start: *mut u8,
    pub end: *mut u8,
    pub cursor: *mut u8,
}

impl BytecodeIterator {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn done(this: *const Self) -> bool { (*this).cursor >= (*this).end }

    #[inline]
    pub unsafe fn advance(this: *mut Self) {
        rt::dcheck!(!Self::done(this));
        (*this).cursor = (*this).cursor.offset(Self::current_size(this) as isize);
    }

    #[inline]
    // DCHECK(!done());
    // DCHECK_LE(cursor + sizeof(uint32_t), end);
    pub unsafe fn current_bytecode(this: *const Self) -> Bytecode {
        Bytecodes::from_ptr((*this).cursor as *const rt::c_void)
    }

    #[inline]
    // DCHECK(!done());
    pub unsafe fn current_size(this: *const Self) -> u8 { Bytecodes::size(Self::current_bytecode(this)) }

    #[inline]
    pub unsafe fn current_offset(this: *const Self) -> u32 { rt::ptr_diff((*this).cursor, (*this).start) as u32 }

    #[inline]
    pub unsafe fn current_address(this: *const Self) -> *mut u8 { (*this).cursor }

    #[inline]
    pub unsafe fn reset(this: *mut Self) { (*this).cursor = (*this).start; }

    /// Calls |fun| templatized by Bytecode for each bytecode in the
    /// Bytecode Array.
    #[inline]
    pub unsafe fn for_each_bytecode(this: *mut Self, fun: *mut CodeGeneratorPreVisitBytecodesClosure) {
        while !Self::done(this) {
            Bytecodes::dispatch_on_bytecode_pre_visit_bytecodes_closure(Self::current_bytecode(this), fun);
            Self::advance(this);
        }
    }

    pub unsafe fn construct(this: *mut Self, bytecode: DirectHandle<TrustedByteArray>) {
        Self::construct_with_offset(this, bytecode, 0);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct_with_offset(this: *mut Self, bytecode: DirectHandle<TrustedByteArray>, offset: u32) {
        (*this).bytecode = bytecode;
        (*this).start =
            PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(bytecode.arrow().arrow().arrow()
                as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>);
        (*this).end =
            PrimitiveArrayBase::end(bytecode.arrow().arrow().arrow()
                as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>);
        (*this).cursor = (*this).start.offset(offset as isize);
        LocalHeap::add_gc_epilogue_callback(
            Isolate::main_thread_local_heap(Isolate::Current()),
            Some(Self::update_pointers_callback),
            this as *mut rt::c_void,
            GCCallbacksInSafepoint::ALL,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(this: *mut Self) {
        LocalHeap::remove_gc_epilogue_callback(
            Isolate::main_thread_local_heap(Isolate::Current()),
            Some(Self::update_pointers_callback),
            this as *mut rt::c_void,
        );
    }

    pub unsafe fn update_pointers_callback(iterator: *mut rt::c_void) { Self::update_pointers(iterator as *mut Self); }

    pub unsafe fn update_pointers(this: *mut Self) {
        let start = PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(
            (*this).bytecode.arrow().arrow().arrow()
                as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>,
        );
        if start != (*this).start {
            (*this).start = start;
            let end = PrimitiveArrayBase::end((*this).bytecode.arrow().arrow().arrow()
                as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>);
            let distance_to_end = rt::ptr_diff((*this).end, (*this).cursor) as usize;
            (*this).cursor = end.offset((distance_to_end as isize).wrapping_neg());
            (*this).end = end;
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/regexp/regexp_bytecode_iterator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
