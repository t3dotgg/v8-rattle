// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/register-configuration.cc, src/codegen/register-configuration.h

use std::ptr;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray};
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::register_base::{NUM_REGISTERS, RegisterBase};
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::x64::register_x64::{DoubleRegisterCode, FP_ALIASING, Register, RegisterCode, register_name};
use crate::src::common::globals::AliasingKind;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::codegen::machine_type::is_floating_point};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterConfiguration {
    pub vptr: Ptr<rt::Table>,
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
    pub allocatable_general_codes: Ptr<i32>,
    pub allocatable_float_codes: [i32; RegisterConfiguration::MAX_FP_REGISTERS as usize],
    pub allocatable_double_codes: Ptr<i32>,
    pub allocatable_simd128_codes: [i32; RegisterConfiguration::MAX_FP_REGISTERS as usize],
    pub allocatable_simd256_codes: [i32; RegisterConfiguration::MAX_FP_REGISTERS as usize],
    pub fp_aliasing_kind: AliasingKind,
}

impl RegisterConfiguration {
    /// Architecture independent maxes.
    pub const MAX_GENERAL_REGISTERS: i32 = 32;

    pub const MAX_FP_REGISTERS: i32 = 32;

    pub const MAX_REGISTERS: i32 = 32;

    pub unsafe fn default_plain() -> *const Self { Self::default().raw() }

    #[inline]
    pub unsafe fn num_general_registers(&self) -> i32 { self.num_general_registers }

    #[inline]
    pub unsafe fn num_float_registers(&self) -> i32 { self.num_float_registers }

    #[inline]
    pub unsafe fn num_double_registers(&self) -> i32 { self.num_double_registers }

    #[inline]
    pub unsafe fn num_simd128_registers(&self) -> i32 { self.num_simd128_registers }

    #[inline]
    pub unsafe fn num_simd256_registers(&self) -> i32 { self.num_simd256_registers }

    #[inline]
    pub unsafe fn num_allocatable_general_registers(&self) -> i32 { self.num_allocatable_general_registers }

    #[inline]
    pub unsafe fn num_allocatable_float_registers(&self) -> i32 { self.num_allocatable_float_registers }

    /// Caution: this value depends on the current cpu and may change between
    /// build and runtime. At the time of writing, the only architecture with a
    /// variable allocatable double register set is Arm.
    #[inline]
    pub unsafe fn num_allocatable_double_registers(&self) -> i32 { self.num_allocatable_double_registers }

    #[inline]
    pub unsafe fn num_allocatable_simd128_registers(&self) -> i32 { self.num_allocatable_simd128_registers }

    #[inline]
    pub unsafe fn num_allocatable_simd256_registers(&self) -> i32 { self.num_allocatable_simd256_registers }

    #[inline]
    pub unsafe fn allocatable_general_codes_mask(&self) -> i32 { self.allocatable_general_codes_mask }

    #[inline]
    pub unsafe fn allocatable_double_codes_mask(&self) -> i32 { self.allocatable_double_codes_mask }

    #[inline]
    // DCHECK(index >= 0 && index < num_allocatable_general_registers());
    pub unsafe fn get_allocatable_general_code(&self, index: i32) -> i32 {
        *self.allocatable_general_codes.offset(index as isize)
    }

    #[inline]
    pub unsafe fn is_allocatable_general_code(&self, index: i32) -> bool {
        (1i32.wrapping_shl(index as u32) & self.allocatable_general_codes_mask) != 0
    }

    #[inline]
    // DCHECK(index >= 0 && index < num_allocatable_float_registers());
    pub unsafe fn get_allocatable_float_code(&self, index: i32) -> i32 {
        *self.allocatable_float_codes.p().cast::<i32>().offset(index as isize)
    }

    #[inline]
    // DCHECK(index >= 0 && index < num_allocatable_double_registers());
    pub unsafe fn get_allocatable_double_code(&self, index: i32) -> i32 {
        *self.allocatable_double_codes.offset(index as isize)
    }

    #[inline]
    // DCHECK(index >= 0 && index < num_allocatable_simd128_registers());
    pub unsafe fn get_allocatable_simd128_code(&self, index: i32) -> i32 {
        *self.allocatable_simd128_codes.p().cast::<i32>().offset(index as isize)
    }

    #[inline]
    // DCHECK(index >= 0 && index < num_allocatable_simd256_registers());
    pub unsafe fn get_allocatable_simd256_code(&self, index: i32) -> i32 {
        *self.allocatable_simd256_codes.p().cast::<i32>().offset(index as isize)
    }

    #[inline]
    pub unsafe fn allocatable_general_codes(&self) -> Ptr<i32> { self.allocatable_general_codes }

