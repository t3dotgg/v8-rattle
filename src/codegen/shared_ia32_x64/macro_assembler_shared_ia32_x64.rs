// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/shared-ia32-x64/macro-assembler-shared-ia32-x64.cc, src/codegen/shared-ia32-x64/macro-assembler-shared-ia32-x64.h

use crate::lib::memory::UniquePtrAssemblerBuffer;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::utility::swap_ref;
use crate::lib::variant::variant_2;
use crate::opaque::CodeObjectRequiredTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, CpuFeatureScope};
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::x64::assembler_x64::{
    Addsd, Addss, Andps, Assembler, Cvtps2pd, Immediate, Insertps, Movd, Movddup, Movsd, Movss, Movups, Operand,
    Pblendw, Pextrb, Pextrw, Pmovsxbw, Pmovsxdq, Pmovsxwd, Pmovzxbw, Pmovzxdq, Pmovzxwd, Pshufhw, Pshuflw, Psllw,
    Psraw, Psrlq, Psrlw, RoundingMode, Roundsd, Roundss, Sqrtsd, Ucomisd, Ucomiss, Vaddsd, Vaddss, Vandps, Vcvtps2pd,
    Vinsertps, Vmovd, Vmovddup, Vmovdqu, Vmovsd, Vmovss, Vmovups, Vpblendw, Vpextrb, Vpextrw, Vpmovsxbw, Vpmovsxdq,
    Vpmovsxwd, Vpmovzxbw, Vpmovzxdq, Vpmovzxwd, Vpshufhw, Vpshuflw, Vpsllw, Vpsraw, Vpsrlq, Vpsrlw, Vroundsd, Vroundss,
    Vsqrtsd, Vucomisd, Vucomiss,
};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::DOUBLE_SIZE;
use crate::src::execution::isolate::Isolate;
use crate::src::utils::allocation::Malloced;
use crate::src::utils::utils::{is_uint32_i32, truncate_to_int3};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;

// For WebAssembly we care about the full floating point register. If we are not
// running Wasm, we can get away with saving half of those registers.

pub const STACK_SAVED_SAVED_FP_SIZE: i32 = 2 * DOUBLE_SIZE;

/// Base class for SharedMacroAssembler. This class contains macro-assembler
/// functions that can be shared across ia32 and x64 without any template
/// machinery, i.e. does not require the CRTP pattern that
/// SharedMacroAssembler exposes. This allows us to keep the bulk of
/// definition inside a separate source file, rather than putting everything
/// inside this header.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMacroAssemblerBase {
    pub base: MacroAssemblerBase,
}

pub trait Construct<T, U>: Sized {
    unsafe fn construct(
        this: *mut SharedMacroAssemblerBase,
        p1: T,
        p2: U,
        p3: StrongAlias<CodeObjectRequiredTag, bool>,
        p4: UniquePtrAssemblerBuffer,
    );
}

