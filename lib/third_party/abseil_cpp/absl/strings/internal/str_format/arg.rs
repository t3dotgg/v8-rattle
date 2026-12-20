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
    FormatConvertImpl_f32, FormatConvertImpl_f64, FormatConvertImpl_i32, FormatConvertImpl_i8_ptr,
    FormatConvertImpl_string_ref, FormatConvertImpl_u16, FormatConvertImpl_u32, FormatConvertImpl_u8,
    FormatConvertImpl_usize,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::extension::{
    Contains, FormatConversionCharInternal, FormatConversionSpecImpl, FormatSinkImpl,
};
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatConversionCharSet;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgConvertResult<const C: usize> {
    pub value: bool,
}

// If 'v' can be converted (in the printf sense) according to 'conv',
// then convert it, appending to `sink` and return `true`.
// Otherwise fail and return `false`.

// AbslFormatConvert(v, conv, sink) is intended to be found by ADL on 'v'
// as an extension mechanism. These FormatConvertImpl functions are the default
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
pub unsafe fn ExtractCharSet<const C: usize>(p1: ArgConvertResult<C>) -> FormatConversionCharSet { C }

#[inline]
pub unsafe fn ExtractCharSet_654848(p1: ArgConvertResult<0x9fe00>) -> FormatConversionCharSet { 0x9fe00 }

#[inline]
pub unsafe fn str_format_internal_ArgumentToConv_418_daf2d<const N: usize>() -> FormatConversionCharSet {
    ExtractCharSet::<N>(ArgConvertResult::<N> { value: false })
}

#[inline]
pub unsafe fn str_format_internal_ArgumentToConv_418_dff85() -> FormatConversionCharSet {
    ExtractCharSet_654848(ArgConvertResult::<0x9fe00> { value: false })
}

/// A type-erased handle to a format argument.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl {
    pub data_: FormatArgImpl_Data,
    pub dispatcher_: Option<unsafe extern "C" fn(usize, FormatConversionSpecImpl, *mut rt::c_void) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Data {
    pub ptr: *const rt::c_void,
}

impl FormatArgImpl_Data {
    #[inline(always)]
    pub unsafe fn volatile_ptr(&self) -> *mut *const rt::c_void { &raw const self.ptr as *mut *const rt::c_void }

    #[inline(always)]
    pub unsafe fn buf(&self) -> *mut [i8; 8] { &raw const self.ptr as *mut [i8; 8] }
}

