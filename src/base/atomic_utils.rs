// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/atomic-utils.h

use crate::lib::atomic::AtomicI32;
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::atomicops::{
    AcquireLoad, RelaxedCompareAndSwap, RelaxedLoad, RelaxedStore, ReleaseCompareAndSwap, ReleaseStore,
    acquire_load_i32, acquire_load_isize, acquire_release_compare_and_swap, relaxed_fetch_or, relaxed_load_i32,
    relaxed_load_isize, release_store_isize, seq_cst_load,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::heap::slot_set::TypedSlotsChunk;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::atomic_utils_unittest::TestFlag;

/// Deprecated. Use std::atomic<T> for new code.
/// Flag using T atomically. Also accepts void* as T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValue<T> {
    pub value: isize,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValueCastHelper<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl AtomicValueCastHelper<bool> {
    #[inline]
    pub unsafe fn to_storage_type(value: bool) -> isize { value as isize }

    #[inline]
    pub unsafe fn to_return_type(value: isize) -> bool { value != 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValueCastHelperPtr<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> AtomicValueCastHelperPtr<*mut T> {
    #[inline]
    pub unsafe fn to_storage_type(value: *mut T) -> isize { value as usize as isize }

    #[inline]
    pub unsafe fn to_return_type(value: isize) -> *mut T { value as usize as *mut T }
}

impl<T: Copy> AtomicValue<T> {
    #[inline]
    pub unsafe fn new<U: Copy>(initial: T) -> Self
    where
        U: ToStorageType_2<T>,
    {
        Self { value: <U as ToStorageType_2<T>>::to_storage_type(initial), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn value_2(this: *const Self) -> T
    where
        AtomicValueCastHelper<T>: ToReturnType_2<T>,
    {
        <AtomicValueCastHelper<T> as ToReturnType_2<T>>::to_return_type(acquire_load_isize(&raw const (*this).value))
    }

    #[inline(always)]
    pub unsafe fn set_value<U: Copy>(this: *mut Self, new_value: T)
    where
        U: ToStorageType_2<T>,
    {
        release_store_isize(&raw mut (*this).value, <U as ToStorageType_2<T>>::to_storage_type(new_value));
    }
}

impl<T: Copy> AtomicValue<*mut T> {
    #[inline(always)]
    pub unsafe fn value(this: *const Self) -> *mut T {
        AtomicValueCastHelperPtr::<*mut T>::to_return_type(acquire_load_isize(&raw const (*this).value))
    }
}

pub trait ToStorageType_2<T>: Sized {
    unsafe fn to_storage_type(value: T) -> isize;
}

impl ToStorageType_2<bool> for AtomicValueCastHelper<bool> {
    #[inline(always)]
    unsafe fn to_storage_type(value: bool) -> isize { AtomicValueCastHelper::<bool>::to_storage_type(value) }
}

#[cfg(feature = "unittests")]
impl ToStorageType_2<TestFlag> for AtomicValueCastHelper<TestFlag> {
    #[inline(always)]
    unsafe fn to_storage_type(value: TestFlag) -> isize { AtomicValueCastHelper::<TestFlag>::to_storage_type(value) }
}

pub trait ToReturnType_2<T>: Sized {
    unsafe fn to_return_type(value: isize) -> T;
}

impl ToReturnType_2<bool> for AtomicValueCastHelper<bool> {
    #[inline(always)]
    unsafe fn to_return_type(value: isize) -> bool { AtomicValueCastHelper::<bool>::to_return_type(value) }
}

#[cfg(feature = "unittests")]
impl ToReturnType_2<TestFlag> for AtomicValueCastHelper<TestFlag> {
    #[inline(always)]
    unsafe fn to_return_type(value: isize) -> TestFlag { AtomicValueCastHelper::<TestFlag>::to_return_type(value) }
}

impl<T: Copy> ToStorageType_2<*mut T> for AtomicValueCastHelperPtr<*mut T> {
    #[inline(always)]
    unsafe fn to_storage_type(value: *mut T) -> isize { AtomicValueCastHelperPtr::<*mut T>::to_storage_type(value) }
}

/// Provides atomic operations for a values stored at some address.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicImpl<TAtomicStorageType> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TAtomicStorageType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicImplCastHelper<TAtomicStorageType, U> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(TAtomicStorageType, U)>,
}

impl AsAtomicImplCastHelper<i32, u32> {
    #[inline]
    pub unsafe fn to_storage_type(value: u32) -> i32 { value as i32 }
}

impl AsAtomicImplCastHelper<isize, usize> {
    #[inline]
    pub unsafe fn to_storage_type(value: usize) -> isize { value as isize }
}

impl AsAtomicImplCastHelper<i32, u32> {
    #[inline]
    pub unsafe fn to_return_type(value: i32) -> u32 { value as u32 }
}

impl AsAtomicImplCastHelper<isize, usize> {
    #[inline]
    pub unsafe fn to_return_type(value: isize) -> usize { value as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicImplCastHelperPtr<U> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<U>,
}

impl<T: Copy> AsAtomicImplCastHelperPtr<*mut T> {
    #[inline]
    pub unsafe fn to_storage_type(value: *mut T) -> isize { value as usize as isize }

    #[inline]
    pub unsafe fn to_return_type(value: isize) -> *mut T { value as usize as *mut T }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicImplCastHelperJSDispatchHandle {
    pub _empty: u8,
}

impl AsAtomicImplCastHelperJSDispatchHandle {
    #[inline]
    pub unsafe fn to_storage_type(mut value: StrongAlias<JSDispatchHandleAliasTag, u32>) -> i32 {
        *StrongAlias::<JSDispatchHandleAliasTag, u32>::value(&raw mut value) as i32
    }
}

impl AsAtomicImpl<i32> {
    #[inline]
    pub unsafe fn seq_cst_load(addr: *mut u32) -> u32 {
        AsAtomicImplCastHelper::<i32, u32>::to_return_type(seq_cst_load(Self::to_storage_addr::<u32>(addr)))
    }

    #[inline]
    pub unsafe fn acquire_load_i32(addr: *const i32) -> i32 { acquire_load_i32(addr) }

    #[inline]
    pub unsafe fn relaxed_load_i32(addr: *mut i32) -> i32 { relaxed_load_i32(addr) }

    #[inline]
    pub unsafe fn relaxed_load_u32(addr: *mut u32) -> u32 {
        AsAtomicImplCastHelper::<i32, u32>::to_return_type(relaxed_load_i32(Self::to_storage_addr::<u32>(addr)))
    }

    /// Atomically sets bits selected by the mask to the given value.
    /// Returns false if the bits are already set as needed.
    #[inline]
    pub unsafe fn release_set_bits(addr: *mut u32, bits: u32, mask: u32) -> bool {
        let mut old_value = Self::relaxed_load_u32(addr);
        let mut new_value: u32 = 0;
        let mut old_value_before_cas: u32 = 0;
        loop {
            if (old_value & mask) == bits {
                return false;
            }
            new_value = (old_value & !mask) | bits;
            old_value_before_cas = old_value;
            old_value =
                Self::release_compare_and_swap::<u32, AsAtomicImplCastHelper<i32, u32>>(addr, old_value, new_value);
            if old_value == old_value_before_cas {
                break;
            }
        }
        true
    }
}

impl<TAtomicStorageType: Copy> AsAtomicImpl<TAtomicStorageType> {
    #[inline]
    pub unsafe fn acquire_load_const<T: Copy>(addr: *const T) -> T
    where
        AsAtomicImplCastHelper<TAtomicStorageType, T>: ToReturnType<TAtomicStorageType, T>,
        *const TAtomicStorageType: AcquireLoad<TAtomicStorageType>,
    {
        <AsAtomicImplCastHelper<TAtomicStorageType, T> as ToReturnType<TAtomicStorageType, T>>::to_return_type(
            <*const TAtomicStorageType as AcquireLoad<TAtomicStorageType>>::acquire_load(Self::to_storage_addr_2::<T>(
                addr,
            )),
        )
    }

    #[inline]
    pub unsafe fn acquire_load<T: Copy, U: Copy>(addr: *mut T) -> T
    where
        U: ToReturnType<TAtomicStorageType, T>,
        *const TAtomicStorageType: AcquireLoad<TAtomicStorageType>,
    {
        <U as ToReturnType<TAtomicStorageType, T>>::to_return_type(<*const TAtomicStorageType as AcquireLoad<
            TAtomicStorageType,
        >>::acquire_load(Self::to_storage_addr::<T>(
            addr,
        )))
    }

    #[inline]
    pub unsafe fn relaxed_load<T: Copy>(addr: *const T) -> T
    where
        AsAtomicImplCastHelper<TAtomicStorageType, T>: ToReturnType<TAtomicStorageType, T>,
        *const TAtomicStorageType: RelaxedLoad<TAtomicStorageType>,
    {
        <AsAtomicImplCastHelper<TAtomicStorageType, T> as ToReturnType<TAtomicStorageType, T>>::to_return_type(
            <*const TAtomicStorageType as RelaxedLoad<TAtomicStorageType>>::relaxed_load(Self::to_storage_addr_2::<T>(
                addr,
            )),
        )
    }

    #[inline]
    pub unsafe fn release_store<T: Copy, U: Copy>(addr: *mut T, new_value: T)
    where
        *mut TAtomicStorageType: ReleaseStore<TAtomicStorageType>,
        U: ToStorageType<T, TAtomicStorageType>,
    {
        <*mut TAtomicStorageType as ReleaseStore<TAtomicStorageType>>::release_store(
            Self::to_storage_addr::<T>(addr),
            <U as ToStorageType<T, TAtomicStorageType>>::to_storage_type(new_value),
        );
    }

    #[inline]
    pub unsafe fn relaxed_store<T: Copy, U: Copy>(addr: *mut T, new_value: T)
    where
        *mut TAtomicStorageType: RelaxedStore<TAtomicStorageType>,
        U: ToStorageType<T, TAtomicStorageType>,
    {
        <*mut TAtomicStorageType as RelaxedStore<TAtomicStorageType>>::relaxed_store(
            Self::to_storage_addr::<T>(addr),
            <U as ToStorageType<T, TAtomicStorageType>>::to_storage_type(new_value),
        );
    }

    #[inline]
    pub unsafe fn relaxed_store_2(addr: *mut TAtomicStorageType, new_value: TAtomicStorageType)
    where
        *mut TAtomicStorageType: RelaxedStore<TAtomicStorageType>,
    {
        <*mut TAtomicStorageType as RelaxedStore<TAtomicStorageType>>::relaxed_store(addr, new_value);
    }

    #[inline]
    pub unsafe fn release_compare_and_swap<T: Copy, U: Copy>(addr: *mut T, old_value: T, new_value: T) -> T
    where
        U: ToReturnType<TAtomicStorageType, T> + ToStorageType<T, TAtomicStorageType>,
        *mut TAtomicStorageType: ReleaseCompareAndSwap<TAtomicStorageType>,
    {
        <U as ToReturnType<TAtomicStorageType, T>>::to_return_type(<*mut TAtomicStorageType as ReleaseCompareAndSwap<
            TAtomicStorageType,
        >>::release_compare_and_swap(
            Self::to_storage_addr::<T>(addr),
            <U as ToStorageType<T, TAtomicStorageType>>::to_storage_type(old_value),
            <U as ToStorageType<T, TAtomicStorageType>>::to_storage_type(new_value),
        ))
    }

    #[inline]
    pub unsafe fn relaxed_compare_and_swap<T: Copy>(addr: *mut T, old_value: T, new_value: T) -> T
    where
        AsAtomicImplCastHelper<TAtomicStorageType, T>:
            ToReturnType<TAtomicStorageType, T> + ToStorageType<T, TAtomicStorageType>,
        *mut TAtomicStorageType: RelaxedCompareAndSwap<TAtomicStorageType>,
    {
        <AsAtomicImplCastHelper<TAtomicStorageType, T> as ToReturnType<TAtomicStorageType, T>>::to_return_type(<*mut TAtomicStorageType as RelaxedCompareAndSwap<TAtomicStorageType>>::relaxed_compare_and_swap(Self::to_storage_addr::<T>(addr), <AsAtomicImplCastHelper<TAtomicStorageType, T> as ToStorageType<T, TAtomicStorageType>>::to_storage_type(old_value), <AsAtomicImplCastHelper<TAtomicStorageType, T> as ToStorageType<T, TAtomicStorageType>>::to_storage_type(new_value)))
    }

    #[inline]
    pub unsafe fn to_storage_addr<T: Copy>(value: *mut T) -> *mut TAtomicStorageType {
        value as *mut TAtomicStorageType
    }

    #[inline]
    pub unsafe fn to_storage_addr_2<T: Copy>(value: *const T) -> *const TAtomicStorageType {
        value as *const TAtomicStorageType
    }
}

impl AsAtomicImpl<isize> {
    #[inline]
    pub unsafe fn relaxed_load_usize(addr: *mut usize) -> usize {
        AsAtomicImplCastHelper::<isize, usize>::to_return_type(relaxed_load_isize(Self::to_storage_addr::<usize>(addr)))
    }

    #[inline]
    pub unsafe fn relaxed_load_typed_slots_chunk(addr: *mut *mut TypedSlotsChunk) -> *mut TypedSlotsChunk {
        AsAtomicImplCastHelperPtr::<*mut TypedSlotsChunk>::to_return_type(relaxed_load_isize(Self::to_storage_addr::<
            *mut TypedSlotsChunk,
        >(addr)))
    }

    #[inline]
    pub unsafe fn relaxed_fetch_or(addr: *mut usize, bits: usize) -> usize {
        AsAtomicImplCastHelper::<isize, usize>::to_return_type(relaxed_fetch_or(
            Self::to_storage_addr::<usize>(addr),
            AsAtomicImplCastHelper::<isize, usize>::to_storage_type(bits),
        ))
    }

    /// Atomically sets bits selected by the mask to the given value.
    /// Returns false if the bits are already set as needed.
    #[inline]
    pub unsafe fn relaxed_set_bits_with_mask(addr: *mut usize, bits: usize, mask: usize) -> bool {
        let mut old_value = Self::relaxed_load_usize(addr);
        let mut new_value: usize = 0;
        let mut old_value_before_cas: usize = 0;
        loop {
            if (old_value & mask) == bits {
                return false;
            }
            new_value = (old_value & !mask) | bits;
            old_value_before_cas = old_value;
            old_value = Self::relaxed_compare_and_swap::<usize>(addr, old_value, new_value);
            if old_value == old_value_before_cas {
                break;
            }
        }
        true
    }

    /// Atomically sets bits selected by the mask to 1. Returns false if the bits
    /// are already set as needed.
    #[inline]
    pub unsafe fn relaxed_set_bits(addr: *mut usize, mask: usize) -> bool {
        let old_value = Self::relaxed_load_usize(addr);
        if (old_value & mask) == mask {
            return false;
        }
        let old_value_before_fo = Self::relaxed_fetch_or(addr, mask);
        (old_value_before_fo | mask) != old_value_before_fo
    }

    #[inline]
    pub unsafe fn acquire_release_compare_and_swap<T: Copy, U: Copy>(addr: *mut T, old_value: T, new_value: T) -> T
    where
        U: ToReturnType<isize, T> + ToStorageType<T, isize>,
    {
        <U as ToReturnType<isize, T>>::to_return_type(acquire_release_compare_and_swap(
            Self::to_storage_addr::<T>(addr),
            <U as ToStorageType<T, isize>>::to_storage_type(old_value),
            <U as ToStorageType<T, isize>>::to_storage_type(new_value),
        ))
    }
}

pub trait ToStorageType<U, TAtomicStorageType>: Sized {
    unsafe fn to_storage_type(value: U) -> TAtomicStorageType;
}

#[cfg(feature = "unittests")]
impl ToStorageType<u8, i8> for AsAtomicImplCastHelper<i8, u8> {
    #[inline(always)]
    unsafe fn to_storage_type(value: u8) -> i8 { AsAtomicImplCastHelper::<i8, u8>::to_storage_type(value) }
}

impl ToStorageType<u32, i32> for AsAtomicImplCastHelper<i32, u32> {
    #[inline(always)]
    unsafe fn to_storage_type(value: u32) -> i32 { AsAtomicImplCastHelper::<i32, u32>::to_storage_type(value) }
}

impl ToStorageType<usize, isize> for AsAtomicImplCastHelper<isize, usize> {
    #[inline(always)]
    unsafe fn to_storage_type(value: usize) -> isize { AsAtomicImplCastHelper::<isize, usize>::to_storage_type(value) }
}

pub trait ToReturnType<TAtomicStorageType, U>: Sized {
    unsafe fn to_return_type(value: TAtomicStorageType) -> U;
}

#[cfg(feature = "unittests")]
impl ToReturnType<i8, u8> for AsAtomicImplCastHelper<i8, u8> {
    #[inline(always)]
    unsafe fn to_return_type(value: i8) -> u8 { AsAtomicImplCastHelper::<i8, u8>::to_return_type(value) }
}

impl ToReturnType<i32, u32> for AsAtomicImplCastHelper<i32, u32> {
    #[inline(always)]
    unsafe fn to_return_type(value: i32) -> u32 { AsAtomicImplCastHelper::<i32, u32>::to_return_type(value) }
}

impl ToReturnType<isize, usize> for AsAtomicImplCastHelper<isize, usize> {
    #[inline(always)]
    unsafe fn to_return_type(value: isize) -> usize { AsAtomicImplCastHelper::<isize, usize>::to_return_type(value) }
}

impl<T: Copy> ToStorageType<*mut T, isize> for AsAtomicImplCastHelperPtr<*mut T> {
    #[inline(always)]
    unsafe fn to_storage_type(value: *mut T) -> isize { AsAtomicImplCastHelperPtr::<*mut T>::to_storage_type(value) }
}

impl<T: Copy> ToReturnType<isize, *mut T> for AsAtomicImplCastHelperPtr<*mut T> {
    #[inline(always)]
    unsafe fn to_return_type(value: isize) -> *mut T { AsAtomicImplCastHelperPtr::<*mut T>::to_return_type(value) }
}

impl ToStorageType<StrongAlias<JSDispatchHandleAliasTag, u32>, i32> for AsAtomicImplCastHelperJSDispatchHandle {
    #[inline(always)]
    unsafe fn to_storage_type(value: StrongAlias<JSDispatchHandleAliasTag, u32>) -> i32 {
        AsAtomicImplCastHelperJSDispatchHandle::to_storage_type(value)
    }
}

/// Prefer using `std::atomic_ref<T>`.
#[inline(always)]
pub unsafe fn as_atomic_ptr(t: *mut i32) -> *mut AtomicI32 { t as *mut AtomicI32 }
