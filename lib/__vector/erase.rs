//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/erase.h

use crate::lib::__algorithm::remove::{remove_0cb3, remove_9572, remove_f599};
use crate::src::copies::lib::__algorithm::remove_if::{
    remove_if_09ab, remove_if_249f, remove_if_347e, remove_if_3fa8, remove_if_4f2d,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_2228, __wrap_iter_const_LargePage_ptr_ptr, __wrap_iter_const_PooledPage_ptr,
    __wrap_iter_const_PooledVirtualMemory_ptr, __wrap_iter_const_Sampler_ptr_ptr, __wrap_iter_const_String16_ptr,
    __wrap_iter_const_WeakScriptHandle_ptr,
};
use crate::src::copies::lib::__vector::vector::{
    vector_HeapObjectAllocationTracker_ptr, vector_LargePage_ptr, vector_PooledPage, vector_PooledVirtualMemory,
    vector_Sampler_ptr, vector_String16, vector_WeakScriptHandle,
};
use crate::src::heap::heap::HeapObjectAllocationTracker;
use crate::src::heap::memory_pool::{
    MemoryPool_LargePagePoolImpl_Add_Lambda, MemoryPool_LargePagePoolImpl_ReleaseUpTo_Lambda,
    MemoryPool_PoolImpl_PooledPage_ReleaseUpTo_Lambda, MemoryPool_PoolImpl_PooledVirtualMemory_ReleaseUpTo_Lambda,
};
use crate::src::inspector::string_16::String16;
use crate::src::libsampler::sampler::Sampler;
use crate::src::wasm::wasm_engine::WasmEngine_GetOrCreateScript_Lambda;

#[inline]
pub unsafe fn erase_66de(
    __c: *mut vector_HeapObjectAllocationTracker_ptr,
    __v: *const *mut HeapObjectAllocationTracker,
) -> usize {
    let old_size = vector_HeapObjectAllocationTracker_ptr::size(__c);
    vector_HeapObjectAllocationTracker_ptr::erase(
        __c,
        __wrap_iter_2228::new_bef6(remove_0cb3(
            vector_HeapObjectAllocationTracker_ptr::begin(__c),
            vector_HeapObjectAllocationTracker_ptr::end(__c),
            __v,
        )),
        __wrap_iter_2228::new_bef6(vector_HeapObjectAllocationTracker_ptr::end(__c)),
    );
    old_size.wrapping_sub(vector_HeapObjectAllocationTracker_ptr::size(__c))
}

#[inline]
pub unsafe fn erase_Sampler_ptr_4130(__c: *mut vector_Sampler_ptr, __v: *const *mut Sampler) -> usize {
    let old_size = vector_Sampler_ptr::size(__c);
    vector_Sampler_ptr::erase(
        __c,
        __wrap_iter_const_Sampler_ptr_ptr::new_Sampler_ptr_ptr_0(remove_9572(
            vector_Sampler_ptr::begin(__c),
            vector_Sampler_ptr::end(__c),
            __v,
        )),
        __wrap_iter_const_Sampler_ptr_ptr::new_Sampler_ptr_ptr_0(vector_Sampler_ptr::end(__c)),
    );
    old_size.wrapping_sub(vector_Sampler_ptr::size(__c))
}

#[inline]
pub unsafe fn erase_String16_4530(__c: *mut vector_String16, __v: *const String16) -> usize {
    let old_size = vector_String16::size(__c);
    vector_String16::erase(
        __c,
        __wrap_iter_const_String16_ptr::new_String16_ptr_0(remove_f599(
            vector_String16::begin(__c),
            vector_String16::end(__c),
            __v,
        )),
        __wrap_iter_const_String16_ptr::new_String16_ptr_0(vector_String16::end(__c)),
    );
    old_size.wrapping_sub(vector_String16::size(__c))
}

