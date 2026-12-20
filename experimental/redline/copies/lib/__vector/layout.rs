//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/layout.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::core_::environment::{BuiltinGlobal, BuiltinType, DiscoveredApi, EnumList, OptionsBag};
use crate::experimental::redline::engine::amplifier::Rule;
use crate::experimental::redline::engine::fuzzer::Fuzzer_TargetFlagEntry;
use crate::experimental::redline::generators::generator::GenContext;
use crate::experimental::redline::generators::wasm_module::WasmSignature;
use crate::experimental::redline::mutators::explore::{ExploreArg, ExploreProbe};
use crate::experimental::redline::mutators::probing::Hit;
use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __split_buffer_size_layout_42d0, __split_buffer_size_layout_4347,
    __split_buffer_size_layout_54be, __split_buffer_size_layout_5f45, __split_buffer_size_layout_6685,
    __split_buffer_size_layout_66af, __split_buffer_size_layout_750e, __split_buffer_size_layout_7f9a,
    __split_buffer_size_layout_9c88, __split_buffer_size_layout_ac33, __split_buffer_size_layout_adc0,
    __split_buffer_size_layout_b612, __split_buffer_size_layout_b7b8, __split_buffer_size_layout_dd37,
    __split_buffer_size_layout_fee3,
};
use crate::lib::__thread::thread::thread;
use crate::lib::__utility::pair::pair_string_JsonValue;
use crate::lib::__vector::layout::{
    __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa, __vector_layout_BuiltinGlobal_9739,
    __vector_layout_BuiltinType_e2de, __vector_layout_DiscoveredApi_aced, __vector_layout_EnumList_allocator_EnumList,
    __vector_layout_ExploreArg_allocator_ExploreArg, __vector_layout_ExploreProbe_8cef,
    __vector_layout_GenContext_allocator_GenContext, __vector_layout_Hit_allocator_Hit,
    __vector_layout_OptionsBag_allocator_OptionsBag, __vector_layout_Rule_allocator_Rule,
    __vector_layout_TargetFlagEntry_5bc5, __vector_layout_WasmSignature_46ea, __vector_layout_d615,
    __vector_layout_thread_allocator_thread,
};

impl __vector_layout_Hit_allocator_Hit {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Hit_883f_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Hit>,
    ) {
        __split_buffer_size_layout_54be::__relocate_Hit_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_54be,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Rule_allocator_Rule {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Rule_a08e_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Rule>,
    ) {
        __split_buffer_size_layout_adc0::__relocate_Rule_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_adc0,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_BuiltinGlobal_9739 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_BuiltinGlobal_40b5_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<BuiltinGlobal>,
    ) {
        __split_buffer_size_layout_ac33::__relocate_BuiltinGlobal_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_ac33,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_BuiltinType_e2de {
    #[inline]
    pub unsafe fn __relocate___split_buffer_BuiltinType_b7db_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<BuiltinType>,
    ) {
        __split_buffer_size_layout_7f9a::__relocate_BuiltinType_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_7f9a,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_DiscoveredApi_aced {
    #[inline]
    pub unsafe fn __relocate___split_buffer_DiscoveredApi_90db_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<DiscoveredApi>,
    ) {
        __split_buffer_size_layout_5f45::__relocate_DiscoveredApi_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_5f45,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_EnumList_allocator_EnumList {
    #[inline]
    pub unsafe fn __relocate___split_buffer_EnumList_8202_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<EnumList>,
    ) {
        __split_buffer_size_layout_fee3::__relocate_EnumList_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_fee3,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_ExploreArg_allocator_ExploreArg {
    #[inline]
    pub unsafe fn __relocate___split_buffer_ExploreArg_21f7_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<ExploreArg>,
    ) {
        __split_buffer_size_layout_6685::__relocate_ExploreArg_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_6685,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_ExploreProbe_8cef {
    #[inline]
    pub unsafe fn __relocate___split_buffer_ExploreProbe_039b_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<ExploreProbe>,
    ) {
        __split_buffer_size_layout_42d0::__relocate_ExploreProbe_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_42d0,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_TargetFlagEntry_5bc5 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_TargetFlagEntry_6e3e_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Fuzzer_TargetFlagEntry>,
    ) {
        __split_buffer_size_layout_750e::__relocate_TargetFlagEntry_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_750e,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_GenContext_allocator_GenContext {
    #[inline]
    pub unsafe fn __relocate___split_buffer_GenContext_90cf_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<GenContext>,
    ) {
        __split_buffer_size_layout_4347::__relocate_GenContext_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_4347,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa {
    #[inline]
    pub unsafe fn __relocate___split_buffer_JsonValue_8b83_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<JsonValue>,
    ) {
        __split_buffer_size_layout_9c88::__Cr___relocate_JsonValue_ptr_ref_usize_ref_usize_ref_4db06(
            __buffer as *mut __split_buffer_size_layout_9c88,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_OptionsBag_allocator_OptionsBag {
    #[inline]
    pub unsafe fn __relocate___split_buffer_OptionsBag_a354_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<OptionsBag>,
    ) {
        __split_buffer_size_layout_dd37::__relocate_OptionsBag_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_dd37,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_WasmSignature_46ea {
    #[inline]
    pub unsafe fn __relocate___split_buffer_WasmSignature_24fb_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<WasmSignature>,
    ) {
        __split_buffer_size_layout_66af::__relocate_WasmSignature_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_66af,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_d615 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_c3e2_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<pair_string_JsonValue>,
    ) {
        __split_buffer_size_layout_b612::__Cr___relocate_pair_string_JsonValue_ptr_ref_usize_ref_usize_r_5c0c5(
            __buffer as *mut __split_buffer_size_layout_b612,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_thread_allocator_thread {
    #[inline]
    pub unsafe fn __relocate___split_buffer_thread_2c8b_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<thread>,
    ) {
        __split_buffer_size_layout_b7b8::__relocate_thread_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_b7b8,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}
