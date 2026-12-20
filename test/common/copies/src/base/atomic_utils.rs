// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/atomic-utils.h

use crate::src::base::atomic_utils::AsAtomicWord;
use crate::src::base::atomicops::{Acquire_Load_isize, Release_CompareAndSwap_isize, Release_Store_isize};
use crate::test_::common::copies::src::heap::base::basic_slot_set::BasicSlotSet_8_Bucket;
use crate::test_::common::copies::src::utils::locked_queue::LockedQueue_unique_ptr_Task_Node;

// Deprecated. Use std::atomic<T> for new code.
// Flag using T atomically. Also accepts void* as T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValue_Node_ptr {
    pub value_: isize,
}

impl AtomicValue_Node_ptr {
    #[inline]
    pub unsafe fn new(initial: *mut LockedQueue_unique_ptr_Task_Node) -> Self {
        Self { value_: AtomicValue_Node_ptr_cast_helper_Node_ptr::to_storage_type(initial) }
    }

    #[inline(always)]
    pub unsafe fn Value(this: *const Self) -> *mut LockedQueue_unique_ptr_Task_Node {
        AtomicValue_Node_ptr_cast_helper_Node_ptr::to_return_type(Acquire_Load_isize(&raw const (*this).value_))
    }

    #[inline(always)]
    pub unsafe fn SetValue(this: *mut Self, new_value: *mut LockedQueue_unique_ptr_Task_Node) {
        Release_Store_isize(
            &raw mut (*this).value_,
            AtomicValue_Node_ptr_cast_helper_Node_ptr::to_storage_type(new_value),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValue_Node_ptr_cast_helper_Node_ptr {
    pub _empty: u8,
}

impl AtomicValue_Node_ptr_cast_helper_Node_ptr {
    #[inline]
    pub unsafe fn to_storage_type(value: *mut LockedQueue_unique_ptr_Task_Node) -> isize { value as usize as isize }

    #[inline]
    pub unsafe fn to_return_type(value: isize) -> *mut LockedQueue_unique_ptr_Task_Node {
        value as usize as *mut LockedQueue_unique_ptr_Task_Node
    }
}

impl AsAtomicWord {
    #[inline]
    pub unsafe fn base_Acquire_Load_Bucket_ptr_Bucket_ptr_ptr_78_df776(
        addr: *mut *mut BasicSlotSet_8_Bucket,
    ) -> *mut BasicSlotSet_8_Bucket {
        AsAtomicWord_cast_helper_Bucket_ptr::to_return_type(Acquire_Load_isize(
            Self::base_to_storage_addr_Bucket_ptr_Bucket_ptr_ptr_247_16bf7(addr),
        ))
    }

    #[inline]
    pub unsafe fn base_Release_Store_Bucket_ptr_Bucket_ptr_ptr_Bucket_ptr_99_fb77f(
        addr: *mut *mut BasicSlotSet_8_Bucket,
        new_value: *mut BasicSlotSet_8_Bucket,
    ) {
        Release_Store_isize(
            Self::base_to_storage_addr_Bucket_ptr_Bucket_ptr_ptr_247_16bf7(addr),
            AsAtomicWord_cast_helper_Bucket_ptr::to_storage_type(new_value),
        );
    }

    #[inline]
    pub unsafe fn base_Release_CompareAndSwap_Bucket_ptr_Bucket_ptr_ptr_Bucket_ptr_Bucket_ptr_127_e6e05(
        addr: *mut *mut BasicSlotSet_8_Bucket,
        old_value: *mut BasicSlotSet_8_Bucket,
        new_value: *mut BasicSlotSet_8_Bucket,
    ) -> *mut BasicSlotSet_8_Bucket {
        AsAtomicWord_cast_helper_Bucket_ptr::to_return_type(Release_CompareAndSwap_isize(
            Self::base_to_storage_addr_Bucket_ptr_Bucket_ptr_ptr_247_16bf7(addr),
            AsAtomicWord_cast_helper_Bucket_ptr::to_storage_type(old_value),
            AsAtomicWord_cast_helper_Bucket_ptr::to_storage_type(new_value),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWord_cast_helper_Bucket_ptr {
    pub _empty: u8,
}

impl AsAtomicWord_cast_helper_Bucket_ptr {
    #[inline]
    pub unsafe fn to_storage_type(value: *mut BasicSlotSet_8_Bucket) -> isize { value as usize as isize }

    #[inline]
    pub unsafe fn to_return_type(value: isize) -> *mut BasicSlotSet_8_Bucket {
        value as usize as *mut BasicSlotSet_8_Bucket
    }
}

impl AsAtomicWord {
    #[inline]
    pub unsafe fn base_to_storage_addr_Bucket_ptr_Bucket_ptr_ptr_247_16bf7(
        value: *mut *mut BasicSlotSet_8_Bucket,
    ) -> *mut isize {
        value as *mut isize
    }
}
