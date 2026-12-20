// Copyright 2020 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/strings/internal/str_format/arg.h

use crate::experimental::fuzztests::modules_fuzztest::{
    AbslStringify_FormatSink_DriverActionSpec, AbslStringify_FormatSink_EdgeSpec,
    AbslStringify_FormatSink_ModuleGraphSpec, AbslStringify_FormatSink_SourceModuleSpec,
    AbslStringify_FormatSink_StmtSpec, AbslStringify_FormatSink_ThenExportSpec, DriverActionSpec, EdgeSpec,
    ModuleGraphSpec, SourceModuleSpec, StmtSpec, ThenExportSpec,
};
use crate::imports::{
    ConvertBoolArg, FormatConvertImpl_VoidPtr, FormatConvertImpl_i16, FormatConvertImpl_i32, FormatConvertImpl_int128,
    FormatConvertImpl_isize, FormatConvertImpl_string_view, FormatConvertImpl_uint128,
    str_format_internal_FormatConvertImpl_i8_FormatConversionSpecImpl_FormatSinkImpl_ptr_8c59d,
    str_format_internal_FormatConvertImpl_i8_FormatConversionSpecImpl_FormatSinkImpl_ptr_cec91,
};
use crate::lib::__type_traits::integral_constant::{false_type, true_type};
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::numeric::int128::{int128, uint128};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::arg::{
    ExtractCharSet_524292, ExtractCharSet_654848, ExtractCharSet_655355, FloatingConvertResult, FormatArgImpl,
    FormatArgImpl_Data, IntegralConvertResult, StringConvertResult, VoidPtr,
};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::extension::{
    Contains, FormatConversionCharInternal, FormatConversionSpecImpl, FormatSinkImpl,
};
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatConversionCharSet;
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float::Float32;
use crate::test_::unittests::copies::lib::__type_traits::is_enum::{
    __Cr_is_enum_i8_3c1b0, __Cr_is_enum_i8_6b613, is_enum_DriverActionSpec, is_enum_EdgeSpec, is_enum_Float32,
    is_enum_ModuleGraphSpec, is_enum_Simd128, is_enum_SourceModuleSpec, is_enum_StmtSpec, is_enum_ThenExportSpec,
    is_enum_VoidPtr, is_enum_bool, is_enum_i16, is_enum_int128, is_enum_isize, is_enum_rtf80, is_enum_string_view,
    is_enum_uint128,
};
use crate::test_::unittests::copies::lib::__type_traits::is_integral::{
    __Cr_is_integral_i8_3fce3, __Cr_is_integral_i8_9da84, is_integral_DriverActionSpec, is_integral_EdgeSpec,
    is_integral_Float32, is_integral_ModuleGraphSpec, is_integral_Simd128, is_integral_SourceModuleSpec,
    is_integral_StmtSpec, is_integral_ThenExportSpec, is_integral_VoidPtr, is_integral_bool, is_integral_i16,
    is_integral_int128, is_integral_isize, is_integral_rtf80, is_integral_string_view, is_integral_uint128,
};
use crate::test_::unittests::copies::src::utils::boxed_float::AbslStringify_FormatSink;
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::prefilter::Prefilter_Op;
use crate::third_party::re2::src::re2::prog::Prog_MatchKind;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharConvertResult {
    pub value: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgConvertResult_262144 {
    pub value: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgConvertResult_524288 {
    pub value: bool,
}

pub unsafe fn FormatConvertImpl_DriverActionSpec(
    v: *const DriverActionSpec,
    p2: FormatConversionSpecImpl,
    sink: *mut FormatSinkImpl,
) -> ArgConvertResult_524288 {
    let mut fs = FormatSinkImpl::Wrap_FormatSink(sink);
    AbslStringify_FormatSink_DriverActionSpec(&raw mut fs, v);
    ArgConvertResult_524288 { value: true }
}

pub unsafe fn FormatConvertImpl_EdgeSpec(
    v: *const EdgeSpec,
    p2: FormatConversionSpecImpl,
    sink: *mut FormatSinkImpl,
) -> ArgConvertResult_524288 {
    let mut fs = FormatSinkImpl::Wrap_FormatSink(sink);
    AbslStringify_FormatSink_EdgeSpec(&raw mut fs, v);
    ArgConvertResult_524288 { value: true }
}

pub unsafe fn FormatConvertImpl_ModuleGraphSpec(
    v: *const ModuleGraphSpec,
    p2: FormatConversionSpecImpl,
    sink: *mut FormatSinkImpl,
) -> ArgConvertResult_524288 {
    let mut fs = FormatSinkImpl::Wrap_FormatSink(sink);
    AbslStringify_FormatSink_ModuleGraphSpec(&raw mut fs, v);
    ArgConvertResult_524288 { value: true }
}

pub unsafe fn FormatConvertImpl_SourceModuleSpec(
    v: *const SourceModuleSpec,
    p2: FormatConversionSpecImpl,
    sink: *mut FormatSinkImpl,
) -> ArgConvertResult_524288 {
    let mut fs = FormatSinkImpl::Wrap_FormatSink(sink);
    AbslStringify_FormatSink_SourceModuleSpec(&raw mut fs, v);
    ArgConvertResult_524288 { value: true }
}

pub unsafe fn FormatConvertImpl_StmtSpec(
    v: *const StmtSpec,
    p2: FormatConversionSpecImpl,
    sink: *mut FormatSinkImpl,
) -> ArgConvertResult_524288 {
    let mut fs = FormatSinkImpl::Wrap_FormatSink(sink);
    AbslStringify_FormatSink_StmtSpec(&raw mut fs, v);
    ArgConvertResult_524288 { value: true }
}

pub unsafe fn FormatConvertImpl_ThenExportSpec(
    v: *const ThenExportSpec,
    p2: FormatConversionSpecImpl,
    sink: *mut FormatSinkImpl,
) -> ArgConvertResult_524288 {
    let mut fs = FormatSinkImpl::Wrap_FormatSink(sink);
    AbslStringify_FormatSink_ThenExportSpec(&raw mut fs, v);
    ArgConvertResult_524288 { value: true }
}

pub unsafe fn FormatConvertImpl_Float32(
    v: Float32,
    p2: FormatConversionSpecImpl,
    sink: *mut FormatSinkImpl,
) -> ArgConvertResult_524288 {
    let mut fs = FormatSinkImpl::Wrap_FormatSink(sink);
    AbslStringify_FormatSink(&raw mut fs, v);
    ArgConvertResult_524288 { value: true }
}

pub unsafe fn FormatConvertImpl_Simd128(
    v: Simd128,
    p2: FormatConversionSpecImpl,
    sink: *mut FormatSinkImpl,
) -> ArgConvertResult_524288 {
    let mut fs = FormatSinkImpl::Wrap_FormatSink(sink);
    crate::test_::unittests::copies::src::common::simd128::AbslStringify_FormatSink(&raw mut fs, v);
    ArgConvertResult_524288 { value: true }
}

impl VoidPtr {
    #[inline]
    pub unsafe fn new_State_0(ptr: *mut DFA_State) -> Self {
        Self { value: if !ptr.is_null() { ptr as usize } else { 0 } }
    }
}

#[inline]
pub unsafe fn ExtractCharSet_131067(p1: CharConvertResult) -> FormatConversionCharSet { 0x1fffb }

#[inline]
pub unsafe fn ExtractCharSet_262144(p1: ArgConvertResult_262144) -> FormatConversionCharSet { 262144 }

#[inline]
pub unsafe fn ExtractCharSet_524288(p1: ArgConvertResult_524288) -> FormatConversionCharSet { 524288 }

// This function needs to be a template due to ambiguity regarding type
// conversions.
pub unsafe fn FormatConvertImpl_bool_0(
    v: bool,
    conv: FormatConversionSpecImpl,
    sink: *mut FormatSinkImpl,
) -> IntegralConvertResult {
    if conv.conversion_char() == FormatConversionCharInternal::v {
        return IntegralConvertResult { value: ConvertBoolArg(v, sink) };
    }
    rt::same_bytes(FormatConvertImpl_i32(v as i32, conv, sink))
}

#[inline]
pub unsafe fn ArgumentToConv_int128() -> FormatConversionCharSet {
    ExtractCharSet_655355(IntegralConvertResult { value: false })
}

#[inline]
pub unsafe fn ArgumentToConv_VoidPtr() -> FormatConversionCharSet {
    ExtractCharSet_262144(ArgConvertResult_262144 { value: false })
}

#[inline]
pub unsafe fn ArgumentToConv_uint128() -> FormatConversionCharSet {
    ExtractCharSet_655355(IntegralConvertResult { value: false })
}

#[inline]
pub unsafe fn ArgumentToConv_bool() -> FormatConversionCharSet {
    ExtractCharSet_655355(IntegralConvertResult { value: false })
}

#[inline]
pub unsafe fn str_format_internal_ArgumentToConv_i8_418_d36aa() -> FormatConversionCharSet {
    ExtractCharSet_131067(CharConvertResult { value: false })
}

#[inline]
pub unsafe fn ArgumentToConv_rtf80() -> FormatConversionCharSet {
    ExtractCharSet_654848(FloatingConvertResult { value: false })
}

#[inline]
pub unsafe fn ArgumentToConv_isize() -> FormatConversionCharSet {
    ExtractCharSet_655355(IntegralConvertResult { value: false })
}

#[inline]
pub unsafe fn ArgumentToConv_i16() -> FormatConversionCharSet {
    ExtractCharSet_655355(IntegralConvertResult { value: false })
}

#[inline]
pub unsafe fn str_format_internal_ArgumentToConv_i8_418_bb517() -> FormatConversionCharSet {
    ExtractCharSet_655355(IntegralConvertResult { value: false })
}

#[inline]
pub unsafe fn ArgumentToConv_string_view() -> FormatConversionCharSet {
    ExtractCharSet_524292(StringConvertResult { value: false })
}

#[inline]
pub unsafe fn ArgumentToConv_DriverActionSpec() -> FormatConversionCharSet {
    ExtractCharSet_524288(ArgConvertResult_524288 { value: false })
}

#[inline]
pub unsafe fn ArgumentToConv_EdgeSpec() -> FormatConversionCharSet {
    ExtractCharSet_524288(ArgConvertResult_524288 { value: false })
}

#[inline]
pub unsafe fn ArgumentToConv_ModuleGraphSpec() -> FormatConversionCharSet {
    ExtractCharSet_524288(ArgConvertResult_524288 { value: false })
}

#[inline]
pub unsafe fn ArgumentToConv_SourceModuleSpec() -> FormatConversionCharSet {
    ExtractCharSet_524288(ArgConvertResult_524288 { value: false })
}

#[inline]
pub unsafe fn ArgumentToConv_StmtSpec() -> FormatConversionCharSet {
    ExtractCharSet_524288(ArgConvertResult_524288 { value: false })
}

#[inline]
pub unsafe fn ArgumentToConv_ThenExportSpec() -> FormatConversionCharSet {
    ExtractCharSet_524288(ArgConvertResult_524288 { value: false })
}

#[inline]
pub unsafe fn ArgumentToConv_Float32() -> FormatConversionCharSet {
    ExtractCharSet_524288(ArgConvertResult_524288 { value: false })
}

#[inline]
pub unsafe fn ArgumentToConv_Simd128() -> FormatConversionCharSet {
    ExtractCharSet_524288(ArgConvertResult_524288 { value: false })
}

impl FormatArgImpl {
    #[inline]
    pub unsafe fn new_int128(value: *const int128) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_int128(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn new_uint128(value: *const uint128) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_uint128(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn new_bool(value: *const bool) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_bool(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn new_i8_ptr(value: *mut i8) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_const_i8_ptr(&raw mut this, &(value as *const i8));
        this
    }

    #[inline]
    pub unsafe fn str_format_internal_new_i8_i8_ref_490_e1bfe(value: *const i8) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::str_format_internal_Init_i8_i8_ref_543_1a143(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn str_format_internal_new_i8_array_i8_array_ref_490_2d6f5(value: *const [i8; 1]) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_const_i8_ptr(&raw mut this, &(value as *const i8));
        this
    }

    #[inline]
    pub unsafe fn str_format_internal_new_i8_array_i8_array_ref_490_5cefb(value: *const [i8; 2]) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_const_i8_ptr(&raw mut this, &(value as *const i8));
        this
    }

    #[inline]
    pub unsafe fn str_format_internal_new_i8_array_i8_array_ref_490_ad084(value: *const [i8; 55]) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_const_i8_ptr(&raw mut this, &(value as *const i8));
        this
    }

    #[inline]
    pub unsafe fn new_rtf80(value: *const rt::f80) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_rtf80(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn new_isize(value: *const isize) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_isize(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn new_State_ptr(value: *mut DFA_State) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_VoidPtr(&raw mut this, &VoidPtr::new_State_0(value));
        this
    }

    #[inline]
    pub unsafe fn new_Op(value: Prefilter_Op) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_u32(&raw mut this, &{ value });
        this
    }

    #[inline]
    pub unsafe fn new_MatchKind(value: Prog_MatchKind) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_u32(&raw mut this, &{ value });
        this
    }

    #[inline]
    pub unsafe fn new_i16(value: *const i16) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_i16(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn str_format_internal_new_i8_i8_ref_490_96afc(value: *const i8) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::str_format_internal_Init_i8_i8_ref_543_89f9a(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn new_string_view(value: *const string_view) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_string_view(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn new_DriverActionSpec(value: *const DriverActionSpec) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_DriverActionSpec(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn new_EdgeSpec(value: *const EdgeSpec) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_EdgeSpec(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn new_ModuleGraphSpec(value: *const ModuleGraphSpec) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_ModuleGraphSpec(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn new_SourceModuleSpec(value: *const SourceModuleSpec) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_SourceModuleSpec(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn new_StmtSpec(value: *const StmtSpec) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_StmtSpec(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn new_ThenExportSpec(value: *const ThenExportSpec) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_ThenExportSpec(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn new_Float32(value: *const Float32) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_Float32(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn new_Simd128(value: *const Simd128) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_Simd128(&raw mut this, value);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Manager_int128_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Manager_uint128_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Manager_rtf80_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Manager_string_view_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Manager_DriverActionSpec_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Manager_EdgeSpec_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Manager_ModuleGraphSpec_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Manager_SourceModuleSpec_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Manager_StmtSpec_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Manager_ThenExportSpec_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Manager_Float32_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Manager_Simd128_0 {
    pub _empty: u8,
}

impl FormatArgImpl_Manager_int128_0 {
    #[inline]
    pub unsafe fn SetValue(value: *const int128) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        data.ptr = value as *const rt::c_void;
        data
    }
}

impl FormatArgImpl_Manager_uint128_0 {
    #[inline]
    pub unsafe fn SetValue(value: *const uint128) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        data.ptr = value as *const rt::c_void;
        data
    }
}

impl FormatArgImpl_Manager_rtf80_0 {
    #[inline]
    pub unsafe fn SetValue(value: *const rt::f80) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        data.ptr = value as *const rt::c_void;
        data
    }
}

impl FormatArgImpl_Manager_string_view_0 {
    #[inline]
    pub unsafe fn SetValue(value: *const string_view) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        data.ptr = value as *const rt::c_void;
        data
    }
}

impl FormatArgImpl_Manager_DriverActionSpec_0 {
    #[inline]
    pub unsafe fn SetValue(value: *const DriverActionSpec) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        data.ptr = value as *const rt::c_void;
        data
    }
}

impl FormatArgImpl_Manager_EdgeSpec_0 {
    #[inline]
    pub unsafe fn SetValue(value: *const EdgeSpec) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        data.ptr = value as *const rt::c_void;
        data
    }
}

impl FormatArgImpl_Manager_ModuleGraphSpec_0 {
    #[inline]
    pub unsafe fn SetValue(value: *const ModuleGraphSpec) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        data.ptr = value as *const rt::c_void;
        data
    }
}

impl FormatArgImpl_Manager_SourceModuleSpec_0 {
    #[inline]
    pub unsafe fn SetValue(value: *const SourceModuleSpec) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        data.ptr = value as *const rt::c_void;
        data
    }
}

impl FormatArgImpl_Manager_StmtSpec_0 {
    #[inline]
    pub unsafe fn SetValue(value: *const StmtSpec) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        data.ptr = value as *const rt::c_void;
        data
    }
}

impl FormatArgImpl_Manager_ThenExportSpec_0 {
    #[inline]
    pub unsafe fn SetValue(value: *const ThenExportSpec) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        data.ptr = value as *const rt::c_void;
        data
    }
}

impl FormatArgImpl_Manager_Float32_0 {
    #[inline]
    pub unsafe fn SetValue(value: *const Float32) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        data.ptr = value as *const rt::c_void;
        data
    }
}

impl FormatArgImpl_Manager_Simd128_0 {
    #[inline]
    pub unsafe fn SetValue(value: *const Simd128) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        data.ptr = value as *const rt::c_void;
        data
    }
}