impl FormatArgImpl {
    #[inline]
    pub unsafe fn new_i8_array_ref<const N: usize>(value: *const [i8; N]) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_const_i8_ptr(&raw mut this, &(value as *const i8));
        this
    }

    #[inline]
    pub unsafe fn new(value: u32) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_u32(&raw mut this, &{ value });
        this
    }

    #[inline]
    pub unsafe fn ToIntVal(val: i8) -> i32 {
        if val as isize > i32::MAX as isize {
            return i32::MAX;
        } else if (val as isize) < i32::MIN as isize {
            return i32::MIN;
        }
        val as i32
    }

    #[inline]
    pub unsafe fn ToInt(
        arg: FormatArgImpl_Data,
        out: *mut i32,
        p3: integral_constant<bool>,
        p4: integral_constant<bool>,
    ) -> bool {
        *out = Self::ToIntVal(
            str_format_internal_FormatArgImpl_Manager_5d52b::<i8>::str_format_internal_Value_Data_736ab(arg),
        );
        true
    }

    #[inline]
    pub unsafe fn ToInt_false_type(
        p1: FormatArgImpl_Data,
        p2: *mut i32,
        p3: integral_constant<bool>,
        p4: integral_constant<bool>,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn new_const_i8_ptr(value: *const i8) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_const_i8_ptr(&raw mut this, &{ value });
        this
    }

    #[inline]
    pub unsafe fn new_f64(value: *const f64) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_f64(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn new_f32(value: *const f32) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_f32(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn new_i32(value: *const i32) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_i32(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn new_string(value: *const basic_string<i8>) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_string(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn new_u8(value: *const u8) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_u8(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn new_u32(value: *const u32) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_u32(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn new_usize(value: *const usize) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_usize(&raw mut this, value);
        this
    }

    #[inline]
    pub unsafe fn new_u16(value: *const u16) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_u16(&raw mut this, value);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct str_format_internal_FormatArgImpl_Manager_e4055<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub type FormatArgImpl_Manager_string_view_0 =
    str_format_internal_FormatArgImpl_Manager_e4055<basic_string_view<i8, char_traits_i8>>;

impl<T: Copy> str_format_internal_FormatArgImpl_Manager_e4055<T> {
    #[inline]
    pub unsafe fn SetValue(value: *const T) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        data.ptr = value as *const rt::c_void;
        data
    }

    #[inline]
    pub unsafe fn Value(arg: FormatArgImpl_Data) -> *const T { arg.ptr as *const T }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct str_format_internal_FormatArgImpl_Manager_5d52b<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> str_format_internal_FormatArgImpl_Manager_5d52b<T> {
    #[inline]
    pub unsafe fn str_format_internal_SetValue_T_ff425(value: *const T) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        rt::memcpy_inline(data.buf() as *mut rt::c_void, value as *const rt::c_void, size_of::<T>());
        data
    }

    #[inline]
    pub unsafe fn str_format_internal_SetValue_T_b2fb5(value: *const T) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        (data.buf() as *mut T).write_unaligned(*value);
        data
    }

    #[inline]
    pub unsafe fn str_format_internal_Value_Data_736ab(mut arg: FormatArgImpl_Data) -> T {
        let value: T = (arg.buf() as *const T).read_unaligned();
        value
    }
}

impl FormatArgImpl {
    #[inline]
    pub unsafe fn Init_const_i8_ptr(this: *mut Self, value: *const *const i8) {
        (*this).data_ =
            str_format_internal_FormatArgImpl_Manager_5d52b::<*const i8>::str_format_internal_SetValue_T_b2fb5(value);
        (*this).dispatcher_ = Some(Self::Dispatch_const_i8_ptr_c);
    }

    #[inline]
    pub unsafe fn Init_f64(this: *mut Self, value: *const f64) {
        (*this).data_ =
            str_format_internal_FormatArgImpl_Manager_5d52b::<f64>::str_format_internal_SetValue_T_b2fb5(value);
        (*this).dispatcher_ = Some(Self::Dispatch_f64_c);
    }

    #[inline]
    pub unsafe fn Init_f32(this: *mut Self, value: *const f32) {
        (*this).data_ =
            str_format_internal_FormatArgImpl_Manager_5d52b::<f32>::str_format_internal_SetValue_T_b2fb5(value);
        (*this).dispatcher_ = Some(Self::Dispatch_f32_c);
    }

    #[inline]
    pub unsafe fn Init_i32(this: *mut Self, value: *const i32) {
        (*this).data_ =
            str_format_internal_FormatArgImpl_Manager_5d52b::<i32>::str_format_internal_SetValue_T_b2fb5(value);
        (*this).dispatcher_ = Some(Self::Dispatch_i32_c);
    }

    #[inline]
    pub unsafe fn Init_string(this: *mut Self, value: *const basic_string<i8>) {
        (*this).data_ = str_format_internal_FormatArgImpl_Manager_e4055::<basic_string<i8>>::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_string_c);
    }

    #[inline]
    pub unsafe fn Init_u8(this: *mut Self, value: *const u8) {
        (*this).data_ =
            str_format_internal_FormatArgImpl_Manager_5d52b::<u8>::str_format_internal_SetValue_T_b2fb5(value);
        (*this).dispatcher_ = Some(Self::Dispatch_u8_c);
    }

    #[inline]
    pub unsafe fn Init_u32(this: *mut Self, value: *const u32) {
        (*this).data_ =
            str_format_internal_FormatArgImpl_Manager_5d52b::<u32>::str_format_internal_SetValue_T_b2fb5(value);
        (*this).dispatcher_ = Some(Self::Dispatch_u32_c);
    }

    #[inline]
    pub unsafe fn Init_usize(this: *mut Self, value: *const usize) {
        (*this).data_ =
            str_format_internal_FormatArgImpl_Manager_5d52b::<usize>::str_format_internal_SetValue_T_b2fb5(value);
        (*this).dispatcher_ = Some(Self::Dispatch_usize_c);
    }

    #[inline]
    pub unsafe fn Init_u16(this: *mut Self, value: *const u16) {
        (*this).data_ =
            str_format_internal_FormatArgImpl_Manager_5d52b::<u16>::str_format_internal_SetValue_T_b2fb5(value);
        (*this).dispatcher_ = Some(Self::Dispatch_u16_c);
    }

    #[inline]
    pub unsafe fn ToIntVal_i32(val: i32) -> i32 {
        if val > i32::MAX {
            return i32::MAX;
        } else if val < i32::MIN {
            return i32::MIN;
        }
        val
    }

    #[inline]
    pub unsafe fn ToIntVal_u8(val: u8) -> i32 {
        if val as usize > i32::MAX as usize {
            return i32::MAX;
        }
        val as i32
    }

    #[inline]
    pub unsafe fn ToIntVal_u32(val: u32) -> i32 {
        if val as usize > i32::MAX as usize {
            return i32::MAX;
        }
        val as i32
    }

    #[inline]
    pub unsafe fn ToIntVal_usize(val: usize) -> i32 {
        if val > i32::MAX as usize {
            return i32::MAX;
        }
        val as i32
    }

    #[inline]
    pub unsafe fn ToIntVal_u16(val: u16) -> i32 {
        if val as usize > i32::MAX as usize {
            return i32::MAX;
        }
        val as i32
    }

    #[inline]
    pub unsafe fn ToInt_i32(
        arg: FormatArgImpl_Data,
        out: *mut i32,
        p3: integral_constant<bool>,
        p4: integral_constant<bool>,
    ) -> bool {
        *out = Self::ToIntVal_i32(
            str_format_internal_FormatArgImpl_Manager_5d52b::<i32>::str_format_internal_Value_Data_736ab(arg),
        );
        true
    }

    #[inline]
    pub unsafe fn ToInt_u8(
        arg: FormatArgImpl_Data,
        out: *mut i32,
        p3: integral_constant<bool>,
        p4: integral_constant<bool>,
    ) -> bool {
        *out = Self::ToIntVal_u8(
            str_format_internal_FormatArgImpl_Manager_5d52b::<u8>::str_format_internal_Value_Data_736ab(arg),
        );
        true
    }

    #[inline]
    pub unsafe fn ToInt_u32(
        arg: FormatArgImpl_Data,
        out: *mut i32,
        p3: integral_constant<bool>,
        p4: integral_constant<bool>,
    ) -> bool {
        *out = Self::ToIntVal_u32(
            str_format_internal_FormatArgImpl_Manager_5d52b::<u32>::str_format_internal_Value_Data_736ab(arg),
        );
        true
    }

    #[inline]
    pub unsafe fn ToInt_usize(
        arg: FormatArgImpl_Data,
        out: *mut i32,
        p3: integral_constant<bool>,
        p4: integral_constant<bool>,
    ) -> bool {
        *out = Self::ToIntVal_usize(
            str_format_internal_FormatArgImpl_Manager_5d52b::<usize>::str_format_internal_Value_Data_736ab(arg),
        );
        true
    }

    #[inline]
    pub unsafe fn ToInt_u16(
        arg: FormatArgImpl_Data,
        out: *mut i32,
        p3: integral_constant<bool>,
        p4: integral_constant<bool>,
    ) -> bool {
        *out = Self::ToIntVal_u16(
            str_format_internal_FormatArgImpl_Manager_5d52b::<u16>::str_format_internal_Value_Data_736ab(arg),
        );
        true
    }

    #[inline]
    pub unsafe fn Dispatch_const_i8_ptr(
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
        if !Contains(str_format_internal_ArgumentToConv_418_daf2d::<262148>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<262148>>(FormatConvertImpl_i8_ptr(
            str_format_internal_FormatArgImpl_Manager_5d52b::<*const i8>::str_format_internal_Value_Data_736ab(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn Dispatch_const_i8_ptr_c(
        p0: usize,
        p1: FormatConversionSpecImpl,
        p2: *mut rt::c_void,
    ) -> bool {
        Self::Dispatch_const_i8_ptr(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn Dispatch_f64(arg: FormatArgImpl_Data, spec_: FormatConversionSpecImpl, out: *mut rt::c_void) -> bool {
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
        rt::same_bytes::<_, ArgConvertResult<0x9fe00>>(FormatConvertImpl_f64(
            str_format_internal_FormatArgImpl_Manager_5d52b::<f64>::str_format_internal_Value_Data_736ab(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn Dispatch_f64_c(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::Dispatch_f64(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn Dispatch_f32(arg: FormatArgImpl_Data, spec_: FormatConversionSpecImpl, out: *mut rt::c_void) -> bool {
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
        rt::same_bytes::<_, ArgConvertResult<0x9fe00>>(FormatConvertImpl_f32(
            str_format_internal_FormatArgImpl_Manager_5d52b::<f32>::str_format_internal_Value_Data_736ab(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn Dispatch_f32_c(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::Dispatch_f32(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn Dispatch_i32(arg: FormatArgImpl_Data, spec_: FormatConversionSpecImpl, out: *mut rt::c_void) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::ToInt_i32(
                arg,
                out as *mut i32,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !Contains(str_format_internal_ArgumentToConv_418_daf2d::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<655355>>(FormatConvertImpl_i32(
            str_format_internal_FormatArgImpl_Manager_5d52b::<i32>::str_format_internal_Value_Data_736ab(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn Dispatch_i32_c(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::Dispatch_i32(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn Dispatch_string(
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
        rt::same_bytes::<_, ArgConvertResult<524292>>(FormatConvertImpl_string_ref(
            str_format_internal_FormatArgImpl_Manager_e4055::<basic_string<i8>>::Value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn Dispatch_string_c(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::Dispatch_string(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn Dispatch_u8(arg: FormatArgImpl_Data, spec_: FormatConversionSpecImpl, out: *mut rt::c_void) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::ToInt_u8(
                arg,
                out as *mut i32,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !Contains(str_format_internal_ArgumentToConv_418_daf2d::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<655355>>(FormatConvertImpl_u8(
            str_format_internal_FormatArgImpl_Manager_5d52b::<u8>::str_format_internal_Value_Data_736ab(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn Dispatch_u8_c(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::Dispatch_u8(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn Dispatch_u32(arg: FormatArgImpl_Data, spec_: FormatConversionSpecImpl, out: *mut rt::c_void) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::ToInt_u32(
                arg,
                out as *mut i32,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !Contains(str_format_internal_ArgumentToConv_418_daf2d::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<655355>>(FormatConvertImpl_u32(
            str_format_internal_FormatArgImpl_Manager_5d52b::<u32>::str_format_internal_Value_Data_736ab(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn Dispatch_u32_c(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::Dispatch_u32(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn Dispatch_usize(
        arg: FormatArgImpl_Data,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::ToInt_usize(
                arg,
                out as *mut i32,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !Contains(str_format_internal_ArgumentToConv_418_daf2d::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<655355>>(FormatConvertImpl_usize(
            str_format_internal_FormatArgImpl_Manager_5d52b::<usize>::str_format_internal_Value_Data_736ab(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn Dispatch_usize_c(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::Dispatch_usize(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn Dispatch_u16(arg: FormatArgImpl_Data, spec_: FormatConversionSpecImpl, out: *mut rt::c_void) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::ToInt_u16(
                arg,
                out as *mut i32,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            );
        }
        if !Contains(str_format_internal_ArgumentToConv_418_daf2d::<655355>(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, ArgConvertResult<655355>>(FormatConvertImpl_u16(
            str_format_internal_FormatArgImpl_Manager_5d52b::<u16>::str_format_internal_Value_Data_736ab(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn Dispatch_u16_c(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::Dispatch_u16(rt::same_bytes(p0), p1, p2)
    }
}
