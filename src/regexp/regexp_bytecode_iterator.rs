// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-bytecode-iterator-inl.h, src/regexp/regexp-bytecode-iterator.cc, src/regexp/regexp-bytecode-iterator.h

use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase_TrustedByteArray_4388, TrustedByteArray};
use crate::src::regexp::regexp_bytecodes::{Bytecode, Bytecodes};
use crate::src::regexp::regexp_code_generator::CodeGenerator_PreVisitBytecodes_Lambda;

impl BytecodeIterator {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn done(this: *const Self) -> bool { (*this).cursor_ >= (*this).end_ }

    #[inline]
    pub unsafe fn advance(this: *mut Self) {
        (*this).cursor_ = (*this).cursor_.offset(Self::current_size(this) as isize);
    }

    #[inline]
    pub unsafe fn current_bytecode(this: *const Self) -> Bytecode {
        Bytecodes::FromPtr((*this).cursor_ as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn current_size(this: *const Self) -> u8 { Bytecodes::Size_Bytecode(Self::current_bytecode(this)) }

    #[inline]
    pub unsafe fn current_offset(this: *const Self) -> u32 { rt::ptr_diff((*this).cursor_, (*this).start_) as u32 }

    #[inline]
    pub unsafe fn current_address(this: *const Self) -> *mut u8 { (*this).cursor_ }

    #[inline]
    pub unsafe fn reset(this: *mut Self) { (*this).cursor_ = (*this).start_; }

    /// Calls |fun| templatized by Bytecode for each bytecode in the
    /// Bytecode Array.
    #[inline]
    pub unsafe fn ForEachBytecode_Lambda(this: *mut Self, fun: *mut CodeGenerator_PreVisitBytecodes_Lambda) {
        while !Self::done(this) {
            Bytecodes::DispatchOnBytecode_Lambda_ref(Self::current_bytecode(this), fun);
            Self::advance(this);
        }
    }

    pub unsafe fn ctor(this: *mut Self, bytecode: DirectHandle<TrustedByteArray>) { Self::ctor_u32(this, bytecode, 0); }

    pub unsafe fn ctor_u32(this: *mut Self, bytecode: DirectHandle<TrustedByteArray>, offset: u32) {
        (*this).bytecode_ = bytecode;
        (*this).start_ = PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
            bytecode.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut PrimitiveArrayBase_TrustedByteArray_4388,
        );
        (*this).end_ = PrimitiveArrayBase_TrustedByteArray_4388::internal_end_d0304(
            bytecode.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut PrimitiveArrayBase_TrustedByteArray_4388,
        );
        (*this).cursor_ = (*this).start_.offset(offset as isize);
        LocalHeap::AddGCEpilogueCallback(
            Isolate::main_thread_local_heap(Isolate::Current()),
            Some(Self::UpdatePointersCallback),
            this as *mut rt::c_void,
            GCCallbacksInSafepoint::kAll,
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        LocalHeap::RemoveGCEpilogueCallback(
            Isolate::main_thread_local_heap(Isolate::Current()),
            Some(Self::UpdatePointersCallback),
            this as *mut rt::c_void,
        );
    }

    pub unsafe fn UpdatePointersCallback(iterator: *mut rt::c_void) { Self::UpdatePointers(iterator as *mut Self); }

    pub unsafe fn UpdatePointers(this: *mut Self) {
        let start = PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
            (*this).bytecode_.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut PrimitiveArrayBase_TrustedByteArray_4388,
        );
        if start != (*this).start_ {
            (*this).start_ = start;
            let end = PrimitiveArrayBase_TrustedByteArray_4388::internal_end_d0304(
                (*this).bytecode_.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut PrimitiveArrayBase_TrustedByteArray_4388,
            );
            let distance_to_end = rt::ptr_diff((*this).end_, (*this).cursor_) as usize;
            (*this).cursor_ = end.offset((distance_to_end as isize).wrapping_neg());
            (*this).end_ = end;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeIterator {
    pub bytecode_: DirectHandle<TrustedByteArray>,
    pub start_: *mut u8,
    pub end_: *mut u8,
    pub cursor_: *mut u8,
}
