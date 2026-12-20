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
use crate::lib::__type_traits::integral_constant::{false_type, true_type};
use crate::lib::__type_traits::is_enum::{
    is_enum_const_i8_ptr, is_enum_f32, is_enum_f64, is_enum_i32, is_enum_string, is_enum_u16, is_enum_u32, is_enum_u8,
    is_enum_usize,
};
use crate::lib::__type_traits::is_integral::{
    is_integral_const_i8_ptr, is_integral_f32, is_integral_f64, is_integral_i32, is_integral_string, is_integral_u16,
    is_integral_u32, is_integral_u8, is_integral_usize,
};
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::extension::{
    Contains, FormatConversionCharInternal, FormatConversionSpecImpl, FormatSinkImpl,
};
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatConversionCharSet;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPtrConvertResult {
    pub value: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringConvertResult {
    pub value: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatingConvertResult {
    pub value: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegralConvertResult {
    pub value: bool,
}

// Raw pointers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VoidPtr {
    pub value: usize,
}

#[inline]
pub unsafe fn ExtractCharSet_262148(p1: StringPtrConvertResult) -> FormatConversionCharSet { 262148 }

#[inline]
pub unsafe fn ExtractCharSet_524292(p1: StringConvertResult) -> FormatConversionCharSet { 524292 }

#[inline]
pub unsafe fn ExtractCharSet_654848(p1: FloatingConvertResult) -> FormatConversionCharSet { 0x9fe00 }

#[inline]
pub unsafe fn ExtractCharSet_655355(p1: IntegralConvertResult) -> FormatConversionCharSet { 655355 }

#[inline]
pub unsafe fn ArgumentToConv_const_i8_ptr() -> FormatConversionCharSet {
    ExtractCharSet_262148(StringPtrConvertResult { value: false })
}

#[inline]
pub unsafe fn ArgumentToConv_f64() -> FormatConversionCharSet {
    ExtractCharSet_654848(FloatingConvertResult { value: false })
}

#[inline]
pub unsafe fn ArgumentToConv_f32() -> FormatConversionCharSet {
    ExtractCharSet_654848(FloatingConvertResult { value: false })
}

#[inline]
pub unsafe fn ArgumentToConv_i32() -> FormatConversionCharSet {
    ExtractCharSet_655355(IntegralConvertResult { value: false })
}

#[inline]
pub unsafe fn ArgumentToConv_string() -> FormatConversionCharSet {
    ExtractCharSet_524292(StringConvertResult { value: false })
}

#[inline]
pub unsafe fn ArgumentToConv_u8() -> FormatConversionCharSet {
    ExtractCharSet_655355(IntegralConvertResult { value: false })
}

#[inline]
pub unsafe fn ArgumentToConv_u32() -> FormatConversionCharSet {
    ExtractCharSet_655355(IntegralConvertResult { value: false })
}

#[inline]
pub unsafe fn ArgumentToConv_usize() -> FormatConversionCharSet {
    ExtractCharSet_655355(IntegralConvertResult { value: false })
}

#[inline]
pub unsafe fn ArgumentToConv_u16() -> FormatConversionCharSet {
    ExtractCharSet_655355(IntegralConvertResult { value: false })
}

// A type-erased handle to a format argument.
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
    pub unsafe fn volatile_ptr(&self) -> *mut *const rt::c_void { &raw const *self as *mut *const rt::c_void }

    #[inline(always)]
    pub unsafe fn buf(&self) -> *mut [i8; 8] { &raw const *self as *mut [i8; 8] }
}

impl FormatArgImpl {
    #[inline]
    pub unsafe fn str_format_internal_new_i8_array_i8_array_ref_490_15d89(value: *const [i8; 5]) -> Self {
        let mut this = Self { data_: rt::room!(FormatArgImpl_Data), dispatcher_: None };
        Self::Init_const_i8_ptr(&raw mut this, &(value as *const i8));
        this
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
    pub unsafe fn new_string(value: *const string) -> Self {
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
pub struct FormatArgImpl_Manager_string_0 {
    pub _empty: u8,
}

impl FormatArgImpl_Manager_string_0 {
    #[inline]
    pub unsafe fn SetValue(value: *const string) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        data.ptr = value as *const rt::c_void;
        data
    }

    #[inline]
    pub unsafe fn Value(arg: FormatArgImpl_Data) -> *const string { arg.ptr as *const string }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Manager_const_i8_ptr_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Manager_f64_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Manager_f32_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Manager_i32_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Manager_u8_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Manager_u32_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Manager_usize_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgImpl_Manager_u16_2 {
    pub _empty: u8,
}

impl FormatArgImpl_Manager_const_i8_ptr_2 {
    #[inline]
    pub unsafe fn SetValue(value: *const *const i8) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        (data.buf() as *mut *const i8).write_unaligned(*value);
        data
    }
}

impl FormatArgImpl_Manager_f64_2 {
    #[inline]
    pub unsafe fn SetValue(value: *const f64) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        (data.buf() as *mut f64).write_unaligned(*value);
        data
    }
}

impl FormatArgImpl_Manager_f32_2 {
    #[inline]
    pub unsafe fn SetValue(value: *const f32) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        (data.buf() as *mut f32).write_unaligned(*value);
        data
    }
}

impl FormatArgImpl_Manager_i32_2 {
    #[inline]
    pub unsafe fn SetValue(value: *const i32) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        (data.buf() as *mut i32).write_unaligned(*value);
        data
    }
}

