// Copyright 2023 The Abseil Authors.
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
// -----------------------------------------------------------------------------
// File: overload.h
// -----------------------------------------------------------------------------
//
// `absl::Overload` is a functor that provides overloads based on the functors
// with which it is created. This can, for example, be used to locally define an
// anonymous visitor type for `std::visit` inside a function using lambdas.
//
// Before using this function, consider whether named function overloads would
// be a better design.
//
// Example:
//
//     std::variant<std::string, int32_t, int64_t> v(int32_t{1});
//     const size_t result =
//         std::visit(absl::Overload{
//                        [](const std::string& s) { return s.size(); },
//                        [](const auto& s) { return sizeof(s); },
//                    },
//                    v);
//     assert(result == 4);
//
// From third_party/abseil-cpp/absl/functional/overload.h

use crate::src::api::api::ContainsOnlyOneByteHelper;
use crate::src::heap::heap::{
    HeapReportStatsAsCrashKeysClosure, HeapReportStatsAsCrashKeysClosure_2, HeapReportStatsAsCrashKeysClosure_3,
    HeapReportStatsAsCrashKeysClosure_4, HeapReportStatsAsCrashKeysClosure_5, HeapReportStatsAsCrashKeysClosure_6,
    HeapReportStatsAsCrashKeysClosure_7,
};
use crate::src::json::json_stringifier::{
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure, FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3, FastJsonStringifierSerializeJSPrimitiveWrapperClosure_4,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure_5, FastJsonStringifierSerializeJSPrimitiveWrapperClosure_6,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure_7, IsFastKeyClosure, IsFastKeyClosure_2, IsFastKeyClosure_3,
};
use crate::src::objects::string::{
    EqualityType, StringAddressOfCharacterAtClosure, StringAddressOfCharacterAtClosure_2,
    StringAddressOfCharacterAtClosure_3, StringAddressOfCharacterAtClosure_4, StringAddressOfCharacterAtClosure_5,
    StringCharacterStream, StringGetFlatContentFromDirectStringClosure, StringGetFlatContentFromDirectStringClosure_2,
    StringGetFlatContentFromDirectStringClosure_3, StringGetFlatContentFromDirectStringClosure_4,
    StringGetFlatContentFromDirectStringClosure_5, StringIsEqualToImplClosure, StringIsEqualToImplClosure_2,
    StringIsEqualToImplClosure_3, StringIsEqualToImplClosure_4, StringIsEqualToImplClosure_5,
    StringIsEqualToImplClosure_6, StringIsEqualToImplClosure_7, StringVisitFlatClosure, StringVisitFlatClosure_2,
    StringVisitFlatClosure_3, StringVisitFlatClosure_4, StringVisitFlatClosure_5, StringVisitFlatClosure_6,
    StringVisitFlatClosure_7, StringWriteToFlatClosure, StringWriteToFlatClosure_2, StringWriteToFlatClosure_3,
    StringWriteToFlatClosure_4, StringWriteToFlatClosure_5, StringWriteToFlatClosure_6, StringWriteToFlatClosure_7,
    WriteNonConsToFlat2Closure, WriteNonConsToFlat2Closure_2, WriteNonConsToFlat2Closure_3,
    WriteNonConsToFlat2Closure_4, WriteNonConsToFlat2Closure_5, WriteNonConsToFlat2Closure_6,
    WriteNonConsToFlat2Closure_7,
};
use crate::src::objects::string_comparator::StringComparatorState;
use rt::{Place as _, Text as _};
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload<T0, T1, T2, T3, T4, T5, T6> {
    pub base_closure: T0,
    pub base_closure_: T1,
    pub base_closure__: T2,
    pub base_closure___: T3,
    pub base_closure____: T4,
    pub base_closure_____: T5,
    pub _of: PhantomData<T6>,
}

rt::derives!([T0: Copy, T1: Copy, T2: Copy, T3: Copy, T4: Copy, T5: Copy, T6: Copy] Overload<T0, T1, T2, T3, T4, T5, T6>, base_closure: T0);

pub type OverloadReportStatsAsCrashKeysClosure = Overload<
    HeapReportStatsAsCrashKeysClosure,
    HeapReportStatsAsCrashKeysClosure_2,
    HeapReportStatsAsCrashKeysClosure_3,
    HeapReportStatsAsCrashKeysClosure_4,
    HeapReportStatsAsCrashKeysClosure_5,
    HeapReportStatsAsCrashKeysClosure_6,
    HeapReportStatsAsCrashKeysClosure_7,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload255<T0, T1> {
    pub base_closure: T0,
    pub base_closure_: T1,
}