impl FormatArgImpl_Manager_int128_0 {
    #[inline]
    pub unsafe fn Value(arg: FormatArgImpl_Data) -> *const int128 { arg.ptr as *const int128 }
}

impl FormatArgImpl_Manager_uint128_0 {
    #[inline]
    pub unsafe fn Value(arg: FormatArgImpl_Data) -> *const uint128 { arg.ptr as *const uint128 }
}

impl FormatArgImpl_Manager_string_view_0 {
    #[inline]
    pub unsafe fn Value(arg: FormatArgImpl_Data) -> *const string_view { arg.ptr as *const string_view }
}

impl FormatArgImpl_Manager_DriverActionSpec_0 {
    #[inline]
    pub unsafe fn Value(arg: FormatArgImpl_Data) -> *const DriverActionSpec { arg.ptr as *const DriverActionSpec }
}

impl FormatArgImpl_Manager_EdgeSpec_0 {
    #[inline]
    pub unsafe fn Value(arg: FormatArgImpl_Data) -> *const EdgeSpec { arg.ptr as *const EdgeSpec }
}

impl FormatArgImpl_Manager_ModuleGraphSpec_0 {
    #[inline]
    pub unsafe fn Value(arg: FormatArgImpl_Data) -> *const ModuleGraphSpec { arg.ptr as *const ModuleGraphSpec }
}

