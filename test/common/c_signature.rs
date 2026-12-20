// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/c-signature.h

use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::Signature;
use crate::src::zone::zone::Zone;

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
    pub base: Signature<MachineType>,
}

impl CSignature {
    #[inline]
    pub unsafe fn new(return_count: usize, parameter_count: usize, reps: *mut MachineType) -> Self {
        Self { base: Signature::<MachineType>::new(return_count, parameter_count, reps) }
    }

    #[inline]
    pub unsafe fn from_machine(zone: *mut Zone, msig: *mut Signature<MachineType>) -> *mut Self { msig as *mut Self }
}

pub trait VerifyParams_5<Params0, Params1, Params10, Params11>: Sized {
    unsafe fn verify_params(sig: *mut Signature<MachineType>);
}

pub trait VerifyParams_7<Params0, Params9>: Sized {
    unsafe fn verify_params(sig: *mut Signature<MachineType>);
}

pub trait VerifyParams_2<Params0, Params2, Params3>: Sized {
    unsafe fn verify_params(sig: *mut Signature<MachineType>);
}

pub trait VerifyParams_3<Params0, Params1>: Sized {
    unsafe fn verify_params(sig: *mut Signature<MachineType>);
}

pub trait VerifyParams<Params0>: Sized {
    unsafe fn verify_params(sig: *mut Signature<MachineType>);
}

pub trait VerifyParams_6<Params0>: Sized {
    unsafe fn verify_params(sig: *mut Signature<MachineType>);
}

pub trait VerifyParams_4<Params0, Params1, Params2>: Sized {
    unsafe fn verify_params(sig: *mut Signature<MachineType>);
}

pub trait VerifyParams_11<Params2>: Sized {
    unsafe fn verify_params(sig: *mut Signature<MachineType>);
}

pub trait VerifyParams_8<Params0>: Sized {
    unsafe fn verify_params(sig: *mut Signature<MachineType>);
}

pub trait VerifyParams_9<Params0>: Sized {
    unsafe fn verify_params(sig: *mut Signature<MachineType>);
}

pub trait VerifyParams_10<Params0>: Sized {
    unsafe fn verify_params(sig: *mut Signature<MachineType>);
}

#[cfg(feature = "unittests")]
impl VerifyParams_5<f64, f64, f64, f64> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_f64_f64_f64(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_5<f64, f64, isize, isize> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_f64_f64_isize(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_7<f64, f64> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) {
        CSignature::verify_params_f64_f64_machine_signature(sig)
    }
}

#[cfg(feature = "unittests")]
impl VerifyParams_7<f64, isize> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) {
        CSignature::verify_params_f64_f64_machine_signature_2(sig)
    }
}

#[cfg(feature = "unittests")]
impl VerifyParams_2<f64, f64, f64> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_f64_f64(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_3<f64, f64> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_f64_f64_3(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_3<f64, i32> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_f64_i32(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_5<f64, isize, f64, isize> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_f64_isize(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_3<f64, u32> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_f64_u32(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams<f64> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_f64_machine_signature(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_2<f32, f32, f32> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_f32_f32(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_6<f32> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_f32_machine_signature(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams<f32> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_f32(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_3<*mut i32, *mut i32> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_i32_ptr(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_4<i32, i32, i32> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_i32_i32_i32(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_4<i32, i32, u32> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_i32_u32_i32(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_6<i32> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_i32_machine_signature(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_4<i32, u32, i32> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_i32_i32_u32(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_4<i32, u32, u32> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_i32_u32_u32(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams<i32> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_i32(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_5<isize, f64, isize, f64> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_isize_isize_isize(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_3<isize, i32> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) {
        CSignature::verify_params_isize_machine_signature_i32(sig)
    }
}

#[cfg(feature = "unittests")]
impl VerifyParams_11<f32> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_isize_f32(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_11<i32> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_isize_i32(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_7<isize, f64> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) {
        CSignature::verify_params_isize_isize_machine_signature(sig)
    }
}

#[cfg(feature = "unittests")]
impl VerifyParams_5<isize, isize, f64, f64> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_isize_isize_f64(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_5<isize, isize, isize, isize> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_isize_isize_isize_3(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_7<isize, isize> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) {
        CSignature::verify_params_isize_isize_machine_signature_2(sig)
    }
}

#[cfg(feature = "unittests")]
impl VerifyParams_11<isize> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_isize_isize_3(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_3<isize, isize> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) {
        CSignature::verify_params_isize_machine_signature_isize(sig)
    }
}

#[cfg(feature = "unittests")]
impl VerifyParams<isize> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_isize(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams<i16> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_i16(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams<i8> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_i8(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams<u8> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_u8(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_4<u32, i32, u32> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_u32_u32_i32(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_8<u32> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_u32_f64(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_2<u32, f32, f64> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_u32_f32_f64(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_9<u32> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_u32_f32_f32(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_10<u32> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_u32_i32(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_2<u32, u32, u32> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_u32_u32_u32(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_4<u32, u32, u32> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_u32_u32_u32_2(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_2<u32, usize, usize> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_u32_usize(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_6<u32> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_u32_machine_signature(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams<u32> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_u32(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_8<usize> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_usize_f64(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_9<usize> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_usize_f32(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_10<usize> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_usize_i32(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_2<usize, usize, usize> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_usize_usize(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams<usize> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_usize(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams<u16> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_u16(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_4<*mut rt::c_void, *mut rt::c_void, i32> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_void_i32(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_2<*mut rt::c_void, *mut rt::c_void, *mut rt::c_void> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) {
        CSignature::verify_params_void_void_machine_signature(sig)
    }
}

#[cfg(feature = "unittests")]
impl VerifyParams_4<*mut rt::c_void, *mut rt::c_void, *mut rt::c_void> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_void_void(sig) }
}

#[cfg(feature = "unittests")]
impl VerifyParams_6<*mut rt::c_void> for CSignature {
    #[inline(always)]
    unsafe fn verify_params(sig: *mut Signature<MachineType>) { CSignature::verify_params_void_machine_signature(sig) }
}
