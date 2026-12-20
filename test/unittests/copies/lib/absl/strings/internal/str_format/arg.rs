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

use crate::imports;
use crate::experimental::fuzztests::modules_fuzztest::{
    DriverActionSpec, EdgeSpec, ModuleGraphSpec, SourceModuleSpec, StmtSpec, ThenExportSpec,
};
use crate::imports::{
    convert_bool_arg, format_convert_impl_i16, format_convert_impl_i32, format_convert_impl_i8,
    format_convert_impl_i8_2, format_convert_impl_int128, format_convert_impl_isize, format_convert_impl_string_view,
    format_convert_impl_uint128,
};
use crate::lib::absl::numeric::int128::{Int128, Uint128};
use crate::lib::absl::strings::internal::str_format::arg;
use crate::lib::absl::strings::internal::str_format::arg::{
    ArgConvertResult, CharConvertResult, FloatingConvertResult, FormatArgImpl, FormatArgImplData, FormatArgImplManager,
    FormatArgImplManagerByPointer, IntegralConvertResult, StringConvertResult, VoidPtr, argument_to_conv_2,
    argument_to_conv_3,
};
use crate::lib::absl::strings::internal::str_format::extension::{
    FormatConversionCharInternal, FormatConversionSpecImpl, FormatSinkImpl, contains,
};
use crate::lib::absl::strings::str_format::{FormatConversionCharSet, format_conversion_char_set};
use crate::lib::string_view::string_view;
use crate::lib::type_traits::false_type;
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float::Float32;
use crate::third_party::re2::src::re2::dfa::DFAState;
use crate::third_party::re2::src::re2::prog::ProgMatchKind;

impl VoidPtr {
    #[inline]
    pub unsafe fn new(ptr: *mut DFAState) -> Self { Self { value: if !ptr.is_null() { ptr as usize } else { 0 } } }
}

#[inline]
pub unsafe fn extract_char_set(p1: CharConvertResult) -> FormatConversionCharSet { 0x1fffb }

/// This function needs to be a template due to ambiguity regarding type
/// conversions.
pub unsafe fn format_convert_impl(
    v: bool,
    conv: FormatConversionSpecImpl,
    sink: *mut FormatSinkImpl,
) -> IntegralConvertResult {
    if conv.conversion_char() == FormatConversionCharInternal::V {
        return IntegralConvertResult { value: convert_bool_arg(v, sink) };
    }
    rt::same_bytes(format_convert_impl_i32(v as i32, conv, sink))
}

#[inline]
pub unsafe fn argument_to_conv() -> FormatConversionCharSet { extract_char_set(CharConvertResult { value: false }) }

impl FormatArgImplManager<VoidPtr> {
    #[inline]
    pub unsafe fn value_void_ptr(mut arg: FormatArgImplData) -> VoidPtr {
        let mut value = rt::room!(VoidPtr);
        rt::memcpy_inline(&raw mut value as *mut rt::c_void, arg.buf() as *const rt::c_void, size_of::<VoidPtr>());
        value
    }
}

impl FormatArgImplManager<bool> {
    #[inline]
    pub unsafe fn value_bool(mut arg: FormatArgImplData) -> bool {
        let mut value = false;
        rt::memcpy_inline(&raw mut value as *mut rt::c_void, arg.buf() as *const rt::c_void, size_of::<bool>());
        value
    }
}

impl FormatArgImpl {
    #[inline]
    pub unsafe fn from_i8_ptr(value: *mut i8) -> Self {
        let mut this = Self { data: rt::room!(FormatArgImplData), dispatcher: None };
        Self::init_str(&raw mut this, &(value as *const i8));
        this
    }

    #[inline]
    pub unsafe fn from_dfa_state(value: *mut DFAState) -> Self {
        let mut this = Self { data: rt::room!(FormatArgImplData), dispatcher: None };
        Self::init_void_ptr(&raw mut this, &VoidPtr::new(value));
        this
    }

    #[inline]
    pub unsafe fn from_match_kind(value: ProgMatchKind) -> Self {
        let mut this = Self { data: rt::room!(FormatArgImplData), dispatcher: None };
        Self::init_u32(&raw mut this, &(value as u32));
        this
    }

    #[inline]
    pub unsafe fn from_i8(value: *const i8) -> Self {
        let mut this = Self { data: rt::room!(FormatArgImplData), dispatcher: None };
        Self::init_i8_2(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn init_int128(this: *mut Self, value: *const Int128) {
        (*this).data = FormatArgImplManagerByPointer::<Int128>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_int128);
    }

    #[inline]
    pub unsafe fn init_void_ptr(this: *mut Self, value: *const VoidPtr) {
        (*this).data = FormatArgImplManager::<VoidPtr>::set_value_2(value);
        (*this).dispatcher = Some(Self::dispatch_c_void_ptr);
    }

    #[inline]
    pub unsafe fn init_uint128(this: *mut Self, value: *const Uint128) {
        (*this).data = FormatArgImplManagerByPointer::<Uint128>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_uint128);
    }

