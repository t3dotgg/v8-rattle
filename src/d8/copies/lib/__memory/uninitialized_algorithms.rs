// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/uninitialized_algorithms.h

use crate::include::v8_persistent_handle::{Global_SharedArrayBuffer, Global_WasmModuleObject};
use crate::lib::__memory::shared_ptr::__Cr_shared_ptr_BackingStore_e6e27;
use crate::src::copies::lib::__memory::allocator::__Cr_allocator_shared_ptr_BackingStore_65a1d;
use crate::src::copies::lib::__memory::allocator_traits::allocator_traits_3ff8;
use crate::src::copies::lib::__memory::pointer_traits::__Cr___to_address_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr_141_ac09b;
use crate::src::d8::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_4848, __rewrap_iter_9d30, __unwrap_iter_4d9f, __unwrap_iter_f061,
};
use crate::src::d8::copies::lib::__algorithm::unwrap_range::{__unwrap_range_1034, __unwrap_range_92a7};
use crate::src::d8::copies::lib::__memory::allocator::{
    allocator_31fa, allocator_80aa, allocator_BundlePart, allocator_ExecutionItem, allocator_Global_SharedArrayBuffer,
    allocator_Global_WasmModuleObject, allocator_Realm, allocator_bd96, allocator_pair_string_Counter_ptr,
    allocator_shared_ptr_AsyncHooksWrap, allocator_unique_ptr_SerializationData,
};
use crate::src::d8::copies::lib::__memory::allocator_traits::{
    allocator_traits_5125, allocator_traits_706b, allocator_traits_9496, allocator_traits_allocator_BundlePart,
    allocator_traits_allocator_ExecutionItem, allocator_traits_allocator_Realm, allocator_traits_be4d,
    allocator_traits_f8da,
};
use crate::src::d8::copies::lib::__memory::destroy::{
    __allocator_destroy_22bb, __allocator_destroy_2d1c, __allocator_destroy_7e2d,
    __allocator_destroy_allocator_Realm_e938, __allocator_destroy_b942, __allocator_destroy_d1cb,
    __allocator_destroy_f8b8,
};
use crate::src::d8::copies::lib::__memory::pointer_traits::{
    __to_address_2844, __to_address_49cd, __to_address_BundlePart, __to_address_ExecutionItem,
    __to_address_Global_SharedArrayBuffer, __to_address_Global_WasmModuleObject, __to_address_Realm, __to_address_d4de,
    __to_address_pair_string_Counter_ptr, __to_address_shared_ptr_AsyncHooksWrap,
    __to_address_unique_ptr_SerializationData,
};
use crate::src::d8::copies::lib::__memory::shared_ptr::shared_ptr_AsyncHooksWrap;
use crate::src::d8::copies::lib::__memory::unique_ptr::unique_ptr_SerializationData;
use crate::src::d8::copies::lib::__utility::exception_guard::{
    __exception_guard_noexceptions_14b4, __exception_guard_noexceptions_16c8, __exception_guard_noexceptions_5555,
    __exception_guard_noexceptions_6b2b, __exception_guard_noexceptions_6e9a, __exception_guard_noexceptions_90c4,
    __exception_guard_noexceptions_b18c, __exception_guard_noexceptions_c6f3, __exception_guard_noexceptions_d065,
    __make_exception_guard_0e61, __make_exception_guard_245a, __make_exception_guard_2714, __make_exception_guard_5200,
    __make_exception_guard_6553, __make_exception_guard_6d5d, __make_exception_guard_9766, __make_exception_guard_cef1,
    __make_exception_guard_df39,
};
use crate::src::d8::copies::lib::__utility::pair::{pair_Global_String__Global_Module, pair_string_Counter_ptr};
use crate::src::d8::copies::lib::map::__map_iterator_fbf0;
use crate::src::d8::copies::lib::tuple::tuple_Global_Promise_67ea;
use crate::src::d8::copies::lib::unordered_map::{__hash_map_iterator_a77a, op_eq};
use crate::src::d8::d8::{BundlePart, Realm, TryExecuteBundle_ExecutionItem};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_673d {
    pub __alloc_: *mut allocator_ExecutionItem,
    pub __first_: *mut *mut TryExecuteBundle_ExecutionItem,
    pub __last_: *mut *mut TryExecuteBundle_ExecutionItem,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_a10d {
    pub __alloc_: *mut allocator_pair_string_Counter_ptr,
    pub __first_: *mut *mut pair_string_Counter_ptr,
    pub __last_: *mut *mut pair_string_Counter_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_b120 {
    pub __alloc_: *mut allocator_bd96,
    pub __first_: *mut *mut pair_Global_String__Global_Module,
    pub __last_: *mut *mut pair_Global_String__Global_Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_3e17 {
    pub __alloc_: *mut __Cr_allocator_shared_ptr_BackingStore_65a1d,
    pub __first_: *mut *mut __Cr_shared_ptr_BackingStore_e6e27,
    pub __last_: *mut *mut __Cr_shared_ptr_BackingStore_e6e27,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_8ad0 {
    pub __alloc_: *mut allocator_80aa,
    pub __first_: *mut *mut tuple_Global_Promise_67ea,
    pub __last_: *mut *mut tuple_Global_Promise_67ea,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_50d9 {
    pub __alloc_: *mut allocator_BundlePart,
    pub __first_: *mut *mut BundlePart,
    pub __last_: *mut *mut BundlePart,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_c4bc {
    pub __alloc_: *mut allocator_Global_SharedArrayBuffer,
    pub __first_: *mut *mut Global_SharedArrayBuffer,
    pub __last_: *mut *mut Global_SharedArrayBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_a04a {
    pub __alloc_: *mut allocator_Global_WasmModuleObject,
    pub __first_: *mut *mut Global_WasmModuleObject,
    pub __last_: *mut *mut Global_WasmModuleObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_Realm_Realm_ptr {
    pub __alloc_: *mut allocator_Realm,
    pub __first_: *mut *mut Realm,
    pub __last_: *mut *mut Realm,
}

impl _AllocatorDestroyRangeReverse_673d {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_ExecutionItem,
        __first: *mut *mut TryExecuteBundle_ExecutionItem,
        __last: *mut *mut TryExecuteBundle_ExecutionItem,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_a10d {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_pair_string_Counter_ptr,
        __first: *mut *mut pair_string_Counter_ptr,
        __last: *mut *mut pair_string_Counter_ptr,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_b120 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_bd96,
        __first: *mut *mut pair_Global_String__Global_Module,
        __last: *mut *mut pair_Global_String__Global_Module,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_3e17 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_shared_ptr_BackingStore_65a1d,
        __first: *mut *mut __Cr_shared_ptr_BackingStore_e6e27,
        __last: *mut *mut __Cr_shared_ptr_BackingStore_e6e27,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_8ad0 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_80aa,
        __first: *mut *mut tuple_Global_Promise_67ea,
        __last: *mut *mut tuple_Global_Promise_67ea,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_50d9 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_BundlePart,
        __first: *mut *mut BundlePart,
        __last: *mut *mut BundlePart,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_c4bc {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Global_SharedArrayBuffer,
        __first: *mut *mut Global_SharedArrayBuffer,
        __last: *mut *mut Global_SharedArrayBuffer,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_a04a {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Global_WasmModuleObject,
        __first: *mut *mut Global_WasmModuleObject,
        __last: *mut *mut Global_WasmModuleObject,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_Realm_Realm_ptr {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_Realm, __first: *mut *mut Realm, __last: *mut *mut Realm) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
//
// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_6892(
    __alloc: *mut allocator_pair_string_Counter_ptr,
    mut __first1: __hash_map_iterator_a77a,
    __last1: __hash_map_iterator_a77a,
    mut __first2: *mut pair_string_Counter_ptr,
) -> *mut pair_string_Counter_ptr {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_6e9a);
    __make_exception_guard_cef1(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_a10d::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while !op_eq(__first1, __last1) {
        allocator_traits_f8da::construct_1b25(
            *__alloc,
            __to_address_pair_string_Counter_ptr(__first2),
            __first1.op_deref(),
        );
        __hash_map_iterator_a77a::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_6e9a::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_c36d(
    __alloc: *mut __Cr_allocator_shared_ptr_BackingStore_65a1d,
    mut __first1: *const __Cr_shared_ptr_BackingStore_e6e27,
    __last1: *const __Cr_shared_ptr_BackingStore_e6e27,
    mut __first2: *mut __Cr_shared_ptr_BackingStore_e6e27,
) -> *mut __Cr_shared_ptr_BackingStore_e6e27 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_c6f3);
    __make_exception_guard_5200(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_3e17::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_3ff8::construct_b5c2(
            *__alloc,
            __Cr___to_address_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr_141_ac09b(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_c6f3::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_49dd(
    __alloc: *mut allocator_pair_string_Counter_ptr,
    __first1: __hash_map_iterator_a77a,
    __last1: __hash_map_iterator_a77a,
    __first2: *mut pair_string_Counter_ptr,
) -> *mut pair_string_Counter_ptr {
    let unwrapped_range = __unwrap_range_92a7(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_6892(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_f061(__first2),
    );
    __rewrap_iter_4848(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0f94(
    __alloc: *mut __Cr_allocator_shared_ptr_BackingStore_65a1d,
    __first1: *const __Cr_shared_ptr_BackingStore_e6e27,
    __last1: *const __Cr_shared_ptr_BackingStore_e6e27,
    __first2: *mut __Cr_shared_ptr_BackingStore_e6e27,
) -> *mut __Cr_shared_ptr_BackingStore_e6e27 {
    let unwrapped_range = __unwrap_range_1034(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_c36d(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_4d9f(__first2),
    );
    __rewrap_iter_9d30(__first2, result)
}

// __uninitialized_allocator_relocate relocates the objects in [__first, __last) into __result.
// Relocation means that the objects in [__first, __last) are placed into __result as-if by move-construct and destroy,
// except that the move constructor and destructor may never be called if they are known to be equivalent to a memcpy.
//
// Preconditions:  __result doesn't contain any objects and [__first, __last) contains objects
// Postconditions: __result contains the objects from [__first, __last) and
//                 [__first, __last) doesn't contain any objects
//
// The strong exception guarantee is provided if any of the following are true:
// - is_nothrow_move_constructible<_ValueType>
// - is_copy_constructible<_ValueType>
// - __is_trivially_relocatable_v<_ValueType>
#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5264(
    __alloc: *mut allocator_ExecutionItem,
    __first: *mut TryExecuteBundle_ExecutionItem,
    __last: *mut TryExecuteBundle_ExecutionItem,
    mut __result: *mut TryExecuteBundle_ExecutionItem,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_d065);
        __make_exception_guard_2714(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_673d::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_ExecutionItem::construct_ExecutionItem_ExecutionItem_0(
                *__alloc,
                __to_address_ExecutionItem(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_d065::__complete(&raw mut guard);
        __allocator_destroy_b942(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e5b3(
    __alloc: *mut allocator_31fa,
    __first: *mut __map_iterator_fbf0,
    __last: *mut __map_iterator_fbf0,
    __result: *mut __map_iterator_fbf0,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_2844(__result) as *mut rt::c_void,
        __to_address_2844(__first) as *const rt::c_void,
        size_of::<__map_iterator_fbf0>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7cd9(
    __alloc: *mut allocator_bd96,
    __first: *mut pair_Global_String__Global_Module,
    __last: *mut pair_Global_String__Global_Module,
    mut __result: *mut pair_Global_String__Global_Module,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_6b2b);
        __make_exception_guard_9766(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_b120::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_9496::construct_104f(*__alloc, __to_address_d4de(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_6b2b::__complete(&raw mut guard);
        __allocator_destroy_2d1c(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_82ae(
    __alloc: *mut allocator_shared_ptr_AsyncHooksWrap,
    __first: *mut shared_ptr_AsyncHooksWrap,
    __last: *mut shared_ptr_AsyncHooksWrap,
    __result: *mut shared_ptr_AsyncHooksWrap,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_shared_ptr_AsyncHooksWrap(__result) as *mut rt::c_void,
        __to_address_shared_ptr_AsyncHooksWrap(__first) as *const rt::c_void,
        size_of::<shared_ptr_AsyncHooksWrap>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3945(
    __alloc: *mut allocator_80aa,
    __first: *mut tuple_Global_Promise_67ea,
    __last: *mut tuple_Global_Promise_67ea,
    mut __result: *mut tuple_Global_Promise_67ea,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_b18c);
        __make_exception_guard_0e61(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_8ad0::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_706b::construct_3221(*__alloc, __to_address_49cd(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_b18c::__complete(&raw mut guard);
        __allocator_destroy_7e2d(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_712f(
    __alloc: *mut allocator_unique_ptr_SerializationData,
    __first: *mut unique_ptr_SerializationData,
    __last: *mut unique_ptr_SerializationData,
    __result: *mut unique_ptr_SerializationData,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_SerializationData(__result) as *mut rt::c_void,
        __to_address_unique_ptr_SerializationData(__first) as *const rt::c_void,
        size_of::<unique_ptr_SerializationData>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d7f3(
    __alloc: *mut allocator_BundlePart,
    __first: *mut BundlePart,
    __last: *mut BundlePart,
    mut __result: *mut BundlePart,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_16c8);
        __make_exception_guard_6553(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_50d9::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_BundlePart::construct_BundlePart_BundlePart_0(
                *__alloc,
                __to_address_BundlePart(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_16c8::__complete(&raw mut guard);
        __allocator_destroy_d1cb(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2202(
    __alloc: *mut allocator_Global_SharedArrayBuffer,
    __first: *mut Global_SharedArrayBuffer,
    __last: *mut Global_SharedArrayBuffer,
    mut __result: *mut Global_SharedArrayBuffer,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_14b4);
        __make_exception_guard_6d5d(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_c4bc::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_5125::construct_a8d8(*__alloc, __to_address_Global_SharedArrayBuffer(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_14b4::__complete(&raw mut guard);
        __allocator_destroy_22bb(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_211a(
    __alloc: *mut allocator_Global_WasmModuleObject,
    __first: *mut Global_WasmModuleObject,
    __last: *mut Global_WasmModuleObject,
    mut __result: *mut Global_WasmModuleObject,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_90c4);
        __make_exception_guard_245a(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_a04a::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_be4d::construct_5faa(*__alloc, __to_address_Global_WasmModuleObject(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_90c4::__complete(&raw mut guard);
        __allocator_destroy_f8b8(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Realm_Realm_ptr(
    __alloc: *mut allocator_Realm,
    __first: *mut Realm,
    __last: *mut Realm,
    mut __result: *mut Realm,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_5555);
        __make_exception_guard_df39(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Realm_Realm_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Realm::construct_Realm_Realm_0(*__alloc, __to_address_Realm(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_5555::__complete(&raw mut guard);
        __allocator_destroy_allocator_Realm_e938(__alloc, __first, __last);
    }
}