rt::derives!([T0: Copy, T1: Copy] Overload255<T0, T1>, base_closure: T0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OverloadSerializeJSPrimitiveWrapperClosure<T0, T1, T2, T3, T4, T5, T6> {
    pub base_closure: T0,
    pub base_closure_: T1,
    pub base_closure__: T2,
    pub base_closure___: T3,
    pub base_closure____: T4,
    pub _of: PhantomData<(T5, T6)>,
}

rt::derives!([T0: Copy, T1: Copy, T2: Copy, T3: Copy, T4: Copy, T5: Copy, T6: Copy] OverloadSerializeJSPrimitiveWrapperClosure<T0, T1, T2, T3, T4, T5, T6>, base_closure: T0);

pub type OverloadSerializeJSPrimitiveWrapperClosure_3 = OverloadSerializeJSPrimitiveWrapperClosure<
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure_5<u8>,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure<u8>,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure_6<u8>,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<u8>,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure_7<u8>,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3<u8>,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure_4<u8>,
>;

pub type OverloadSerializeJSPrimitiveWrapperClosure_2 = OverloadSerializeJSPrimitiveWrapperClosure<
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure_5<u16>,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure<u16>,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure_6<u16>,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<u16>,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure_7<u16>,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3<u16>,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure_4<u16>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload5<T0, T1, T2, T3, T4> {
    pub base_closure: T0,
    pub base_closure_: T1,
    pub base_closure__: T2,
    pub base_closure___: T3,
    pub _of: PhantomData<T4>,
}

rt::derives!([T0: Copy, T1: Copy, T2: Copy, T3: Copy, T4: Copy] Overload5<T0, T1, T2, T3, T4>, base_closure: T0);

pub type OverloadGetFlatContentFromDirectStringClosure = Overload5<
    StringGetFlatContentFromDirectStringClosure_2,
    StringGetFlatContentFromDirectStringClosure_3,
    StringGetFlatContentFromDirectStringClosure_4,
    StringGetFlatContentFromDirectStringClosure_5,
    StringGetFlatContentFromDirectStringClosure,
>;

pub type OverloadVisitFlatClosure_2 = Overload<
    StringVisitFlatClosure<StringCharacterStream>,
    StringVisitFlatClosure_2<StringCharacterStream>,
    StringVisitFlatClosure_3<StringCharacterStream>,
    StringVisitFlatClosure_4<StringCharacterStream>,
    StringVisitFlatClosure_6<StringCharacterStream>,
    StringVisitFlatClosure_7<StringCharacterStream>,
    StringVisitFlatClosure_5<StringCharacterStream>,
>;

pub type OverloadVisitFlatClosure = Overload<
    StringVisitFlatClosure<ContainsOnlyOneByteHelper>,
    StringVisitFlatClosure_2<ContainsOnlyOneByteHelper>,
    StringVisitFlatClosure_3<ContainsOnlyOneByteHelper>,
    StringVisitFlatClosure_4<ContainsOnlyOneByteHelper>,
    StringVisitFlatClosure_6<ContainsOnlyOneByteHelper>,
    StringVisitFlatClosure_7<ContainsOnlyOneByteHelper>,
    StringVisitFlatClosure_5<ContainsOnlyOneByteHelper>,
>;

pub type OverloadVisitFlatClosure_3 = Overload<
    StringVisitFlatClosure<StringComparatorState>,
    StringVisitFlatClosure_2<StringComparatorState>,
    StringVisitFlatClosure_3<StringComparatorState>,
    StringVisitFlatClosure_4<StringComparatorState>,
    StringVisitFlatClosure_6<StringComparatorState>,
    StringVisitFlatClosure_7<StringComparatorState>,
    StringVisitFlatClosure_5<StringComparatorState>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload_2<T0, T1, T2, T3, T4, T5, T6> {
    pub base_closure: T0,
    pub base_closure_: T1,
    pub base_closure__: T2,
    pub base_closure___: T3,
    pub base_closure____: T4,
    pub base_closure_____: T5,
    pub base_closure______: T6,
}

rt::derives!([T0: Copy, T1: Copy, T2: Copy, T3: Copy, T4: Copy, T5: Copy, T6: Copy] Overload_2<T0, T1, T2, T3, T4, T5, T6>, base_closure: T0);

pub type OverloadIsEqualToImplClosure_6 = Overload_2<
    StringIsEqualToImplClosure<{ EqualityType::NoLengthCheck as i32 }, i8>,
    StringIsEqualToImplClosure_2<{ EqualityType::NoLengthCheck as i32 }, i8>,
    StringIsEqualToImplClosure_3<{ EqualityType::NoLengthCheck as i32 }, i8>,
    StringIsEqualToImplClosure_4<{ EqualityType::NoLengthCheck as i32 }, i8>,
    StringIsEqualToImplClosure_5<{ EqualityType::NoLengthCheck as i32 }, i8>,
    StringIsEqualToImplClosure_6<{ EqualityType::NoLengthCheck as i32 }, i8>,
    StringIsEqualToImplClosure_7<{ EqualityType::NoLengthCheck as i32 }, i8>,
>;

pub type OverloadIsEqualToImplClosure = Overload_2<
    StringIsEqualToImplClosure<{ EqualityType::NoLengthCheck as i32 }, u16>,
    StringIsEqualToImplClosure_2<{ EqualityType::NoLengthCheck as i32 }, u16>,
    StringIsEqualToImplClosure_3<{ EqualityType::NoLengthCheck as i32 }, u16>,
    StringIsEqualToImplClosure_4<{ EqualityType::NoLengthCheck as i32 }, u16>,
    StringIsEqualToImplClosure_5<{ EqualityType::NoLengthCheck as i32 }, u16>,
    StringIsEqualToImplClosure_6<{ EqualityType::NoLengthCheck as i32 }, u16>,
    StringIsEqualToImplClosure_7<{ EqualityType::NoLengthCheck as i32 }, u16>,
>;

pub type OverloadIsEqualToImplClosure_3 = Overload_2<
    StringIsEqualToImplClosure<{ EqualityType::WholeString as i32 }, u16>,
    StringIsEqualToImplClosure_2<{ EqualityType::WholeString as i32 }, u16>,
    StringIsEqualToImplClosure_3<{ EqualityType::WholeString as i32 }, u16>,
    StringIsEqualToImplClosure_4<{ EqualityType::WholeString as i32 }, u16>,
    StringIsEqualToImplClosure_5<{ EqualityType::WholeString as i32 }, u16>,
    StringIsEqualToImplClosure_6<{ EqualityType::WholeString as i32 }, u16>,
    StringIsEqualToImplClosure_7<{ EqualityType::WholeString as i32 }, u16>,
>;

pub type OverloadIsEqualToImplClosure_4 = Overload_2<
    StringIsEqualToImplClosure<{ EqualityType::WholeString as i32 }, i8>,
    StringIsEqualToImplClosure_2<{ EqualityType::WholeString as i32 }, i8>,
    StringIsEqualToImplClosure_3<{ EqualityType::WholeString as i32 }, i8>,
    StringIsEqualToImplClosure_4<{ EqualityType::WholeString as i32 }, i8>,
    StringIsEqualToImplClosure_5<{ EqualityType::WholeString as i32 }, i8>,
    StringIsEqualToImplClosure_6<{ EqualityType::WholeString as i32 }, i8>,
    StringIsEqualToImplClosure_7<{ EqualityType::WholeString as i32 }, i8>,
>;

pub type OverloadIsEqualToImplClosure_2 = Overload_2<
    StringIsEqualToImplClosure<{ EqualityType::Prefix as i32 }, i8>,
    StringIsEqualToImplClosure_2<{ EqualityType::Prefix as i32 }, i8>,
    StringIsEqualToImplClosure_3<{ EqualityType::Prefix as i32 }, i8>,
    StringIsEqualToImplClosure_4<{ EqualityType::Prefix as i32 }, i8>,
    StringIsEqualToImplClosure_5<{ EqualityType::Prefix as i32 }, i8>,
    StringIsEqualToImplClosure_6<{ EqualityType::Prefix as i32 }, i8>,
    StringIsEqualToImplClosure_7<{ EqualityType::Prefix as i32 }, i8>,
>;

pub type OverloadIsEqualToImplClosure_7 = Overload_2<
    StringIsEqualToImplClosure<{ EqualityType::WholeString as i32 }, u8>,
    StringIsEqualToImplClosure_2<{ EqualityType::WholeString as i32 }, u8>,
    StringIsEqualToImplClosure_3<{ EqualityType::WholeString as i32 }, u8>,
    StringIsEqualToImplClosure_4<{ EqualityType::WholeString as i32 }, u8>,
    StringIsEqualToImplClosure_5<{ EqualityType::WholeString as i32 }, u8>,
    StringIsEqualToImplClosure_6<{ EqualityType::WholeString as i32 }, u8>,
    StringIsEqualToImplClosure_7<{ EqualityType::WholeString as i32 }, u8>,
>;

pub type OverloadIsEqualToImplClosure_5 = Overload_2<
    StringIsEqualToImplClosure<{ EqualityType::NoLengthCheck as i32 }, u8>,
    StringIsEqualToImplClosure_2<{ EqualityType::NoLengthCheck as i32 }, u8>,
    StringIsEqualToImplClosure_3<{ EqualityType::NoLengthCheck as i32 }, u8>,
    StringIsEqualToImplClosure_4<{ EqualityType::NoLengthCheck as i32 }, u8>,
    StringIsEqualToImplClosure_5<{ EqualityType::NoLengthCheck as i32 }, u8>,
    StringIsEqualToImplClosure_6<{ EqualityType::NoLengthCheck as i32 }, u8>,
    StringIsEqualToImplClosure_7<{ EqualityType::NoLengthCheck as i32 }, u8>,
>;

pub type OverloadAddressOfCharacterAtClosure = Overload5<
    StringAddressOfCharacterAtClosure_2,
    StringAddressOfCharacterAtClosure_3,
    StringAddressOfCharacterAtClosure_4,
    StringAddressOfCharacterAtClosure_5,
    StringAddressOfCharacterAtClosure,
>;

pub type OverloadWriteToFlatClosure = Overload_2<
    StringWriteToFlatClosure_2<u16>,
    StringWriteToFlatClosure_3<u16>,
    StringWriteToFlatClosure_4<u16>,
    StringWriteToFlatClosure_5<u16>,
    StringWriteToFlatClosure<u16>,
    StringWriteToFlatClosure_6<u16>,
    StringWriteToFlatClosure_7<u16>,
>;

pub type OverloadWriteToFlatClosure_2 = Overload_2<
    StringWriteToFlatClosure_2<u8>,
    StringWriteToFlatClosure_3<u8>,
    StringWriteToFlatClosure_4<u8>,
    StringWriteToFlatClosure_5<u8>,
    StringWriteToFlatClosure<u8>,
    StringWriteToFlatClosure_6<u8>,
    StringWriteToFlatClosure_7<u8>,
>;

pub type OverloadWriteNonConsToFlat2Closure_2 = Overload<
    WriteNonConsToFlat2Closure_2<u16>,
    WriteNonConsToFlat2Closure_3<u16>,
    WriteNonConsToFlat2Closure_4<u16>,
    WriteNonConsToFlat2Closure_5<u16>,
    WriteNonConsToFlat2Closure_6<u16>,
    WriteNonConsToFlat2Closure_7<u16>,
    WriteNonConsToFlat2Closure<u16>,
>;

pub type OverloadWriteNonConsToFlat2Closure = Overload<
    WriteNonConsToFlat2Closure_2<u8>,
    WriteNonConsToFlat2Closure_3<u8>,
    WriteNonConsToFlat2Closure_4<u8>,
    WriteNonConsToFlat2Closure_5<u8>,
    WriteNonConsToFlat2Closure_6<u8>,
    WriteNonConsToFlat2Closure_7<u8>,
    WriteNonConsToFlat2Closure<u8>,
>;

impl OverloadReportStatsAsCrashKeysClosure {
    /// For historical reasons we want to support use that looks like a function
    /// call:
    ///
    ///     absl::Overload(lambda_1, lambda_2)
    ///
    /// This works automatically in C++20 because we have support for parenthesized
    /// aggregate initialization. Before then we must provide a constructor that
    /// makes this work.
    #[inline]
    pub unsafe fn new(
        ts: HeapReportStatsAsCrashKeysClosure,
        ts_2: HeapReportStatsAsCrashKeysClosure_2,
        ts_3: HeapReportStatsAsCrashKeysClosure_3,
        ts_4: HeapReportStatsAsCrashKeysClosure_4,
        ts_5: HeapReportStatsAsCrashKeysClosure_5,
        ts_6: HeapReportStatsAsCrashKeysClosure_6,
        ts_7: HeapReportStatsAsCrashKeysClosure_7,
    ) -> Self {
        Self {
            base_closure: ts,
            base_closure_: ts_2,
            base_closure__: ts_3,
            base_closure___: ts_4,
            base_closure____: ts_5,
            base_closure_____: ts_6,
            _of: PhantomData,
        }
    }
}

impl<T0: Copy, T1: Copy> Overload255<T0, T1> {
    #[inline]
    pub unsafe fn new(ts: T0, ts_2: T1) -> Self { Self { base_closure: ts, base_closure_: ts_2 } }
}

impl<T: Copy>
    OverloadSerializeJSPrimitiveWrapperClosure<
        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_5<T>,
        FastJsonStringifierSerializeJSPrimitiveWrapperClosure<T>,
        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_6<T>,
        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<T>,
        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_7<T>,
        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3<T>,
        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_4<T>,
    >
{
    #[inline]
    pub unsafe fn new(
        ts: FastJsonStringifierSerializeJSPrimitiveWrapperClosure_5<T>,
        ts_2: FastJsonStringifierSerializeJSPrimitiveWrapperClosure<T>,
        ts_3: FastJsonStringifierSerializeJSPrimitiveWrapperClosure_6<T>,
        ts_4: FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<T>,
        ts_5: FastJsonStringifierSerializeJSPrimitiveWrapperClosure_7<T>,
        ts_6: FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3<T>,
        ts_7: FastJsonStringifierSerializeJSPrimitiveWrapperClosure_4<T>,
    ) -> Self {
        Self {
            base_closure: ts,
            base_closure_: ts_2,
            base_closure__: ts_3,
            base_closure___: ts_4,
            base_closure____: ts_5,
            _of: PhantomData,
        }
    }
}

impl Overload255<IsFastKeyClosure_2, IsFastKeyClosure_3> {
    #[inline]
    pub unsafe fn new_is_fast_key_closure(
        ts: IsFastKeyClosure_2,
        ts_2: IsFastKeyClosure_3,
        ts_3: IsFastKeyClosure,
    ) -> Self {
        Self { base_closure: ts, base_closure_: ts_2 }
    }
}

impl<T0: Copy, T1: Copy, T2: Copy, T3: Copy, T4: Copy> Overload5<T0, T1, T2, T3, T4> {
    #[inline]
    pub unsafe fn new(ts: T0, ts_2: T1, ts_3: T2, ts_4: T3, ts_5: T4) -> Self {
        Self { base_closure: ts, base_closure_: ts_2, base_closure__: ts_3, base_closure___: ts_4, _of: PhantomData }
    }
}

impl<T0: Copy, T1: Copy, T2: Copy, T3: Copy, T4: Copy, T5: Copy, T6: Copy> Overload<T0, T1, T2, T3, T4, T5, T6> {
    #[inline]
    pub unsafe fn construct(&self, ts: T0, ts_2: T1, ts_3: T2, ts_4: T3, ts_5: T4, ts_6: T5, ts_7: T6) {
        *self.p().cast::<T0>().m() = ts;
        self.m().base_closure_ = ts_2;
        self.m().base_closure__ = ts_3;
        self.m().base_closure___ = ts_4;
        self.m().base_closure____ = ts_5;
        self.m().base_closure_____ = ts_6;
    }
}

impl<T0: Copy, T1: Copy, T2: Copy, T3: Copy, T4: Copy, T5: Copy, T6: Copy> Overload_2<T0, T1, T2, T3, T4, T5, T6> {
    #[inline]
    pub unsafe fn construct(&self, ts: T0, ts_2: T1, ts_3: T2, ts_4: T3, ts_5: T4, ts_6: T5, ts_7: T6) {
        *self.p().cast::<T0>().m() = ts;
        self.m().base_closure_ = ts_2;
        self.m().base_closure__ = ts_3;
        self.m().base_closure___ = ts_4;
        self.m().base_closure____ = ts_5;
        self.m().base_closure_____ = ts_6;
        self.m().base_closure______ = ts_7;
    }
}
