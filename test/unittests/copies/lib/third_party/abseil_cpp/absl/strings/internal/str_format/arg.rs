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
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::numeric::int128::{int128, uint128};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::arg::{
    ArgConvertResult, FormatArgImpl, FormatArgImpl_Data, FormatArgImpl_Manager_string_view_0, VoidPtr,
    str_format_internal_ArgumentToConv_418_daf2d, str_format_internal_ArgumentToConv_418_dff85,
    str_format_internal_FormatArgImpl_Manager_5d52b, str_format_internal_FormatArgImpl_Manager_e4055,
};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::extension::{
    Contains, FormatConversionCharInternal, FormatConversionSpecImpl, FormatSinkImpl,
};
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatConversionCharSet;
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float::Float32;
use crate::test_::unittests::copies::src::utils::boxed_float::AbslStringify_FormatSink;
use crate::third_party::re2::src::re2::dfa::DFA_State;

pub unsafe fn FormatConvertImpl_DriverActionSpec(
    v: *const DriverActionSpec,
    p2: FormatConversionSpecImpl,
    sink: *mut FormatSinkImpl,
) -> ArgConvertResult<524288> {
    let mut fs = FormatSinkImpl::Wrap_FormatSink(sink);
    AbslStringify_FormatSink_DriverActionSpec(&raw mut fs, v);
    ArgConvertResult::<524288> { value: true }
}

pub unsafe fn FormatConvertImpl_EdgeSpec(
    v: *const EdgeSpec,
    p2: FormatConversionSpecImpl,
    sink: *mut FormatSinkImpl,
) -> ArgConvertResult<524288> {
    let mut fs = FormatSinkImpl::Wrap_FormatSink(sink);
    AbslStringify_FormatSink_EdgeSpec(&raw mut fs, v);
    ArgConvertResult::<524288> { value: true }
}

pub unsafe fn FormatConvertImpl_ModuleGraphSpec(
    v: *const ModuleGraphSpec,
    p2: FormatConversionSpecImpl,
    sink: *mut FormatSinkImpl,
) -> ArgConvertResult<524288> {
    let mut fs = FormatSinkImpl::Wrap_FormatSink(sink);
    AbslStringify_FormatSink_ModuleGraphSpec(&raw mut fs, v);
    ArgConvertResult::<524288> { value: true }
}

pub unsafe fn FormatConvertImpl_SourceModuleSpec(
    v: *const SourceModuleSpec,
    p2: FormatConversionSpecImpl,
    sink: *mut FormatSinkImpl,
) -> ArgConvertResult<524288> {
    let mut fs = FormatSinkImpl::Wrap_FormatSink(sink);
    AbslStringify_FormatSink_SourceModuleSpec(&raw mut fs, v);
    ArgConvertResult::<524288> { value: true }
}

pub unsafe fn FormatConvertImpl_StmtSpec(
    v: *const StmtSpec,
    p2: FormatConversionSpecImpl,
    sink: *mut FormatSinkImpl,
) -> ArgConvertResult<524288> {
    let mut fs = FormatSinkImpl::Wrap_FormatSink(sink);
    AbslStringify_FormatSink_StmtSpec(&raw mut fs, v);
    ArgConvertResult::<524288> { value: true }
}

pub unsafe fn FormatConvertImpl_ThenExportSpec(
    v: *const ThenExportSpec,
    p2: FormatConversionSpecImpl,
    sink: *mut FormatSinkImpl,
) -> ArgConvertResult<524288> {
    let mut fs = FormatSinkImpl::Wrap_FormatSink(sink);
    AbslStringify_FormatSink_ThenExportSpec(&raw mut fs, v);
    ArgConvertResult::<524288> { value: true }
}

pub unsafe fn FormatConvertImpl_Float32(
    v: Float32,
    p2: FormatConversionSpecImpl,
    sink: *mut FormatSinkImpl,
) -> ArgConvertResult<524288> {
    let mut fs = FormatSinkImpl::Wrap_FormatSink(sink);
    AbslStringify_FormatSink(&raw mut fs, v);
    ArgConvertResult::<524288> { value: true }
}

