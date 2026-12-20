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
// From third_party/abseil-cpp/absl/base/fast_type_id.h

use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashStateBase_MixingHashState, MixingHashState};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastTypeTag {
    pub _empty: u8,
}

pub const kDummyVar: i8 = 0;

pub static FastTypeTag_Duration_kDummyVar_: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__ba8d0: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static FastTypeTag_bool_kDummyVar_: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__bb276: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__0bf3e: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__c9a5e: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__d9af2: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__a25c1: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__6d983: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__5dfdc: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__10fad: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__3eab0: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__cdd76: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__5b97b: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__ba6be: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__24003: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__08c00: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__21217: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__7091e: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__c1128: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__f4729: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__37eda: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__b908f: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__8773a: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__a828a: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__e6159: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__a26c0: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static FastTypeTag_TimeBudgetType_kDummyVar_: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__9e845: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__a823f: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__bac55: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__f9dcc: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__c9177: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__5c1f2: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__111fd: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__b783f: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__29da1: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__35ee7: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__0a32b: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__a5e78: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__79a46: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__f725e: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__4d64c: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__38841: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__017b8: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__46762: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__5b8fe: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__bb12e: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__e8514: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__2a122: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__8df42: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__045f2: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__54178: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__dec11: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__d4886: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__869a9: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__1d8e6: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__a9878: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__71d2b: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__3fcdd: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__e1bb1: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__2d583: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__e94b4: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__8820d: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__1b040: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__17c9a: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__612c5: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__3808b: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static FastTypeTag_optional_bool_kDummyVar_: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static FastTypeTag_optional_string_kDummyVar_: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static FastTypeTag_optional_usize_kDummyVar_: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static FastTypeTag_string_kDummyVar_: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__50859: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__1ade8: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__2ddb7: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__4e95d: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__34197: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__8d478: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__78fae: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__cfeaa: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__d05bd: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__e6d3e: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__b211b: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__b8a82: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__9fda4: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__4f567: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__c75d5: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__1465e: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__042a7: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__54989: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__da634: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__f483d: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__8b568: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__1ba5f: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__77ba8: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__84885: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__eb7f7: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__1ef4b: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__37af1: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__2e8d0: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__98366: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__11ce5: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__58fc8: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__f98e3: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__d9ff2: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__4cc3f: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__7eddb: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__b327f: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static FastTypeTag_usize_kDummyVar_: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__e80ba: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__4aed6: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__69a51: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__081fd: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__cd622: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__a531e: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__883d1: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__b095b: rt::Const<i8> = rt::Const::new(kDummyVar);

pub static base_internal_FastTypeTag_fn_kDummyVar__1ed90: rt::Const<i8> = rt::Const::new(kDummyVar);

/// The type returned by `absl::FastTypeId<T>()`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastTypeIdType {
    pub ptr_: *const rt::c_void,
}

#[inline]
pub unsafe fn AbslHashValue_MixingHashState(h: MixingHashState, x: FastTypeIdType) -> MixingHashState {
    HashStateBase_MixingHashState::hash_internal_combine_MixingHashState_T_1676_ac939::<rt::c_void>(h, x.ptr_)
}

#[inline]
pub unsafe fn op_eq(a: FastTypeIdType, b: FastTypeIdType) -> bool { a.ptr_ == b.ptr_ }

impl FastTypeIdType {
    #[inline]
    pub unsafe fn new(ptr: *const rt::c_void) -> Self { Self { ptr_: ptr } }
}