    #[inline]
    pub unsafe fn init_bool(this: *mut Self, value: *const bool) {
        (*this).data = FormatArgImplManager::<bool>::set_value_2(value);
        (*this).dispatcher = Some(Self::dispatch_c_bool);
    }

    #[inline]
    pub unsafe fn init_i8(this: *mut Self, value: *const i8) {
        (*this).data = FormatArgImplManager::<i8>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_i8);
    }

    #[inline]
    pub unsafe fn init_rtf80(this: *mut Self, value: *const rt::f80) {
        (*this).data = FormatArgImplManagerByPointer::<rt::f80>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_rtf80);
    }

    #[inline]
    pub unsafe fn init_isize(this: *mut Self, value: *const isize) {
        (*this).data = FormatArgImplManager::<isize>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_isize);
    }

    #[inline]
    pub unsafe fn init_i16(this: *mut Self, value: *const i16) {
        (*this).data = FormatArgImplManager::<i16>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_i16);
    }

    #[inline]
    pub unsafe fn init_i8_2(this: *mut Self, value: *const i8) {
        (*this).data = FormatArgImplManager::<i8>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_i8_2);
    }

    #[inline]
    pub unsafe fn init_string_view(this: *mut Self, value: *const string_view) {
        (*this).data = FormatArgImplManagerByPointer::<string_view>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_string_view);
    }

    #[inline]
    pub unsafe fn init_driver_action_spec(this: *mut Self, value: *const DriverActionSpec) {
        (*this).data = FormatArgImplManagerByPointer::<DriverActionSpec>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_driver_action_spec);
    }

    #[inline]
    pub unsafe fn init_edge_spec(this: *mut Self, value: *const EdgeSpec) {
        (*this).data = FormatArgImplManagerByPointer::<EdgeSpec>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_edge_spec);
    }

    #[inline]
    pub unsafe fn init_module_graph_spec(this: *mut Self, value: *const ModuleGraphSpec) {
        (*this).data = FormatArgImplManagerByPointer::<ModuleGraphSpec>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_module_graph_spec);
    }

    #[inline]
    pub unsafe fn init_source_module_spec(this: *mut Self, value: *const SourceModuleSpec) {
        (*this).data = FormatArgImplManagerByPointer::<SourceModuleSpec>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_source_module_spec);
    }

    #[inline]
    pub unsafe fn init_stmt_spec(this: *mut Self, value: *const StmtSpec) {
        (*this).data = FormatArgImplManagerByPointer::<StmtSpec>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_stmt_spec);
    }

    #[inline]
    pub unsafe fn init_then_export_spec(this: *mut Self, value: *const ThenExportSpec) {
        (*this).data = FormatArgImplManagerByPointer::<ThenExportSpec>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_then_export_spec);
    }

    #[inline]
    pub unsafe fn init_float32(this: *mut Self, value: *const Float32) {
        (*this).data = FormatArgImplManagerByPointer::<Float32>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_float32);
    }

    #[inline]
    pub unsafe fn init_simd128(this: *mut Self, value: *const Simd128) {
        (*this).data = FormatArgImplManagerByPointer::<Simd128>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_simd128);
    }

    #[inline]
    pub unsafe fn to_int_val_bool(val: bool) -> i32 {
        if val as usize > i32::MAX as usize {
            return i32::MAX;
        }
        val as i32
    }

    #[inline]
    pub unsafe fn to_int_val_isize(val: isize) -> i32 {
        if val > i32::MAX as isize {
            return i32::MAX;
        } else if val < i32::MIN as isize {
            return i32::MIN;
        }
        val as i32
    }

    #[inline]
    pub unsafe fn to_int_val_i16(val: i16) -> i32 {
        if val as isize > i32::MAX as isize {
            return i32::MAX;
        } else if (val as isize) < i32::MIN as isize {
            return i32::MIN;
        }
        val as i32
    }

    #[inline]
    pub unsafe fn to_int_bool(arg: FormatArgImplData, out: *mut i32, p3: false_type, p4: false_type) -> bool {
        *out = Self::to_int_val_bool(FormatArgImplManager::<bool>::value_bool(arg));
        true
    }

    #[inline]
    pub unsafe fn dispatch_int128(
        arg: FormatArgImplData,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int_false_type(
                arg,
                out as *mut i32,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                false_type { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(arg::argument_to_conv::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(format_convert_impl_int128(
            *FormatArgImplManagerByPointer::<Int128>::value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_int128(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_int128(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn dispatch_void_ptr(
        arg: FormatArgImplData,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int_false_type(
                arg,
                out as *mut i32,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                false_type { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(argument_to_conv_2::<{ format_conversion_char_set::P }>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<{ format_conversion_char_set::P }>>(imports::format_convert_impl(
            rt::same_bytes(FormatArgImplManager::<VoidPtr>::value_void_ptr(arg)),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_void_ptr(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_void_ptr(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn dispatch_uint128(
        arg: FormatArgImplData,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int_false_type(
                arg,
                out as *mut i32,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                false_type { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(arg::argument_to_conv::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(format_convert_impl_uint128(
            rt::same_bytes(*FormatArgImplManagerByPointer::<Uint128>::value(arg)),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_uint128(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_uint128(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn dispatch_bool(arg: FormatArgImplData, spec_: FormatConversionSpecImpl, out: *mut rt::c_void) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int_bool(
                arg,
                out as *mut i32,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                false_type { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(arg::argument_to_conv::<655355>(), spec_.conversion_char()) {
            return false;
        }
        format_convert_impl(FormatArgImplManager::<bool>::value_bool(arg), spec_, out as *mut FormatSinkImpl).value
    }

    pub unsafe extern "C" fn dispatch_c_bool(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_bool(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn dispatch_i8(arg: FormatArgImplData, spec_: FormatConversionSpecImpl, out: *mut rt::c_void) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int::<i8>(
                arg,
                out as *mut i32,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                false_type { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(argument_to_conv(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, CharConvertResult>(format_convert_impl_i8(
            FormatArgImplManager::<i8>::value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_i8(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_i8(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn dispatch_rtf80(
        arg: FormatArgImplData,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int_false_type(
                arg,
                out as *mut i32,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                false_type { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(argument_to_conv_3(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, FloatingConvertResult>(rt::gap::<u8>("value at the border to a library: absl::str_format_internal::FormatConvertImpl, third_party/abseil-cpp/absl/strings/internal/str_format/arg.h:595")).value
    }

    pub unsafe extern "C" fn dispatch_c_rtf80(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_rtf80(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn dispatch_isize(
        arg: FormatArgImplData,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int::<isize>(
                arg,
                out as *mut i32,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                false_type { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(arg::argument_to_conv::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(format_convert_impl_isize(
            FormatArgImplManager::<isize>::value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_isize(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_isize(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn dispatch_i16(arg: FormatArgImplData, spec_: FormatConversionSpecImpl, out: *mut rt::c_void) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int::<i16>(
                arg,
                out as *mut i32,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                false_type { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(arg::argument_to_conv::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(format_convert_impl_i16(
            FormatArgImplManager::<i16>::value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_i16(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_i16(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn dispatch_i8_2(arg: FormatArgImplData, spec_: FormatConversionSpecImpl, out: *mut rt::c_void) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int::<i8>(
                arg,
                out as *mut i32,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                false_type { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(arg::argument_to_conv::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(format_convert_impl_i8_2(
            FormatArgImplManager::<i8>::value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_i8_2(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_i8_2(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn dispatch_string_view(
        arg: FormatArgImplData,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int_false_type(
                arg,
                out as *mut i32,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                false_type { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(arg::argument_to_conv::<524292>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, StringConvertResult>(format_convert_impl_string_view(
            *FormatArgImplManagerByPointer::<string_view>::value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_string_view(
        p0: usize,
        p1: FormatConversionSpecImpl,
        p2: *mut rt::c_void,
    ) -> bool {
        Self::dispatch_string_view(rt::same_bytes(p0), p1, p2)
    }

    pub unsafe extern "C" fn dispatch_c_driver_action_spec(
        p0: usize,
        p1: FormatConversionSpecImpl,
        p2: *mut rt::c_void,
    ) -> bool {
        Self::dispatch::<DriverActionSpec>(rt::same_bytes(p0), p1, p2)
    }

    pub unsafe extern "C" fn dispatch_c_edge_spec(
        p0: usize,
        p1: FormatConversionSpecImpl,
        p2: *mut rt::c_void,
    ) -> bool {
        Self::dispatch::<EdgeSpec>(rt::same_bytes(p0), p1, p2)
    }

    pub unsafe extern "C" fn dispatch_c_module_graph_spec(
        p0: usize,
        p1: FormatConversionSpecImpl,
        p2: *mut rt::c_void,
    ) -> bool {
        Self::dispatch::<ModuleGraphSpec>(rt::same_bytes(p0), p1, p2)
    }

    pub unsafe extern "C" fn dispatch_c_source_module_spec(
        p0: usize,
        p1: FormatConversionSpecImpl,
        p2: *mut rt::c_void,
    ) -> bool {
        Self::dispatch::<SourceModuleSpec>(rt::same_bytes(p0), p1, p2)
    }

    pub unsafe extern "C" fn dispatch_c_stmt_spec(
        p0: usize,
        p1: FormatConversionSpecImpl,
        p2: *mut rt::c_void,
    ) -> bool {
        Self::dispatch::<StmtSpec>(rt::same_bytes(p0), p1, p2)
    }

    pub unsafe extern "C" fn dispatch_c_then_export_spec(
        p0: usize,
        p1: FormatConversionSpecImpl,
        p2: *mut rt::c_void,
    ) -> bool {
        Self::dispatch::<ThenExportSpec>(rt::same_bytes(p0), p1, p2)
    }

    pub unsafe extern "C" fn dispatch_c_float32(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_2::<Float32>(rt::same_bytes(p0), p1, p2)
    }

    pub unsafe extern "C" fn dispatch_c_simd128(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_2::<Simd128>(rt::same_bytes(p0), p1, p2)
    }
}
