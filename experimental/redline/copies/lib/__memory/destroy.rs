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
use crate::experimental::redline::core_::environment::{BuiltinGlobal, BuiltinType, DiscoveredApi, EnumList, OptionsBag};
use crate::experimental::redline::engine::amplifier::Rule;
use crate::experimental::redline::engine::fuzzer::Fuzzer_TargetFlagEntry;
use crate::experimental::redline::generators::generator::GenContext;
use crate::experimental::redline::generators::wasm_module::WasmSignature;
use crate::experimental::redline::mutators::explore::{ExploreArg, ExploreProbe};
use crate::experimental::redline::mutators::probing::Hit;
use crate::lib::__memory::allocator::{__Cr_allocator_pair_string_JsonValue_bb81d, allocator};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__thread::thread::thread;
use crate::lib::__utility::pair::pair;
use crate::lib::string::string;

/// Destroy all elements in [__first, __last) from left to right using allocator destruction.
#[inline]
pub unsafe fn __allocator_destroy_allocator_Hit_Hit_ptr_Hit_ptr(
    __alloc: *mut allocator<Hit>,
    mut __first: *mut Hit,
    __last: *mut Hit,
) {
    while __first != __last {
        allocator_traits::<allocator<Hit>>::destroy_Hit_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Rule_Rule_ptr_Rule_ptr(
    __alloc: *mut allocator<Rule>,
    mut __first: *mut Rule,
    __last: *mut Rule,
) {
    while __first != __last {
        allocator_traits::<allocator<Rule>>::destroy_Rule_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_abe3(
    __alloc: *mut allocator<BuiltinGlobal>,
    mut __first: *mut BuiltinGlobal,
    __last: *mut BuiltinGlobal,
) {
    while __first != __last {
        allocator_traits::<allocator<BuiltinGlobal>>::destroy_BuiltinGlobal_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_f84a(
    __alloc: *mut allocator<BuiltinType>,
    mut __first: *mut BuiltinType,
    __last: *mut BuiltinType,
) {
    while __first != __last {
        allocator_traits::<allocator<BuiltinType>>::destroy_BuiltinType_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_533d(
    __alloc: *mut allocator<DiscoveredApi>,
    mut __first: *mut DiscoveredApi,
    __last: *mut DiscoveredApi,
) {
    while __first != __last {
        allocator_traits::<allocator<DiscoveredApi>>::destroy_DiscoveredApi_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_99f0(
    __alloc: *mut allocator<EnumList>,
    mut __first: *mut EnumList,
    __last: *mut EnumList,
) {
    while __first != __last {
        allocator_traits::<allocator<EnumList>>::destroy_EnumList_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_a687(
    __alloc: *mut allocator<ExploreArg>,
    mut __first: *mut ExploreArg,
    __last: *mut ExploreArg,
) {
    while __first != __last {
        allocator_traits::<allocator<ExploreArg>>::destroy_ExploreArg_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_f033(
    __alloc: *mut allocator<ExploreProbe>,
    mut __first: *mut ExploreProbe,
    __last: *mut ExploreProbe,
) {
    while __first != __last {
        allocator_traits::<allocator<ExploreProbe>>::destroy_ExploreProbe_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_5c9e(
    __alloc: *mut allocator<Fuzzer_TargetFlagEntry>,
    mut __first: *mut Fuzzer_TargetFlagEntry,
    __last: *mut Fuzzer_TargetFlagEntry,
) {
    while __first != __last {
        allocator_traits::<allocator<Fuzzer_TargetFlagEntry>>::destroy_TargetFlagEntry_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_e796(
    __alloc: *mut allocator<GenContext>,
    mut __first: *mut GenContext,
    __last: *mut GenContext,
) {
    while __first != __last {
        allocator_traits::<allocator<GenContext>>::destroy_GenContext_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_1db9(
    __alloc: *mut allocator<JsonValue>,
    mut __first: *mut JsonValue,
    __last: *mut JsonValue,
) {
    while __first != __last {
        allocator_traits::<allocator<JsonValue>>::__Cr_destroy_JsonValue_0_allocator_JsonValue_ref_JsonValue_ptr_372_4b006(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_7ea2(
    __alloc: *mut allocator<OptionsBag>,
    mut __first: *mut OptionsBag,
    __last: *mut OptionsBag,
) {
    while __first != __last {
        allocator_traits::<allocator<OptionsBag>>::destroy_OptionsBag_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_2b26(
    __alloc: *mut allocator<WasmSignature>,
    mut __first: *mut WasmSignature,
    __last: *mut WasmSignature,
) {
    while __first != __last {
        allocator_traits::<allocator<WasmSignature>>::destroy_WasmSignature_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_a0e0(
    __alloc: *mut __Cr_allocator_pair_string_JsonValue_bb81d,
    mut __first: *mut pair<string, JsonValue>,
    __last: *mut pair<string, JsonValue>,
) {
    while __first != __last {
        allocator_traits::<__Cr_allocator_pair_string_JsonValue_bb81d>::destroy_pair_string_JsonValue_0(
            *__alloc, __first,
        );
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_thread_f992(
    __alloc: *mut allocator<thread>,
    mut __first: *mut thread,
    __last: *mut thread,
) {
    while __first != __last {
        allocator_traits::<allocator<thread>>::destroy_thread_0(*__alloc, __first);
        __first = __first.add(1);
    }
}
