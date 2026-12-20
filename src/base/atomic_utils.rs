// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/atomic-utils.h

use crate::lib::__atomic::atomic::atomic_i32;
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::atomicops::{
    AcquireRelease_CompareAndSwap_isize, Acquire_Load_i32, Acquire_Load_isize, Relaxed_CompareAndSwap_i32,
    Relaxed_CompareAndSwap_isize, Relaxed_FetchOr_isize, Relaxed_Load_i32, Relaxed_Load_isize, Relaxed_Store_i16,
    Relaxed_Store_i32, Relaxed_Store_isize, Release_CompareAndSwap_i32, Release_CompareAndSwap_isize,
    Release_Store_i32, Release_Store_isize, SeqCst_Load_i32,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::heap::slot_set::{SlotSet, TypedSlots_Chunk};

/// Deprecated. Use std::atomic<T> for new code.
/// Flag using T atomically. Also accepts void* as T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValue<T> {
    pub value_: isize,
    pub _of: std::marker::PhantomData<T>,
}

impl AtomicValue<bool> {
    #[inline]
    pub unsafe fn new_bool(initial: bool) -> Self {
        Self {
            value_: base_AtomicValue_cast_helper_15557::<bool>::to_storage_type(initial),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn base_Value_const_7b11a(this: *const Self) -> bool {
        base_AtomicValue_cast_helper_15557::<bool>::base_to_return_type_isize_b20b3(Acquire_Load_isize(
            &raw const (*this).value_,
        ))
    }

    #[inline(always)]
    pub unsafe fn SetValue_bool(this: *mut Self, new_value: bool) {
        Release_Store_isize(
            &raw mut (*this).value_,
            base_AtomicValue_cast_helper_15557::<bool>::to_storage_type(new_value),
        );
    }
}

impl<T: Copy> AtomicValue<*mut T> {
    #[inline]
    pub unsafe fn new(initial: *mut T) -> Self {
        Self {
            value_: base_AtomicValue_cast_helper_a2765::<*mut T>::to_storage_type(initial),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn base_Value_const_969a1(this: *const Self) -> *mut T {
        base_AtomicValue_cast_helper_a2765::<*mut T>::to_return_type(Acquire_Load_isize(&raw const (*this).value_))
    }

    #[inline(always)]
    pub unsafe fn SetValue(this: *mut Self, new_value: *mut T) {
        Release_Store_isize(
            &raw mut (*this).value_,
            base_AtomicValue_cast_helper_a2765::<*mut T>::to_storage_type(new_value),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_AtomicValue_cast_helper_15557<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl base_AtomicValue_cast_helper_15557<bool> {
    #[inline]
    pub unsafe fn to_storage_type(value: bool) -> isize { value as isize }

    #[inline]
    pub unsafe fn base_to_return_type_isize_b20b3(value: isize) -> bool { value != 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_AtomicValue_cast_helper_a2765<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> base_AtomicValue_cast_helper_a2765<*mut T> {
    #[inline]
    pub unsafe fn to_storage_type(value: *mut T) -> isize { value as usize as isize }

    #[inline]
    pub unsafe fn to_return_type(value: isize) -> *mut T { value as usize as *mut T }
}

/// Provides atomic operations for a values stored at some address.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicImpl<TAtomicStorageType> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TAtomicStorageType>,
}

impl AsAtomicImpl<i32> {
    #[inline]
    pub unsafe fn SeqCst_Load_u32(addr: *mut u32) -> u32 {
        base_AsAtomicImpl_cast_helper_01eef::<i32, u32>::to_return_type_i32(SeqCst_Load_i32(
            Self::to_storage_addr::<u32>(addr),
        ))
    }

    #[inline]
    pub unsafe fn Acquire_Load_const_i32(addr: *const i32) -> i32 { Acquire_Load_i32(addr) }

    #[inline]
    pub unsafe fn Acquire_Load_const_u32(addr: *const u32) -> u32 {
        base_AsAtomicImpl_cast_helper_01eef::<i32, u32>::to_return_type_i32(Acquire_Load_i32(
            Self::to_storage_addr_251::<u32>(addr),
        ))
    }

    #[inline]
    pub unsafe fn Acquire_Load_u32(addr: *mut u32) -> u32 {
        base_AsAtomicImpl_cast_helper_01eef::<i32, u32>::to_return_type_i32(Acquire_Load_i32(Self::to_storage_addr::<
            u32,
        >(addr)))
    }

    #[inline]
    pub unsafe fn Relaxed_Load_const_u32(addr: *const u32) -> u32 {
        base_AsAtomicImpl_cast_helper_01eef::<i32, u32>::to_return_type_i32(Relaxed_Load_i32(
            Self::to_storage_addr_251::<u32>(addr),
        ))
    }

    #[inline]
    pub unsafe fn Relaxed_Load_i32(addr: *mut i32) -> i32 { Relaxed_Load_i32(addr) }

    #[inline]
    pub unsafe fn Relaxed_Load_u32(addr: *mut u32) -> u32 {
        base_AsAtomicImpl_cast_helper_01eef::<i32, u32>::to_return_type_i32(Relaxed_Load_i32(Self::to_storage_addr::<
            u32,
        >(addr)))
    }

    #[inline]
    pub unsafe fn Release_Store_u32(addr: *mut u32, new_value: u32) {
        Release_Store_i32(
            Self::to_storage_addr::<u32>(addr),
            base_AsAtomicImpl_cast_helper_01eef::<i32, u32>::to_storage_type_u32(new_value),
        );
    }

    #[inline]
    pub unsafe fn Release_Store_JSDispatchHandle(
        addr: *mut StrongAlias<JSDispatchHandleAliasTag, u32>,
        new_value: StrongAlias<JSDispatchHandleAliasTag, u32>,
    ) {
        Release_Store_i32(
            Self::to_storage_addr::<StrongAlias<JSDispatchHandleAliasTag, u32>>(addr),
            AsAtomic32_cast_helper_JSDispatchHandle::to_storage_type(new_value),
        );
    }

    #[inline]
    pub unsafe fn Relaxed_Store_i32(addr: *mut i32, new_value: i32) { Relaxed_Store_i32(addr, new_value); }

    #[inline]
    pub unsafe fn Relaxed_Store_u32(addr: *mut u32, new_value: u32) {
        Relaxed_Store_i32(
            Self::to_storage_addr::<u32>(addr),
            base_AsAtomicImpl_cast_helper_01eef::<i32, u32>::to_storage_type_u32(new_value),
        );
    }

    #[inline]
    pub unsafe fn Release_CompareAndSwap_u32(addr: *mut u32, old_value: u32, new_value: u32) -> u32 {
        base_AsAtomicImpl_cast_helper_01eef::<i32, u32>::to_return_type_i32(Release_CompareAndSwap_i32(
            Self::to_storage_addr::<u32>(addr),
            base_AsAtomicImpl_cast_helper_01eef::<i32, u32>::to_storage_type_u32(old_value),
            base_AsAtomicImpl_cast_helper_01eef::<i32, u32>::to_storage_type_u32(new_value),
        ))
    }

    #[inline]
    pub unsafe fn Relaxed_CompareAndSwap_u32(addr: *mut u32, old_value: u32, new_value: u32) -> u32 {
        base_AsAtomicImpl_cast_helper_01eef::<i32, u32>::to_return_type_i32(Relaxed_CompareAndSwap_i32(
            Self::to_storage_addr::<u32>(addr),
            base_AsAtomicImpl_cast_helper_01eef::<i32, u32>::to_storage_type_u32(old_value),
            base_AsAtomicImpl_cast_helper_01eef::<i32, u32>::to_storage_type_u32(new_value),
        ))
    }

    /// Atomically sets bits selected by the mask to the given value.
    /// Returns false if the bits are already set as needed.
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

impl AsAtomicImpl<isize> {
    #[inline]
    pub unsafe fn Acquire_Load_const_usize(addr: *const usize) -> usize {
        base_AsAtomicImpl_cast_helper_01eef::<isize, usize>::to_return_type_isize(Acquire_Load_isize(
            Self::to_storage_addr_251::<usize>(addr),
        ))
    }

    #[inline]
    pub unsafe fn Relaxed_Load_const_usize(addr: *const usize) -> usize {
        base_AsAtomicImpl_cast_helper_01eef::<isize, usize>::to_return_type_isize(Relaxed_Load_isize(
            Self::to_storage_addr_251::<usize>(addr),
        ))
    }

    #[inline]
    pub unsafe fn Relaxed_Load_usize(addr: *mut usize) -> usize {
        base_AsAtomicImpl_cast_helper_01eef::<isize, usize>::to_return_type_isize(Relaxed_Load_isize(
            Self::to_storage_addr::<usize>(addr),
        ))
    }

    #[inline]
    pub unsafe fn Relaxed_Load_Chunk_ptr(addr: *mut *mut TypedSlots_Chunk) -> *mut TypedSlots_Chunk {
        base_AsAtomicImpl_cast_helper_86d0d::<*mut TypedSlots_Chunk>::to_return_type(Relaxed_Load_isize(
            Self::to_storage_addr::<*mut TypedSlots_Chunk>(addr),
        ))
    }

    #[inline]
    pub unsafe fn Release_Store_usize(addr: *mut usize, new_value: usize) {
        Release_Store_isize(
            Self::to_storage_addr::<usize>(addr),
            base_AsAtomicImpl_cast_helper_01eef::<isize, usize>::to_storage_type_usize(new_value),
        );
    }

    #[inline]
    pub unsafe fn Relaxed_Store_usize(addr: *mut usize, new_value: usize) {
        Relaxed_Store_isize(
            Self::to_storage_addr::<usize>(addr),
            base_AsAtomicImpl_cast_helper_01eef::<isize, usize>::to_storage_type_usize(new_value),
        );
    }

    #[inline]
    pub unsafe fn Relaxed_Store_Chunk_ptr(addr: *mut *mut TypedSlots_Chunk, new_value: *mut TypedSlots_Chunk) {
        Relaxed_Store_isize(
            Self::to_storage_addr::<*mut TypedSlots_Chunk>(addr),
            base_AsAtomicImpl_cast_helper_86d0d::<*mut TypedSlots_Chunk>::to_storage_type(new_value),
        );
    }

    #[inline]
    pub unsafe fn Relaxed_CompareAndSwap_usize(addr: *mut usize, old_value: usize, new_value: usize) -> usize {
        base_AsAtomicImpl_cast_helper_01eef::<isize, usize>::to_return_type_isize(Relaxed_CompareAndSwap_isize(
            Self::to_storage_addr::<usize>(addr),
            base_AsAtomicImpl_cast_helper_01eef::<isize, usize>::to_storage_type_usize(old_value),
            base_AsAtomicImpl_cast_helper_01eef::<isize, usize>::to_storage_type_usize(new_value),
        ))
    }

    #[inline]
    pub unsafe fn Relaxed_FetchOr_usize(addr: *mut usize, bits: usize) -> usize {
        base_AsAtomicImpl_cast_helper_01eef::<isize, usize>::to_return_type_isize(Relaxed_FetchOr_isize(
            Self::to_storage_addr::<usize>(addr),
            base_AsAtomicImpl_cast_helper_01eef::<isize, usize>::to_storage_type_usize(bits),
        ))
    }

    #[inline]
    pub unsafe fn AcquireRelease_CompareAndSwap_usize(addr: *mut usize, old_value: usize, new_value: usize) -> usize {
        base_AsAtomicImpl_cast_helper_01eef::<isize, usize>::to_return_type_isize(AcquireRelease_CompareAndSwap_isize(
            Self::to_storage_addr::<usize>(addr),
            base_AsAtomicImpl_cast_helper_01eef::<isize, usize>::to_storage_type_usize(old_value),
            base_AsAtomicImpl_cast_helper_01eef::<isize, usize>::to_storage_type_usize(new_value),
        ))
    }

    #[inline]
    pub unsafe fn AcquireRelease_CompareAndSwap_SlotSet_ptr(
        addr: *mut *mut SlotSet,
        old_value: *mut SlotSet,
        new_value: *mut SlotSet,
    ) -> *mut SlotSet {
        base_AsAtomicImpl_cast_helper_86d0d::<*mut SlotSet>::to_return_type(AcquireRelease_CompareAndSwap_isize(
            Self::to_storage_addr::<*mut SlotSet>(addr),
            base_AsAtomicImpl_cast_helper_86d0d::<*mut SlotSet>::to_storage_type(old_value),
            base_AsAtomicImpl_cast_helper_86d0d::<*mut SlotSet>::to_storage_type(new_value),
        ))
    }

    /// Atomically sets bits selected by the mask to the given value.
    /// Returns false if the bits are already set as needed.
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

    /// Atomically sets bits selected by the mask to 1. Returns false if the bits
    /// are already set as needed.
    #[inline]
    pub unsafe fn Relaxed_SetBits_usize(addr: *mut usize, mask: usize) -> bool {
        let old_value = Self::Relaxed_Load_usize(addr);
        if (old_value & mask) == mask {
            return false;
        }
        let old_value_before_fo = Self::Relaxed_FetchOr_usize(addr, mask);
        (old_value_before_fo | mask) != old_value_before_fo
    }

    #[inline]
    pub unsafe fn Acquire_Load<T: Copy>(addr: *mut *mut T) -> *mut T {
        base_AsAtomicImpl_cast_helper_86d0d::<*mut T>::to_return_type(Acquire_Load_isize(
            Self::to_storage_addr::<*mut T>(addr),
        ))
    }

    #[inline]
    pub unsafe fn Release_Store<T: Copy>(addr: *mut *mut T, new_value: *mut T) {
        Release_Store_isize(
            Self::to_storage_addr::<*mut T>(addr),
            base_AsAtomicImpl_cast_helper_86d0d::<*mut T>::to_storage_type(new_value),
        );
    }

    #[inline]
    pub unsafe fn Release_CompareAndSwap<T: Copy>(addr: *mut *mut T, old_value: *mut T, new_value: *mut T) -> *mut T {
        base_AsAtomicImpl_cast_helper_86d0d::<*mut T>::to_return_type(Release_CompareAndSwap_isize(
            Self::to_storage_addr::<*mut T>(addr),
            base_AsAtomicImpl_cast_helper_86d0d::<*mut T>::to_storage_type(old_value),
            base_AsAtomicImpl_cast_helper_86d0d::<*mut T>::to_storage_type(new_value),
        ))
    }
}

impl AsAtomicImpl<i16> {
    #[inline]
    pub unsafe fn Relaxed_Store_i16(addr: *mut i16, new_value: i16) { Relaxed_Store_i16(addr, new_value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_AsAtomicImpl_cast_helper_01eef<TAtomicStorageType, U> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(TAtomicStorageType, U)>,
}

impl base_AsAtomicImpl_cast_helper_01eef<i32, u32> {
    #[inline]
    pub unsafe fn to_storage_type_u32(value: u32) -> i32 { value as i32 }
}

impl base_AsAtomicImpl_cast_helper_01eef<isize, usize> {
    #[inline]
    pub unsafe fn to_storage_type_usize(value: usize) -> isize { value as isize }
}

impl base_AsAtomicImpl_cast_helper_01eef<i32, u32> {
    #[inline]
    pub unsafe fn to_return_type_i32(value: i32) -> u32 { value as u32 }
}

impl base_AsAtomicImpl_cast_helper_01eef<isize, usize> {
    #[inline]
    pub unsafe fn to_return_type_isize(value: isize) -> usize { value as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_AsAtomicImpl_cast_helper_86d0d<U> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<U>,
}

impl<T: Copy> base_AsAtomicImpl_cast_helper_86d0d<*mut T> {
    #[inline]
    pub unsafe fn to_storage_type(value: *mut T) -> isize { value as usize as isize }

    #[inline]
    pub unsafe fn to_return_type(value: isize) -> *mut T { value as usize as *mut T }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomic32_cast_helper_JSDispatchHandle {
    pub _empty: u8,
}

impl AsAtomic32_cast_helper_JSDispatchHandle {
    #[inline]
    pub unsafe fn to_storage_type(mut value: StrongAlias<JSDispatchHandleAliasTag, u32>) -> i32 {
        *StrongAlias::<JSDispatchHandleAliasTag, u32>::base_value_bcff7(&raw mut value) as i32
    }
}

impl<TAtomicStorageType: Copy> AsAtomicImpl<TAtomicStorageType> {
    #[inline]
    pub unsafe fn to_storage_addr<T: Copy>(value: *mut T) -> *mut TAtomicStorageType {
        value as *mut TAtomicStorageType
    }

    #[inline]
    pub unsafe fn to_storage_addr_251<T: Copy>(value: *const T) -> *const TAtomicStorageType {
        value as *const TAtomicStorageType
    }
}

/// Prefer using `std::atomic_ref<T>`.
#[inline(always)]
pub unsafe fn AsAtomicPtr_i32(t: *mut i32) -> *mut atomic_i32 { t as *mut atomic_i32 }
