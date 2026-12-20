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
    DriverActionSpec, EdgeSpec, ModuleGraphSpec, Print, SourceModuleSpec, StmtSpec, ThenExportSpec,
};
use crate::imports::{
    format_convert_impl_f32, format_convert_impl_f64, format_convert_impl_i32, format_convert_impl_str,
    format_convert_impl_string, format_convert_impl_u16, format_convert_impl_u32, format_convert_impl_u8,
    format_convert_impl_usize,
};
use crate::lib::absl::numeric::int128::{int128, uint128};
use crate::lib::absl::strings::internal::str_format::extension::{
    FormatConversionCharInternal, FormatConversionSpecImpl, FormatSinkImpl, contains,
};
use crate::lib::absl::strings::str_format::{FormatConversionCharSet, FormatSink};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::type_traits::integral_constant;
use crate::src::common::simd128::{AbslStringify, Simd128};
use crate::src::utils::boxed_float::Float32;
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::absl_stringify;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::DFAState;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prog::ProgMatchKind;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgConvertResult<const C: usize> {
    pub value: bool,
}

#[cfg(feature = "unittests")]
pub unsafe fn format_convert_impl<T: Copy>(
    v: *const T,
    p2: FormatConversionSpecImpl,
    sink: *mut FormatSinkImpl,
) -> ArgConvertResult<524288>
where
    T: Print,
{
    let mut fs = FormatSinkImpl::wrap(sink);
    absl_stringify::<T>(&raw mut fs, v);
    ArgConvertResult::<524288> { value: true }
}

#[cfg(feature = "unittests")]
pub unsafe fn format_convert_impl_2<T: Copy>(
    v: T,
    p2: FormatConversionSpecImpl,
    sink: *mut FormatSinkImpl,
) -> ArgConvertResult<524288>
where
    *mut FormatSink: AbslStringify<T>,
{
    let mut fs = FormatSinkImpl::wrap(sink);
    <*mut FormatSink as AbslStringify<T>>::absl_stringify(&raw mut fs, v);
    ArgConvertResult::<524288> { value: true }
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
pub unsafe fn extract_char_set_654848(p1: ArgConvertResult<0x9fe00>) -> FormatConversionCharSet { 0x9fe00 }

#[inline]
pub unsafe fn argument_to_conv<const N: usize>() -> FormatConversionCharSet {
    extract_char_set::<N>(ArgConvertResult::<N> { value: false })
}

#[inline]
pub unsafe fn argument_to_conv_2() -> FormatConversionCharSet {
    extract_char_set_654848(ArgConvertResult::<0x9fe00> { value: false })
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
    pub unsafe fn to_int<T: Copy>(
        arg: FormatArgImplData,
        out: *mut i32,
        p3: integral_constant<bool>,
        p4: integral_constant<bool>,
    ) -> bool
    where
        Self: ToIntVal<T>,
    {
        *out = <Self as ToIntVal<T>>::to_int_val(FormatArgImplManager::<T>::value(arg));
        true
    }

    #[inline]
    pub unsafe fn to_int_false_type(
        p1: FormatArgImplData,
        p2: *mut i32,
        p3: integral_constant<bool>,
        p4: integral_constant<bool>,
    ) -> bool {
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
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(argument_to_conv::<524288>(), spec_.conversion_char()) {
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
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(argument_to_conv::<524288>(), spec_.conversion_char()) {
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
    pub unsafe fn init_string(this: *mut Self, value: *const basic_string<i8>) {
        (*this).data = FormatArgImplManagerByPointer::<basic_string<i8>>::set_value(value);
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
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(argument_to_conv::<262148>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<262148>>(format_convert_impl_str(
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
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(argument_to_conv_2(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<0x9fe00>>(format_convert_impl_f64(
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
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(argument_to_conv_2(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<0x9fe00>>(format_convert_impl_f32(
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
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(argument_to_conv::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<655355>>(format_convert_impl_i32(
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
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(argument_to_conv::<524292>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<524292>>(format_convert_impl_string(
            FormatArgImplManagerByPointer::<basic_string<i8>>::value(arg),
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
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(argument_to_conv::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<655355>>(format_convert_impl_u8(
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
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(argument_to_conv::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<655355>>(format_convert_impl_u32(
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
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(argument_to_conv::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<655355>>(format_convert_impl_usize(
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
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !contains(argument_to_conv::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<655355>>(format_convert_impl_u16(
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

pub trait New<T, T_2>: Sized {
    unsafe fn new(value: T) -> FormatArgImpl;
}

impl<T: Copy> New<*const T, T> for FormatArgImpl
where
    Self: Init<T>,
{
    #[inline(always)]
    unsafe fn new(value: *const T) -> Self { FormatArgImpl::new::<T>(value) }
}

#[cfg(feature = "unittests")]
impl New<*mut DFAState, *mut DFAState> for FormatArgImpl {
    #[inline(always)]
    unsafe fn new(value: *mut DFAState) -> Self { FormatArgImpl::from_dfa_state(value) }
}

#[cfg(feature = "unittests")]
impl New<ProgMatchKind, ProgMatchKind> for FormatArgImpl {
    #[inline(always)]
    unsafe fn new(value: ProgMatchKind) -> Self { FormatArgImpl::from_match_kind(value) }
}

pub type FormatArgImplManagerStringView = FormatArgImplManagerByPointer<basic_string_view<i8, CharTraitsI8>>;

pub trait Init<T>: Sized {
    unsafe fn init(this: *mut FormatArgImpl, value: *const T);
}

#[cfg(feature = "unittests")]
impl Init<int128> for FormatArgImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, value: *const int128) { FormatArgImpl::init_int128(this, value) }
}

#[cfg(feature = "unittests")]
impl Init<uint128> for FormatArgImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, value: *const uint128) { FormatArgImpl::init_uint128(this, value) }
}

#[cfg(feature = "unittests")]
impl Init<bool> for FormatArgImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, value: *const bool) { FormatArgImpl::init_bool(this, value) }
}

#[cfg(feature = "unittests")]
impl Init<i8> for FormatArgImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, value: *const i8) { FormatArgImpl::init_i8(this, value) }
}

impl Init<f64> for FormatArgImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, value: *const f64) { FormatArgImpl::init_f64(this, value) }
}

impl Init<f32> for FormatArgImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, value: *const f32) { FormatArgImpl::init_f32(this, value) }
}

impl Init<i32> for FormatArgImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, value: *const i32) { FormatArgImpl::init_i32(this, value) }
}

#[cfg(feature = "unittests")]
impl Init<rt::f80> for FormatArgImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, value: *const rt::f80) { FormatArgImpl::init_rtf80(this, value) }
}

#[cfg(feature = "unittests")]
impl Init<isize> for FormatArgImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, value: *const isize) { FormatArgImpl::init_isize(this, value) }
}

#[cfg(feature = "unittests")]
impl Init<i16> for FormatArgImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, value: *const i16) { FormatArgImpl::init_i16(this, value) }
}

impl Init<basic_string<i8>> for FormatArgImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, value: *const basic_string<i8>) { FormatArgImpl::init_string(this, value) }
}

#[cfg(feature = "unittests")]
impl Init<basic_string_view<i8, CharTraitsI8>> for FormatArgImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, value: *const basic_string_view<i8, CharTraitsI8>) {
        FormatArgImpl::init_string_view(this, value)
    }
}

impl Init<u8> for FormatArgImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, value: *const u8) { FormatArgImpl::init_u8(this, value) }
}

impl Init<u32> for FormatArgImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, value: *const u32) { FormatArgImpl::init_u32(this, value) }
}

impl Init<usize> for FormatArgImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, value: *const usize) { FormatArgImpl::init_usize(this, value) }
}

impl Init<u16> for FormatArgImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, value: *const u16) { FormatArgImpl::init_u16(this, value) }
}

#[cfg(feature = "unittests")]
impl Init<DriverActionSpec> for FormatArgImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, value: *const DriverActionSpec) {
        FormatArgImpl::init_driver_action_spec(this, value)
    }
}

#[cfg(feature = "unittests")]
impl Init<EdgeSpec> for FormatArgImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, value: *const EdgeSpec) { FormatArgImpl::init_edge_spec(this, value) }
}

