// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/register-configuration.cc, src/codegen/register-configuration.h

use std::ptr;
use crate::lib::memory::{Delete, UniquePtrArray_2};
use crate::src::base::lazy_instance::{Construct, LeakyObject};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::register_base::{NUM_REGISTERS, RegisterBase};
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::x64::register_x64::{DoubleRegisterCode, FP_ALIASING, Register, RegisterCode, register_name};
use crate::src::common::globals::AliasingKind;
#[cfg(feature = "dchecks")]
use crate::{src::codegen::machine_type::is_floating_point};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterConfiguration {
    pub vptr: *const rt::Table,
    pub num_general_registers: i32,
    pub num_float_registers: i32,
    pub num_double_registers: i32,
    pub num_simd128_registers: i32,
    pub num_simd256_registers: i32,
    pub num_allocatable_general_registers: i32,
    pub num_allocatable_float_registers: i32,
    pub num_allocatable_double_registers: i32,
    pub num_allocatable_simd128_registers: i32,
    pub num_allocatable_simd256_registers: i32,
    pub allocatable_general_codes_mask: i32,
    pub allocatable_float_codes_mask: i32,
    pub allocatable_double_codes_mask: i32,
    pub allocatable_simd128_codes_mask: i32,
    pub allocatable_simd256_codes_mask: i32,
    pub allocatable_general_codes: *const i32,
    pub allocatable_float_codes: [i32; RegisterConfiguration::MAX_FP_REGISTERS as usize],
    pub allocatable_double_codes: *const i32,
    pub allocatable_simd128_codes: [i32; RegisterConfiguration::MAX_FP_REGISTERS as usize],
    pub allocatable_simd256_codes: [i32; RegisterConfiguration::MAX_FP_REGISTERS as usize],
    pub fp_aliasing_kind: AliasingKind,
}

impl RegisterConfiguration {
    /// Architecture independent maxes.
    pub const MAX_GENERAL_REGISTERS: i32 = 32;

    pub const MAX_FP_REGISTERS: i32 = 32;

    pub const MAX_REGISTERS: i32 = 32;

    #[inline]
    pub unsafe fn num_general_registers(this: *const Self) -> i32 { (*this).num_general_registers }

    #[inline]
    pub unsafe fn num_float_registers(this: *const Self) -> i32 { (*this).num_float_registers }

    #[inline]
    pub unsafe fn num_double_registers(this: *const Self) -> i32 { (*this).num_double_registers }

    #[inline]
    pub unsafe fn num_simd128_registers(this: *const Self) -> i32 { (*this).num_simd128_registers }

    #[inline]
    pub unsafe fn num_simd256_registers(this: *const Self) -> i32 { (*this).num_simd256_registers }

    #[inline]
    pub unsafe fn num_allocatable_general_registers(this: *const Self) -> i32 {
        (*this).num_allocatable_general_registers
    }

    #[inline]
    pub unsafe fn num_allocatable_float_registers(this: *const Self) -> i32 { (*this).num_allocatable_float_registers }

    /// Caution: this value depends on the current cpu and may change between
    /// build and runtime. At the time of writing, the only architecture with a
    /// variable allocatable double register set is Arm.
    #[inline]
    pub unsafe fn num_allocatable_double_registers(this: *const Self) -> i32 {
        (*this).num_allocatable_double_registers
    }

    #[inline]
    pub unsafe fn num_allocatable_simd128_registers(this: *const Self) -> i32 {
        (*this).num_allocatable_simd128_registers
    }

    #[inline]
    pub unsafe fn num_allocatable_simd256_registers(this: *const Self) -> i32 {
        (*this).num_allocatable_simd256_registers
    }

    #[inline]
    pub unsafe fn allocatable_general_codes_mask(this: *const Self) -> i32 { (*this).allocatable_general_codes_mask }

    #[inline]
    pub unsafe fn allocatable_double_codes_mask(this: *const Self) -> i32 { (*this).allocatable_double_codes_mask }

