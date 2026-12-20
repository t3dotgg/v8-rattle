//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/erase.h

use crate::lib::__algorithm::remove::{remove, remove_f599};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::{
    __Cr_vector_a38e9, vector_LargePage_ptr, vector_PooledPage, vector_PooledVirtualMemory, vector_String16,
    vector_WeakScriptHandle,
};
use crate::src::copies::lib::__algorithm::remove_if::{
    remove_if_09ab, remove_if_249f, remove_if_347e, remove_if_3fa8, remove_if_4f2d,
};
use crate::src::heap::large_page::LargePage;
use crate::src::heap::memory_pool::{
    MemoryPool_LargePagePoolImpl_Add_Lambda, MemoryPool_LargePagePoolImpl_ReleaseUpTo_Lambda,
    MemoryPool_PoolImpl_ReleaseUpTo_Lambda, MemoryPool_PooledVirtualMemory, PooledPage,
};
use crate::src::inspector::string_16::String16;
use crate::src::wasm::wasm_engine::{WasmEngine_GetOrCreateScript_Lambda, WeakScriptHandle};

#[inline]
pub unsafe fn erase<T: Copy>(__c: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>, __v: *const *mut T) -> usize {
    let old_size = __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::size(__c);
    __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::__Cr_erase_T_T_dadc1(
        __c,
        __wrap_iter::<*const *mut T>::new_T_56(remove::<T>(
            __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(__c),
            __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(__c),
            __v,
        )),
        __wrap_iter::<*const *mut T>::new_T_56(__Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(__c)),
    );
    old_size.wrapping_sub(__Cr_vector_a38e9::<*mut T, allocator<*mut T>>::size(__c))
}

#[inline]
pub unsafe fn erase_String16_4530(__c: *mut vector_String16, __v: *const String16) -> usize {
    let old_size = vector_String16::size(__c);
    vector_String16::erase___wrap_iter_const_String16_ptr(
        __c,
        __wrap_iter::<*const String16>::new_T_56(remove_f599(
            vector_String16::begin(__c),
            vector_String16::end(__c),
            __v,
        )),
        __wrap_iter::<*const String16>::new_T_56(vector_String16::end(__c)),
    );
    old_size.wrapping_sub(vector_String16::size(__c))
}

#[inline]
pub unsafe fn erase_if_LargePage_ptr_5946(
    __c: *mut vector_LargePage_ptr,
    __pred: MemoryPool_LargePagePoolImpl_Add_Lambda,
) -> usize {
    let old_size = vector_LargePage_ptr::size(__c);
    vector_LargePage_ptr::__Cr_erase_T_T_dadc1(
        __c,
        __wrap_iter::<*const *mut LargePage>::new_T_56(remove_if_249f(
            vector_LargePage_ptr::begin(__c),
            vector_LargePage_ptr::end(__c),
            __pred,
        )),
        __wrap_iter::<*const *mut LargePage>::new_T_56(vector_LargePage_ptr::end(__c)),
    );
    old_size.wrapping_sub(vector_LargePage_ptr::size(__c))
}

#[inline]
pub unsafe fn erase_if_21cf(
    __c: *mut vector_PooledVirtualMemory,
    __pred: MemoryPool_PoolImpl_ReleaseUpTo_Lambda<MemoryPool_PooledVirtualMemory>,
) -> usize {
    let old_size = vector_PooledVirtualMemory::size(__c);
    vector_PooledVirtualMemory::erase___wrap_iter_const_PooledVirtualMemory_ptr(
        __c,
        __wrap_iter::<*const MemoryPool_PooledVirtualMemory>::new_T_56(remove_if_3fa8(
            vector_PooledVirtualMemory::begin(__c),
            vector_PooledVirtualMemory::end(__c),
            __pred,
        )),
        __wrap_iter::<*const MemoryPool_PooledVirtualMemory>::new_T_56(vector_PooledVirtualMemory::end(__c)),
    );
    old_size.wrapping_sub(vector_PooledVirtualMemory::size(__c))
}

#[inline]
pub unsafe fn erase_if_PooledPage_78ec(
    __c: *mut vector_PooledPage,
    __pred: MemoryPool_PoolImpl_ReleaseUpTo_Lambda<PooledPage>,
) -> usize {
    let old_size = vector_PooledPage::size(__c);
    vector_PooledPage::erase___wrap_iter_const_PooledPage_ptr___wrap_iter_co(
        __c,
        __wrap_iter::<*const PooledPage>::new_T_56(remove_if_347e(
            vector_PooledPage::begin(__c),
            vector_PooledPage::end(__c),
            __pred,
        )),
        __wrap_iter::<*const PooledPage>::new_T_56(vector_PooledPage::end(__c)),
    );
    old_size.wrapping_sub(vector_PooledPage::size(__c))
}

#[inline]
pub unsafe fn erase_if_PooledPage_640c(
    __c: *mut vector_PooledPage,
    __pred: MemoryPool_LargePagePoolImpl_ReleaseUpTo_Lambda,
) -> usize {
    let old_size = vector_PooledPage::size(__c);
    vector_PooledPage::erase___wrap_iter_const_PooledPage_ptr___wrap_iter_co(
        __c,
        __wrap_iter::<*const PooledPage>::new_T_56(remove_if_4f2d(
            vector_PooledPage::begin(__c),
            vector_PooledPage::end(__c),
            __pred,
        )),
        __wrap_iter::<*const PooledPage>::new_T_56(vector_PooledPage::end(__c)),
    );
    old_size.wrapping_sub(vector_PooledPage::size(__c))
}

#[inline]
pub unsafe fn erase_if_WeakScriptHandle_69d4(
    __c: *mut vector_WeakScriptHandle,
    __pred: WasmEngine_GetOrCreateScript_Lambda,
) -> usize {
    let old_size = vector_WeakScriptHandle::size(__c);
    vector_WeakScriptHandle::erase___wrap_iter_const_WeakScriptHandle_ptr(
        __c,
        __wrap_iter::<*const WeakScriptHandle>::new_T_56(remove_if_09ab(
            vector_WeakScriptHandle::begin(__c),
            vector_WeakScriptHandle::end(__c),
            __pred,
        )),
        __wrap_iter::<*const WeakScriptHandle>::new_T_56(vector_WeakScriptHandle::end(__c)),
    );
    old_size.wrapping_sub(vector_WeakScriptHandle::size(__c))
}
