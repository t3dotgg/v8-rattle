// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/atomic-utils.h

use crate::src::base::atomic_utils::{AsAtomic8, AsAtomicImplCastHelper, AsAtomicWord, AtomicValueCastHelper};
use crate::src::base::atomicops::relaxed_load_i8;
use crate::test_::unittests::base::atomic_utils_unittest::TestFlag;
use rt::{Place as _, Ptr, Text as _};

impl AtomicValueCastHelper<TestFlag> {
    #[inline]
    pub unsafe fn to_storage_type(value: TestFlag) -> isize { value as isize }

    #[inline]
    pub unsafe fn to_return_type(value: isize) -> TestFlag { TestFlag::from_raw(value) }
}

impl AsAtomicImplCastHelper<i8, u8> {
    #[inline]
    pub unsafe fn to_storage_type(value: u8) -> i8 { value as i8 }

    #[inline]
    pub unsafe fn to_return_type(value: i8) -> u8 { value as u8 }
}

impl AsAtomic8 {
    #[inline]
    pub unsafe fn relaxed_load_u8(addr: Ptr<u8>) -> u8 {
        AsAtomicImplCastHelper::<i8, u8>::to_return_type(relaxed_load_i8(Self::to_storage_addr_mut(addr).raw()))
    }
}

impl AsAtomicWord {
    /// Atomically sets bits selected by the mask to the given value.
    /// Returns false if the bits are already set as needed.
    #[inline]
    pub unsafe fn release_set_bits(addr: Ptr<usize>, bits: usize, mask: usize) -> bool {
        // DCHECK_EQ(bits & ~mask, static_cast<T>(0));
        let mut old_value = Self::relaxed_load_usize(addr);
        let mut new_value: usize = 0;
        let mut old_value_before_cas: usize = 0;
        loop {
            if (old_value & mask) == bits {
                return false;
            }
            new_value = (old_value & !mask) | bits;
            old_value_before_cas = old_value;
            old_value =
                Self::release_compare_and_swap::<_, AsAtomicImplCastHelper<isize, usize>>(addr, old_value, new_value);
            if old_value == old_value_before_cas {
                break;
            }
        }
        true
    }
}