    #[inline]
    // DCHECK(index >= 0 && index < num_allocatable_general_registers());
    pub unsafe fn get_allocatable_general_code(this: *const Self, index: i32) -> i32 {
        *(*this).allocatable_general_codes.offset(index as isize)
    }

    #[inline]
    pub unsafe fn is_allocatable_general_code(this: *const Self, index: i32) -> bool {
        (1i32.wrapping_shl(index as u32) & (*this).allocatable_general_codes_mask) != 0
    }

    #[inline]
    // DCHECK(index >= 0 && index < num_allocatable_float_registers());
    pub unsafe fn get_allocatable_float_code(this: *const Self, index: i32) -> i32 {
        *(&raw const (*this).allocatable_float_codes as *const i32).offset(index as isize)
    }

    #[inline]
    // DCHECK(index >= 0 && index < num_allocatable_double_registers());
    pub unsafe fn get_allocatable_double_code(this: *const Self, index: i32) -> i32 {
        *(*this).allocatable_double_codes.offset(index as isize)
    }

    #[inline]
    // DCHECK(index >= 0 && index < num_allocatable_simd128_registers());
    pub unsafe fn get_allocatable_simd128_code(this: *const Self, index: i32) -> i32 {
        *(&raw const (*this).allocatable_simd128_codes as *const i32).offset(index as isize)
    }

    #[inline]
    // DCHECK(index >= 0 && index < num_allocatable_simd256_registers());
    pub unsafe fn get_allocatable_simd256_code(this: *const Self, index: i32) -> i32 {
        *(&raw const (*this).allocatable_simd256_codes as *const i32).offset(index as isize)
    }

    #[inline]
    pub unsafe fn allocatable_general_codes(this: *const Self) -> *const i32 { (*this).allocatable_general_codes }

    #[inline]
    pub unsafe fn allocatable_float_codes(this: *const Self) -> *const i32 {
        &raw const (*this).allocatable_float_codes as *const i32
    }

    #[inline]
    pub unsafe fn allocatable_double_codes(this: *const Self) -> *const i32 { (*this).allocatable_double_codes }

    #[inline]
    pub unsafe fn allocatable_simd128_codes(this: *const Self) -> *const i32 {
        &raw const (*this).allocatable_simd128_codes as *const i32
    }

