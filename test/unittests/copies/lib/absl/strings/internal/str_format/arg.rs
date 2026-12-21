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

use std::marker::PhantomData;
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
use rt::{Place as _, Ptr, Text as _};

impl VoidPtr {
    #[inline]
    pub unsafe fn new(ptr: Ptr<DFAState>) -> Self {
        Self { value: if !ptr.is_null() { ptr.raw() as usize } else { 0 } }
    }
}

#[inline]
pub unsafe fn extract_char_set(p1: CharConvertResult) -> FormatConversionCharSet { 0x1fffb }

/// This function needs to be a template due to ambiguity regarding type
/// conversions.
pub unsafe fn format_convert_impl(
    v: bool,
    conv: FormatConversionSpecImpl,
    sink: Ptr<FormatSinkImpl>,
) -> IntegralConvertResult {
    if conv.conversion_char() == FormatConversionCharInternal::V {
        return IntegralConvertResult { value: convert_bool_arg(v, sink.raw()) };
    }
    rt::same_bytes(format_convert_impl_i32(v as i32, conv, sink.raw()))
}

#[inline]
pub unsafe fn argument_to_conv() -> FormatConversionCharSet { extract_char_set(CharConvertResult { value: false }) }

impl FormatArgImplManager<VoidPtr> {
    #[inline]
    pub unsafe fn value_void_ptr(arg: FormatArgImplData) -> VoidPtr {
        let mut value = rt::room!(VoidPtr);
        rt::memcpy_inline(value.p().cast::<rt::c_void>(), arg.buf().cast::<rt::c_void>(), size_of::<VoidPtr>());
        value
    }
}

impl FormatArgImplManager<bool> {
    #[inline]
    pub unsafe fn value_bool(arg: FormatArgImplData) -> bool {
        let mut value = false;
        rt::memcpy_inline(value.p().cast::<rt::c_void>(), arg.buf().cast::<rt::c_void>(), size_of::<bool>());
        value
    }
}

impl FormatArgImpl {
    #[inline]
    pub unsafe fn from_dfa_state(value: Ptr<DFAState>) -> Self {
        let this = Self { data: rt::room!(FormatArgImplData), dispatcher: None };
        this.init_void_ptr(Ptr::to(&mut VoidPtr::new(value)));
        this
    }

    #[inline]
    pub unsafe fn from_match_kind(value: ProgMatchKind) -> Self {
        let this = Self { data: rt::room!(FormatArgImplData), dispatcher: None };
        this.init_u32(Ptr::to(&mut (value as u32)));
        this
    }

    #[inline]
    pub unsafe fn from_i8(value: Ptr<i8>) -> Self {
        let this = Self { data: rt::room!(FormatArgImplData), dispatcher: None };
        this.init_i8_2(value);
        this
    }

    #[inline]
    pub unsafe fn init_int128(&self, value: Ptr<Int128>) {
        self.m().data = FormatArgImplManagerByPointer::set_value(value);
        self.m().dispatcher = Some(Self::dispatch_c_int128);
    }

    #[inline]
    pub unsafe fn init_void_ptr(&self, value: Ptr<VoidPtr>) {
        self.m().data = FormatArgImplManager::set_value_2(value);
        self.m().dispatcher = Some(Self::dispatch_c_void_ptr);
    }

    #[inline]
    pub unsafe fn init_uint128(&self, value: Ptr<Uint128>) {
        self.m().data = FormatArgImplManagerByPointer::set_value(value);
        self.m().dispatcher = Some(Self::dispatch_c_uint128);
    }

    #[inline]
    pub unsafe fn init_bool(&self, value: Ptr<bool>) {
        self.m().data = FormatArgImplManager::set_value_2(value);
        self.m().dispatcher = Some(Self::dispatch_c_bool);
    }

    #[inline]
    pub unsafe fn init_i8(&self, value: Ptr<i8>) {
        self.m().data = FormatArgImplManager::set_value(value);
        self.m().dispatcher = Some(Self::dispatch_c_i8);
    }

    #[inline]
    pub unsafe fn init_rtf80(&self, value: Ptr<rt::f80>) {
        self.m().data = FormatArgImplManagerByPointer::set_value(value);
        self.m().dispatcher = Some(Self::dispatch_c_rtf80);
    }

    #[inline]
    pub unsafe fn init_isize(&self, value: Ptr<isize>) {
        self.m().data = FormatArgImplManager::set_value(value);
        self.m().dispatcher = Some(Self::dispatch_c_isize);
    }

    #[inline]
    pub unsafe fn init_i16(&self, value: Ptr<i16>) {
        self.m().data = FormatArgImplManager::set_value(value);
        self.m().dispatcher = Some(Self::dispatch_c_i16);
    }

    #[inline]
    pub unsafe fn init_i8_2(&self, value: Ptr<i8>) {
        self.m().data = FormatArgImplManager::set_value(value);
        self.m().dispatcher = Some(Self::dispatch_c_i8_2);
    }

    #[inline]
    pub unsafe fn init_string_view(&self, value: Ptr<string_view>) {
        self.m().data = FormatArgImplManagerByPointer::set_value(value);
        self.m().dispatcher = Some(Self::dispatch_c_string_view);
    }

