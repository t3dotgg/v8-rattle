// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/c-signature.h

use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::Signature;
use crate::src::zone::zone::Zone;

#[inline]
pub unsafe fn MachineTypeForC() -> MachineType { MachineType::AnyTagged() }

#[inline]
pub unsafe fn MachineTypeForC_bool() -> MachineType { MachineType::Uint8() }

#[inline]
pub unsafe fn MachineTypeForC_f64() -> MachineType { MachineType::Float64() }

#[inline]
pub unsafe fn MachineTypeForC_f32() -> MachineType { MachineType::Float32() }

#[inline]
pub unsafe fn MachineTypeForC_i32_ptr() -> MachineType { MachineType::Pointer() }

#[inline]
pub unsafe fn MachineTypeForC_i32() -> MachineType { MachineType::Int32() }

#[inline]
pub unsafe fn MachineTypeForC_isize() -> MachineType { MachineType::Int64() }

#[inline]
pub unsafe fn MachineTypeForC_i16() -> MachineType { MachineType::Int16() }

#[inline]
pub unsafe fn MachineTypeForC_i8() -> MachineType { MachineType::Int8() }

#[inline]
pub unsafe fn MachineTypeForC_u8() -> MachineType { MachineType::Uint8() }

#[inline]
pub unsafe fn MachineTypeForC_u32() -> MachineType { MachineType::Uint32() }

#[inline]
pub unsafe fn MachineTypeForC_usize() -> MachineType { MachineType::Uint64() }

#[inline]
pub unsafe fn MachineTypeForC_u16() -> MachineType { MachineType::Uint16() }

#[inline]
pub unsafe fn MachineTypeForC_void_ptr() -> MachineType { MachineType::Pointer() }

#[inline]
pub unsafe fn MachineTypeForC_void() -> MachineType { MachineType::None_() }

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
    pub unsafe fn FromMachine(zone: *mut Zone, msig: *mut Signature<MachineType>) -> *mut Self { msig as *mut Self }
}