    #[inline]
    pub unsafe fn allocatable_simd256_codes(this: *const Self) -> *const i32 {
        &raw const (*this).allocatable_simd256_codes as *const i32
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const RegisterConfigurationVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterConfigurationVtable {
    pub destroy: unsafe fn(*mut RegisterConfiguration),
    pub delete: unsafe fn(*mut RegisterConfiguration),
}

pub static REGISTER_CONFIGURATION_VTABLE: rt::Const<(rt::VTable<RegisterConfigurationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RegisterConfigurationVtable {
            destroy: RegisterConfiguration::destroy,
            delete: |p0| unsafe {
                RegisterConfiguration::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

rt::forward!(RegisterConfiguration as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

pub const MAX_ALLOCATABLE_GENERAL_REGISTER_COUNT: i32 = 11;

pub const MAX_ALLOCATABLE_DOUBLE_REGISTER_COUNT: i32 = 15;

pub static ALLOCATABLE_GENERAL_CODES: rt::Const<[i32; 11]> = rt::Const::new([
    RegisterCode::RegCode_rax as i32,
    RegisterCode::RegCode_rbx as i32,
    RegisterCode::RegCode_rdx as i32,
    RegisterCode::RegCode_rcx as i32,
    RegisterCode::RegCode_rsi as i32,
    RegisterCode::RegCode_rdi as i32,
    RegisterCode::RegCode_r8 as i32,
    RegisterCode::RegCode_r9 as i32,
    RegisterCode::RegCode_r11 as i32,
    RegisterCode::RegCode_r15 as i32,
    RegisterCode::RegCode_r12 as i32,
]);

pub static ALLOCATABLE_DOUBLE_CODES: rt::Const<[i32; 15]> = rt::Const::new([
    DoubleRegisterCode::DoubleCode_xmm0 as i32,
    DoubleRegisterCode::DoubleCode_xmm1 as i32,
    DoubleRegisterCode::DoubleCode_xmm2 as i32,
    DoubleRegisterCode::DoubleCode_xmm3 as i32,
    DoubleRegisterCode::DoubleCode_xmm4 as i32,
    DoubleRegisterCode::DoubleCode_xmm5 as i32,
    DoubleRegisterCode::DoubleCode_xmm6 as i32,
    DoubleRegisterCode::DoubleCode_xmm7 as i32,
    DoubleRegisterCode::DoubleCode_xmm8 as i32,
    DoubleRegisterCode::DoubleCode_xmm9 as i32,
    DoubleRegisterCode::DoubleCode_xmm10 as i32,
    DoubleRegisterCode::DoubleCode_xmm11 as i32,
    DoubleRegisterCode::DoubleCode_xmm12 as i32,
    DoubleRegisterCode::DoubleCode_xmm13 as i32,
    DoubleRegisterCode::DoubleCode_xmm14 as i32,
]);

const _: () = assert!(RegisterConfiguration::MAX_GENERAL_REGISTERS >= NUM_REGISTERS as i32);

pub unsafe fn get_num_simd128_registers() -> i32 { 0 }

pub unsafe fn get_num_simd256_registers() -> i32 { 0 }

/// Callers on architectures other than Arm expect this to be be constant
/// between build and runtime. Avoid adding variability on other platforms.
pub unsafe fn get_num_allocatable_double_registers() -> i32 { MAX_ALLOCATABLE_DOUBLE_REGISTER_COUNT }

pub unsafe fn get_num_allocatable_simd128_registers() -> i32 { 0 }

pub unsafe fn get_num_allocatable_simd256_registers() -> i32 { 0 }

/// Callers on architectures other than Arm expect this to be be constant
/// between build and runtime. Avoid adding variability on other platforms.
pub unsafe fn get_allocatable_double_codes() -> *const i32 { ALLOCATABLE_DOUBLE_CODES.p() as *const i32 }

pub unsafe fn get_allocatable_simd128_codes() -> *const i32 { ALLOCATABLE_DOUBLE_CODES.p() as *const i32 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArchDefaultRegisterConfiguration {
    pub base: RegisterConfiguration,
}

impl ArchDefaultRegisterConfiguration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterConfiguration::destroy(this as *mut RegisterConfiguration); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterConfiguration::construct(
            this as *mut RegisterConfiguration,
            FP_ALIASING,
            NUM_REGISTERS as i32,
            NUM_REGISTERS as i32,
            get_num_simd128_registers(),
            get_num_simd256_registers(),
            MAX_ALLOCATABLE_GENERAL_REGISTER_COUNT,
            get_num_allocatable_double_registers(),
            get_num_allocatable_simd128_registers(),
            get_num_allocatable_simd256_registers(),
            ALLOCATABLE_GENERAL_CODES.p() as *const i32,
            get_allocatable_double_codes(),
            get_allocatable_simd128_codes(),
        );
        (*this).base.vptr = rt::table!(ARCH_DEFAULT_REGISTER_CONFIGURATION_VTABLE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArchDefaultRegisterConfigurationVtable {
    pub destroy: unsafe fn(*mut ArchDefaultRegisterConfiguration),
    pub delete: unsafe fn(*mut ArchDefaultRegisterConfiguration),
}

pub static ARCH_DEFAULT_REGISTER_CONFIGURATION_VTABLE: rt::Const<
    (rt::VTable<ArchDefaultRegisterConfigurationVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ArchDefaultRegisterConfigurationVtable {
        destroy: ArchDefaultRegisterConfiguration::destroy,
        delete: |p0| unsafe {
            ArchDefaultRegisterConfiguration::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

rt::forward!(ArchDefaultRegisterConfiguration as Construct: construct(this: *mut Self) = Self::construct);

pub unsafe fn get_default_register_configuration() -> *mut ArchDefaultRegisterConfiguration {
    if GET_DEFAULT_REGISTER_CONFIGURATION_OBJECT_GUARD.begin() {
        LeakyObject::<ArchDefaultRegisterConfiguration>::construct_2(GET_DEFAULT_REGISTER_CONFIGURATION_OBJECT.p());
        GET_DEFAULT_REGISTER_CONFIGURATION_OBJECT_GUARD.end();
    }
    LeakyObject::<ArchDefaultRegisterConfiguration>::get(GET_DEFAULT_REGISTER_CONFIGURATION_OBJECT.p())
}

pub static GET_DEFAULT_REGISTER_CONFIGURATION_OBJECT: rt::Global<LeakyObject<ArchDefaultRegisterConfiguration>> =
    rt::Global::zeroed();

pub static GET_DEFAULT_REGISTER_CONFIGURATION_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

/// RestrictedRegisterConfiguration uses the subset of allocatable general
/// registers the architecture support, which results into generating assembly
/// to use less registers. Currently, it's only used by record_write code stub.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RestrictedRegisterConfiguration {
    pub base: RegisterConfiguration,
    pub allocatable_general_register_codes: UniquePtrArray_2<[i32; 0], *mut i32>,
    pub allocatable_general_register_names: UniquePtrArray_2<[*const i8; 0], *mut *const i8>,
}

impl RestrictedRegisterConfiguration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(RESTRICTED_REGISTER_CONFIGURATION_VTABLE);
        UniquePtrArray_2::destroy(&raw mut (*this).allocatable_general_register_names);
        UniquePtrArray_2::destroy(&raw mut (*this).allocatable_general_register_codes);
        RegisterConfiguration::destroy(this as *mut RegisterConfiguration);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        num_allocatable_general_registers: i32,
        mut allocatable_general_register_codes: UniquePtrArray_2<[i32; 0], *mut i32>,
        mut allocatable_general_register_names: UniquePtrArray_2<[*const i8; 0], *mut *const i8>,
    ) {
        let _allocatable_general_register_codes = rt::guard(&raw mut allocatable_general_register_codes);
        let _allocatable_general_register_names = rt::guard(&raw mut allocatable_general_register_names);
        RegisterConfiguration::construct(
            this as *mut RegisterConfiguration,
            FP_ALIASING,
            NUM_REGISTERS as i32,
            NUM_REGISTERS as i32,
            get_num_simd128_registers(),
            get_num_simd256_registers(),
            num_allocatable_general_registers,
            get_num_allocatable_double_registers(),
            get_num_allocatable_simd128_registers(),
            get_num_allocatable_simd256_registers(),
            allocatable_general_register_codes.get(),
            get_allocatable_double_codes(),
            get_allocatable_simd128_codes(),
        );
        (*this).base.vptr = rt::table!(RESTRICTED_REGISTER_CONFIGURATION_VTABLE);
        (*this).allocatable_general_register_codes =
            UniquePtrArray_2::new_move(&raw mut allocatable_general_register_codes);
        (*this).allocatable_general_register_names =
            UniquePtrArray_2::new_move(&raw mut allocatable_general_register_names);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RestrictedRegisterConfigurationVtable {
    pub destroy: unsafe fn(*mut RestrictedRegisterConfiguration),
    pub delete: unsafe fn(*mut RestrictedRegisterConfiguration),
}

pub static RESTRICTED_REGISTER_CONFIGURATION_VTABLE: rt::Const<(rt::VTable<RestrictedRegisterConfigurationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RestrictedRegisterConfigurationVtable {
            destroy: RestrictedRegisterConfiguration::destroy,
            delete: |p0| unsafe {
                RestrictedRegisterConfiguration::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl RegisterConfiguration {
    /// Default RegisterConfigurations for the target architecture.
    pub unsafe fn default() -> *const Self { get_default_register_configuration() as *const Self }

    pub unsafe fn restrict_general_registers(registers: RegListBase<Register>) -> *const Self {
        let num = registers.count() as i32;
        rt::scoped!(UniquePtrArray_2<[i32; 0], *mut i32>, codes = UniquePtrArray_2::<[i32; 0], *mut i32>::with_ptr(rt::operator_new_array(rt::array_size::<i32>(num as usize, 0)) as *mut i32));
        rt::scoped!(
            UniquePtrArray_2<[*const i8; 0], *mut *const i8>,
            names =
                UniquePtrArray_2::<[*const i8; 0], *mut *const i8>::with_ptr(rt::operator_new_array(rt::array_size::<
                    *const i8,
                >(
                    num as usize, 0
                )) as *mut *const i8)
        );
        let mut counter: i32 = 0;
        let mut i: i32 = 0;
        while i < Self::num_allocatable_general_registers(Self::default()) {
            let reg = RegisterBase::<Register>::from_code(Self::get_allocatable_general_code(Self::default(), i) as i8);
            if registers.has(reg) {
                rt::dcheck!(counter < num);
                *codes.index(counter as usize) = reg.base.code() as i32;
                *names.index(counter as usize) = register_name(RegisterBase::from_code(i as i8));
                counter = counter.wrapping_add(1);
            }
            i += 1;
        }
        let p = rt::operator_new(size_of::<RestrictedRegisterConfiguration>()) as *mut RestrictedRegisterConfiguration;
        RestrictedRegisterConfiguration::construct(
            p,
            num,
            UniquePtrArray_2::new_move(&raw mut codes),
            UniquePtrArray_2::new_move(&raw mut names),
        );
        p as *const Self
    }

    pub unsafe fn construct(
        this: *mut Self,
        fp_aliasing_kind: AliasingKind,
        num_general_registers: i32,
        num_double_registers: i32,
        num_simd128_registers: i32,
        num_simd256_registers: i32,
        num_allocatable_general_registers: i32,
        num_allocatable_double_registers: i32,
        num_allocatable_simd128_registers: i32,
        num_allocatable_simd256_registers: i32,
        allocatable_general_codes: *const i32,
        allocatable_double_codes: *const i32,
        independent_allocatable_simd128_codes: *const i32,
    ) {
        (*this).vptr = rt::table!(REGISTER_CONFIGURATION_VTABLE);
        (*this).num_general_registers = num_general_registers;
        (*this).num_float_registers = 0;
        (*this).num_double_registers = num_double_registers;
        (*this).num_simd128_registers = num_simd128_registers;
        (*this).num_simd256_registers = num_simd256_registers;
        (*this).num_allocatable_general_registers = num_allocatable_general_registers;
        (*this).num_allocatable_float_registers = 0;
        (*this).num_allocatable_double_registers = num_allocatable_double_registers;
        (*this).num_allocatable_simd128_registers = num_allocatable_simd128_registers;
        (*this).num_allocatable_simd256_registers = num_allocatable_simd256_registers;
        (*this).allocatable_general_codes_mask = 0;
        (*this).allocatable_float_codes_mask = 0;
        (*this).allocatable_double_codes_mask = 0;
        (*this).allocatable_simd128_codes_mask = 0;
        (*this).allocatable_simd256_codes_mask = 0;
        (*this).allocatable_general_codes = allocatable_general_codes;
        (*this).allocatable_double_codes = allocatable_double_codes;
        (*this).fp_aliasing_kind = fp_aliasing_kind;
        rt::dcheck!((*this).num_general_registers <= Self::MAX_GENERAL_REGISTERS);
        rt::dcheck!((*this).num_double_registers <= Self::MAX_FP_REGISTERS);
        let mut i: i32 = 0;
        while i < (*this).num_allocatable_general_registers {
            (*this).allocatable_general_codes_mask |=
                1i32.wrapping_shl(*(*this).allocatable_general_codes.offset(i as isize) as u32);
            i += 1;
        }
        let mut i: i32 = 0;
        while i < (*this).num_allocatable_double_registers {
            (*this).allocatable_double_codes_mask |=
                1i32.wrapping_shl(*(*this).allocatable_double_codes.offset(i as isize) as u32);
            i += 1;
        }
        if matches!((*this).fp_aliasing_kind, AliasingKind::Combine) {
            (*this).num_float_registers = if (*this).num_double_registers.wrapping_mul(2) <= Self::MAX_FP_REGISTERS {
                (*this).num_double_registers.wrapping_mul(2)
            } else {
                Self::MAX_FP_REGISTERS
            };
            (*this).num_allocatable_float_registers = 0;
            let mut i: i32 = 0;
            while i < (*this).num_allocatable_double_registers {
                'next: {
                    let base_code = (*(*this).allocatable_double_codes.offset(i as isize)).wrapping_mul(2);
                    if base_code >= Self::MAX_FP_REGISTERS {
                        break 'next;
                    }
                    let v = (*this).num_allocatable_float_registers;
                    (*this).num_allocatable_float_registers = v.wrapping_add(1);
                    *(&raw mut (*this).allocatable_float_codes as *mut i32).offset(v as isize) = base_code;
                    let v_2 = (*this).num_allocatable_float_registers;
                    (*this).num_allocatable_float_registers = v_2.wrapping_add(1);
                    *(&raw mut (*this).allocatable_float_codes as *mut i32).offset(v_2 as isize) = base_code + 1;
                    (*this).allocatable_float_codes_mask |= 3i32.wrapping_shl(base_code as u32);
                }
                i += 1;
            }
            (*this).num_simd128_registers = (*this).num_double_registers / 2;
            (*this).num_allocatable_simd128_registers = 0;
            let mut last_simd128_code = *(*this).allocatable_double_codes.add(0) / 2;
            let mut i: i32 = 1;
            while i < (*this).num_allocatable_double_registers {
                let next_simd128_code = *(*this).allocatable_double_codes.offset(i as isize) / 2;
                // This scheme assumes allocatable_double_codes are strictly increasing.
                rt::dcheck!(next_simd128_code >= last_simd128_code);
                if last_simd128_code == next_simd128_code {
                    let v = (*this).num_allocatable_simd128_registers;
                    (*this).num_allocatable_simd128_registers = v.wrapping_add(1);
                    *(&raw mut (*this).allocatable_simd128_codes as *mut i32).offset(v as isize) = next_simd128_code;
                    (*this).allocatable_simd128_codes_mask |= 1i32.wrapping_shl(next_simd128_code as u32);
                }
                last_simd128_code = next_simd128_code;
                i += 1;
            }
        } else if matches!((*this).fp_aliasing_kind, AliasingKind::Overlap) {
            (*this).num_simd128_registers = (*this).num_double_registers;
            (*this).num_float_registers = (*this).num_simd128_registers;
            (*this).num_allocatable_simd128_registers = (*this).num_allocatable_double_registers;
            (*this).num_allocatable_float_registers = (*this).num_allocatable_simd128_registers;
            let mut i: i32 = 0;
            while i < (*this).num_allocatable_float_registers {
                let p = (&raw mut (*this).allocatable_simd128_codes as *mut i32).offset(i as isize);
                *p = *(*this).allocatable_double_codes.offset(i as isize);
                *(&raw mut (*this).allocatable_float_codes as *mut i32).offset(i as isize) = *p;
                *(&raw mut (*this).allocatable_simd256_codes as *mut i32).offset(i as isize) =
                    *(*this).allocatable_double_codes.offset(i as isize);
                i += 1;
            }
            (*this).allocatable_simd128_codes_mask = (*this).allocatable_double_codes_mask;
            (*this).allocatable_float_codes_mask = (*this).allocatable_simd128_codes_mask;
            (*this).num_simd256_registers = (*this).num_double_registers;
            (*this).num_allocatable_simd256_registers = (*this).num_allocatable_double_registers;
            (*this).allocatable_simd256_codes_mask = (*this).allocatable_double_codes_mask;
        } else {
            rt::dcheck!(matches!((*this).fp_aliasing_kind, AliasingKind::Independent));
            rt::dcheck!(!independent_allocatable_simd128_codes.is_null());
            (*this).num_float_registers = (*this).num_double_registers;
            (*this).num_allocatable_float_registers = (*this).num_allocatable_double_registers;
            let mut i: i32 = 0;
            while i < (*this).num_allocatable_float_registers {
                *(&raw mut (*this).allocatable_float_codes as *mut i32).offset(i as isize) =
                    *(*this).allocatable_double_codes.offset(i as isize);
                i += 1;
            }
            (*this).allocatable_float_codes_mask = (*this).allocatable_double_codes_mask;
            for i in 0..num_allocatable_simd128_registers {
                *(&raw mut (*this).allocatable_simd128_codes as *mut i32).offset(i as isize) =
                    *independent_allocatable_simd128_codes.offset(i as isize);
            }
            let mut i: i32 = 0;
            while i < (*this).num_allocatable_simd128_registers {
                (*this).allocatable_simd128_codes_mask |= 1i32
                    .wrapping_shl(*(&raw mut (*this).allocatable_simd128_codes as *mut i32).offset(i as isize) as u32);
                i += 1;
            }
        }
    }
}

// Assert that kFloat32, kFloat64, kSimd128 and kSimd256 are consecutive values.
const _: () = assert!(MachineRepresentation::Simd256 as i32 == MachineRepresentation::Simd128 as i32 + 1);

const _: () = assert!(MachineRepresentation::Simd128 as i32 == MachineRepresentation::Float64 as i32 + 1);

const _: () = assert!(MachineRepresentation::Float64 as i32 == MachineRepresentation::Float32 as i32 + 1);

impl RegisterConfiguration {
    /// Aliasing calculations for floating point registers, when fp_aliasing_kind()
    /// is COMBINE. Currently only implemented for kFloat32, kFloat64, or kSimd128
    /// reps. Returns the number of aliases, and if > 0, alias_base_index is set to
    /// the index of the first alias.
    pub unsafe fn get_aliases(
        this: *const Self,
        rep: MachineRepresentation,
        index: i32,
        other_rep: MachineRepresentation,
        alias_base_index: *mut i32,
    ) -> i32 {
        rt::dcheck!(matches!((*this).fp_aliasing_kind, AliasingKind::Combine));
        rt::dcheck!(is_floating_point(rep) && is_floating_point(other_rep));
        if rep == other_rep {
            *alias_base_index = index;
            return 1;
        }
        let rep_int = rep as i32;
        let other_rep_int = other_rep as i32;
        if rep_int > other_rep_int {
            let shift = rep_int - other_rep_int;
            let base_index = index.wrapping_shl(shift as u32);
            if base_index >= Self::MAX_FP_REGISTERS {
                // Alias indices would be out of FP register range.
                return 0;
            }
            *alias_base_index = base_index;
            return 1i32.wrapping_shl(shift as u32);
        }
        let shift = other_rep_int - rep_int;
        *alias_base_index = index.wrapping_shr(shift as u32);
        1
    }

    /// Returns a value indicating whether two registers alias each other, when
    /// fp_aliasing_kind() is COMBINE. Currently implemented for kFloat32,
    /// kFloat64, or kSimd128 reps.
    pub unsafe fn are_aliases(
        this: *const Self,
        rep: MachineRepresentation,
        index: i32,
        other_rep: MachineRepresentation,
        other_index: i32,
    ) -> bool {
        rt::dcheck!(matches!((*this).fp_aliasing_kind, AliasingKind::Combine));
        rt::dcheck!(is_floating_point(rep) && is_floating_point(other_rep));
        if rep == other_rep {
            return index == other_index;
        }
        let rep_int = rep as i32;
        let other_rep_int = other_rep as i32;
        if rep_int > other_rep_int {
            let shift = rep_int - other_rep_int;
            return index == other_index.wrapping_shr(shift as u32);
        }
        let shift = other_rep_int - rep_int;
        index.wrapping_shr(shift as u32) == other_index
    }
}