impl FormatArgImpl_Manager_u8_2 {
    #[inline]
    pub unsafe fn SetValue(value: *const u8) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        (data.buf() as *mut u8).write_unaligned(*value);
        data
    }
}

impl FormatArgImpl_Manager_u32_2 {
    #[inline]
    pub unsafe fn SetValue(value: *const u32) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        (data.buf() as *mut u32).write_unaligned(*value);
        data
    }
}

impl FormatArgImpl_Manager_usize_2 {
    #[inline]
    pub unsafe fn SetValue(value: *const usize) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        (data.buf() as *mut usize).write_unaligned(*value);
        data
    }
}

impl FormatArgImpl_Manager_u16_2 {
    #[inline]
    pub unsafe fn SetValue(value: *const u16) -> FormatArgImpl_Data {
        let mut data = rt::room!(FormatArgImpl_Data);
        (data.buf() as *mut u16).write_unaligned(*value);
        data
    }
}

impl FormatArgImpl_Manager_const_i8_ptr_2 {
    #[inline]
    pub unsafe fn Value(mut arg: FormatArgImpl_Data) -> *const i8 {
        let value: *const i8 = (arg.buf() as *const *const i8).read_unaligned();
        value
    }
}

impl FormatArgImpl_Manager_f64_2 {
    #[inline]
    pub unsafe fn Value(mut arg: FormatArgImpl_Data) -> f64 {
        let value: f64 = (arg.buf() as *const f64).read_unaligned();
        value
    }
}

impl FormatArgImpl_Manager_f32_2 {
    #[inline]
    pub unsafe fn Value(mut arg: FormatArgImpl_Data) -> f32 {
        let value: f32 = (arg.buf() as *const f32).read_unaligned();
        value
    }
}

impl FormatArgImpl_Manager_i32_2 {
    #[inline]
    pub unsafe fn Value(mut arg: FormatArgImpl_Data) -> i32 {
        let value: i32 = (arg.buf() as *const i32).read_unaligned();
        value
    }
}

impl FormatArgImpl_Manager_u8_2 {
    #[inline]
    pub unsafe fn Value(mut arg: FormatArgImpl_Data) -> u8 {
        let value: u8 = (arg.buf() as *const u8).read_unaligned();
        value
    }
}

impl FormatArgImpl_Manager_u32_2 {
    #[inline]
    pub unsafe fn Value(mut arg: FormatArgImpl_Data) -> u32 {
        let value: u32 = (arg.buf() as *const u32).read_unaligned();
        value
    }
}

impl FormatArgImpl_Manager_usize_2 {
    #[inline]
    pub unsafe fn Value(mut arg: FormatArgImpl_Data) -> usize {
        let value: usize = (arg.buf() as *const usize).read_unaligned();
        value
    }
}

impl FormatArgImpl_Manager_u16_2 {
    #[inline]
    pub unsafe fn Value(mut arg: FormatArgImpl_Data) -> u16 {
        let value: u16 = (arg.buf() as *const u16).read_unaligned();
        value
    }
}