    #[inline]
    pub unsafe fn init_driver_action_spec(&self, value: Ptr<DriverActionSpec>) {
        self.m().data = FormatArgImplManagerByPointer::set_value(value);
        self.m().dispatcher = Some(Self::dispatch_c_driver_action_spec);
    }

    #[inline]
    pub unsafe fn init_edge_spec(&self, value: Ptr<EdgeSpec>) {
        self.m().data = FormatArgImplManagerByPointer::set_value(value);
        self.m().dispatcher = Some(Self::dispatch_c_edge_spec);
    }

    #[inline]
    pub unsafe fn init_module_graph_spec(&self, value: Ptr<ModuleGraphSpec>) {
        self.m().data = FormatArgImplManagerByPointer::set_value(value);
        self.m().dispatcher = Some(Self::dispatch_c_module_graph_spec);
    }

    #[inline]
    pub unsafe fn init_source_module_spec(&self, value: Ptr<SourceModuleSpec>) {
        self.m().data = FormatArgImplManagerByPointer::set_value(value);
        self.m().dispatcher = Some(Self::dispatch_c_source_module_spec);
    }

    #[inline]
    pub unsafe fn init_stmt_spec(&self, value: Ptr<StmtSpec>) {
        self.m().data = FormatArgImplManagerByPointer::set_value(value);
        self.m().dispatcher = Some(Self::dispatch_c_stmt_spec);
    }

    #[inline]
    pub unsafe fn init_then_export_spec(&self, value: Ptr<ThenExportSpec>) {
        self.m().data = FormatArgImplManagerByPointer::set_value(value);
        self.m().dispatcher = Some(Self::dispatch_c_then_export_spec);
    }

    #[inline]
    pub unsafe fn init_float32(&self, value: Ptr<Float32>) {
        self.m().data = FormatArgImplManagerByPointer::set_value(value);
        self.m().dispatcher = Some(Self::dispatch_c_float32);
    }

