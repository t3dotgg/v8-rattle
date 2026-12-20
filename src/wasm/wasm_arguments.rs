// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-arguments.h

use crate::lib::__vector::vector::vector_JsType;
use crate::src::base::memory::{base_ReadUnalignedValue_usize_28_77a81, base_WriteUnalignedValue_usize_T_53_e5471};
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::kSystemPointerSize;
use crate::src::wasm::value_type::{CanonicalSig, CanonicalValueType};

/// Helper class for {Push}ing Wasm value arguments onto the stack in the format
/// that the CWasmEntryStub expects, as well as for {Pop}ping return values.
/// {Reset} must be called if a packer instance used for pushing is then
/// reused for popping: it resets the internal pointer to the beginning of
/// the stack region.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmArgumentsPacker {
    pub on_stack_buffer_: [u8; CWasmArgumentsPacker::kMaxOnStackBuffer],
    pub heap_buffer_: vector_JsType,
    pub buffer_: *mut u8,
    pub offset_: usize,
}

impl rt::Destroy for CWasmArgumentsPacker {
    #[inline(always)]
    unsafe fn destroy(this: *mut CWasmArgumentsPacker) { CWasmArgumentsPacker::dtor(this) }
}

impl CWasmArgumentsPacker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_JsType::__Cr_dtor_6810b(&raw mut (*this).heap_buffer_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, buffer_size: usize) {
        vector_JsType::__Cr_ctor_usize_4b223(
            &raw mut (*this).heap_buffer_,
            if buffer_size <= Self::kMaxOnStackBuffer { 0 } else { buffer_size },
        );
        (*this).buffer_ = if buffer_size <= Self::kMaxOnStackBuffer {
            &raw mut (*this).on_stack_buffer_ as *mut u8
        } else {
            vector_JsType::data(&raw mut (*this).heap_buffer_)
        };
        (*this).offset_ = 0;
    }

    #[inline]
    pub unsafe fn argv(this: *const Self) -> usize { (*this).buffer_ as usize }

    #[inline]
    pub unsafe fn Reset(this: *mut Self) { (*this).offset_ = 0; }

    #[inline]
    pub unsafe fn Push<T: Copy>(this: *mut Self, val: T) {
        let address = (*this).buffer_.add((*this).offset_) as usize;
        (*this).offset_ = (*this).offset_.wrapping_add(size_of::<T>());
        base_WriteUnalignedValue_usize_T_53_e5471::<T>(address, val);
    }

    #[inline]
    pub unsafe fn Pop<T: Copy>(this: *mut Self) -> T {
        let address = (*this).buffer_.add((*this).offset_) as usize;
        (*this).offset_ = (*this).offset_.wrapping_add(size_of::<T>());
        base_ReadUnalignedValue_usize_28_77a81::<T>(address)
    }

    #[inline]
    pub unsafe fn TotalSize(sig: *const CanonicalSig) -> i32 {
        let mut return_size: i32 = 0;
        let range_1 = Signature::<CanonicalValueType>::returns(sig as *const Signature<CanonicalValueType>);
        for t in rt::values(range_1.begin(), range_1.end()) {
            return_size = return_size.wrapping_add(t.base.value_kind_full_size());
        }
        let mut param_size: i32 = 0;
        let range_2 = Signature::<CanonicalValueType>::parameters(sig as *const Signature<CanonicalValueType>);
        for t in rt::values(range_2.begin(), range_2.end()) {
            param_size = param_size.wrapping_add(t.base.value_kind_full_size());
        }
        return_size.max(param_size)
    }

    pub const kMaxOnStackBuffer: usize = (10 * kSystemPointerSize) as usize;
}
