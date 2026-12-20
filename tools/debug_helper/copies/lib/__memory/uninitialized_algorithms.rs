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

use crate::src::objects::instance_type::InstanceType;
use crate::tools::debug_helper::copies::lib::__memory::allocator::{
    allocator_InstanceType, allocator_ObjectProperty_ptr, allocator_StructProperty_ptr, allocator_TypedObject,
    allocator_unique_ptr_ObjectProperty, allocator_unique_ptr_StructProperty,
};
use crate::tools::debug_helper::copies::lib::__memory::allocator_traits::allocator_traits_allocator_TypedObject;
use crate::tools::debug_helper::copies::lib::__memory::destroy::__allocator_destroy_6f92;
use crate::tools::debug_helper::copies::lib::__memory::pointer_traits::{
    __to_address_InstanceType, __to_address_ObjectProperty_ptr, __to_address_StructProperty_ptr,
    __to_address_TypedObject, __to_address_unique_ptr_ObjectProperty, __to_address_unique_ptr_StructProperty,
};
use crate::tools::debug_helper::copies::lib::__memory::unique_ptr::{unique_ptr_ObjectProperty, unique_ptr_StructProperty};
use crate::tools::debug_helper::copies::lib::__utility::exception_guard::{
    __exception_guard_noexceptions_c333, __make_exception_guard_6dc8,
};
use crate::tools::debug_helper::debug_helper::{ObjectProperty, StructProperty};
use crate::tools::debug_helper::get_object_properties::TypedObject;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_7794 {
    pub __alloc_: *mut allocator_TypedObject,
    pub __first_: *mut *mut TypedObject,
    pub __last_: *mut *mut TypedObject,
}

impl _AllocatorDestroyRangeReverse_7794 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_TypedObject,
        __first: *mut *mut TypedObject,
        __last: *mut *mut TypedObject,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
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
pub unsafe fn __uninitialized_allocator_relocate_f5f6(
    __alloc: *mut allocator_unique_ptr_ObjectProperty,
    __first: *mut unique_ptr_ObjectProperty,
    __last: *mut unique_ptr_ObjectProperty,
    __result: *mut unique_ptr_ObjectProperty,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_ObjectProperty(__result) as *mut rt::c_void,
        __to_address_unique_ptr_ObjectProperty(__first) as *const rt::c_void,
        size_of::<unique_ptr_ObjectProperty>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_23f2(
    __alloc: *mut allocator_unique_ptr_StructProperty,
    __first: *mut unique_ptr_StructProperty,
    __last: *mut unique_ptr_StructProperty,
    __result: *mut unique_ptr_StructProperty,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_StructProperty(__result) as *mut rt::c_void,
        __to_address_unique_ptr_StructProperty(__first) as *const rt::c_void,
        size_of::<unique_ptr_StructProperty>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_274f(
    __alloc: *mut allocator_ObjectProperty_ptr,
    __first: *mut *mut ObjectProperty,
    __last: *mut *mut ObjectProperty,
    __result: *mut *mut ObjectProperty,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ObjectProperty_ptr(__result) as *mut rt::c_void,
        __to_address_ObjectProperty_ptr(__first) as *const rt::c_void,
        size_of::<*mut ObjectProperty>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a96a(
    __alloc: *mut allocator_StructProperty_ptr,
    __first: *mut *mut StructProperty,
    __last: *mut *mut StructProperty,
    __result: *mut *mut StructProperty,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_StructProperty_ptr(__result) as *mut rt::c_void,
        __to_address_StructProperty_ptr(__first) as *const rt::c_void,
        size_of::<*mut StructProperty>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c72b(
    __alloc: *mut allocator_InstanceType,
    __first: *mut InstanceType,
    __last: *mut InstanceType,
    __result: *mut InstanceType,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_InstanceType(__result) as *mut rt::c_void,
        __to_address_InstanceType(__first) as *const rt::c_void,
        size_of::<InstanceType>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7d4e(
    __alloc: *mut allocator_TypedObject,
    __first: *mut TypedObject,
    __last: *mut TypedObject,
    mut __result: *mut TypedObject,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_c333);
        __make_exception_guard_6dc8(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_7794::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_TypedObject::construct_TypedObject_TypedObject_0(
                *__alloc,
                __to_address_TypedObject(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_c333::__complete(&raw mut guard);
        __allocator_destroy_6f92(__alloc, __first, __last);
    }
}