    #[inline]
    pub unsafe fn allocatable_float_codes(&self) -> Ptr<i32> { self.allocatable_float_codes.p().cast() }

    #[inline]
    pub unsafe fn allocatable_double_codes(&self) -> Ptr<i32> { self.allocatable_double_codes }

    #[inline]
    pub unsafe fn allocatable_simd128_codes(&self) -> Ptr<i32> { self.allocatable_simd128_codes.p().cast() }

    #[inline]
    pub unsafe fn allocatable_simd256_codes(&self) -> Ptr<i32> { self.allocatable_simd256_codes.p().cast() }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<RegisterConfigurationVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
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
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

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
pub unsafe fn get_allocatable_double_codes() -> Ptr<i32> { ALLOCATABLE_DOUBLE_CODES.p().cast() }

pub unsafe fn get_allocatable_simd128_codes() -> Ptr<i32> { ALLOCATABLE_DOUBLE_CODES.p().cast() }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArchDefaultRegisterConfiguration {
    pub base: RegisterConfiguration,
}

rt::derives!(ArchDefaultRegisterConfiguration, base: RegisterConfiguration);

impl ArchDefaultRegisterConfiguration {
    #[inline]
    pub unsafe fn destroy(&self) { RegisterConfiguration::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        RegisterConfiguration::construct(
            self,
            FP_ALIASING,
            NUM_REGISTERS as i32,
            NUM_REGISTERS as i32,
            get_num_simd128_registers(),
            get_num_simd256_registers(),
            MAX_ALLOCATABLE_GENERAL_REGISTER_COUNT,
            get_num_allocatable_double_registers(),
            get_num_allocatable_simd128_registers(),
            get_num_allocatable_simd256_registers(),
            ALLOCATABLE_GENERAL_CODES.p().cast(),
            get_allocatable_double_codes(),
            get_allocatable_simd128_codes(),
        );
        self.m().vptr = Ptr::new(rt::table!(ARCH_DEFAULT_REGISTER_CONFIGURATION_VTABLE));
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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

pub unsafe fn get_default_register_configuration() -> Ptr<ArchDefaultRegisterConfiguration> {
    if GET_DEFAULT_REGISTER_CONFIGURATION_OBJECT_GUARD.begin() {
        GET_DEFAULT_REGISTER_CONFIGURATION_OBJECT.p().construct_arch_default_register_configuration();
        GET_DEFAULT_REGISTER_CONFIGURATION_OBJECT_GUARD.end();
    }
    GET_DEFAULT_REGISTER_CONFIGURATION_OBJECT.p().get()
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
    pub allocatable_general_register_codes: UniquePtrArray<DefaultDeleteArray<[i32; 0]>, i32>,
    pub allocatable_general_register_names: UniquePtrArray<DefaultDeleteArray<[Ptr<i8>; 0]>, Ptr<i8>>,
}

rt::derives!(RestrictedRegisterConfiguration, base: RegisterConfiguration);

impl RestrictedRegisterConfiguration {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(RESTRICTED_REGISTER_CONFIGURATION_VTABLE));
        self.allocatable_general_register_names.destroy();
        self.allocatable_general_register_codes.destroy();
        RegisterConfiguration::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        num_allocatable_general_registers: i32,
        mut allocatable_general_register_codes: UniquePtrArray<DefaultDeleteArray<[i32; 0]>, i32>,
        mut allocatable_general_register_names: UniquePtrArray<DefaultDeleteArray<[Ptr<i8>; 0]>, Ptr<i8>>,
    ) {
        let _allocatable_general_register_codes = rt::guard(allocatable_general_register_codes.p());
        let _allocatable_general_register_names = rt::guard(allocatable_general_register_names.p());
        RegisterConfiguration::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(RESTRICTED_REGISTER_CONFIGURATION_VTABLE));
        self.m().allocatable_general_register_codes = UniquePtrArray::new_move(allocatable_general_register_codes.p());
        self.m().allocatable_general_register_names = UniquePtrArray::new_move(allocatable_general_register_names.p());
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
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

impl RegisterConfiguration {
    /// Default RegisterConfigurations for the target architecture.
    pub unsafe fn default() -> Ptr<Self> { get_default_register_configuration().cast() }

