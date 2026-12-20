//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/temp_value.h

use crate::experimental::fuzztests::modules_fuzztest::SourceModuleSpec;
use crate::lib::__memory::allocator::{allocator, allocator_string_view};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::temp_value::{__temp_value, __temp_value_string_view_45dd};
use crate::lib::json::value::Value;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_split_internal::Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{Module, RecursionGroup, SubType};

impl rt::Destroy for __temp_value<Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __temp_value<Value>) { __temp_value::<Value>::__Cr_dtor_fee4c(this) }
}

impl rt::Destroy for __temp_value<SourceModuleSpec> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __temp_value<SourceModuleSpec>) {
        __temp_value::<SourceModuleSpec>::__Cr_dtor_33edb(this)
    }
}

impl rt::Destroy for __temp_value<Module> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __temp_value<Module>) { __temp_value::<Module>::__Cr_dtor_53e5d(this) }
}

impl rt::Destroy for __temp_value<RecursionGroup> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __temp_value<RecursionGroup>) { __temp_value::<RecursionGroup>::__Cr_dtor_617f6(this) }
}

impl rt::Destroy for __temp_value<SubType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __temp_value<SubType>) { __temp_value::<SubType>::__Cr_dtor_15227(this) }
}

impl __temp_value<Value> {
    #[inline]
    pub unsafe fn ctor_Value(this: *mut Self, __alloc: *mut allocator<Value>, __args: *mut Value) {
        (*this).__a = __alloc;
        allocator_traits::<allocator<Value>>::construct_Value_Value_0(*(*this).__a, Self::__addr(this), __args);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_fee4c(this: *mut Self) {
        allocator_traits::<allocator<Value>>::destroy_Value_0(*(*this).__a, Self::__addr(this));
    }
}

impl __temp_value_string_view_45dd {
    #[inline]
    pub unsafe fn ctor_raw_view_ref(
        this: *mut Self,
        __alloc: *mut allocator_string_view,
        __args: Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
    ) {
        (*this).__a = __alloc;
        allocator_traits::<allocator_string_view>::construct_string_view_raw_view_ref_0(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }
}

impl __temp_value<SourceModuleSpec> {
    #[inline]
    pub unsafe fn ctor_SourceModuleSpec(
        this: *mut Self,
        __alloc: *mut allocator<SourceModuleSpec>,
        __args: *mut SourceModuleSpec,
    ) {
        (*this).__a = __alloc;
        allocator_traits::<allocator<SourceModuleSpec>>::construct_SourceModuleSpec_18b3(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_33edb(this: *mut Self) {
        allocator_traits::<allocator<SourceModuleSpec>>::destroy_SourceModuleSpec_0(*(*this).__a, Self::__addr(this));
    }
}

impl __temp_value<Module> {
    #[inline]
    pub unsafe fn ctor_Module(this: *mut Self, __alloc: *mut allocator<Module>, __args: *mut Module) {
        (*this).__a = __alloc;
        allocator_traits::<allocator<Module>>::construct_Module_Module_0(*(*this).__a, Self::__addr(this), __args);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_53e5d(this: *mut Self) {
        allocator_traits::<allocator<Module>>::destroy_Module_0(*(*this).__a, Self::__addr(this));
    }
}

impl __temp_value<RecursionGroup> {
    #[inline]
    pub unsafe fn ctor_RecursionGroup(
        this: *mut Self,
        __alloc: *mut allocator<RecursionGroup>,
        __args: *mut RecursionGroup,
    ) {
        (*this).__a = __alloc;
        allocator_traits::<allocator<RecursionGroup>>::construct_RecursionGroup_RecursionGroup_0(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_617f6(this: *mut Self) {
        allocator_traits::<allocator<RecursionGroup>>::destroy_RecursionGroup_0(*(*this).__a, Self::__addr(this));
    }
}

impl __temp_value<SubType> {
    #[inline]
    pub unsafe fn ctor_SubType(this: *mut Self, __alloc: *mut allocator<SubType>, __args: *mut SubType) {
        (*this).__a = __alloc;
        allocator_traits::<allocator<SubType>>::construct_SubType_SubType_0(*(*this).__a, Self::__addr(this), __args);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_15227(this: *mut Self) {
        allocator_traits::<allocator<SubType>>::destroy_SubType_0(*(*this).__a, Self::__addr(this));
    }
}
