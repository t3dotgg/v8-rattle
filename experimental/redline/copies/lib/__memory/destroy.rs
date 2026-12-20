//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/destroy.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::copies::lib::__memory::allocator::{
    allocator_BuiltinGlobal, allocator_BuiltinType, allocator_DiscoveredApi, allocator_EnumList, allocator_ExploreArg,
    allocator_ExploreProbe, allocator_GenContext, allocator_Hit, allocator_JsonValue, allocator_OptionsBag,
    allocator_Rule, allocator_TargetFlagEntry, allocator_WasmSignature, allocator_pair_string_JsonValue,
};
use crate::experimental::redline::copies::lib::__memory::allocator_traits::{
    allocator_traits_allocator_BuiltinGlobal, allocator_traits_allocator_BuiltinType,
    allocator_traits_allocator_DiscoveredApi, allocator_traits_allocator_EnumList,
    allocator_traits_allocator_ExploreArg, allocator_traits_allocator_ExploreProbe,
    allocator_traits_allocator_GenContext, allocator_traits_allocator_Hit, allocator_traits_allocator_JsonValue,
    allocator_traits_allocator_OptionsBag, allocator_traits_allocator_Rule, allocator_traits_allocator_TargetFlagEntry,
    allocator_traits_allocator_WasmSignature, allocator_traits_allocator_pair_string_JsonValue,
};
use crate::experimental::redline::copies::lib::__utility::pair::pair_string_JsonValue;
use crate::experimental::redline::core_::environment::{BuiltinGlobal, BuiltinType, DiscoveredApi, EnumList, OptionsBag};
use crate::experimental::redline::engine::amplifier::Rule;
use crate::experimental::redline::engine::fuzzer::Fuzzer_TargetFlagEntry;
use crate::experimental::redline::generators::generator::GenContext;
use crate::experimental::redline::generators::wasm_module::WasmSignature;
use crate::experimental::redline::mutators::explore::{ExploreArg, ExploreProbe};
use crate::experimental::redline::mutators::probing::Hit;
use crate::lib::__thread::thread::thread;
use crate::src::copies::lib::__memory::allocator::allocator_thread;
use crate::src::copies::lib::__memory::allocator_traits::allocator_traits_allocator_thread;

// Destroy all elements in [__first, __last) from left to right using allocator destruction.
#[inline]
pub unsafe fn __allocator_destroy_allocator_Hit_Hit_ptr_Hit_ptr(
    __alloc: *mut allocator_Hit,
    mut __first: *mut Hit,
    __last: *mut Hit,
) {
    while __first != __last {
        allocator_traits_allocator_Hit::destroy_Hit_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Rule_Rule_ptr_Rule_ptr(
    __alloc: *mut allocator_Rule,
    mut __first: *mut Rule,
    __last: *mut Rule,
) {
    while __first != __last {
        allocator_traits_allocator_Rule::destroy_Rule_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_abe3(
    __alloc: *mut allocator_BuiltinGlobal,
    mut __first: *mut BuiltinGlobal,
    __last: *mut BuiltinGlobal,
) {
    while __first != __last {
        allocator_traits_allocator_BuiltinGlobal::destroy_BuiltinGlobal_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_f84a(
    __alloc: *mut allocator_BuiltinType,
    mut __first: *mut BuiltinType,
    __last: *mut BuiltinType,
) {
    while __first != __last {
        allocator_traits_allocator_BuiltinType::destroy_BuiltinType_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_533d(
    __alloc: *mut allocator_DiscoveredApi,
    mut __first: *mut DiscoveredApi,
    __last: *mut DiscoveredApi,
) {
    while __first != __last {
        allocator_traits_allocator_DiscoveredApi::destroy_DiscoveredApi_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_99f0(
    __alloc: *mut allocator_EnumList,
    mut __first: *mut EnumList,
    __last: *mut EnumList,
) {
    while __first != __last {
        allocator_traits_allocator_EnumList::destroy_EnumList_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_a687(
    __alloc: *mut allocator_ExploreArg,
    mut __first: *mut ExploreArg,
    __last: *mut ExploreArg,
) {
    while __first != __last {
        allocator_traits_allocator_ExploreArg::destroy_ExploreArg_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_f033(
    __alloc: *mut allocator_ExploreProbe,
    mut __first: *mut ExploreProbe,
    __last: *mut ExploreProbe,
) {
    while __first != __last {
        allocator_traits_allocator_ExploreProbe::destroy_ExploreProbe_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_5c9e(
    __alloc: *mut allocator_TargetFlagEntry,
    mut __first: *mut Fuzzer_TargetFlagEntry,
    __last: *mut Fuzzer_TargetFlagEntry,
) {
    while __first != __last {
        allocator_traits_allocator_TargetFlagEntry::destroy_TargetFlagEntry_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_e796(
    __alloc: *mut allocator_GenContext,
    mut __first: *mut GenContext,
    __last: *mut GenContext,
) {
    while __first != __last {
        allocator_traits_allocator_GenContext::destroy_GenContext_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_1db9(
    __alloc: *mut allocator_JsonValue,
    mut __first: *mut JsonValue,
    __last: *mut JsonValue,
) {
    while __first != __last {
        allocator_traits_allocator_JsonValue::destroy_JsonValue_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_7ea2(
    __alloc: *mut allocator_OptionsBag,
    mut __first: *mut OptionsBag,
    __last: *mut OptionsBag,
) {
    while __first != __last {
        allocator_traits_allocator_OptionsBag::destroy_OptionsBag_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_2b26(
    __alloc: *mut allocator_WasmSignature,
    mut __first: *mut WasmSignature,
    __last: *mut WasmSignature,
) {
    while __first != __last {
        allocator_traits_allocator_WasmSignature::destroy_WasmSignature_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_a0e0(
    __alloc: *mut allocator_pair_string_JsonValue,
    mut __first: *mut pair_string_JsonValue,
    __last: *mut pair_string_JsonValue,
) {
    while __first != __last {
        allocator_traits_allocator_pair_string_JsonValue::destroy_pair_string_JsonValue_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_thread_f992(
    __alloc: *mut allocator_thread,
    mut __first: *mut thread,
    __last: *mut thread,
) {
    while __first != __last {
        allocator_traits_allocator_thread::destroy_thread_0(*__alloc, __first);
        __first = __first.add(1);
    }
}