    pub unsafe fn restrict_general_registers(registers: RegListBase<Register>) -> Ptr<Self> {
        let num = registers.count() as i32;
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[i32; 0]>, i32>,
            codes = UniquePtrArray::<DefaultDeleteArray<[i32; 0]>, i32>::with_ptr(
                rt::operator_new_array(rt::array_size::<i32>(num as usize, 0)).cast()
            )
        );
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[Ptr<i8>; 0]>, Ptr<i8>>,
            names = UniquePtrArray::<DefaultDeleteArray<[Ptr<i8>; 0]>, Ptr<i8>>::with_ptr(
                rt::operator_new_array(rt::array_size::<Ptr<i8>>(num as usize, 0)).cast()
            )
        );
        let mut counter: i32 = 0;
        let mut i: i32 = 0;
        while i < Self::default().num_allocatable_general_registers() {
            let reg = RegisterBase::<Register>::from_code(Self::default().get_allocatable_general_code(i) as i8);
            if registers.has(reg) {
                rt::dcheck!(counter < num);
                *codes.index(counter as usize).m() = reg.code() as i32;
                *names.index(counter as usize).m() = register_name(RegisterBase::from_code(i as i8));
                counter = counter.wrapping_add(1);
            }
            i += 1;
        }
        let p =
            rt::operator_new(size_of::<RestrictedRegisterConfiguration>()).cast::<RestrictedRegisterConfiguration>();
        p.construct(num, UniquePtrArray::new_move(codes.p()), UniquePtrArray::new_move(names.p()));
        p.cast()
    }

