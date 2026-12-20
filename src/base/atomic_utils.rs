// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/atomic-utils.h

use crate::lib::__atomic::atomic::atomic_i32;
use crate::src::base::atomicops::{
    AcquireRelease_CompareAndSwap_isize, Acquire_Load_i32, Acquire_Load_isize, Relaxed_CompareAndSwap_i32,
    Relaxed_CompareAndSwap_isize, Relaxed_FetchOr_isize, Relaxed_Load_i32, Relaxed_Load_isize, Relaxed_Store_i16,
    Relaxed_Store_i32, Relaxed_Store_isize, Release_CompareAndSwap_i32, Release_CompareAndSwap_isize,
    Release_Store_i32, Release_Store_isize, SeqCst_Load_i32,
};
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::heap::base::basic_slot_set::BasicSlotSet_4_Bucket;
use crate::src::heap::slot_set::{SlotSet, TypedSlotSet, TypedSlots_Chunk};
use crate::src::objects::string_forwarding_table::StringForwardingTable_Block;
use crate::src::utils::locked_queue::{
    LockedQueue_CodeEventsContainer_Node, LockedQueue_TickSampleEventRecord_Node, LockedQueue_bf67_Node,
    LockedQueue_unique_ptr_MaglevCompilationJob_Node,
};