impl FormatArgImpl_Manager_SourceModuleSpec_0 {
    #[inline]
    pub unsafe fn Value(arg: FormatArgImpl_Data) -> *const SourceModuleSpec { arg.ptr as *const SourceModuleSpec }
}

impl FormatArgImpl_Manager_StmtSpec_0 {
    #[inline]
    pub unsafe fn Value(arg: FormatArgImpl_Data) -> *const StmtSpec { arg.ptr as *const StmtSpec }
}

impl FormatArgImpl_Manager_ThenExportSpec_0 {
    #[inline]
    pub unsafe fn Value(arg: FormatArgImpl_Data) -> *const ThenExportSpec { arg.ptr as *const ThenExportSpec }
}

impl FormatArgImpl_Manager_Float32_0 {
    #[inline]
    pub unsafe fn Value(arg: FormatArgImpl_Data) -> *const Float32 { arg.ptr as *const Float32 }
}

impl FormatArgImpl_Manager_Simd128_0 {
    #[inline]
    pub unsafe fn Value(arg: FormatArgImpl_Data) -> *const Simd128 { arg.ptr as *const Simd128 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Manager_VoidPtr_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Manager_bool_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct str_format_internal_FormatArgImpl_Manager_i8_2_2bcb3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Manager_isize_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Manager_i16_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct str_format_internal_FormatArgImpl_Manager_i8_2_01323 {
    pub _empty: u8,
}

impl FormatArgImpl_Manager_VoidPtr_2 {
    #[inline]
    pub unsafe fn SetValue(value: *const VoidPtr) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        rt::memcpy_inline(data.buf() as *mut rt::c_void, value as *const rt::c_void, size_of::<VoidPtr>());
        data
    }
}

impl FormatArgImpl_Manager_bool_2 {
    #[inline]
    pub unsafe fn SetValue(value: *const bool) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        rt::memcpy_inline(data.buf() as *mut rt::c_void, value as *const rt::c_void, size_of::<bool>());
        data
    }
}