pub unsafe fn FormatConvertImpl_Simd128(
    v: Simd128,
    p2: FormatConversionSpecImpl,
    sink: *mut FormatSinkImpl,
) -> ArgConvertResult<524288> {
    let mut fs = FormatSinkImpl::Wrap_FormatSink(sink);
    crate::test_::unittests::copies::src::common::simd128::AbslStringify_FormatSink(&raw mut fs, v);
    ArgConvertResult::<524288> { value: true }
}

impl VoidPtr {
    #[inline]
    pub unsafe fn new_State_0(ptr: *mut DFA_State) -> Self {
        Self { value: if !ptr.is_null() { ptr as usize } else { 0 } }
    }
}

#[inline]
pub unsafe fn ExtractCharSet_131067(p1: ArgConvertResult<0x1fffb>) -> FormatConversionCharSet { 0x1fffb }

/// This function needs to be a template due to ambiguity regarding type
/// conversions.
pub unsafe fn FormatConvertImpl_bool_0(
    v: bool,
    conv: FormatConversionSpecImpl,
    sink: *mut FormatSinkImpl,
) -> ArgConvertResult<655355> {
    if conv.conversion_char() == FormatConversionCharInternal::v {
        return ArgConvertResult::<655355> { value: ConvertBoolArg(v, sink) };
    }
    rt::same_bytes(FormatConvertImpl_i32(v as i32, conv, sink))
}

