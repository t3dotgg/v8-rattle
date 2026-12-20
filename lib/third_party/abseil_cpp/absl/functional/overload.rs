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
    Heap_ReportStatsAsCrashKeys_Lambda_5147, Heap_ReportStatsAsCrashKeys_Lambda_5164,
    Heap_ReportStatsAsCrashKeys_Lambda_5171, Heap_ReportStatsAsCrashKeys_Lambda_5178,
    Heap_ReportStatsAsCrashKeys_Lambda_5182, Heap_ReportStatsAsCrashKeys_Lambda_5186,
    Heap_ReportStatsAsCrashKeys_Lambda_5190,
};
use crate::src::json::json_stringifier::{
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2745,
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2748,
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2751,
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2754,
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2757,
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2763,
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2764, IsFastKey_Lambda_582, IsFastKey_Lambda_586,
    IsFastKey_Lambda_590,
};
use crate::src::objects::string::{
    StringCharacterStream, String__AddressOfCharacterAt_Lambda_2453, String__AddressOfCharacterAt_Lambda_2457,
    String__AddressOfCharacterAt_Lambda_2461, String__AddressOfCharacterAt_Lambda_2465,
    String__AddressOfCharacterAt_Lambda_2469, String__IsEqualToImpl_Lambda_771, String__IsEqualToImpl_Lambda_775,
    String__IsEqualToImpl_Lambda_779, String__IsEqualToImpl_Lambda_782, String__IsEqualToImpl_Lambda_785,
    String__IsEqualToImpl_Lambda_790, String__IsEqualToImpl_Lambda_798,
    String__TryGetFlatContentFromDirectString_Lambda_1026, String__TryGetFlatContentFromDirectString_Lambda_1030,
    String__TryGetFlatContentFromDirectString_Lambda_1034, String__TryGetFlatContentFromDirectString_Lambda_1037,
    String__TryGetFlatContentFromDirectString_Lambda_1040, String__VisitFlat_Lambda_1225,
    String__VisitFlat_Lambda_1231, String__VisitFlat_Lambda_1237, String__VisitFlat_Lambda_1242,
    String__VisitFlat_Lambda_1247, String__VisitFlat_Lambda_1252, String__VisitFlat_Lambda_1256,
    String__WriteToFlat_Lambda_821, String__WriteToFlat_Lambda_828, String__WriteToFlat_Lambda_835,
    String__WriteToFlat_Lambda_841, String__WriteToFlat_Lambda_847, String__WriteToFlat_Lambda_910,
    String__WriteToFlat_Lambda_917, WriteNonConsToFlat2_Lambda_940, WriteNonConsToFlat2_Lambda_944,
    WriteNonConsToFlat2_Lambda_948, WriteNonConsToFlat2_Lambda_952, WriteNonConsToFlat2_Lambda_956,
    WriteNonConsToFlat2_Lambda_962, WriteNonConsToFlat2_Lambda_967,
};
use crate::src::objects::string_comparator::StringComparator_State;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_29633<T0, T1, T2, T3, T4, T5, T6> {
    pub base_Lambda: T0,
    pub base_Lambda_: T1,
    pub base_Lambda__: T2,
    pub base_Lambda___: T3,
    pub base_Lambda____: T4,
    pub base_Lambda_____: T5,
    pub _of: std::marker::PhantomData<T6>,
}