// Deprecated. Use std::atomic<T> for new code.
// Flag using T atomically. Also accepts void* as T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValue_bool {
    pub value_: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_AtomicValue_Node_ptr_4b605 {
    pub value_: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_AtomicValue_Node_ptr_162db {
    pub value_: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_AtomicValue_Node_ptr_15eca {
    pub value_: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_AtomicValue_Node_ptr_a3163 {
    pub value_: isize,
}

impl AtomicValue_bool {
    #[inline]
    pub unsafe fn new(initial: bool) -> Self {
        Self { value_: AtomicValue_bool_cast_helper_bool::to_storage_type(initial) }
    }
}

impl base_AtomicValue_Node_ptr_4b605 {
    #[inline]
    pub unsafe fn new(initial: *mut LockedQueue_bf67_Node) -> Self {
        Self { value_: base_AtomicValue_Node_ptr_cast_helper_Node_ptr_1a674::to_storage_type(initial) }
    }
}

impl base_AtomicValue_Node_ptr_162db {
    #[inline]
    pub unsafe fn new(initial: *mut LockedQueue_unique_ptr_MaglevCompilationJob_Node) -> Self {
        Self { value_: base_AtomicValue_Node_ptr_cast_helper_Node_ptr_3b394::to_storage_type(initial) }
    }
}

impl base_AtomicValue_Node_ptr_15eca {
    #[inline]
    pub unsafe fn new(initial: *mut LockedQueue_CodeEventsContainer_Node) -> Self {
        Self { value_: base_AtomicValue_Node_ptr_cast_helper_Node_ptr_13208::to_storage_type(initial) }
    }
}

impl base_AtomicValue_Node_ptr_a3163 {
    #[inline]
    pub unsafe fn new(initial: *mut LockedQueue_TickSampleEventRecord_Node) -> Self {
        Self { value_: base_AtomicValue_Node_ptr_cast_helper_Node_ptr_44890::to_storage_type(initial) }
    }
}

impl AtomicValue_bool {
    #[inline(always)]
    pub unsafe fn Value(this: *const Self) -> bool {
        AtomicValue_bool_cast_helper_bool::to_return_type(Acquire_Load_isize(&raw const (*this).value_))
    }
}

impl base_AtomicValue_Node_ptr_4b605 {
    #[inline(always)]
    pub unsafe fn Value(this: *const Self) -> *mut LockedQueue_bf67_Node {
        base_AtomicValue_Node_ptr_cast_helper_Node_ptr_1a674::to_return_type(Acquire_Load_isize(
            &raw const (*this).value_,
        ))
    }
}

impl base_AtomicValue_Node_ptr_162db {
    #[inline(always)]
    pub unsafe fn Value(this: *const Self) -> *mut LockedQueue_unique_ptr_MaglevCompilationJob_Node {
        base_AtomicValue_Node_ptr_cast_helper_Node_ptr_3b394::to_return_type(Acquire_Load_isize(
            &raw const (*this).value_,
        ))
    }
}

impl base_AtomicValue_Node_ptr_15eca {
    #[inline(always)]
    pub unsafe fn Value(this: *const Self) -> *mut LockedQueue_CodeEventsContainer_Node {
        base_AtomicValue_Node_ptr_cast_helper_Node_ptr_13208::to_return_type(Acquire_Load_isize(
            &raw const (*this).value_,
        ))
    }
}

impl base_AtomicValue_Node_ptr_a3163 {
    #[inline(always)]
    pub unsafe fn Value(this: *const Self) -> *mut LockedQueue_TickSampleEventRecord_Node {
        base_AtomicValue_Node_ptr_cast_helper_Node_ptr_44890::to_return_type(Acquire_Load_isize(
            &raw const (*this).value_,
        ))
    }
}

impl AtomicValue_bool {
    #[inline(always)]
    pub unsafe fn SetValue(this: *mut Self, new_value: bool) {
        Release_Store_isize(&raw mut (*this).value_, AtomicValue_bool_cast_helper_bool::to_storage_type(new_value));
    }
}

impl base_AtomicValue_Node_ptr_4b605 {
    #[inline(always)]
    pub unsafe fn SetValue(this: *mut Self, new_value: *mut LockedQueue_bf67_Node) {
        Release_Store_isize(
            &raw mut (*this).value_,
            base_AtomicValue_Node_ptr_cast_helper_Node_ptr_1a674::to_storage_type(new_value),
        );
    }
}

impl base_AtomicValue_Node_ptr_162db {
    #[inline(always)]
    pub unsafe fn SetValue(this: *mut Self, new_value: *mut LockedQueue_unique_ptr_MaglevCompilationJob_Node) {
        Release_Store_isize(
            &raw mut (*this).value_,
            base_AtomicValue_Node_ptr_cast_helper_Node_ptr_3b394::to_storage_type(new_value),
        );
    }
}

impl base_AtomicValue_Node_ptr_15eca {
    #[inline(always)]
    pub unsafe fn SetValue(this: *mut Self, new_value: *mut LockedQueue_CodeEventsContainer_Node) {
        Release_Store_isize(
            &raw mut (*this).value_,
            base_AtomicValue_Node_ptr_cast_helper_Node_ptr_13208::to_storage_type(new_value),
        );
    }
}

impl base_AtomicValue_Node_ptr_a3163 {
    #[inline(always)]
    pub unsafe fn SetValue(this: *mut Self, new_value: *mut LockedQueue_TickSampleEventRecord_Node) {
        Release_Store_isize(
            &raw mut (*this).value_,
            base_AtomicValue_Node_ptr_cast_helper_Node_ptr_44890::to_storage_type(new_value),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValue_bool_cast_helper_bool {
    pub _empty: u8,
}

impl AtomicValue_bool_cast_helper_bool {
    #[inline]
    pub unsafe fn to_storage_type(value: bool) -> isize { value as isize }

    #[inline]
    pub unsafe fn to_return_type(value: isize) -> bool { value != 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_AtomicValue_Node_ptr_cast_helper_Node_ptr_1a674 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_AtomicValue_Node_ptr_cast_helper_Node_ptr_3b394 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_AtomicValue_Node_ptr_cast_helper_Node_ptr_13208 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_AtomicValue_Node_ptr_cast_helper_Node_ptr_44890 {
    pub _empty: u8,
}

impl base_AtomicValue_Node_ptr_cast_helper_Node_ptr_1a674 {
    #[inline]
    pub unsafe fn to_storage_type(value: *mut LockedQueue_bf67_Node) -> isize { value as usize as isize }
}

impl base_AtomicValue_Node_ptr_cast_helper_Node_ptr_3b394 {
    #[inline]
    pub unsafe fn to_storage_type(value: *mut LockedQueue_unique_ptr_MaglevCompilationJob_Node) -> isize {
        value as usize as isize
    }
}

impl base_AtomicValue_Node_ptr_cast_helper_Node_ptr_13208 {
    #[inline]
    pub unsafe fn to_storage_type(value: *mut LockedQueue_CodeEventsContainer_Node) -> isize { value as usize as isize }
}

impl base_AtomicValue_Node_ptr_cast_helper_Node_ptr_44890 {
    #[inline]
    pub unsafe fn to_storage_type(value: *mut LockedQueue_TickSampleEventRecord_Node) -> isize {
        value as usize as isize
    }
}

impl base_AtomicValue_Node_ptr_cast_helper_Node_ptr_1a674 {
    #[inline]
    pub unsafe fn to_return_type(value: isize) -> *mut LockedQueue_bf67_Node {
        value as usize as *mut LockedQueue_bf67_Node
    }
}

impl base_AtomicValue_Node_ptr_cast_helper_Node_ptr_3b394 {
    #[inline]
    pub unsafe fn to_return_type(value: isize) -> *mut LockedQueue_unique_ptr_MaglevCompilationJob_Node {
        value as usize as *mut LockedQueue_unique_ptr_MaglevCompilationJob_Node
    }
}

impl base_AtomicValue_Node_ptr_cast_helper_Node_ptr_13208 {
    #[inline]
    pub unsafe fn to_return_type(value: isize) -> *mut LockedQueue_CodeEventsContainer_Node {
        value as usize as *mut LockedQueue_CodeEventsContainer_Node
    }
}

impl base_AtomicValue_Node_ptr_cast_helper_Node_ptr_44890 {
    #[inline]
    pub unsafe fn to_return_type(value: isize) -> *mut LockedQueue_TickSampleEventRecord_Node {
        value as usize as *mut LockedQueue_TickSampleEventRecord_Node
    }
}

// Provides atomic operations for a values stored at some address.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomic32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWord {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomic16 {
    pub _empty: u8,
}

impl AsAtomic32 {
    #[inline]
    pub unsafe fn SeqCst_Load_u32(addr: *mut u32) -> u32 {
        AsAtomic32_cast_helper_u32::to_return_type(SeqCst_Load_i32(Self::to_storage_addr_u32(addr)))
    }

    #[inline]
    pub unsafe fn Acquire_Load_const_i32(addr: *const i32) -> i32 {
        AsAtomic32_cast_helper_const_i32::to_return_type(Acquire_Load_i32(Self::to_storage_addr_i32_251(addr)))
    }

    #[inline]
    pub unsafe fn Acquire_Load_const_u32(addr: *const u32) -> u32 {
        AsAtomic32_cast_helper_const_u32::to_return_type(Acquire_Load_i32(Self::to_storage_addr_u32_251(addr)))
    }

    #[inline]
    pub unsafe fn Acquire_Load_u32(addr: *mut u32) -> u32 {
        AsAtomic32_cast_helper_u32::to_return_type(Acquire_Load_i32(Self::to_storage_addr_u32(addr)))
    }
}

impl AsAtomicWord {
    #[inline]
    pub unsafe fn Acquire_Load_const_usize(addr: *const usize) -> usize {
        AsAtomicWord_cast_helper_const_usize::to_return_type(Acquire_Load_isize(Self::to_storage_addr_usize_251(addr)))
    }

    #[inline]
    pub unsafe fn base_Acquire_Load_Bucket_ptr_Bucket_ptr_ptr_78_b04c2(
        addr: *mut *mut BasicSlotSet_4_Bucket,
    ) -> *mut BasicSlotSet_4_Bucket {
        AsAtomicWord_cast_helper_Bucket_ptr::to_return_type(Acquire_Load_isize(
            Self::base_to_storage_addr_Bucket_ptr_Bucket_ptr_ptr_247_1d651(addr),
        ))
    }

    #[inline]
    pub unsafe fn Acquire_Load_SlotSet_ptr(addr: *mut *mut SlotSet) -> *mut SlotSet {
        AsAtomicWord_cast_helper_SlotSet_ptr::to_return_type(Acquire_Load_isize(Self::to_storage_addr_SlotSet_ptr(
            addr,
        )))
    }

    #[inline]
    pub unsafe fn Acquire_Load_Block_ptr(
        addr: *mut *mut StringForwardingTable_Block,
    ) -> *mut StringForwardingTable_Block {
        AsAtomicWord_cast_helper_Block_ptr::to_return_type(Acquire_Load_isize(Self::to_storage_addr_Block_ptr(addr)))
    }

    #[inline]
    pub unsafe fn Acquire_Load_TypedSlotSet_ptr(addr: *mut *mut TypedSlotSet) -> *mut TypedSlotSet {
        AsAtomicWord_cast_helper_TypedSlotSet_ptr::to_return_type(Acquire_Load_isize(
            Self::to_storage_addr_TypedSlotSet_ptr(addr),
        ))
    }
}

impl AsAtomic32 {
    #[inline]
    pub unsafe fn Relaxed_Load_const_u32(addr: *const u32) -> u32 {
        AsAtomic32_cast_helper_const_u32::to_return_type(Relaxed_Load_i32(Self::to_storage_addr_u32_251(addr)))
    }

    #[inline]
    pub unsafe fn Relaxed_Load_i32(addr: *mut i32) -> i32 {
        AsAtomic32_cast_helper_i32::to_return_type(Relaxed_Load_i32(Self::to_storage_addr_i32(addr)))
    }

    #[inline]
    pub unsafe fn Relaxed_Load_u32(addr: *mut u32) -> u32 {
        AsAtomic32_cast_helper_u32::to_return_type(Relaxed_Load_i32(Self::to_storage_addr_u32(addr)))
    }
}

impl AsAtomicWord {
    #[inline]
    pub unsafe fn Relaxed_Load_const_usize(addr: *const usize) -> usize {
        AsAtomicWord_cast_helper_const_usize::to_return_type(Relaxed_Load_isize(Self::to_storage_addr_usize_251(addr)))
    }

    #[inline]
    pub unsafe fn Relaxed_Load_usize(addr: *mut usize) -> usize {
        AsAtomicWord_cast_helper_usize::to_return_type(Relaxed_Load_isize(Self::to_storage_addr_usize(addr)))
    }

    #[inline]
    pub unsafe fn Relaxed_Load_Chunk_ptr(addr: *mut *mut TypedSlots_Chunk) -> *mut TypedSlots_Chunk {
        AsAtomicWord_cast_helper_Chunk_ptr::to_return_type(Relaxed_Load_isize(Self::to_storage_addr_Chunk_ptr(addr)))
    }
}

impl AsAtomic32 {
    #[inline]
    pub unsafe fn Release_Store_u32(addr: *mut u32, new_value: u32) {
        Release_Store_i32(Self::to_storage_addr_u32(addr), AsAtomic32_cast_helper_u32::to_storage_type(new_value));
    }

    #[inline]
    pub unsafe fn Release_Store_JSDispatchHandle(addr: *mut JSDispatchHandle, new_value: JSDispatchHandle) {
        Release_Store_i32(
            Self::to_storage_addr_JSDispatchHandle(addr),
            AsAtomic32_cast_helper_JSDispatchHandle::to_storage_type(new_value),
        );
    }
}

impl AsAtomicWord {
    #[inline]
    pub unsafe fn base_Release_Store_Bucket_ptr_Bucket_ptr_ptr_Bucket_ptr_99_28347(
        addr: *mut *mut BasicSlotSet_4_Bucket,
        new_value: *mut BasicSlotSet_4_Bucket,
    ) {
        Release_Store_isize(
            Self::base_to_storage_addr_Bucket_ptr_Bucket_ptr_ptr_247_1d651(addr),
            AsAtomicWord_cast_helper_Bucket_ptr::to_storage_type(new_value),
        );
    }

    #[inline]
    pub unsafe fn Release_Store_usize(addr: *mut usize, new_value: usize) {
        Release_Store_isize(
            Self::to_storage_addr_usize(addr),
            AsAtomicWord_cast_helper_usize::to_storage_type(new_value),
        );
    }

    #[inline]
    pub unsafe fn Release_Store_SlotSet_ptr(addr: *mut *mut SlotSet, new_value: *mut SlotSet) {
        Release_Store_isize(
            Self::to_storage_addr_SlotSet_ptr(addr),
            AsAtomicWord_cast_helper_SlotSet_ptr::to_storage_type(new_value),
        );
    }

    #[inline]
    pub unsafe fn Release_Store_Block_ptr(
        addr: *mut *mut StringForwardingTable_Block,
        new_value: *mut StringForwardingTable_Block,
    ) {
        Release_Store_isize(
            Self::to_storage_addr_Block_ptr(addr),
            AsAtomicWord_cast_helper_Block_ptr::to_storage_type(new_value),
        );
    }

    #[inline]
    pub unsafe fn Release_Store_TypedSlotSet_ptr(addr: *mut *mut TypedSlotSet, new_value: *mut TypedSlotSet) {
        Release_Store_isize(
            Self::to_storage_addr_TypedSlotSet_ptr(addr),
            AsAtomicWord_cast_helper_TypedSlotSet_ptr::to_storage_type(new_value),
        );
    }
}

impl AsAtomic32 {
    #[inline]
    pub unsafe fn Relaxed_Store_i32(addr: *mut i32, new_value: i32) {
        Relaxed_Store_i32(Self::to_storage_addr_i32(addr), AsAtomic32_cast_helper_i32::to_storage_type(new_value));
    }

    #[inline]
    pub unsafe fn Relaxed_Store_u32(addr: *mut u32, new_value: u32) {
        Relaxed_Store_i32(Self::to_storage_addr_u32(addr), AsAtomic32_cast_helper_u32::to_storage_type(new_value));
    }
}

impl AsAtomicWord {
    #[inline]
    pub unsafe fn Relaxed_Store_usize(addr: *mut usize, new_value: usize) {
        Relaxed_Store_isize(
            Self::to_storage_addr_usize(addr),
            AsAtomicWord_cast_helper_usize::to_storage_type(new_value),
        );
    }

    #[inline]
    pub unsafe fn Relaxed_Store_Chunk_ptr(addr: *mut *mut TypedSlots_Chunk, new_value: *mut TypedSlots_Chunk) {
        Relaxed_Store_isize(
            Self::to_storage_addr_Chunk_ptr(addr),
            AsAtomicWord_cast_helper_Chunk_ptr::to_storage_type(new_value),
        );
    }
}

impl AsAtomic16 {
    #[inline]
    pub unsafe fn Relaxed_Store_i16(addr: *mut i16, new_value: i16) {
        Relaxed_Store_i16(Self::to_storage_addr_i16(addr), AsAtomic16_cast_helper_i16::to_storage_type(new_value));
    }
}

impl AsAtomic32 {
    #[inline]
    pub unsafe fn Release_CompareAndSwap_u32(addr: *mut u32, old_value: u32, new_value: u32) -> u32 {
        AsAtomic32_cast_helper_u32::to_return_type(Release_CompareAndSwap_i32(
            Self::to_storage_addr_u32(addr),
            AsAtomic32_cast_helper_u32::to_storage_type(old_value),
            AsAtomic32_cast_helper_u32::to_storage_type(new_value),
        ))
    }
}

impl AsAtomicWord {
    #[inline]
    pub unsafe fn base_Release_CompareAndSwap_Bucket_ptr_Bucket_ptr_ptr_Bucket_ptr_Bucket_ptr_127_d6d91(
        addr: *mut *mut BasicSlotSet_4_Bucket,
        old_value: *mut BasicSlotSet_4_Bucket,
        new_value: *mut BasicSlotSet_4_Bucket,
    ) -> *mut BasicSlotSet_4_Bucket {
        AsAtomicWord_cast_helper_Bucket_ptr::to_return_type(Release_CompareAndSwap_isize(
            Self::base_to_storage_addr_Bucket_ptr_Bucket_ptr_ptr_247_1d651(addr),
            AsAtomicWord_cast_helper_Bucket_ptr::to_storage_type(old_value),
            AsAtomicWord_cast_helper_Bucket_ptr::to_storage_type(new_value),
        ))
    }

    #[inline]
    pub unsafe fn Release_CompareAndSwap_TypedSlotSet_ptr(
        addr: *mut *mut TypedSlotSet,
        old_value: *mut TypedSlotSet,
        new_value: *mut TypedSlotSet,
    ) -> *mut TypedSlotSet {
        AsAtomicWord_cast_helper_TypedSlotSet_ptr::to_return_type(Release_CompareAndSwap_isize(
            Self::to_storage_addr_TypedSlotSet_ptr(addr),
            AsAtomicWord_cast_helper_TypedSlotSet_ptr::to_storage_type(old_value),
            AsAtomicWord_cast_helper_TypedSlotSet_ptr::to_storage_type(new_value),
        ))
    }
}

impl AsAtomic32 {
    #[inline]
    pub unsafe fn Relaxed_CompareAndSwap_u32(addr: *mut u32, old_value: u32, new_value: u32) -> u32 {
        AsAtomic32_cast_helper_u32::to_return_type(Relaxed_CompareAndSwap_i32(
            Self::to_storage_addr_u32(addr),
            AsAtomic32_cast_helper_u32::to_storage_type(old_value),
            AsAtomic32_cast_helper_u32::to_storage_type(new_value),
        ))
    }
}

impl AsAtomicWord {
    #[inline]
    pub unsafe fn Relaxed_CompareAndSwap_usize(addr: *mut usize, old_value: usize, new_value: usize) -> usize {
        AsAtomicWord_cast_helper_usize::to_return_type(Relaxed_CompareAndSwap_isize(
            Self::to_storage_addr_usize(addr),
            AsAtomicWord_cast_helper_usize::to_storage_type(old_value),
            AsAtomicWord_cast_helper_usize::to_storage_type(new_value),
        ))
    }

    #[inline]
    pub unsafe fn Relaxed_FetchOr_usize(addr: *mut usize, bits: usize) -> usize {
        AsAtomicWord_cast_helper_usize::to_return_type(Relaxed_FetchOr_isize(
            Self::to_storage_addr_usize(addr),
            AsAtomicWord_cast_helper_usize::to_storage_type(bits),
        ))
    }

    #[inline]
    pub unsafe fn AcquireRelease_CompareAndSwap_usize(addr: *mut usize, old_value: usize, new_value: usize) -> usize {
        AsAtomicWord_cast_helper_usize::to_return_type(AcquireRelease_CompareAndSwap_isize(
            Self::to_storage_addr_usize(addr),
            AsAtomicWord_cast_helper_usize::to_storage_type(old_value),
            AsAtomicWord_cast_helper_usize::to_storage_type(new_value),
        ))
    }

    #[inline]
    pub unsafe fn AcquireRelease_CompareAndSwap_SlotSet_ptr(
        addr: *mut *mut SlotSet,
        old_value: *mut SlotSet,
        new_value: *mut SlotSet,
    ) -> *mut SlotSet {
        AsAtomicWord_cast_helper_SlotSet_ptr::to_return_type(AcquireRelease_CompareAndSwap_isize(
            Self::to_storage_addr_SlotSet_ptr(addr),
            AsAtomicWord_cast_helper_SlotSet_ptr::to_storage_type(old_value),
            AsAtomicWord_cast_helper_SlotSet_ptr::to_storage_type(new_value),
        ))
    }
}

impl AsAtomic32 {
    // Atomically sets bits selected by the mask to the given value.
    // Returns false if the bits are already set as needed.
    #[inline]
    pub unsafe fn Release_SetBits_u32(addr: *mut u32, bits: u32, mask: u32) -> bool {
        let mut old_value = Self::Relaxed_Load_u32(addr);
        let mut new_value: u32 = 0;
        let mut old_value_before_cas: u32 = 0;
        loop {
            if (old_value & mask) == bits {
                return false;
            }
            new_value = (old_value & !mask) | bits;
            old_value_before_cas = old_value;
            old_value = Self::Release_CompareAndSwap_u32(addr, old_value, new_value);
            if old_value == old_value_before_cas {
                break;
            }
        }
        true
    }
}

impl AsAtomicWord {
    // Atomically sets bits selected by the mask to the given value.
    // Returns false if the bits are already set as needed.
    #[inline]
    pub unsafe fn Relaxed_SetBits_usize_usize(addr: *mut usize, bits: usize, mask: usize) -> bool {
        let mut old_value = Self::Relaxed_Load_usize(addr);
        let mut new_value: usize = 0;
        let mut old_value_before_cas: usize = 0;
        loop {
            if (old_value & mask) == bits {
                return false;
            }
            new_value = (old_value & !mask) | bits;
            old_value_before_cas = old_value;
            old_value = Self::Relaxed_CompareAndSwap_usize(addr, old_value, new_value);
            if old_value == old_value_before_cas {
                break;
            }
        }
        true
    }

    // Atomically sets bits selected by the mask to 1. Returns false if the bits
    // are already set as needed.
    #[inline]
    pub unsafe fn Relaxed_SetBits_usize(addr: *mut usize, mask: usize) -> bool {
        let old_value = Self::Relaxed_Load_usize(addr);
        if (old_value & mask) == mask {
            return false;
        }
        let old_value_before_fo = Self::Relaxed_FetchOr_usize(addr, mask);
        (old_value_before_fo | mask) != old_value_before_fo
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomic32_cast_helper_const_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomic32_cast_helper_const_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomic32_cast_helper_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomic32_cast_helper_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWord_cast_helper_const_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWord_cast_helper_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomic16_cast_helper_i16 {
    pub _empty: u8,
}

impl AsAtomic32_cast_helper_i32 {
    #[inline]
    pub unsafe fn to_storage_type(value: i32) -> i32 { value }
}

impl AsAtomic32_cast_helper_u32 {
    #[inline]
    pub unsafe fn to_storage_type(value: u32) -> i32 { value as i32 }
}

impl AsAtomicWord_cast_helper_usize {
    #[inline]
    pub unsafe fn to_storage_type(value: usize) -> isize { value as isize }
}

impl AsAtomic16_cast_helper_i16 {
    #[inline]
    pub unsafe fn to_storage_type(value: i16) -> i16 { value }
}

impl AsAtomic32_cast_helper_const_i32 {
    #[inline]
    pub unsafe fn to_return_type(value: i32) -> i32 { value }
}

impl AsAtomic32_cast_helper_const_u32 {
    #[inline]
    pub unsafe fn to_return_type(value: i32) -> u32 { value as u32 }
}

impl AsAtomic32_cast_helper_i32 {
    #[inline]
    pub unsafe fn to_return_type(value: i32) -> i32 { value }
}

impl AsAtomic32_cast_helper_u32 {
    #[inline]
    pub unsafe fn to_return_type(value: i32) -> u32 { value as u32 }
}

impl AsAtomicWord_cast_helper_const_usize {
    #[inline]
    pub unsafe fn to_return_type(value: isize) -> usize { value as usize }
}

impl AsAtomicWord_cast_helper_usize {
    #[inline]
    pub unsafe fn to_return_type(value: isize) -> usize { value as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWord_cast_helper_Bucket_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWord_cast_helper_SlotSet_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWord_cast_helper_Block_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWord_cast_helper_TypedSlotSet_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWord_cast_helper_Chunk_ptr {
    pub _empty: u8,
}

impl AsAtomicWord_cast_helper_Bucket_ptr {
    #[inline]
    pub unsafe fn to_storage_type(value: *mut BasicSlotSet_4_Bucket) -> isize { value as usize as isize }
}

impl AsAtomicWord_cast_helper_SlotSet_ptr {
    #[inline]
    pub unsafe fn to_storage_type(value: *mut SlotSet) -> isize { value as usize as isize }
}

impl AsAtomicWord_cast_helper_Block_ptr {
    #[inline]
    pub unsafe fn to_storage_type(value: *mut StringForwardingTable_Block) -> isize { value as usize as isize }
}

impl AsAtomicWord_cast_helper_TypedSlotSet_ptr {
    #[inline]
    pub unsafe fn to_storage_type(value: *mut TypedSlotSet) -> isize { value as usize as isize }
}

impl AsAtomicWord_cast_helper_Chunk_ptr {
    #[inline]
    pub unsafe fn to_storage_type(value: *mut TypedSlots_Chunk) -> isize { value as usize as isize }
}

impl AsAtomicWord_cast_helper_Bucket_ptr {
    #[inline]
    pub unsafe fn to_return_type(value: isize) -> *mut BasicSlotSet_4_Bucket {
        value as usize as *mut BasicSlotSet_4_Bucket
    }
}

impl AsAtomicWord_cast_helper_SlotSet_ptr {
    #[inline]
    pub unsafe fn to_return_type(value: isize) -> *mut SlotSet { value as usize as *mut SlotSet }
}

impl AsAtomicWord_cast_helper_Block_ptr {
    #[inline]
    pub unsafe fn to_return_type(value: isize) -> *mut StringForwardingTable_Block {
        value as usize as *mut StringForwardingTable_Block
    }
}

impl AsAtomicWord_cast_helper_TypedSlotSet_ptr {
    #[inline]
    pub unsafe fn to_return_type(value: isize) -> *mut TypedSlotSet { value as usize as *mut TypedSlotSet }
}

impl AsAtomicWord_cast_helper_Chunk_ptr {
    #[inline]
    pub unsafe fn to_return_type(value: isize) -> *mut TypedSlots_Chunk { value as usize as *mut TypedSlots_Chunk }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomic32_cast_helper_JSDispatchHandle {
    pub _empty: u8,
}

impl AsAtomic32_cast_helper_JSDispatchHandle {
    #[inline]
    pub unsafe fn to_storage_type(mut value: JSDispatchHandle) -> i32 {
        *JSDispatchHandle::base_value_d5577(&raw mut value) as i32
    }
}

impl AsAtomic32 {
    #[inline]
    pub unsafe fn to_storage_addr_i32(value: *mut i32) -> *mut i32 { value }

    #[inline]
    pub unsafe fn to_storage_addr_u32(value: *mut u32) -> *mut i32 { value as *mut i32 }

    #[inline]
    pub unsafe fn to_storage_addr_JSDispatchHandle(value: *mut JSDispatchHandle) -> *mut i32 { value as *mut i32 }
}

impl AsAtomicWord {
    #[inline]
    pub unsafe fn base_to_storage_addr_Bucket_ptr_Bucket_ptr_ptr_247_1d651(
        value: *mut *mut BasicSlotSet_4_Bucket,
    ) -> *mut isize {
        value as *mut isize
    }

    #[inline]
    pub unsafe fn to_storage_addr_usize(value: *mut usize) -> *mut isize { value as *mut isize }

    #[inline]
    pub unsafe fn to_storage_addr_SlotSet_ptr(value: *mut *mut SlotSet) -> *mut isize { value as *mut isize }

    #[inline]
    pub unsafe fn to_storage_addr_Block_ptr(value: *mut *mut StringForwardingTable_Block) -> *mut isize {
        value as *mut isize
    }

    #[inline]
    pub unsafe fn to_storage_addr_TypedSlotSet_ptr(value: *mut *mut TypedSlotSet) -> *mut isize { value as *mut isize }

    #[inline]
    pub unsafe fn to_storage_addr_Chunk_ptr(value: *mut *mut TypedSlots_Chunk) -> *mut isize { value as *mut isize }
}

impl AsAtomic16 {
    #[inline]
    pub unsafe fn to_storage_addr_i16(value: *mut i16) -> *mut i16 { value }
}

impl AsAtomic32 {
    #[inline]
    pub unsafe fn to_storage_addr_i32_251(value: *const i32) -> *const i32 { value }

    #[inline]
    pub unsafe fn to_storage_addr_u32_251(value: *const u32) -> *const i32 { value as *const i32 }
}

impl AsAtomicWord {
    #[inline]
    pub unsafe fn to_storage_addr_usize_251(value: *const usize) -> *const isize { value as *const isize }
}

// Prefer using `std::atomic_ref<T>`.
#[inline(always)]
pub unsafe fn AsAtomicPtr_i32(t: *mut i32) -> *mut atomic_i32 { t as *mut atomic_i32 }
