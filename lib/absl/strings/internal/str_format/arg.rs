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

use crate::imports::{
    format_convert_impl_f32, format_convert_impl_f64, format_convert_impl_i32, format_convert_impl_str,
    format_convert_impl_string, format_convert_impl_u16, format_convert_impl_u32, format_convert_impl_u8,
    format_convert_impl_usize,
};
use crate::lib::absl::strings::internal::str_format::extension::{
    FormatConversionCharInternal, FormatConversionSpecImpl, FormatSinkImpl, contains,
};
use crate::lib::absl::strings::str_format::{FormatConversionCharSet, FormatSink, New};
use crate::lib::string::string;
use crate::lib::type_traits::false_type;
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::{
    DriverActionSpec, EdgeSpec, ModuleGraphSpec, Print, SourceModuleSpec, StmtSpec, ThenExportSpec, absl_stringify,
};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::DFAState;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prog::ProgMatchKind;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::numeric::int128::{Int128, Uint128};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::strings::str_format::format_conversion_char_set;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::simd128::Simd128;
#[cfg(not(feature = "libv8.so"))]
use crate::src::utils::boxed_float::Float32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgConvertResult<const C: usize> {
    pub value: bool,
}

pub type CharConvertResult = ArgConvertResult<0x1fffb>;

pub type StringPtrConvertResult = ArgConvertResult<262148>;

pub type StringConvertResult = ArgConvertResult<524292>;

pub type FloatingConvertResult = ArgConvertResult<0x9fe00>;

pub type IntegralConvertResult = ArgConvertResult<655355>;

pub trait AbslStringify<T>: Sized {
    unsafe fn absl_stringify(sink: *mut FormatSink, value: T);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_convert_impl<T: Copy>(
    v: *const T,
    p2: FormatConversionSpecImpl,
    sink: *mut FormatSinkImpl,
) -> ArgConvertResult<{ format_conversion_char_set::V }>
where
    T: Print,
{
    let mut fs = FormatSinkImpl::wrap(sink);
    absl_stringify::<T>(&raw mut fs, v);
    ArgConvertResult::<{ format_conversion_char_set::V }> { value: true }
}

#[cfg(feature = "unittests")]
pub unsafe fn format_convert_impl_2<T: Copy>(
    v: T,
    p2: FormatConversionSpecImpl,
    sink: *mut FormatSinkImpl,
) -> ArgConvertResult<{ format_conversion_char_set::V }>
where
    *mut FormatSink: AbslStringify<T>,
{
    let mut fs = FormatSinkImpl::wrap(sink);
    <*mut FormatSink as AbslStringify<T>>::absl_stringify(&raw mut fs, v);
    ArgConvertResult::<{ format_conversion_char_set::V }> { value: true }
}

// If 'v' can be converted (in the printf sense) according to 'conv',
// then convert it, appending to `sink` and return `true`.
// Otherwise fail and return `false`.

// AbslFormatConvert(v, conv, sink) is intended to be found by ADL on 'v'
// as an extension mechanism. These format_convert_impl functions are the default
// implementations.
// The ADL search is augmented via the 'Sink*' parameter, which also
// serves as a disambiguator to reject possible unintended 'AbslFormatConvert'
// functions in the namespaces associated with 'v'.

/// Raw pointers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VoidPtr {
    pub value: usize,
}

#[inline]
pub unsafe fn extract_char_set<const C: usize>(p1: ArgConvertResult<C>) -> FormatConversionCharSet { C }

#[inline]
pub unsafe fn extract_char_set_floating_convert_result(p1: FloatingConvertResult) -> FormatConversionCharSet { 0x9fe00 }

#[inline]
pub unsafe fn extract_char_set_arg_convert_result<const C: usize>(p1: ArgConvertResult<C>) -> FormatConversionCharSet {
    C
}

#[inline]
pub unsafe fn argument_to_conv<const N: usize>() -> FormatConversionCharSet {
    extract_char_set::<N>(ArgConvertResult::<N> { value: false })
}