/// `FastTypeId<T>()` is the generator method for FastTypeIdType values.
/// `absl::FastTypeId<Type>()` evaluates at compile-time to a unique id for the
/// passed-in type. These are meant to be good match for keys into maps or
/// straight up comparisons.
#[inline]
pub unsafe fn FastTypeId_Duration() -> FastTypeIdType {
    FastTypeIdType::new(FastTypeTag_Duration_kDummyVar_.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_b6205() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__ba8d0.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn FastTypeId_bool() -> FastTypeIdType {
    FastTypeIdType::new(FastTypeTag_bool_kDummyVar_.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_b5582() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__bb276.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_609d2() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__0bf3e.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_f3a2b() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__c9a5e.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_8b395() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__d9af2.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_31b07() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__a25c1.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_6887b() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__6d983.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_040c1() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__5dfdc.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_e050a() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__10fad.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_70cce() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__3eab0.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_8c5cc() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__cdd76.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_bdef7() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__5b97b.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_c0030() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__ba6be.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_b8364() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__24003.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_b022d() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__08c00.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_53aa8() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__21217.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_1f1f1() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__7091e.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_e2afa() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__c1128.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_d86fc() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__f4729.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_3f298() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__37eda.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_04ce7() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__b908f.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_ce723() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__8773a.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_69d7b() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__a828a.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_753ec() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__e6159.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_0c424() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__a26c0.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn FastTypeId_TimeBudgetType() -> FastTypeIdType {
    FastTypeIdType::new(FastTypeTag_TimeBudgetType_kDummyVar_.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_00baa() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__9e845.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_d6219() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__a823f.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_e6662() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__bac55.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_d8baf() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__f9dcc.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_c3379() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__c9177.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_75ed6() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__5c1f2.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_bd875() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__111fd.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_210e0() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__b783f.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_dd857() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__29da1.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_39c06() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__35ee7.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_9d675() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__0a32b.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_56e51() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__a5e78.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_c2615() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__79a46.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_6d62d() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__f725e.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_2d9c0() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__4d64c.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_99408() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__38841.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_2847a() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__017b8.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_318f1() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__46762.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_e00db() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__5b8fe.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_1cf79() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__bb12e.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_b363a() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__e8514.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_df6cf() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__2a122.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_a2c27() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__8df42.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_593ed() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__045f2.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_65c1b() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__54178.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_e4228() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__dec11.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_6a4b5() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__d4886.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_8a49b() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__869a9.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_8bb57() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__1d8e6.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_562dd() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__a9878.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_33f82() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__71d2b.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_fbca2() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__3fcdd.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_bc634() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__e1bb1.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_7e4e9() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__2d583.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_f19db() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__e94b4.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_34200() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__8820d.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_da2ef() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__1b040.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_83f91() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__17c9a.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_84375() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__612c5.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_9d52f() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__3808b.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn FastTypeId_optional_bool() -> FastTypeIdType {
    FastTypeIdType::new(FastTypeTag_optional_bool_kDummyVar_.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn FastTypeId_optional_string() -> FastTypeIdType {
    FastTypeIdType::new(FastTypeTag_optional_string_kDummyVar_.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn FastTypeId_optional_usize() -> FastTypeIdType {
    FastTypeIdType::new(FastTypeTag_optional_usize_kDummyVar_.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn FastTypeId_string() -> FastTypeIdType {
    FastTypeIdType::new(FastTypeTag_string_kDummyVar_.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_2ff9d() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__50859.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_8cb9d() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__1ade8.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_e7a82() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__2ddb7.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_f31c6() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__4e95d.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_87b2d() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__34197.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_0d4ad() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__8d478.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_55cde() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__78fae.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_1b526() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__cfeaa.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_e49f4() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__d05bd.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_3bf7d() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__e6d3e.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_147ec() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__b211b.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_fd6bc() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__b8a82.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_bb931() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__9fda4.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_5746a() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__4f567.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_54ecd() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__c75d5.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_99800() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__1465e.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_60065() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__042a7.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_eed3a() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__54989.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_c09b9() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__da634.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_fd58f() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__f483d.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_2cc65() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__8b568.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_317e6() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__1ba5f.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_016c2() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__77ba8.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_cb6aa() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__84885.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_540b3() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__eb7f7.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_e82f3() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__1ef4b.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_11125() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__37af1.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_68b8a() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__2e8d0.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_ed631() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__98366.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_f2380() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__11ce5.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_abb4a() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__58fc8.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_24664() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__f98e3.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_e4dfa() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__d9ff2.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_83c2c() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__4cc3f.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_aa02c() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__7eddb.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_4c5ba() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__b327f.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn FastTypeId_usize() -> FastTypeIdType {
    FastTypeIdType::new(FastTypeTag_usize_kDummyVar_.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_ad1f9() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__e80ba.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_7623a() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__4aed6.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_a3de6() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__69a51.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_712f6() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__081fd.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_fbf13() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__cd622.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_c2f73() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__a531e.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_bd277() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__883d1.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_1b640() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__b095b.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn absl_FastTypeId_fn_66_3497e() -> FastTypeIdType {
    FastTypeIdType::new(base_internal_FastTypeTag_fn_kDummyVar__1ed90.p() as *const rt::c_void)
}
