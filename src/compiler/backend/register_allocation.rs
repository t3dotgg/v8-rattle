// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/register-allocation.h

use crate::src::base::logging::unreachable;
use crate::src::codegen::machine_type::{MachineRepresentation, is_floating_point, is_simd128, is_simd256};
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::common::globals::{DOUBLE_SIZE, SIMD128_SIZE, SIMD256_SIZE, SYSTEM_POINTER_SIZE};

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RegisterKind {
    General,
    Double,
    Simd128,
    Simd256,
}

#[inline]
pub unsafe fn register_kind_for(rep: MachineRepresentation) -> RegisterKind {
    if is_simd256(rep) {
        return RegisterKind::Simd256;
    }
    if is_simd128(rep) {
        return RegisterKind::Simd128;
    }
    if is_floating_point(rep) {
        return RegisterKind::Double;
    }
    RegisterKind::General
}

#[inline]
pub unsafe fn get_register_count(config: *const RegisterConfiguration, kind: RegisterKind) -> i32 {
    match kind {
        RegisterKind::General => RegisterConfiguration::num_general_registers(config),
        RegisterKind::Double => RegisterConfiguration::num_double_registers(config),
        RegisterKind::Simd128 => RegisterConfiguration::num_simd128_registers(config),
        RegisterKind::Simd256 => unreachable!(),
    }
}

#[inline]
pub unsafe fn get_allocatable_register_count(config: *const RegisterConfiguration, kind: RegisterKind) -> i32 {
    match kind {
        RegisterKind::General => RegisterConfiguration::num_allocatable_general_registers(config),
        RegisterKind::Double => RegisterConfiguration::num_allocatable_double_registers(config),
        RegisterKind::Simd128 => RegisterConfiguration::num_allocatable_simd128_registers(config),
        RegisterKind::Simd256 => unreachable!(),
    }
}

#[inline]
pub unsafe fn get_allocatable_register_codes(config: *const RegisterConfiguration, kind: RegisterKind) -> *const i32 {
    match kind {
        RegisterKind::General => RegisterConfiguration::allocatable_general_codes(config),
        RegisterKind::Double => RegisterConfiguration::allocatable_double_codes(config),
        RegisterKind::Simd128 => RegisterConfiguration::allocatable_simd128_codes(config),
        RegisterKind::Simd256 => unreachable!(),
    }
}

#[inline]
pub unsafe fn byte_width_for_stack_slot(rep: MachineRepresentation) -> i32 {
    match rep {
        MachineRepresentation::Bit
        | MachineRepresentation::Word8
        | MachineRepresentation::Word16
        | MachineRepresentation::Word32
        | MachineRepresentation::Float16
        | MachineRepresentation::Float32
        | MachineRepresentation::SandboxedPointer => SYSTEM_POINTER_SIZE,
        MachineRepresentation::TaggedSigned
        | MachineRepresentation::TaggedPointer
        | MachineRepresentation::Tagged
        | MachineRepresentation::CompressedPointer
        | MachineRepresentation::Compressed
        | MachineRepresentation::ProtectedPointer => {
            // TODO(ishell): TAGGED_SIZE once half size locations are supported.
            SYSTEM_POINTER_SIZE
        }
        MachineRepresentation::Word64 | MachineRepresentation::Float64 => DOUBLE_SIZE,
        MachineRepresentation::Simd128 => SIMD128_SIZE,
        MachineRepresentation::Simd256 => SIMD256_SIZE,
        MachineRepresentation::None
        | MachineRepresentation::MapWord
        | MachineRepresentation::TrustedPointer
        | MachineRepresentation::Float16RawBits => unreachable!(),
    }
}