#[inline]
pub unsafe fn argument_to_conv_2<const N: usize>() -> FormatConversionCharSet {
    extract_char_set_arg_convert_result::<N>(ArgConvertResult::<N> { value: false })
}

#[inline]
pub unsafe fn argument_to_conv_3() -> FormatConversionCharSet {
    extract_char_set_floating_convert_result(FloatingConvertResult { value: false })
}

/// A type-erased handle to a format argument.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl {
    pub data: FormatArgImplData,
    pub dispatcher: Option<unsafe extern "C" fn(usize, FormatConversionSpecImpl, *mut rt::c_void) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImplData {
    pub ptr: *const rt::c_void,
}

impl FormatArgImplData {
    #[inline(always)]
    pub unsafe fn volatile_ptr(&self) -> *mut *const rt::c_void { &raw const self.ptr as *mut *const rt::c_void }

    #[inline(always)]
    pub unsafe fn buf(&self) -> *mut [i8; 8] { &raw const self.ptr as *mut [i8; 8] }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImplManagerByPointer<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> FormatArgImplManagerByPointer<T> {
    #[inline]
    pub unsafe fn set_value(value: *const T) -> FormatArgImplData {
        let mut data = rt::room!(FormatArgImplData);
        data.ptr = value as *const rt::c_void;
        data
    }

    #[inline]
    pub unsafe fn value(arg: FormatArgImplData) -> *const T { arg.ptr as *const T }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImplManager<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> FormatArgImplManager<T> {
    #[inline]
    pub unsafe fn set_value_2(value: *const T) -> FormatArgImplData {
        let mut data = rt::room!(FormatArgImplData);
        rt::memcpy_inline(data.buf() as *mut rt::c_void, value as *const rt::c_void, size_of::<T>());
        data
    }

    #[inline]
    pub unsafe fn set_value(value: *const T) -> FormatArgImplData {
        let mut data = rt::room!(FormatArgImplData);
        (data.buf() as *mut T).write_unaligned(*value);
        data
    }

    #[inline]
    pub unsafe fn value(mut arg: FormatArgImplData) -> T {
        let value: T = (arg.buf() as *const T).read_unaligned();
        value
    }
}

impl FormatArgImpl {
    #[inline]
    pub unsafe fn new<T: Copy>(value: *const T) -> Self
    where
        Self: Init<T>,
    {
        let mut this = Self { data: rt::room!(FormatArgImplData), dispatcher: None };
        <Self as Init<T>>::init(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn from_i8_array<const N: usize>(value: *const [i8; N]) -> Self {
        let mut this = Self { data: rt::room!(FormatArgImplData), dispatcher: None };
        Self::init_str(&raw mut this, &(value as *const i8));
        this
    }

    #[inline]
    pub unsafe fn to_int_val(val: i8) -> i32 {
        if val as isize > i32::MAX as isize {
            return i32::MAX;
        } else if (val as isize) < i32::MIN as isize {
            return i32::MIN;
        }
        val as i32
    }

    #[inline]
    pub unsafe fn to_int<T: Copy>(arg: FormatArgImplData, out: *mut i32, p3: false_type, p4: false_type) -> bool
    where
        Self: ToIntVal<T>,
    {
        *out = <Self as ToIntVal<T>>::to_int_val(FormatArgImplManager::<T>::value(arg));
        true
    }

    #[inline]
    pub unsafe fn to_int_false_type(p1: FormatArgImplData, p2: *mut i32, p3: false_type, p4: false_type) -> bool {
        false
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn dispatch<T: Copy>(
        arg: FormatArgImplData,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool
    where
        T: Print,
    {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int_false_type(
                arg,
                out as *mut i32,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                false_type { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(argument_to_conv_2::<{ format_conversion_char_set::V }>(), spec_.conversion_char()) {
            return false;
        }
        format_convert_impl::<T>(FormatArgImplManagerByPointer::<T>::value(arg), spec_, out as *mut FormatSinkImpl)
            .value
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn dispatch_2<T: Copy>(
        arg: FormatArgImplData,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool
    where
        *mut FormatSink: AbslStringify<T>,
    {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int_false_type(
                arg,
                out as *mut i32,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                false_type { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(argument_to_conv_2::<{ format_conversion_char_set::V }>(), spec_.conversion_char()) {
            return false;
        }
        format_convert_impl_2::<T>(*FormatArgImplManagerByPointer::<T>::value(arg), spec_, out as *mut FormatSinkImpl)
            .value
    }

    #[inline]
    pub unsafe fn from_str(value: *const i8) -> Self {
        let mut this = Self { data: rt::room!(FormatArgImplData), dispatcher: None };
        Self::init_str(&raw mut this, &{ value });
        this
    }

    #[inline]
    pub unsafe fn init_str(this: *mut Self, value: *const *const i8) {
        (*this).data = FormatArgImplManager::<*const i8>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_str);
    }

    #[inline]
    pub unsafe fn init_f64(this: *mut Self, value: *const f64) {
        (*this).data = FormatArgImplManager::<f64>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_f64);
    }

    #[inline]
    pub unsafe fn init_f32(this: *mut Self, value: *const f32) {
        (*this).data = FormatArgImplManager::<f32>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_f32);
    }

    #[inline]
    pub unsafe fn init_i32(this: *mut Self, value: *const i32) {
        (*this).data = FormatArgImplManager::<i32>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_i32);
    }

    #[inline]
    pub unsafe fn init_string(this: *mut Self, value: *const string) {
        (*this).data = FormatArgImplManagerByPointer::<string>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_string);
    }

    #[inline]
    pub unsafe fn init_u8(this: *mut Self, value: *const u8) {
        (*this).data = FormatArgImplManager::<u8>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_u8);
    }

    #[inline]
    pub unsafe fn init_u32(this: *mut Self, value: *const u32) {
        (*this).data = FormatArgImplManager::<u32>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_u32);
    }

    #[inline]
    pub unsafe fn init_usize(this: *mut Self, value: *const usize) {
        (*this).data = FormatArgImplManager::<usize>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_usize);
    }

    #[inline]
    pub unsafe fn init_u16(this: *mut Self, value: *const u16) {
        (*this).data = FormatArgImplManager::<u16>::set_value(value);
        (*this).dispatcher = Some(Self::dispatch_c_u16);
    }

    #[inline]
    pub unsafe fn to_int_val_i32(val: i32) -> i32 {
        if val > i32::MAX {
            return i32::MAX;
        } else if val < i32::MIN {
            return i32::MIN;
        }
        val
    }

    #[inline]
    pub unsafe fn to_int_val_u8(val: u8) -> i32 {
        if val as usize > i32::MAX as usize {
            return i32::MAX;
        }
        val as i32
    }

    #[inline]
    pub unsafe fn to_int_val_u32(val: u32) -> i32 {
        if val as usize > i32::MAX as usize {
            return i32::MAX;
        }
        val as i32
    }

    #[inline]
    pub unsafe fn to_int_val_usize(val: usize) -> i32 {
        if val > i32::MAX as usize {
            return i32::MAX;
        }
        val as i32
    }

    #[inline]
    pub unsafe fn to_int_val_u16(val: u16) -> i32 {
        if val as usize > i32::MAX as usize {
            return i32::MAX;
        }
        val as i32
    }

    #[inline]
    pub unsafe fn dispatch_str(arg: FormatArgImplData, spec_: FormatConversionSpecImpl, out: *mut rt::c_void) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int_false_type(
                arg,
                out as *mut i32,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                false_type { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(argument_to_conv::<262148>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, StringPtrConvertResult>(format_convert_impl_str(
            FormatArgImplManager::<*const i8>::value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_str(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_str(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn dispatch_f64(arg: FormatArgImplData, spec_: FormatConversionSpecImpl, out: *mut rt::c_void) -> bool {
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
        rt::same_bytes::<_, FloatingConvertResult>(format_convert_impl_f64(
            FormatArgImplManager::<f64>::value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_f64(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_f64(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn dispatch_f32(arg: FormatArgImplData, spec_: FormatConversionSpecImpl, out: *mut rt::c_void) -> bool {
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
        rt::same_bytes::<_, FloatingConvertResult>(format_convert_impl_f32(
            FormatArgImplManager::<f32>::value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_f32(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_f32(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn dispatch_i32(arg: FormatArgImplData, spec_: FormatConversionSpecImpl, out: *mut rt::c_void) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int::<i32>(
                arg,
                out as *mut i32,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                false_type { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(argument_to_conv::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(format_convert_impl_i32(
            FormatArgImplManager::<i32>::value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_i32(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_i32(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn dispatch_string(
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
        if !contains(argument_to_conv::<524292>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, StringConvertResult>(format_convert_impl_string(
            FormatArgImplManagerByPointer::<string>::value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_string(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_string(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn dispatch_u8(arg: FormatArgImplData, spec_: FormatConversionSpecImpl, out: *mut rt::c_void) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int::<u8>(
                arg,
                out as *mut i32,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                false_type { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(argument_to_conv::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(format_convert_impl_u8(
            FormatArgImplManager::<u8>::value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_u8(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_u8(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn dispatch_u32(arg: FormatArgImplData, spec_: FormatConversionSpecImpl, out: *mut rt::c_void) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int::<u32>(
                arg,
                out as *mut i32,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                false_type { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(argument_to_conv::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(format_convert_impl_u32(
            FormatArgImplManager::<u32>::value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_u32(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_u32(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn dispatch_usize(
        arg: FormatArgImplData,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int::<usize>(
                arg,
                out as *mut i32,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                false_type { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(argument_to_conv::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(format_convert_impl_usize(
            FormatArgImplManager::<usize>::value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_usize(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_usize(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn dispatch_u16(arg: FormatArgImplData, spec_: FormatConversionSpecImpl, out: *mut rt::c_void) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::NONE {
            return Self::to_int::<u16>(
                arg,
                out as *mut i32,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                false_type { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(argument_to_conv::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(format_convert_impl_u16(
            FormatArgImplManager::<u16>::value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn dispatch_c_u16(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::dispatch_u16(rt::same_bytes(p0), p1, p2)
    }
}

pub trait Init<T>: Sized {
    unsafe fn init(this: *mut FormatArgImpl, value: *const T);
}

impl<T: Copy> New<*const T, T> for FormatArgImpl
where
    Self: Init<T>,
{
    #[inline(always)]
    unsafe fn new(value: *const T) -> Self { FormatArgImpl::new::<T>(value) }
}

#[cfg(feature = "unittests")]
rt::forward!(FormatArgImpl as New<*mut DFAState, *mut DFAState>: new(value: *mut DFAState) -> Self = Self::from_dfa_state);
#[cfg(feature = "unittests")]
rt::forward!(FormatArgImpl as New<ProgMatchKind, ProgMatchKind>: new(value: ProgMatchKind) -> Self = Self::from_match_kind);
#[cfg(feature = "unittests")]
rt::forward!(FormatArgImpl as Init<Int128>: init(this: *mut Self, value: *const Int128) = Self::init_int128);
#[cfg(feature = "unittests")]
rt::forward!(FormatArgImpl as Init<Uint128>: init(this: *mut Self, value: *const Uint128) = Self::init_uint128);
#[cfg(feature = "unittests")]
rt::forward!(FormatArgImpl as Init<bool>: init(this: *mut Self, value: *const bool) = Self::init_bool);
#[cfg(feature = "unittests")]
rt::forward!(FormatArgImpl as Init<i8>: init(this: *mut Self, value: *const i8) = Self::init_i8);
rt::forward!(FormatArgImpl as Init<f64>: init(this: *mut Self, value: *const f64) = Self::init_f64);
rt::forward!(FormatArgImpl as Init<f32>: init(this: *mut Self, value: *const f32) = Self::init_f32);
rt::forward!(FormatArgImpl as Init<i32>: init(this: *mut Self, value: *const i32) = Self::init_i32);
#[cfg(feature = "unittests")]
rt::forward!(FormatArgImpl as Init<rt::f80>: init(this: *mut Self, value: *const rt::f80) = Self::init_rtf80);
#[cfg(feature = "unittests")]
rt::forward!(FormatArgImpl as Init<isize>: init(this: *mut Self, value: *const isize) = Self::init_isize);
#[cfg(feature = "unittests")]
rt::forward!(FormatArgImpl as Init<i16>: init(this: *mut Self, value: *const i16) = Self::init_i16);
rt::forward!(FormatArgImpl as Init<string>: init(this: *mut Self, value: *const string) = Self::init_string);
#[cfg(feature = "unittests")]
rt::forward!(FormatArgImpl as Init<string_view>: init(this: *mut Self, value: *const string_view) = Self::init_string_view);
rt::forward!(FormatArgImpl as Init<u8>: init(this: *mut Self, value: *const u8) = Self::init_u8);
rt::forward!(FormatArgImpl as Init<u32>: init(this: *mut Self, value: *const u32) = Self::init_u32);
rt::forward!(FormatArgImpl as Init<usize>: init(this: *mut Self, value: *const usize) = Self::init_usize);
rt::forward!(FormatArgImpl as Init<u16>: init(this: *mut Self, value: *const u16) = Self::init_u16);
#[cfg(feature = "unittests")]
rt::forward!(FormatArgImpl as Init<DriverActionSpec>: init(this: *mut Self, value: *const DriverActionSpec) = Self::init_driver_action_spec);
#[cfg(feature = "unittests")]
rt::forward!(FormatArgImpl as Init<EdgeSpec>: init(this: *mut Self, value: *const EdgeSpec) = Self::init_edge_spec);
#[cfg(feature = "unittests")]
rt::forward!(FormatArgImpl as Init<ModuleGraphSpec>: init(this: *mut Self, value: *const ModuleGraphSpec) = Self::init_module_graph_spec);
#[cfg(feature = "unittests")]
rt::forward!(FormatArgImpl as Init<SourceModuleSpec>: init(this: *mut Self, value: *const SourceModuleSpec) = Self::init_source_module_spec);
#[cfg(feature = "unittests")]
rt::forward!(FormatArgImpl as Init<StmtSpec>: init(this: *mut Self, value: *const StmtSpec) = Self::init_stmt_spec);
#[cfg(feature = "unittests")]
rt::forward!(FormatArgImpl as Init<ThenExportSpec>: init(this: *mut Self, value: *const ThenExportSpec) = Self::init_then_export_spec);
#[cfg(feature = "unittests")]
rt::forward!(FormatArgImpl as Init<Float32>: init(this: *mut Self, value: *const Float32) = Self::init_float32);
#[cfg(feature = "unittests")]
rt::forward!(FormatArgImpl as Init<Simd128>: init(this: *mut Self, value: *const Simd128) = Self::init_simd128);

impl ToIntVal<i8> for FormatArgImpl {
    #[inline(always)]
    unsafe fn to_int_val(val: i8) -> i32 { FormatArgImpl::to_int_val(val) }
}

rt::forward!(FormatArgImpl as ToIntVal<i32>: to_int_val(val: i32) -> i32 = Self::to_int_val_i32);
#[cfg(feature = "unittests")]
rt::forward!(FormatArgImpl as ToIntVal<isize>: to_int_val(val: isize) -> i32 = Self::to_int_val_isize);
#[cfg(feature = "unittests")]
rt::forward!(FormatArgImpl as ToIntVal<i16>: to_int_val(val: i16) -> i32 = Self::to_int_val_i16);
rt::forward!(FormatArgImpl as ToIntVal<u8>: to_int_val(val: u8) -> i32 = Self::to_int_val_u8);
rt::forward!(FormatArgImpl as ToIntVal<u32>: to_int_val(val: u32) -> i32 = Self::to_int_val_u32);
rt::forward!(FormatArgImpl as ToIntVal<usize>: to_int_val(val: usize) -> i32 = Self::to_int_val_usize);
rt::forward!(FormatArgImpl as ToIntVal<u16>: to_int_val(val: u16) -> i32 = Self::to_int_val_u16);

pub trait ToIntVal<T>: Sized {
    unsafe fn to_int_val(val: T) -> i32;
}