pub type Overload_Lambda_Lambda_13e6 = absl_Overload_29633<
    Heap_ReportStatsAsCrashKeys_Lambda_5147,
    Heap_ReportStatsAsCrashKeys_Lambda_5164,
    Heap_ReportStatsAsCrashKeys_Lambda_5171,
    Heap_ReportStatsAsCrashKeys_Lambda_5178,
    Heap_ReportStatsAsCrashKeys_Lambda_5182,
    Heap_ReportStatsAsCrashKeys_Lambda_5186,
    Heap_ReportStatsAsCrashKeys_Lambda_5190,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_7a49b<T0, T1> {
    pub base_Lambda: T0,
    pub base_Lambda_: T1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_3e96d<T0, T1, T2, T3, T4, T5, T6> {
    pub base_Lambda: T0,
    pub base_Lambda_: T1,
    pub base_Lambda__: T2,
    pub base_Lambda___: T3,
    pub base_Lambda____: T4,
    pub _of: std::marker::PhantomData<(T5, T6)>,
}

pub type Overload_Lambda_Lambda_2a24 = absl_Overload_3e96d<
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2745<u8>,
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2748<u8>,
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2751<u8>,
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2754<u8>,
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2757<u8>,
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2763<u8>,
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2764<u8>,
>;

pub type Overload_Lambda_Lambda_6b78 = absl_Overload_3e96d<
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2745<u16>,
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2748<u16>,
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2751<u16>,
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2754<u16>,
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2757<u16>,
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2763<u16>,
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2764<u16>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload_Lambda_Lambda_Lambda {
    pub base_Lambda: IsFastKey_Lambda_582,
    pub base_Lambda_: IsFastKey_Lambda_586,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_567df<T0, T1, T2, T3, T4> {
    pub base_Lambda: T0,
    pub base_Lambda_: T1,
    pub base_Lambda__: T2,
    pub base_Lambda___: T3,
    pub _of: std::marker::PhantomData<T4>,
}

pub type Overload_Lambda_Lambda_3d9e = absl_Overload_567df<
    String__TryGetFlatContentFromDirectString_Lambda_1026,
    String__TryGetFlatContentFromDirectString_Lambda_1030,
    String__TryGetFlatContentFromDirectString_Lambda_1034,
    String__TryGetFlatContentFromDirectString_Lambda_1037,
    String__TryGetFlatContentFromDirectString_Lambda_1040,
>;

pub type Overload_Lambda_Lambda_e500 = absl_Overload_29633<
    String__VisitFlat_Lambda_1225<StringComparator_State, *const u32>,
    String__VisitFlat_Lambda_1231<StringComparator_State, *const u32>,
    String__VisitFlat_Lambda_1237<StringComparator_State, *const u32>,
    String__VisitFlat_Lambda_1242<StringComparator_State, *const u32>,
    String__VisitFlat_Lambda_1247<StringComparator_State>,
    String__VisitFlat_Lambda_1252<StringComparator_State>,
    String__VisitFlat_Lambda_1256<StringComparator_State>,
>;

pub type Overload_Lambda_Lambda_3b7c = absl_Overload_29633<
    String__VisitFlat_Lambda_1225<ContainsOnlyOneByteHelper, *mut u32>,
    String__VisitFlat_Lambda_1231<ContainsOnlyOneByteHelper, *mut u32>,
    String__VisitFlat_Lambda_1237<ContainsOnlyOneByteHelper, *mut u32>,
    String__VisitFlat_Lambda_1242<ContainsOnlyOneByteHelper, *mut u32>,
    String__VisitFlat_Lambda_1247<ContainsOnlyOneByteHelper>,
    String__VisitFlat_Lambda_1252<ContainsOnlyOneByteHelper>,
    String__VisitFlat_Lambda_1256<ContainsOnlyOneByteHelper>,
>;

pub type Overload_Lambda_Lambda_08a6 = absl_Overload_29633<
    String__VisitFlat_Lambda_1225<StringCharacterStream, *const u32>,
    String__VisitFlat_Lambda_1231<StringCharacterStream, *const u32>,
    String__VisitFlat_Lambda_1237<StringCharacterStream, *const u32>,
    String__VisitFlat_Lambda_1242<StringCharacterStream, *const u32>,
    String__VisitFlat_Lambda_1247<StringCharacterStream>,
    String__VisitFlat_Lambda_1252<StringCharacterStream>,
    String__VisitFlat_Lambda_1256<StringCharacterStream>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_66449<T0, T1, T2, T3, T4, T5, T6> {
    pub base_Lambda: T0,
    pub base_Lambda_: T1,
    pub base_Lambda__: T2,
    pub base_Lambda___: T3,
    pub base_Lambda____: T4,
    pub base_Lambda_____: T5,
    pub base_Lambda______: T6,
}

pub type Overload_Lambda_Lambda_0619 = absl_Overload_66449<
    String__IsEqualToImpl_Lambda_771<2, i8>,
    String__IsEqualToImpl_Lambda_775<2, i8>,
    String__IsEqualToImpl_Lambda_779<2, i8>,
    String__IsEqualToImpl_Lambda_782<2, i8>,
    String__IsEqualToImpl_Lambda_785<2, i8>,
    String__IsEqualToImpl_Lambda_790<2, i8>,
    String__IsEqualToImpl_Lambda_798<2, i8>,
>;

pub type Overload_Lambda_Lambda_052c = absl_Overload_66449<
    String__IsEqualToImpl_Lambda_771<2, u16>,
    String__IsEqualToImpl_Lambda_775<2, u16>,
    String__IsEqualToImpl_Lambda_779<2, u16>,
    String__IsEqualToImpl_Lambda_782<2, u16>,
    String__IsEqualToImpl_Lambda_785<2, u16>,
    String__IsEqualToImpl_Lambda_790<2, u16>,
    String__IsEqualToImpl_Lambda_798<2, u16>,
>;

pub type Overload_Lambda_Lambda_73b3 = absl_Overload_66449<
    String__IsEqualToImpl_Lambda_771<0, u16>,
    String__IsEqualToImpl_Lambda_775<0, u16>,
    String__IsEqualToImpl_Lambda_779<0, u16>,
    String__IsEqualToImpl_Lambda_782<0, u16>,
    String__IsEqualToImpl_Lambda_785<0, u16>,
    String__IsEqualToImpl_Lambda_790<0, u16>,
    String__IsEqualToImpl_Lambda_798<0, u16>,
>;

pub type Overload_Lambda_Lambda_957e = absl_Overload_66449<
    String__IsEqualToImpl_Lambda_771<0, i8>,
    String__IsEqualToImpl_Lambda_775<0, i8>,
    String__IsEqualToImpl_Lambda_779<0, i8>,
    String__IsEqualToImpl_Lambda_782<0, i8>,
    String__IsEqualToImpl_Lambda_785<0, i8>,
    String__IsEqualToImpl_Lambda_790<0, i8>,
    String__IsEqualToImpl_Lambda_798<0, i8>,
>;

pub type Overload_Lambda_Lambda_79c0 = absl_Overload_66449<
    String__IsEqualToImpl_Lambda_771<1, i8>,
    String__IsEqualToImpl_Lambda_775<1, i8>,
    String__IsEqualToImpl_Lambda_779<1, i8>,
    String__IsEqualToImpl_Lambda_782<1, i8>,
    String__IsEqualToImpl_Lambda_785<1, i8>,
    String__IsEqualToImpl_Lambda_790<1, i8>,
    String__IsEqualToImpl_Lambda_798<1, i8>,
>;

pub type Overload_Lambda_Lambda_6d7b = absl_Overload_66449<
    String__IsEqualToImpl_Lambda_771<0, u8>,
    String__IsEqualToImpl_Lambda_775<0, u8>,
    String__IsEqualToImpl_Lambda_779<0, u8>,
    String__IsEqualToImpl_Lambda_782<0, u8>,
    String__IsEqualToImpl_Lambda_785<0, u8>,
    String__IsEqualToImpl_Lambda_790<0, u8>,
    String__IsEqualToImpl_Lambda_798<0, u8>,
>;

pub type Overload_Lambda_Lambda_3454 = absl_Overload_66449<
    String__IsEqualToImpl_Lambda_771<2, u8>,
    String__IsEqualToImpl_Lambda_775<2, u8>,
    String__IsEqualToImpl_Lambda_779<2, u8>,
    String__IsEqualToImpl_Lambda_782<2, u8>,
    String__IsEqualToImpl_Lambda_785<2, u8>,
    String__IsEqualToImpl_Lambda_790<2, u8>,
    String__IsEqualToImpl_Lambda_798<2, u8>,
>;

pub type Overload_Lambda_Lambda_984f = absl_Overload_567df<
    String__AddressOfCharacterAt_Lambda_2453,
    String__AddressOfCharacterAt_Lambda_2457,
    String__AddressOfCharacterAt_Lambda_2461,
    String__AddressOfCharacterAt_Lambda_2465,
    String__AddressOfCharacterAt_Lambda_2469,
>;

pub type Overload_Lambda_Lambda_2ae9 = absl_Overload_66449<
    String__WriteToFlat_Lambda_821<u8>,
    String__WriteToFlat_Lambda_828<u8>,
    String__WriteToFlat_Lambda_835<u8>,
    String__WriteToFlat_Lambda_841<u8>,
    String__WriteToFlat_Lambda_847<u8>,
    String__WriteToFlat_Lambda_910<u8>,
    String__WriteToFlat_Lambda_917<u8>,
>;

pub type Overload_Lambda_Lambda_9449 = absl_Overload_66449<
    String__WriteToFlat_Lambda_821<u16>,
    String__WriteToFlat_Lambda_828<u16>,
    String__WriteToFlat_Lambda_835<u16>,
    String__WriteToFlat_Lambda_841<u16>,
    String__WriteToFlat_Lambda_847<u16>,
    String__WriteToFlat_Lambda_910<u16>,
    String__WriteToFlat_Lambda_917<u16>,
>;

pub type Overload_Lambda_Lambda_6273 = absl_Overload_29633<
    WriteNonConsToFlat2_Lambda_940<u8>,
    WriteNonConsToFlat2_Lambda_944<u8>,
    WriteNonConsToFlat2_Lambda_948<u8>,
    WriteNonConsToFlat2_Lambda_952<u8>,
    WriteNonConsToFlat2_Lambda_956<u8>,
    WriteNonConsToFlat2_Lambda_962<u8>,
    WriteNonConsToFlat2_Lambda_967<u8>,
>;

pub type Overload_Lambda_Lambda_4747 = absl_Overload_29633<
    WriteNonConsToFlat2_Lambda_940<u16>,
    WriteNonConsToFlat2_Lambda_944<u16>,
    WriteNonConsToFlat2_Lambda_948<u16>,
    WriteNonConsToFlat2_Lambda_952<u16>,
    WriteNonConsToFlat2_Lambda_956<u16>,
    WriteNonConsToFlat2_Lambda_962<u16>,
    WriteNonConsToFlat2_Lambda_967<u16>,
>;

impl Overload_Lambda_Lambda_13e6 {
    /// For historical reasons we want to support use that looks like a function
    /// call:
    ///
    ///     absl::Overload(lambda_1, lambda_2)
    ///
    /// This works automatically in C++20 because we have support for parenthesized
    /// aggregate initialization. Before then we must provide a constructor that
    /// makes this work.
    ///
    #[inline]
    pub unsafe fn new(
        ts: Heap_ReportStatsAsCrashKeys_Lambda_5147,
        ts_2: Heap_ReportStatsAsCrashKeys_Lambda_5164,
        ts_3: Heap_ReportStatsAsCrashKeys_Lambda_5171,
        ts_4: Heap_ReportStatsAsCrashKeys_Lambda_5178,
        ts_5: Heap_ReportStatsAsCrashKeys_Lambda_5182,
        ts_6: Heap_ReportStatsAsCrashKeys_Lambda_5186,
        ts_7: Heap_ReportStatsAsCrashKeys_Lambda_5190,
    ) -> Self {
        Self {
            base_Lambda: ts,
            base_Lambda_: ts_2,
            base_Lambda__: ts_3,
            base_Lambda___: ts_4,
            base_Lambda____: ts_5,
            base_Lambda_____: ts_6,
            _of: std::marker::PhantomData,
        }
    }
}

impl<T0: Copy, T1: Copy> absl_Overload_7a49b<T0, T1> {
    #[inline]
    pub unsafe fn new(ts: T0, ts_2: T1) -> Self { Self { base_Lambda: ts, base_Lambda_: ts_2 } }
}

impl<T: Copy>
    absl_Overload_3e96d<
        FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2745<T>,
        FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2748<T>,
        FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2751<T>,
        FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2754<T>,
        FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2757<T>,
        FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2763<T>,
        FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2764<T>,
    >
{
    #[inline]
    pub unsafe fn new(
        ts: FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2745<T>,
        ts_2: FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2748<T>,
        ts_3: FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2751<T>,
        ts_4: FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2754<T>,
        ts_5: FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2757<T>,
        ts_6: FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2763<T>,
        ts_7: FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2764<T>,
    ) -> Self {
        Self {
            base_Lambda: ts,
            base_Lambda_: ts_2,
            base_Lambda__: ts_3,
            base_Lambda___: ts_4,
            base_Lambda____: ts_5,
            _of: std::marker::PhantomData,
        }
    }
}

impl Overload_Lambda_Lambda_Lambda {
    #[inline]
    pub unsafe fn new(ts: IsFastKey_Lambda_582, ts_2: IsFastKey_Lambda_586, ts_3: IsFastKey_Lambda_590) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl<T0: Copy, T1: Copy, T2: Copy, T3: Copy, T4: Copy> absl_Overload_567df<T0, T1, T2, T3, T4> {
    #[inline]
    pub unsafe fn new(ts: T0, ts_2: T1, ts_3: T2, ts_4: T3, ts_5: T4) -> Self {
        Self {
            base_Lambda: ts,
            base_Lambda_: ts_2,
            base_Lambda__: ts_3,
            base_Lambda___: ts_4,
            _of: std::marker::PhantomData,
        }
    }
}

impl<T0: Copy, T1: Copy, T2: Copy, T3: Copy, T4: Copy, T5: Copy, T6: Copy>
    absl_Overload_29633<T0, T1, T2, T3, T4, T5, T6>
{
    #[inline]
    pub unsafe fn ctor(this: *mut Self, ts: T0, ts_2: T1, ts_3: T2, ts_4: T3, ts_5: T4, ts_6: T5, ts_7: T6) {
        *(this as *mut T0) = ts;
        (*this).base_Lambda_ = ts_2;
        (*this).base_Lambda__ = ts_3;
        (*this).base_Lambda___ = ts_4;
        (*this).base_Lambda____ = ts_5;
        (*this).base_Lambda_____ = ts_6;
    }
}

impl<T0: Copy, T1: Copy, T2: Copy, T3: Copy, T4: Copy, T5: Copy, T6: Copy>
    absl_Overload_66449<T0, T1, T2, T3, T4, T5, T6>
{
    #[inline]
    pub unsafe fn ctor(this: *mut Self, ts: T0, ts_2: T1, ts_3: T2, ts_4: T3, ts_5: T4, ts_6: T5, ts_7: T6) {
        *(this as *mut T0) = ts;
        (*this).base_Lambda_ = ts_2;
        (*this).base_Lambda__ = ts_3;
        (*this).base_Lambda___ = ts_4;
        (*this).base_Lambda____ = ts_5;
        (*this).base_Lambda_____ = ts_6;
        (*this).base_Lambda______ = ts_7;
    }
}
