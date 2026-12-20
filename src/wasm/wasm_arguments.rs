// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-arguments.h

use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::memory::{read_unaligned_value, write_unaligned_value};
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::wasm::value_type::{CanonicalSig, CanonicalValueType};

/// Helper class for {Push}ing Wasm value arguments onto the stack in the format
/// that the CWasmEntryStub expects, as well as for {Pop}ping return values.
/// {Reset} must be called if a packer instance used for pushing is then
/// reused for popping: it resets the internal pointer to the beginning of
/// the stack region.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmArgumentsPacker {
    pub on_stack_buffer: [u8; CWasmArgumentsPacker::MAX_ON_STACK_BUFFER],
    pub heap_buffer: vector<u8, allocator<u8>>,
    pub buffer: *mut u8,
    pub offset: usize,
}

impl CWasmArgumentsPacker {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::<u8, allocator<u8>>::destroy(&raw mut (*this).heap_buffer); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, buffer_size: usize) {
        (*this).heap_buffer = vector::<u8, allocator<u8>>::with_n_usize(if buffer_size <= Self::MAX_ON_STACK_BUFFER {
            0
        } else {
            buffer_size
        });
        (*this).buffer = if buffer_size <= Self::MAX_ON_STACK_BUFFER {
            &raw mut (*this).on_stack_buffer as *mut u8
        } else {
            vector::<u8, allocator<u8>>::data_mut(&raw mut (*this).heap_buffer)
        };
        (*this).offset = 0;
    }

    #[inline]
    pub unsafe fn argv(this: *const Self) -> usize { (*this).buffer as usize }

    #[inline]
    pub unsafe fn reset(this: *mut Self) { (*this).offset = 0; }

    #[inline]
    pub unsafe fn push<T: Copy>(this: *mut Self, val: T) {
        let address = (*this).buffer.add((*this).offset) as usize;
        (*this).offset = (*this).offset.wrapping_add(size_of::<T>());
        write_unaligned_value::<T>(address, val);
    }

    #[inline]
    pub unsafe fn pop<T: Copy>(this: *mut Self) -> T {
        let address = (*this).buffer.add((*this).offset) as usize;
        (*this).offset = (*this).offset.wrapping_add(size_of::<T>());
        read_unaligned_value::<T>(address)
    }

    #[inline]
    pub unsafe fn total_size(sig: *const CanonicalSig) -> i32 {
        let mut return_size: i32 = 0;
        let range = Signature::<CanonicalValueType>::returns(sig as *const Signature<CanonicalValueType>);
        for t in rt::values(range.begin(), range.end()) {
            return_size = return_size.wrapping_add(t.base.value_kind_full_size());
        }
        let mut param_size: i32 = 0;
        let range_2 = Signature::<CanonicalValueType>::parameters(sig as *const Signature<CanonicalValueType>);
        for t in rt::values(range_2.begin(), range_2.end()) {
            param_size = param_size.wrapping_add(t.base.value_kind_full_size());
        }
        return_size.max(param_size)
    }

    pub const MAX_ON_STACK_BUFFER: usize = (10 * SYSTEM_POINTER_SIZE) as usize;
}

impl rt::Destroy for CWasmArgumentsPacker {
    #[inline(always)]
    unsafe fn destroy(this: *mut CWasmArgumentsPacker) { CWasmArgumentsPacker::destroy(this) }
}