    pub unsafe fn construct(
        &self,
        fp_aliasing_kind: AliasingKind,
        num_general_registers: i32,
        num_double_registers: i32,
        num_simd128_registers: i32,
        num_simd256_registers: i32,
        num_allocatable_general_registers: i32,
        num_allocatable_double_registers: i32,
        num_allocatable_simd128_registers: i32,
        num_allocatable_simd256_registers: i32,
        allocatable_general_codes: Ptr<i32>,
        allocatable_double_codes: Ptr<i32>,
        independent_allocatable_simd128_codes: Ptr<i32>,
    ) {
        self.m().vptr = Ptr::new(rt::table!(REGISTER_CONFIGURATION_VTABLE));
        self.m().num_general_registers = num_general_registers;
        self.m().num_float_registers = 0;
        self.m().num_double_registers = num_double_registers;
        self.m().num_simd128_registers = num_simd128_registers;
        self.m().num_simd256_registers = num_simd256_registers;
        self.m().num_allocatable_general_registers = num_allocatable_general_registers;
        self.m().num_allocatable_float_registers = 0;
        self.m().num_allocatable_double_registers = num_allocatable_double_registers;
        self.m().num_allocatable_simd128_registers = num_allocatable_simd128_registers;
        self.m().num_allocatable_simd256_registers = num_allocatable_simd256_registers;
        self.m().allocatable_general_codes_mask = 0;
        self.m().allocatable_float_codes_mask = 0;
        self.m().allocatable_double_codes_mask = 0;
        self.m().allocatable_simd128_codes_mask = 0;
        self.m().allocatable_simd256_codes_mask = 0;
        self.m().allocatable_general_codes = allocatable_general_codes;
        self.m().allocatable_double_codes = allocatable_double_codes;
        self.m().fp_aliasing_kind = fp_aliasing_kind;
        rt::dcheck!(self.num_general_registers <= Self::MAX_GENERAL_REGISTERS);
        rt::dcheck!(self.num_double_registers <= Self::MAX_FP_REGISTERS);
        let mut i: i32 = 0;
        while i < self.num_allocatable_general_registers {
            self.m().allocatable_general_codes_mask |=
                1i32.wrapping_shl(*self.allocatable_general_codes.offset(i as isize) as u32);
            i += 1;
        }
        let mut i: i32 = 0;
        while i < self.num_allocatable_double_registers {
            self.m().allocatable_double_codes_mask |=
                1i32.wrapping_shl(*self.allocatable_double_codes.offset(i as isize) as u32);
            i += 1;
        }
        if matches!(self.fp_aliasing_kind, AliasingKind::Combine) {
            self.m().num_float_registers = if self.num_double_registers.wrapping_mul(2) <= Self::MAX_FP_REGISTERS {
                self.num_double_registers.wrapping_mul(2)
            } else {
                Self::MAX_FP_REGISTERS
            };
            self.m().num_allocatable_float_registers = 0;
            let mut i: i32 = 0;
            while i < self.num_allocatable_double_registers {
                'next: {
                    let base_code = (*self.allocatable_double_codes.offset(i as isize)).wrapping_mul(2);
                    if base_code >= Self::MAX_FP_REGISTERS {
                        break 'next;
                    }
                    let v = self.num_allocatable_float_registers;
                    self.m().num_allocatable_float_registers = v.wrapping_add(1);
                    *self.allocatable_float_codes.p().cast::<i32>().offset(v as isize).m() = base_code;
                    let v_2 = self.num_allocatable_float_registers;
                    self.m().num_allocatable_float_registers = v_2.wrapping_add(1);
                    *self.allocatable_float_codes.p().cast::<i32>().offset(v_2 as isize).m() = base_code + 1;
                    self.m().allocatable_float_codes_mask |= 3i32.wrapping_shl(base_code as u32);
                }
                i += 1;
            }
            self.m().num_simd128_registers = self.num_double_registers / 2;
            self.m().num_allocatable_simd128_registers = 0;
            let mut last_simd128_code = *self.allocatable_double_codes.add(0) / 2;
            let mut i: i32 = 1;
            while i < self.num_allocatable_double_registers {
                let next_simd128_code = *self.allocatable_double_codes.offset(i as isize) / 2;
                // This scheme assumes allocatable_double_codes are strictly increasing.
                rt::dcheck!(next_simd128_code >= last_simd128_code);
                if last_simd128_code == next_simd128_code {
                    let v = self.num_allocatable_simd128_registers;
                    self.m().num_allocatable_simd128_registers = v.wrapping_add(1);
                    *self.allocatable_simd128_codes.p().cast::<i32>().offset(v as isize).m() = next_simd128_code;
                    self.m().allocatable_simd128_codes_mask |= 1i32.wrapping_shl(next_simd128_code as u32);
                }
                last_simd128_code = next_simd128_code;
                i += 1;
            }
        } else if matches!(self.fp_aliasing_kind, AliasingKind::Overlap) {
            self.m().num_simd128_registers = self.num_double_registers;
            self.m().num_float_registers = self.num_simd128_registers;
            self.m().num_allocatable_simd128_registers = self.num_allocatable_double_registers;
            self.m().num_allocatable_float_registers = self.num_allocatable_simd128_registers;
            let mut i: i32 = 0;
            while i < self.num_allocatable_float_registers {
                let p = self.allocatable_simd128_codes.p().cast::<i32>().offset(i as isize);
                *p.m() = *self.allocatable_double_codes.offset(i as isize);
                *self.allocatable_float_codes.p().cast::<i32>().offset(i as isize).m() = *p;
                *self.allocatable_simd256_codes.p().cast::<i32>().offset(i as isize).m() =
                    *self.allocatable_double_codes.offset(i as isize);
                i += 1;
            }
            self.m().allocatable_simd128_codes_mask = self.allocatable_double_codes_mask;
            self.m().allocatable_float_codes_mask = self.allocatable_simd128_codes_mask;
            self.m().num_simd256_registers = self.num_double_registers;
            self.m().num_allocatable_simd256_registers = self.num_allocatable_double_registers;
            self.m().allocatable_simd256_codes_mask = self.allocatable_double_codes_mask;
        } else {
            rt::dcheck!(matches!(self.fp_aliasing_kind, AliasingKind::Independent));
            rt::dcheck!(!independent_allocatable_simd128_codes.is_null());
            self.m().num_float_registers = self.num_double_registers;
            self.m().num_allocatable_float_registers = self.num_allocatable_double_registers;
            let mut i: i32 = 0;
            while i < self.num_allocatable_float_registers {
                *self.allocatable_float_codes.p().cast::<i32>().offset(i as isize).m() =
                    *self.allocatable_double_codes.offset(i as isize);
                i += 1;
            }
            self.m().allocatable_float_codes_mask = self.allocatable_double_codes_mask;
            for i in 0..num_allocatable_simd128_registers {
                *self.allocatable_simd128_codes.p().cast::<i32>().offset(i as isize).m() =
                    *independent_allocatable_simd128_codes.offset(i as isize);
            }
            let mut i: i32 = 0;
            while i < self.num_allocatable_simd128_registers {
                self.m().allocatable_simd128_codes_mask |=
                    1i32.wrapping_shl(*self.allocatable_simd128_codes.p().cast::<i32>().offset(i as isize) as u32);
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
        &self,
        rep: MachineRepresentation,
        index: i32,
        other_rep: MachineRepresentation,
        alias_base_index: Ptr<i32>,
    ) -> i32 {
        rt::dcheck!(matches!(self.fp_aliasing_kind, AliasingKind::Combine));
        rt::dcheck!(is_floating_point(rep) && is_floating_point(other_rep));
        if rep == other_rep {
            *alias_base_index.m() = index;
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
            *alias_base_index.m() = base_index;
            return 1i32.wrapping_shl(shift as u32);
        }
        let shift = other_rep_int - rep_int;
        *alias_base_index.m() = index.wrapping_shr(shift as u32);
        1
    }

    /// Returns a value indicating whether two registers alias each other, when
    /// fp_aliasing_kind() is COMBINE. Currently implemented for kFloat32,
    /// kFloat64, or kSimd128 reps.
    pub unsafe fn are_aliases(
        &self,
        rep: MachineRepresentation,
        index: i32,
        other_rep: MachineRepresentation,
        other_index: i32,
    ) -> bool {
        rt::dcheck!(matches!(self.fp_aliasing_kind, AliasingKind::Combine));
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