#[cfg(feature = "unittests")]
impl Init<ModuleGraphSpec> for FormatArgImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, value: *const ModuleGraphSpec) {
        FormatArgImpl::init_module_graph_spec(this, value)
    }
}

#[cfg(feature = "unittests")]
impl Init<SourceModuleSpec> for FormatArgImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, value: *const SourceModuleSpec) {
        FormatArgImpl::init_source_module_spec(this, value)
    }
}

#[cfg(feature = "unittests")]
impl Init<StmtSpec> for FormatArgImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, value: *const StmtSpec) { FormatArgImpl::init_stmt_spec(this, value) }
}

#[cfg(feature = "unittests")]
impl Init<ThenExportSpec> for FormatArgImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, value: *const ThenExportSpec) { FormatArgImpl::init_then_export_spec(this, value) }
}

#[cfg(feature = "unittests")]
impl Init<Float32> for FormatArgImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, value: *const Float32) { FormatArgImpl::init_float32(this, value) }
}

#[cfg(feature = "unittests")]
impl Init<Simd128> for FormatArgImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, value: *const Simd128) { FormatArgImpl::init_simd128(this, value) }
}

pub trait ToIntVal<T>: Sized {
    unsafe fn to_int_val(val: T) -> i32;
}

impl ToIntVal<i8> for FormatArgImpl {
    #[inline(always)]
    unsafe fn to_int_val(val: i8) -> i32 { FormatArgImpl::to_int_val(val) }
}

impl ToIntVal<i32> for FormatArgImpl {
    #[inline(always)]
    unsafe fn to_int_val(val: i32) -> i32 { FormatArgImpl::to_int_val_i32(val) }
}

#[cfg(feature = "unittests")]
impl ToIntVal<isize> for FormatArgImpl {
    #[inline(always)]
    unsafe fn to_int_val(val: isize) -> i32 { FormatArgImpl::to_int_val_isize(val) }
}

#[cfg(feature = "unittests")]
impl ToIntVal<i16> for FormatArgImpl {
    #[inline(always)]
    unsafe fn to_int_val(val: i16) -> i32 { FormatArgImpl::to_int_val_i16(val) }
}

impl ToIntVal<u8> for FormatArgImpl {
    #[inline(always)]
    unsafe fn to_int_val(val: u8) -> i32 { FormatArgImpl::to_int_val_u8(val) }
}

impl ToIntVal<u32> for FormatArgImpl {
    #[inline(always)]
    unsafe fn to_int_val(val: u32) -> i32 { FormatArgImpl::to_int_val_u32(val) }
}

impl ToIntVal<usize> for FormatArgImpl {
    #[inline(always)]
    unsafe fn to_int_val(val: usize) -> i32 { FormatArgImpl::to_int_val_usize(val) }
}

impl ToIntVal<u16> for FormatArgImpl {
    #[inline(always)]
    unsafe fn to_int_val(val: u16) -> i32 { FormatArgImpl::to_int_val_u16(val) }
}
