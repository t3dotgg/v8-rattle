// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bit-field.h

use crate::src::base::bit_field::{
    BitField_InitializationFlag_4_1, BitField_IsStaticFlag_23_1, BitField_MaybeAssignedFlag_5_1,
    BitField_VariableMode_0_4, BitField_bool_6_1, BitField_u32_7_16,
};

pub static BitField_bool_6_1_kSize_: rt::Const<i32> = rt::Const::new(BitField_bool_6_1::kSize);

pub static BitField_u32_7_16_kSize_: rt::Const<i32> = rt::Const::new(BitField_u32_7_16::kSize);

pub static BitField_InitializationFlag_4_1_kSize_: rt::Const<i32> =
    rt::Const::new(BitField_InitializationFlag_4_1::kSize);

pub static BitField_IsStaticFlag_23_1_kSize_: rt::Const<i32> = rt::Const::new(BitField_IsStaticFlag_23_1::kSize);

pub static BitField_MaybeAssignedFlag_5_1_kSize_: rt::Const<i32> =
    rt::Const::new(BitField_MaybeAssignedFlag_5_1::kSize);

pub static BitField_VariableMode_0_4_kSize_: rt::Const<i32> = rt::Const::new(BitField_VariableMode_0_4::kSize);