impl FormatArgImpl {
    #[inline]
    pub unsafe fn Init_const_i8_ptr(this: *mut Self, value: *const *const i8) {
        (*this).data_ = FormatArgImpl_Manager_const_i8_ptr_2::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_const_i8_ptr_c);
    }

    #[inline]
    pub unsafe fn Init_f64(this: *mut Self, value: *const f64) {
        (*this).data_ = FormatArgImpl_Manager_f64_2::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_f64_c);
    }

    #[inline]
    pub unsafe fn Init_f32(this: *mut Self, value: *const f32) {
        (*this).data_ = FormatArgImpl_Manager_f32_2::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_f32_c);
    }

    #[inline]
    pub unsafe fn Init_i32(this: *mut Self, value: *const i32) {
        (*this).data_ = FormatArgImpl_Manager_i32_2::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_i32_c);
    }

    #[inline]
    pub unsafe fn Init_string(this: *mut Self, value: *const string) {
        (*this).data_ = FormatArgImpl_Manager_string_0::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_string_c);
    }

    #[inline]
    pub unsafe fn Init_u8(this: *mut Self, value: *const u8) {
        (*this).data_ = FormatArgImpl_Manager_u8_2::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_u8_c);
    }

    #[inline]
    pub unsafe fn Init_u32(this: *mut Self, value: *const u32) {
        (*this).data_ = FormatArgImpl_Manager_u32_2::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_u32_c);
    }

    #[inline]
    pub unsafe fn Init_usize(this: *mut Self, value: *const usize) {
        (*this).data_ = FormatArgImpl_Manager_usize_2::SetValue(value);
        (*this).dispatcher_ = Some(Self::Dispatch_usize_c);
    }

    #[inline]
    pub unsafe fn Init_u16(this: *mut Self, value: *const u16) {
        (*this).data_ = FormatArgImpl_Manager_u16_2::SetValue(value);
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
    pub unsafe fn ToInt_i32(arg: FormatArgImpl_Data, out: *mut i32, p3: true_type, p4: false_type) -> bool {
        *out = Self::ToIntVal_i32(FormatArgImpl_Manager_i32_2::Value(arg));
        true
    }

    #[inline]
    pub unsafe fn ToInt_u8(arg: FormatArgImpl_Data, out: *mut i32, p3: true_type, p4: false_type) -> bool {
        *out = Self::ToIntVal_u8(FormatArgImpl_Manager_u8_2::Value(arg));
        true
    }

    #[inline]
    pub unsafe fn ToInt_u32(arg: FormatArgImpl_Data, out: *mut i32, p3: true_type, p4: false_type) -> bool {
        *out = Self::ToIntVal_u32(FormatArgImpl_Manager_u32_2::Value(arg));
        true
    }

    #[inline]
    pub unsafe fn ToInt_usize(arg: FormatArgImpl_Data, out: *mut i32, p3: true_type, p4: false_type) -> bool {
        *out = Self::ToIntVal_usize(FormatArgImpl_Manager_usize_2::Value(arg));
        true
    }

    #[inline]
    pub unsafe fn ToInt_u16(arg: FormatArgImpl_Data, out: *mut i32, p3: true_type, p4: false_type) -> bool {
        *out = Self::ToIntVal_u16(FormatArgImpl_Manager_u16_2::Value(arg));
        true
    }

    #[inline]
    pub unsafe fn ToInt_const_i8_ptr(p1: FormatArgImpl_Data, p2: *mut i32, p3: false_type, p4: false_type) -> bool {
        false
    }

    #[inline]
    pub unsafe fn ToInt_f64(p1: FormatArgImpl_Data, p2: *mut i32, p3: false_type, p4: false_type) -> bool { false }

    #[inline]
    pub unsafe fn ToInt_f32(p1: FormatArgImpl_Data, p2: *mut i32, p3: false_type, p4: false_type) -> bool { false }

    #[inline]
    pub unsafe fn ToInt_string(p1: FormatArgImpl_Data, p2: *mut i32, p3: false_type, p4: false_type) -> bool { false }

    #[inline]
    pub unsafe fn Dispatch_const_i8_ptr(
        arg: FormatArgImpl_Data,
        spec_: FormatConversionSpecImpl,
        out: *mut rt::c_void,
    ) -> bool {
        // A `none` conv indicates that we want the `int` conversion.
        if spec_.conversion_char() == FormatConversionCharInternal::kNone {
            return Self::ToInt_const_i8_ptr(
                arg,
                out as *mut i32,
                *(&mut rt::zeroed!(is_integral_const_i8_ptr) as *mut is_integral_const_i8_ptr as *mut false_type),
                *(&mut rt::zeroed!(is_enum_const_i8_ptr) as *mut is_enum_const_i8_ptr as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_const_i8_ptr(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, StringPtrConvertResult>(FormatConvertImpl_i8_ptr(
            FormatArgImpl_Manager_const_i8_ptr_2::Value(arg),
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
            return Self::ToInt_f64(
                arg,
                out as *mut i32,
                *(&mut rt::zeroed!(is_integral_f64) as *mut is_integral_f64 as *mut false_type),
                *(&mut rt::zeroed!(is_enum_f64) as *mut is_enum_f64 as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_f64(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, FloatingConvertResult>(FormatConvertImpl_f64(
            FormatArgImpl_Manager_f64_2::Value(arg),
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
            return Self::ToInt_f32(
                arg,
                out as *mut i32,
                *(&mut rt::zeroed!(is_integral_f32) as *mut is_integral_f32 as *mut false_type),
                *(&mut rt::zeroed!(is_enum_f32) as *mut is_enum_f32 as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_f32(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, FloatingConvertResult>(FormatConvertImpl_f32(
            FormatArgImpl_Manager_f32_2::Value(arg),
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
                *(&mut rt::zeroed!(is_integral_i32) as *mut is_integral_i32 as *mut true_type),
                *(&mut rt::zeroed!(is_enum_i32) as *mut is_enum_i32 as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_i32(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(FormatConvertImpl_i32(
            FormatArgImpl_Manager_i32_2::Value(arg),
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
            return Self::ToInt_string(
                arg,
                out as *mut i32,
                *(&mut rt::zeroed!(is_integral_string) as *mut is_integral_string as *mut false_type),
                *(&mut rt::zeroed!(is_enum_string) as *mut is_enum_string as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_string(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, StringConvertResult>(FormatConvertImpl_string_ref(
            FormatArgImpl_Manager_string_0::Value(arg),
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
                *(&mut rt::zeroed!(is_integral_u8) as *mut is_integral_u8 as *mut true_type),
                *(&mut rt::zeroed!(is_enum_u8) as *mut is_enum_u8 as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_u8(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(FormatConvertImpl_u8(
            FormatArgImpl_Manager_u8_2::Value(arg),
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
                *(&mut rt::zeroed!(is_integral_u32) as *mut is_integral_u32 as *mut true_type),
                *(&mut rt::zeroed!(is_enum_u32) as *mut is_enum_u32 as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_u32(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(FormatConvertImpl_u32(
            FormatArgImpl_Manager_u32_2::Value(arg),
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
                *(&mut rt::zeroed!(is_integral_usize) as *mut is_integral_usize as *mut true_type),
                *(&mut rt::zeroed!(is_enum_usize) as *mut is_enum_usize as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_usize(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(FormatConvertImpl_usize(
            FormatArgImpl_Manager_usize_2::Value(arg),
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
                *(&mut rt::zeroed!(is_integral_u16) as *mut is_integral_u16 as *mut true_type),
                *(&mut rt::zeroed!(is_enum_u16) as *mut is_enum_u16 as *mut false_type),
            );
        }
        if !Contains(ArgumentToConv_u16(), spec_.conversion_char()) {
            return false;
        }
        rt::same_bytes::<_, IntegralConvertResult>(FormatConvertImpl_u16(
            FormatArgImpl_Manager_u16_2::Value(arg),
            spec_,
            out as *mut FormatSinkImpl,
        ))
        .value
    }

    pub unsafe extern "C" fn Dispatch_u16_c(p0: usize, p1: FormatConversionSpecImpl, p2: *mut rt::c_void) -> bool {
        Self::Dispatch_u16(rt::same_bytes(p0), p1, p2)
    }
}