impl str_format_internal_FormatArgImpl_Manager_i8_2_2bcb3 {
    #[inline]
    pub unsafe fn SetValue(value: *const i8) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        (data.buf() as *mut i8).write_unaligned(*value);
        data
    }
}

impl FormatArgImpl_Manager_isize_2 {
    #[inline]
    pub unsafe fn SetValue(value: *const isize) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        (data.buf() as *mut isize).write_unaligned(*value);
        data
    }
}

impl FormatArgImpl_Manager_i16_2 {
    #[inline]
    pub unsafe fn SetValue(value: *const i16) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        (data.buf() as *mut i16).write_unaligned(*value);
        data
    }
}

impl str_format_internal_FormatArgImpl_Manager_i8_2_01323 {
    #[inline]
    pub unsafe fn SetValue(value: *const i8) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        (data.buf() as *mut i8).write_unaligned(*value);
        data
    }
}

impl FormatArgImpl_Manager_VoidPtr_2 {
    #[inline]
    pub unsafe fn Value(mut arg: FormatArgImpl_Data) -> VoidPtr {
        let mut value = rt::room!(VoidPtr);
        rt::memcpy_inline(&raw mut value as *mut rt::c_void, arg.buf() as *const rt::c_void, size_of::<VoidPtr>());
        value
    }
}

impl FormatArgImpl_Manager_bool_2 {
    #[inline]
    pub unsafe fn Value(mut arg: FormatArgImpl_Data) -> bool {
        let mut value = false;
        rt::memcpy_inline(&raw mut value as *mut rt::c_void, arg.buf() as *const rt::c_void, size_of::<bool>());
        value
    }
}

impl str_format_internal_FormatArgImpl_Manager_i8_2_2bcb3 {
    #[inline]
    pub unsafe fn Value(mut arg: FormatArgImpl_Data) -> i8 {
        let value: i8 = (arg.buf() as *const i8).read_unaligned();
        value
    }
}

impl FormatArgImpl_Manager_isize_2 {
    #[inline]
    pub unsafe fn Value(mut arg: FormatArgImpl_Data) -> isize {
        let value: isize = (arg.buf() as *const isize).read_unaligned();
        value
    }
}

impl FormatArgImpl_Manager_i16_2 {
    #[inline]
    pub unsafe fn Value(mut arg: FormatArgImpl_Data) -> i16 {
        let value: i16 = (arg.buf() as *const i16).read_unaligned();
        value
    }
}

impl str_format_internal_FormatArgImpl_Manager_i8_2_01323 {
    #[inline]
    pub unsafe fn Value(mut arg: FormatArgImpl_Data) -> i8 {
        let value: i8 = (arg.buf() as *const i8).read_unaligned();
        value
    }
}

