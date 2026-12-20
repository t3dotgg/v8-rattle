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

use crate::src::heap::heap::{
    Heap_ReportStatsAsCrashKeys_Lambda_5147, Heap_ReportStatsAsCrashKeys_Lambda_5164,
    Heap_ReportStatsAsCrashKeys_Lambda_5171, Heap_ReportStatsAsCrashKeys_Lambda_5178,
    Heap_ReportStatsAsCrashKeys_Lambda_5182, Heap_ReportStatsAsCrashKeys_Lambda_5186,
    Heap_ReportStatsAsCrashKeys_Lambda_5190, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_01a33,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_083c3, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_0b7cd,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_109d1, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_17645,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_1d163, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_234dd,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_2366b, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_24932,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_32e7e, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_3386d,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_3462e, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_3f062,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_48102, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_49a5a,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_57e95, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_59493,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_5c681, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_620e6,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_629d8, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_687a7,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_72ab7, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_78852,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_7b3c8, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_7c852,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_7ee4f, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8304d,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8a714, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8c57f,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8dbd6, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_92250,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_94f67, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9632d,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_96624, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_97d04,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_99fd7, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9b5e4,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9e52a, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9f781,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9f95a, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_a00a5,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_a181f, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ab4fb,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_abfd0, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ba57f,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c2e88, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c42bb,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c50a1, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c5627,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ce324, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_d1d7f,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_dc15b, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_de03c,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_e2e67, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ecb24,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ee4f5, internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_f4a0d,
    internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_fa8c9,
};
use crate::src::json::json_stringifier::{
    FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2745,
    FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2748,
    FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2751,
    FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2754,
    FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2757,
    FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2763,
    FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2764,
    FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2745,
    FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2748,
    FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2751,
    FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2754,
    FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2757,
    FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2763,
    FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2764, IsFastKey_Lambda_582, IsFastKey_Lambda_586,
    IsFastKey_Lambda_590,
};
use crate::src::objects::string::{
    String__AddressOfCharacterAt_Lambda_2453, String__AddressOfCharacterAt_Lambda_2457,
    String__AddressOfCharacterAt_Lambda_2461, String__AddressOfCharacterAt_Lambda_2465,
    String__AddressOfCharacterAt_Lambda_2469, String__IsEqualToImpl_0_i8_Lambda_771,
    String__IsEqualToImpl_0_i8_Lambda_775, String__IsEqualToImpl_0_i8_Lambda_779,
    String__IsEqualToImpl_0_i8_Lambda_782, String__IsEqualToImpl_0_i8_Lambda_785,
    String__IsEqualToImpl_0_i8_Lambda_790, String__IsEqualToImpl_0_i8_Lambda_798,
    String__IsEqualToImpl_0_u16_Lambda_771, String__IsEqualToImpl_0_u16_Lambda_775,
    String__IsEqualToImpl_0_u16_Lambda_779, String__IsEqualToImpl_0_u16_Lambda_782,
    String__IsEqualToImpl_0_u16_Lambda_785, String__IsEqualToImpl_0_u16_Lambda_790,
    String__IsEqualToImpl_0_u16_Lambda_798, String__IsEqualToImpl_0_u8_Lambda_771,
    String__IsEqualToImpl_0_u8_Lambda_775, String__IsEqualToImpl_0_u8_Lambda_779,
    String__IsEqualToImpl_0_u8_Lambda_782, String__IsEqualToImpl_0_u8_Lambda_785,
    String__IsEqualToImpl_0_u8_Lambda_790, String__IsEqualToImpl_0_u8_Lambda_798,
    String__IsEqualToImpl_1_i8_Lambda_771, String__IsEqualToImpl_1_i8_Lambda_775,
    String__IsEqualToImpl_1_i8_Lambda_779, String__IsEqualToImpl_1_i8_Lambda_782,
    String__IsEqualToImpl_1_i8_Lambda_785, String__IsEqualToImpl_1_i8_Lambda_790,
    String__IsEqualToImpl_1_i8_Lambda_798, String__IsEqualToImpl_2_i8_Lambda_771,
    String__IsEqualToImpl_2_i8_Lambda_775, String__IsEqualToImpl_2_i8_Lambda_779,
    String__IsEqualToImpl_2_i8_Lambda_782, String__IsEqualToImpl_2_i8_Lambda_785,
    String__IsEqualToImpl_2_i8_Lambda_790, String__IsEqualToImpl_2_i8_Lambda_798,
    String__IsEqualToImpl_2_u16_Lambda_771, String__IsEqualToImpl_2_u16_Lambda_775,
    String__IsEqualToImpl_2_u16_Lambda_779, String__IsEqualToImpl_2_u16_Lambda_782,
    String__IsEqualToImpl_2_u16_Lambda_785, String__IsEqualToImpl_2_u16_Lambda_790,
    String__IsEqualToImpl_2_u16_Lambda_798, String__IsEqualToImpl_2_u8_Lambda_771,
    String__IsEqualToImpl_2_u8_Lambda_775, String__IsEqualToImpl_2_u8_Lambda_779,
    String__IsEqualToImpl_2_u8_Lambda_782, String__IsEqualToImpl_2_u8_Lambda_785,
    String__IsEqualToImpl_2_u8_Lambda_790, String__IsEqualToImpl_2_u8_Lambda_798,
    String__TryGetFlatContentFromDirectString_Lambda_1026, String__TryGetFlatContentFromDirectString_Lambda_1030,
    String__TryGetFlatContentFromDirectString_Lambda_1034, String__TryGetFlatContentFromDirectString_Lambda_1037,
    String__TryGetFlatContentFromDirectString_Lambda_1040, String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1225,
    String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1231, String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1237,
    String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1242, String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1247,
    String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1252, String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1256,
    String__VisitFlat_State_Lambda_1225, String__VisitFlat_State_Lambda_1231, String__VisitFlat_State_Lambda_1237,
    String__VisitFlat_State_Lambda_1242, String__VisitFlat_State_Lambda_1247, String__VisitFlat_State_Lambda_1252,
    String__VisitFlat_State_Lambda_1256, String__VisitFlat_StringCharacterStream_Lambda_1225,
    String__VisitFlat_StringCharacterStream_Lambda_1231, String__VisitFlat_StringCharacterStream_Lambda_1237,
    String__VisitFlat_StringCharacterStream_Lambda_1242, String__VisitFlat_StringCharacterStream_Lambda_1247,
    String__VisitFlat_StringCharacterStream_Lambda_1252, String__VisitFlat_StringCharacterStream_Lambda_1256,
    String__WriteToFlat_u16_Lambda_821, String__WriteToFlat_u16_Lambda_828, String__WriteToFlat_u16_Lambda_835,
    String__WriteToFlat_u16_Lambda_841, String__WriteToFlat_u16_Lambda_847, String__WriteToFlat_u16_Lambda_910,
    String__WriteToFlat_u16_Lambda_917, String__WriteToFlat_u8_Lambda_821, String__WriteToFlat_u8_Lambda_828,
    String__WriteToFlat_u8_Lambda_835, String__WriteToFlat_u8_Lambda_841, String__WriteToFlat_u8_Lambda_847,
    String__WriteToFlat_u8_Lambda_910, String__WriteToFlat_u8_Lambda_917, WriteNonConsToFlat2_u16_Lambda_940,
    WriteNonConsToFlat2_u16_Lambda_944, WriteNonConsToFlat2_u16_Lambda_948, WriteNonConsToFlat2_u16_Lambda_952,
    WriteNonConsToFlat2_u16_Lambda_956, WriteNonConsToFlat2_u16_Lambda_962, WriteNonConsToFlat2_u16_Lambda_967,
    WriteNonConsToFlat2_u8_Lambda_940, WriteNonConsToFlat2_u8_Lambda_944, WriteNonConsToFlat2_u8_Lambda_948,
    WriteNonConsToFlat2_u8_Lambda_952, WriteNonConsToFlat2_u8_Lambda_956, WriteNonConsToFlat2_u8_Lambda_962,
    WriteNonConsToFlat2_u8_Lambda_967,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload_Lambda_Lambda_13e6 {
    pub base_Lambda: Heap_ReportStatsAsCrashKeys_Lambda_5147,
    pub base_Lambda_: Heap_ReportStatsAsCrashKeys_Lambda_5164,
    pub base_Lambda__: Heap_ReportStatsAsCrashKeys_Lambda_5171,
    pub base_Lambda___: Heap_ReportStatsAsCrashKeys_Lambda_5178,
    pub base_Lambda____: Heap_ReportStatsAsCrashKeys_Lambda_5182,
    pub base_Lambda_____: Heap_ReportStatsAsCrashKeys_Lambda_5186,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_7b429 {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ab4fb,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_97d04,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_e8fda {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_96624,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8c57f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_31d68 {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_92250,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_57e95,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_43c40 {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_f4a0d,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9e52a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_278ab {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_de03c,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9f95a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_cb342 {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_620e6,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_629d8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_cffc9 {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_78852,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_3462e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_7ca2c {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_01a33,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c50a1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_94c8d {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_5c681,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_24932,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_03411 {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_17645,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_e2e67,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_e5e3d {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_7c852,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8304d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_054ec {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8a714,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_a00a5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_55275 {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ce324,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_fa8c9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_8beb9 {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9632d,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ecb24,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_8b142 {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c5627,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8dbd6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_18e70 {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_d1d7f,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_3f062,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_76047 {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_48102,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_72ab7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_ea6dc {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c2e88,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_49a5a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_65ee1 {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_1d163,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_32e7e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_b9e64 {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_2366b,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_234dd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_ca4bf {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_0b7cd,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c42bb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_aca73 {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_dc15b,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_3386d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_bc8cb {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_59493,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_abfd0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_2b8e5 {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_99fd7,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_7ee4f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_6bb91 {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9f781,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_a181f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_b1215 {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_109d1,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_687a7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_7522e {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_083c3,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_94f67,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_e9514 {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ba57f,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9b5e4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_Overload_Lambda_Lambda_1a9fd {
    pub base_Lambda: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ee4f5,
    pub base_Lambda_: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_7b3c8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload_Lambda_Lambda_2a24 {
    pub base_Lambda: FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2745,
    pub base_Lambda_: FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2748,
    pub base_Lambda__: FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2751,
    pub base_Lambda___: FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2754,
    pub base_Lambda____: FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2757,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload_Lambda_Lambda_6b78 {
    pub base_Lambda: FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2745,
    pub base_Lambda_: FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2748,
    pub base_Lambda__: FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2751,
    pub base_Lambda___: FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2754,
    pub base_Lambda____: FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2757,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload_Lambda_Lambda_Lambda {
    pub base_Lambda: IsFastKey_Lambda_582,
    pub base_Lambda_: IsFastKey_Lambda_586,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload_Lambda_Lambda_3d9e {
    pub base_Lambda: String__TryGetFlatContentFromDirectString_Lambda_1026,
    pub base_Lambda_: String__TryGetFlatContentFromDirectString_Lambda_1030,
    pub base_Lambda__: String__TryGetFlatContentFromDirectString_Lambda_1034,
    pub base_Lambda___: String__TryGetFlatContentFromDirectString_Lambda_1037,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload_Lambda_Lambda_e500 {
    pub base_Lambda: String__VisitFlat_State_Lambda_1225,
    pub base_Lambda_: String__VisitFlat_State_Lambda_1231,
    pub base_Lambda__: String__VisitFlat_State_Lambda_1237,
    pub base_Lambda___: String__VisitFlat_State_Lambda_1242,
    pub base_Lambda____: String__VisitFlat_State_Lambda_1247,
    pub base_Lambda_____: String__VisitFlat_State_Lambda_1252,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload_Lambda_Lambda_3b7c {
    pub base_Lambda: String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1225,
    pub base_Lambda_: String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1231,
    pub base_Lambda__: String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1237,
    pub base_Lambda___: String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1242,
    pub base_Lambda____: String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1247,
    pub base_Lambda_____: String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1252,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload_Lambda_Lambda_08a6 {
    pub base_Lambda: String__VisitFlat_StringCharacterStream_Lambda_1225,
    pub base_Lambda_: String__VisitFlat_StringCharacterStream_Lambda_1231,
    pub base_Lambda__: String__VisitFlat_StringCharacterStream_Lambda_1237,
    pub base_Lambda___: String__VisitFlat_StringCharacterStream_Lambda_1242,
    pub base_Lambda____: String__VisitFlat_StringCharacterStream_Lambda_1247,
    pub base_Lambda_____: String__VisitFlat_StringCharacterStream_Lambda_1252,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload_Lambda_Lambda_0619 {
    pub base_Lambda: String__IsEqualToImpl_2_i8_Lambda_771,
    pub base_Lambda_: String__IsEqualToImpl_2_i8_Lambda_775,
    pub base_Lambda__: String__IsEqualToImpl_2_i8_Lambda_779,
    pub base_Lambda___: String__IsEqualToImpl_2_i8_Lambda_782,
    pub base_Lambda____: String__IsEqualToImpl_2_i8_Lambda_785,
    pub base_Lambda_____: String__IsEqualToImpl_2_i8_Lambda_790,
    pub base_Lambda______: String__IsEqualToImpl_2_i8_Lambda_798,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload_Lambda_Lambda_052c {
    pub base_Lambda: String__IsEqualToImpl_2_u16_Lambda_771,
    pub base_Lambda_: String__IsEqualToImpl_2_u16_Lambda_775,
    pub base_Lambda__: String__IsEqualToImpl_2_u16_Lambda_779,
    pub base_Lambda___: String__IsEqualToImpl_2_u16_Lambda_782,
    pub base_Lambda____: String__IsEqualToImpl_2_u16_Lambda_785,
    pub base_Lambda_____: String__IsEqualToImpl_2_u16_Lambda_790,
    pub base_Lambda______: String__IsEqualToImpl_2_u16_Lambda_798,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload_Lambda_Lambda_73b3 {
    pub base_Lambda: String__IsEqualToImpl_0_u16_Lambda_771,
    pub base_Lambda_: String__IsEqualToImpl_0_u16_Lambda_775,
    pub base_Lambda__: String__IsEqualToImpl_0_u16_Lambda_779,
    pub base_Lambda___: String__IsEqualToImpl_0_u16_Lambda_782,
    pub base_Lambda____: String__IsEqualToImpl_0_u16_Lambda_785,
    pub base_Lambda_____: String__IsEqualToImpl_0_u16_Lambda_790,
    pub base_Lambda______: String__IsEqualToImpl_0_u16_Lambda_798,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload_Lambda_Lambda_957e {
    pub base_Lambda: String__IsEqualToImpl_0_i8_Lambda_771,
    pub base_Lambda_: String__IsEqualToImpl_0_i8_Lambda_775,
    pub base_Lambda__: String__IsEqualToImpl_0_i8_Lambda_779,
    pub base_Lambda___: String__IsEqualToImpl_0_i8_Lambda_782,
    pub base_Lambda____: String__IsEqualToImpl_0_i8_Lambda_785,
    pub base_Lambda_____: String__IsEqualToImpl_0_i8_Lambda_790,
    pub base_Lambda______: String__IsEqualToImpl_0_i8_Lambda_798,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload_Lambda_Lambda_79c0 {
    pub base_Lambda: String__IsEqualToImpl_1_i8_Lambda_771,
    pub base_Lambda_: String__IsEqualToImpl_1_i8_Lambda_775,
    pub base_Lambda__: String__IsEqualToImpl_1_i8_Lambda_779,
    pub base_Lambda___: String__IsEqualToImpl_1_i8_Lambda_782,
    pub base_Lambda____: String__IsEqualToImpl_1_i8_Lambda_785,
    pub base_Lambda_____: String__IsEqualToImpl_1_i8_Lambda_790,
    pub base_Lambda______: String__IsEqualToImpl_1_i8_Lambda_798,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload_Lambda_Lambda_6d7b {
    pub base_Lambda: String__IsEqualToImpl_0_u8_Lambda_771,
    pub base_Lambda_: String__IsEqualToImpl_0_u8_Lambda_775,
    pub base_Lambda__: String__IsEqualToImpl_0_u8_Lambda_779,
    pub base_Lambda___: String__IsEqualToImpl_0_u8_Lambda_782,
    pub base_Lambda____: String__IsEqualToImpl_0_u8_Lambda_785,
    pub base_Lambda_____: String__IsEqualToImpl_0_u8_Lambda_790,
    pub base_Lambda______: String__IsEqualToImpl_0_u8_Lambda_798,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload_Lambda_Lambda_3454 {
    pub base_Lambda: String__IsEqualToImpl_2_u8_Lambda_771,
    pub base_Lambda_: String__IsEqualToImpl_2_u8_Lambda_775,
    pub base_Lambda__: String__IsEqualToImpl_2_u8_Lambda_779,
    pub base_Lambda___: String__IsEqualToImpl_2_u8_Lambda_782,
    pub base_Lambda____: String__IsEqualToImpl_2_u8_Lambda_785,
    pub base_Lambda_____: String__IsEqualToImpl_2_u8_Lambda_790,
    pub base_Lambda______: String__IsEqualToImpl_2_u8_Lambda_798,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload_Lambda_Lambda_984f {
    pub base_Lambda: String__AddressOfCharacterAt_Lambda_2453,
    pub base_Lambda_: String__AddressOfCharacterAt_Lambda_2457,
    pub base_Lambda__: String__AddressOfCharacterAt_Lambda_2461,
    pub base_Lambda___: String__AddressOfCharacterAt_Lambda_2465,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload_Lambda_Lambda_2ae9 {
    pub base_Lambda: String__WriteToFlat_u8_Lambda_821,
    pub base_Lambda_: String__WriteToFlat_u8_Lambda_828,
    pub base_Lambda__: String__WriteToFlat_u8_Lambda_835,
    pub base_Lambda___: String__WriteToFlat_u8_Lambda_841,
    pub base_Lambda____: String__WriteToFlat_u8_Lambda_847,
    pub base_Lambda_____: String__WriteToFlat_u8_Lambda_910,
    pub base_Lambda______: String__WriteToFlat_u8_Lambda_917,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload_Lambda_Lambda_9449 {
    pub base_Lambda: String__WriteToFlat_u16_Lambda_821,
    pub base_Lambda_: String__WriteToFlat_u16_Lambda_828,
    pub base_Lambda__: String__WriteToFlat_u16_Lambda_835,
    pub base_Lambda___: String__WriteToFlat_u16_Lambda_841,
    pub base_Lambda____: String__WriteToFlat_u16_Lambda_847,
    pub base_Lambda_____: String__WriteToFlat_u16_Lambda_910,
    pub base_Lambda______: String__WriteToFlat_u16_Lambda_917,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload_Lambda_Lambda_6273 {
    pub base_Lambda: WriteNonConsToFlat2_u8_Lambda_940,
    pub base_Lambda_: WriteNonConsToFlat2_u8_Lambda_944,
    pub base_Lambda__: WriteNonConsToFlat2_u8_Lambda_948,
    pub base_Lambda___: WriteNonConsToFlat2_u8_Lambda_952,
    pub base_Lambda____: WriteNonConsToFlat2_u8_Lambda_956,
    pub base_Lambda_____: WriteNonConsToFlat2_u8_Lambda_962,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Overload_Lambda_Lambda_4747 {
    pub base_Lambda: WriteNonConsToFlat2_u16_Lambda_940,
    pub base_Lambda_: WriteNonConsToFlat2_u16_Lambda_944,
    pub base_Lambda__: WriteNonConsToFlat2_u16_Lambda_948,
    pub base_Lambda___: WriteNonConsToFlat2_u16_Lambda_952,
    pub base_Lambda____: WriteNonConsToFlat2_u16_Lambda_956,
    pub base_Lambda_____: WriteNonConsToFlat2_u16_Lambda_962,
}

impl Overload_Lambda_Lambda_13e6 {
    // For historical reasons we want to support use that looks like a function
    // call:
    //
    //     absl::Overload(lambda_1, lambda_2)
    //
    // This works automatically in C++20 because we have support for parenthesized
    // aggregate initialization. Before then we must provide a constructor that
    // makes this work.
    //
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
        }
    }
}

impl absl_Overload_Lambda_Lambda_7b429 {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ab4fb,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_97d04,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_e8fda {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_96624,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8c57f,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_31d68 {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_92250,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_57e95,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_43c40 {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_f4a0d,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9e52a,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_278ab {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_de03c,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9f95a,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_cb342 {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_620e6,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_629d8,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_cffc9 {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_78852,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_3462e,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_7ca2c {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_01a33,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c50a1,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_94c8d {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_5c681,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_24932,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_03411 {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_17645,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_e2e67,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_e5e3d {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_7c852,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8304d,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_054ec {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8a714,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_a00a5,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_55275 {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ce324,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_fa8c9,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_8beb9 {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9632d,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ecb24,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_8b142 {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c5627,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8dbd6,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_18e70 {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_d1d7f,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_3f062,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_76047 {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_48102,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_72ab7,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_ea6dc {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c2e88,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_49a5a,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_65ee1 {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_1d163,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_32e7e,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_b9e64 {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_2366b,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_234dd,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_ca4bf {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_0b7cd,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c42bb,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_aca73 {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_dc15b,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_3386d,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_bc8cb {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_59493,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_abfd0,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_2b8e5 {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_99fd7,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_7ee4f,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_6bb91 {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9f781,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_a181f,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_b1215 {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_109d1,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_687a7,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_7522e {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_083c3,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_94f67,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_e9514 {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ba57f,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9b5e4,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl absl_Overload_Lambda_Lambda_1a9fd {
    #[inline]
    pub unsafe fn new(
        ts: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ee4f5,
        ts_2: internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_7b3c8,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl Overload_Lambda_Lambda_2a24 {
    #[inline]
    pub unsafe fn new(
        ts: FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2745,
        ts_2: FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2748,
        ts_3: FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2751,
        ts_4: FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2754,
        ts_5: FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2757,
        ts_6: FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2763,
        ts_7: FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2764,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2, base_Lambda__: ts_3, base_Lambda___: ts_4, base_Lambda____: ts_5 }
    }
}

impl Overload_Lambda_Lambda_6b78 {
    #[inline]
    pub unsafe fn new(
        ts: FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2745,
        ts_2: FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2748,
        ts_3: FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2751,
        ts_4: FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2754,
        ts_5: FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2757,
        ts_6: FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2763,
        ts_7: FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2764,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2, base_Lambda__: ts_3, base_Lambda___: ts_4, base_Lambda____: ts_5 }
    }
}

impl Overload_Lambda_Lambda_Lambda {
    #[inline]
    pub unsafe fn new(ts: IsFastKey_Lambda_582, ts_2: IsFastKey_Lambda_586, ts_3: IsFastKey_Lambda_590) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2 }
    }
}

impl Overload_Lambda_Lambda_3d9e {
    #[inline]
    pub unsafe fn new(
        ts: String__TryGetFlatContentFromDirectString_Lambda_1026,
        ts_2: String__TryGetFlatContentFromDirectString_Lambda_1030,
        ts_3: String__TryGetFlatContentFromDirectString_Lambda_1034,
        ts_4: String__TryGetFlatContentFromDirectString_Lambda_1037,
        ts_5: String__TryGetFlatContentFromDirectString_Lambda_1040,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2, base_Lambda__: ts_3, base_Lambda___: ts_4 }
    }
}

impl Overload_Lambda_Lambda_3b7c {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        ts: String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1225,
        ts_2: String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1231,
        ts_3: String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1237,
        ts_4: String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1242,
        ts_5: String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1247,
        ts_6: String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1252,
        ts_7: String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1256,
    ) {
        *(this as *mut String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1225) = ts;
        (*this).base_Lambda_ = ts_2;
        (*this).base_Lambda__ = ts_3;
        (*this).base_Lambda___ = ts_4;
        (*this).base_Lambda____ = ts_5;
        (*this).base_Lambda_____ = ts_6;
    }
}

impl Overload_Lambda_Lambda_08a6 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        ts: String__VisitFlat_StringCharacterStream_Lambda_1225,
        ts_2: String__VisitFlat_StringCharacterStream_Lambda_1231,
        ts_3: String__VisitFlat_StringCharacterStream_Lambda_1237,
        ts_4: String__VisitFlat_StringCharacterStream_Lambda_1242,
        ts_5: String__VisitFlat_StringCharacterStream_Lambda_1247,
        ts_6: String__VisitFlat_StringCharacterStream_Lambda_1252,
        ts_7: String__VisitFlat_StringCharacterStream_Lambda_1256,
    ) {
        *(this as *mut String__VisitFlat_StringCharacterStream_Lambda_1225) = ts;
        (*this).base_Lambda_ = ts_2;
        (*this).base_Lambda__ = ts_3;
        (*this).base_Lambda___ = ts_4;
        (*this).base_Lambda____ = ts_5;
        (*this).base_Lambda_____ = ts_6;
    }
}

impl Overload_Lambda_Lambda_e500 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        ts: String__VisitFlat_State_Lambda_1225,
        ts_2: String__VisitFlat_State_Lambda_1231,
        ts_3: String__VisitFlat_State_Lambda_1237,
        ts_4: String__VisitFlat_State_Lambda_1242,
        ts_5: String__VisitFlat_State_Lambda_1247,
        ts_6: String__VisitFlat_State_Lambda_1252,
        ts_7: String__VisitFlat_State_Lambda_1256,
    ) {
        *(this as *mut String__VisitFlat_State_Lambda_1225) = ts;
        (*this).base_Lambda_ = ts_2;
        (*this).base_Lambda__ = ts_3;
        (*this).base_Lambda___ = ts_4;
        (*this).base_Lambda____ = ts_5;
        (*this).base_Lambda_____ = ts_6;
    }
}

impl Overload_Lambda_Lambda_052c {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        ts: String__IsEqualToImpl_2_u16_Lambda_771,
        ts_2: String__IsEqualToImpl_2_u16_Lambda_775,
        ts_3: String__IsEqualToImpl_2_u16_Lambda_779,
        ts_4: String__IsEqualToImpl_2_u16_Lambda_782,
        ts_5: String__IsEqualToImpl_2_u16_Lambda_785,
        ts_6: String__IsEqualToImpl_2_u16_Lambda_790,
        ts_7: String__IsEqualToImpl_2_u16_Lambda_798,
    ) {
        *(this as *mut String__IsEqualToImpl_2_u16_Lambda_771) = ts;
        (*this).base_Lambda_ = ts_2;
        (*this).base_Lambda__ = ts_3;
        (*this).base_Lambda___ = ts_4;
        (*this).base_Lambda____ = ts_5;
        (*this).base_Lambda_____ = ts_6;
        (*this).base_Lambda______ = ts_7;
    }
}

impl Overload_Lambda_Lambda_79c0 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        ts: String__IsEqualToImpl_1_i8_Lambda_771,
        ts_2: String__IsEqualToImpl_1_i8_Lambda_775,
        ts_3: String__IsEqualToImpl_1_i8_Lambda_779,
        ts_4: String__IsEqualToImpl_1_i8_Lambda_782,
        ts_5: String__IsEqualToImpl_1_i8_Lambda_785,
        ts_6: String__IsEqualToImpl_1_i8_Lambda_790,
        ts_7: String__IsEqualToImpl_1_i8_Lambda_798,
    ) {
        *(this as *mut String__IsEqualToImpl_1_i8_Lambda_771) = ts;
        (*this).base_Lambda_ = ts_2;
        (*this).base_Lambda__ = ts_3;
        (*this).base_Lambda___ = ts_4;
        (*this).base_Lambda____ = ts_5;
        (*this).base_Lambda_____ = ts_6;
        (*this).base_Lambda______ = ts_7;
    }
}

impl Overload_Lambda_Lambda_73b3 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        ts: String__IsEqualToImpl_0_u16_Lambda_771,
        ts_2: String__IsEqualToImpl_0_u16_Lambda_775,
        ts_3: String__IsEqualToImpl_0_u16_Lambda_779,
        ts_4: String__IsEqualToImpl_0_u16_Lambda_782,
        ts_5: String__IsEqualToImpl_0_u16_Lambda_785,
        ts_6: String__IsEqualToImpl_0_u16_Lambda_790,
        ts_7: String__IsEqualToImpl_0_u16_Lambda_798,
    ) {
        *(this as *mut String__IsEqualToImpl_0_u16_Lambda_771) = ts;
        (*this).base_Lambda_ = ts_2;
        (*this).base_Lambda__ = ts_3;
        (*this).base_Lambda___ = ts_4;
        (*this).base_Lambda____ = ts_5;
        (*this).base_Lambda_____ = ts_6;
        (*this).base_Lambda______ = ts_7;
    }
}

impl Overload_Lambda_Lambda_957e {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        ts: String__IsEqualToImpl_0_i8_Lambda_771,
        ts_2: String__IsEqualToImpl_0_i8_Lambda_775,
        ts_3: String__IsEqualToImpl_0_i8_Lambda_779,
        ts_4: String__IsEqualToImpl_0_i8_Lambda_782,
        ts_5: String__IsEqualToImpl_0_i8_Lambda_785,
        ts_6: String__IsEqualToImpl_0_i8_Lambda_790,
        ts_7: String__IsEqualToImpl_0_i8_Lambda_798,
    ) {
        *(this as *mut String__IsEqualToImpl_0_i8_Lambda_771) = ts;
        (*this).base_Lambda_ = ts_2;
        (*this).base_Lambda__ = ts_3;
        (*this).base_Lambda___ = ts_4;
        (*this).base_Lambda____ = ts_5;
        (*this).base_Lambda_____ = ts_6;
        (*this).base_Lambda______ = ts_7;
    }
}

impl Overload_Lambda_Lambda_3454 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        ts: String__IsEqualToImpl_2_u8_Lambda_771,
        ts_2: String__IsEqualToImpl_2_u8_Lambda_775,
        ts_3: String__IsEqualToImpl_2_u8_Lambda_779,
        ts_4: String__IsEqualToImpl_2_u8_Lambda_782,
        ts_5: String__IsEqualToImpl_2_u8_Lambda_785,
        ts_6: String__IsEqualToImpl_2_u8_Lambda_790,
        ts_7: String__IsEqualToImpl_2_u8_Lambda_798,
    ) {
        *(this as *mut String__IsEqualToImpl_2_u8_Lambda_771) = ts;
        (*this).base_Lambda_ = ts_2;
        (*this).base_Lambda__ = ts_3;
        (*this).base_Lambda___ = ts_4;
        (*this).base_Lambda____ = ts_5;
        (*this).base_Lambda_____ = ts_6;
        (*this).base_Lambda______ = ts_7;
    }
}

impl Overload_Lambda_Lambda_0619 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        ts: String__IsEqualToImpl_2_i8_Lambda_771,
        ts_2: String__IsEqualToImpl_2_i8_Lambda_775,
        ts_3: String__IsEqualToImpl_2_i8_Lambda_779,
        ts_4: String__IsEqualToImpl_2_i8_Lambda_782,
        ts_5: String__IsEqualToImpl_2_i8_Lambda_785,
        ts_6: String__IsEqualToImpl_2_i8_Lambda_790,
        ts_7: String__IsEqualToImpl_2_i8_Lambda_798,
    ) {
        *(this as *mut String__IsEqualToImpl_2_i8_Lambda_771) = ts;
        (*this).base_Lambda_ = ts_2;
        (*this).base_Lambda__ = ts_3;
        (*this).base_Lambda___ = ts_4;
        (*this).base_Lambda____ = ts_5;
        (*this).base_Lambda_____ = ts_6;
        (*this).base_Lambda______ = ts_7;
    }
}

impl Overload_Lambda_Lambda_6d7b {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        ts: String__IsEqualToImpl_0_u8_Lambda_771,
        ts_2: String__IsEqualToImpl_0_u8_Lambda_775,
        ts_3: String__IsEqualToImpl_0_u8_Lambda_779,
        ts_4: String__IsEqualToImpl_0_u8_Lambda_782,
        ts_5: String__IsEqualToImpl_0_u8_Lambda_785,
        ts_6: String__IsEqualToImpl_0_u8_Lambda_790,
        ts_7: String__IsEqualToImpl_0_u8_Lambda_798,
    ) {
        *(this as *mut String__IsEqualToImpl_0_u8_Lambda_771) = ts;
        (*this).base_Lambda_ = ts_2;
        (*this).base_Lambda__ = ts_3;
        (*this).base_Lambda___ = ts_4;
        (*this).base_Lambda____ = ts_5;
        (*this).base_Lambda_____ = ts_6;
        (*this).base_Lambda______ = ts_7;
    }
}

impl Overload_Lambda_Lambda_984f {
    #[inline]
    pub unsafe fn new(
        ts: String__AddressOfCharacterAt_Lambda_2453,
        ts_2: String__AddressOfCharacterAt_Lambda_2457,
        ts_3: String__AddressOfCharacterAt_Lambda_2461,
        ts_4: String__AddressOfCharacterAt_Lambda_2465,
        ts_5: String__AddressOfCharacterAt_Lambda_2469,
    ) -> Self {
        Self { base_Lambda: ts, base_Lambda_: ts_2, base_Lambda__: ts_3, base_Lambda___: ts_4 }
    }
}

impl Overload_Lambda_Lambda_2ae9 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        ts: String__WriteToFlat_u8_Lambda_821,
        ts_2: String__WriteToFlat_u8_Lambda_828,
        ts_3: String__WriteToFlat_u8_Lambda_835,
        ts_4: String__WriteToFlat_u8_Lambda_841,
        ts_5: String__WriteToFlat_u8_Lambda_847,
        ts_6: String__WriteToFlat_u8_Lambda_910,
        ts_7: String__WriteToFlat_u8_Lambda_917,
    ) {
        *(this as *mut String__WriteToFlat_u8_Lambda_821) = ts;
        (*this).base_Lambda_ = ts_2;
        (*this).base_Lambda__ = ts_3;
        (*this).base_Lambda___ = ts_4;
        (*this).base_Lambda____ = ts_5;
        (*this).base_Lambda_____ = ts_6;
        (*this).base_Lambda______ = ts_7;
    }
}

impl Overload_Lambda_Lambda_9449 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        ts: String__WriteToFlat_u16_Lambda_821,
        ts_2: String__WriteToFlat_u16_Lambda_828,
        ts_3: String__WriteToFlat_u16_Lambda_835,
        ts_4: String__WriteToFlat_u16_Lambda_841,
        ts_5: String__WriteToFlat_u16_Lambda_847,
        ts_6: String__WriteToFlat_u16_Lambda_910,
        ts_7: String__WriteToFlat_u16_Lambda_917,
    ) {
        *(this as *mut String__WriteToFlat_u16_Lambda_821) = ts;
        (*this).base_Lambda_ = ts_2;
        (*this).base_Lambda__ = ts_3;
        (*this).base_Lambda___ = ts_4;
        (*this).base_Lambda____ = ts_5;
        (*this).base_Lambda_____ = ts_6;
        (*this).base_Lambda______ = ts_7;
    }
}

impl Overload_Lambda_Lambda_6273 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        ts: WriteNonConsToFlat2_u8_Lambda_940,
        ts_2: WriteNonConsToFlat2_u8_Lambda_944,
        ts_3: WriteNonConsToFlat2_u8_Lambda_948,
        ts_4: WriteNonConsToFlat2_u8_Lambda_952,
        ts_5: WriteNonConsToFlat2_u8_Lambda_956,
        ts_6: WriteNonConsToFlat2_u8_Lambda_962,
        ts_7: WriteNonConsToFlat2_u8_Lambda_967,
    ) {
        *(this as *mut WriteNonConsToFlat2_u8_Lambda_940) = ts;
        (*this).base_Lambda_ = ts_2;
        (*this).base_Lambda__ = ts_3;
        (*this).base_Lambda___ = ts_4;
        (*this).base_Lambda____ = ts_5;
        (*this).base_Lambda_____ = ts_6;
    }
}

impl Overload_Lambda_Lambda_4747 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        ts: WriteNonConsToFlat2_u16_Lambda_940,
        ts_2: WriteNonConsToFlat2_u16_Lambda_944,
        ts_3: WriteNonConsToFlat2_u16_Lambda_948,
        ts_4: WriteNonConsToFlat2_u16_Lambda_952,
        ts_5: WriteNonConsToFlat2_u16_Lambda_956,
        ts_6: WriteNonConsToFlat2_u16_Lambda_962,
        ts_7: WriteNonConsToFlat2_u16_Lambda_967,
    ) {
        *(this as *mut WriteNonConsToFlat2_u16_Lambda_940) = ts;
        (*this).base_Lambda_ = ts_2;
        (*this).base_Lambda__ = ts_3;
        (*this).base_Lambda___ = ts_4;
        (*this).base_Lambda____ = ts_5;
        (*this).base_Lambda_____ = ts_6;
    }
}