#[inline]
pub unsafe fn ArgumentToConv_i8() -> FormatConversionCharSet {
    ExtractCharSet_131067(ArgConvertResult::<0x1fffb> { value: false })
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
    pub unsafe fn new_string_view(value: *const basic_string_view<i8, char_traits_i8>) -> Self {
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

impl str_format_internal_FormatArgImpl_Manager_5d52b<VoidPtr> {
    #[inline]
    pub unsafe fn str_format_internal_Value_Data_51acd(mut arg: FormatArgImpl_Data) -> VoidPtr {
        let mut value = rt::room!(VoidPtr);
        rt::memcpy_inline(&raw mut value as *mut rt::c_void, arg.buf() as *const rt::c_void, size_of::<VoidPtr>());
        value
    }
}

impl str_format_internal_FormatArgImpl_Manager_5d52b<bool> {
    #[inline]
    pub unsafe fn str_format_internal_Value_Data_23ff9(mut arg: FormatArgImpl_Data) -> bool {
        let mut value = false;
        rt::memcpy_inline(&raw mut value as *mut rt::c_void, arg.buf() as *const rt::c_void, size_of::<bool>());
        value
    }
}

impl FormatArgImpl {
    #[inline]
    pub unsafe fn Init_int128(this: *mut Self, value: *const int128) {
        (*this).data_ = str_format_internal_FormatArgImpl_Manager_e4055::<int128>::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_int128_c);
    }

    #[inline]
    pub unsafe fn Init_VoidPtr(this: *mut Self, value: *const VoidPtr) {
        (*this).data_ =
            str_format_internal_FormatArgImpl_Manager_5d52b::<VoidPtr>::str_format_internal_SetValue_T_ff425(value);
        (*this).dispatcher_ = Some(Self::Dispatch_VoidPtr_c);
    }

    #[inline]
    pub unsafe fn Init_uint128(this: *mut Self, value: *const uint128) {
        (*this).data_ = str_format_internal_FormatArgImpl_Manager_e4055::<uint128>::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_uint128_c);
    }

    #[inline]
    pub unsafe fn Init_bool(this: *mut Self, value: *const bool) {
        (*this).data_ =
            str_format_internal_FormatArgImpl_Manager_5d52b::<bool>::str_format_internal_SetValue_T_ff425(value);
        (*this).dispatcher_ = Some(Self::Dispatch_bool_c);
    }

    #[inline]
    pub unsafe fn str_format_internal_Init_i8_i8_ref_543_1a143(this: *mut Self, value: *const i8) {
        (*this).data_ =
            str_format_internal_FormatArgImpl_Manager_5d52b::<i8>::str_format_internal_SetValue_T_b2fb5(value);
        (*this).dispatcher_ =
            Some(Self::str_format_internal_Dispatch_i8_c_Data_FormatConversionSpecImpl_void_ptr_584_d07f8);
    }

    #[inline]
    pub unsafe fn Init_rtf80(this: *mut Self, value: *const rt::f80) {
        (*this).data_ = str_format_internal_FormatArgImpl_Manager_e4055::<rt::f80>::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_rtf80_c);
    }

    #[inline]
    pub unsafe fn Init_isize(this: *mut Self, value: *const isize) {
        (*this).data_ =
            str_format_internal_FormatArgImpl_Manager_5d52b::<isize>::str_format_internal_SetValue_T_b2fb5(value);
        (*this).dispatcher_ = Some(Self::Dispatch_isize_c);
    }

    #[inline]
    pub unsafe fn Init_i16(this: *mut Self, value: *const i16) {
        (*this).data_ =
            str_format_internal_FormatArgImpl_Manager_5d52b::<i16>::str_format_internal_SetValue_T_b2fb5(value);
        (*this).dispatcher_ = Some(Self::Dispatch_i16_c);
    }

    #[inline]
    pub unsafe fn str_format_internal_Init_i8_i8_ref_543_89f9a(this: *mut Self, value: *const i8) {
        (*this).data_ =
            str_format_internal_FormatArgImpl_Manager_5d52b::<i8>::str_format_internal_SetValue_T_b2fb5(value);
        (*this).dispatcher_ =
            Some(Self::str_format_internal_Dispatch_i8_c_Data_FormatConversionSpecImpl_void_ptr_584_0293a);
    }

    #[inline]
    pub unsafe fn Init_string_view(this: *mut Self, value: *const basic_string_view<i8, char_traits_i8>) {
        (*this).data_ = FormatArgImpl_Manager_string_view_0::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_string_view_c);
    }

    #[inline]
    pub unsafe fn Init_DriverActionSpec(this: *mut Self, value: *const DriverActionSpec) {
        (*this).data_ = str_format_internal_FormatArgImpl_Manager_e4055::<DriverActionSpec>::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_DriverActionSpec_c);
    }

    #[inline]
    pub unsafe fn Init_EdgeSpec(this: *mut Self, value: *const EdgeSpec) {
        (*this).data_ = str_format_internal_FormatArgImpl_Manager_e4055::<EdgeSpec>::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_EdgeSpec_c);
    }

    #[inline]
    pub unsafe fn Init_ModuleGraphSpec(this: *mut Self, value: *const ModuleGraphSpec) {
        (*this).data_ = str_format_internal_FormatArgImpl_Manager_e4055::<ModuleGraphSpec>::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_ModuleGraphSpec_c);
    }

    #[inline]
    pub unsafe fn Init_SourceModuleSpec(this: *mut Self, value: *const SourceModuleSpec) {
        (*this).data_ = str_format_internal_FormatArgImpl_Manager_e4055::<SourceModuleSpec>::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_SourceModuleSpec_c);
    }

    #[inline]
    pub unsafe fn Init_StmtSpec(this: *mut Self, value: *const StmtSpec) {
        (*this).data_ = str_format_internal_FormatArgImpl_Manager_e4055::<StmtSpec>::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_StmtSpec_c);
    }

    #[inline]
    pub unsafe fn Init_ThenExportSpec(this: *mut Self, value: *const ThenExportSpec) {
        (*this).data_ = str_format_internal_FormatArgImpl_Manager_e4055::<ThenExportSpec>::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_ThenExportSpec_c);
    }

    #[inline]
    pub unsafe fn Init_Float32(this: *mut Self, value: *const Float32) {
        (*this).data_ = str_format_internal_FormatArgImpl_Manager_e4055::<Float32>::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_Float32_c);
    }

    #[inline]
    pub unsafe fn Init_Simd128(this: *mut Self, value: *const Simd128) {
        (*this).data_ = str_format_internal_FormatArgImpl_Manager_e4055::<Simd128>::SetValue(value);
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
    pub unsafe fn ToInt_bool(
        arg: FormatArgImpl_Data,
        out: *mut i32,
        p3: integral_constant<bool>,
        p4: integral_constant<bool>,
    ) -> bool {
        *out = Self::ToIntVal_bool(
            str_format_internal_FormatArgImpl_Manager_5d52b::<bool>::str_format_internal_Value_Data_23ff9(arg),
        );
        true
    }

    #[inline]
    pub unsafe fn ToInt_isize(
        arg: FormatArgImpl_Data,
        out: *mut i32,
        p3: integral_constant<bool>,
        p4: integral_constant<bool>,
    ) -> bool {
        *out = Self::ToIntVal_isize(
            str_format_internal_FormatArgImpl_Manager_5d52b::<isize>::str_format_internal_Value_Data_736ab(arg),
        );
        true
    }

    #[inline]
    pub unsafe fn ToInt_i16(
        arg: FormatArgImpl_Data,
        out: *mut i32,
        p3: integral_constant<bool>,
        p4: integral_constant<bool>,
    ) -> bool {
        *out = Self::ToIntVal_i16(
            str_format_internal_FormatArgImpl_Manager_5d52b::<i16>::str_format_internal_Value_Data_736ab(arg),
        );
        true
    }

    #[inline]
    pub unsafe fn Dispatch_int128(
        arg: FormatArgImpl_Data,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::ToInt_false_type(
                arg,
                out as *mut i32,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !Contains(str_format_internal_ArgumentToConv_418_daf2d::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<655355>>(FormatConvertImpl_int128(
            *str_format_internal_FormatArgImpl_Manager_e4055::<int128>::Value(arg),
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
            return Self::ToInt_false_type(
                arg,
                out as *mut i32,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !Contains(str_format_internal_ArgumentToConv_418_daf2d::<262144>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<262144>>(FormatConvertImpl_VoidPtr(
            rt::same_bytes(
                str_format_internal_FormatArgImpl_Manager_5d52b::<VoidPtr>::str_format_internal_Value_Data_51acd(arg),
            ),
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
            return Self::ToInt_false_type(
                arg,
                out as *mut i32,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !Contains(str_format_internal_ArgumentToConv_418_daf2d::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<655355>>(FormatConvertImpl_uint128(
            rt::same_bytes(*str_format_internal_FormatArgImpl_Manager_e4055::<uint128>::Value(arg)),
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
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !Contains(str_format_internal_ArgumentToConv_418_daf2d::<655355>(), spec_.conversion_char()) {
            return false;
        }
        FormatConvertImpl_bool_0(
            str_format_internal_FormatArgImpl_Manager_5d52b::<bool>::str_format_internal_Value_Data_23ff9(arg),
            spec_,
            out as *mut FormatSinkImpl,
        )
        .value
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
            return Self::ToInt(
                arg,
                out as *mut i32,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !Contains(ArgumentToConv_i8(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<0x1fffb>>(
            str_format_internal_FormatConvertImpl_i8_FormatConversionSpecImpl_FormatSinkImpl_ptr_8c59d(
                str_format_internal_FormatArgImpl_Manager_5d52b::<i8>::str_format_internal_Value_Data_736ab(arg),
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
            return Self::ToInt_false_type(
                arg,
                out as *mut i32,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !Contains(str_format_internal_ArgumentToConv_418_dff85(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<0x9fe00>>(rt::gap::<u8>("value at the border to a library: absl::str_format_internal::FormatConvertImpl, third_party/abseil-cpp/absl/strings/internal/str_format/arg.h:595")).value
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
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !Contains(str_format_internal_ArgumentToConv_418_daf2d::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<655355>>(FormatConvertImpl_isize(
            str_format_internal_FormatArgImpl_Manager_5d52b::<isize>::str_format_internal_Value_Data_736ab(arg),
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
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !Contains(str_format_internal_ArgumentToConv_418_daf2d::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<655355>>(FormatConvertImpl_i16(
            str_format_internal_FormatArgImpl_Manager_5d52b::<i16>::str_format_internal_Value_Data_736ab(arg),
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
            return Self::ToInt(
                arg,
                out as *mut i32,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !Contains(str_format_internal_ArgumentToConv_418_daf2d::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<655355>>(
            str_format_internal_FormatConvertImpl_i8_FormatConversionSpecImpl_FormatSinkImpl_ptr_cec91(
                str_format_internal_FormatArgImpl_Manager_5d52b::<i8>::str_format_internal_Value_Data_736ab(arg),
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
            return Self::ToInt_false_type(
                arg,
                out as *mut i32,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !Contains(str_format_internal_ArgumentToConv_418_daf2d::<524292>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<524292>>(FormatConvertImpl_string_view(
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
            return Self::ToInt_false_type(
                arg,
                out as *mut i32,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !Contains(str_format_internal_ArgumentToConv_418_daf2d::<524288>(), spec_.conversion_char()) {
            return false;
        }
        FormatConvertImpl_DriverActionSpec(
            str_format_internal_FormatArgImpl_Manager_e4055::<DriverActionSpec>::Value(arg),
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
            return Self::ToInt_false_type(
                arg,
                out as *mut i32,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !Contains(str_format_internal_ArgumentToConv_418_daf2d::<524288>(), spec_.conversion_char()) {
            return false;
        }
        FormatConvertImpl_EdgeSpec(
            str_format_internal_FormatArgImpl_Manager_e4055::<EdgeSpec>::Value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        )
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
            return Self::ToInt_false_type(
                arg,
                out as *mut i32,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !Contains(str_format_internal_ArgumentToConv_418_daf2d::<524288>(), spec_.conversion_char()) {
            return false;
        }
        FormatConvertImpl_ModuleGraphSpec(
            str_format_internal_FormatArgImpl_Manager_e4055::<ModuleGraphSpec>::Value(arg),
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
            return Self::ToInt_false_type(
                arg,
                out as *mut i32,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !Contains(str_format_internal_ArgumentToConv_418_daf2d::<524288>(), spec_.conversion_char()) {
            return false;
        }
        FormatConvertImpl_SourceModuleSpec(
            str_format_internal_FormatArgImpl_Manager_e4055::<SourceModuleSpec>::Value(arg),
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
            return Self::ToInt_false_type(
                arg,
                out as *mut i32,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !Contains(str_format_internal_ArgumentToConv_418_daf2d::<524288>(), spec_.conversion_char()) {
            return false;
        }
        FormatConvertImpl_StmtSpec(
            str_format_internal_FormatArgImpl_Manager_e4055::<StmtSpec>::Value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        )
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
            return Self::ToInt_false_type(
                arg,
                out as *mut i32,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !Contains(str_format_internal_ArgumentToConv_418_daf2d::<524288>(), spec_.conversion_char()) {
            return false;
        }
        FormatConvertImpl_ThenExportSpec(
            str_format_internal_FormatArgImpl_Manager_e4055::<ThenExportSpec>::Value(arg),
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
            return Self::ToInt_false_type(
                arg,
                out as *mut i32,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !Contains(str_format_internal_ArgumentToConv_418_daf2d::<524288>(), spec_.conversion_char()) {
            return false;
        }
        FormatConvertImpl_Float32(
            *str_format_internal_FormatArgImpl_Manager_e4055::<Float32>::Value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        )
        .value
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
            return Self::ToInt_false_type(
                arg,
                out as *mut i32,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !Contains(str_format_internal_ArgumentToConv_418_daf2d::<524288>(), spec_.conversion_char()) {
            return false;
        }
        FormatConvertImpl_Simd128(
            *str_format_internal_FormatArgImpl_Manager_e4055::<Simd128>::Value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        )
        .value
    }

    pub unsafe extern "C" fn Dispatch_Simd128_c(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::Dispatch_Simd128(rt::same_bytes(p0), p1, p2)
    }
}
