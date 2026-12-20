// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/atomic-utils.h

use crate::src::base::atomic_utils::{AsAtomicWord, AsAtomicWord_cast_helper_usize};
use crate::src::base::atomicops::{
    Acquire_Load_isize, Relaxed_Load_i8, Relaxed_Store_i8, Release_CompareAndSwap_isize, Release_Store_isize,
};
use crate::test_::unittests::base::atomic_utils_unittest::TestFlag;
use crate::test_::unittests::copies::src::base::atomicops::Release_CompareAndSwap_i8;
use crate::test_::unittests::copies::src::utils::locked_queue::LockedQueue_i32_Node;

// Deprecated. Use std::atomic<T> for new code.
// Flag using T atomically. Also accepts void* as T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValue_TestFlag {
    pub value_: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValue_Node_ptr {
    pub value_: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValue_void_ptr {
    pub value_: isize,
}

impl AtomicValue_TestFlag {
    #[inline]
    pub unsafe fn new(initial: TestFlag) -> Self {
        Self { value_: AtomicValue_TestFlag_cast_helper_TestFlag::to_storage_type(initial) }
    }
}

impl AtomicValue_Node_ptr {
    #[inline]
    pub unsafe fn new(initial: *mut LockedQueue_i32_Node) -> Self {
        Self { value_: AtomicValue_Node_ptr_cast_helper_Node_ptr::to_storage_type(initial) }
    }
}

impl AtomicValue_void_ptr {
    #[inline]
    pub unsafe fn new(initial: *mut rt::c_void) -> Self {
        Self { value_: AtomicValue_void_ptr_cast_helper_void_ptr::to_storage_type(initial) }
    }
}

impl AtomicValue_TestFlag {
    #[inline(always)]
    pub unsafe fn Value(this: *const Self) -> TestFlag {
        AtomicValue_TestFlag_cast_helper_TestFlag::to_return_type(Acquire_Load_isize(&raw const (*this).value_))
    }
}

impl AtomicValue_Node_ptr {
    #[inline(always)]
    pub unsafe fn Value(this: *const Self) -> *mut LockedQueue_i32_Node {
        AtomicValue_Node_ptr_cast_helper_Node_ptr::to_return_type(Acquire_Load_isize(&raw const (*this).value_))
    }
}

impl AtomicValue_void_ptr {
    #[inline(always)]
    pub unsafe fn Value(this: *const Self) -> *mut rt::c_void {
        AtomicValue_void_ptr_cast_helper_void_ptr::to_return_type(Acquire_Load_isize(&raw const (*this).value_))
    }
}

impl AtomicValue_TestFlag {
    #[inline(always)]
    pub unsafe fn SetValue(this: *mut Self, new_value: TestFlag) {
        Release_Store_isize(
            &raw mut (*this).value_,
            AtomicValue_TestFlag_cast_helper_TestFlag::to_storage_type(new_value),
        );
    }
}

impl AtomicValue_Node_ptr {
    #[inline(always)]
    pub unsafe fn SetValue(this: *mut Self, new_value: *mut LockedQueue_i32_Node) {
        Release_Store_isize(
            &raw mut (*this).value_,
            AtomicValue_Node_ptr_cast_helper_Node_ptr::to_storage_type(new_value),
        );
    }
}

impl AtomicValue_void_ptr {
    #[inline(always)]
    pub unsafe fn SetValue(this: *mut Self, new_value: *mut rt::c_void) {
        Release_Store_isize(
            &raw mut (*this).value_,
            AtomicValue_void_ptr_cast_helper_void_ptr::to_storage_type(new_value),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValue_TestFlag_cast_helper_TestFlag {
    pub _empty: u8,
}

impl AtomicValue_TestFlag_cast_helper_TestFlag {
    #[inline]
    pub unsafe fn to_storage_type(value: TestFlag) -> isize { value }

    #[inline]
    pub unsafe fn to_return_type(value: isize) -> TestFlag { value }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValue_Node_ptr_cast_helper_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValue_void_ptr_cast_helper_void_ptr {
    pub _empty: u8,
}

impl AtomicValue_Node_ptr_cast_helper_Node_ptr {
    #[inline]
    pub unsafe fn to_storage_type(value: *mut LockedQueue_i32_Node) -> isize { value as usize as isize }
}

impl AtomicValue_void_ptr_cast_helper_void_ptr {
    #[inline]
    pub unsafe fn to_storage_type(value: *mut rt::c_void) -> isize { value as usize as isize }
}

impl AtomicValue_Node_ptr_cast_helper_Node_ptr {
    #[inline]
    pub unsafe fn to_return_type(value: isize) -> *mut LockedQueue_i32_Node {
        value as usize as *mut LockedQueue_i32_Node
    }
}

impl AtomicValue_void_ptr_cast_helper_void_ptr {
    #[inline]
    pub unsafe fn to_return_type(value: isize) -> *mut rt::c_void { value as usize as *mut rt::c_void }
}

// Provides atomic operations for a values stored at some address.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomic8 {
    pub _empty: u8,
}

impl AsAtomic8 {
    #[inline]
    pub unsafe fn Relaxed_Load_u8(addr: *mut u8) -> u8 {
        AsAtomic8_cast_helper_u8::to_return_type(Relaxed_Load_i8(Self::to_storage_addr_u8(addr)))
    }

    #[inline]
    pub unsafe fn Relaxed_Store_u8(addr: *mut u8, new_value: u8) {
        Relaxed_Store_i8(Self::to_storage_addr_u8(addr), AsAtomic8_cast_helper_u8::to_storage_type(new_value));
    }

    #[inline]
    pub unsafe fn Release_CompareAndSwap_u8(addr: *mut u8, old_value: u8, new_value: u8) -> u8 {
        AsAtomic8_cast_helper_u8::to_return_type(Release_CompareAndSwap_i8(
            Self::to_storage_addr_u8(addr),
            AsAtomic8_cast_helper_u8::to_storage_type(old_value),
            AsAtomic8_cast_helper_u8::to_storage_type(new_value),
        ))
    }
}

impl AsAtomicWord {
    #[inline]
    pub unsafe fn Release_CompareAndSwap_usize(addr: *mut usize, old_value: usize, new_value: usize) -> usize {
        AsAtomicWord_cast_helper_usize::to_return_type(Release_CompareAndSwap_isize(
            Self::to_storage_addr_usize(addr),
            AsAtomicWord_cast_helper_usize::to_storage_type(old_value),
            AsAtomicWord_cast_helper_usize::to_storage_type(new_value),
        ))
    }

    // Atomically sets bits selected by the mask to the given value.
    // Returns false if the bits are already set as needed.
    #[inline]
    pub unsafe fn Release_SetBits_usize(addr: *mut usize, bits: usize, mask: usize) -> bool {
        let mut old_value = Self::Relaxed_Load_usize(addr);
        let mut new_value: usize = 0;
        let mut old_value_before_cas: usize = 0;
        loop {
            if (old_value & mask) == bits {
                return false;
            }
            new_value = (old_value & !mask) | bits;
            old_value_before_cas = old_value;
            old_value = Self::Release_CompareAndSwap_usize(addr, old_value, new_value);
            if old_value == old_value_before_cas {
                break;
            }
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomic8_cast_helper_u8 {
    pub _empty: u8,
}

impl AsAtomic8_cast_helper_u8 {
    #[inline]
    pub unsafe fn to_storage_type(value: u8) -> i8 { value as i8 }

    #[inline]
    pub unsafe fn to_return_type(value: i8) -> u8 { value as u8 }
}

impl AsAtomic8 {
    #[inline]
    pub unsafe fn to_storage_addr_u8(value: *mut u8) -> *mut i8 { value as *mut i8 }
}