impl FormatArgImpl {
    #[inline]
    pub unsafe fn Init_int128(this: *mut Self, value: *const int128) {
        (*this).data_ = FormatArgImpl_Manager_int128_0::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_int128_c);
    }

    #[inline]
    pub unsafe fn Init_VoidPtr(this: *mut Self, value: *const VoidPtr) {
        (*this).data_ = FormatArgImpl_Manager_VoidPtr_2::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_VoidPtr_c);
    }

    #[inline]
    pub unsafe fn Init_uint128(this: *mut Self, value: *const uint128) {
        (*this).data_ = FormatArgImpl_Manager_uint128_0::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_uint128_c);
    }

    #[inline]
    pub unsafe fn Init_bool(this: *mut Self, value: *const bool) {
        (*this).data_ = FormatArgImpl_Manager_bool_2::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_bool_c);
    }

    #[inline]
    pub unsafe fn str_format_internal_Init_i8_i8_ref_543_1a143(this: *mut Self, value: *const i8) {
        (*this).data_ = str_format_internal_FormatArgImpl_Manager_i8_2_2bcb3::SetValue(value);
        (*this).dispatcher_ =
            Some(Self::str_format_internal_Dispatch_i8_c_Data_FormatConversionSpecImpl_void_ptr_584_d07f8);
    }

    #[inline]
    pub unsafe fn Init_rtf80(this: *mut Self, value: *const rt::f80) {
        (*this).data_ = FormatArgImpl_Manager_rtf80_0::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_rtf80_c);
    }

    #[inline]
    pub unsafe fn Init_isize(this: *mut Self, value: *const isize) {
        (*this).data_ = FormatArgImpl_Manager_isize_2::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_isize_c);
    }

    #[inline]
    pub unsafe fn Init_i16(this: *mut Self, value: *const i16) {
        (*this).data_ = FormatArgImpl_Manager_i16_2::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_i16_c);
    }

    #[inline]
    pub unsafe fn str_format_internal_Init_i8_i8_ref_543_89f9a(this: *mut Self, value: *const i8) {
        (*this).data_ = str_format_internal_FormatArgImpl_Manager_i8_2_01323::SetValue(value);
        (*this).dispatcher_ =
            Some(Self::str_format_internal_Dispatch_i8_c_Data_FormatConversionSpecImpl_void_ptr_584_0293a);
    }

    #[inline]
    pub unsafe fn Init_string_view(this: *mut Self, value: *const string_view) {
        (*this).data_ = FormatArgImpl_Manager_string_view_0::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_string_view_c);
    }

    #[inline]
    pub unsafe fn Init_DriverActionSpec(this: *mut Self, value: *const DriverActionSpec) {
        (*this).data_ = FormatArgImpl_Manager_DriverActionSpec_0::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_DriverActionSpec_c);
    }

    #[inline]
    pub unsafe fn Init_EdgeSpec(this: *mut Self, value: *const EdgeSpec) {
        (*this).data_ = FormatArgImpl_Manager_EdgeSpec_0::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_EdgeSpec_c);
    }

    #[inline]
    pub unsafe fn Init_ModuleGraphSpec(this: *mut Self, value: *const ModuleGraphSpec) {
        (*this).data_ = FormatArgImpl_Manager_ModuleGraphSpec_0::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_ModuleGraphSpec_c);
    }

    #[inline]
    pub unsafe fn Init_SourceModuleSpec(this: *mut Self, value: *const SourceModuleSpec) {
        (*this).data_ = FormatArgImpl_Manager_SourceModuleSpec_0::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_SourceModuleSpec_c);
    }

    #[inline]
    pub unsafe fn Init_StmtSpec(this: *mut Self, value: *const StmtSpec) {
        (*this).data_ = FormatArgImpl_Manager_StmtSpec_0::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_StmtSpec_c);
    }

    #[inline]
    pub unsafe fn Init_ThenExportSpec(this: *mut Self, value: *const ThenExportSpec) {
        (*this).data_ = FormatArgImpl_Manager_ThenExportSpec_0::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_ThenExportSpec_c);
    }

    #[inline]
    pub unsafe fn Init_Float32(this: *mut Self, value: *const Float32) {
        (*this).data_ = FormatArgImpl_Manager_Float32_0::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_Float32_c);
    }

    #[inline]
    pub unsafe fn Init_Simd128(this: *mut Self, value: *const Simd128) {
        (*this).data_ = FormatArgImpl_Manager_Simd128_0::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_Simd128_c);
    }

    #[inline]
    pub unsafe fn ToIntVal_bool(val: bool) -> i32 {
        if val as usize > i32::MAX as usize {
            return i32::MAX;
        }
        val as i32
    }

    #[inline]
    pub unsafe fn str_format_internal_ToIntVal_i8_i8_ref_549_ad157(val: i8) -> i32 {
        if val as isize > i32::MAX as isize {
            return i32::MAX;
        } else if (val as isize) < i32::MIN as isize {
            return i32::MIN;
        }
        val as i32
    }

    #[inline]
    pub unsafe fn ToIntVal_isize(val: isize) -> i32 {
        if val > i32::MAX as isize {
            return i32::MAX;
        } else if val < i32::MIN as isize {
            return i32::MIN;
        }
        val as i32
    }

    #[inline]
    pub unsafe fn ToIntVal_i16(val: i16) -> i32 {
        if val as isize > i32::MAX as isize {
            return i32::MAX;
        } else if (val as isize) < i32::MIN as isize {
            return i32::MIN;
        }
        val as i32
    }

    #[inline]
    pub unsafe fn str_format_internal_ToIntVal_i8_i8_ref_549_7addd(val: i8) -> i32 {
        if val as isize > i32::MAX as isize {
            return i32::MAX;
        } else if (val as isize) < i32::MIN as isize {
            return i32::MIN;
        }
        val as i32
    }

    #[inline]
    pub unsafe fn ToInt_bool(arg: FormatArgImpl_Data, out: *mut i32, p3: true_type, p4: false_type) -> bool {
        *out = Self::ToIntVal_bool(FormatArgImpl_Manager_bool_2::Value(arg));
        true
    }

    #[inline]
    pub unsafe fn str_format_internal_ToInt_i8_Data_i32_ptr_true_type_false_type_564_ca9b9(
        arg: FormatArgImpl_Data,
        out: *mut i32,
        p3: true_type,
        p4: false_type,
    ) -> bool {
        *out = Self::str_format_internal_ToIntVal_i8_i8_ref_549_ad157(
            str_format_internal_FormatArgImpl_Manager_i8_2_2bcb3::Value(arg),
        );
        true
    }

    #[inline]
    pub unsafe fn ToInt_isize(arg: FormatArgImpl_Data, out: *mut i32, p3: true_type, p4: false_type) -> bool {
        *out = Self::ToIntVal_isize(FormatArgImpl_Manager_isize_2::Value(arg));
        true
    }

    #[inline]
    pub unsafe fn ToInt_i16(arg: FormatArgImpl_Data, out: *mut i32, p3: true_type, p4: false_type) -> bool {
        *out = Self::ToIntVal_i16(FormatArgImpl_Manager_i16_2::Value(arg));
        true
    }

    #[inline]
    pub unsafe fn str_format_internal_ToInt_i8_Data_i32_ptr_true_type_false_type_564_bc288(
        arg: FormatArgImpl_Data,
        out: *mut i32,
        p3: true_type,
        p4: false_type,
    ) -> bool {
        *out = Self::str_format_internal_ToIntVal_i8_i8_ref_549_7addd(
            str_format_internal_FormatArgImpl_Manager_i8_2_01323::Value(arg),
        );
        true
    }

    #[inline]
    pub unsafe fn ToInt_int128(p1: FormatArgImpl_Data, p2: *mut i32, p3: false_type, p4: false_type) -> bool { false }

    #[inline]
    pub unsafe fn ToInt_VoidPtr(p1: FormatArgImpl_Data, p2: *mut i32, p3: false_type, p4: false_type) -> bool { false }

    #[inline]
    pub unsafe fn ToInt_uint128(p1: FormatArgImpl_Data, p2: *mut i32, p3: false_type, p4: false_type) -> bool { false }

    #[inline]
    pub unsafe fn ToInt_rtf80(p1: FormatArgImpl_Data, p2: *mut i32, p3: false_type, p4: false_type) -> bool { false }

    #[inline]
    pub unsafe fn ToInt_string_view(p1: FormatArgImpl_Data, p2: *mut i32, p3: false_type, p4: false_type) -> bool {
        false
    }

    #[inline]
    pub unsafe fn ToInt_DriverActionSpec(p1: FormatArgImpl_Data, p2: *mut i32, p3: false_type, p4: false_type) -> bool {
        false
    }

    #[inline]
    pub unsafe fn ToInt_EdgeSpec(p1: FormatArgImpl_Data, p2: *mut i32, p3: false_type, p4: false_type) -> bool { false }

    #[inline]
    pub unsafe fn ToInt_ModuleGraphSpec(p1: FormatArgImpl_Data, p2: *mut i32, p3: false_type, p4: false_type) -> bool {
        false
    }

    #[inline]
    pub unsafe fn ToInt_SourceModuleSpec(p1: FormatArgImpl_Data, p2: *mut i32, p3: false_type, p4: false_type) -> bool {
        false
    }

    #[inline]
    pub unsafe fn ToInt_StmtSpec(p1: FormatArgImpl_Data, p2: *mut i32, p3: false_type, p4: false_type) -> bool { false }

    #[inline]
    pub unsafe fn ToInt_ThenExportSpec(p1: FormatArgImpl_Data, p2: *mut i32, p3: false_type, p4: false_type) -> bool {
        false
    }

    #[inline]
    pub unsafe fn ToInt_Float32(p1: FormatArgImpl_Data, p2: *mut i32, p3: false_type, p4: false_type) -> bool { false }

    #[inline]
    pub unsafe fn ToInt_Simd128(p1: FormatArgImpl_Data, p2: *mut i32, p3: false_type, p4: false_type) -> bool { false }

    #[inline]
    pub unsafe fn Dispatch_int128(
        arg: FormatArgImpl_Data,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::ToInt_int128(
                arg,
                out as *mut i32,
                *(&mut rt::zeroed!(is_integral_int128) as *mut is_integral_int128 as *mut false_type),
                *(&mut rt::zeroed!(is_enum_int128) as *mut is_enum_int128 as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_int128(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(FormatConvertImpl_int128(
            *FormatArgImpl_Manager_int128_0::Value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn Dispatch_int128_c(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::Dispatch_int128(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn Dispatch_VoidPtr(
        arg: FormatArgImpl_Data,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::ToInt_VoidPtr(
                arg,
                out as *mut i32,
                *(&mut rt::zeroed!(is_integral_VoidPtr) as *mut is_integral_VoidPtr as *mut false_type),
                *(&mut rt::zeroed!(is_enum_VoidPtr) as *mut is_enum_VoidPtr as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_VoidPtr(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult_262144>(FormatConvertImpl_VoidPtr(
            rt::same_bytes(FormatArgImpl_Manager_VoidPtr_2::Value(arg)),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn Dispatch_VoidPtr_c(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::Dispatch_VoidPtr(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn Dispatch_uint128(
        arg: FormatArgImpl_Data,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::ToInt_uint128(
                arg,
                out as *mut i32,
                *(&mut rt::zeroed!(is_integral_uint128) as *mut is_integral_uint128 as *mut false_type),
                *(&mut rt::zeroed!(is_enum_uint128) as *mut is_enum_uint128 as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_uint128(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(FormatConvertImpl_uint128(
            rt::same_bytes(*FormatArgImpl_Manager_uint128_0::Value(arg)),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn Dispatch_uint128_c(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::Dispatch_uint128(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn Dispatch_bool(
        arg: FormatArgImpl_Data,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::ToInt_bool(
                arg,
                out as *mut i32,
                *(&mut rt::zeroed!(is_integral_bool) as *mut is_integral_bool as *mut true_type),
                *(&mut rt::zeroed!(is_enum_bool) as *mut is_enum_bool as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_bool(), spec_.conversion_char()) {
            return false;
        }
        FormatConvertImpl_bool_0(FormatArgImpl_Manager_bool_2::Value(arg), spec_, out as *mut FormatSinkImpl).value
    }

    pub unsafe extern "C" fn Dispatch_bool_c(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::Dispatch_bool(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn str_format_internal_Dispatch_i8_Data_FormatConversionSpecImpl_void_ptr_584_b6d73(
        arg: FormatArgImpl_Data,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::str_format_internal_ToInt_i8_Data_i32_ptr_true_type_false_type_564_ca9b9(
                arg,
                out as *mut i32,
                *(&mut rt::zeroed!(__Cr_is_integral_i8_3fce3) as *mut __Cr_is_integral_i8_3fce3 as *mut true_type),
                *(&mut rt::zeroed!(__Cr_is_enum_i8_6b613) as *mut __Cr_is_enum_i8_6b613 as *mut false_type),
            );
        }
        if !Contains(str_format_internal_ArgumentToConv_i8_418_d36aa(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, CharConvertResult>(
            str_format_internal_FormatConvertImpl_i8_FormatConversionSpecImpl_FormatSinkImpl_ptr_8c59d(
                str_format_internal_FormatArgImpl_Manager_i8_2_2bcb3::Value(arg),
                spec_,
                out as *mut FormatSinkImpl,
            ),
        )
        .value
    }

    pub unsafe extern "C" fn str_format_internal_Dispatch_i8_c_Data_FormatConversionSpecImpl_void_ptr_584_d07f8(
        p0: usize,
        p1: FormatConversionSpecImpl,
        p2: *mut rt::c_void,
    ) -> bool {
        Self::str_format_internal_Dispatch_i8_Data_FormatConversionSpecImpl_void_ptr_584_b6d73(
            rt::same_bytes(p0),
            p1,
            p2,
        )
    }

    #[inline]
    pub unsafe fn Dispatch_rtf80(
        arg: FormatArgImpl_Data,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::ToInt_rtf80(
                arg,
                out as *mut i32,
                *(&mut rt::zeroed!(is_integral_rtf80) as *mut is_integral_rtf80 as *mut false_type),
                *(&mut rt::zeroed!(is_enum_rtf80) as *mut is_enum_rtf80 as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_rtf80(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, FloatingConvertResult>(rt::gap::<u8>("value at the border to a library: absl::str_format_internal::FormatConvertImpl, third_party/abseil-cpp/absl/strings/internal/str_format/arg.h:595")).value
    }

    pub unsafe extern "C" fn Dispatch_rtf80_c(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::Dispatch_rtf80(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn Dispatch_isize(
        arg: FormatArgImpl_Data,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::ToInt_isize(
                arg,
                out as *mut i32,
                *(&mut rt::zeroed!(is_integral_isize) as *mut is_integral_isize as *mut true_type),
                *(&mut rt::zeroed!(is_enum_isize) as *mut is_enum_isize as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_isize(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(FormatConvertImpl_isize(
            FormatArgImpl_Manager_isize_2::Value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn Dispatch_isize_c(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::Dispatch_isize(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn Dispatch_i16(arg: FormatArgImpl_Data, spec_: FormatConversionSpecImpl, out: *mut rt::c_void) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::ToInt_i16(
                arg,
                out as *mut i32,
                *(&mut rt::zeroed!(is_integral_i16) as *mut is_integral_i16 as *mut true_type),
                *(&mut rt::zeroed!(is_enum_i16) as *mut is_enum_i16 as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_i16(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(FormatConvertImpl_i16(
            FormatArgImpl_Manager_i16_2::Value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn Dispatch_i16_c(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::Dispatch_i16(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn str_format_internal_Dispatch_i8_Data_FormatConversionSpecImpl_void_ptr_584_7c31e(
        arg: FormatArgImpl_Data,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::str_format_internal_ToInt_i8_Data_i32_ptr_true_type_false_type_564_bc288(
                arg,
                out as *mut i32,
                *(&mut rt::zeroed!(__Cr_is_integral_i8_9da84) as *mut __Cr_is_integral_i8_9da84 as *mut true_type),
                *(&mut rt::zeroed!(__Cr_is_enum_i8_3c1b0) as *mut __Cr_is_enum_i8_3c1b0 as *mut false_type),
            );
        }
        if !Contains(str_format_internal_ArgumentToConv_i8_418_bb517(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(
            str_format_internal_FormatConvertImpl_i8_FormatConversionSpecImpl_FormatSinkImpl_ptr_cec91(
                str_format_internal_FormatArgImpl_Manager_i8_2_01323::Value(arg),
                spec_,
                out as *mut FormatSinkImpl,
            ),
        )
        .value
    }

    pub unsafe extern "C" fn str_format_internal_Dispatch_i8_c_Data_FormatConversionSpecImpl_void_ptr_584_0293a(
        p0: usize,
        p1: FormatConversionSpecImpl,
        p2: *mut rt::c_void,
    ) -> bool {
        Self::str_format_internal_Dispatch_i8_Data_FormatConversionSpecImpl_void_ptr_584_7c31e(
            rt::same_bytes(p0),
            p1,
            p2,
        )
    }

    #[inline]
    pub unsafe fn Dispatch_string_view(
        arg: FormatArgImpl_Data,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::ToInt_string_view(
                arg,
                out as *mut i32,
                *(&mut rt::zeroed!(is_integral_string_view) as *mut is_integral_string_view as *mut false_type),
                *(&mut rt::zeroed!(is_enum_string_view) as *mut is_enum_string_view as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_string_view(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, StringConvertResult>(FormatConvertImpl_string_view(
            *FormatArgImpl_Manager_string_view_0::Value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn Dispatch_string_view_c(
        p0: usize,
        p1: FormatConversionSpecImpl,
        p2: *mut rt::c_void,
    ) -> bool {
        Self::Dispatch_string_view(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn Dispatch_DriverActionSpec(
        arg: FormatArgImpl_Data,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::ToInt_DriverActionSpec(
                arg,
                out as *mut i32,
                *(&mut rt::zeroed!(is_integral_DriverActionSpec) as *mut is_integral_DriverActionSpec
                    as *mut false_type),
                *(&mut rt::zeroed!(is_enum_DriverActionSpec) as *mut is_enum_DriverActionSpec as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_DriverActionSpec(), spec_.conversion_char()) {
            return false;
        }
        FormatConvertImpl_DriverActionSpec(
            FormatArgImpl_Manager_DriverActionSpec_0::Value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        )
        .value
    }

    pub unsafe extern "C" fn Dispatch_DriverActionSpec_c(
        p0: usize,
        p1: FormatConversionSpecImpl,
        p2: *mut rt::c_void,
    ) -> bool {
        Self::Dispatch_DriverActionSpec(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn Dispatch_EdgeSpec(
        arg: FormatArgImpl_Data,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::ToInt_EdgeSpec(
                arg,
                out as *mut i32,
                *(&mut rt::zeroed!(is_integral_EdgeSpec) as *mut is_integral_EdgeSpec as *mut false_type),
                *(&mut rt::zeroed!(is_enum_EdgeSpec) as *mut is_enum_EdgeSpec as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_EdgeSpec(), spec_.conversion_char()) {
            return false;
        }
        FormatConvertImpl_EdgeSpec(FormatArgImpl_Manager_EdgeSpec_0::Value(arg), spec_, out as *mut FormatSinkImpl)
            .value
    }

    pub unsafe extern "C" fn Dispatch_EdgeSpec_c(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::Dispatch_EdgeSpec(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn Dispatch_ModuleGraphSpec(
        arg: FormatArgImpl_Data,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::ToInt_ModuleGraphSpec(
                arg,
                out as *mut i32,
                *(&mut rt::zeroed!(is_integral_ModuleGraphSpec) as *mut is_integral_ModuleGraphSpec as *mut false_type),
                *(&mut rt::zeroed!(is_enum_ModuleGraphSpec) as *mut is_enum_ModuleGraphSpec as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_ModuleGraphSpec(), spec_.conversion_char()) {
            return false;
        }
        FormatConvertImpl_ModuleGraphSpec(
            FormatArgImpl_Manager_ModuleGraphSpec_0::Value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        )
        .value
    }

    pub unsafe extern "C" fn Dispatch_ModuleGraphSpec_c(
        p0: usize,
        p1: FormatConversionSpecImpl,
        p2: *mut rt::c_void,
    ) -> bool {
        Self::Dispatch_ModuleGraphSpec(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn Dispatch_SourceModuleSpec(
        arg: FormatArgImpl_Data,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::ToInt_SourceModuleSpec(
                arg,
                out as *mut i32,
                *(&mut rt::zeroed!(is_integral_SourceModuleSpec) as *mut is_integral_SourceModuleSpec
                    as *mut false_type),
                *(&mut rt::zeroed!(is_enum_SourceModuleSpec) as *mut is_enum_SourceModuleSpec as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_SourceModuleSpec(), spec_.conversion_char()) {
            return false;
        }
        FormatConvertImpl_SourceModuleSpec(
            FormatArgImpl_Manager_SourceModuleSpec_0::Value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        )
        .value
    }

    pub unsafe extern "C" fn Dispatch_SourceModuleSpec_c(
        p0: usize,
        p1: FormatConversionSpecImpl,
        p2: *mut rt::c_void,
    ) -> bool {
        Self::Dispatch_SourceModuleSpec(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn Dispatch_StmtSpec(
        arg: FormatArgImpl_Data,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::ToInt_StmtSpec(
                arg,
                out as *mut i32,
                *(&mut rt::zeroed!(is_integral_StmtSpec) as *mut is_integral_StmtSpec as *mut false_type),
                *(&mut rt::zeroed!(is_enum_StmtSpec) as *mut is_enum_StmtSpec as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_StmtSpec(), spec_.conversion_char()) {
            return false;
        }
        FormatConvertImpl_StmtSpec(FormatArgImpl_Manager_StmtSpec_0::Value(arg), spec_, out as *mut FormatSinkImpl)
            .value
    }

    pub unsafe extern "C" fn Dispatch_StmtSpec_c(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::Dispatch_StmtSpec(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn Dispatch_ThenExportSpec(
        arg: FormatArgImpl_Data,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::ToInt_ThenExportSpec(
                arg,
                out as *mut i32,
                *(&mut rt::zeroed!(is_integral_ThenExportSpec) as *mut is_integral_ThenExportSpec as *mut false_type),
                *(&mut rt::zeroed!(is_enum_ThenExportSpec) as *mut is_enum_ThenExportSpec as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_ThenExportSpec(), spec_.conversion_char()) {
            return false;
        }
        FormatConvertImpl_ThenExportSpec(
            FormatArgImpl_Manager_ThenExportSpec_0::Value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        )
        .value
    }

    pub unsafe extern "C" fn Dispatch_ThenExportSpec_c(
        p0: usize,
        p1: FormatConversionSpecImpl,
        p2: *mut rt::c_void,
    ) -> bool {
        Self::Dispatch_ThenExportSpec(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn Dispatch_Float32(
        arg: FormatArgImpl_Data,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::ToInt_Float32(
                arg,
                out as *mut i32,
                *(&mut rt::zeroed!(is_integral_Float32) as *mut is_integral_Float32 as *mut false_type),
                *(&mut rt::zeroed!(is_enum_Float32) as *mut is_enum_Float32 as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_Float32(), spec_.conversion_char()) {
            return false;
        }
        FormatConvertImpl_Float32(*FormatArgImpl_Manager_Float32_0::Value(arg), spec_, out as *mut FormatSinkImpl).value
    }

    pub unsafe extern "C" fn Dispatch_Float32_c(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::Dispatch_Float32(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn Dispatch_Simd128(
        arg: FormatArgImpl_Data,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::ToInt_Simd128(
                arg,
                out as *mut i32,
                *(&mut rt::zeroed!(is_integral_Simd128) as *mut is_integral_Simd128 as *mut false_type),
                *(&mut rt::zeroed!(is_enum_Simd128) as *mut is_enum_Simd128 as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_Simd128(), spec_.conversion_char()) {
            return false;
        }
        FormatConvertImpl_Simd128(*FormatArgImpl_Manager_Simd128_0::Value(arg), spec_, out as *mut FormatSinkImpl).value
    }

    pub unsafe extern "C" fn Dispatch_Simd128_c(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::Dispatch_Simd128(rt::same_bytes(p0), p1, p2)
    }
}