impl SharedMacroAssemblerBase {
    #[inline]
    pub unsafe fn construct_zone_zone(
        this: *mut Self,
        p1: variant_2<*mut Zone, *mut AccountingAllocator>,
        p2: AssemblerOptions,
        p3: StrongAlias<CodeObjectRequiredTag, bool>,
        p4: UniquePtrAssemblerBuffer,
    ) {
        MacroAssemblerBase::construct_with_zone_and_zone(this as *mut MacroAssemblerBase, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const SHARED_MACRO_ASSEMBLER_BASE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: *mut Isolate,
        p2: StrongAlias<CodeObjectRequiredTag, bool>,
        p3: UniquePtrAssemblerBuffer,
    ) {
        MacroAssemblerBase::construct(this as *mut MacroAssemblerBase, p1, p2, p3);
        *(this as *mut *const rt::Table) = &raw const SHARED_MACRO_ASSEMBLER_BASE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_zone(
        this: *mut Self,
        p1: *mut Isolate,
        p2: variant_2<*mut Zone, *mut AccountingAllocator>,
        p3: StrongAlias<CodeObjectRequiredTag, bool>,
        p4: UniquePtrAssemblerBuffer,
    ) {
        MacroAssemblerBase::construct_with_zone(this as *mut MacroAssemblerBase, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const SHARED_MACRO_ASSEMBLER_BASE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_zone_assembler_options(
        this: *mut Self,
        p1: *mut Isolate,
        p2: variant_2<*mut Zone, *mut AccountingAllocator>,
        p3: AssemblerOptions,
        p4: StrongAlias<CodeObjectRequiredTag, bool>,
        p5: UniquePtrAssemblerBuffer,
    ) {
        MacroAssemblerBase::construct_with_zone_and_options(this as *mut MacroAssemblerBase, p1, p2, p3, p4, p5);
        *(this as *mut *const rt::Table) = &raw const SHARED_MACRO_ASSEMBLER_BASE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_assembler_options(
        this: *mut Self,
        p1: *mut Isolate,
        p2: *const AssemblerOptions,
        p3: StrongAlias<CodeObjectRequiredTag, bool>,
        p4: UniquePtrAssemblerBuffer,
    ) {
        MacroAssemblerBase::construct_with_options(this as *mut MacroAssemblerBase, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const SHARED_MACRO_ASSEMBLER_BASE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MacroAssemblerBase::destroy(this as *mut MacroAssemblerBase); }
}

impl Construct<variant_2<*mut Zone, *mut AccountingAllocator>, AssemblerOptions> for SharedMacroAssemblerBase {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: variant_2<*mut Zone, *mut AccountingAllocator>,
        p2: AssemblerOptions,
        p3: StrongAlias<CodeObjectRequiredTag, bool>,
        p4: UniquePtrAssemblerBuffer,
    ) {
        SharedMacroAssemblerBase::construct_zone_zone(this, p1, p2, p3, p4)
    }
}

impl Construct<*mut Isolate, variant_2<*mut Zone, *mut AccountingAllocator>> for SharedMacroAssemblerBase {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: *mut Isolate,
        p2: variant_2<*mut Zone, *mut AccountingAllocator>,
        p3: StrongAlias<CodeObjectRequiredTag, bool>,
        p4: UniquePtrAssemblerBuffer,
    ) {
        SharedMacroAssemblerBase::construct_zone(this, p1, p2, p3, p4)
    }
}

impl Construct<*mut Isolate, *const AssemblerOptions> for SharedMacroAssemblerBase {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: *mut Isolate,
        p2: *const AssemblerOptions,
        p3: StrongAlias<CodeObjectRequiredTag, bool>,
        p4: UniquePtrAssemblerBuffer,
    ) {
        SharedMacroAssemblerBase::construct_assembler_options(this, p1, p2, p3, p4)
    }
}

/// Helper struct to implement functions that check for AVX support and
/// dispatch to the appropriate AVX/SSE instruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMacroAssemblerBaseAvxHelper_2<Dst, Arg, Args0> {
    pub assm: *mut Assembler,
    pub feature: optional<CpuFeature>,
    pub _of: std::marker::PhantomData<(Dst, Arg, Args0)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMacroAssemblerBaseAvxHelper<Dst, Arg> {
    pub assm: *mut Assembler,
    pub feature: optional<CpuFeature>,
    pub _of: std::marker::PhantomData<(Dst, Arg)>,
}

impl SharedMacroAssemblerBaseAvxHelper<XMMRegister, u8> {
    /// Call a method where the AVX version expects the dst argument to be
    /// duplicated.
    /// E.g. Andps(x, y) -> vandps(x, x, y)
    ///                  -> andps(x, y)
    #[inline]
    pub unsafe fn emit_vpslld(this: *mut Self, dst: XMMRegister, arg: u8) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpslld_u8((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pslld_u8((*this).assm, dst, arg);
        } else {
            Assembler::pslld_u8((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsllq(this: *mut Self, dst: XMMRegister, arg: u8) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpsllq_u8((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::psllq_u8((*this).assm, dst, arg);
        } else {
            Assembler::psllq_u8((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsllw(this: *mut Self, dst: XMMRegister, arg: u8) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpsllw_u8((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::psllw_u8((*this).assm, dst, arg);
        } else {
            Assembler::psllw_u8((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsrad(this: *mut Self, dst: XMMRegister, arg: u8) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpsrad_u8((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::psrad_u8((*this).assm, dst, arg);
        } else {
            Assembler::psrad_u8((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsrld(this: *mut Self, dst: XMMRegister, arg: u8) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpsrld_u8((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::psrld_u8((*this).assm, dst, arg);
        } else {
            Assembler::psrld_u8((*this).assm, dst, arg);
        }
    }
}

impl<Arg: Copy> SharedMacroAssemblerBaseAvxHelper<XMMRegister, Arg> {
    #[inline]
    pub unsafe fn emit(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpsraw<Arg> + Psraw<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpsraw<Arg>>::vpsraw((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Psraw<Arg>>::psraw((*this).assm, dst, arg);
        } else {
            <Assembler as Psraw<Arg>>::psraw((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsrlq(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpsrlq<Arg> + Psrlq<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpsrlq<Arg>>::vpsrlq((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Psrlq<Arg>>::psrlq((*this).assm, dst, arg);
        } else {
            <Assembler as Psrlq<Arg>>::psrlq((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsrlw(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpsrlw<Arg> + Psrlw<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpsrlw<Arg>>::vpsrlw((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Psrlw<Arg>>::psrlw((*this).assm, dst, arg);
        } else {
            <Assembler as Psrlw<Arg>>::psrlw((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vaddsd(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vaddsd<Arg> + Addsd<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vaddsd<Arg>>::vaddsd((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Addsd<Arg>>::addsd((*this).assm, dst, arg);
        } else {
            <Assembler as Addsd<Arg>>::addsd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vaddss(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vaddss<Arg> + Addss<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vaddss<Arg>>::vaddss((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Addss<Arg>>::addss((*this).assm, dst, arg);
        } else {
            <Assembler as Addss<Arg>>::addss((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vsqrtsd(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vsqrtsd<Arg> + Sqrtsd<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vsqrtsd<Arg>>::vsqrtsd((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Sqrtsd<Arg>>::sqrtsd((*this).assm, dst, arg);
        } else {
            <Assembler as Sqrtsd<Arg>>::sqrtsd((*this).assm, dst, arg);
        }
    }

    /// Call a method where the AVX version expects no duplicated dst argument.
    /// E.g. Movddup(x, y) -> vmovddup(x, y)
    ///                    -> movddup(x, y)
    #[inline]
    pub unsafe fn emit_dst_vcvtps2pd(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vcvtps2pd<Arg> + Cvtps2pd<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vcvtps2pd<Arg>>::vcvtps2pd((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Cvtps2pd<Arg>>::cvtps2pd((*this).assm, dst, arg);
        } else {
            <Assembler as Cvtps2pd<Arg>>::cvtps2pd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vmovddup(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vmovddup<Arg> + Movddup<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vmovddup<Arg>>::vmovddup((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Movddup<Arg>>::movddup((*this).assm, dst, arg);
        } else {
            <Assembler as Movddup<Arg>>::movddup((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpmovsxbw(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpmovsxbw<Arg> + Pmovsxbw<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpmovsxbw<Arg>>::vpmovsxbw((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Pmovsxbw<Arg>>::pmovsxbw((*this).assm, dst, arg);
        } else {
            <Assembler as Pmovsxbw<Arg>>::pmovsxbw((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpmovsxdq(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpmovsxdq<Arg> + Pmovsxdq<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpmovsxdq<Arg>>::vpmovsxdq((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Pmovsxdq<Arg>>::pmovsxdq((*this).assm, dst, arg);
        } else {
            <Assembler as Pmovsxdq<Arg>>::pmovsxdq((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpmovsxwd(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpmovsxwd<Arg> + Pmovsxwd<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpmovsxwd<Arg>>::vpmovsxwd((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Pmovsxwd<Arg>>::pmovsxwd((*this).assm, dst, arg);
        } else {
            <Assembler as Pmovsxwd<Arg>>::pmovsxwd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpmovzxbw(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpmovzxbw<Arg> + Pmovzxbw<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpmovzxbw<Arg>>::vpmovzxbw((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Pmovzxbw<Arg>>::pmovzxbw((*this).assm, dst, arg);
        } else {
            <Assembler as Pmovzxbw<Arg>>::pmovzxbw((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpmovzxdq(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpmovzxdq<Arg> + Pmovzxdq<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpmovzxdq<Arg>>::vpmovzxdq((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Pmovzxdq<Arg>>::pmovzxdq((*this).assm, dst, arg);
        } else {
            <Assembler as Pmovzxdq<Arg>>::pmovzxdq((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpmovzxwd(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpmovzxwd<Arg> + Pmovzxwd<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpmovzxwd<Arg>>::vpmovzxwd((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Pmovzxwd<Arg>>::pmovzxwd((*this).assm, dst, arg);
        } else {
            <Assembler as Pmovzxwd<Arg>>::pmovzxwd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vucomisd(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vucomisd<Arg> + Ucomisd<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vucomisd<Arg>>::vucomisd((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Ucomisd<Arg>>::ucomisd((*this).assm, dst, arg);
        } else {
            <Assembler as Ucomisd<Arg>>::ucomisd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vucomiss(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vucomiss<Arg> + Ucomiss<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vucomiss<Arg>>::vucomiss((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Ucomiss<Arg>>::ucomiss((*this).assm, dst, arg);
        } else {
            <Assembler as Ucomiss<Arg>>::ucomiss((*this).assm, dst, arg);
        }
    }
}

impl<Arg: Copy> SharedMacroAssemblerBaseAvxHelper_2<XMMRegister, Arg, u8> {
    #[inline]
    pub unsafe fn emit(this: *mut Self, dst: XMMRegister, arg: Arg, args: u8)
    where
        Assembler: Vinsertps<Arg> + Insertps<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vinsertps<Arg>>::vinsertps((*this).assm, dst, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Insertps<Arg>>::insertps((*this).assm, dst, arg, args);
        } else {
            <Assembler as Insertps<Arg>>::insertps((*this).assm, dst, arg, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vpblendw(this: *mut Self, dst: XMMRegister, arg: Arg, args: u8)
    where
        Assembler: Vpblendw<Arg> + Pblendw<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpblendw<Arg>>::vpblendw((*this).assm, dst, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Pblendw<Arg>>::pblendw((*this).assm, dst, arg, args);
        } else {
            <Assembler as Pblendw<Arg>>::pblendw((*this).assm, dst, arg, args);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpshufhw(this: *mut Self, dst: XMMRegister, arg: Arg, args: u8)
    where
        Assembler: Vpshufhw<Arg> + Pshufhw<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpshufhw<Arg>>::vpshufhw((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Pshufhw<Arg>>::pshufhw((*this).assm, dst, arg, args);
        } else {
            <Assembler as Pshufhw<Arg>>::pshufhw((*this).assm, dst, arg, args);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpshuflw(this: *mut Self, dst: XMMRegister, arg: Arg, args: u8)
    where
        Assembler: Vpshuflw<Arg> + Pshuflw<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpshuflw<Arg>>::vpshuflw((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Pshuflw<Arg>>::pshuflw((*this).assm, dst, arg, args);
        } else {
            <Assembler as Pshuflw<Arg>>::pshuflw((*this).assm, dst, arg, args);
        }
    }
}

impl<Arg: Copy> SharedMacroAssemblerBaseAvxHelper_2<XMMRegister, Arg, RoundingMode> {
    #[inline]
    pub unsafe fn emit_vroundsd(this: *mut Self, dst: XMMRegister, arg: Arg, args: RoundingMode)
    where
        Assembler: Vroundsd<Arg> + Roundsd<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vroundsd<Arg>>::vroundsd((*this).assm, dst, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Roundsd<Arg>>::roundsd((*this).assm, dst, arg, args);
        } else {
            <Assembler as Roundsd<Arg>>::roundsd((*this).assm, dst, arg, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vroundss(this: *mut Self, dst: XMMRegister, arg: Arg, args: RoundingMode)
    where
        Assembler: Vroundss<Arg> + Roundss<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vroundss<Arg>>::vroundss((*this).assm, dst, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Roundss<Arg>>::roundss((*this).assm, dst, arg, args);
        } else {
            <Assembler as Roundss<Arg>>::roundss((*this).assm, dst, arg, args);
        }
    }
}

impl SharedMacroAssemblerBaseAvxHelper<XMMRegister, Operand> {
    #[inline]
    pub unsafe fn emit_vsubpd(this: *mut Self, dst: XMMRegister, arg: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vsubpd_operand((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::subpd_operand((*this).assm, dst, arg);
        } else {
            Assembler::subpd_operand((*this).assm, dst, arg);
        }
    }
}

impl SharedMacroAssemblerBaseAvxHelperU8XMMRegisterXMMRegister {
    #[inline]
    pub unsafe fn emit_vpalignr(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: u8) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpalignr((*this).assm, dst, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::palignr_xmm_register((*this).assm, dst, arg, args);
        } else {
            Assembler::palignr_xmm_register((*this).assm, dst, arg, args);
        }
    }

    /// Call a method in the AVX form (one more operand), but if unsupported will
    /// check that dst == first src.
    /// E.g. Andps(x, y, z) -> vandps(x, y, z)
    ///                     -> andps(x, z) and check that x == y
    #[inline]
    pub unsafe fn emit_xmm_register_vpsrld(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: u8) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpsrld_u8((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::psrld_u8((*this).assm, dst, args);
        } else {
            Assembler::psrld_u8((*this).assm, dst, args);
        }
    }
}

impl SharedMacroAssemblerBaseAvxHelper<XMMRegister, XMMRegister> {
    #[inline]
    pub unsafe fn emit_vaddps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vaddps((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::addps((*this).assm, dst, arg);
        } else {
            Assembler::addps((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vandpd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vandpd((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::andpd((*this).assm, dst, arg);
        } else {
            Assembler::andpd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vandps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vandps((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::andps((*this).assm, dst, arg);
        } else {
            Assembler::andps((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vcmpleps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcmpleps((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::cmpleps((*this).assm, dst, arg);
        } else {
            Assembler::cmpleps((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vdivsd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vdivsd((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::divsd((*this).assm, dst, arg);
        } else {
            Assembler::divsd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vdivss(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vdivss((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::divss((*this).assm, dst, arg);
        } else {
            Assembler::divss((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovhlps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmovhlps((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::movhlps((*this).assm, dst, arg);
        } else {
            Assembler::movhlps((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovsd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmovsd_xmm_register((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::movsd_xmm_register((*this).assm, dst, arg);
        } else {
            Assembler::movsd_xmm_register((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovss(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmovss_xmm_register((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::movss((*this).assm, dst, arg);
        } else {
            Assembler::movss((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmulsd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmulsd((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::mulsd((*this).assm, dst, arg);
        } else {
            Assembler::mulsd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vorps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vorps((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::orps((*this).assm, dst, arg);
        } else {
            Assembler::orps((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpacksswb(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpacksswb((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::packsswb((*this).assm, dst, arg);
        } else {
            Assembler::packsswb((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpackusdw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpackusdw((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::packusdw((*this).assm, dst, arg);
        } else {
            Assembler::packusdw((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpackuswb(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpackuswb((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::packuswb((*this).assm, dst, arg);
        } else {
            Assembler::packuswb((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpaddd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpaddd((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::paddd((*this).assm, dst, arg);
        } else {
            Assembler::paddd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpand(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpand((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::andps((*this).assm, dst, arg);
        } else {
            Assembler::andps((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpcmpeqb(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpcmpeqb((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pcmpeqb((*this).assm, dst, arg);
        } else {
            Assembler::pcmpeqb((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpcmpeqd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpcmpeqd((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pcmpeqd((*this).assm, dst, arg);
        } else {
            Assembler::pcmpeqd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpcmpeqq(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpcmpeqq((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pcmpeqq((*this).assm, dst, arg);
        } else {
            Assembler::pcmpeqq((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpcmpeqw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpcmpeqw((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pcmpeqw((*this).assm, dst, arg);
        } else {
            Assembler::pcmpeqw((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpcmpgtb(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpcmpgtb((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pcmpgtb((*this).assm, dst, arg);
        } else {
            Assembler::pcmpgtb((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmaddwd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpmaddwd((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pmaddwd((*this).assm, dst, arg);
        } else {
            Assembler::pmaddwd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmaxsd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpmaxsd((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pmaxsd((*this).assm, dst, arg);
        } else {
            Assembler::pmaxsd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmaxub(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpmaxub((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pmaxub((*this).assm, dst, arg);
        } else {
            Assembler::pmaxub((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmaxud(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpmaxud((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pmaxud((*this).assm, dst, arg);
        } else {
            Assembler::pmaxud((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmaxuw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpmaxuw((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pmaxuw((*this).assm, dst, arg);
        } else {
            Assembler::pmaxuw((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpminsb(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpminsb((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pminsb((*this).assm, dst, arg);
        } else {
            Assembler::pminsb((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpminsd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpminsd((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pminsd((*this).assm, dst, arg);
        } else {
            Assembler::pminsd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpminsw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpminsw((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pminsw((*this).assm, dst, arg);
        } else {
            Assembler::pminsw((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpminub(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpminub((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pminub((*this).assm, dst, arg);
        } else {
            Assembler::pminub((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpminud(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpminud((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pminud((*this).assm, dst, arg);
        } else {
            Assembler::pminud((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpminuw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpminuw((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pminuw((*this).assm, dst, arg);
        } else {
            Assembler::pminuw((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmullw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpmullw((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pmullw((*this).assm, dst, arg);
        } else {
            Assembler::pmullw((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpor(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpor((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::orps((*this).assm, dst, arg);
        } else {
            Assembler::orps((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsignb(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpsignb((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::psignb((*this).assm, dst, arg);
        } else {
            Assembler::psignb((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsignd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpsignd((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::psignd((*this).assm, dst, arg);
        } else {
            Assembler::psignd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsignw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpsignw((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::psignw((*this).assm, dst, arg);
        } else {
            Assembler::psignw((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsubb(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpsubb((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::psubb((*this).assm, dst, arg);
        } else {
            Assembler::psubb((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsubd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpsubd((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::psubd((*this).assm, dst, arg);
        } else {
            Assembler::psubd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsubq(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpsubq((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::psubq((*this).assm, dst, arg);
        } else {
            Assembler::psubq((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsubw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpsubw((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::psubw((*this).assm, dst, arg);
        } else {
            Assembler::psubw((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpunpckhbw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpunpckhbw((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::punpckhbw((*this).assm, dst, arg);
        } else {
            Assembler::punpckhbw((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpunpckhqdq(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpunpckhqdq((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::punpckhqdq((*this).assm, dst, arg);
        } else {
            Assembler::punpckhqdq((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpunpcklbw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpunpcklbw((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::punpcklbw((*this).assm, dst, arg);
        } else {
            Assembler::punpcklbw((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpunpcklqdq(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpunpcklqdq((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::punpcklqdq((*this).assm, dst, arg);
        } else {
            Assembler::punpcklqdq((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpxor(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpxor((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::xorps((*this).assm, dst, arg);
        } else {
            Assembler::xorps((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vsqrtss(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vsqrtss((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::sqrtss((*this).assm, dst, arg);
        } else {
            Assembler::sqrtss((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vsubsd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vsubsd((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::subsd((*this).assm, dst, arg);
        } else {
            Assembler::subsd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vxorpd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vxorpd((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::xorpd((*this).assm, dst, arg);
        } else {
            Assembler::xorpd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vxorps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vxorps((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::xorps((*this).assm, dst, arg);
        } else {
            Assembler::xorps((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vcvtdq2pd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvtdq2pd((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::cvtdq2pd((*this).assm, dst, arg);
        } else {
            Assembler::cvtdq2pd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vcvtdq2ps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvtdq2ps((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::cvtdq2ps((*this).assm, dst, arg);
        } else {
            Assembler::cvtdq2ps((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vcvtpd2ps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvtpd2ps((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::cvtpd2ps((*this).assm, dst, arg);
        } else {
            Assembler::cvtpd2ps((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vcvttpd2dq(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvttpd2dq((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::cvttpd2dq((*this).assm, dst, arg);
        } else {
            Assembler::cvttpd2dq((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vcvttps2dq(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvttps2dq((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::cvttps2dq_xmm_register((*this).assm, dst, arg);
        } else {
            Assembler::cvttps2dq_xmm_register((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vmovapd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmovapd((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::movaps((*this).assm, dst, arg);
        } else {
            Assembler::movaps((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vmovaps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmovaps((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::movaps((*this).assm, dst, arg);
        } else {
            Assembler::movaps((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vmovdqa(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmovdqa_xmm_register((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::movaps((*this).assm, dst, arg);
        } else {
            Assembler::movaps((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vmovshdup(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmovshdup((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::movshdup((*this).assm, dst, arg);
        } else {
            Assembler::movshdup((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpabsb(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpabsb((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pabsb((*this).assm, dst, arg);
        } else {
            Assembler::pabsb((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpabsd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpabsd((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pabsd((*this).assm, dst, arg);
        } else {
            Assembler::pabsd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpabsw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpabsw((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pabsw((*this).assm, dst, arg);
        } else {
            Assembler::pabsw((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpmovzxbd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpmovzxbd((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pmovzxbd((*this).assm, dst, arg);
        } else {
            Assembler::pmovzxbd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vptest(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vptest((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::ptest((*this).assm, dst, arg);
        } else {
            Assembler::ptest((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vsqrtpd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vsqrtpd((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::sqrtpd((*this).assm, dst, arg);
        } else {
            Assembler::sqrtpd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vsqrtps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vsqrtps((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::sqrtps((*this).assm, dst, arg);
        } else {
            Assembler::sqrtps((*this).assm, dst, arg);
        }
    }
}

impl<Args0: Copy> SharedMacroAssemblerBaseAvxHelper_2<XMMRegister, XMMRegister, Args0> {
    #[inline]
    pub unsafe fn emit_xmm_register(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: Args0)
    where
        Assembler: Vpsllw<Args0> + Psllw<Args0>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpsllw<Args0>>::vpsllw((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Psllw<Args0>>::psllw((*this).assm, dst, args);
        } else {
            <Assembler as Psllw<Args0>>::psllw((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vpsrlw(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: Args0)
    where
        Assembler: Vpsrlw<Args0> + Psrlw<Args0>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpsrlw<Args0>>::vpsrlw((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Psrlw<Args0>>::psrlw((*this).assm, dst, args);
        } else {
            <Assembler as Psrlw<Args0>>::psrlw((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vandps(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: Args0)
    where
        Assembler: Vandps<Args0> + Andps<Args0>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vandps<Args0>>::vandps((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Andps<Args0>>::andps((*this).assm, dst, args);
        } else {
            <Assembler as Andps<Args0>>::andps((*this).assm, dst, args);
        }
    }
}

impl SharedMacroAssemblerBaseAvxHelperOperand {
    #[inline]
    pub unsafe fn emit_xmm_register_vpmaddwd(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpmaddwd_operand((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pmaddwd_operand((*this).assm, dst, args);
        } else {
            Assembler::pmaddwd_operand((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vunpcklps(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vunpcklps_operand((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::unpcklps_operand((*this).assm, dst, args);
        } else {
            Assembler::unpcklps_operand((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vxorps(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vxorps_operand((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::xorps_operand((*this).assm, dst, args);
        } else {
            Assembler::xorps_operand((*this).assm, dst, args);
        }
    }
}

impl SharedMacroAssemblerBaseAvxHelperXMMRegister {
    #[inline]
    pub unsafe fn emit_xmm_register_vandnps(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vandnps((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::andnps((*this).assm, dst, args);
        } else {
            Assembler::andnps((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vcmpunordps(
        this: *mut Self,
        dst: XMMRegister,
        arg: XMMRegister,
        args: XMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcmpunordps((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::cmpunordps((*this).assm, dst, args);
        } else {
            Assembler::cmpunordps((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vorps(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vorps((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::orps((*this).assm, dst, args);
        } else {
            Assembler::orps((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vpand(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpand((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::andps((*this).assm, dst, args);
        } else {
            Assembler::andps((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vpcmpeqb(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpcmpeqb((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pcmpeqb((*this).assm, dst, args);
        } else {
            Assembler::pcmpeqb((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vpcmpeqd(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpcmpeqd((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pcmpeqd((*this).assm, dst, args);
        } else {
            Assembler::pcmpeqd((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vpcmpeqw(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpcmpeqw((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pcmpeqw((*this).assm, dst, args);
        } else {
            Assembler::pcmpeqw((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vpmulhrsw(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpmulhrsw((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pmulhrsw((*this).assm, dst, args);
        } else {
            Assembler::pmulhrsw((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vpxor(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpxor((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::xorps((*this).assm, dst, args);
        } else {
            Assembler::xorps((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vsubps(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vsubps((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::subps((*this).assm, dst, args);
        } else {
            Assembler::subps((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vsubsd(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vsubsd((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::subsd((*this).assm, dst, args);
        } else {
            Assembler::subsd((*this).assm, dst, args);
        }
    }
}

impl SharedMacroAssemblerBaseAvxHelperU8Operand {
    #[inline]
    pub unsafe fn emit_dst_vextractps(this: *mut Self, dst: Operand, arg: XMMRegister, args: u8) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vextractps((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::extractps((*this).assm, dst, arg, args);
        } else {
            Assembler::extractps((*this).assm, dst, arg, args);
        }
    }
}

impl<Dst: Copy> SharedMacroAssemblerBaseAvxHelper_2<Dst, XMMRegister, u8> {
    #[inline]
    pub unsafe fn emit_dst(this: *mut Self, dst: Dst, arg: XMMRegister, args: u8)
    where
        Assembler: Vpextrb<Dst> + Pextrb<Dst>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpextrb<Dst>>::vpextrb((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Pextrb<Dst>>::pextrb((*this).assm, dst, arg, args);
        } else {
            <Assembler as Pextrb<Dst>>::pextrb((*this).assm, dst, arg, args);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpextrw(this: *mut Self, dst: Dst, arg: XMMRegister, args: u8)
    where
        Assembler: Vpextrw<Dst> + Pextrw<Dst>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpextrw<Dst>>::vpextrw((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Pextrw<Dst>>::pextrw((*this).assm, dst, arg, args);
        } else {
            <Assembler as Pextrw<Dst>>::pextrw((*this).assm, dst, arg, args);
        }
    }
}

impl<Dst: Copy, Arg: Copy> SharedMacroAssemblerBaseAvxHelper<Dst, Arg> {
    #[inline]
    pub unsafe fn emit_dst(this: *mut Self, dst: Dst, arg: Arg)
    where
        Assembler: Vmovdqu<Dst, Arg> + Movups<Dst, Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vmovdqu<Dst, Arg>>::vmovdqu((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Movups<Dst, Arg>>::movups((*this).assm, dst, arg);
        } else {
            <Assembler as Movups<Dst, Arg>>::movups((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vmovsd(this: *mut Self, dst: Dst, arg: Arg)
    where
        Assembler: Vmovsd<Dst, Arg> + Movsd<Dst, Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vmovsd<Dst, Arg>>::vmovsd((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Movsd<Dst, Arg>>::movsd((*this).assm, dst, arg);
        } else {
            <Assembler as Movsd<Dst, Arg>>::movsd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vmovss(this: *mut Self, dst: Dst, arg: Arg)
    where
        Assembler: Vmovss<Dst, Arg> + Movss<Dst, Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vmovss<Dst, Arg>>::vmovss((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Movss<Dst, Arg>>::movss((*this).assm, dst, arg);
        } else {
            <Assembler as Movss<Dst, Arg>>::movss((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vmovups(this: *mut Self, dst: Dst, arg: Arg)
    where
        Assembler: Vmovups<Dst, Arg> + Movups<Dst, Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vmovups<Dst, Arg>>::vmovups((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Movups<Dst, Arg>>::movups((*this).assm, dst, arg);
        } else {
            <Assembler as Movups<Dst, Arg>>::movups((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vmovd(this: *mut Self, dst: Dst, arg: Arg)
    where
        Assembler: Vmovd<Dst, Arg> + Movd<Dst, Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vmovd<Dst, Arg>>::vmovd((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            <Assembler as Movd<Dst, Arg>>::movd((*this).assm, dst, arg);
        } else {
            <Assembler as Movd<Dst, Arg>>::movd((*this).assm, dst, arg);
        }
    }
}

impl SharedMacroAssemblerBaseAvxHelper<Operand, XMMRegister> {
    #[inline]
    pub unsafe fn emit_dst_vmovhps(this: *mut Self, dst: Operand, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmovhps((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::movhps_operand((*this).assm, dst, arg);
        } else {
            Assembler::movhps_operand((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vmovlps(this: *mut Self, dst: Operand, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmovlps((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::movlps_operand((*this).assm, dst, arg);
        } else {
            Assembler::movlps_operand((*this).assm, dst, arg);
        }
    }
}

impl SharedMacroAssemblerBaseAvxHelper<Register, XMMRegister> {
    #[inline]
    pub unsafe fn emit_dst_vmovmskpd(this: *mut Self, dst: Register, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmovmskpd((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::movmskpd((*this).assm, dst, arg);
        } else {
            Assembler::movmskpd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vmovmskps(this: *mut Self, dst: Register, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmovmskps((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::movmskps((*this).assm, dst, arg);
        } else {
            Assembler::movmskps((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpmovmskb(this: *mut Self, dst: Register, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpmovmskb((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::pmovmskb((*this).assm, dst, arg);
        } else {
            Assembler::pmovmskb((*this).assm, dst, arg);
        }
    }
}

impl SharedMacroAssemblerBaseAvxHelperRoundingModeXMMRegister {
    #[inline]
    pub unsafe fn emit_dst_vroundpd(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: RoundingMode) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vroundpd((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::roundpd((*this).assm, dst, arg, args);
        } else {
            Assembler::roundpd((*this).assm, dst, arg, args);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vroundps(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: RoundingMode) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vroundps((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *optional::<CpuFeature>::deref_mut(&raw mut (*this).feature),
            );
            Assembler::roundps((*this).assm, dst, arg, args);
        } else {
            Assembler::roundps((*this).assm, dst, arg, args);
        }
    }
}

impl SharedMacroAssemblerBase {
    #[inline]
    pub unsafe fn pinsrb_operand(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        imm8: u8,
        load_pc_offset: *mut u32,
    ) {
        Self::pinsr_helper_operand(
            this,
            this as *mut Assembler,
            rt::MemberFn::new(Assembler::vpinsrb_plain_operand as unsafe fn(*mut Assembler, u8, u8, Operand, u8)),
            rt::MemberFn::new(Assembler::pinsrb_plain_operand as unsafe fn(*mut Assembler, u8, Operand, u8)),
            dst,
            src1,
            src2,
            imm8,
            load_pc_offset,
            optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
        );
    }

    #[inline]
    pub unsafe fn pinsrb_register(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Register,
        imm8: u8,
        load_pc_offset: *mut u32,
    ) {
        Self::pinsr_helper_register(
            this,
            this as *mut Assembler,
            rt::MemberFn::new(Assembler::vpinsrb_plain as unsafe fn(*mut Assembler, u8, u8, u8, u8)),
            rt::MemberFn::new(Assembler::pinsrb_plain as unsafe fn(*mut Assembler, u8, u8, u8)),
            dst,
            src1,
            src2,
            imm8,
            load_pc_offset,
            optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
        );
    }

    #[inline]
    pub unsafe fn pinsrw_operand(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        imm8: u8,
        load_pc_offset: *mut u32,
    ) {
        Self::pinsr_helper_operand(
            this,
            this as *mut Assembler,
            rt::MemberFn::new(Assembler::vpinsrw_plain_operand as unsafe fn(*mut Assembler, u8, u8, Operand, u8)),
            rt::MemberFn::new(Assembler::pinsrw_plain_operand as unsafe fn(*mut Assembler, u8, Operand, u8)),
            dst,
            src1,
            src2,
            imm8,
            load_pc_offset,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn pinsrw_register(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Register,
        imm8: u8,
        load_pc_offset: *mut u32,
    ) {
        Self::pinsr_helper_register(
            this,
            this as *mut Assembler,
            rt::MemberFn::new(Assembler::vpinsrw_plain as unsafe fn(*mut Assembler, u8, u8, u8, u8)),
            rt::MemberFn::new(Assembler::pinsrw_plain as unsafe fn(*mut Assembler, u8, u8, u8)),
            dst,
            src1,
            src2,
            imm8,
            load_pc_offset,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    /// Supports both SSE and AVX. Move src1 to dst if they are not equal on SSE.
    #[inline]
    pub unsafe fn pshufb_with_mask(this: *mut Self, dst: XMMRegister, src: XMMRegister, mask: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpshufb(this as *mut Assembler, dst, src, mask);
        } else {
            // Make sure these are different so that we won't overwrite mask.
            if dst.base.ne(src.base) {
                Assembler::movaps(this as *mut Assembler, dst, src);
            }
            Assembler::pshufb(this as *mut Assembler, dst, mask);
        }
    }

    #[inline]
    pub unsafe fn pshufb(this: *mut Self, dst: XMMRegister, mask: XMMRegister) {
        Self::pshufb_with_mask(this, dst, dst, mask);
    }

    #[inline]
    pub unsafe fn addps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vaddps(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn addsd<Arg: Copy>(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vaddsd<Arg> + Addsd<Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg>::emit_vaddsd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn addss<Arg: Copy>(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vaddss<Arg> + Addss<Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg>::emit_vaddss(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn andps_with_args<Args0: Copy>(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: Args0)
    where
        Assembler: Vandps<Args0> + Andps<Args0>,
    {
        SharedMacroAssemblerBaseAvxHelper_2::<XMMRegister, XMMRegister, Args0>::emit_xmm_register_vandps(
            &mut SharedMacroAssemblerBaseAvxHelper_2::<XMMRegister, XMMRegister, Args0> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn cvtps2pd<Arg: Copy>(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vcvtps2pd<Arg> + Cvtps2pd<Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg>::emit_dst_vcvtps2pd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn movd<Dst: Copy, Arg: Copy>(this: *mut Self, dst: Dst, arg: Arg)
    where
        Assembler: Vmovd<Dst, Arg> + Movd<Dst, Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper::<Dst, Arg>::emit_dst_vmovd(
            &mut SharedMacroAssemblerBaseAvxHelper::<Dst, Arg> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn movsd<Dst: Copy, Arg: Copy>(this: *mut Self, dst: Dst, arg: Arg)
    where
        Assembler: Vmovsd<Dst, Arg> + Movsd<Dst, Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper::<Dst, Arg>::emit_dst_vmovsd(
            &mut SharedMacroAssemblerBaseAvxHelper::<Dst, Arg> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn movss<Dst: Copy, Arg: Copy>(this: *mut Self, dst: Dst, arg: Arg)
    where
        Assembler: Vmovss<Dst, Arg> + Movss<Dst, Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper::<Dst, Arg>::emit_dst_vmovss(
            &mut SharedMacroAssemblerBaseAvxHelper::<Dst, Arg> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn movups<Dst: Copy, Arg: Copy>(this: *mut Self, dst: Dst, arg: Arg)
    where
        Assembler: Vmovups<Dst, Arg> + Movups<Dst, Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper::<Dst, Arg>::emit_dst_vmovups(
            &mut SharedMacroAssemblerBaseAvxHelper::<Dst, Arg> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pshufhw<Arg: Copy>(this: *mut Self, dst: XMMRegister, arg: Arg, args: u8)
    where
        Assembler: Vpshufhw<Arg> + Pshufhw<Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper_2::<XMMRegister, Arg, u8>::emit_dst_vpshufhw(
            &mut SharedMacroAssemblerBaseAvxHelper_2::<XMMRegister, Arg, u8> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn pshuflw<Arg: Copy>(this: *mut Self, dst: XMMRegister, arg: Arg, args: u8)
    where
        Assembler: Vpshuflw<Arg> + Pshuflw<Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper_2::<XMMRegister, Arg, u8>::emit_dst_vpshuflw(
            &mut SharedMacroAssemblerBaseAvxHelper_2::<XMMRegister, Arg, u8> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn psllw_xmm_register<Args0: Copy>(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: Args0)
    where
        Assembler: Vpsllw<Args0> + Psllw<Args0>,
    {
        SharedMacroAssemblerBaseAvxHelper_2::<XMMRegister, XMMRegister, Args0>::emit_xmm_register(
            &mut SharedMacroAssemblerBaseAvxHelper_2::<XMMRegister, XMMRegister, Args0> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn psraw<Arg: Copy>(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpsraw<Arg> + Psraw<Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg>::emit(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn psrlq<Arg: Copy>(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpsrlq<Arg> + Psrlq<Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg>::emit_vpsrlq(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn psrlw<Arg: Copy>(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpsrlw<Arg> + Psrlw<Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg>::emit_vpsrlw(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn psrlw_xmm_register<Args0: Copy>(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: Args0)
    where
        Assembler: Vpsrlw<Args0> + Psrlw<Args0>,
    {
        SharedMacroAssemblerBaseAvxHelper_2::<XMMRegister, XMMRegister, Args0>::emit_xmm_register_vpsrlw(
            &mut SharedMacroAssemblerBaseAvxHelper_2::<XMMRegister, XMMRegister, Args0> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn sqrtsd<Arg: Copy>(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vsqrtsd<Arg> + Sqrtsd<Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg>::emit_vsqrtsd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn ucomisd<Arg: Copy>(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vucomisd<Arg> + Ucomisd<Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg>::emit_dst_vucomisd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn ucomiss<Arg: Copy>(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vucomiss<Arg> + Ucomiss<Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg>::emit_dst_vucomiss(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn movdqu<Dst: Copy, Arg: Copy>(this: *mut Self, dst: Dst, arg: Arg)
    where
        Assembler: Vmovdqu<Dst, Arg> + Movups<Dst, Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper::<Dst, Arg>::emit_dst(
            &mut SharedMacroAssemblerBaseAvxHelper::<Dst, Arg> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn movddup<Arg: Copy>(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vmovddup<Arg> + Movddup<Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg>::emit_dst_vmovddup(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE3),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn insertps<Arg: Copy>(this: *mut Self, dst: XMMRegister, arg: Arg, args: u8)
    where
        Assembler: Vinsertps<Arg> + Insertps<Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper_2::<XMMRegister, Arg, u8>::emit(
            &mut SharedMacroAssemblerBaseAvxHelper_2::<XMMRegister, Arg, u8> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn pblendw<Arg: Copy>(this: *mut Self, dst: XMMRegister, arg: Arg, args: u8)
    where
        Assembler: Vpblendw<Arg> + Pblendw<Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper_2::<XMMRegister, Arg, u8>::emit_vpblendw(
            &mut SharedMacroAssemblerBaseAvxHelper_2::<XMMRegister, Arg, u8> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn pextrb<Dst: Copy>(this: *mut Self, dst: Dst, arg: XMMRegister, args: u8)
    where
        Assembler: Vpextrb<Dst> + Pextrb<Dst>,
    {
        SharedMacroAssemblerBaseAvxHelper_2::<Dst, XMMRegister, u8>::emit_dst(
            &mut SharedMacroAssemblerBaseAvxHelper_2::<Dst, XMMRegister, u8> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn pextrw<Dst: Copy>(this: *mut Self, dst: Dst, arg: XMMRegister, args: u8)
    where
        Assembler: Vpextrw<Dst> + Pextrw<Dst>,
    {
        SharedMacroAssemblerBaseAvxHelper_2::<Dst, XMMRegister, u8>::emit_dst_vpextrw(
            &mut SharedMacroAssemblerBaseAvxHelper_2::<Dst, XMMRegister, u8> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn pmovsxbw<Arg: Copy>(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpmovsxbw<Arg> + Pmovsxbw<Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg>::emit_dst_vpmovsxbw(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pmovsxdq<Arg: Copy>(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpmovsxdq<Arg> + Pmovsxdq<Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg>::emit_dst_vpmovsxdq(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pmovsxwd<Arg: Copy>(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpmovsxwd<Arg> + Pmovsxwd<Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg>::emit_dst_vpmovsxwd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pmovzxbw<Arg: Copy>(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpmovzxbw<Arg> + Pmovzxbw<Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg>::emit_dst_vpmovzxbw(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pmovzxdq<Arg: Copy>(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpmovzxdq<Arg> + Pmovzxdq<Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg>::emit_dst_vpmovzxdq(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pmovzxwd<Arg: Copy>(this: *mut Self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpmovzxwd<Arg> + Pmovzxwd<Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg>::emit_dst_vpmovzxwd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Arg> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn roundsd<Arg: Copy>(this: *mut Self, dst: XMMRegister, arg: Arg, args: RoundingMode)
    where
        Assembler: Vroundsd<Arg> + Roundsd<Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper_2::<XMMRegister, Arg, RoundingMode>::emit_vroundsd(
            &mut SharedMacroAssemblerBaseAvxHelper_2::<XMMRegister, Arg, RoundingMode> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn roundss<Arg: Copy>(this: *mut Self, dst: XMMRegister, arg: Arg, args: RoundingMode)
    where
        Assembler: Vroundss<Arg> + Roundss<Arg>,
    {
        SharedMacroAssemblerBaseAvxHelper_2::<XMMRegister, Arg, RoundingMode>::emit_vroundss(
            &mut SharedMacroAssemblerBaseAvxHelper_2::<XMMRegister, Arg, RoundingMode> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    pub unsafe fn i8x16_splat_pre_avx2<Op: Copy>(this: *mut Self, dst: XMMRegister, src: Op, scratch: XMMRegister)
    where
        Assembler: Vmovd<XMMRegister, Op> + Movd<XMMRegister, Op>,
    {
        Self::movd::<XMMRegister, Op>(this, dst, src);
        Self::xorps(this, scratch, scratch);
        Self::pshufb(this, dst, scratch);
    }

    pub unsafe fn i16x8_splat_pre_avx2<Op: Copy>(this: *mut Self, dst: XMMRegister, src: Op)
    where
        Assembler: Vmovd<XMMRegister, Op> + Movd<XMMRegister, Op>,
    {
        Self::movd::<XMMRegister, Op>(this, dst, src);
        Self::pshuflw::<XMMRegister>(this, dst, dst, 0);
        Self::punpcklqdq(this, dst, dst);
    }

    #[inline]
    pub unsafe fn andnps(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelperXMMRegister::emit_xmm_register_vandnps(
            &mut SharedMacroAssemblerBaseAvxHelperXMMRegister {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn andpd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vandpd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    pub unsafe fn andps_plain(p0: *mut Self, p1: u8, p2: u8, p3: Operand) {
        Self::andps_with_args::<Operand>(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    #[inline]
    pub unsafe fn andps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vandps(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn cmpleps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vcmpleps(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn cmpunordps(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelperXMMRegister::emit_xmm_register_vcmpunordps(
            &mut SharedMacroAssemblerBaseAvxHelperXMMRegister {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn cvtdq2pd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_dst_vcvtdq2pd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn cvtdq2ps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_dst_vcvtdq2ps(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn cvtpd2ps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_dst_vcvtpd2ps(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn cvttpd2dq(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_dst_vcvttpd2dq(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn cvttps2dq(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_dst_vcvttps2dq(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn divsd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vdivsd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn divss(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vdivss(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn movaps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_dst_vmovaps(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn movhlps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vmovhlps(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn movhps(this: *mut Self, dst: Operand, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<Operand, XMMRegister>::emit_dst_vmovhps(
            &mut SharedMacroAssemblerBaseAvxHelper::<Operand, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn movlps(this: *mut Self, dst: Operand, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<Operand, XMMRegister>::emit_dst_vmovlps(
            &mut SharedMacroAssemblerBaseAvxHelper::<Operand, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn movmskpd(this: *mut Self, dst: Register, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<Register, XMMRegister>::emit_dst_vmovmskpd(
            &mut SharedMacroAssemblerBaseAvxHelper::<Register, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn movmskps(this: *mut Self, dst: Register, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<Register, XMMRegister>::emit_dst_vmovmskps(
            &mut SharedMacroAssemblerBaseAvxHelper::<Register, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn movsd_xmm_register(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vmovsd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn movss_xmm_register(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vmovss(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn mulsd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vmulsd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn orps_with_args(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelperXMMRegister::emit_xmm_register_vorps(
            &mut SharedMacroAssemblerBaseAvxHelperXMMRegister {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn orps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vorps(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn packsswb(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpacksswb(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn packuswb(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpackuswb(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn paddd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpaddd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pcmpgtb(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpcmpgtb(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pcmpeqb_with_args(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelperXMMRegister::emit_xmm_register_vpcmpeqb(
            &mut SharedMacroAssemblerBaseAvxHelperXMMRegister {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn pcmpeqb(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpcmpeqb(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pcmpeqd_with_args(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelperXMMRegister::emit_xmm_register_vpcmpeqd(
            &mut SharedMacroAssemblerBaseAvxHelperXMMRegister {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn pcmpeqd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpcmpeqd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pcmpeqw_with_args(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelperXMMRegister::emit_xmm_register_vpcmpeqw(
            &mut SharedMacroAssemblerBaseAvxHelperXMMRegister {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn pcmpeqw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpcmpeqw(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pmaddwd_with_args(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: Operand) {
        SharedMacroAssemblerBaseAvxHelperOperand::emit_xmm_register_vpmaddwd(
            &mut SharedMacroAssemblerBaseAvxHelperOperand {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn pmaddwd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpmaddwd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pmaxub(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpmaxub(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pminsw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpminsw(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pminub(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpminub(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pmovmskb(this: *mut Self, dst: Register, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<Register, XMMRegister>::emit_dst_vpmovmskb(
            &mut SharedMacroAssemblerBaseAvxHelper::<Register, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pmullw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpmullw(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pslld(this: *mut Self, dst: XMMRegister, arg: u8) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, u8>::emit_vpslld(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, u8> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn psllq(this: *mut Self, dst: XMMRegister, arg: u8) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, u8>::emit_vpsllq(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, u8> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn psllw(this: *mut Self, dst: XMMRegister, arg: u8) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, u8>::emit_vpsllw(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, u8> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn psrad(this: *mut Self, dst: XMMRegister, arg: u8) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, u8>::emit_vpsrad(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, u8> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn psrld(this: *mut Self, dst: XMMRegister, arg: u8) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, u8>::emit_vpsrld(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, u8> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn psrld_xmm_register(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: u8) {
        SharedMacroAssemblerBaseAvxHelperU8XMMRegisterXMMRegister::emit_xmm_register_vpsrld(
            &mut SharedMacroAssemblerBaseAvxHelperU8XMMRegisterXMMRegister {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn psubb(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpsubb(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn psubd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpsubd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn psubq(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpsubq(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn psubw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpsubw(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn punpckhbw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpunpckhbw(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn punpckhqdq(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpunpckhqdq(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn punpcklbw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpunpcklbw(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn punpcklqdq(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpunpcklqdq(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn sqrtpd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_dst_vsqrtpd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn sqrtps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_dst_vsqrtps(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn sqrtss(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vsqrtss(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn subpd(this: *mut Self, dst: XMMRegister, arg: Operand) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Operand>::emit_vsubpd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, Operand> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn subps(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelperXMMRegister::emit_xmm_register_vsubps(
            &mut SharedMacroAssemblerBaseAvxHelperXMMRegister {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn subsd_with_args(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelperXMMRegister::emit_xmm_register_vsubsd(
            &mut SharedMacroAssemblerBaseAvxHelperXMMRegister {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn subsd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vsubsd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn unpcklps(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: Operand) {
        SharedMacroAssemblerBaseAvxHelperOperand::emit_xmm_register_vunpcklps(
            &mut SharedMacroAssemblerBaseAvxHelperOperand {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn xorpd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vxorpd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn xorps_with_args(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: Operand) {
        SharedMacroAssemblerBaseAvxHelperOperand::emit_xmm_register_vxorps(
            &mut SharedMacroAssemblerBaseAvxHelperOperand {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    pub unsafe fn xorps_plain(p0: *mut Self, p1: u8, p2: u8, p3: Operand) {
        Self::xorps_with_args(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    #[inline]
    pub unsafe fn xorps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vxorps(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    /// Many AVX processors have separate integer/floating-point domains, so use
    /// vmovaps if AVX is supported. On SSE, movaps is 1 byte shorter than movdqa,
    /// and has the same behavior. Most SSE processors also don't have the same
    /// delay moving between integer and floating-point domains.
    #[inline]
    pub unsafe fn movapd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        // Many AVX processors have separate integer/floating-point domains, so use
        // vmovaps if AVX is supported. On SSE, movaps is 1 byte shorter than movdqa,
        // and has the same behavior. Most SSE processors also don't have the same
        // delay moving between integer and floating-point domains.
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_dst_vmovapd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn movdqa(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_dst_vmovdqa(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pand_with_args(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelperXMMRegister::emit_xmm_register_vpand(
            &mut SharedMacroAssemblerBaseAvxHelperXMMRegister {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn pand(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpand(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn por(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpor(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pxor_with_args(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelperXMMRegister::emit_xmm_register_vpxor(
            &mut SharedMacroAssemblerBaseAvxHelperXMMRegister {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn pxor(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpxor(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn movshdup(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_dst_vmovshdup(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE3),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pabsb(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_dst_vpabsb(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSSE3),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pabsd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_dst_vpabsd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSSE3),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pabsw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_dst_vpabsw(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSSE3),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn palignr(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: u8) {
        SharedMacroAssemblerBaseAvxHelperU8XMMRegisterXMMRegister::emit_vpalignr(
            &mut SharedMacroAssemblerBaseAvxHelperU8XMMRegisterXMMRegister {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSSE3),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn pmulhrsw(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelperXMMRegister::emit_xmm_register_vpmulhrsw(
            &mut SharedMacroAssemblerBaseAvxHelperXMMRegister {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSSE3),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn psignb(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpsignb(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSSE3),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn psignd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpsignd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSSE3),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn psignw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpsignw(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSSE3),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn extractps(this: *mut Self, dst: Operand, arg: XMMRegister, args: u8) {
        SharedMacroAssemblerBaseAvxHelperU8Operand::emit_dst_vextractps(
            &mut SharedMacroAssemblerBaseAvxHelperU8Operand {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn packusdw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpackusdw(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pcmpeqq(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpcmpeqq(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pmaxsd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpmaxsd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pmaxud(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpmaxud(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pmaxuw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpmaxuw(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pminsb(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpminsb(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pminsd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpminsd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pminud(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpminud(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pminuw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_vpminuw(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn pmovzxbd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_dst_vpmovzxbd(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn ptest(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister>::emit_dst_vptest(
            &mut SharedMacroAssemblerBaseAvxHelper::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn roundpd(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: RoundingMode) {
        SharedMacroAssemblerBaseAvxHelperRoundingModeXMMRegister::emit_dst_vroundpd(
            &mut SharedMacroAssemblerBaseAvxHelperRoundingModeXMMRegister {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn roundps(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: RoundingMode) {
        SharedMacroAssemblerBaseAvxHelperRoundingModeXMMRegister::emit_dst_vroundps(
            &mut SharedMacroAssemblerBaseAvxHelperRoundingModeXMMRegister {
                assm: this as *mut Assembler,
                feature: optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn pinsr_helper_operand(
        this: *mut Self,
        assm: *mut Assembler,
        avx: rt::MemberFn,
        noavx: rt::MemberFn,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        imm8: u8,
        load_pc_offset: *mut u32,
        mut feature: optional<CpuFeature>,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            if !load_pc_offset.is_null() {
                *load_pc_offset = AssemblerBase::pc_offset(assm as *const AssemblerBase) as u32;
            }
            avx.get::<unsafe fn(*mut Assembler, u8, u8, Operand, u8), _>(assm)(
                avx.adjust(assm),
                rt::same_bytes(dst),
                rt::same_bytes(src1),
                src2,
                imm8,
            );
            return;
        }
        if dst.base.ne(src1.base) {
            Assembler::movaps(assm, dst, src1);
        }
        if !load_pc_offset.is_null() {
            *load_pc_offset = AssemblerBase::pc_offset(assm as *const AssemblerBase) as u32;
        }
        if feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(assm as *mut AssemblerBase, *optional::<CpuFeature>::deref_mut(&raw mut feature));
            noavx.get::<unsafe fn(*mut Assembler, u8, Operand, u8), _>(assm)(
                noavx.adjust(assm),
                rt::same_bytes(dst),
                src2,
                imm8,
            );
        } else {
            noavx.get::<unsafe fn(*mut Assembler, u8, Operand, u8), _>(assm)(
                noavx.adjust(assm),
                rt::same_bytes(dst),
                src2,
                imm8,
            );
        }
    }

    #[inline]
    pub unsafe fn pinsr_helper_register(
        this: *mut Self,
        assm: *mut Assembler,
        avx: rt::MemberFn,
        noavx: rt::MemberFn,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Register,
        imm8: u8,
        load_pc_offset: *mut u32,
        mut feature: optional<CpuFeature>,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            if !load_pc_offset.is_null() {
                *load_pc_offset = AssemblerBase::pc_offset(assm as *const AssemblerBase) as u32;
            }
            avx.get::<unsafe fn(*mut Assembler, u8, u8, u8, u8), _>(assm)(
                avx.adjust(assm),
                rt::same_bytes(dst),
                rt::same_bytes(src1),
                rt::same_bytes(src2),
                imm8,
            );
            return;
        }
        if dst.base.ne(src1.base) {
            Assembler::movaps(assm, dst, src1);
        }
        if !load_pc_offset.is_null() {
            *load_pc_offset = AssemblerBase::pc_offset(assm as *const AssemblerBase) as u32;
        }
        if feature.base.base.base.base.base.has_value() {
            CpuFeatureScope::new(assm as *mut AssemblerBase, *optional::<CpuFeature>::deref_mut(&raw mut feature));
            noavx.get::<unsafe fn(*mut Assembler, u8, u8, u8), _>(assm)(
                noavx.adjust(assm),
                rt::same_bytes(dst),
                rt::same_bytes(src2),
                imm8,
            );
        } else {
            noavx.get::<unsafe fn(*mut Assembler, u8, u8, u8), _>(assm)(
                noavx.adjust(assm),
                rt::same_bytes(dst),
                rt::same_bytes(src2),
                imm8,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMacroAssemblerBaseVtable {
    pub destroy: unsafe fn(*mut SharedMacroAssemblerBase),
    pub delete: unsafe fn(*mut SharedMacroAssemblerBase),
    pub aborted_code_generation: unsafe fn(*mut SharedMacroAssemblerBase),
    pub patch_in_heap_number_request: unsafe fn(*mut SharedMacroAssemblerBase, usize, usize),
    pub load_from_constants_table: unsafe fn(*mut SharedMacroAssemblerBase, u8, i32),
    pub load_root_register_offset: unsafe fn(*mut SharedMacroAssemblerBase, u8, isize),
    pub load_root_relative: unsafe fn(*mut SharedMacroAssemblerBase, u8, i32),
    pub store_root_relative: unsafe fn(*mut SharedMacroAssemblerBase, i32, u8),
    pub load_root: unsafe fn(*mut SharedMacroAssemblerBase, u8, u16),
}

pub static SHARED_MACRO_ASSEMBLER_BASE_VTABLE: rt::Const<(rt::VTable<SharedMacroAssemblerBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedMacroAssemblerBaseVtable {
            destroy: SharedMacroAssemblerBase::destroy,
            delete: |p0| unsafe {
                SharedMacroAssemblerBase::destroy(p0);
                Malloced::operator_delete(p0 as *mut rt::c_void);
            },
            aborted_code_generation: |p0| unsafe { AssemblerBase::aborted_code_generation(p0 as *mut AssemblerBase) },
            patch_in_heap_number_request: |p0, p1, p2| unsafe {
                Assembler::patch_in_heap_number_request(p0 as *mut Assembler, p1, rt::same_bytes(p2))
            },
            load_from_constants_table: |p0, p1, p2| rt::pure_virtual(),
            load_root_register_offset: |p0, p1, p2| rt::pure_virtual(),
            load_root_relative: |p0, p1, p2| rt::pure_virtual(),
            store_root_relative: |p0, p1, p2| rt::pure_virtual(),
            load_root: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub type SharedMacroAssemblerBaseAvxHelperU8Operand = SharedMacroAssemblerBaseAvxHelper_2<Operand, XMMRegister, u8>;

pub type SharedMacroAssemblerBaseAvxHelperU8Register = SharedMacroAssemblerBaseAvxHelper_2<Register, XMMRegister, u8>;

pub type SharedMacroAssemblerBaseAvxHelperU8XMMRegisterOperand =
    SharedMacroAssemblerBaseAvxHelper_2<XMMRegister, Operand, u8>;

pub type SharedMacroAssemblerBaseAvxHelperRoundingModeOperand =
    SharedMacroAssemblerBaseAvxHelper_2<XMMRegister, Operand, RoundingMode>;

pub type SharedMacroAssemblerBaseAvxHelperU8XMMRegisterXMMRegister =
    SharedMacroAssemblerBaseAvxHelper_2<XMMRegister, XMMRegister, u8>;

pub type SharedMacroAssemblerBaseAvxHelperOperand =
    SharedMacroAssemblerBaseAvxHelper_2<XMMRegister, XMMRegister, Operand>;

pub type SharedMacroAssemblerBaseAvxHelperRoundingModeXMMRegister =
    SharedMacroAssemblerBaseAvxHelper_2<XMMRegister, XMMRegister, RoundingMode>;

pub type SharedMacroAssemblerBaseAvxHelperXMMRegister =
    SharedMacroAssemblerBaseAvxHelper_2<XMMRegister, XMMRegister, XMMRegister>;

/// Common base class template shared by ia32 and x64 MacroAssembler. This uses
/// the Curiously Recurring Template Pattern (CRTP), where Impl is the actual
/// class (subclass of SharedMacroAssembler instantiated with the actual
/// class). This allows static polymorphism, where member functions can be move
/// into SharedMacroAssemblerBase, and we can also call into member functions
/// defined in ia32 or x64 specific MacroAssembler from within this template
/// class, via Impl.
///
/// Note: all member functions must be defined in this header file so that the
/// compiler can generate code for the function definitions. See
/// https://isocpp.org/wiki/faq/templates#templates-defn-vs-decl for rationale.
/// If a function does not need polymorphism, move it into
/// SharedMacroAssemblerBase, and define it outside of this header.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMacroAssembler {
    pub base: SharedMacroAssemblerBase,
}

impl SharedMacroAssembler {
    #[inline]
    pub unsafe fn construct_2<T: Copy, U: Copy>(
        this: *mut Self,
        p1: T,
        p2: U,
        p3: StrongAlias<CodeObjectRequiredTag, bool>,
        p4: UniquePtrAssemblerBuffer,
    ) where
        SharedMacroAssemblerBase: Construct<T, U>,
    {
        <SharedMacroAssemblerBase as Construct<T, U>>::construct(this as *mut SharedMacroAssemblerBase, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const SHARED_MACRO_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: *mut Isolate,
        p2: StrongAlias<CodeObjectRequiredTag, bool>,
        p3: UniquePtrAssemblerBuffer,
    ) {
        SharedMacroAssemblerBase::construct(this as *mut SharedMacroAssemblerBase, p1, p2, p3);
        *(this as *mut *const rt::Table) = &raw const SHARED_MACRO_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_zone(
        this: *mut Self,
        p1: *mut Isolate,
        p2: variant_2<*mut Zone, *mut AccountingAllocator>,
        p3: AssemblerOptions,
        p4: StrongAlias<CodeObjectRequiredTag, bool>,
        p5: UniquePtrAssemblerBuffer,
    ) {
        SharedMacroAssemblerBase::construct_zone_assembler_options(
            this as *mut SharedMacroAssemblerBase,
            p1,
            p2,
            p3,
            p4,
            p5,
        );
        *(this as *mut *const rt::Table) = &raw const SHARED_MACRO_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SharedMacroAssemblerBase::destroy(this as *mut SharedMacroAssemblerBase); }

    #[inline]
    pub unsafe fn abspd(this: *mut Self, dst: XMMRegister, src: XMMRegister, tmp: Register) {
        Self::float_unop(
            this,
            dst,
            src,
            tmp,
            rt::MemberFn::new(
                SharedMacroAssemblerBase::andps_plain as unsafe fn(*mut SharedMacroAssemblerBase, u8, u8, Operand),
            ),
            ExternalReference::address_of_double_abs_constant(),
        );
    }

    #[inline]
    pub unsafe fn absps(this: *mut Self, dst: XMMRegister, src: XMMRegister, tmp: Register) {
        Self::float_unop(
            this,
            dst,
            src,
            tmp,
            rt::MemberFn::new(
                SharedMacroAssemblerBase::andps_plain as unsafe fn(*mut SharedMacroAssemblerBase, u8, u8, Operand),
            ),
            ExternalReference::address_of_float_abs_constant(),
        );
    }

    #[inline]
    pub unsafe fn absph(this: *mut Self, dst: XMMRegister, src: XMMRegister, tmp: Register) {
        Self::float_unop(
            this,
            dst,
            src,
            tmp,
            rt::MemberFn::new(
                SharedMacroAssemblerBase::andps_plain as unsafe fn(*mut SharedMacroAssemblerBase, u8, u8, Operand),
            ),
            ExternalReference::address_of_fp16_abs_constant(),
        );
    }

    #[inline]
    pub unsafe fn negpd(this: *mut Self, dst: XMMRegister, src: XMMRegister, tmp: Register) {
        Self::float_unop(
            this,
            dst,
            src,
            tmp,
            rt::MemberFn::new(
                SharedMacroAssemblerBase::xorps_plain as unsafe fn(*mut SharedMacroAssemblerBase, u8, u8, Operand),
            ),
            ExternalReference::address_of_double_neg_constant(),
        );
    }

    #[inline]
    pub unsafe fn negps(this: *mut Self, dst: XMMRegister, src: XMMRegister, tmp: Register) {
        Self::float_unop(
            this,
            dst,
            src,
            tmp,
            rt::MemberFn::new(
                SharedMacroAssemblerBase::xorps_plain as unsafe fn(*mut SharedMacroAssemblerBase, u8, u8, Operand),
            ),
            ExternalReference::address_of_float_neg_constant(),
        );
    }

    #[inline]
    pub unsafe fn negph(this: *mut Self, dst: XMMRegister, src: XMMRegister, tmp: Register) {
        Self::float_unop(
            this,
            dst,
            src,
            tmp,
            rt::MemberFn::new(
                SharedMacroAssemblerBase::xorps_plain as unsafe fn(*mut SharedMacroAssemblerBase, u8, u8, Operand),
            ),
            ExternalReference::address_of_fp16_neg_constant(),
        );
    }

    #[inline]
    pub unsafe fn pextrd(this: *mut Self, dst: Register, src: XMMRegister, imm8: u8) {
        if imm8 == 0 {
            SharedMacroAssemblerBase::movd::<Register, XMMRegister>(this as *mut SharedMacroAssemblerBase, dst, src);
            return;
        }
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpextrd(this as *mut Assembler, dst, src, imm8);
        } else if CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            Assembler::pextrd_register(this as *mut Assembler, dst, src, imm8);
        } else {
            MacroAssembler::pextrd_pre_sse41(Self::impl_(this), dst, src, imm8);
        }
    }

    #[inline]
    pub unsafe fn pinsrd_xmm_register_operand(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        imm8: u8,
        load_pc_offset: *mut u32,
    ) {
        if CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            SharedMacroAssemblerBase::pinsr_helper_operand(
                this as *mut SharedMacroAssemblerBase,
                this as *mut Assembler,
                rt::MemberFn::new(Assembler::vpinsrd_plain_operand as unsafe fn(*mut Assembler, u8, u8, Operand, u8)),
                rt::MemberFn::new(Assembler::pinsrd_plain_operand as unsafe fn(*mut Assembler, u8, Operand, u8)),
                dst,
                src1,
                src2,
                imm8,
                load_pc_offset,
                optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
            );
        } else {
            if dst.base.ne(src1.base) {
                Assembler::movaps(this as *mut Assembler, dst, src1);
            }
            MacroAssembler::pinsrd_pre_sse41_operand(Self::impl_(this), dst, src2, imm8, load_pc_offset);
        }
    }

    #[inline]
    pub unsafe fn pinsrd_xmm_register_register(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Register,
        imm8: u8,
        load_pc_offset: *mut u32,
    ) {
        if CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            SharedMacroAssemblerBase::pinsr_helper_register(
                this as *mut SharedMacroAssemblerBase,
                this as *mut Assembler,
                rt::MemberFn::new(Assembler::vpinsrd_plain as unsafe fn(*mut Assembler, u8, u8, u8, u8)),
                rt::MemberFn::new(Assembler::pinsrd_plain as unsafe fn(*mut Assembler, u8, u8, u8)),
                dst,
                src1,
                src2,
                imm8,
                load_pc_offset,
                optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
            );
        } else {
            if dst.base.ne(src1.base) {
                Assembler::movaps(this as *mut Assembler, dst, src1);
            }
            MacroAssembler::pinsrd_pre_sse41(Self::impl_(this), dst, src2, imm8, load_pc_offset);
        }
    }

    #[inline]
    pub unsafe fn pinsrd<Op: Copy>(this: *mut Self, dst: XMMRegister, src: Op, imm8: u8, load_pc_offset: *mut u32)
    where
        Self: Pinsrd<Op>,
    {
        <Self as Pinsrd<Op>>::pinsrd(this, dst, dst, src, imm8, load_pc_offset);
    }

    #[inline]
    pub unsafe fn f64x2_convert_low_i32x4_u(
        this: *mut Self,
        dst: XMMRegister,
        mut src: XMMRegister,
        scratch: Register,
    ) {
        // dst = [ src_low, 0x43300000, src_high, 0x4330000 ];
        // 0x43300000'00000000 is a special double where the significand bits
        // precisely represents all uint32 numbers.
        if !CpuFeatures::is_supported(CpuFeature::AVX) && dst.base.ne(src.base) {
            Assembler::movaps(this as *mut Assembler, dst, src);
            src = dst;
        }
        SharedMacroAssemblerBase::unpcklps(
            this as *mut SharedMacroAssemblerBase,
            dst,
            src,
            Self::external_reference_as_operand(
                this,
                ExternalReference::address_of_wasm_f64x2_convert_low_i32x4_u_int_mask(),
                scratch,
            ),
        );
        SharedMacroAssemblerBase::subpd(
            this as *mut SharedMacroAssemblerBase,
            dst,
            Self::external_reference_as_operand(this, ExternalReference::address_of_wasm_double_2_power_52(), scratch),
        );
    }

    #[inline]
    pub unsafe fn i32x4_s_convert_f32x4(
        this: *mut Self,
        dst: XMMRegister,
        src: XMMRegister,
        tmp: XMMRegister,
        scratch: Register,
    ) {
        let op = Self::external_reference_as_operand(
            this,
            ExternalReference::address_of_wasm_int32_overflow_as_float(),
            scratch,
        );
        // This algorithm works by:
        // 1. lanes with NaNs are zero-ed
        // 2. lanes ge than 2147483648.0f (MAX_INT32+1) set to 0xffff'ffff
        // 3. cvttps2dq sets all out of range lanes to 0x8000'0000
        //   a. correct for underflows (< MIN_INT32)
        //   b. wrong for overflow, and we know which lanes overflow from 2.
        // 4. adjust for 3b by xor-ing 2 and 3
        //   a. 0x8000'0000 xor 0xffff'ffff = 0x7fff'ffff (MAX_INT32)
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcmpeqps(this as *mut Assembler, tmp, src, src);
            Assembler::vandps(this as *mut Assembler, dst, src, tmp);
            Assembler::vcmpgeps_operand(this as *mut Assembler, tmp, src, op);
            Assembler::vcvttps2dq(this as *mut Assembler, dst, dst);
            Assembler::vpxor(this as *mut Assembler, dst, dst, tmp);
        } else if src.base.eq(dst.base) {
            Assembler::movaps(this as *mut Assembler, tmp, src);
            Assembler::cmpeqps(this as *mut Assembler, tmp, tmp);
            Assembler::andps(this as *mut Assembler, dst, tmp);
            Assembler::movaps_operand(this as *mut Assembler, tmp, op);
            Assembler::cmpleps(this as *mut Assembler, tmp, dst);
            Assembler::cvttps2dq_xmm_register(this as *mut Assembler, dst, dst);
            Assembler::xorps(this as *mut Assembler, dst, tmp);
        } else {
            Assembler::movaps_operand(this as *mut Assembler, tmp, op);
            Assembler::cmpleps(this as *mut Assembler, tmp, src);
            Assembler::cvttps2dq_xmm_register(this as *mut Assembler, dst, src);
            Assembler::xorps(this as *mut Assembler, dst, tmp);
            Assembler::movaps(this as *mut Assembler, tmp, src);
            Assembler::cmpeqps(this as *mut Assembler, tmp, tmp);
            Assembler::andps(this as *mut Assembler, dst, tmp);
        }
    }

    #[inline]
    pub unsafe fn i32x4_trunc_sat_f64x2_s_zero(
        this: *mut Self,
        mut dst: XMMRegister,
        src: XMMRegister,
        scratch: XMMRegister,
        tmp: Register,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            let original_dst = dst;
            // Make sure we don't overwrite src.
            if dst.base.eq(src.base) {
                dst = scratch;
            }
            // dst = 0 if src == NaN, else all ones.
            Assembler::vcmpeqpd(this as *mut Assembler, dst, src, src);
            // dst = 0 if src == NaN, else INT32_MAX as double.
            Assembler::vandpd_operand(
                this as *mut Assembler,
                dst,
                dst,
                Self::external_reference_as_operand(
                    this,
                    ExternalReference::address_of_wasm_int32_max_as_double(),
                    tmp,
                ),
            );
            // dst = 0 if src == NaN, src is saturated to INT32_MAX as double.
            Assembler::vminpd(this as *mut Assembler, dst, src, dst);
            // Values > INT32_MAX already saturated, values < INT32_MIN raises an
            // exception, which is masked and returns 0x80000000.
            Assembler::vcvttpd2dq(this as *mut Assembler, original_dst, dst);
        } else {
            if dst.base.ne(src.base) {
                Assembler::movaps(this as *mut Assembler, dst, src);
            }
            Assembler::movaps(this as *mut Assembler, scratch, dst);
            Assembler::cmpeqpd(this as *mut Assembler, scratch, dst);
            Assembler::andps_operand(
                this as *mut Assembler,
                scratch,
                Self::external_reference_as_operand(
                    this,
                    ExternalReference::address_of_wasm_int32_max_as_double(),
                    tmp,
                ),
            );
            Assembler::minpd(this as *mut Assembler, dst, scratch);
            Assembler::cvttpd2dq(this as *mut Assembler, dst, dst);
        }
    }

    #[inline]
    pub unsafe fn i32x4_trunc_sat_f64x2_u_zero(
        this: *mut Self,
        dst: XMMRegister,
        src: XMMRegister,
        scratch: XMMRegister,
        tmp: Register,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vxorpd(this as *mut Assembler, scratch, scratch, scratch);
            // Saturate to 0.
            Assembler::vmaxpd(this as *mut Assembler, dst, src, scratch);
            // Saturate to UINT32_MAX.
            Assembler::vminpd_operand(
                this as *mut Assembler,
                dst,
                dst,
                Self::external_reference_as_operand(
                    this,
                    ExternalReference::address_of_wasm_uint32_max_as_double(),
                    tmp,
                ),
            );
            // Truncate.
            Assembler::vroundpd(this as *mut Assembler, dst, dst, RoundingMode::RoundToZero);
            // Add to special double where significant bits == uint32.
            Assembler::vaddpd_operand(
                this as *mut Assembler,
                dst,
                dst,
                Self::external_reference_as_operand(this, ExternalReference::address_of_wasm_double_2_power_52(), tmp),
            );
            // Extract low 32 bits of each double's significand, zero top lanes.
            // dst = [dst[0], dst[2], 0, 0]
            Assembler::vshufps(this as *mut Assembler, dst, dst, scratch, 0x88);
        } else {
            if dst.base.ne(src.base) {
                Assembler::movaps(this as *mut Assembler, dst, src);
            }
            Assembler::xorps(this as *mut Assembler, scratch, scratch);
            Assembler::maxpd(this as *mut Assembler, dst, scratch);
            Assembler::minpd_operand(
                this as *mut Assembler,
                dst,
                Self::external_reference_as_operand(
                    this,
                    ExternalReference::address_of_wasm_uint32_max_as_double(),
                    tmp,
                ),
            );
            Assembler::roundpd(this as *mut Assembler, dst, dst, RoundingMode::RoundToZero);
            Assembler::addpd_operand(
                this as *mut Assembler,
                dst,
                Self::external_reference_as_operand(this, ExternalReference::address_of_wasm_double_2_power_52(), tmp),
            );
            Assembler::shufps(this as *mut Assembler, dst, scratch, 0x88);
        }
    }

    #[inline]
    pub unsafe fn i32x4_trunc_f32x4_u(
        this: *mut Self,
        dst: XMMRegister,
        src: XMMRegister,
        scratch1: XMMRegister,
        scratch2: XMMRegister,
    ) {
        // NAN->0, negative->0.
        SharedMacroAssemblerBase::pxor(this as *mut SharedMacroAssemblerBase, scratch1, scratch1);
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmaxps(this as *mut Assembler, dst, src, scratch1);
        } else {
            if dst.base.ne(src.base) {
                Assembler::movaps(this as *mut Assembler, dst, src);
            }
            Assembler::maxps(this as *mut Assembler, dst, scratch1);
        }
        // scratch: float representation of max_signed.
        SharedMacroAssemblerBase::pcmpeqd(this as *mut SharedMacroAssemblerBase, scratch1, scratch1);
        SharedMacroAssemblerBase::psrld(this as *mut SharedMacroAssemblerBase, scratch1, 1); // 0x7fffffff
        SharedMacroAssemblerBase::cvtdq2ps(this as *mut SharedMacroAssemblerBase, scratch1, scratch1); // 0x4f000000
        // scratch2: convert (src-max_signed).
        // Set positive overflow lanes to 0x7FFFFFFF.
        // Set negative lanes to 0.
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vsubps(this as *mut Assembler, scratch2, dst, scratch1);
        } else {
            Assembler::movaps(this as *mut Assembler, scratch2, dst);
            Assembler::subps(this as *mut Assembler, scratch2, scratch1);
        }
        SharedMacroAssemblerBase::cmpleps(this as *mut SharedMacroAssemblerBase, scratch1, scratch2);
        SharedMacroAssemblerBase::cvttps2dq(this as *mut SharedMacroAssemblerBase, scratch2, scratch2);
        SharedMacroAssemblerBase::pxor(this as *mut SharedMacroAssemblerBase, scratch2, scratch1);
        SharedMacroAssemblerBase::pxor(this as *mut SharedMacroAssemblerBase, scratch1, scratch1);
        SharedMacroAssemblerBase::pmaxsd(this as *mut SharedMacroAssemblerBase, scratch2, scratch1);
        // Convert to int. Overflow lanes above max_signed will be 0x80000000.
        SharedMacroAssemblerBase::cvttps2dq(this as *mut SharedMacroAssemblerBase, dst, dst);
        // Add (src-max_signed) for overflow lanes.
        SharedMacroAssemblerBase::paddd(this as *mut SharedMacroAssemblerBase, dst, scratch2);
    }

    #[inline]
    pub unsafe fn i32x4_ext_add_pairwise_i16x8_s(
        this: *mut Self,
        dst: XMMRegister,
        mut src: XMMRegister,
        scratch: Register,
    ) {
        let op =
            Self::external_reference_as_operand(this, ExternalReference::address_of_wasm_i16x8_splat_0x0001(), scratch);
        // pmaddwd multiplies signed words in src and op, producing
        // signed doublewords, then adds pairwise.
        // src = |a|b|c|d|e|f|g|h|
        // dst = | a*1 + b*1 | c*1 + d*1 | e*1 + f*1 | g*1 + h*1 |
        if !CpuFeatures::is_supported(CpuFeature::AVX) && dst.base.ne(src.base) {
            Assembler::movaps(this as *mut Assembler, dst, src);
            src = dst;
        }
        SharedMacroAssemblerBase::pmaddwd_with_args(this as *mut SharedMacroAssemblerBase, dst, src, op);
    }

    #[inline]
    pub unsafe fn i16x8_ext_add_pairwise_i8x16_s(
        this: *mut Self,
        dst: XMMRegister,
        src: XMMRegister,
        scratch: XMMRegister,
        tmp: Register,
    ) {
        // pmaddubsw treats the first operand as unsigned, so pass the external
        // reference to it as the first operand.
        let op = Self::external_reference_as_operand(this, ExternalReference::address_of_wasm_i8x16_splat_0x01(), tmp);
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmovdqa(this as *mut Assembler, scratch, op);
            Assembler::vpmaddubsw(this as *mut Assembler, dst, scratch, src);
        } else if dst.base.eq(src.base) {
            Assembler::movaps_operand(this as *mut Assembler, scratch, op);
            Assembler::pmaddubsw(this as *mut Assembler, scratch, src);
            Assembler::movaps(this as *mut Assembler, dst, scratch);
        } else {
            Assembler::movaps_operand(this as *mut Assembler, dst, op);
            Assembler::pmaddubsw(this as *mut Assembler, dst, src);
        }
    }

    #[inline]
    pub unsafe fn i16x8_ext_add_pairwise_i8x16_u(
        this: *mut Self,
        dst: XMMRegister,
        src: XMMRegister,
        scratch: Register,
    ) {
        let op =
            Self::external_reference_as_operand(this, ExternalReference::address_of_wasm_i8x16_splat_0x01(), scratch);
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpmaddubsw_operand(this as *mut Assembler, dst, src, op);
        } else {
            if dst.base.ne(src.base) {
                Assembler::movaps(this as *mut Assembler, dst, src);
            }
            Assembler::pmaddubsw_operand(this as *mut Assembler, dst, op);
        }
    }

    #[inline]
    pub unsafe fn i8x16_swizzle(
        this: *mut Self,
        dst: XMMRegister,
        src: XMMRegister,
        mask: XMMRegister,
        scratch: XMMRegister,
        tmp: Register,
        omit_add: bool,
    ) {
        if omit_add {
            // We have determined that the indices are immediates, and they are either
            // within bounds, or the top bit is set, so we can omit the add.
            SharedMacroAssemblerBase::pshufb_with_mask(this as *mut SharedMacroAssemblerBase, dst, src, mask);
            return;
        }
        // Out-of-range indices should return 0, add 112 so that any value > 15
        // saturates to 128 (top bit set), so pshufb will zero that lane.
        let op =
            Self::external_reference_as_operand(this, ExternalReference::address_of_wasm_i8x16_swizzle_mask(), tmp);
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpaddusb_operand(this as *mut Assembler, scratch, mask, op);
            Assembler::vpshufb(this as *mut Assembler, dst, src, scratch);
        } else {
            Assembler::movaps_operand(this as *mut Assembler, scratch, op);
            if dst.base.ne(src.base) {
                Assembler::movaps(this as *mut Assembler, dst, src);
            }
            Assembler::paddusb(this as *mut Assembler, scratch, mask);
            Assembler::pshufb(this as *mut Assembler, dst, scratch);
        }
    }

    #[inline]
    pub unsafe fn i8x16_popcnt_pre_avx10(
        this: *mut Self,
        dst: XMMRegister,
        src: XMMRegister,
        tmp1: XMMRegister,
        tmp2: XMMRegister,
        scratch: Register,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmovdqa(
                this as *mut Assembler,
                tmp1,
                Self::external_reference_as_operand(
                    this,
                    ExternalReference::address_of_wasm_i8x16_splat_0x0f(),
                    scratch,
                ),
            );
            Assembler::vpandn(this as *mut Assembler, tmp2, tmp1, src);
            Assembler::vpand(this as *mut Assembler, dst, tmp1, src);
            Assembler::vmovdqa(
                this as *mut Assembler,
                tmp1,
                Self::external_reference_as_operand(
                    this,
                    ExternalReference::address_of_wasm_i8x16_popcnt_mask(),
                    scratch,
                ),
            );
            Assembler::vpsrlw_u8(this as *mut Assembler, tmp2, tmp2, 4);
            Assembler::vpshufb(this as *mut Assembler, dst, tmp1, dst);
            Assembler::vpshufb(this as *mut Assembler, tmp2, tmp1, tmp2);
            Assembler::vpaddb(this as *mut Assembler, dst, dst, tmp2);
        } else if CpuFeatures::is_supported(CpuFeature::INTEL_ATOM) {
            // Pre-Goldmont low-power Intel microarchitectures have very slow
            // PSHUFB instruction, thus use PSHUFB-free divide-and-conquer
            // algorithm on these processors. ATOM CPU feature captures exactly
            // the right set of processors.
            Assembler::movaps(this as *mut Assembler, tmp1, src);
            Assembler::psrlw_u8(this as *mut Assembler, tmp1, 1);
            if dst.base.ne(src.base) {
                Assembler::movaps(this as *mut Assembler, dst, src);
            }
            Assembler::andps_operand(
                this as *mut Assembler,
                tmp1,
                Self::external_reference_as_operand(
                    this,
                    ExternalReference::address_of_wasm_i8x16_splat_0x55(),
                    scratch,
                ),
            );
            Assembler::psubb(this as *mut Assembler, dst, tmp1);
            let splat_0x33 = Self::external_reference_as_operand(
                this,
                ExternalReference::address_of_wasm_i8x16_splat_0x33(),
                scratch,
            );
            Assembler::movaps(this as *mut Assembler, tmp1, dst);
            Assembler::andps_operand(this as *mut Assembler, dst, splat_0x33);
            Assembler::psrlw_u8(this as *mut Assembler, tmp1, 2);
            Assembler::andps_operand(this as *mut Assembler, tmp1, splat_0x33);
            Assembler::paddb(this as *mut Assembler, dst, tmp1);
            Assembler::movaps(this as *mut Assembler, tmp1, dst);
            Assembler::psrlw_u8(this as *mut Assembler, dst, 4);
            Assembler::paddb(this as *mut Assembler, dst, tmp1);
            Assembler::andps_operand(
                this as *mut Assembler,
                dst,
                Self::external_reference_as_operand(
                    this,
                    ExternalReference::address_of_wasm_i8x16_splat_0x0f(),
                    scratch,
                ),
            );
        } else {
            Assembler::movaps_operand(
                this as *mut Assembler,
                tmp1,
                Self::external_reference_as_operand(
                    this,
                    ExternalReference::address_of_wasm_i8x16_splat_0x0f(),
                    scratch,
                ),
            );
            let mask = Self::external_reference_as_operand(
                this,
                ExternalReference::address_of_wasm_i8x16_popcnt_mask(),
                scratch,
            );
            if tmp2.base.ne(tmp1.base) {
                Assembler::movaps(this as *mut Assembler, tmp2, tmp1);
            }
            Assembler::andps(this as *mut Assembler, tmp1, src);
            Assembler::andnps(this as *mut Assembler, tmp2, src);
            Assembler::psrlw_u8(this as *mut Assembler, tmp2, 4);
            Assembler::movaps_operand(this as *mut Assembler, dst, mask);
            Assembler::pshufb(this as *mut Assembler, dst, tmp1);
            Assembler::movaps_operand(this as *mut Assembler, tmp1, mask);
            Assembler::pshufb(this as *mut Assembler, tmp1, tmp2);
            Assembler::paddb(this as *mut Assembler, dst, tmp1);
        }
    }

    /// All implementation-specific methods must be called through this.
    #[inline]
    pub unsafe fn impl_(this: *mut Self) -> *mut MacroAssembler { this as *mut MacroAssembler }

    #[inline]
    pub unsafe fn external_reference_as_operand(
        this: *mut Self,
        reference: ExternalReference,
        scratch: Register,
    ) -> Operand {
        MacroAssembler::external_reference_as_operand_external_reference(Self::impl_(this), reference, scratch)
    }

    #[inline]
    pub unsafe fn float_unop(
        this: *mut Self,
        dst: XMMRegister,
        mut src: XMMRegister,
        tmp: Register,
        op: rt::MemberFn,
        ext: ExternalReference,
    ) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) && dst.base.ne(src.base) {
            Assembler::movaps(this as *mut Assembler, dst, src);
            src = dst;
        }
        let assm = this as *mut SharedMacroAssemblerBase;
        op.get::<unsafe fn(*mut SharedMacroAssemblerBase, u8, u8, Operand), _>(assm)(
            op.adjust(assm),
            rt::same_bytes(dst),
            rt::same_bytes(src),
            Self::external_reference_as_operand(this, ext, tmp),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMacroAssemblerVtable {
    pub destroy: unsafe fn(*mut SharedMacroAssembler),
    pub delete: unsafe fn(*mut SharedMacroAssembler),
    pub aborted_code_generation: unsafe fn(*mut SharedMacroAssembler),
    pub patch_in_heap_number_request: unsafe fn(*mut SharedMacroAssembler, usize, usize),
    pub load_from_constants_table: unsafe fn(*mut SharedMacroAssembler, u8, i32),
    pub load_root_register_offset: unsafe fn(*mut SharedMacroAssembler, u8, isize),
    pub load_root_relative: unsafe fn(*mut SharedMacroAssembler, u8, i32),
    pub store_root_relative: unsafe fn(*mut SharedMacroAssembler, i32, u8),
    pub load_root: unsafe fn(*mut SharedMacroAssembler, u8, u16),
}

pub static SHARED_MACRO_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<SharedMacroAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedMacroAssemblerVtable {
            destroy: SharedMacroAssembler::destroy,
            delete: |p0| unsafe {
                SharedMacroAssembler::destroy(p0);
                Malloced::operator_delete(p0 as *mut rt::c_void);
            },
            aborted_code_generation: |p0| unsafe { AssemblerBase::aborted_code_generation(p0 as *mut AssemblerBase) },
            patch_in_heap_number_request: |p0, p1, p2| unsafe {
                Assembler::patch_in_heap_number_request(p0 as *mut Assembler, p1, rt::same_bytes(p2))
            },
            load_from_constants_table: |p0, p1, p2| rt::pure_virtual(),
            load_root_register_offset: |p0, p1, p2| rt::pure_virtual(),
            load_root_relative: |p0, p1, p2| rt::pure_virtual(),
            store_root_relative: |p0, p1, p2| rt::pure_virtual(),
            load_root: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub trait Pinsrd<Op>: Sized {
    unsafe fn pinsrd(
        this: *mut SharedMacroAssembler,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Op,
        imm8: u8,
        load_pc_offset: *mut u32,
    );
}

impl Pinsrd<Operand> for SharedMacroAssembler {
    #[inline(always)]
    unsafe fn pinsrd(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        imm8: u8,
        load_pc_offset: *mut u32,
    ) {
        SharedMacroAssembler::pinsrd_xmm_register_operand(this, dst, src1, src2, imm8, load_pc_offset)
    }
}

impl Pinsrd<Register> for SharedMacroAssembler {
    #[inline(always)]
    unsafe fn pinsrd(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Register,
        imm8: u8,
        load_pc_offset: *mut u32,
    ) {
        SharedMacroAssembler::pinsrd_xmm_register_register(this, dst, src1, src2, imm8, load_pc_offset)
    }
}

impl SharedMacroAssemblerBase {
    // Operand on IA32 can be a wrapper for a single register, in which case they
    // should call i8x16_splat |src| being Register.

    pub unsafe fn move_(this: *mut Self, dst: Register, src: u32) {
        Assembler::movl::<Register, Immediate>(this as *mut Assembler, dst, Immediate::new(src as i32));
    }

    /// Move if registers are not identical.
    pub unsafe fn move_register(this: *mut Self, dst: Register, src: Register) {
        // Helper to paper over the different assembler function names.
        if dst.base.ne(src.base) {
            Assembler::movq::<Register, Register>(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn add(this: *mut Self, dst: Register, src: Immediate) {
        Assembler::addq::<Register, Immediate>(this as *mut Assembler, dst, src);
    }

    pub unsafe fn and(this: *mut Self, dst: Register, src: Immediate) {
        if is_uint32_i32(src.value()) {
            Assembler::andl_register::<Immediate>(this as *mut Assembler, dst, src);
        } else {
            Assembler::andq_register::<Immediate>(this as *mut Assembler, dst, src);
        }
    }

    /// Will move src1 to dst if AVX is not supported.
    pub unsafe fn movhps_xmm_register(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmovhps_xmm_register(this as *mut Assembler, dst, src1, src2);
        } else {
            if dst.base.ne(src1.base) {
                Assembler::movaps(this as *mut Assembler, dst, src1);
            }
            Assembler::movhps(this as *mut Assembler, dst, src2);
        }
    }

    pub unsafe fn movlps_xmm_register(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmovlps_xmm_register(this as *mut Assembler, dst, src1, src2);
        } else {
            if dst.base.ne(src1.base) {
                Assembler::movaps(this as *mut Assembler, dst, src1);
            }
            Assembler::movlps(this as *mut Assembler, dst, src2);
        }
    }

    pub unsafe fn blendvpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, mask: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vblendvpd(this as *mut Assembler, dst, src1, src2, mask);
        } else {
            Assembler::blendvpd(this as *mut Assembler, dst, src2);
        }
    }

    pub unsafe fn blendvps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, mask: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vblendvps(this as *mut Assembler, dst, src1, src2, mask);
        } else {
            Assembler::blendvps(this as *mut Assembler, dst, src2);
        }
    }

    pub unsafe fn pblendvb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, mask: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpblendvb(this as *mut Assembler, dst, src1, src2, mask);
        } else {
            Assembler::pblendvb(this as *mut Assembler, dst, src2);
        }
    }

    /// Shufps that will mov src1 into dst if AVX is not supported.
    pub unsafe fn shufps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, imm8: u8) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vshufps(this as *mut Assembler, dst, src1, src2, imm8);
        } else {
            if dst.base.ne(src1.base) {
                Assembler::movaps(this as *mut Assembler, dst, src1);
            }
            Assembler::shufps(this as *mut Assembler, dst, src2, imm8);
        }
    }

    pub unsafe fn pshufd(this: *mut Self, dst: XMMRegister, src: XMMRegister, shuffle: u8) {
        if shuffle == 0 && CpuFeatures::is_supported(CpuFeature::AVX2) && src.base.code() > 7 {
            Assembler::vpbroadcastd_xmm_register::<XMMRegister>(this as *mut Assembler, dst, src);
            return;
        }
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpshufd(this as *mut Assembler, dst, src, shuffle);
        } else {
            Assembler::pshufd(this as *mut Assembler, dst, src, shuffle);
        }
    }

    pub unsafe fn pshufd_operand(this: *mut Self, dst: XMMRegister, src: Operand, shuffle: u8) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpshufd_operand(this as *mut Assembler, dst, src, shuffle);
        } else {
            Assembler::pshufd_operand(this as *mut Assembler, dst, src, shuffle);
        }
    }

    pub unsafe fn f64x2_extract_lane(this: *mut Self, dst: XMMRegister, src: XMMRegister, lane: u8) {
        if lane == 0 {
            if dst.base.ne(src.base) {
                Self::movaps(this, dst, src);
            }
        } else if CpuFeatures::is_supported(CpuFeature::AVX) {
            // Pass src as operand to avoid false-dependency on dst.
            Assembler::vmovhlps(this as *mut Assembler, dst, src, src);
        } else {
            Assembler::movhlps(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn f64x2_replace_lane(this: *mut Self, dst: XMMRegister, src: XMMRegister, rep: XMMRegister, lane: u8) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            if lane == 0 {
                Assembler::vmovsd_xmm_register(this as *mut Assembler, dst, src, rep);
            } else {
                Assembler::vmovlhps(this as *mut Assembler, dst, src, rep);
            }
        } else {
            if dst.base.ne(src.base) {
                Assembler::movaps(this as *mut Assembler, dst, src);
            }
            if lane == 0 {
                Assembler::movsd_xmm_register(this as *mut Assembler, dst, rep);
            } else {
                Assembler::movlhps(this as *mut Assembler, dst, rep);
            }
        }
    }

    pub unsafe fn f32x4_min(
        this: *mut Self,
        dst: XMMRegister,
        mut lhs: XMMRegister,
        mut rhs: XMMRegister,
        scratch: XMMRegister,
    ) {
        // The minps instruction doesn't propagate NaNs and +0's in its first
        // operand. Perform minps in both orders, merge the results, and adjust.
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vminps(this as *mut Assembler, scratch, lhs, rhs);
            Assembler::vminps(this as *mut Assembler, dst, rhs, lhs);
        } else if dst.base.eq(lhs.base) || dst.base.eq(rhs.base) {
            let src = *if dst.base.eq(lhs.base) { &raw mut rhs } else { &raw mut lhs };
            Assembler::movaps(this as *mut Assembler, scratch, src);
            Assembler::minps(this as *mut Assembler, scratch, dst);
            Assembler::minps(this as *mut Assembler, dst, src);
        } else {
            Assembler::movaps(this as *mut Assembler, scratch, lhs);
            Assembler::minps(this as *mut Assembler, scratch, rhs);
            Assembler::movaps(this as *mut Assembler, dst, rhs);
            Assembler::minps(this as *mut Assembler, dst, lhs);
        }
        // Propagate -0's and NaNs, which may be non-canonical.
        Self::orps(this, scratch, dst);
        // Canonicalize NaNs by quieting and clearing the payload.
        Self::cmpunordps(this, dst, dst, scratch);
        Self::orps(this, scratch, dst);
        Self::psrld_xmm_register(this, dst, dst, 10);
        Self::andnps(this, dst, dst, scratch);
    }

    pub unsafe fn f32x4_max(
        this: *mut Self,
        dst: XMMRegister,
        mut lhs: XMMRegister,
        mut rhs: XMMRegister,
        scratch: XMMRegister,
    ) {
        // The maxps instruction doesn't propagate NaNs and +0's in its first
        // operand. Perform maxps in both orders, merge the results, and adjust.
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmaxps(this as *mut Assembler, scratch, lhs, rhs);
            Assembler::vmaxps(this as *mut Assembler, dst, rhs, lhs);
        } else if dst.base.eq(lhs.base) || dst.base.eq(rhs.base) {
            let src = *if dst.base.eq(lhs.base) { &raw mut rhs } else { &raw mut lhs };
            Assembler::movaps(this as *mut Assembler, scratch, src);
            Assembler::maxps(this as *mut Assembler, scratch, dst);
            Assembler::maxps(this as *mut Assembler, dst, src);
        } else {
            Assembler::movaps(this as *mut Assembler, scratch, lhs);
            Assembler::maxps(this as *mut Assembler, scratch, rhs);
            Assembler::movaps(this as *mut Assembler, dst, rhs);
            Assembler::maxps(this as *mut Assembler, dst, lhs);
        }
        // Find discrepancies.
        Self::xorps(this, dst, scratch);
        // Propagate NaNs, which may be non-canonical.
        Self::orps(this, scratch, dst);
        // Propagate sign discrepancy and (subtle) quiet NaNs.
        Self::subps(this, scratch, scratch, dst);
        // Canonicalize NaNs by clearing the payload. Sign is non-deterministic.
        Self::cmpunordps(this, dst, dst, scratch);
        Self::psrld_xmm_register(this, dst, dst, 10);
        Self::andnps(this, dst, dst, scratch);
    }

    pub unsafe fn f64x2_min(
        this: *mut Self,
        dst: XMMRegister,
        mut lhs: XMMRegister,
        mut rhs: XMMRegister,
        scratch: XMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            // The minpd instruction doesn't propagate NaNs and +0's in its first
            // operand. Perform minpd in both orders, merge the resuls, and adjust.
            Assembler::vminpd(this as *mut Assembler, scratch, lhs, rhs);
            Assembler::vminpd(this as *mut Assembler, dst, rhs, lhs);
            // propagate -0's and NaNs, which may be non-canonical.
            Assembler::vorpd(this as *mut Assembler, scratch, scratch, dst);
            // Canonicalize NaNs by quieting and clearing the payload.
            Assembler::vcmpunordpd(this as *mut Assembler, dst, dst, scratch);
            Assembler::vorpd(this as *mut Assembler, scratch, scratch, dst);
            Assembler::vpsrlq_u8(this as *mut Assembler, dst, dst, 13);
            Assembler::vandnpd(this as *mut Assembler, dst, dst, scratch);
        } else {
            // Compare lhs with rhs, and rhs with lhs, and have the results in scratch
            // and dst. If dst overlaps with lhs or rhs, we can save a move.
            if dst.base.eq(lhs.base) || dst.base.eq(rhs.base) {
                let src = *if dst.base.eq(lhs.base) { &raw mut rhs } else { &raw mut lhs };
                Assembler::movaps(this as *mut Assembler, scratch, src);
                Assembler::minpd(this as *mut Assembler, scratch, dst);
                Assembler::minpd(this as *mut Assembler, dst, src);
            } else {
                Assembler::movaps(this as *mut Assembler, scratch, lhs);
                Assembler::movaps(this as *mut Assembler, dst, rhs);
                Assembler::minpd(this as *mut Assembler, scratch, rhs);
                Assembler::minpd(this as *mut Assembler, dst, lhs);
            }
            Assembler::orpd(this as *mut Assembler, scratch, dst);
            Assembler::cmpunordpd(this as *mut Assembler, dst, scratch);
            Assembler::orpd(this as *mut Assembler, scratch, dst);
            Assembler::psrlq_u8(this as *mut Assembler, dst, 13);
            Assembler::andnpd(this as *mut Assembler, dst, scratch);
        }
    }

    pub unsafe fn f64x2_max(
        this: *mut Self,
        dst: XMMRegister,
        mut lhs: XMMRegister,
        mut rhs: XMMRegister,
        scratch: XMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            // The maxpd instruction doesn't propagate NaNs and +0's in its first
            // operand. Perform maxpd in both orders, merge the resuls, and adjust.
            Assembler::vmaxpd(this as *mut Assembler, scratch, lhs, rhs);
            Assembler::vmaxpd(this as *mut Assembler, dst, rhs, lhs);
            // Find discrepancies.
            Assembler::vxorpd(this as *mut Assembler, dst, dst, scratch);
            // Propagate NaNs, which may be non-canonical.
            Assembler::vorpd(this as *mut Assembler, scratch, scratch, dst);
            // Propagate sign discrepancy and (subtle) quiet NaNs.
            Assembler::vsubpd(this as *mut Assembler, scratch, scratch, dst);
            // Canonicalize NaNs by clearing the payload. Sign is non-deterministic.
            Assembler::vcmpunordpd(this as *mut Assembler, dst, dst, scratch);
            Assembler::vpsrlq_u8(this as *mut Assembler, dst, dst, 13);
            Assembler::vandnpd(this as *mut Assembler, dst, dst, scratch);
        } else {
            if dst.base.eq(lhs.base) || dst.base.eq(rhs.base) {
                let src = *if dst.base.eq(lhs.base) { &raw mut rhs } else { &raw mut lhs };
                Assembler::movaps(this as *mut Assembler, scratch, src);
                Assembler::maxpd(this as *mut Assembler, scratch, dst);
                Assembler::maxpd(this as *mut Assembler, dst, src);
            } else {
                Assembler::movaps(this as *mut Assembler, scratch, lhs);
                Assembler::movaps(this as *mut Assembler, dst, rhs);
                Assembler::maxpd(this as *mut Assembler, scratch, rhs);
                Assembler::maxpd(this as *mut Assembler, dst, lhs);
            }
            Assembler::xorpd(this as *mut Assembler, dst, scratch);
            Assembler::orpd(this as *mut Assembler, scratch, dst);
            Assembler::subpd(this as *mut Assembler, scratch, dst);
            Assembler::cmpunordpd(this as *mut Assembler, dst, scratch);
            Assembler::psrlq_u8(this as *mut Assembler, dst, 13);
            Assembler::andnpd(this as *mut Assembler, dst, scratch);
        }
    }

    pub unsafe fn f32x4_splat(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            Assembler::vbroadcastss(this as *mut Assembler, dst, src);
        } else if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vshufps(this as *mut Assembler, dst, src, src, 0);
        } else if dst.base.eq(src.base) {
            // 1 byte shorter than pshufd.
            Assembler::shufps(this as *mut Assembler, dst, src, 0);
        } else {
            Assembler::pshufd(this as *mut Assembler, dst, src, 0);
        }
    }

    pub unsafe fn f32x4_extract_lane(this: *mut Self, dst: XMMRegister, src: XMMRegister, lane: u8) {
        // These instructions are shorter than insertps, but will leave junk in
        // the top lanes of dst.
        if lane == 0 {
            if dst.base.ne(src.base) {
                Self::movaps(this, dst, src);
            }
        } else if lane == 1 {
            Self::movshdup(this, dst, src);
        } else if lane == 2 && dst.base.eq(src.base) {
            // Check dst == src to avoid false dependency on dst.
            Self::movhlps(this, dst, src);
        } else if dst.base.eq(src.base) {
            Self::shufps(this, dst, src, src, lane);
        } else {
            Self::pshufd(this, dst, src, lane);
        }
    }

    pub unsafe fn s128_store32_lane(this: *mut Self, dst: Operand, src: XMMRegister, laneidx: u8) {
        if laneidx == 0 {
            Self::movss::<Operand, XMMRegister>(this, dst, src);
        } else {
            Self::extractps(this, dst, src, laneidx);
        }
    }

    pub unsafe fn i8x16_splat(this: *mut Self, dst: XMMRegister, src: Register, scratch: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            Self::movd::<XMMRegister, Register>(this, scratch, src);
            Assembler::vpbroadcastb_xmm_register::<XMMRegister>(this as *mut Assembler, dst, scratch);
        } else {
            Self::i8x16_splat_pre_avx2::<Register>(this, dst, src, scratch);
        }
    }

    pub unsafe fn i8x16_splat_operand(this: *mut Self, dst: XMMRegister, src: Operand, scratch: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            Assembler::vpbroadcastb_xmm_register::<Operand>(this as *mut Assembler, dst, src);
        } else {
            Self::i8x16_splat_pre_avx2::<Operand>(this, dst, src, scratch);
        }
    }

    pub unsafe fn i8x16_shl(
        this: *mut Self,
        dst: XMMRegister,
        mut src1: XMMRegister,
        src2: u8,
        tmp1: Register,
        tmp2: XMMRegister,
    ) {
        // Perform 16-bit shift, then mask away low bits.
        if !CpuFeatures::is_supported(CpuFeature::AVX) && dst.base.ne(src1.base) {
            Assembler::movaps(this as *mut Assembler, dst, src1);
            src1 = dst;
        }
        let shift = truncate_to_int3(src2);
        Self::psllw_xmm_register::<u8>(this, dst, src1, shift);
        let bmask = 0xffi32.wrapping_shl(shift as u32) as u8;
        let mask = ((bmask as u32) << 24) | ((bmask as u32) << 16) | ((bmask as u32) << 8) | bmask as u32;
        Self::move_(this, tmp1, mask);
        Self::movd::<XMMRegister, Register>(this, tmp2, tmp1);
        Self::pshufd(this, tmp2, tmp2, 0);
        Self::pand(this, dst, tmp2);
    }

    pub unsafe fn i8x16_shl_register(
        this: *mut Self,
        dst: XMMRegister,
        mut src1: XMMRegister,
        src2: Register,
        tmp1: Register,
        tmp2: XMMRegister,
        tmp3: XMMRegister,
    ) {
        // Take shift value modulo 8.
        Self::move_register(this, tmp1, src2);
        Self::and(this, tmp1, Immediate::new(7));
        Self::add(this, tmp1, Immediate::new(8));
        // Create a mask to unset high bits.
        Self::movd::<XMMRegister, Register>(this, tmp3, tmp1);
        Self::pcmpeqd(this, tmp2, tmp2);
        Self::psrlw_xmm_register::<XMMRegister>(this, tmp2, tmp2, tmp3);
        Self::packuswb(this, tmp2, tmp2);
        if !CpuFeatures::is_supported(CpuFeature::AVX) && dst.base.ne(src1.base) {
            Assembler::movaps(this as *mut Assembler, dst, src1);
            src1 = dst;
        }
        // Mask off the unwanted bits before word-shifting.
        Self::pand_with_args(this, dst, src1, tmp2);
        Self::add(this, tmp1, Immediate::new(-8));
        Self::movd::<XMMRegister, Register>(this, tmp3, tmp1);
        Self::psllw_xmm_register::<XMMRegister>(this, dst, dst, tmp3);
    }

    pub unsafe fn i8x16_shr_s(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: u8, tmp: XMMRegister) {
        let mut shift = truncate_to_int3(src2);
        // Optimization for shift == 7, replicating the sign bit across the vector.
        // This is a common pattern for sign extension.
        if shift == 7 {
            if dst.base.eq(src1.base) {
                Self::pxor(this, tmp, tmp);
                Self::pcmpgtb(this, tmp, src1);
                Self::movaps(this, dst, tmp);
            } else {
                Self::pxor(this, dst, dst);
                Self::pcmpgtb(this, dst, src1);
            }
            return;
        }
        // Unpack bytes into words, do word (16-bit) shifts, and repack.
        shift = shift.wrapping_add(8);
        Self::punpckhbw(this, tmp, src1);
        Self::punpcklbw(this, dst, src1);
        Self::psraw::<u8>(this, tmp, shift);
        Self::psraw::<u8>(this, dst, shift);
        Self::packsswb(this, dst, tmp);
    }

    pub unsafe fn i8x16_shr_s_register(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Register,
        tmp1: Register,
        tmp2: XMMRegister,
        tmp3: XMMRegister,
    ) {
        // Unpack the bytes into words, do arithmetic shifts, and repack.
        Self::punpckhbw(this, tmp2, src1);
        Self::punpcklbw(this, dst, src1);
        // Prepare shift value
        Self::move_register(this, tmp1, src2);
        // Take shift value modulo 8.
        Self::and(this, tmp1, Immediate::new(7));
        Self::add(this, tmp1, Immediate::new(8));
        Self::movd::<XMMRegister, Register>(this, tmp3, tmp1);
        Self::psraw::<XMMRegister>(this, tmp2, tmp3);
        Self::psraw::<XMMRegister>(this, dst, tmp3);
        Self::packsswb(this, dst, tmp2);
    }

    pub unsafe fn i8x16_shr_u(
        this: *mut Self,
        dst: XMMRegister,
        mut src1: XMMRegister,
        src2: u8,
        tmp1: Register,
        tmp2: XMMRegister,
    ) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) && dst.base.ne(src1.base) {
            Assembler::movaps(this as *mut Assembler, dst, src1);
            src1 = dst;
        }
        // Perform 16-bit shift, then mask away high bits.
        let shift = truncate_to_int3(src2);
        Self::psrlw_xmm_register::<u8>(this, dst, src1, shift);
        let bmask = 0xffi32.wrapping_shr(shift as u32) as u8;
        let mask = ((bmask as u32) << 24) | ((bmask as u32) << 16) | ((bmask as u32) << 8) | bmask as u32;
        Self::move_(this, tmp1, mask);
        Self::movd::<XMMRegister, Register>(this, tmp2, tmp1);
        Self::pshufd(this, tmp2, tmp2, 0);
        Self::pand(this, dst, tmp2);
    }

    pub unsafe fn i8x16_shr_u_register(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Register,
        tmp1: Register,
        tmp2: XMMRegister,
        tmp3: XMMRegister,
    ) {
        // Unpack the bytes into words, do logical shifts, and repack.
        Self::punpckhbw(this, tmp2, src1);
        Self::punpcklbw(this, dst, src1);
        // Prepare shift value.
        Self::move_register(this, tmp1, src2);
        // Take shift value modulo 8.
        Self::and(this, tmp1, Immediate::new(7));
        Self::add(this, tmp1, Immediate::new(8));
        Self::movd::<XMMRegister, Register>(this, tmp3, tmp1);
        Self::psrlw::<XMMRegister>(this, tmp2, tmp3);
        Self::psrlw::<XMMRegister>(this, dst, tmp3);
        Self::packuswb(this, dst, tmp2);
    }

    pub unsafe fn i16x8_splat(this: *mut Self, dst: XMMRegister, src: Register) {
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            Self::movd::<XMMRegister, Register>(this, dst, src);
            Assembler::vpbroadcastw_xmm_register::<XMMRegister>(this as *mut Assembler, dst, dst);
        } else {
            Self::i16x8_splat_pre_avx2::<Register>(this, dst, src);
        }
    }

    pub unsafe fn i16x8_splat_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            Assembler::vpbroadcastw_xmm_register::<Operand>(this as *mut Assembler, dst, src);
        } else {
            Self::i16x8_splat_pre_avx2::<Operand>(this, dst, src);
        }
    }

    pub unsafe fn i16x8_ext_mul_low(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        scratch: XMMRegister,
        is_signed: bool,
    ) {
        if is_signed {
            Self::pmovsxbw::<XMMRegister>(this, scratch, src1);
        } else {
            Self::pmovzxbw::<XMMRegister>(this, scratch, src1);
        }
        if is_signed {
            Self::pmovsxbw::<XMMRegister>(this, dst, src2);
        } else {
            Self::pmovzxbw::<XMMRegister>(this, dst, src2);
        }
        Self::pmullw(this, dst, scratch);
    }

    pub unsafe fn i16x8_ext_mul_high_s(
        this: *mut Self,
        dst: XMMRegister,
        mut src1: XMMRegister,
        mut src2: XMMRegister,
        scratch: XMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpunpckhbw(this as *mut Assembler, scratch, src1, src1);
            Assembler::vpsraw_u8(this as *mut Assembler, scratch, scratch, 8);
            Assembler::vpunpckhbw(this as *mut Assembler, dst, src2, src2);
            Assembler::vpsraw_u8(this as *mut Assembler, dst, dst, 8);
            Assembler::vpmullw(this as *mut Assembler, dst, dst, scratch);
        } else {
            if dst.base.eq(src2.base) && src1.base.ne(src2.base) {
                swap_ref::<XMMRegister>(&raw mut src1, &raw mut src2);
            } else if dst.base.ne(src1.base) {
                Assembler::movaps(this as *mut Assembler, dst, src1);
            }
            Assembler::movaps(this as *mut Assembler, scratch, src2);
            Assembler::punpckhbw(this as *mut Assembler, dst, dst);
            Assembler::psraw_u8(this as *mut Assembler, dst, 8);
            Assembler::punpckhbw(this as *mut Assembler, scratch, scratch);
            Assembler::psraw_u8(this as *mut Assembler, scratch, 8);
            Assembler::pmullw(this as *mut Assembler, dst, scratch);
        }
    }

    pub unsafe fn i16x8_ext_mul_high_u(
        this: *mut Self,
        dst: XMMRegister,
        mut src1: XMMRegister,
        mut src2: XMMRegister,
        scratch: XMMRegister,
    ) {
        // The logic here is slightly complicated to handle all the cases of register
        // aliasing. This allows flexibility for callers in TurboFan and Liftoff.
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            if src1.base.eq(src2.base) {
                Assembler::vpxor(this as *mut Assembler, scratch, scratch, scratch);
                Assembler::vpunpckhbw(this as *mut Assembler, dst, src1, scratch);
                Assembler::vpmullw(this as *mut Assembler, dst, dst, dst);
            } else {
                if dst.base.eq(src2.base) {
                    // We overwrite dst, then use src2, so swap src1 and src2.
                    swap_ref::<XMMRegister>(&raw mut src1, &raw mut src2);
                }
                Assembler::vpxor(this as *mut Assembler, scratch, scratch, scratch);
                Assembler::vpunpckhbw(this as *mut Assembler, dst, src1, scratch);
                Assembler::vpunpckhbw(this as *mut Assembler, scratch, src2, scratch);
                Assembler::vpmullw(this as *mut Assembler, dst, dst, scratch);
            }
        } else if src1.base.eq(src2.base) {
            Assembler::xorps(this as *mut Assembler, scratch, scratch);
            if dst.base.ne(src1.base) {
                Assembler::movaps(this as *mut Assembler, dst, src1);
            }
            Assembler::punpckhbw(this as *mut Assembler, dst, scratch);
            Assembler::pmullw(this as *mut Assembler, dst, dst);
        } else {
            // When dst == src1, nothing special needs to be done.
            // When dst == src2, swap src1 and src2, since we overwrite dst.
            // When dst is unique, copy src1 to dst first.
            if dst.base.eq(src2.base) {
                swap_ref::<XMMRegister>(&raw mut src1, &raw mut src2);
                // Now, dst == src1.
            } else if dst.base.ne(src1.base) {
                // dst != src1 && dst != src2.
                Assembler::movaps(this as *mut Assembler, dst, src1);
            }
            Assembler::xorps(this as *mut Assembler, scratch, scratch);
            Assembler::punpckhbw(this as *mut Assembler, dst, scratch);
            Assembler::punpckhbw(this as *mut Assembler, scratch, src2);
            Assembler::psrlw_u8(this as *mut Assembler, scratch, 8);
            Assembler::pmullw(this as *mut Assembler, dst, scratch);
        }
    }

    pub unsafe fn i16x8_s_convert_i8x16_high(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            // src = |a|b|c|d|e|f|g|h|i|j|k|l|m|n|o|p| (high)
            // dst = |i|i|j|j|k|k|l|l|m|m|n|n|o|o|p|p|
            Assembler::vpunpckhbw(this as *mut Assembler, dst, src, src);
            Assembler::vpsraw_u8(this as *mut Assembler, dst, dst, 8);
        } else if dst.base.eq(src.base) {
            // 2 bytes shorter than pshufd, but has depdency on dst.
            Assembler::movhlps(this as *mut Assembler, dst, src);
            Assembler::pmovsxbw(this as *mut Assembler, dst, dst);
        } else {
            // No dependency on dst.
            Assembler::pshufd(this as *mut Assembler, dst, src, 0xEE);
            Assembler::pmovsxbw(this as *mut Assembler, dst, dst);
        }
    }

    pub unsafe fn i16x8_u_convert_i8x16_high(
        this: *mut Self,
        mut dst: XMMRegister,
        src: XMMRegister,
        mut scratch: XMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            // tmp = |0|0|0|0|0|0|0|0 | 0|0|0|0|0|0|0|0|
            // src = |a|b|c|d|e|f|g|h | i|j|k|l|m|n|o|p|
            // dst = |0|a|0|b|0|c|0|d | 0|e|0|f|0|g|0|h|
            let tmp = *if dst.base.eq(src.base) { &raw mut scratch } else { &raw mut dst };
            Assembler::vpxor(this as *mut Assembler, tmp, tmp, tmp);
            Assembler::vpunpckhbw(this as *mut Assembler, dst, src, tmp);
        } else if dst.base.eq(src.base) {
            // xorps can be executed on more ports than pshufd.
            Assembler::xorps(this as *mut Assembler, scratch, scratch);
            Assembler::punpckhbw(this as *mut Assembler, dst, scratch);
        } else {
            // No dependency on dst.
            Assembler::pshufd(this as *mut Assembler, dst, src, 0xEE);
            Assembler::pmovzxbw(this as *mut Assembler, dst, dst);
        }
    }

    /// Will move src1 to dst if AVX is not supported.
    pub unsafe fn i16x8_q15_mul_r_sat_s(
        this: *mut Self,
        dst: XMMRegister,
        mut src1: XMMRegister,
        mut src2: XMMRegister,
        scratch: XMMRegister,
    ) {
        // k = i16x8.splat(0x8000)
        Self::pcmpeqd(this, scratch, scratch);
        Self::psllw_xmm_register::<u8>(this, scratch, scratch, 15);
        if !CpuFeatures::is_supported(CpuFeature::AVX) && dst.base.ne(src1.base) {
            if dst.base.eq(src2.base) {
                swap_ref::<XMMRegister>(&raw mut src1, &raw mut src2);
            } else {
                Assembler::movaps(this as *mut Assembler, dst, src1);
                src1 = dst;
            }
        }
        Self::pmulhrsw(this, dst, src1, src2);
        Self::pcmpeqw(this, scratch, dst);
        Self::pxor(this, dst, scratch);
    }

    pub unsafe fn i16x8_dot_i8x16_i7x16_s(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpmaddubsw(this as *mut Assembler, dst, src2, src1);
        } else {
            if dst.base.ne(src2.base) {
                Assembler::movdqa_xmm_register_xmm_register(this as *mut Assembler, dst, src2);
            }
            Assembler::pmaddubsw(this as *mut Assembler, dst, src1);
        }
    }

    pub unsafe fn i32x4_dot_i8x16_i7x16_add_s(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        src3: XMMRegister,
        scratch: XMMRegister,
        splat_reg: XMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX_VNNI_INT8) {
            if dst.base.eq(src3.base) {
                Assembler::vpdpbssd(this as *mut Assembler, dst, src2, src1);
            } else {
                Self::movdqa(this, dst, src3);
                Assembler::vpdpbssd(this as *mut Assembler, dst, src2, src1);
            }
            return;
        } else if CpuFeatures::is_supported(CpuFeature::AVX_VNNI) {
            if dst.base.eq(src3.base) {
                Assembler::vpdpbusd(this as *mut Assembler, dst, src2, src1);
            } else {
                Self::movdqa(this, dst, src3);
                Assembler::vpdpbusd(this as *mut Assembler, dst, src2, src1);
            }
            return;
        }
        // k = i16x8.splat(1)
        Self::pcmpeqd(this, splat_reg, splat_reg);
        Self::psrlw_xmm_register::<u8>(this, splat_reg, splat_reg, 15);
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpmaddubsw(this as *mut Assembler, scratch, src2, src1);
        } else {
            Assembler::movdqa_xmm_register_xmm_register(this as *mut Assembler, scratch, src2);
            Assembler::pmaddubsw(this as *mut Assembler, scratch, src1);
        }
        Self::pmaddwd(this, scratch, splat_reg);
        if dst.base.eq(src3.base) {
            Self::paddd(this, dst, scratch);
        } else {
            Self::movdqa(this, dst, src3);
            Self::paddd(this, dst, scratch);
        }
    }

    pub unsafe fn i32x4_ext_add_pairwise_i16x8_u(
        this: *mut Self,
        dst: XMMRegister,
        src: XMMRegister,
        tmp: XMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            // src = |a|b|c|d|e|f|g|h| (low)
            // scratch = |0|a|0|c|0|e|0|g|
            Assembler::vpsrld_u8(this as *mut Assembler, tmp, src, 16);
            // dst = |0|b|0|d|0|f|0|h|
            Assembler::vpblendw(this as *mut Assembler, dst, src, tmp, 0xAA);
            // dst = |a+b|c+d|e+f|g+h|
            Assembler::vpaddd(this as *mut Assembler, dst, tmp, dst);
        } else if CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            // There is a potentially better lowering if we get rip-relative
            // constants, see https://github.com/WebAssembly/simd/pull/380.
            Assembler::movaps(this as *mut Assembler, tmp, src);
            Assembler::psrld_u8(this as *mut Assembler, tmp, 16);
            if dst.base.ne(src.base) {
                Assembler::movaps(this as *mut Assembler, dst, src);
            }
            Assembler::pblendw_xmm_register(this as *mut Assembler, dst, tmp, 0xAA);
            Assembler::paddd(this as *mut Assembler, dst, tmp);
        } else {
            // src = |a|b|c|d|e|f|g|h|
            // tmp = i32x4.splat(0x0000FFFF)
            Assembler::pcmpeqd(this as *mut Assembler, tmp, tmp);
            Assembler::psrld_u8(this as *mut Assembler, tmp, 16);
            // tmp =|0|b|0|d|0|f|0|h|
            Assembler::andps(this as *mut Assembler, tmp, src);
            // dst = |0|a|0|c|0|e|0|g|
            if dst.base.ne(src.base) {
                Assembler::movaps(this as *mut Assembler, dst, src);
            }
            Assembler::psrld_u8(this as *mut Assembler, dst, 16);
            // dst = |a+b|c+d|e+f|g+h|
            Assembler::paddd(this as *mut Assembler, dst, tmp);
        }
    }

    /// Requires that dst == src1 if AVX is not supported.
    /// 1. Multiply low word into scratch.
    /// 2. Multiply high word (can be signed or unsigned) into dst.
    /// 3. Unpack and interleave scratch and dst into dst.
    pub unsafe fn i32x4_ext_mul(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        scratch: XMMRegister,
        low: bool,
        is_signed: bool,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpmullw(this as *mut Assembler, scratch, src1, src2);
            if is_signed {
                Assembler::vpmulhw(this as *mut Assembler, dst, src1, src2);
            } else {
                Assembler::vpmulhuw(this as *mut Assembler, dst, src1, src2);
            }
            if low {
                Assembler::vpunpcklwd(this as *mut Assembler, dst, scratch, dst);
            } else {
                Assembler::vpunpckhwd(this as *mut Assembler, dst, scratch, dst);
            }
        } else {
            Assembler::movaps(this as *mut Assembler, scratch, src1);
            Assembler::pmullw(this as *mut Assembler, dst, src2);
            if is_signed {
                Assembler::pmulhw(this as *mut Assembler, scratch, src2);
            } else {
                Assembler::pmulhuw(this as *mut Assembler, scratch, src2);
            }
            if low {
                Assembler::punpcklwd(this as *mut Assembler, dst, scratch);
            } else {
                Assembler::punpckhwd(this as *mut Assembler, dst, scratch);
            }
        }
    }

    pub unsafe fn i32x4_s_convert_i16x8_high(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            // src = |a|b|c|d|e|f|g|h| (high)
            // dst = |e|e|f|f|g|g|h|h|
            Assembler::vpunpckhwd(this as *mut Assembler, dst, src, src);
            Assembler::vpsrad_u8(this as *mut Assembler, dst, dst, 16);
        } else if dst.base.eq(src.base) {
            // 2 bytes shorter than pshufd, but has depdency on dst.
            Assembler::movhlps(this as *mut Assembler, dst, src);
            Assembler::pmovsxwd(this as *mut Assembler, dst, dst);
        } else {
            // No dependency on dst.
            Assembler::pshufd(this as *mut Assembler, dst, src, 0xEE);
            Assembler::pmovsxwd(this as *mut Assembler, dst, dst);
        }
    }

    pub unsafe fn i32x4_u_convert_i16x8_high(
        this: *mut Self,
        mut dst: XMMRegister,
        src: XMMRegister,
        mut scratch: XMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            // scratch = |0|0|0|0|0|0|0|0|
            // src     = |a|b|c|d|e|f|g|h|
            // dst     = |0|a|0|b|0|c|0|d|
            let tmp = *if dst.base.eq(src.base) { &raw mut scratch } else { &raw mut dst };
            Assembler::vpxor(this as *mut Assembler, tmp, tmp, tmp);
            Assembler::vpunpckhwd(this as *mut Assembler, dst, src, tmp);
        } else if dst.base.eq(src.base) {
            // xorps can be executed on more ports than pshufd.
            Assembler::xorps(this as *mut Assembler, scratch, scratch);
            Assembler::punpckhwd(this as *mut Assembler, dst, scratch);
        } else {
            // No dependency on dst.
            Assembler::pshufd(this as *mut Assembler, dst, src, 0xEE);
            Assembler::pmovzxwd(this as *mut Assembler, dst, dst);
        }
    }

    pub unsafe fn i64x2_neg(this: *mut Self, dst: XMMRegister, mut src: XMMRegister, mut scratch: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpxor(this as *mut Assembler, scratch, scratch, scratch);
            Assembler::vpsubq(this as *mut Assembler, dst, scratch, src);
        } else {
            if dst.base.eq(src.base) {
                Assembler::movaps(this as *mut Assembler, scratch, src);
                swap_ref::<XMMRegister>(&raw mut src, &raw mut scratch);
            }
            Assembler::pxor(this as *mut Assembler, dst, dst);
            Assembler::psubq(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn i64x2_abs_pre_avx10(
        this: *mut Self,
        mut dst: XMMRegister,
        src: XMMRegister,
        mut scratch: XMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            let tmp = *if dst.base.eq(src.base) { &raw mut scratch } else { &raw mut dst };
            Assembler::vpxor(this as *mut Assembler, tmp, tmp, tmp);
            Assembler::vpsubq(this as *mut Assembler, tmp, tmp, src);
            Assembler::vblendvpd(this as *mut Assembler, dst, src, tmp, src);
        } else {
            Assembler::movshdup(this as *mut Assembler, scratch, src);
            if dst.base.ne(src.base) {
                Assembler::movaps(this as *mut Assembler, dst, src);
            }
            Assembler::psrad_u8(this as *mut Assembler, scratch, 31);
            Assembler::xorps(this as *mut Assembler, dst, scratch);
            Assembler::psubq(this as *mut Assembler, dst, scratch);
        }
    }

    pub unsafe fn i64x2_gt_s(
        this: *mut Self,
        dst: XMMRegister,
        src0: XMMRegister,
        src1: XMMRegister,
        scratch: XMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpcmpgtq(this as *mut Assembler, dst, src0, src1);
        } else if CpuFeatures::is_supported(CpuFeature::SSE4_2) {
            if dst.base.eq(src0.base) {
                Assembler::pcmpgtq(this as *mut Assembler, dst, src1);
            } else if dst.base.eq(src1.base) {
                Assembler::movaps(this as *mut Assembler, scratch, src0);
                Assembler::pcmpgtq(this as *mut Assembler, scratch, src1);
                Assembler::movaps(this as *mut Assembler, dst, scratch);
            } else {
                Assembler::movaps(this as *mut Assembler, dst, src0);
                Assembler::pcmpgtq(this as *mut Assembler, dst, src1);
            }
        } else {
            Assembler::movaps(this as *mut Assembler, dst, src1);
            Assembler::movaps(this as *mut Assembler, scratch, src0);
            Assembler::psubq(this as *mut Assembler, dst, src0);
            Assembler::pcmpeqd(this as *mut Assembler, scratch, src1);
            Assembler::andps(this as *mut Assembler, dst, scratch);
            Assembler::movaps(this as *mut Assembler, scratch, src0);
            Assembler::pcmpgtd(this as *mut Assembler, scratch, src1);
            Assembler::orps(this as *mut Assembler, dst, scratch);
            Assembler::movshdup(this as *mut Assembler, dst, dst);
        }
    }

    pub unsafe fn i64x2_ge_s(
        this: *mut Self,
        dst: XMMRegister,
        src0: XMMRegister,
        src1: XMMRegister,
        scratch: XMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpcmpgtq(this as *mut Assembler, dst, src1, src0);
            Assembler::vpcmpeqd(this as *mut Assembler, scratch, scratch, scratch);
            Assembler::vpxor(this as *mut Assembler, dst, dst, scratch);
        } else if CpuFeatures::is_supported(CpuFeature::SSE4_2) {
            if dst.base.ne(src1.base) {
                Assembler::movaps(this as *mut Assembler, dst, src1);
            }
            Assembler::pcmpgtq(this as *mut Assembler, dst, src0);
            Assembler::pcmpeqd(this as *mut Assembler, scratch, scratch);
            Assembler::xorps(this as *mut Assembler, dst, scratch);
        } else {
            Assembler::movaps(this as *mut Assembler, dst, src0);
            Assembler::movaps(this as *mut Assembler, scratch, src1);
            Assembler::psubq(this as *mut Assembler, dst, src1);
            Assembler::pcmpeqd(this as *mut Assembler, scratch, src0);
            Assembler::andps(this as *mut Assembler, dst, scratch);
            Assembler::movaps(this as *mut Assembler, scratch, src1);
            Assembler::pcmpgtd(this as *mut Assembler, scratch, src0);
            Assembler::orps(this as *mut Assembler, dst, scratch);
            Assembler::movshdup(this as *mut Assembler, dst, dst);
            Assembler::pcmpeqd(this as *mut Assembler, scratch, scratch);
            Assembler::xorps(this as *mut Assembler, dst, scratch);
        }
    }

    pub unsafe fn i64x2_shr_s_pre_avx10(
        this: *mut Self,
        dst: XMMRegister,
        mut src: XMMRegister,
        shift: u8,
        xmm_tmp: XMMRegister,
    ) {
        // Optimization for shift == 63, replicating the sign bit across the vector.
        // This is a common pattern for sign extension.
        if shift == 63 {
            // Broadcast the sign bit (high dword) of each qword to both dwords.
            Self::pshufd(this, dst, src, 0xf5);
            // Arithmetic shift to fill the entire lane with the sign bit.
            Self::psrad(this, dst, 31);
            return;
        }
        // Use logical right shift to emulate arithmetic right shifts:
        // Given:
        // signed >> c
        //   == (signed + 2^63 - 2^63) >> c
        //   == ((signed + 2^63) >> c) - (2^63 >> c)
        //                                ^^^^^^^^^
        //                                 xmm_tmp
        // signed + 2^63 is an unsigned number, so we can use logical right shifts.

        // xmm_tmp = wasm_i64x2_const(0x80000000'00000000).
        Self::pcmpeqd(this, xmm_tmp, xmm_tmp);
        Self::psllq(this, xmm_tmp, 63);
        if !CpuFeatures::is_supported(CpuFeature::AVX) && dst.base.ne(src.base) {
            Assembler::movaps(this as *mut Assembler, dst, src);
            src = dst;
        }
        // Add a bias of 2^63 to convert signed to unsigned.
        // Since only highest bit changes, use pxor instead of paddq.
        Self::pxor_with_args(this, dst, src, xmm_tmp);
        // Logically shift both value and bias.
        Self::psrlq::<u8>(this, dst, shift);
        Self::psrlq::<u8>(this, xmm_tmp, shift);
        // Subtract shifted bias to convert back to signed value.
        Self::psubq(this, dst, xmm_tmp);
    }

    pub unsafe fn i64x2_shr_s_pre_avx10_register(
        this: *mut Self,
        dst: XMMRegister,
        mut src: XMMRegister,
        shift: Register,
        xmm_tmp: XMMRegister,
        xmm_shift: XMMRegister,
        tmp_shift: Register,
    ) {
        // tmp_shift can alias shift since we don't use shift after masking it.

        // See i64x2_shr_s with constant shift for explanation of this algorithm.
        Self::pcmpeqd(this, xmm_tmp, xmm_tmp);
        Self::psllq(this, xmm_tmp, 63);
        // Shift modulo 64.
        Self::move_register(this, tmp_shift, shift);
        Self::and(this, tmp_shift, Immediate::new(0x3F));
        Self::movd::<XMMRegister, Register>(this, xmm_shift, tmp_shift);
        if !CpuFeatures::is_supported(CpuFeature::AVX) && dst.base.ne(src.base) {
            Assembler::movaps(this as *mut Assembler, dst, src);
            src = dst;
        }
        Self::pxor_with_args(this, dst, src, xmm_tmp);
        Self::psrlq::<XMMRegister>(this, dst, xmm_shift);
        Self::psrlq::<XMMRegister>(this, xmm_tmp, xmm_shift);
        Self::psubq(this, dst, xmm_tmp);
    }

    pub unsafe fn i64x2_mul_pre_avx10(
        this: *mut Self,
        dst: XMMRegister,
        lhs: XMMRegister,
        rhs: XMMRegister,
        tmp1: XMMRegister,
        tmp2: XMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            // 1. Multiply high dword of each qword of left with right.
            Assembler::vpsrlq_u8(this as *mut Assembler, tmp1, lhs, 32);
            Assembler::vpmuludq(this as *mut Assembler, tmp1, tmp1, rhs);
            // 2. Multiply high dword of each qword of right with left.
            Assembler::vpsrlq_u8(this as *mut Assembler, tmp2, rhs, 32);
            Assembler::vpmuludq(this as *mut Assembler, tmp2, tmp2, lhs);
            // 3. Add 1 and 2, then shift left by 32 (this is the high dword of result).
            Assembler::vpaddq(this as *mut Assembler, tmp2, tmp2, tmp1);
            Assembler::vpsllq_u8(this as *mut Assembler, tmp2, tmp2, 32);
            // 4. Multiply low dwords (this is the low dword of result).
            Assembler::vpmuludq(this as *mut Assembler, dst, lhs, rhs);
            // 5. Add 3 and 4.
            Assembler::vpaddq(this as *mut Assembler, dst, dst, tmp2);
        } else {
            // Same algorithm as AVX version, but with moves to not overwrite inputs.
            Assembler::movaps(this as *mut Assembler, tmp1, lhs);
            Assembler::movaps(this as *mut Assembler, tmp2, rhs);
            Assembler::psrlq_u8(this as *mut Assembler, tmp1, 32);
            Assembler::pmuludq(this as *mut Assembler, tmp1, rhs);
            Assembler::psrlq_u8(this as *mut Assembler, tmp2, 32);
            Assembler::pmuludq(this as *mut Assembler, tmp2, lhs);
            Assembler::paddq(this as *mut Assembler, tmp2, tmp1);
            Assembler::psllq_u8(this as *mut Assembler, tmp2, 32);
            if dst.base.eq(rhs.base) {
                // pmuludq is commutative
                Assembler::pmuludq(this as *mut Assembler, dst, lhs);
            } else {
                if dst.base.ne(lhs.base) {
                    Assembler::movaps(this as *mut Assembler, dst, lhs);
                }
                Assembler::pmuludq(this as *mut Assembler, dst, rhs);
            }
            Assembler::paddq(this as *mut Assembler, dst, tmp2);
        }
    }

    /// 1. Unpack src0, src1 into even-number elements of scratch.
    /// 2. Unpack src1, src0 into even-number elements of dst.
    /// 3. Multiply 1. with 2.
    /// For non-AVX, use non-destructive pshufd instead of punpckldq/punpckhdq.
    pub unsafe fn i64x2_ext_mul(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        scratch: XMMRegister,
        low: bool,
        is_signed: bool,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            if low {
                Assembler::vpunpckldq(this as *mut Assembler, scratch, src1, src1);
                Assembler::vpunpckldq(this as *mut Assembler, dst, src2, src2);
            } else {
                Assembler::vpunpckhdq(this as *mut Assembler, scratch, src1, src1);
                Assembler::vpunpckhdq(this as *mut Assembler, dst, src2, src2);
            }
            if is_signed {
                Assembler::vpmuldq(this as *mut Assembler, dst, scratch, dst);
            } else {
                Assembler::vpmuludq(this as *mut Assembler, dst, scratch, dst);
            }
        } else {
            let mask = if low { 0x50i32 } else { 0xFAi32 } as u8;
            Assembler::pshufd(this as *mut Assembler, scratch, src1, mask);
            Assembler::pshufd(this as *mut Assembler, dst, src2, mask);
            if is_signed {
                Assembler::pmuldq(this as *mut Assembler, dst, scratch);
            } else {
                Assembler::pmuludq(this as *mut Assembler, dst, scratch);
            }
        }
    }

    pub unsafe fn i64x2_s_convert_i32x4_high(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpunpckhqdq(this as *mut Assembler, dst, src, src);
            Assembler::vpmovsxdq(this as *mut Assembler, dst, dst);
        } else {
            if dst.base.eq(src.base) {
                Assembler::movhlps(this as *mut Assembler, dst, src);
            } else {
                Assembler::pshufd(this as *mut Assembler, dst, src, 0xEE);
            }
            Assembler::pmovsxdq(this as *mut Assembler, dst, dst);
        }
    }

    pub unsafe fn i64x2_u_convert_i32x4_high(
        this: *mut Self,
        dst: XMMRegister,
        src: XMMRegister,
        scratch: XMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpxor(this as *mut Assembler, scratch, scratch, scratch);
            Assembler::vpunpckhdq(this as *mut Assembler, dst, src, scratch);
        } else if dst.base.eq(src.base) {
            // xorps can be executed on more ports than pshufd.
            Assembler::xorps(this as *mut Assembler, scratch, scratch);
            Assembler::punpckhdq(this as *mut Assembler, dst, scratch);
        } else {
            // No dependency on dst.
            Assembler::pshufd(this as *mut Assembler, dst, src, 0xEE);
            Assembler::pmovzxdq(this as *mut Assembler, dst, dst);
        }
    }

    pub unsafe fn s128_not_pre_avx10(this: *mut Self, dst: XMMRegister, src: XMMRegister, scratch: XMMRegister) {
        if dst.base.eq(src.base) {
            Self::pcmpeqd(this, scratch, scratch);
            Self::pxor(this, dst, scratch);
        } else {
            Self::pcmpeqd(this, dst, dst);
            Self::pxor(this, dst, src);
        }
    }

    /// Requires dst == mask when AVX is not supported.
    pub unsafe fn s128_select_pre_avx10(
        this: *mut Self,
        dst: XMMRegister,
        mask: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        scratch: XMMRegister,
    ) {
        // v128.select = v128.or(v128.and(v1, c), v128.andnot(v2, c)).
        // pandn(x, y) = !x & y, so we have to flip the mask and input.
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpandn(this as *mut Assembler, scratch, mask, src2);
            Assembler::vpand(this as *mut Assembler, dst, src1, mask);
            Assembler::vpor(this as *mut Assembler, dst, dst, scratch);
        } else {
            // Use float ops as they are 1 byte shorter than int ops.
            Assembler::movaps(this as *mut Assembler, scratch, mask);
            Assembler::andnps(this as *mut Assembler, scratch, src2);
            Assembler::andps(this as *mut Assembler, dst, src1);
            Assembler::orps(this as *mut Assembler, dst, scratch);
        }
    }

    pub unsafe fn s128_load8_splat(this: *mut Self, dst: XMMRegister, src: Operand, scratch: XMMRegister) {
        // The trap handler uses the current pc to creating a landing, so that it can
        // determine if a trap occurred in Wasm code due to a OOB load. Make sure the
        // first instruction in each case below is the one that loads.
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            Assembler::vpbroadcastb_xmm_register::<Operand>(this as *mut Assembler, dst, src);
        } else if CpuFeatures::is_supported(CpuFeature::AVX) {
            // Avoid dependency on previous value of dst.
            Assembler::vpinsrb_operand(this as *mut Assembler, dst, scratch, src, 0);
            Assembler::vpxor(this as *mut Assembler, scratch, scratch, scratch);
            Assembler::vpshufb(this as *mut Assembler, dst, dst, scratch);
        } else {
            Assembler::pinsrb_operand(this as *mut Assembler, dst, src, 0);
            Assembler::xorps(this as *mut Assembler, scratch, scratch);
            Assembler::pshufb(this as *mut Assembler, dst, scratch);
        }
    }

    pub unsafe fn s128_load16_splat(this: *mut Self, dst: XMMRegister, src: Operand, scratch: XMMRegister) {
        // The trap handler uses the current pc to creating a landing, so that it can
        // determine if a trap occurred in Wasm code due to a OOB load. Make sure the
        // first instruction in each case below is the one that loads.
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            Assembler::vpbroadcastw_xmm_register::<Operand>(this as *mut Assembler, dst, src);
        } else if CpuFeatures::is_supported(CpuFeature::AVX) {
            // Avoid dependency on previous value of dst.
            Assembler::vpinsrw_operand(this as *mut Assembler, dst, scratch, src, 0);
            Assembler::vpshuflw(this as *mut Assembler, dst, dst, 0);
            Assembler::vpunpcklqdq(this as *mut Assembler, dst, dst, dst);
        } else {
            Assembler::pinsrw_operand(this as *mut Assembler, dst, src, 0);
            Assembler::pshuflw(this as *mut Assembler, dst, dst, 0);
            Assembler::movlhps(this as *mut Assembler, dst, dst);
        }
    }

    pub unsafe fn s128_load32_splat(this: *mut Self, dst: XMMRegister, src: Operand) {
        // The trap handler uses the current pc to creating a landing, so that it can
        // determine if a trap occurred in Wasm code due to a OOB load. Make sure the
        // first instruction in each case below is the one that loads.
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vbroadcastss_operand(this as *mut Assembler, dst, src);
        } else {
            Assembler::movss_operand(this as *mut Assembler, dst, src);
            Assembler::shufps(this as *mut Assembler, dst, dst, 0);
        }
    }

    pub unsafe fn s128_store64_lane(this: *mut Self, dst: Operand, src: XMMRegister, laneidx: u8) {
        if laneidx == 0 {
            Self::movlps(this, dst, src);
        } else {
            Self::movhps(this, dst, src);
        }
    }

    pub unsafe fn f32x4_qfma(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        src3: XMMRegister,
        tmp: XMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::FMA3) {
            if dst.base.eq(src1.base) {
                Assembler::vfmadd132ps(this as *mut Assembler, dst, src3, src2);
            } else if dst.base.eq(src2.base) {
                Assembler::vfmadd213ps(this as *mut Assembler, dst, src1, src3);
            } else if dst.base.eq(src3.base) {
                Assembler::vfmadd231ps(this as *mut Assembler, dst, src1, src2);
            } else {
                Assembler::vmovups(this as *mut Assembler, dst, src2);
                Assembler::vfmadd213ps(this as *mut Assembler, dst, src1, src3);
            }
        } else if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmulps(this as *mut Assembler, tmp, src1, src2);
            Assembler::vaddps(this as *mut Assembler, dst, tmp, src3);
        } else {
            Assembler::movaps(this as *mut Assembler, tmp, src1);
            Assembler::mulps(this as *mut Assembler, tmp, src2);
            if dst.base.ne(src3.base) {
                Assembler::movaps(this as *mut Assembler, dst, src3);
            }
            Assembler::addps(this as *mut Assembler, dst, tmp);
        }
    }

    pub unsafe fn f32x4_qfms(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        src3: XMMRegister,
        tmp: XMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::FMA3) {
            if dst.base.eq(src1.base) {
                Assembler::vfnmadd132ps(this as *mut Assembler, dst, src3, src2);
            } else if dst.base.eq(src2.base) {
                Assembler::vfnmadd213ps(this as *mut Assembler, dst, src1, src3);
            } else if dst.base.eq(src3.base) {
                Assembler::vfnmadd231ps(this as *mut Assembler, dst, src1, src2);
            } else {
                Assembler::vmovups(this as *mut Assembler, dst, src2);
                Assembler::vfnmadd213ps(this as *mut Assembler, dst, src1, src3);
            }
        } else if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmulps(this as *mut Assembler, tmp, src1, src2);
            Assembler::vsubps(this as *mut Assembler, dst, src3, tmp);
        } else {
            Assembler::movaps(this as *mut Assembler, tmp, src1);
            Assembler::mulps(this as *mut Assembler, tmp, src2);
            if dst.base.ne(src3.base) {
                Assembler::movaps(this as *mut Assembler, dst, src3);
            }
            Assembler::subps(this as *mut Assembler, dst, tmp);
        }
    }

    pub unsafe fn f64x2_qfma(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        src3: XMMRegister,
        tmp: XMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::FMA3) {
            if dst.base.eq(src1.base) {
                Assembler::vfmadd132pd(this as *mut Assembler, dst, src3, src2);
            } else if dst.base.eq(src2.base) {
                Assembler::vfmadd213pd(this as *mut Assembler, dst, src1, src3);
            } else if dst.base.eq(src3.base) {
                Assembler::vfmadd231pd(this as *mut Assembler, dst, src1, src2);
            } else {
                Assembler::vmovups(this as *mut Assembler, dst, src2);
                Assembler::vfmadd213pd(this as *mut Assembler, dst, src1, src3);
            }
        } else if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmulpd(this as *mut Assembler, tmp, src1, src2);
            Assembler::vaddpd(this as *mut Assembler, dst, tmp, src3);
        } else {
            Assembler::movaps(this as *mut Assembler, tmp, src1);
            Assembler::mulpd(this as *mut Assembler, tmp, src2);
            if dst.base.ne(src3.base) {
                Assembler::movaps(this as *mut Assembler, dst, src3);
            }
            Assembler::addpd(this as *mut Assembler, dst, tmp);
        }
    }

    pub unsafe fn f64x2_qfms(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        src3: XMMRegister,
        tmp: XMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::FMA3) {
            if dst.base.eq(src1.base) {
                Assembler::vfnmadd132pd(this as *mut Assembler, dst, src3, src2);
            } else if dst.base.eq(src2.base) {
                Assembler::vfnmadd213pd(this as *mut Assembler, dst, src1, src3);
            } else if dst.base.eq(src3.base) {
                Assembler::vfnmadd231pd(this as *mut Assembler, dst, src1, src2);
            } else {
                Assembler::vmovups(this as *mut Assembler, dst, src2);
                Assembler::vfnmadd213pd(this as *mut Assembler, dst, src1, src3);
            }
        } else if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmulpd(this as *mut Assembler, tmp, src1, src2);
            Assembler::vsubpd(this as *mut Assembler, dst, src3, tmp);
        } else {
            Assembler::movaps(this as *mut Assembler, tmp, src1);
            Assembler::mulpd(this as *mut Assembler, tmp, src2);
            if dst.base.ne(src3.base) {
                Assembler::movaps(this as *mut Assembler, dst, src3);
            }
            Assembler::subpd(this as *mut Assembler, dst, tmp);
        }
    }
}