    #[inline]
    pub unsafe fn init_simd128(&self, value: Ptr<Simd128>) {
        self.m().data = FormatArgImplManagerByPointer::set_value(value);
        self.m().dispatcher = Some(Self::dispatch_c_simd128);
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
    pub unsafe fn to_int_bool(arg: FormatArgImplData, out: Ptr<i32>, p3: false_type, p4: false_type) -> bool {
        *out.m() = Self::to_int_val_bool(FormatArgImplManager::<bool>::value_bool(arg));
        true
    }

    #[inline]
    pub unsafe fn dispatch_int128(
        arg: FormatArgImplData,
        spec_: FormatConversionSpecImpl,
        out: Ptr<rt::c_void>,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int_false_type(
                arg,
                out.cast(),
                false_type { _empty: 0, _of: PhantomData },
                false_type { _empty: 0, _of: PhantomData },
            );
        }
        if !contains(arg::argument_to_conv::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(format_convert_impl_int128(
            *FormatArgImplManagerByPointer::<Int128>::value(arg),
            spec_,
            out.raw() as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_int128(p0: u64, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_int128(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn dispatch_void_ptr(
        arg: FormatArgImplData,
        spec_: FormatConversionSpecImpl,
        out: Ptr<rt::c_void>,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int_false_type(
                arg,
                out.cast(),
                false_type { _empty: 0, _of: PhantomData },
                false_type { _empty: 0, _of: PhantomData },
            );
        }
        if !contains(argument_to_conv_2::<{ format_conversion_char_set::P }>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<{ format_conversion_char_set::P }>>(imports::format_convert_impl(
            rt::same_bytes(FormatArgImplManager::<VoidPtr>::value_void_ptr(arg)),
            spec_,
            out.raw() as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_void_ptr(p0: u64, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_void_ptr(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn dispatch_uint128(
        arg: FormatArgImplData,
        spec_: FormatConversionSpecImpl,
        out: Ptr<rt::c_void>,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int_false_type(
                arg,
                out.cast(),
                false_type { _empty: 0, _of: PhantomData },
                false_type { _empty: 0, _of: PhantomData },
            );
        }
        if !contains(arg::argument_to_conv::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(format_convert_impl_uint128(
            rt::same_bytes(*FormatArgImplManagerByPointer::<Uint128>::value(arg)),
            spec_,
            out.raw() as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_uint128(p0: u64, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_uint128(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn dispatch_bool(arg: FormatArgImplData, spec_: FormatConversionSpecImpl, out: Ptr<rt::c_void>) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int_bool(
                arg,
                out.cast(),
                false_type { _empty: 0, _of: PhantomData },
                false_type { _empty: 0, _of: PhantomData },
            );
        }
        if !contains(arg::argument_to_conv::<655355>(), spec_.conversion_char()) {
            return false;
        }
        format_convert_impl(FormatArgImplManager::<bool>::value_bool(arg), spec_, out.cast()).value
    }

    pub unsafe extern "C" fn dispatch_c_bool(p0: u64, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_bool(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn dispatch_i8(arg: FormatArgImplData, spec_: FormatConversionSpecImpl, out: Ptr<rt::c_void>) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int::<i8>(
                arg,
                out.cast(),
                false_type { _empty: 0, _of: PhantomData },
                false_type { _empty: 0, _of: PhantomData },
            );
        }
        if !contains(argument_to_conv(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, CharConvertResult>(format_convert_impl_i8(
            FormatArgImplManager::<i8>::value(arg),
            spec_,
            out.raw() as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_i8(p0: u64, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_i8(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn dispatch_rtf80(
        arg: FormatArgImplData,
        spec_: FormatConversionSpecImpl,
        out: Ptr<rt::c_void>,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int_false_type(
                arg,
                out.cast(),
                false_type { _empty: 0, _of: PhantomData },
                false_type { _empty: 0, _of: PhantomData },
            );
        }
        if !contains(argument_to_conv_3(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, FloatingConvertResult>(rt::gap::<u8>("value at the border to a library: absl::str_format_internal::FormatConvertImpl, third_party/abseil-cpp/absl/strings/internal/str_format/arg.h:595")).value
    }

    pub unsafe extern "C" fn dispatch_c_rtf80(p0: u64, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_rtf80(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn dispatch_isize(
        arg: FormatArgImplData,
        spec_: FormatConversionSpecImpl,
        out: Ptr<rt::c_void>,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int::<isize>(
                arg,
                out.cast(),
                false_type { _empty: 0, _of: PhantomData },
                false_type { _empty: 0, _of: PhantomData },
            );
        }
        if !contains(arg::argument_to_conv::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(format_convert_impl_isize(
            FormatArgImplManager::<isize>::value(arg),
            spec_,
            out.raw() as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_isize(p0: u64, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_isize(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn dispatch_i16(arg: FormatArgImplData, spec_: FormatConversionSpecImpl, out: Ptr<rt::c_void>) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int::<i16>(
                arg,
                out.cast(),
                false_type { _empty: 0, _of: PhantomData },
                false_type { _empty: 0, _of: PhantomData },
            );
        }
        if !contains(arg::argument_to_conv::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(format_convert_impl_i16(
            FormatArgImplManager::<i16>::value(arg),
            spec_,
            out.raw() as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_i16(p0: u64, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_i16(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn dispatch_i8_2(arg: FormatArgImplData, spec_: FormatConversionSpecImpl, out: Ptr<rt::c_void>) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int::<i8>(
                arg,
                out.cast(),
                false_type { _empty: 0, _of: PhantomData },
                false_type { _empty: 0, _of: PhantomData },
            );
        }
        if !contains(arg::argument_to_conv::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(format_convert_impl_i8_2(
            FormatArgImplManager::<i8>::value(arg),
            spec_,
            out.raw() as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_i8_2(p0: u64, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_i8_2(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn dispatch_string_view(
        arg: FormatArgImplData,
        spec_: FormatConversionSpecImpl,
        out: Ptr<rt::c_void>,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int_false_type(
                arg,
                out.cast(),
                false_type { _empty: 0, _of: PhantomData },
                false_type { _empty: 0, _of: PhantomData },
            );
        }
        if !contains(arg::argument_to_conv::<524292>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, StringConvertResult>(format_convert_impl_string_view(
            rt::same_bytes(*FormatArgImplManagerByPointer::<string_view>::value(arg)),
            spec_,
            out.raw() as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_string_view(
        p0: u64,
        p1: FormatConversionSpecImpl,
        p2: *mut rt::c_void,
    ) -> bool {
        Self::dispatch_string_view(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    pub unsafe extern "C" fn dispatch_c_driver_action_spec(
        p0: u64,
        p1: FormatConversionSpecImpl,
        p2: *mut rt::c_void,
    ) -> bool {
        Self::dispatch::<DriverActionSpec>(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    pub unsafe extern "C" fn dispatch_c_edge_spec(p0: u64, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch::<EdgeSpec>(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    pub unsafe extern "C" fn dispatch_c_module_graph_spec(
        p0: u64,
        p1: FormatConversionSpecImpl,
        p2: *mut rt::c_void,
    ) -> bool {
        Self::dispatch::<ModuleGraphSpec>(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    pub unsafe extern "C" fn dispatch_c_source_module_spec(
        p0: u64,
        p1: FormatConversionSpecImpl,
        p2: *mut rt::c_void,
    ) -> bool {
        Self::dispatch::<SourceModuleSpec>(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    pub unsafe extern "C" fn dispatch_c_stmt_spec(p0: u64, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch::<StmtSpec>(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    pub unsafe extern "C" fn dispatch_c_then_export_spec(
        p0: u64,
        p1: FormatConversionSpecImpl,
        p2: *mut rt::c_void,
    ) -> bool {
        Self::dispatch::<ThenExportSpec>(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    pub unsafe extern "C" fn dispatch_c_float32(p0: u64, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_2::<Float32>(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    pub unsafe extern "C" fn dispatch_c_simd128(p0: u64, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_2::<Simd128>(rt::same_bytes(p0), p1, Ptr::new(p2))
    }
}
