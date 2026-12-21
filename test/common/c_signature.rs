// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/c-signature.h

use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::MachineSignature;
use crate::src::zone::zone::Zone;
use crate::test_::common::call_tester::{
    VerifyParams, VerifyParams_2, VerifyParams_3, VerifyParams_4, VerifyParams_5, VerifyParams_6, VerifyParams_7,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::codegen_tester;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn machine_type_for_c() -> MachineType { MachineType::AnyTagged() }

#[inline]
pub unsafe fn machine_type_for_c_bool() -> MachineType { MachineType::Uint8() }

#[inline]
pub unsafe fn machine_type_for_c_f64() -> MachineType { MachineType::Float64() }

#[inline]
pub unsafe fn machine_type_for_c_f32() -> MachineType { MachineType::Float32() }

#[inline]
pub unsafe fn machine_type_for_c_i32() -> MachineType { MachineType::Pointer() }

#[inline]
pub unsafe fn machine_type_for_c_i32_i32() -> MachineType { MachineType::Int32() }

#[inline]
pub unsafe fn machine_type_for_c_isize() -> MachineType { MachineType::Int64() }

#[inline]
pub unsafe fn machine_type_for_c_i16() -> MachineType { MachineType::Int16() }

#[inline]
pub unsafe fn machine_type_for_c_i8() -> MachineType { MachineType::Int8() }

#[inline]
pub unsafe fn machine_type_for_c_u8() -> MachineType { MachineType::Uint8() }

#[inline]
pub unsafe fn machine_type_for_c_u32() -> MachineType { MachineType::Uint32() }

#[inline]
pub unsafe fn machine_type_for_c_usize() -> MachineType { MachineType::Uint64() }

#[inline]
pub unsafe fn machine_type_for_c_u16() -> MachineType { MachineType::Uint16() }

#[inline]
pub unsafe fn machine_type_for_c_void() -> MachineType { MachineType::Pointer() }

#[inline]
pub unsafe fn machine_type_for_c_void_void() -> MachineType { MachineType::None_() }

/// Helper for building machine signatures from C types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CSignature {
    pub base: MachineSignature,
}

rt::derives!(CSignature, base: MachineSignature);

impl CSignature {
    #[inline]
    pub unsafe fn new(return_count: usize, parameter_count: usize, reps: Ptr<MachineType>) -> Self {
        Self { base: MachineSignature::new(return_count, parameter_count, reps) }
    }

    #[inline]
    pub unsafe fn from_machine(zone: Ptr<Zone>, msig: Ptr<MachineSignature>) -> Ptr<Self> { msig.cast() }
}

#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_5<f64, f64, f64, f64>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_f64_f64_f64);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_5<f64, f64, isize, isize>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_f64_f64_isize);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_7<f64, f64>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_f64_f64_machine_signature);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_7<f64, isize>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_f64_f64_machine_signature_2);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_2<f64, f64, f64>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_f64_f64);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_3<f64, f64>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_f64_f64_3);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_3<f64, i32>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_f64_i32);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_5<f64, isize, f64, isize>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_f64_isize);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_3<f64, u32>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_f64_u32);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams<f64>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_f64_machine_signature);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_2<f32, f32, f32>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_f32_f32);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_6<f32>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_f32_machine_signature);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams<f32>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_f32);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_3<Ptr<i32>, Ptr<i32>>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_i32_ptr);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_4<i32, i32, i32>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_i32_i32_i32);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_4<i32, i32, u32>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_i32_u32_i32);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_6<i32>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_i32_machine_signature);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_4<i32, u32, i32>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_i32_i32_u32);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_4<i32, u32, u32>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_i32_u32_u32);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams<i32>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_i32);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_5<isize, f64, isize, f64>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_isize_isize_isize);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_3<isize, i32>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_isize_machine_signature_i32);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as codegen_tester::VerifyParams_4<f32>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_isize_f32);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as codegen_tester::VerifyParams_4<i32>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_isize_i32);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_7<isize, f64>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_isize_isize_machine_signature);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_5<isize, isize, f64, f64>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_isize_isize_f64);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_5<isize, isize, isize, isize>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_isize_isize_isize_3);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_7<isize, isize>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_isize_isize_machine_signature_2);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as codegen_tester::VerifyParams_4<isize>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_isize_isize_3);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_3<isize, isize>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_isize_machine_signature_isize);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams<isize>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_isize);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams<i16>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_i16);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams<i8>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_i8);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams<u8>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_u8);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_4<u32, i32, u32>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_u32_u32_i32);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as codegen_tester::VerifyParams<u32>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_u32_f64);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_2<u32, f32, f64>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_u32_f32_f64);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as codegen_tester::VerifyParams_2<u32>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_u32_f32_f32);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as codegen_tester::VerifyParams_3<u32>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_u32_i32);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_2<u32, u32, u32>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_u32_u32_u32);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_4<u32, u32, u32>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_u32_u32_u32_2);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_2<u32, usize, usize>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_u32_usize);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_6<u32>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_u32_machine_signature);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams<u32>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_u32);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as codegen_tester::VerifyParams<usize>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_usize_f64);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as codegen_tester::VerifyParams_2<usize>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_usize_f32);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as codegen_tester::VerifyParams_3<usize>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_usize_i32);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_2<usize, usize, usize>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_usize_usize);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams<usize>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_usize);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams<u16>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_u16);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_4<Ptr<rt::c_void>, Ptr<rt::c_void>, i32>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_void_i32);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_2<Ptr<rt::c_void>, Ptr<rt::c_void>, Ptr<rt::c_void>>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_void_void_machine_signature);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_4<Ptr<rt::c_void>, Ptr<rt::c_void>, Ptr<rt::c_void>>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_void_void);
#[cfg(feature = "unittests")]
rt::forward!(CSignature as VerifyParams_6<Ptr<rt::c_void>>: verify_params(sig: Ptr<MachineSignature>) = Self::verify_params_void_machine_signature);
