// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/atomic-utils.h

use crate::src::base::atomic_utils::{
    AsAtomicImpl, AtomicValue, base_AsAtomicImpl_cast_helper_01eef, base_AtomicValue_cast_helper_15557,
};
use crate::src::base::atomicops::{
    Acquire_Load_isize, Relaxed_Load_i8, Relaxed_Store_i8, Release_CompareAndSwap_isize, Release_Store_isize,
};
use crate::test_::unittests::base::atomic_utils_unittest::TestFlag;
use crate::test_::unittests::copies::src::base::atomicops::Release_CompareAndSwap_i8;

impl AtomicValue<TestFlag> {
    #[inline]
    pub unsafe fn new_TestFlag(initial: TestFlag) -> Self {
        Self {
            value_: base_AtomicValue_cast_helper_15557::<TestFlag>::to_storage_type_TestFlag(initial),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn base_Value_const_637cd(this: *const Self) -> TestFlag {
        base_AtomicValue_cast_helper_15557::<TestFlag>::base_to_return_type_isize_1c1d3(Acquire_Load_isize(
            &raw const (*this).value_,
        ))
    }

    #[inline(always)]
    pub unsafe fn SetValue_TestFlag(this: *mut Self, new_value: TestFlag) {
        Release_Store_isize(
            &raw mut (*this).value_,
            base_AtomicValue_cast_helper_15557::<TestFlag>::to_storage_type_TestFlag(new_value),
        );
    }
}

impl base_AtomicValue_cast_helper_15557<TestFlag> {
    #[inline]
    pub unsafe fn to_storage_type_TestFlag(value: TestFlag) -> isize { value }

    #[inline]
    pub unsafe fn base_to_return_type_isize_1c1d3(value: isize) -> TestFlag { value }
}

impl AsAtomicImpl<i8> {
    #[inline]
    pub unsafe fn Relaxed_Load_u8(addr: *mut u8) -> u8 {
        base_AsAtomicImpl_cast_helper_01eef::<i8, u8>::to_return_type(Relaxed_Load_i8(Self::to_storage_addr::<u8>(
            addr,
        )))
    }

    #[inline]
    pub unsafe fn Relaxed_Store_u8(addr: *mut u8, new_value: u8) {
        Relaxed_Store_i8(
            Self::to_storage_addr::<u8>(addr),
            base_AsAtomicImpl_cast_helper_01eef::<i8, u8>::to_storage_type(new_value),
        );
    }

    #[inline]
    pub unsafe fn Release_CompareAndSwap_u8(addr: *mut u8, old_value: u8, new_value: u8) -> u8 {
        base_AsAtomicImpl_cast_helper_01eef::<i8, u8>::to_return_type(Release_CompareAndSwap_i8(
            Self::to_storage_addr::<u8>(addr),
            base_AsAtomicImpl_cast_helper_01eef::<i8, u8>::to_storage_type(old_value),
            base_AsAtomicImpl_cast_helper_01eef::<i8, u8>::to_storage_type(new_value),
        ))
    }
}

impl AsAtomicImpl<isize> {
    #[inline]
    pub unsafe fn Release_CompareAndSwap_usize(addr: *mut usize, old_value: usize, new_value: usize) -> usize {
        base_AsAtomicImpl_cast_helper_01eef::<isize, usize>::to_return_type_isize(Release_CompareAndSwap_isize(
            Self::to_storage_addr::<usize>(addr),
            base_AsAtomicImpl_cast_helper_01eef::<isize, usize>::to_storage_type_usize(old_value),
            base_AsAtomicImpl_cast_helper_01eef::<isize, usize>::to_storage_type_usize(new_value),
        ))
    }

    /// Atomically sets bits selected by the mask to the given value.
    /// Returns false if the bits are already set as needed.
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

impl base_AsAtomicImpl_cast_helper_01eef<i8, u8> {
    #[inline]
    pub unsafe fn to_storage_type(value: u8) -> i8 { value as i8 }

    #[inline]
    pub unsafe fn to_return_type(value: i8) -> u8 { value as u8 }
}
