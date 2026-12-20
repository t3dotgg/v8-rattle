// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-arguments.h

use crate::src::base::memory::{
    ReadUnalignedValue_f32, ReadUnalignedValue_f64, ReadUnalignedValue_i32, ReadUnalignedValue_isize,
    ReadUnalignedValue_usize, WriteUnalignedValue_f32, WriteUnalignedValue_f64, WriteUnalignedValue_i32,
    WriteUnalignedValue_isize, WriteUnalignedValue_usize,
};
use crate::src::codegen::signature::Signature_CanonicalValueType;
use crate::src::common::globals::kSystemPointerSize;
use crate::src::copies::lib::__vector::vector::vector_u8;
use crate::src::wasm::value_type::CanonicalSig;

// Helper class for {Push}ing Wasm value arguments onto the stack in the format
// that the CWasmEntryStub expects, as well as for {Pop}ping return values.
// {Reset} must be called if a packer instance used for pushing is then
// reused for popping: it resets the internal pointer to the beginning of
// the stack region.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmArgumentsPacker {
    pub on_stack_buffer_: [u8; 80],
    pub heap_buffer_: vector_u8,
    pub buffer_: *mut u8,
    pub offset_: usize,
}

impl rt::Destroy for CWasmArgumentsPacker {
    #[inline(always)]
    unsafe fn destroy(this: *mut CWasmArgumentsPacker) { CWasmArgumentsPacker::dtor(this) }
}

impl CWasmArgumentsPacker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_u8::dtor(&raw mut (*this).heap_buffer_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, buffer_size: usize) {
        vector_u8::ctor(
            &raw mut (*this).heap_buffer_,
            if buffer_size <= Self::kMaxOnStackBuffer { 0 } else { buffer_size },
        );
        (*this).buffer_ = if buffer_size <= Self::kMaxOnStackBuffer {
            &raw mut (*this).on_stack_buffer_ as *mut u8
        } else {
            vector_u8::data(&raw mut (*this).heap_buffer_)
        };
        (*this).offset_ = 0;
    }

    #[inline]
    pub unsafe fn argv(this: *const Self) -> usize { (*this).buffer_ as usize }

    #[inline]
    pub unsafe fn Reset(this: *mut Self) { (*this).offset_ = 0; }

    #[inline]
    pub unsafe fn Push_f64(this: *mut Self, val: f64) {
        let address = (*this).buffer_.add((*this).offset_) as usize;
        (*this).offset_ = (*this).offset_.wrapping_add(size_of::<f64>());
        WriteUnalignedValue_f64(address, val);
    }

    #[inline]
    pub unsafe fn Push_f32(this: *mut Self, val: f32) {
        let address = (*this).buffer_.add((*this).offset_) as usize;
        (*this).offset_ = (*this).offset_.wrapping_add(size_of::<f32>());
        WriteUnalignedValue_f32(address, val);
    }

    #[inline]
    pub unsafe fn Push_i32(this: *mut Self, val: i32) {
        let address = (*this).buffer_.add((*this).offset_) as usize;
        (*this).offset_ = (*this).offset_.wrapping_add(size_of::<i32>());
        WriteUnalignedValue_i32(address, val);
    }

    #[inline]
    pub unsafe fn Push_isize(this: *mut Self, val: isize) {
        let address = (*this).buffer_.add((*this).offset_) as usize;
        (*this).offset_ = (*this).offset_.wrapping_add(size_of::<isize>());
        WriteUnalignedValue_isize(address, val);
    }

    #[inline]
    pub unsafe fn Push_usize(this: *mut Self, val: usize) {
        let address = (*this).buffer_.add((*this).offset_) as usize;
        (*this).offset_ = (*this).offset_.wrapping_add(size_of::<usize>());
        WriteUnalignedValue_usize(address, val);
    }

    #[inline]
    pub unsafe fn Pop_f64(this: *mut Self) -> f64 {
        let address = (*this).buffer_.add((*this).offset_) as usize;
        (*this).offset_ = (*this).offset_.wrapping_add(size_of::<f64>());
        ReadUnalignedValue_f64(address)
    }

    #[inline]
    pub unsafe fn Pop_f32(this: *mut Self) -> f32 {
        let address = (*this).buffer_.add((*this).offset_) as usize;
        (*this).offset_ = (*this).offset_.wrapping_add(size_of::<f32>());
        ReadUnalignedValue_f32(address)
    }

    #[inline]
    pub unsafe fn Pop_i32(this: *mut Self) -> i32 {
        let address = (*this).buffer_.add((*this).offset_) as usize;
        (*this).offset_ = (*this).offset_.wrapping_add(size_of::<i32>());
        ReadUnalignedValue_i32(address)
    }

    #[inline]
    pub unsafe fn Pop_isize(this: *mut Self) -> isize {
        let address = (*this).buffer_.add((*this).offset_) as usize;
        (*this).offset_ = (*this).offset_.wrapping_add(size_of::<isize>());
        ReadUnalignedValue_isize(address)
    }

    #[inline]
    pub unsafe fn Pop_usize(this: *mut Self) -> usize {
        let address = (*this).buffer_.add((*this).offset_) as usize;
        (*this).offset_ = (*this).offset_.wrapping_add(size_of::<usize>());
        ReadUnalignedValue_usize(address)
    }

    #[inline]
    pub unsafe fn TotalSize(sig: *const CanonicalSig) -> i32 {
        let mut return_size: i32 = 0;
        let range_1 = Signature_CanonicalValueType::returns(sig as *const Signature_CanonicalValueType);
        for t in rt::values(range_1.begin(), range_1.end()) {
            return_size = return_size.wrapping_add(t.base.value_kind_full_size());
        }
        let mut param_size: i32 = 0;
        let range_2 = Signature_CanonicalValueType::parameters(sig as *const Signature_CanonicalValueType);
        for t in rt::values(range_2.begin(), range_2.end()) {
            param_size = param_size.wrapping_add(t.base.value_kind_full_size());
        }
        return_size.max(param_size)
    }

    pub const kMaxOnStackBuffer: usize = (10 * kSystemPointerSize) as usize;
}
