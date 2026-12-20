// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/register-configuration.cc, src/codegen/register-configuration.h

use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_i8_ptr_array_deb9d, unique_ptr_i32_array};
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::codegen::machine_type::{MachineRepresentation, machine_representation};
use crate::src::codegen::register_base::{RegisterBase, kNumRegisters};
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::x64::register_x64::{
    Register, RegisterName, kDoubleCode_xmm0, kDoubleCode_xmm1, kDoubleCode_xmm10, kDoubleCode_xmm11,
    kDoubleCode_xmm12, kDoubleCode_xmm13, kDoubleCode_xmm14, kDoubleCode_xmm2, kDoubleCode_xmm3, kDoubleCode_xmm4,
    kDoubleCode_xmm5, kDoubleCode_xmm6, kDoubleCode_xmm7, kDoubleCode_xmm8, kDoubleCode_xmm9, kFPAliasing,
    kRegCode_r11, kRegCode_r12, kRegCode_r15, kRegCode_r8, kRegCode_r9, kRegCode_rax, kRegCode_rbx, kRegCode_rcx,
    kRegCode_rdi, kRegCode_rdx, kRegCode_rsi,
};
use crate::src::common::globals::{AliasingKind, aliasing_kind};

pub const kMaxAllocatableGeneralRegisterCount: i32 = 11;

pub const kMaxAllocatableDoubleRegisterCount: i32 = 15;

pub static kAllocatableGeneralCodes: rt::Const<[i32; 11]> = rt::Const::new([
    kRegCode_rax as i32,
    kRegCode_rbx as i32,
    kRegCode_rdx as i32,
    kRegCode_rcx as i32,
    kRegCode_rsi as i32,
    kRegCode_rdi as i32,
    kRegCode_r8 as i32,
    kRegCode_r9 as i32,
    kRegCode_r11 as i32,
    kRegCode_r15 as i32,
    kRegCode_r12 as i32,
]);

pub static kAllocatableDoubleCodes: rt::Const<[i32; 15]> = rt::Const::new([
    kDoubleCode_xmm0 as i32,
    kDoubleCode_xmm1 as i32,
    kDoubleCode_xmm2 as i32,
    kDoubleCode_xmm3 as i32,
    kDoubleCode_xmm4 as i32,
    kDoubleCode_xmm5 as i32,
    kDoubleCode_xmm6 as i32,
    kDoubleCode_xmm7 as i32,
    kDoubleCode_xmm8 as i32,
    kDoubleCode_xmm9 as i32,
    kDoubleCode_xmm10 as i32,
    kDoubleCode_xmm11 as i32,
    kDoubleCode_xmm12 as i32,
    kDoubleCode_xmm13 as i32,
    kDoubleCode_xmm14 as i32,
]);

const _: () = assert!(RegisterConfiguration::kMaxGeneralRegisters >= kNumRegisters as i32);

pub unsafe fn get_num_simd128_registers() -> i32 { 0 }

pub unsafe fn get_num_simd256_registers() -> i32 { 0 }

/// Callers on architectures other than Arm expect this to be be constant
/// between build and runtime. Avoid adding variability on other platforms.
pub unsafe fn get_num_allocatable_double_registers() -> i32 { kMaxAllocatableDoubleRegisterCount }

pub unsafe fn get_num_allocatable_simd128_registers() -> i32 { 0 }

pub unsafe fn get_num_allocatable_simd256_registers() -> i32 { 0 }

/// Callers on architectures other than Arm expect this to be be constant
/// between build and runtime. Avoid adding variability on other platforms.
pub unsafe fn get_allocatable_double_codes() -> *const i32 { kAllocatableDoubleCodes.p() as *const i32 }

