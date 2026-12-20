// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/register-allocation.h

use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::machine_type::{
    IsFloatingPoint, IsSimd128, IsSimd256, MachineRepresentation, machine_representation,
};
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::common::globals::{kDoubleSize, kSimd128Size, kSimd256Size, kSystemPointerSize};

pub type RegisterKind = i32;
pub mod register_kind {
    pub const kGeneral: i32 = 0;
    pub const kDouble: i32 = 1;
    pub const kSimd128: i32 = 2;
    pub const kSimd256: i32 = 3;
}

#[inline]
pub unsafe fn RegisterKindFor(rep: MachineRepresentation) -> RegisterKind {
    if IsSimd256(rep) {
        return register_kind::kSimd256;
    }
    if IsSimd128(rep) {
        return register_kind::kSimd128;
    }
    if IsFloatingPoint(rep) {
        return register_kind::kDouble;
    }
    register_kind::kGeneral
}

#[inline]
pub unsafe fn GetRegisterCount(config: *const RegisterConfiguration, kind: RegisterKind) -> i32 {
    match kind {
        register_kind::kGeneral => return RegisterConfiguration::num_general_registers(config),
        register_kind::kDouble => return RegisterConfiguration::num_double_registers(config),
        register_kind::kSimd128 => return RegisterConfiguration::num_simd128_registers(config),
        register_kind::kSimd256 => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[inline]
pub unsafe fn GetAllocatableRegisterCount(config: *const RegisterConfiguration, kind: RegisterKind) -> i32 {
    match kind {
        register_kind::kGeneral => return RegisterConfiguration::num_allocatable_general_registers(config),
        register_kind::kDouble => return RegisterConfiguration::num_allocatable_double_registers(config),
        register_kind::kSimd128 => return RegisterConfiguration::num_allocatable_simd128_registers(config),
        register_kind::kSimd256 => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[inline]
pub unsafe fn GetAllocatableRegisterCodes(config: *const RegisterConfiguration, kind: RegisterKind) -> *const i32 {
    match kind {
        register_kind::kGeneral => return RegisterConfiguration::allocatable_general_codes(config),
        register_kind::kDouble => return RegisterConfiguration::allocatable_double_codes(config),
        register_kind::kSimd128 => return RegisterConfiguration::allocatable_simd128_codes(config),
        register_kind::kSimd256 => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[inline]
pub unsafe fn ByteWidthForStackSlot(rep: MachineRepresentation) -> i32 {
    match rep {
        machine_representation::kBit
        | machine_representation::kWord8
        | machine_representation::kWord16
        | machine_representation::kWord32
        | machine_representation::kFloat16
        | machine_representation::kFloat32
        | machine_representation::kSandboxedPointer => return kSystemPointerSize,
        machine_representation::kTaggedSigned
        | machine_representation::kTaggedPointer
        | machine_representation::kTagged
        | machine_representation::kCompressedPointer
        | machine_representation::kCompressed
        | machine_representation::kProtectedPointer => {
            // TODO(ishell): kTaggedSize once half size locations are supported.
            return kSystemPointerSize;
        }
        machine_representation::kWord64 | machine_representation::kFloat64 => return kDoubleSize,
        machine_representation::kSimd128 => return kSimd128Size,
        machine_representation::kSimd256 => return kSimd256Size,
        machine_representation::kNone
        | machine_representation::kMapWord
        | machine_representation::kTrustedPointer
        | machine_representation::kFloat16RawBits => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}