#[inline]
pub unsafe fn erase_if_LargePage_ptr_5946(
    __c: *mut vector_LargePage_ptr,
    __pred: MemoryPool_LargePagePoolImpl_Add_Lambda,
) -> usize {
    let old_size = vector_LargePage_ptr::size(__c);
    vector_LargePage_ptr::erase(
        __c,
        __wrap_iter_const_LargePage_ptr_ptr::new_LargePage_ptr_ptr_0(remove_if_249f(
            vector_LargePage_ptr::begin(__c),
            vector_LargePage_ptr::end(__c),
            __pred,
        )),
        __wrap_iter_const_LargePage_ptr_ptr::new_LargePage_ptr_ptr_0(vector_LargePage_ptr::end(__c)),
    );
    old_size.wrapping_sub(vector_LargePage_ptr::size(__c))
}

#[inline]
pub unsafe fn erase_if_21cf(
    __c: *mut vector_PooledVirtualMemory,
    __pred: MemoryPool_PoolImpl_PooledVirtualMemory_ReleaseUpTo_Lambda,
) -> usize {
    let old_size = vector_PooledVirtualMemory::size(__c);
    vector_PooledVirtualMemory::erase(
        __c,
        __wrap_iter_const_PooledVirtualMemory_ptr::new_PooledVirtualMemory_ptr_0(remove_if_3fa8(
            vector_PooledVirtualMemory::begin(__c),
            vector_PooledVirtualMemory::end(__c),
            __pred,
        )),
        __wrap_iter_const_PooledVirtualMemory_ptr::new_PooledVirtualMemory_ptr_0(vector_PooledVirtualMemory::end(__c)),
    );
    old_size.wrapping_sub(vector_PooledVirtualMemory::size(__c))
}

#[inline]
pub unsafe fn erase_if_PooledPage_78ec(
    __c: *mut vector_PooledPage,
    __pred: MemoryPool_PoolImpl_PooledPage_ReleaseUpTo_Lambda,
) -> usize {
    let old_size = vector_PooledPage::size(__c);
    vector_PooledPage::erase___wrap_iter_const_PooledPage_ptr(
        __c,
        __wrap_iter_const_PooledPage_ptr::new_PooledPage_ptr_0(remove_if_347e(
            vector_PooledPage::begin(__c),
            vector_PooledPage::end(__c),
            __pred,
        )),
        __wrap_iter_const_PooledPage_ptr::new_PooledPage_ptr_0(vector_PooledPage::end(__c)),
    );
    old_size.wrapping_sub(vector_PooledPage::size(__c))
}

#[inline]
pub unsafe fn erase_if_PooledPage_640c(
    __c: *mut vector_PooledPage,
    __pred: MemoryPool_LargePagePoolImpl_ReleaseUpTo_Lambda,
) -> usize {
    let old_size = vector_PooledPage::size(__c);
    vector_PooledPage::erase___wrap_iter_const_PooledPage_ptr(
        __c,
        __wrap_iter_const_PooledPage_ptr::new_PooledPage_ptr_0(remove_if_4f2d(
            vector_PooledPage::begin(__c),
            vector_PooledPage::end(__c),
            __pred,
        )),
        __wrap_iter_const_PooledPage_ptr::new_PooledPage_ptr_0(vector_PooledPage::end(__c)),
    );
    old_size.wrapping_sub(vector_PooledPage::size(__c))
}

#[inline]
pub unsafe fn erase_if_WeakScriptHandle_69d4(
    __c: *mut vector_WeakScriptHandle,
    __pred: WasmEngine_GetOrCreateScript_Lambda,
) -> usize {
    let old_size = vector_WeakScriptHandle::size(__c);
    vector_WeakScriptHandle::erase(
        __c,
        __wrap_iter_const_WeakScriptHandle_ptr::new_WeakScriptHandle_ptr_0(remove_if_09ab(
            vector_WeakScriptHandle::begin(__c),
            vector_WeakScriptHandle::end(__c),
            __pred,
        )),
        __wrap_iter_const_WeakScriptHandle_ptr::new_WeakScriptHandle_ptr_0(vector_WeakScriptHandle::end(__c)),
    );
    old_size.wrapping_sub(vector_WeakScriptHandle::size(__c))
}