pub unsafe fn get_allocatable_simd128_codes() -> *const i32 { kAllocatableDoubleCodes.p() as *const i32 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArchDefaultRegisterConfiguration {
    pub base: RegisterConfiguration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArchDefaultRegisterConfiguration_vtable {
    pub destroy: unsafe fn(*mut ArchDefaultRegisterConfiguration),
    pub delete: unsafe fn(*mut ArchDefaultRegisterConfiguration),
}

pub static ArchDefaultRegisterConfiguration_VTABLE: rt::Const<(rt::VTable<ArchDefaultRegisterConfiguration_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ArchDefaultRegisterConfiguration_vtable {
            destroy: ArchDefaultRegisterConfiguration::dtor,
            delete: |p0| unsafe {
                ArchDefaultRegisterConfiguration::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ArchDefaultRegisterConfiguration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterConfiguration::dtor(this as *mut RegisterConfiguration); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterConfiguration::ctor(
            this as *mut RegisterConfiguration,
            kFPAliasing,
            kNumRegisters as i32,
            kNumRegisters as i32,
            get_num_simd128_registers(),
            get_num_simd256_registers(),
            kMaxAllocatableGeneralRegisterCount,
            get_num_allocatable_double_registers(),
            get_num_allocatable_simd128_registers(),
            get_num_allocatable_simd256_registers(),
            kAllocatableGeneralCodes.p() as *const i32,
            get_allocatable_double_codes(),
            get_allocatable_simd128_codes(),
        );
        (*this).base.vptr = &raw const ArchDefaultRegisterConfiguration_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static GetDefaultRegisterConfiguration_object: rt::Global<LeakyObject<ArchDefaultRegisterConfiguration>> =
    rt::Global::zeroed();

pub static GetDefaultRegisterConfiguration_object_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn GetDefaultRegisterConfiguration() -> *mut ArchDefaultRegisterConfiguration {
    if GetDefaultRegisterConfiguration_object_guard.begin() {
        LeakyObject::<ArchDefaultRegisterConfiguration>::base_ctor_233_74a46(
            GetDefaultRegisterConfiguration_object.p(),
        );
        GetDefaultRegisterConfiguration_object_guard.end();
    }
    LeakyObject::<ArchDefaultRegisterConfiguration>::base_get_79fc9(GetDefaultRegisterConfiguration_object.p())
}

/// RestrictedRegisterConfiguration uses the subset of allocatable general
/// registers the architecture support, which results into generating assembly
/// to use less registers. Currently, it's only used by RecordWrite code stub.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RestrictedRegisterConfiguration {
    pub base: RegisterConfiguration,
    pub allocatable_general_register_codes_: unique_ptr_i32_array,
    pub allocatable_general_register_names_: __Cr_unique_ptr_i8_ptr_array_deb9d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RestrictedRegisterConfiguration_vtable {
    pub destroy: unsafe fn(*mut RestrictedRegisterConfiguration),
    pub delete: unsafe fn(*mut RestrictedRegisterConfiguration),
}

pub static RestrictedRegisterConfiguration_VTABLE: rt::Const<(rt::VTable<RestrictedRegisterConfiguration_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RestrictedRegisterConfiguration_vtable {
            destroy: RestrictedRegisterConfiguration::dtor,
            delete: |p0| unsafe {
                RestrictedRegisterConfiguration::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl RestrictedRegisterConfiguration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const RestrictedRegisterConfiguration_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_i8_ptr_array_deb9d::__Cr_dtor_1d923(&raw mut (*this).allocatable_general_register_names_);
        unique_ptr_i32_array::__Cr_dtor_1d923(&raw mut (*this).allocatable_general_register_codes_);
        RegisterConfiguration::dtor(this as *mut RegisterConfiguration);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        num_allocatable_general_registers: i32,
        mut allocatable_general_register_codes: unique_ptr_i32_array,
        mut allocatable_general_register_names: __Cr_unique_ptr_i8_ptr_array_deb9d,
    ) {
        let _allocatable_general_register_codes = rt::guard(&raw mut allocatable_general_register_codes);
        let _allocatable_general_register_names = rt::guard(&raw mut allocatable_general_register_names);
        RegisterConfiguration::ctor(
            this as *mut RegisterConfiguration,
            kFPAliasing,
            kNumRegisters as i32,
            kNumRegisters as i32,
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
        (*this).base.vptr = &raw const RestrictedRegisterConfiguration_VTABLE.0.0.slots as *const rt::Table;
        (*this).allocatable_general_register_codes_ =
            unique_ptr_i32_array::__Cr_new_T_79e49(&raw mut allocatable_general_register_codes);
        (*this).allocatable_general_register_names_ =
            __Cr_unique_ptr_i8_ptr_array_deb9d::__Cr_new_T_79e49(&raw mut allocatable_general_register_names);
    }
}

impl RegisterConfiguration {
    /// Default RegisterConfigurations for the target architecture.
    pub unsafe fn Default_() -> *const Self { GetDefaultRegisterConfiguration() as *const Self }

    pub unsafe fn RestrictGeneralRegisters(registers: RegListBase<Register>) -> *const Self {
        let num = registers.Count() as i32;
        let mut codes =
            unique_ptr_i32_array::new_445(rt::operator_new(rt::array_size::<i32>(num as usize, 0)) as *mut i32);
        let _codes = rt::guard(&raw mut codes);
        let mut names = __Cr_unique_ptr_i8_ptr_array_deb9d::new_445(rt::operator_new(rt::array_size::<*const i8>(
            num as usize,
            0,
        )) as *mut *const i8);
        let _names = rt::guard(&raw mut names);
        let mut counter: i32 = 0;
        let mut i: i32 = 0;
        while i < Self::num_allocatable_general_registers(Self::Default_()) {
            let reg = RegisterBase::<Register>::internal_from_code_i8_468cf(Self::GetAllocatableGeneralCode(
                Self::Default_(),
                i,
            ) as i8);
            if registers.has(reg) {
                *codes.__Cr_op_index_usize_const_49957(counter as usize) = reg.base.code() as i32;
                *names.__Cr_op_index_usize_const_49957(counter as usize) =
                    RegisterName(RegisterBase::<Register>::internal_from_code_i8_468cf(i as i8));
                counter = counter.wrapping_add(1);
            }
            i += 1;
        }
        let p_3 =
            rt::operator_new(size_of::<RestrictedRegisterConfiguration>()) as *mut RestrictedRegisterConfiguration;
        RestrictedRegisterConfiguration::ctor(
            p_3,
            num,
            unique_ptr_i32_array::__Cr_new_T_79e49(&raw mut codes),
            __Cr_unique_ptr_i8_ptr_array_deb9d::__Cr_new_T_79e49(&raw mut names),
        );
        p_3 as *const Self
    }

    pub unsafe fn ctor(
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
        (*this).vptr = &raw const RegisterConfiguration_VTABLE.0.0.slots as *const rt::Table;
        (*this).num_general_registers_ = num_general_registers;
        (*this).num_float_registers_ = 0;
        (*this).num_double_registers_ = num_double_registers;
        (*this).num_simd128_registers_ = num_simd128_registers;
        (*this).num_simd256_registers_ = num_simd256_registers;
        (*this).num_allocatable_general_registers_ = num_allocatable_general_registers;
        (*this).num_allocatable_float_registers_ = 0;
        (*this).num_allocatable_double_registers_ = num_allocatable_double_registers;
        (*this).num_allocatable_simd128_registers_ = num_allocatable_simd128_registers;
        (*this).num_allocatable_simd256_registers_ = num_allocatable_simd256_registers;
        (*this).allocatable_general_codes_mask_ = 0;
        (*this).allocatable_float_codes_mask_ = 0;
        (*this).allocatable_double_codes_mask_ = 0;
        (*this).allocatable_simd128_codes_mask_ = 0;
        (*this).allocatable_simd256_codes_mask_ = 0;
        (*this).allocatable_general_codes_ = allocatable_general_codes;
        (*this).allocatable_double_codes_ = allocatable_double_codes;
        (*this).fp_aliasing_kind_ = fp_aliasing_kind;
        let mut i: i32 = 0;
        while i < (*this).num_allocatable_general_registers_ {
            (*this).allocatable_general_codes_mask_ |=
                1i32.wrapping_shl(*(*this).allocatable_general_codes_.offset(i as isize) as u32);
            i += 1;
        }
        let mut i: i32 = 0;
        while i < (*this).num_allocatable_double_registers_ {
            (*this).allocatable_double_codes_mask_ |=
                1i32.wrapping_shl(*(*this).allocatable_double_codes_.offset(i as isize) as u32);
            i += 1;
        }
        if (*this).fp_aliasing_kind_ == aliasing_kind::kCombine {
            (*this).num_float_registers_ = if (*this).num_double_registers_.wrapping_mul(2) <= Self::kMaxFPRegisters {
                (*this).num_double_registers_.wrapping_mul(2)
            } else {
                Self::kMaxFPRegisters
            };
            (*this).num_allocatable_float_registers_ = 0;
            let mut i: i32 = 0;
            while i < (*this).num_allocatable_double_registers_ {
                'next: {
                    let base_code = (*(*this).allocatable_double_codes_.offset(i as isize)).wrapping_mul(2);
                    if base_code >= Self::kMaxFPRegisters {
                        break 'next;
                    }
                    let v_1 = (*this).num_allocatable_float_registers_;
                    (*this).num_allocatable_float_registers_ = v_1.wrapping_add(1);
                    *(&raw mut (*this).allocatable_float_codes_ as *mut i32).offset(v_1 as isize) = base_code;
                    let v_2 = (*this).num_allocatable_float_registers_;
                    (*this).num_allocatable_float_registers_ = v_2.wrapping_add(1);
                    *(&raw mut (*this).allocatable_float_codes_ as *mut i32).offset(v_2 as isize) = base_code + 1;
                    (*this).allocatable_float_codes_mask_ |= 3i32.wrapping_shl(base_code as u32);
                }
                i += 1;
            }
            (*this).num_simd128_registers_ = (*this).num_double_registers_ / 2;
            (*this).num_allocatable_simd128_registers_ = 0;
            let mut last_simd128_code = *(*this).allocatable_double_codes_.add(0) / 2;
            let mut i: i32 = 1;
            while i < (*this).num_allocatable_double_registers_ {
                let next_simd128_code = *(*this).allocatable_double_codes_.offset(i as isize) / 2;
                // This scheme assumes allocatable_double_codes_ are strictly increasing.
                if last_simd128_code == next_simd128_code {
                    let v_3 = (*this).num_allocatable_simd128_registers_;
                    (*this).num_allocatable_simd128_registers_ = v_3.wrapping_add(1);
                    *(&raw mut (*this).allocatable_simd128_codes_ as *mut i32).offset(v_3 as isize) = next_simd128_code;
                    (*this).allocatable_simd128_codes_mask_ |= 1i32.wrapping_shl(next_simd128_code as u32);
                }
                last_simd128_code = next_simd128_code;
                i += 1;
            }
        } else if (*this).fp_aliasing_kind_ == aliasing_kind::kOverlap {
            (*this).num_simd128_registers_ = (*this).num_double_registers_;
            (*this).num_float_registers_ = (*this).num_simd128_registers_;
            (*this).num_allocatable_simd128_registers_ = (*this).num_allocatable_double_registers_;
            (*this).num_allocatable_float_registers_ = (*this).num_allocatable_simd128_registers_;
            let mut i: i32 = 0;
            while i < (*this).num_allocatable_float_registers_ {
                let p_4 = (&raw mut (*this).allocatable_simd128_codes_ as *mut i32).offset(i as isize);
                *p_4 = *(*this).allocatable_double_codes_.offset(i as isize);
                *(&raw mut (*this).allocatable_float_codes_ as *mut i32).offset(i as isize) = *p_4;
                *(&raw mut (*this).allocatable_simd256_codes_ as *mut i32).offset(i as isize) =
                    *(*this).allocatable_double_codes_.offset(i as isize);
                i += 1;
            }
            (*this).allocatable_simd128_codes_mask_ = (*this).allocatable_double_codes_mask_;
            (*this).allocatable_float_codes_mask_ = (*this).allocatable_simd128_codes_mask_;
            (*this).num_simd256_registers_ = (*this).num_double_registers_;
            (*this).num_allocatable_simd256_registers_ = (*this).num_allocatable_double_registers_;
            (*this).allocatable_simd256_codes_mask_ = (*this).allocatable_double_codes_mask_;
        } else {
            (*this).num_float_registers_ = (*this).num_double_registers_;
            (*this).num_allocatable_float_registers_ = (*this).num_allocatable_double_registers_;
            let mut i: i32 = 0;
            while i < (*this).num_allocatable_float_registers_ {
                *(&raw mut (*this).allocatable_float_codes_ as *mut i32).offset(i as isize) =
                    *(*this).allocatable_double_codes_.offset(i as isize);
                i += 1;
            }
            (*this).allocatable_float_codes_mask_ = (*this).allocatable_double_codes_mask_;
            for i in 0..num_allocatable_simd128_registers {
                *(&raw mut (*this).allocatable_simd128_codes_ as *mut i32).offset(i as isize) =
                    *independent_allocatable_simd128_codes.offset(i as isize);
            }
            let mut i: i32 = 0;
            while i < (*this).num_allocatable_simd128_registers_ {
                (*this).allocatable_simd128_codes_mask_ |= 1i32
                    .wrapping_shl(*(&raw mut (*this).allocatable_simd128_codes_ as *mut i32).offset(i as isize) as u32);
                i += 1;
            }
        }
    }
}

// Assert that kFloat32, kFloat64, kSimd128 and kSimd256 are consecutive values.
const _: () = assert!(machine_representation::kSimd256 as i32 == machine_representation::kSimd128 as i32 + 1);

const _: () = assert!(machine_representation::kSimd128 as i32 == machine_representation::kFloat64 as i32 + 1);

const _: () = assert!(machine_representation::kFloat64 as i32 == machine_representation::kFloat32 as i32 + 1);

impl RegisterConfiguration {
    /// Aliasing calculations for floating point registers, when fp_aliasing_kind()
    /// is COMBINE. Currently only implemented for kFloat32, kFloat64, or kSimd128
    /// reps. Returns the number of aliases, and if > 0, alias_base_index is set to
    /// the index of the first alias.
    pub unsafe fn GetAliases(
        this: *const Self,
        rep: MachineRepresentation,
        index: i32,
        other_rep: MachineRepresentation,
        alias_base_index: *mut i32,
    ) -> i32 {
        if rep == other_rep {
            *alias_base_index = index;
            return 1;
        }
        let rep_int = rep as i32;
        let other_rep_int = other_rep as i32;
        if rep_int > other_rep_int {
            let shift = rep_int - other_rep_int;
            let base_index = index.wrapping_shl(shift as u32);
            if base_index >= Self::kMaxFPRegisters {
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
    pub unsafe fn AreAliases(
        this: *const Self,
        rep: MachineRepresentation,
        index: i32,
        other_rep: MachineRepresentation,
        other_index: i32,
    ) -> bool {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterConfiguration_vtable {
    pub destroy: unsafe fn(*mut RegisterConfiguration),
    pub delete: unsafe fn(*mut RegisterConfiguration),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterConfiguration {
    pub vptr: *const rt::Table,
    pub num_general_registers_: i32,
    pub num_float_registers_: i32,
    pub num_double_registers_: i32,
    pub num_simd128_registers_: i32,
    pub num_simd256_registers_: i32,
    pub num_allocatable_general_registers_: i32,
    pub num_allocatable_float_registers_: i32,
    pub num_allocatable_double_registers_: i32,
    pub num_allocatable_simd128_registers_: i32,
    pub num_allocatable_simd256_registers_: i32,
    pub allocatable_general_codes_mask_: i32,
    pub allocatable_float_codes_mask_: i32,
    pub allocatable_double_codes_mask_: i32,
    pub allocatable_simd128_codes_mask_: i32,
    pub allocatable_simd256_codes_mask_: i32,
    pub allocatable_general_codes_: *const i32,
    pub allocatable_float_codes_: [i32; RegisterConfiguration::kMaxFPRegisters as usize],
    pub allocatable_double_codes_: *const i32,
    pub allocatable_simd128_codes_: [i32; RegisterConfiguration::kMaxFPRegisters as usize],
    pub allocatable_simd256_codes_: [i32; RegisterConfiguration::kMaxFPRegisters as usize],
    pub fp_aliasing_kind_: AliasingKind,
}

pub static RegisterConfiguration_VTABLE: rt::Const<(rt::VTable<RegisterConfiguration_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegisterConfiguration_vtable {
            destroy: RegisterConfiguration::dtor,
            delete: |p0| unsafe {
                RegisterConfiguration::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl RegisterConfiguration {
    /// Architecture independent maxes.
    pub const kMaxGeneralRegisters: i32 = 32;

    pub const kMaxFPRegisters: i32 = 32;

    pub const kMaxRegisters: i32 = 32;

    #[inline]
    pub unsafe fn num_general_registers(this: *const Self) -> i32 { (*this).num_general_registers_ }

    #[inline]
    pub unsafe fn num_float_registers(this: *const Self) -> i32 { (*this).num_float_registers_ }

    #[inline]
    pub unsafe fn num_double_registers(this: *const Self) -> i32 { (*this).num_double_registers_ }

    #[inline]
    pub unsafe fn num_simd128_registers(this: *const Self) -> i32 { (*this).num_simd128_registers_ }

    #[inline]
    pub unsafe fn num_simd256_registers(this: *const Self) -> i32 { (*this).num_simd256_registers_ }

    #[inline]
    pub unsafe fn num_allocatable_general_registers(this: *const Self) -> i32 {
        (*this).num_allocatable_general_registers_
    }

    #[inline]
    pub unsafe fn num_allocatable_float_registers(this: *const Self) -> i32 { (*this).num_allocatable_float_registers_ }

    /// Caution: this value depends on the current cpu and may change between
    /// build and runtime. At the time of writing, the only architecture with a
    /// variable allocatable double register set is Arm.
    #[inline]
    pub unsafe fn num_allocatable_double_registers(this: *const Self) -> i32 {
        (*this).num_allocatable_double_registers_
    }

    #[inline]
    pub unsafe fn num_allocatable_simd128_registers(this: *const Self) -> i32 {
        (*this).num_allocatable_simd128_registers_
    }

    #[inline]
    pub unsafe fn num_allocatable_simd256_registers(this: *const Self) -> i32 {
        (*this).num_allocatable_simd256_registers_
    }

    #[inline]
    pub unsafe fn allocatable_general_codes_mask(this: *const Self) -> i32 { (*this).allocatable_general_codes_mask_ }

    #[inline]
    pub unsafe fn allocatable_double_codes_mask(this: *const Self) -> i32 { (*this).allocatable_double_codes_mask_ }

    #[inline]
    pub unsafe fn GetAllocatableGeneralCode(this: *const Self, index: i32) -> i32 {
        *(*this).allocatable_general_codes_.offset(index as isize)
    }

    #[inline]
    pub unsafe fn IsAllocatableGeneralCode(this: *const Self, index: i32) -> bool {
        (1i32.wrapping_shl(index as u32) & (*this).allocatable_general_codes_mask_) != 0
    }

    #[inline]
    pub unsafe fn GetAllocatableFloatCode(this: *const Self, index: i32) -> i32 {
        *(&raw const (*this).allocatable_float_codes_ as *const i32).offset(index as isize)
    }

    #[inline]
    pub unsafe fn GetAllocatableDoubleCode(this: *const Self, index: i32) -> i32 {
        *(*this).allocatable_double_codes_.offset(index as isize)
    }

    #[inline]
    pub unsafe fn GetAllocatableSimd128Code(this: *const Self, index: i32) -> i32 {
        *(&raw const (*this).allocatable_simd128_codes_ as *const i32).offset(index as isize)
    }

    #[inline]
    pub unsafe fn GetAllocatableSimd256Code(this: *const Self, index: i32) -> i32 {
        *(&raw const (*this).allocatable_simd256_codes_ as *const i32).offset(index as isize)
    }

    #[inline]
    pub unsafe fn allocatable_general_codes(this: *const Self) -> *const i32 { (*this).allocatable_general_codes_ }

    #[inline]
    pub unsafe fn allocatable_float_codes(this: *const Self) -> *const i32 {
        &raw const (*this).allocatable_float_codes_ as *const i32
    }

    #[inline]
    pub unsafe fn allocatable_double_codes(this: *const Self) -> *const i32 { (*this).allocatable_double_codes_ }

    #[inline]
    pub unsafe fn allocatable_simd128_codes(this: *const Self) -> *const i32 {
        &raw const (*this).allocatable_simd128_codes_ as *const i32
    }

    #[inline]
    pub unsafe fn allocatable_simd256_codes(this: *const Self) -> *const i32 {
        &raw const (*this).allocatable_simd256_codes_ as *const i32
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}
