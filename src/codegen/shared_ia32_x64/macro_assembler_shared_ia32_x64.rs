// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/shared-ia32-x64/macro-assembler-shared-ia32-x64.cc, src/codegen/shared-ia32-x64/macro-assembler-shared-ia32-x64.h

use std::marker::PhantomData;
use std::ptr;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, optional_2};
use crate::lib::utility::swap_mut;
use crate::lib::variant::{UnionZone, __traits_2, variant_3};
use crate::src::base::strong_alias::CodeObjectRequired;
use crate::src::codegen::assembler::{AssemblerBase, AssemblerBuffer, AssemblerOptions, CpuFeatureScope};
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::x64::assembler_x64::{Assembler, Immediate, Operand, RoundingMode};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::DOUBLE_SIZE;
use crate::src::execution::isolate::Isolate;
use crate::src::utils::allocation::Malloced;
use crate::src::utils::utils::{is_uint32_i32, truncate_to_int3};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!(SharedMacroAssemblerBase, base: MacroAssemblerBase);

impl SharedMacroAssemblerBase {
    #[inline]
    pub unsafe fn construct_zone_zone(
        &self,
        p1: variant_3<__traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>, UnionZone>,
        p2: AssemblerOptions,
        p3: CodeObjectRequired,
        p4: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        MacroAssemblerBase::construct_with_zone_and_zone(self, p1, p2, p3, p4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_MACRO_ASSEMBLER_BASE_VTABLE));
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        p1: Ptr<Isolate>,
        p2: CodeObjectRequired,
        p3: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        MacroAssemblerBase::construct(self, p1, p2, p3);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_MACRO_ASSEMBLER_BASE_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_zone(
        &self,
        p1: Ptr<Isolate>,
        p2: variant_3<__traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>, UnionZone>,
        p3: CodeObjectRequired,
        p4: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        MacroAssemblerBase::construct_with_zone(self, p1, p2, p3, p4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_MACRO_ASSEMBLER_BASE_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_zone_assembler_options(
        &self,
        p1: Ptr<Isolate>,
        p2: variant_3<__traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>, UnionZone>,
        p3: AssemblerOptions,
        p4: CodeObjectRequired,
        p5: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        MacroAssemblerBase::construct_with_zone_and_options(self, p1, p2, p3, p4, p5);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_MACRO_ASSEMBLER_BASE_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_assembler_options(
        &self,
        p1: Ptr<Isolate>,
        p2: Ptr<AssemblerOptions>,
        p3: CodeObjectRequired,
        p4: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        MacroAssemblerBase::construct_with_options(self, p1, p2, p3, p4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_MACRO_ASSEMBLER_BASE_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MacroAssemblerBase::destroy(self); }
}

rt::forward!(SharedMacroAssemblerBase as Construct<variant_3<__traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>, UnionZone>, AssemblerOptions>: construct(&self, p1: variant_3<__traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>, UnionZone>, p2: AssemblerOptions, p3: CodeObjectRequired, p4: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>) = Self::construct_zone_zone);
rt::forward!(SharedMacroAssemblerBase as Construct<Ptr<Isolate>, variant_3<__traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>, UnionZone>>: construct(&self, p1: Ptr<Isolate>, p2: variant_3<__traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>, UnionZone>, p3: CodeObjectRequired, p4: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>) = Self::construct_zone);
rt::forward!(SharedMacroAssemblerBase as Construct<Ptr<Isolate>, Ptr<AssemblerOptions>>: construct(&self, p1: Ptr<Isolate>, p2: Ptr<AssemblerOptions>, p3: CodeObjectRequired, p4: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>) = Self::construct_assembler_options);

/// Helper struct to implement functions that check for AVX support and
/// dispatch to the appropriate AVX/SSE instruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AvxHelper1<Dst, Arg, Args0> {
    pub assm: Ptr<Assembler>,
    pub feature: optional_2<CpuFeature>,
    pub _of: PhantomData<(Dst, Arg, Args0)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AvxHelper<Dst, Arg> {
    pub assm: Ptr<Assembler>,
    pub feature: optional_2<CpuFeature>,
    pub _of: PhantomData<(Dst, Arg)>,
}

impl AvxHelper<XMMRegister, u8> {
    /// Call a method where the AVX version expects the dst argument to be
    /// duplicated.
    /// E.g. Andps(x, y) -> vandps(x, x, y)
    ///                  -> andps(x, y)
    #[inline]
    pub unsafe fn emit_vpslld(&self, dst: XMMRegister, arg: u8) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpslld_u8(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pslld_u8(dst, arg);
        } else {
            self.assm.pslld_u8(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsllq(&self, dst: XMMRegister, arg: u8) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpsllq_u8(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.psllq_u8(dst, arg);
        } else {
            self.assm.psllq_u8(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsrad(&self, dst: XMMRegister, arg: u8) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpsrad_u8(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.psrad_u8(dst, arg);
        } else {
            self.assm.psrad_u8(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsrld(&self, dst: XMMRegister, arg: u8) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpsrld_u8(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.psrld_u8(dst, arg);
        } else {
            self.assm.psrld_u8(dst, arg);
        }
    }
}

impl<Arg: Copy> AvxHelper<XMMRegister, Arg> {
    #[inline]
    pub unsafe fn emit(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpsraw<Arg> + Psraw<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpsraw<Arg>>::vpsraw(&self.assm, dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Psraw<Arg>>::psraw(&self.assm, dst, arg);
        } else {
            <Assembler as Psraw<Arg>>::psraw(&self.assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsrlq(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpsrlq<Arg> + Psrlq<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpsrlq<Arg>>::vpsrlq(&self.assm, dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Psrlq<Arg>>::psrlq(&self.assm, dst, arg);
        } else {
            <Assembler as Psrlq<Arg>>::psrlq(&self.assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsrlw(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpsrlw<Arg> + Psrlw<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpsrlw<Arg>>::vpsrlw(&self.assm, dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Psrlw<Arg>>::psrlw(&self.assm, dst, arg);
        } else {
            <Assembler as Psrlw<Arg>>::psrlw(&self.assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vaddsd(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vaddsd<Arg> + Addsd<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vaddsd<Arg>>::vaddsd(&self.assm, dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Addsd<Arg>>::addsd(&self.assm, dst, arg);
        } else {
            <Assembler as Addsd<Arg>>::addsd(&self.assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vaddss(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vaddss<Arg> + Addss<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vaddss<Arg>>::vaddss(&self.assm, dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Addss<Arg>>::addss(&self.assm, dst, arg);
        } else {
            <Assembler as Addss<Arg>>::addss(&self.assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vsqrtsd(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vsqrtsd<Arg> + Sqrtsd<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vsqrtsd<Arg>>::vsqrtsd(&self.assm, dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Sqrtsd<Arg>>::sqrtsd(&self.assm, dst, arg);
        } else {
            <Assembler as Sqrtsd<Arg>>::sqrtsd(&self.assm, dst, arg);
        }
    }

    /// Call a method where the AVX version expects no duplicated dst argument.
    /// E.g. Movddup(x, y) -> vmovddup(x, y)
    ///                    -> movddup(x, y)
    #[inline]
    pub unsafe fn emit_dst_vcvtps2pd(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vcvtps2pd<Arg> + Cvtps2pd<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vcvtps2pd<Arg>>::vcvtps2pd(&self.assm, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Cvtps2pd<Arg>>::cvtps2pd(&self.assm, dst, arg);
        } else {
            <Assembler as Cvtps2pd<Arg>>::cvtps2pd(&self.assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vmovddup(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vmovddup<Arg> + Movddup<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vmovddup<Arg>>::vmovddup(&self.assm, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Movddup<Arg>>::movddup(&self.assm, dst, arg);
        } else {
            <Assembler as Movddup<Arg>>::movddup(&self.assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vmovdqa(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vmovdqa<Arg> + Movaps<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vmovdqa<Arg>>::vmovdqa(&self.assm, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Movaps<Arg>>::movaps(&self.assm, dst, arg);
        } else {
            <Assembler as Movaps<Arg>>::movaps(&self.assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpmovsxbw(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpmovsxbw<Arg> + Pmovsxbw<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpmovsxbw<Arg>>::vpmovsxbw(&self.assm, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Pmovsxbw<Arg>>::pmovsxbw(&self.assm, dst, arg);
        } else {
            <Assembler as Pmovsxbw<Arg>>::pmovsxbw(&self.assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpmovsxdq(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpmovsxdq<Arg> + Pmovsxdq<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpmovsxdq<Arg>>::vpmovsxdq(&self.assm, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Pmovsxdq<Arg>>::pmovsxdq(&self.assm, dst, arg);
        } else {
            <Assembler as Pmovsxdq<Arg>>::pmovsxdq(&self.assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpmovsxwd(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpmovsxwd<Arg> + Pmovsxwd<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpmovsxwd<Arg>>::vpmovsxwd(&self.assm, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Pmovsxwd<Arg>>::pmovsxwd(&self.assm, dst, arg);
        } else {
            <Assembler as Pmovsxwd<Arg>>::pmovsxwd(&self.assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpmovzxbw(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpmovzxbw<Arg> + Pmovzxbw<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpmovzxbw<Arg>>::vpmovzxbw(&self.assm, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Pmovzxbw<Arg>>::pmovzxbw(&self.assm, dst, arg);
        } else {
            <Assembler as Pmovzxbw<Arg>>::pmovzxbw(&self.assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpmovzxdq(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpmovzxdq<Arg> + Pmovzxdq<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpmovzxdq<Arg>>::vpmovzxdq(&self.assm, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Pmovzxdq<Arg>>::pmovzxdq(&self.assm, dst, arg);
        } else {
            <Assembler as Pmovzxdq<Arg>>::pmovzxdq(&self.assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpmovzxwd(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpmovzxwd<Arg> + Pmovzxwd<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpmovzxwd<Arg>>::vpmovzxwd(&self.assm, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Pmovzxwd<Arg>>::pmovzxwd(&self.assm, dst, arg);
        } else {
            <Assembler as Pmovzxwd<Arg>>::pmovzxwd(&self.assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vucomisd(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vucomisd<Arg> + Ucomisd<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vucomisd<Arg>>::vucomisd(&self.assm, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Ucomisd<Arg>>::ucomisd(&self.assm, dst, arg);
        } else {
            <Assembler as Ucomisd<Arg>>::ucomisd(&self.assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vucomiss(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vucomiss<Arg> + Ucomiss<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vucomiss<Arg>>::vucomiss(&self.assm, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Ucomiss<Arg>>::ucomiss(&self.assm, dst, arg);
        } else {
            <Assembler as Ucomiss<Arg>>::ucomiss(&self.assm, dst, arg);
        }
    }
}

impl<Arg: Copy> AvxHelper1<XMMRegister, Arg, u8> {
    #[inline]
    pub unsafe fn emit(&self, dst: XMMRegister, arg: Arg, args: u8)
    where
        Assembler: Vinsertps<Arg> + Insertps<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vinsertps<Arg>>::vinsertps(&self.assm, dst, dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Insertps<Arg>>::insertps(&self.assm, dst, arg, args);
        } else {
            <Assembler as Insertps<Arg>>::insertps(&self.assm, dst, arg, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vpblendw(&self, dst: XMMRegister, arg: Arg, args: u8)
    where
        Assembler: Vpblendw<Arg> + Pblendw<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpblendw<Arg>>::vpblendw(&self.assm, dst, dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Pblendw<Arg>>::pblendw(&self.assm, dst, arg, args);
        } else {
            <Assembler as Pblendw<Arg>>::pblendw(&self.assm, dst, arg, args);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpshufhw(&self, dst: XMMRegister, arg: Arg, args: u8)
    where
        Assembler: Vpshufhw<Arg> + Pshufhw<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpshufhw<Arg>>::vpshufhw(&self.assm, dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Pshufhw<Arg>>::pshufhw(&self.assm, dst, arg, args);
        } else {
            <Assembler as Pshufhw<Arg>>::pshufhw(&self.assm, dst, arg, args);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpshuflw(&self, dst: XMMRegister, arg: Arg, args: u8)
    where
        Assembler: Vpshuflw<Arg> + Pshuflw<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpshuflw<Arg>>::vpshuflw(&self.assm, dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Pshuflw<Arg>>::pshuflw(&self.assm, dst, arg, args);
        } else {
            <Assembler as Pshuflw<Arg>>::pshuflw(&self.assm, dst, arg, args);
        }
    }
}

impl<Arg: Copy> AvxHelper1<XMMRegister, Arg, RoundingMode> {
    #[inline]
    pub unsafe fn emit(&self, dst: XMMRegister, arg: Arg, args: RoundingMode)
    where
        Assembler: Vroundsd<Arg> + Roundsd<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vroundsd<Arg>>::vroundsd(&self.assm, dst, dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Roundsd<Arg>>::roundsd(&self.assm, dst, arg, args);
        } else {
            <Assembler as Roundsd<Arg>>::roundsd(&self.assm, dst, arg, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vroundss(&self, dst: XMMRegister, arg: Arg, args: RoundingMode)
    where
        Assembler: Vroundss<Arg> + Roundss<Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vroundss<Arg>>::vroundss(&self.assm, dst, dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Roundss<Arg>>::roundss(&self.assm, dst, arg, args);
        } else {
            <Assembler as Roundss<Arg>>::roundss(&self.assm, dst, arg, args);
        }
    }
}

impl AvxHelper<XMMRegister, Operand> {
    #[inline]
    pub unsafe fn emit_vsubpd(&self, dst: XMMRegister, arg: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vsubpd_operand(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.subpd_operand(dst, arg);
        } else {
            self.assm.subpd_operand(dst, arg);
        }
    }
}

impl AvxHelper1<XMMRegister, XMMRegister, u8> {
    #[inline]
    pub unsafe fn emit_vpalignr(&self, dst: XMMRegister, arg: XMMRegister, args: u8) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpalignr(dst, dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.palignr_xmm_register(dst, arg, args);
        } else {
            self.assm.palignr_xmm_register(dst, arg, args);
        }
    }

    /// Call a method in the AVX form (one more operand), but if unsupported will
    /// check that dst == first src.
    /// E.g. Andps(x, y, z) -> vandps(x, y, z)
    ///                     -> andps(x, z) and check that x == y
    #[inline]
    pub unsafe fn emit_xmm_register_vpsrld(&self, dst: XMMRegister, arg: XMMRegister, args: u8) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpsrld_u8(dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK_EQ(dst, arg);
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.psrld_u8(dst, args);
        } else {
            // DCHECK_EQ(dst, arg);
            self.assm.psrld_u8(dst, args);
        }
    }
}

impl AvxHelper<XMMRegister, XMMRegister> {
    #[inline]
    pub unsafe fn emit_vaddps(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vaddps(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.addps(dst, arg);
        } else {
            self.assm.addps(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vandpd(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vandpd(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.andpd(dst, arg);
        } else {
            self.assm.andpd(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vandps(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vandps(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.andps(dst, arg);
        } else {
            self.assm.andps(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vcmpleps(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vcmpleps(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.cmpleps(dst, arg);
        } else {
            self.assm.cmpleps(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vdivsd(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vdivsd(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.divsd(dst, arg);
        } else {
            self.assm.divsd(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vdivss(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vdivss(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.divss(dst, arg);
        } else {
            self.assm.divss(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovhlps(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vmovhlps(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.movhlps(dst, arg);
        } else {
            self.assm.movhlps(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovsd(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vmovsd_xmm_register(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.movsd_xmm_register(dst, arg);
        } else {
            self.assm.movsd_xmm_register(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovss(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vmovss_xmm_register(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.movss(dst, arg);
        } else {
            self.assm.movss(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmulsd(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vmulsd(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.mulsd(dst, arg);
        } else {
            self.assm.mulsd(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vorps(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vorps(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.orps(dst, arg);
        } else {
            self.assm.orps(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpacksswb(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpacksswb(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.packsswb(dst, arg);
        } else {
            self.assm.packsswb(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpackusdw(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpackusdw(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.packusdw(dst, arg);
        } else {
            self.assm.packusdw(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpackuswb(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpackuswb(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.packuswb(dst, arg);
        } else {
            self.assm.packuswb(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpaddd(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpaddd(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.paddd(dst, arg);
        } else {
            self.assm.paddd(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpand(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpand(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.andps(dst, arg);
        } else {
            self.assm.andps(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpcmpeqb(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpcmpeqb(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pcmpeqb(dst, arg);
        } else {
            self.assm.pcmpeqb(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpcmpeqd(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpcmpeqd(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pcmpeqd(dst, arg);
        } else {
            self.assm.pcmpeqd(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpcmpeqq(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpcmpeqq(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pcmpeqq(dst, arg);
        } else {
            self.assm.pcmpeqq(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpcmpeqw(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpcmpeqw(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pcmpeqw(dst, arg);
        } else {
            self.assm.pcmpeqw(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpcmpgtb(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpcmpgtb(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pcmpgtb(dst, arg);
        } else {
            self.assm.pcmpgtb(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmaddwd(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpmaddwd(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pmaddwd(dst, arg);
        } else {
            self.assm.pmaddwd(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmaxsd(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpmaxsd(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pmaxsd(dst, arg);
        } else {
            self.assm.pmaxsd(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmaxub(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpmaxub(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pmaxub(dst, arg);
        } else {
            self.assm.pmaxub(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmaxud(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpmaxud(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pmaxud(dst, arg);
        } else {
            self.assm.pmaxud(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmaxuw(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpmaxuw(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pmaxuw(dst, arg);
        } else {
            self.assm.pmaxuw(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpminsb(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpminsb(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pminsb(dst, arg);
        } else {
            self.assm.pminsb(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpminsd(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpminsd(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pminsd(dst, arg);
        } else {
            self.assm.pminsd(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpminsw(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpminsw(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pminsw(dst, arg);
        } else {
            self.assm.pminsw(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpminub(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpminub(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pminub(dst, arg);
        } else {
            self.assm.pminub(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpminud(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpminud(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pminud(dst, arg);
        } else {
            self.assm.pminud(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpminuw(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpminuw(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pminuw(dst, arg);
        } else {
            self.assm.pminuw(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmullw(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpmullw(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pmullw(dst, arg);
        } else {
            self.assm.pmullw(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpor(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpor(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.orps(dst, arg);
        } else {
            self.assm.orps(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsignb(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpsignb(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.psignb(dst, arg);
        } else {
            self.assm.psignb(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsignd(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpsignd(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.psignd(dst, arg);
        } else {
            self.assm.psignd(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsignw(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpsignw(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.psignw(dst, arg);
        } else {
            self.assm.psignw(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsubb(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpsubb(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.psubb(dst, arg);
        } else {
            self.assm.psubb(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsubd(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpsubd(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.psubd(dst, arg);
        } else {
            self.assm.psubd(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsubq(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpsubq(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.psubq(dst, arg);
        } else {
            self.assm.psubq(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsubw(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpsubw(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.psubw(dst, arg);
        } else {
            self.assm.psubw(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpunpckhbw(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpunpckhbw(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.punpckhbw(dst, arg);
        } else {
            self.assm.punpckhbw(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpunpcklbw(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpunpcklbw(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.punpcklbw(dst, arg);
        } else {
            self.assm.punpcklbw(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpunpcklqdq(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpunpcklqdq(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.punpcklqdq(dst, arg);
        } else {
            self.assm.punpcklqdq(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpxor(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpxor(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.xorps(dst, arg);
        } else {
            self.assm.xorps(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vsqrtss(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vsqrtss(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.sqrtss(dst, arg);
        } else {
            self.assm.sqrtss(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vsubsd(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vsubsd(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.subsd(dst, arg);
        } else {
            self.assm.subsd(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vxorpd(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vxorpd(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.xorpd(dst, arg);
        } else {
            self.assm.xorpd(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vxorps(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vxorps(dst, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.xorps(dst, arg);
        } else {
            self.assm.xorps(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vcvtdq2pd(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vcvtdq2pd(dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.cvtdq2pd(dst, arg);
        } else {
            self.assm.cvtdq2pd(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vcvtdq2ps(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vcvtdq2ps(dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.cvtdq2ps(dst, arg);
        } else {
            self.assm.cvtdq2ps(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vcvtpd2ps(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vcvtpd2ps(dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.cvtpd2ps(dst, arg);
        } else {
            self.assm.cvtpd2ps(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vcvttpd2dq(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vcvttpd2dq(dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.cvttpd2dq(dst, arg);
        } else {
            self.assm.cvttpd2dq(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vcvttps2dq(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vcvttps2dq(dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.cvttps2dq_xmm_register(dst, arg);
        } else {
            self.assm.cvttps2dq_xmm_register(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vmovapd(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vmovapd(dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.movaps(dst, arg);
        } else {
            self.assm.movaps(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vmovaps(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vmovaps(dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.movaps(dst, arg);
        } else {
            self.assm.movaps(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vmovshdup(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vmovshdup(dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.movshdup(dst, arg);
        } else {
            self.assm.movshdup(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpabsb(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpabsb(dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pabsb(dst, arg);
        } else {
            self.assm.pabsb(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpabsd(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpabsd(dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pabsd(dst, arg);
        } else {
            self.assm.pabsd(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpabsw(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpabsw(dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pabsw(dst, arg);
        } else {
            self.assm.pabsw(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpmovzxbd(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpmovzxbd(dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pmovzxbd(dst, arg);
        } else {
            self.assm.pmovzxbd(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vptest(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vptest(dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.ptest(dst, arg);
        } else {
            self.assm.ptest(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vsqrtpd(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vsqrtpd(dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.sqrtpd(dst, arg);
        } else {
            self.assm.sqrtpd(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vsqrtps(&self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vsqrtps(dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.sqrtps(dst, arg);
        } else {
            self.assm.sqrtps(dst, arg);
        }
    }
}

impl<Args0: Copy> AvxHelper1<XMMRegister, XMMRegister, Args0> {
    #[inline]
    pub unsafe fn emit_xmm_register(&self, dst: XMMRegister, arg: XMMRegister, args: Args0)
    where
        Assembler: Vpsllw<Args0> + Psllw<Args0>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpsllw<Args0>>::vpsllw(&self.assm, dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK_EQ(dst, arg);
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Psllw<Args0>>::psllw(&self.assm, dst, args);
        } else {
            // DCHECK_EQ(dst, arg);
            <Assembler as Psllw<Args0>>::psllw(&self.assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vpsrlw(&self, dst: XMMRegister, arg: XMMRegister, args: Args0)
    where
        Assembler: Vpsrlw<Args0> + Psrlw<Args0>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpsrlw<Args0>>::vpsrlw(&self.assm, dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK_EQ(dst, arg);
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Psrlw<Args0>>::psrlw(&self.assm, dst, args);
        } else {
            // DCHECK_EQ(dst, arg);
            <Assembler as Psrlw<Args0>>::psrlw(&self.assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vandps(&self, dst: XMMRegister, arg: XMMRegister, args: Args0)
    where
        Assembler: Vandps<Args0> + Andps<Args0>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vandps<Args0>>::vandps(&self.assm, dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK_EQ(dst, arg);
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Andps<Args0>>::andps(&self.assm, dst, args);
        } else {
            // DCHECK_EQ(dst, arg);
            <Assembler as Andps<Args0>>::andps(&self.assm, dst, args);
        }
    }
}

impl AvxHelper1<XMMRegister, XMMRegister, Operand> {
    #[inline]
    pub unsafe fn emit_xmm_register_vpmaddwd(&self, dst: XMMRegister, arg: XMMRegister, args: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpmaddwd_operand(dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK_EQ(dst, arg);
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pmaddwd_operand(dst, args);
        } else {
            // DCHECK_EQ(dst, arg);
            self.assm.pmaddwd_operand(dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vunpcklps(&self, dst: XMMRegister, arg: XMMRegister, args: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vunpcklps_operand(dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK_EQ(dst, arg);
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.unpcklps_operand(dst, args);
        } else {
            // DCHECK_EQ(dst, arg);
            self.assm.unpcklps_operand(dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vxorps(&self, dst: XMMRegister, arg: XMMRegister, args: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vxorps_operand(dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK_EQ(dst, arg);
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.xorps_operand(dst, args);
        } else {
            // DCHECK_EQ(dst, arg);
            self.assm.xorps_operand(dst, args);
        }
    }
}

impl AvxHelper1<XMMRegister, XMMRegister, XMMRegister> {
    #[inline]
    pub unsafe fn emit_xmm_register_vandnps(&self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vandnps(dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK_EQ(dst, arg);
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.andnps(dst, args);
        } else {
            // DCHECK_EQ(dst, arg);
            self.assm.andnps(dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vcmpunordps(&self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vcmpunordps(dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK_EQ(dst, arg);
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.cmpunordps(dst, args);
        } else {
            // DCHECK_EQ(dst, arg);
            self.assm.cmpunordps(dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vorps(&self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vorps(dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK_EQ(dst, arg);
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.orps(dst, args);
        } else {
            // DCHECK_EQ(dst, arg);
            self.assm.orps(dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vpand(&self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpand(dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK_EQ(dst, arg);
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.andps(dst, args);
        } else {
            // DCHECK_EQ(dst, arg);
            self.assm.andps(dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vpcmpeqb(&self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpcmpeqb(dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK_EQ(dst, arg);
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pcmpeqb(dst, args);
        } else {
            // DCHECK_EQ(dst, arg);
            self.assm.pcmpeqb(dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vpcmpeqd(&self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpcmpeqd(dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK_EQ(dst, arg);
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pcmpeqd(dst, args);
        } else {
            // DCHECK_EQ(dst, arg);
            self.assm.pcmpeqd(dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vpcmpeqw(&self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpcmpeqw(dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK_EQ(dst, arg);
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pcmpeqw(dst, args);
        } else {
            // DCHECK_EQ(dst, arg);
            self.assm.pcmpeqw(dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vpmulhrsw(&self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpmulhrsw(dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK_EQ(dst, arg);
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pmulhrsw(dst, args);
        } else {
            // DCHECK_EQ(dst, arg);
            self.assm.pmulhrsw(dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vpxor(&self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpxor(dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK_EQ(dst, arg);
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.xorps(dst, args);
        } else {
            // DCHECK_EQ(dst, arg);
            self.assm.xorps(dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vsubps(&self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vsubps(dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK_EQ(dst, arg);
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.subps(dst, args);
        } else {
            // DCHECK_EQ(dst, arg);
            self.assm.subps(dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_xmm_register_vsubsd(&self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vsubsd(dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK_EQ(dst, arg);
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.subsd(dst, args);
        } else {
            // DCHECK_EQ(dst, arg);
            self.assm.subsd(dst, args);
        }
    }
}

impl AvxHelper1<Operand, XMMRegister, u8> {
    #[inline]
    pub unsafe fn emit_dst_vextractps(&self, dst: Operand, arg: XMMRegister, args: u8) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vextractps(dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.extractps(dst, arg, args);
        } else {
            self.assm.extractps(dst, arg, args);
        }
    }
}

impl<Dst: Copy> AvxHelper1<Dst, XMMRegister, u8> {
    #[inline]
    pub unsafe fn emit_dst(&self, dst: Dst, arg: XMMRegister, args: u8)
    where
        Assembler: Vpextrb<Dst> + Pextrb<Dst>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpextrb<Dst>>::vpextrb(&self.assm, dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Pextrb<Dst>>::pextrb(&self.assm, dst, arg, args);
        } else {
            <Assembler as Pextrb<Dst>>::pextrb(&self.assm, dst, arg, args);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpextrw(&self, dst: Dst, arg: XMMRegister, args: u8)
    where
        Assembler: Vpextrw<Dst> + Pextrw<Dst>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpextrw<Dst>>::vpextrw(&self.assm, dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Pextrw<Dst>>::pextrw(&self.assm, dst, arg, args);
        } else {
            <Assembler as Pextrw<Dst>>::pextrw(&self.assm, dst, arg, args);
        }
    }
}

impl<Dst: Copy, Arg: Copy> AvxHelper<Dst, Arg> {
    #[inline]
    pub unsafe fn emit_dst(&self, dst: Dst, arg: Arg)
    where
        Assembler: Vmovdqu<Dst, Arg> + Movups<Dst, Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vmovdqu<Dst, Arg>>::vmovdqu(&self.assm, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Movups<Dst, Arg>>::movups(&self.assm, dst, arg);
        } else {
            <Assembler as Movups<Dst, Arg>>::movups(&self.assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vmovsd(&self, dst: Dst, arg: Arg)
    where
        Assembler: Vmovsd<Dst, Arg> + Movsd<Dst, Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vmovsd<Dst, Arg>>::vmovsd(&self.assm, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Movsd<Dst, Arg>>::movsd(&self.assm, dst, arg);
        } else {
            <Assembler as Movsd<Dst, Arg>>::movsd(&self.assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vmovss(&self, dst: Dst, arg: Arg)
    where
        Assembler: Vmovss<Dst, Arg> + Movss<Dst, Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vmovss<Dst, Arg>>::vmovss(&self.assm, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Movss<Dst, Arg>>::movss(&self.assm, dst, arg);
        } else {
            <Assembler as Movss<Dst, Arg>>::movss(&self.assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vmovups(&self, dst: Dst, arg: Arg)
    where
        Assembler: Vmovups<Dst, Arg> + Movups<Dst, Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vmovups<Dst, Arg>>::vmovups(&self.assm, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Movups<Dst, Arg>>::movups(&self.assm, dst, arg);
        } else {
            <Assembler as Movups<Dst, Arg>>::movups(&self.assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vmovd(&self, dst: Dst, arg: Arg)
    where
        Assembler: Vmovd<Dst, Arg> + Movd<Dst, Arg>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vmovd<Dst, Arg>>::vmovd(&self.assm, dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            <Assembler as Movd<Dst, Arg>>::movd(&self.assm, dst, arg);
        } else {
            <Assembler as Movd<Dst, Arg>>::movd(&self.assm, dst, arg);
        }
    }
}

impl AvxHelper<Operand, XMMRegister> {
    #[inline]
    pub unsafe fn emit_dst_vmovhps(&self, dst: Operand, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vmovhps(dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.movhps_operand(dst, arg);
        } else {
            self.assm.movhps_operand(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vmovlps(&self, dst: Operand, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vmovlps(dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.movlps_operand(dst, arg);
        } else {
            self.assm.movlps_operand(dst, arg);
        }
    }
}

impl AvxHelper<Register, XMMRegister> {
    #[inline]
    pub unsafe fn emit_dst_vmovmskpd(&self, dst: Register, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vmovmskpd(dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.movmskpd(dst, arg);
        } else {
            self.assm.movmskpd(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vmovmskps(&self, dst: Register, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vmovmskps(dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.movmskps(dst, arg);
        } else {
            self.assm.movmskps(dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vpmovmskb(&self, dst: Register, arg: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vpmovmskb(dst, arg);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.pmovmskb(dst, arg);
        } else {
            self.assm.pmovmskb(dst, arg);
        }
    }
}

impl AvxHelper1<XMMRegister, XMMRegister, RoundingMode> {
    #[inline]
    pub unsafe fn emit_dst(&self, dst: XMMRegister, arg: XMMRegister, args: RoundingMode) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vroundpd(dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.roundpd(dst, arg, args);
        } else {
            self.assm.roundpd(dst, arg, args);
        }
    }

    #[inline]
    pub unsafe fn emit_dst_vroundps(&self, dst: XMMRegister, arg: XMMRegister, args: RoundingMode) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.assm.vroundps(dst, arg, args);
        } else if self.feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(self.assm.cast(), *self.feature.deref_mut());
            self.assm.roundps(dst, arg, args);
        } else {
            self.assm.roundps(dst, arg, args);
        }
    }
}

impl SharedMacroAssemblerBase {
    #[inline]
    pub unsafe fn pinsrb_operand(
        &self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        imm8: u8,
        load_pc_offset: Ptr<u32>,
    ) {
        self.pinsr_helper_operand(
            self.p().cast(),
            rt::MemberFn::new(Assembler::vpinsrb_plain_operand as unsafe fn(*mut Assembler, u8, u8, Operand, u8)),
            rt::MemberFn::new(Assembler::pinsrb_plain_operand as unsafe fn(*mut Assembler, u8, Operand, u8)),
            dst,
            src1,
            src2,
            imm8,
            load_pc_offset,
            optional_2::from_value(CpuFeature::SSE4_1),
        );
    }

    #[inline]
    pub unsafe fn pinsrb_register(
        &self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Register,
        imm8: u8,
        load_pc_offset: Ptr<u32>,
    ) {
        self.pinsr_helper_register(
            self.p().cast(),
            rt::MemberFn::new(Assembler::vpinsrb_plain as unsafe fn(*mut Assembler, u8, u8, u8, u8)),
            rt::MemberFn::new(Assembler::pinsrb_plain as unsafe fn(*mut Assembler, u8, u8, u8)),
            dst,
            src1,
            src2,
            imm8,
            load_pc_offset,
            optional_2::from_value(CpuFeature::SSE4_1),
        );
    }

    #[inline]
    pub unsafe fn pinsrw_operand(
        &self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        imm8: u8,
        load_pc_offset: Ptr<u32>,
    ) {
        self.pinsr_helper_operand(
            self.p().cast(),
            rt::MemberFn::new(Assembler::vpinsrw_plain_operand as unsafe fn(*mut Assembler, u8, u8, Operand, u8)),
            rt::MemberFn::new(Assembler::pinsrw_plain_operand as unsafe fn(*mut Assembler, u8, Operand, u8)),
            dst,
            src1,
            src2,
            imm8,
            load_pc_offset,
            optional_2::from_nullopt_t(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn pinsrw_register(
        &self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Register,
        imm8: u8,
        load_pc_offset: Ptr<u32>,
    ) {
        self.pinsr_helper_register(
            self.p().cast(),
            rt::MemberFn::new(Assembler::vpinsrw_plain as unsafe fn(*mut Assembler, u8, u8, u8, u8)),
            rt::MemberFn::new(Assembler::pinsrw_plain as unsafe fn(*mut Assembler, u8, u8, u8)),
            dst,
            src1,
            src2,
            imm8,
            load_pc_offset,
            optional_2::from_nullopt_t(NULLOPT),
        );
    }

    /// Supports both SSE and AVX. Move src1 to dst if they are not equal on SSE.
    #[inline]
    pub unsafe fn pshufb_with_mask<Op: Copy>(&self, dst: XMMRegister, src: XMMRegister, mask: Op)
    where
        Assembler: Vpshufb<Op> + Pshufb<Op>,
    {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            <Assembler as Vpshufb<Op>>::vpshufb(self, dst, src, mask);
        } else {
            // Make sure these are different so that we won't overwrite mask.
            // DCHECK_NE(mask, dst);
            if dst.ne(src.base) {
                Assembler::movaps(self, dst, src);
            }
            <Assembler as Pshufb<Op>>::pshufb(self, dst, mask);
        }
    }

    #[inline]
    pub unsafe fn addsd<Arg: Copy>(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vaddsd<Arg> + Addsd<Arg>,
    {
        Ptr::to(&mut AvxHelper::<XMMRegister, Arg> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vaddsd(dst, arg);
    }

    #[inline]
    pub unsafe fn addss<Arg: Copy>(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vaddss<Arg> + Addss<Arg>,
    {
        Ptr::to(&mut AvxHelper::<XMMRegister, Arg> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vaddss(dst, arg);
    }

    #[inline]
    pub unsafe fn andps_with_args<Args0: Copy>(&self, dst: XMMRegister, arg: XMMRegister, args: Args0)
    where
        Assembler: Vandps<Args0> + Andps<Args0>,
    {
        Ptr::to(&mut AvxHelper1::<XMMRegister, XMMRegister, Args0> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_xmm_register_vandps(dst, arg, args);
    }

    #[inline]
    pub unsafe fn cvtps2pd<Arg: Copy>(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vcvtps2pd<Arg> + Cvtps2pd<Arg>,
    {
        Ptr::to(&mut AvxHelper::<XMMRegister, Arg> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst_vcvtps2pd(dst, arg);
    }

    #[inline]
    pub unsafe fn movd<Dst: Copy, Arg: Copy>(&self, dst: Dst, arg: Arg)
    where
        Assembler: Vmovd<Dst, Arg> + Movd<Dst, Arg>,
    {
        Ptr::to(&mut AvxHelper::<Dst, Arg> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst_vmovd(dst, arg);
    }

    #[inline]
    pub unsafe fn movsd<Dst: Copy, Arg: Copy>(&self, dst: Dst, arg: Arg)
    where
        Assembler: Vmovsd<Dst, Arg> + Movsd<Dst, Arg>,
    {
        Ptr::to(&mut AvxHelper::<Dst, Arg> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst_vmovsd(dst, arg);
    }

    #[inline]
    pub unsafe fn movss<Dst: Copy, Arg: Copy>(&self, dst: Dst, arg: Arg)
    where
        Assembler: Vmovss<Dst, Arg> + Movss<Dst, Arg>,
    {
        Ptr::to(&mut AvxHelper::<Dst, Arg> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst_vmovss(dst, arg);
    }

    #[inline]
    pub unsafe fn movups<Dst: Copy, Arg: Copy>(&self, dst: Dst, arg: Arg)
    where
        Assembler: Vmovups<Dst, Arg> + Movups<Dst, Arg>,
    {
        Ptr::to(&mut AvxHelper::<Dst, Arg> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst_vmovups(dst, arg);
    }

    #[inline]
    pub unsafe fn pshufhw<Arg: Copy>(&self, dst: XMMRegister, arg: Arg, args: u8)
    where
        Assembler: Vpshufhw<Arg> + Pshufhw<Arg>,
    {
        Ptr::to(&mut AvxHelper1::<XMMRegister, Arg, u8> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst_vpshufhw(dst, arg, args);
    }

    #[inline]
    pub unsafe fn pshuflw<Arg: Copy>(&self, dst: XMMRegister, arg: Arg, args: u8)
    where
        Assembler: Vpshuflw<Arg> + Pshuflw<Arg>,
    {
        Ptr::to(&mut AvxHelper1::<XMMRegister, Arg, u8> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst_vpshuflw(dst, arg, args);
    }

    #[inline]
    pub unsafe fn psllw<Args0: Copy>(&self, dst: XMMRegister, arg: XMMRegister, args: Args0)
    where
        Assembler: Vpsllw<Args0> + Psllw<Args0>,
    {
        Ptr::to(&mut AvxHelper1::<XMMRegister, XMMRegister, Args0> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_xmm_register(dst, arg, args);
    }

    #[inline]
    pub unsafe fn psraw<Arg: Copy>(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpsraw<Arg> + Psraw<Arg>,
    {
        Ptr::to(&mut AvxHelper::<XMMRegister, Arg> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit(dst, arg);
    }

    #[inline]
    pub unsafe fn psrlq<Arg: Copy>(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpsrlq<Arg> + Psrlq<Arg>,
    {
        Ptr::to(&mut AvxHelper::<XMMRegister, Arg> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpsrlq(dst, arg);
    }

    #[inline]
    pub unsafe fn psrlw<Arg: Copy>(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpsrlw<Arg> + Psrlw<Arg>,
    {
        Ptr::to(&mut AvxHelper::<XMMRegister, Arg> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpsrlw(dst, arg);
    }

    #[inline]
    pub unsafe fn psrlw_xmm_register<Args0: Copy>(&self, dst: XMMRegister, arg: XMMRegister, args: Args0)
    where
        Assembler: Vpsrlw<Args0> + Psrlw<Args0>,
    {
        Ptr::to(&mut AvxHelper1::<XMMRegister, XMMRegister, Args0> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_xmm_register_vpsrlw(dst, arg, args);
    }

    #[inline]
    pub unsafe fn sqrtsd<Arg: Copy>(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vsqrtsd<Arg> + Sqrtsd<Arg>,
    {
        Ptr::to(&mut AvxHelper::<XMMRegister, Arg> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vsqrtsd(dst, arg);
    }

    #[inline]
    pub unsafe fn ucomisd<Arg: Copy>(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vucomisd<Arg> + Ucomisd<Arg>,
    {
        Ptr::to(&mut AvxHelper::<XMMRegister, Arg> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst_vucomisd(dst, arg);
    }

    #[inline]
    pub unsafe fn ucomiss<Arg: Copy>(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vucomiss<Arg> + Ucomiss<Arg>,
    {
        Ptr::to(&mut AvxHelper::<XMMRegister, Arg> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst_vucomiss(dst, arg);
    }

    #[inline]
    pub unsafe fn movdqa<Arg: Copy>(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vmovdqa<Arg> + Movaps<Arg>,
    {
        Ptr::to(&mut AvxHelper::<XMMRegister, Arg> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst_vmovdqa(dst, arg);
    }

    #[inline]
    pub unsafe fn movdqu<Dst: Copy, Arg: Copy>(&self, dst: Dst, arg: Arg)
    where
        Assembler: Vmovdqu<Dst, Arg> + Movups<Dst, Arg>,
    {
        Ptr::to(&mut AvxHelper::<Dst, Arg> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst(dst, arg);
    }

    #[inline]
    pub unsafe fn movddup<Arg: Copy>(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vmovddup<Arg> + Movddup<Arg>,
    {
        Ptr::to(&mut AvxHelper::<XMMRegister, Arg> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE3),
            _of: PhantomData,
        })
        .emit_dst_vmovddup(dst, arg);
    }

    #[inline]
    pub unsafe fn insertps<Arg: Copy>(&self, dst: XMMRegister, arg: Arg, args: u8)
    where
        Assembler: Vinsertps<Arg> + Insertps<Arg>,
    {
        Ptr::to(&mut AvxHelper1::<XMMRegister, Arg, u8> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit(dst, arg, args);
    }

    #[inline]
    pub unsafe fn pblendw<Arg: Copy>(&self, dst: XMMRegister, arg: Arg, args: u8)
    where
        Assembler: Vpblendw<Arg> + Pblendw<Arg>,
    {
        Ptr::to(&mut AvxHelper1::<XMMRegister, Arg, u8> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit_vpblendw(dst, arg, args);
    }

    #[inline]
    pub unsafe fn pextrb<Dst: Copy>(&self, dst: Dst, arg: XMMRegister, args: u8)
    where
        Assembler: Vpextrb<Dst> + Pextrb<Dst>,
    {
        Ptr::to(&mut AvxHelper1::<Dst, XMMRegister, u8> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit_dst(dst, arg, args);
    }

    #[inline]
    pub unsafe fn pextrw<Dst: Copy>(&self, dst: Dst, arg: XMMRegister, args: u8)
    where
        Assembler: Vpextrw<Dst> + Pextrw<Dst>,
    {
        Ptr::to(&mut AvxHelper1::<Dst, XMMRegister, u8> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit_dst_vpextrw(dst, arg, args);
    }

    #[inline]
    pub unsafe fn pmovsxbw<Arg: Copy>(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpmovsxbw<Arg> + Pmovsxbw<Arg>,
    {
        Ptr::to(&mut AvxHelper::<XMMRegister, Arg> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit_dst_vpmovsxbw(dst, arg);
    }

    #[inline]
    pub unsafe fn pmovsxdq<Arg: Copy>(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpmovsxdq<Arg> + Pmovsxdq<Arg>,
    {
        Ptr::to(&mut AvxHelper::<XMMRegister, Arg> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit_dst_vpmovsxdq(dst, arg);
    }

    #[inline]
    pub unsafe fn pmovsxwd<Arg: Copy>(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpmovsxwd<Arg> + Pmovsxwd<Arg>,
    {
        Ptr::to(&mut AvxHelper::<XMMRegister, Arg> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit_dst_vpmovsxwd(dst, arg);
    }

    #[inline]
    pub unsafe fn pmovzxbw<Arg: Copy>(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpmovzxbw<Arg> + Pmovzxbw<Arg>,
    {
        Ptr::to(&mut AvxHelper::<XMMRegister, Arg> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit_dst_vpmovzxbw(dst, arg);
    }

    #[inline]
    pub unsafe fn pmovzxdq<Arg: Copy>(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpmovzxdq<Arg> + Pmovzxdq<Arg>,
    {
        Ptr::to(&mut AvxHelper::<XMMRegister, Arg> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit_dst_vpmovzxdq(dst, arg);
    }

    #[inline]
    pub unsafe fn pmovzxwd<Arg: Copy>(&self, dst: XMMRegister, arg: Arg)
    where
        Assembler: Vpmovzxwd<Arg> + Pmovzxwd<Arg>,
    {
        Ptr::to(&mut AvxHelper::<XMMRegister, Arg> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit_dst_vpmovzxwd(dst, arg);
    }

    #[inline]
    pub unsafe fn roundsd<Arg: Copy>(&self, dst: XMMRegister, arg: Arg, args: RoundingMode)
    where
        Assembler: Vroundsd<Arg> + Roundsd<Arg>,
    {
        Ptr::to(&mut AvxHelper1::<XMMRegister, Arg, RoundingMode> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit(dst, arg, args);
    }

    #[inline]
    pub unsafe fn roundss<Arg: Copy>(&self, dst: XMMRegister, arg: Arg, args: RoundingMode)
    where
        Assembler: Vroundss<Arg> + Roundss<Arg>,
    {
        Ptr::to(&mut AvxHelper1::<XMMRegister, Arg, RoundingMode> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit_vroundss(dst, arg, args);
    }

    pub unsafe fn i8x16_splat_pre_avx2<Op: Copy>(&self, dst: XMMRegister, src: Op, scratch: XMMRegister)
    where
        Assembler: Vmovd<XMMRegister, Op> + Movd<XMMRegister, Op>,
    {
        // DCHECK(!CpuFeatures::is_supported(AVX2));
        self.movd(dst, src);
        self.xorps(scratch, scratch);
        self.pshufb(dst, scratch);
    }

    pub unsafe fn i16x8_splat_pre_avx2<Op: Copy>(&self, dst: XMMRegister, src: Op)
    where
        Assembler: Vmovd<XMMRegister, Op> + Movd<XMMRegister, Op>,
    {
        // DCHECK(!CpuFeatures::is_supported(AVX2));
        self.movd(dst, src);
        self.pshuflw(dst, dst, 0);
        self.punpcklqdq(dst, dst);
    }

    #[inline]
    pub unsafe fn pshufb(&self, dst: XMMRegister, mask: XMMRegister) { self.pshufb_with_mask(dst, dst, mask); }

    #[inline]
    pub unsafe fn addps(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vaddps(dst, arg);
    }

    #[inline]
    pub unsafe fn andnps(&self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        Ptr::to(&mut AvxHelper1::<XMMRegister, XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_xmm_register_vandnps(dst, arg, args);
    }

    #[inline]
    pub unsafe fn andpd(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vandpd(dst, arg);
    }

    pub unsafe fn andps_plain(p0: *mut Self, p1: u8, p2: u8, p3: Operand) {
        (*p0).andps_with_args(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    #[inline]
    pub unsafe fn andps(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vandps(dst, arg);
    }

    #[inline]
    pub unsafe fn cmpleps(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vcmpleps(dst, arg);
    }

    #[inline]
    pub unsafe fn cmpunordps(&self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        Ptr::to(&mut AvxHelper1::<XMMRegister, XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_xmm_register_vcmpunordps(dst, arg, args);
    }

    #[inline]
    pub unsafe fn cvtdq2pd(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst_vcvtdq2pd(dst, arg);
    }

    #[inline]
    pub unsafe fn cvtdq2ps(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst_vcvtdq2ps(dst, arg);
    }

    #[inline]
    pub unsafe fn cvtpd2ps(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst_vcvtpd2ps(dst, arg);
    }

    #[inline]
    pub unsafe fn cvttpd2dq(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst_vcvttpd2dq(dst, arg);
    }

    #[inline]
    pub unsafe fn cvttps2dq(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst_vcvttps2dq(dst, arg);
    }

    #[inline]
    pub unsafe fn divsd(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vdivsd(dst, arg);
    }

    #[inline]
    pub unsafe fn divss(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vdivss(dst, arg);
    }

    #[inline]
    pub unsafe fn movaps(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst_vmovaps(dst, arg);
    }

    #[inline]
    pub unsafe fn movhlps(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vmovhlps(dst, arg);
    }

    #[inline]
    pub unsafe fn movhps(&self, dst: Operand, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<Operand, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst_vmovhps(dst, arg);
    }

    #[inline]
    pub unsafe fn movlps(&self, dst: Operand, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<Operand, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst_vmovlps(dst, arg);
    }

    #[inline]
    pub unsafe fn movmskpd(&self, dst: Register, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<Register, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst_vmovmskpd(dst, arg);
    }

    #[inline]
    pub unsafe fn movmskps(&self, dst: Register, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<Register, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst_vmovmskps(dst, arg);
    }

    #[inline]
    pub unsafe fn movsd_xmm_register(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vmovsd(dst, arg);
    }

    #[inline]
    pub unsafe fn movss_xmm_register(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vmovss(dst, arg);
    }

    #[inline]
    pub unsafe fn mulsd(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vmulsd(dst, arg);
    }

    #[inline]
    pub unsafe fn orps_with_args(&self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        Ptr::to(&mut AvxHelper1::<XMMRegister, XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_xmm_register_vorps(dst, arg, args);
    }

    #[inline]
    pub unsafe fn orps(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vorps(dst, arg);
    }

    #[inline]
    pub unsafe fn packsswb(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpacksswb(dst, arg);
    }

    #[inline]
    pub unsafe fn packuswb(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpackuswb(dst, arg);
    }

    #[inline]
    pub unsafe fn paddd(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpaddd(dst, arg);
    }

    #[inline]
    pub unsafe fn pcmpgtb(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpcmpgtb(dst, arg);
    }

    #[inline]
    pub unsafe fn pcmpeqb_with_args(&self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        Ptr::to(&mut AvxHelper1::<XMMRegister, XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_xmm_register_vpcmpeqb(dst, arg, args);
    }

    #[inline]
    pub unsafe fn pcmpeqb(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpcmpeqb(dst, arg);
    }

    #[inline]
    pub unsafe fn pcmpeqd_with_args(&self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        Ptr::to(&mut AvxHelper1::<XMMRegister, XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_xmm_register_vpcmpeqd(dst, arg, args);
    }

    #[inline]
    pub unsafe fn pcmpeqd(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpcmpeqd(dst, arg);
    }

    #[inline]
    pub unsafe fn pcmpeqw_with_args(&self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        Ptr::to(&mut AvxHelper1::<XMMRegister, XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_xmm_register_vpcmpeqw(dst, arg, args);
    }

    #[inline]
    pub unsafe fn pcmpeqw(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpcmpeqw(dst, arg);
    }

    #[inline]
    pub unsafe fn pmaddwd_with_args(&self, dst: XMMRegister, arg: XMMRegister, args: Operand) {
        Ptr::to(&mut AvxHelper1::<XMMRegister, XMMRegister, Operand> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_xmm_register_vpmaddwd(dst, arg, args);
    }

    #[inline]
    pub unsafe fn pmaddwd(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpmaddwd(dst, arg);
    }

    #[inline]
    pub unsafe fn pmaxub(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpmaxub(dst, arg);
    }

    #[inline]
    pub unsafe fn pminsw(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpminsw(dst, arg);
    }

    #[inline]
    pub unsafe fn pminub(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpminub(dst, arg);
    }

    #[inline]
    pub unsafe fn pmovmskb(&self, dst: Register, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<Register, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst_vpmovmskb(dst, arg);
    }

    #[inline]
    pub unsafe fn pmullw(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpmullw(dst, arg);
    }

    #[inline]
    pub unsafe fn pslld(&self, dst: XMMRegister, arg: u8) {
        Ptr::to(&mut AvxHelper::<XMMRegister, u8> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpslld(dst, arg);
    }

    #[inline]
    pub unsafe fn psllq(&self, dst: XMMRegister, arg: u8) {
        Ptr::to(&mut AvxHelper::<XMMRegister, u8> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpsllq(dst, arg);
    }

    #[inline]
    pub unsafe fn psrad(&self, dst: XMMRegister, arg: u8) {
        Ptr::to(&mut AvxHelper::<XMMRegister, u8> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpsrad(dst, arg);
    }

    #[inline]
    pub unsafe fn psrld(&self, dst: XMMRegister, arg: u8) {
        Ptr::to(&mut AvxHelper::<XMMRegister, u8> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpsrld(dst, arg);
    }

    #[inline]
    pub unsafe fn psrld_xmm_register(&self, dst: XMMRegister, arg: XMMRegister, args: u8) {
        Ptr::to(&mut AvxHelper1::<XMMRegister, XMMRegister, u8> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_xmm_register_vpsrld(dst, arg, args);
    }

    #[inline]
    pub unsafe fn psubb(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpsubb(dst, arg);
    }

    #[inline]
    pub unsafe fn psubd(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpsubd(dst, arg);
    }

    #[inline]
    pub unsafe fn psubq(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpsubq(dst, arg);
    }

    #[inline]
    pub unsafe fn psubw(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpsubw(dst, arg);
    }

    #[inline]
    pub unsafe fn punpckhbw(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpunpckhbw(dst, arg);
    }

    #[inline]
    pub unsafe fn punpcklbw(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpunpcklbw(dst, arg);
    }

    #[inline]
    pub unsafe fn punpcklqdq(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpunpcklqdq(dst, arg);
    }

    #[inline]
    pub unsafe fn sqrtpd(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst_vsqrtpd(dst, arg);
    }

    #[inline]
    pub unsafe fn sqrtps(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst_vsqrtps(dst, arg);
    }

    #[inline]
    pub unsafe fn sqrtss(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vsqrtss(dst, arg);
    }

    #[inline]
    pub unsafe fn subpd(&self, dst: XMMRegister, arg: Operand) {
        Ptr::to(&mut AvxHelper::<XMMRegister, Operand> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vsubpd(dst, arg);
    }

    #[inline]
    pub unsafe fn subps(&self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        Ptr::to(&mut AvxHelper1::<XMMRegister, XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_xmm_register_vsubps(dst, arg, args);
    }

    #[inline]
    pub unsafe fn subsd_with_args(&self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        Ptr::to(&mut AvxHelper1::<XMMRegister, XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_xmm_register_vsubsd(dst, arg, args);
    }

    #[inline]
    pub unsafe fn subsd(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vsubsd(dst, arg);
    }

    #[inline]
    pub unsafe fn unpcklps(&self, dst: XMMRegister, arg: XMMRegister, args: Operand) {
        Ptr::to(&mut AvxHelper1::<XMMRegister, XMMRegister, Operand> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_xmm_register_vunpcklps(dst, arg, args);
    }

    #[inline]
    pub unsafe fn xorpd(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vxorpd(dst, arg);
    }

    #[inline]
    pub unsafe fn xorps_with_args(&self, dst: XMMRegister, arg: XMMRegister, args: Operand) {
        Ptr::to(&mut AvxHelper1::<XMMRegister, XMMRegister, Operand> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_xmm_register_vxorps(dst, arg, args);
    }

    pub unsafe fn xorps_plain(p0: *mut Self, p1: u8, p2: u8, p3: Operand) {
        (*p0).xorps_with_args(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    #[inline]
    pub unsafe fn xorps(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vxorps(dst, arg);
    }

    /// Many AVX processors have separate integer/floating-point domains, so use
    /// vmovaps if AVX is supported. On SSE, movaps is 1 byte shorter than movdqa,
    /// and has the same behavior. Most SSE processors also don't have the same
    /// delay moving between integer and floating-point domains.
    #[inline]
    pub unsafe fn movapd(&self, dst: XMMRegister, arg: XMMRegister) {
        // Many AVX processors have separate integer/floating-point domains, so use
        // vmovaps if AVX is supported. On SSE, movaps is 1 byte shorter than movdqa,
        // and has the same behavior. Most SSE processors also don't have the same
        // delay moving between integer and floating-point domains.
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_dst_vmovapd(dst, arg);
    }

    #[inline]
    pub unsafe fn pand_with_args(&self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        Ptr::to(&mut AvxHelper1::<XMMRegister, XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_xmm_register_vpand(dst, arg, args);
    }

    #[inline]
    pub unsafe fn pand(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpand(dst, arg);
    }

    #[inline]
    pub unsafe fn por(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpor(dst, arg);
    }

    #[inline]
    pub unsafe fn pxor_with_args(&self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        Ptr::to(&mut AvxHelper1::<XMMRegister, XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_xmm_register_vpxor(dst, arg, args);
    }

    #[inline]
    pub unsafe fn pxor(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::<CpuFeature>::from_nullopt_t(NULLOPT),
            _of: PhantomData,
        })
        .emit_vpxor(dst, arg);
    }

    #[inline]
    pub unsafe fn movshdup(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE3),
            _of: PhantomData,
        })
        .emit_dst_vmovshdup(dst, arg);
    }

    #[inline]
    pub unsafe fn pabsb(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSSE3),
            _of: PhantomData,
        })
        .emit_dst_vpabsb(dst, arg);
    }

    #[inline]
    pub unsafe fn pabsd(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSSE3),
            _of: PhantomData,
        })
        .emit_dst_vpabsd(dst, arg);
    }

    #[inline]
    pub unsafe fn pabsw(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSSE3),
            _of: PhantomData,
        })
        .emit_dst_vpabsw(dst, arg);
    }

    #[inline]
    pub unsafe fn palignr(&self, dst: XMMRegister, arg: XMMRegister, args: u8) {
        Ptr::to(&mut AvxHelper1::<XMMRegister, XMMRegister, u8> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSSE3),
            _of: PhantomData,
        })
        .emit_vpalignr(dst, arg, args);
    }

    #[inline]
    pub unsafe fn pmulhrsw(&self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        Ptr::to(&mut AvxHelper1::<XMMRegister, XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSSE3),
            _of: PhantomData,
        })
        .emit_xmm_register_vpmulhrsw(dst, arg, args);
    }

    #[inline]
    pub unsafe fn psignb(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSSE3),
            _of: PhantomData,
        })
        .emit_vpsignb(dst, arg);
    }

    #[inline]
    pub unsafe fn psignd(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSSE3),
            _of: PhantomData,
        })
        .emit_vpsignd(dst, arg);
    }

    #[inline]
    pub unsafe fn psignw(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSSE3),
            _of: PhantomData,
        })
        .emit_vpsignw(dst, arg);
    }

    #[inline]
    pub unsafe fn extractps(&self, dst: Operand, arg: XMMRegister, args: u8) {
        Ptr::to(&mut AvxHelper1::<Operand, XMMRegister, u8> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit_dst_vextractps(dst, arg, args);
    }

    #[inline]
    pub unsafe fn packusdw(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit_vpackusdw(dst, arg);
    }

    #[inline]
    pub unsafe fn pcmpeqq(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit_vpcmpeqq(dst, arg);
    }

    #[inline]
    pub unsafe fn pmaxsd(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit_vpmaxsd(dst, arg);
    }

    #[inline]
    pub unsafe fn pmaxud(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit_vpmaxud(dst, arg);
    }

    #[inline]
    pub unsafe fn pmaxuw(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit_vpmaxuw(dst, arg);
    }

    #[inline]
    pub unsafe fn pminsb(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit_vpminsb(dst, arg);
    }

    #[inline]
    pub unsafe fn pminsd(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit_vpminsd(dst, arg);
    }

    #[inline]
    pub unsafe fn pminud(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit_vpminud(dst, arg);
    }

    #[inline]
    pub unsafe fn pminuw(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit_vpminuw(dst, arg);
    }

    #[inline]
    pub unsafe fn pmovzxbd(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit_dst_vpmovzxbd(dst, arg);
    }

    #[inline]
    pub unsafe fn ptest(&self, dst: XMMRegister, arg: XMMRegister) {
        Ptr::to(&mut AvxHelper::<XMMRegister, XMMRegister> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit_dst_vptest(dst, arg);
    }

    #[inline]
    pub unsafe fn roundpd(&self, dst: XMMRegister, arg: XMMRegister, args: RoundingMode) {
        Ptr::to(&mut AvxHelper1::<XMMRegister, XMMRegister, RoundingMode> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit_dst(dst, arg, args);
    }

    #[inline]
    pub unsafe fn roundps(&self, dst: XMMRegister, arg: XMMRegister, args: RoundingMode) {
        Ptr::to(&mut AvxHelper1::<XMMRegister, XMMRegister, RoundingMode> {
            assm: self.p().cast(),
            feature: optional_2::from_value(CpuFeature::SSE4_1),
            _of: PhantomData,
        })
        .emit_dst_vroundps(dst, arg, args);
    }

    #[inline]
    pub unsafe fn pinsr_helper_operand(
        &self,
        assm: Ptr<Assembler>,
        avx: rt::MemberFn,
        noavx: rt::MemberFn,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        imm8: u8,
        load_pc_offset: Ptr<u32>,
        feature: optional_2<CpuFeature>,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            if !load_pc_offset.is_null() {
                *load_pc_offset.m() = assm.pc_offset() as u32;
            }
            avx.get::<unsafe fn(*mut Assembler, u8, u8, Operand, u8), _>(assm)(
                avx.adjust(assm).raw(),
                rt::same_bytes(dst),
                rt::same_bytes(src1),
                src2,
                imm8,
            );
            return;
        }
        if dst.ne(src1.base) {
            assm.movaps(dst, src1);
        }
        if !load_pc_offset.is_null() {
            *load_pc_offset.m() = assm.pc_offset() as u32;
        }
        if feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(assm.cast(), *feature.deref_mut());
            noavx.get::<unsafe fn(*mut Assembler, u8, Operand, u8), _>(assm)(
                noavx.adjust(assm).raw(),
                rt::same_bytes(dst),
                src2,
                imm8,
            );
        } else {
            noavx.get::<unsafe fn(*mut Assembler, u8, Operand, u8), _>(assm)(
                noavx.adjust(assm).raw(),
                rt::same_bytes(dst),
                src2,
                imm8,
            );
        }
    }

    #[inline]
    pub unsafe fn pinsr_helper_register(
        &self,
        assm: Ptr<Assembler>,
        avx: rt::MemberFn,
        noavx: rt::MemberFn,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Register,
        imm8: u8,
        load_pc_offset: Ptr<u32>,
        feature: optional_2<CpuFeature>,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            if !load_pc_offset.is_null() {
                *load_pc_offset.m() = assm.pc_offset() as u32;
            }
            avx.get::<unsafe fn(*mut Assembler, u8, u8, u8, u8), _>(assm)(
                avx.adjust(assm).raw(),
                rt::same_bytes(dst),
                rt::same_bytes(src1),
                rt::same_bytes(src2),
                imm8,
            );
            return;
        }
        if dst.ne(src1.base) {
            assm.movaps(dst, src1);
        }
        if !load_pc_offset.is_null() {
            *load_pc_offset.m() = assm.pc_offset() as u32;
        }
        if feature.has_value() {
            // DCHECK(CpuFeatures::is_supported(*feature));
            CpuFeatureScope::new(assm.cast(), *feature.deref_mut());
            noavx.get::<unsafe fn(*mut Assembler, u8, u8, u8), _>(assm)(
                noavx.adjust(assm).raw(),
                rt::same_bytes(dst),
                rt::same_bytes(src2),
                imm8,
            );
        } else {
            noavx.get::<unsafe fn(*mut Assembler, u8, u8, u8), _>(assm)(
                noavx.adjust(assm).raw(),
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
        type_info: ptr::null(),
        slots: SharedMacroAssemblerBaseVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            aborted_code_generation: |p0| unsafe { Ptr::new(p0 as *mut AssemblerBase).aborted_code_generation() },
            patch_in_heap_number_request: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Assembler).patch_in_heap_number_request(p1, rt::same_bytes(p2))
            },
            load_from_constants_table: |p0, p1, p2| rt::pure_virtual(),
            load_root_register_offset: |p0, p1, p2| rt::pure_virtual(),
            load_root_relative: |p0, p1, p2| rt::pure_virtual(),
            store_root_relative: |p0, p1, p2| rt::pure_virtual(),
            load_root: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub trait Pshufb<T>: Sized {
    unsafe fn pshufb(&self, dst: XMMRegister, src: T);
}

pub trait Vpshufb<T>: Sized {
    unsafe fn vpshufb(&self, dst: XMMRegister, src1: XMMRegister, src2: T);
}

pub trait Pblendw<T>: Sized {
    unsafe fn pblendw(&self, dst: XMMRegister, src: T, mask: u8);
}

pub trait Insertps<T>: Sized {
    unsafe fn insertps(&self, dst: XMMRegister, src: T, imm8: u8);
}

pub trait Roundss<T>: Sized {
    unsafe fn roundss(&self, dst: XMMRegister, src: T, mode: RoundingMode);
}

pub trait Roundsd<T>: Sized {
    unsafe fn roundsd(&self, dst: XMMRegister, src: T, mode: RoundingMode);
}

pub trait Addss<T>: Sized {
    unsafe fn addss(&self, dst: XMMRegister, src: T);
}

pub trait Psraw<T>: Sized {
    unsafe fn psraw(&self, dst: XMMRegister, src: T);
}

pub trait Psrlq<T>: Sized {
    unsafe fn psrlq(&self, dst: XMMRegister, src: T);
}

pub trait Psrlw<T>: Sized {
    unsafe fn psrlw(&self, reg: XMMRegister, imm8: T);
}

pub trait Addsd<T>: Sized {
    unsafe fn addsd(&self, dst: XMMRegister, src: T);
}

pub trait Sqrtsd<T>: Sized {
    unsafe fn sqrtsd(&self, dst: XMMRegister, src: T);
}

pub trait Vpsraw<T>: Sized {
    unsafe fn vpsraw(&self, dst: XMMRegister, src: XMMRegister, imm8: T);
}

pub trait Vpsrlq<T>: Sized {
    unsafe fn vpsrlq(&self, dst: XMMRegister, src: XMMRegister, imm8: T);
}

pub trait Vpsrlw<T>: Sized {
    unsafe fn vpsrlw(&self, dst: XMMRegister, src1: XMMRegister, src2: T);
}

pub trait Vaddss<T>: Sized {
    unsafe fn vaddss(&self, dst: XMMRegister, src1: XMMRegister, src2: T);
}

pub trait Vaddsd<T>: Sized {
    unsafe fn vaddsd(&self, dst: XMMRegister, src1: XMMRegister, src2: T);
}

pub trait Vsqrtsd<T>: Sized {
    unsafe fn vsqrtsd(&self, dst: XMMRegister, src1: XMMRegister, src2: T);
}

pub trait Vroundss<T>: Sized {
    unsafe fn vroundss(&self, dst: XMMRegister, src1: XMMRegister, src2: T, mode: RoundingMode);
}

pub trait Vroundsd<T>: Sized {
    unsafe fn vroundsd(&self, dst: XMMRegister, src1: XMMRegister, src2: T, mode: RoundingMode);
}

pub trait Vinsertps<T>: Sized {
    unsafe fn vinsertps(&self, dst: XMMRegister, src1: XMMRegister, src2: T, imm8: u8);
}

pub trait Vpblendw<T>: Sized {
    unsafe fn vpblendw(&self, dst: XMMRegister, src1: XMMRegister, src2: T, mask: u8);
}

pub trait Andps<T>: Sized {
    unsafe fn andps(&self, dst: XMMRegister, src: T);
}

pub trait Psllw<T>: Sized {
    unsafe fn psllw(&self, dst: XMMRegister, src: T);
}

pub trait Vpsllw<T>: Sized {
    unsafe fn vpsllw(&self, dst: XMMRegister, src: XMMRegister, imm8: T);
}

pub trait Vandps<T>: Sized {
    unsafe fn vandps(&self, dst: XMMRegister, src1: XMMRegister, src2: T);
}

pub trait Movd<T, U>: Sized {
    unsafe fn movd(&self, dst: T, src: U);
}

pub trait Movsd<T, U>: Sized {
    unsafe fn movsd(&self, dst: T, src: U);
}

pub trait Movaps<T>: Sized {
    unsafe fn movaps(&self, dst: XMMRegister, src: T);
}

pub trait Ucomiss<T>: Sized {
    unsafe fn ucomiss(&self, dst: XMMRegister, src: T);
}

pub trait Movss<T, U>: Sized {
    unsafe fn movss(&self, dst: T, src: U);
}

pub trait Vmovddup<T>: Sized {
    unsafe fn vmovddup(&self, dst: XMMRegister, src: T);
}

pub trait Vmovd<T, U>: Sized {
    unsafe fn vmovd(&self, dst: T, src: U);
}

pub trait Vmovdqa<T>: Sized {
    unsafe fn vmovdqa(&self, dst: XMMRegister, src: T);
}

pub trait Vmovdqu<T, U>: Sized {
    unsafe fn vmovdqu(&self, dst: T, src: U);
}

pub trait Vucomiss<T>: Sized {
    unsafe fn vucomiss(&self, dst: XMMRegister, src: T);
}

pub trait Movups<T, U>: Sized {
    unsafe fn movups(&self, dst: T, src: U);
}

pub trait Movddup<T>: Sized {
    unsafe fn movddup(&self, dst: XMMRegister, src: T);
}

pub trait Pshufhw<T>: Sized {
    unsafe fn pshufhw(&self, dst: XMMRegister, src: T, shuffle: u8);
}

pub trait Pshuflw<T>: Sized {
    unsafe fn pshuflw(&self, dst: XMMRegister, src: T, shuffle: u8);
}

pub trait Cvtps2pd<T>: Sized {
    unsafe fn cvtps2pd(&self, dst: XMMRegister, src: T);
}

pub trait Ucomisd<T>: Sized {
    unsafe fn ucomisd(&self, dst: XMMRegister, src: T);
}

pub trait Vucomisd<T>: Sized {
    unsafe fn vucomisd(&self, dst: XMMRegister, src: T);
}

pub trait Pmovsxbw<T>: Sized {
    unsafe fn pmovsxbw(&self, dst: XMMRegister, src: T);
}

pub trait Pmovsxdq<T>: Sized {
    unsafe fn pmovsxdq(&self, dst: XMMRegister, src: T);
}

pub trait Pmovsxwd<T>: Sized {
    unsafe fn pmovsxwd(&self, dst: XMMRegister, src: T);
}

pub trait Pmovzxbw<T>: Sized {
    unsafe fn pmovzxbw(&self, dst: XMMRegister, src: T);
}

pub trait Pmovzxdq<T>: Sized {
    unsafe fn pmovzxdq(&self, dst: XMMRegister, src: T);
}

pub trait Pmovzxwd<T>: Sized {
    unsafe fn pmovzxwd(&self, dst: XMMRegister, src: T);
}

pub trait Pextrb<T>: Sized {
    unsafe fn pextrb(&self, dst: T, src: XMMRegister, imm8: u8);
}

pub trait Pextrw<T>: Sized {
    unsafe fn pextrw(&self, dst: T, src: XMMRegister, imm8: u8);
}

pub trait Vpmovsxbw<T>: Sized {
    unsafe fn vpmovsxbw(&self, dst: XMMRegister, src: T);
}

pub trait Vpmovsxdq<T>: Sized {
    unsafe fn vpmovsxdq(&self, dst: XMMRegister, src: T);
}

pub trait Vpmovsxwd<T>: Sized {
    unsafe fn vpmovsxwd(&self, dst: XMMRegister, src: T);
}

pub trait Vpmovzxbw<T>: Sized {
    unsafe fn vpmovzxbw(&self, dst: XMMRegister, src: T);
}

pub trait Vpmovzxdq<T>: Sized {
    unsafe fn vpmovzxdq(&self, dst: XMMRegister, src: T);
}

pub trait Vpmovzxwd<T>: Sized {
    unsafe fn vpmovzxwd(&self, dst: XMMRegister, src: T);
}

pub trait Vpextrb<T>: Sized {
    unsafe fn vpextrb(&self, dst: T, src: XMMRegister, imm8: u8);
}

pub trait Vpextrw<T>: Sized {
    unsafe fn vpextrw(&self, dst: T, src: XMMRegister, imm8: u8);
}

pub trait Vmovsd<T, U>: Sized {
    unsafe fn vmovsd(&self, dst: T, src: U);
}

pub trait Vcvtps2pd<T>: Sized {
    unsafe fn vcvtps2pd(&self, dst: XMMRegister, src2: T);
}

pub trait Vmovss<T, U>: Sized {
    unsafe fn vmovss(&self, dst: T, src: U);
}

pub trait Vmovups<T, U>: Sized {
    unsafe fn vmovups(&self, dst: T, src: U);
}

pub trait Vpshuflw<T>: Sized {
    unsafe fn vpshuflw(&self, dst: XMMRegister, src: T, imm8: u8);
}

pub trait Vpshufhw<T>: Sized {
    unsafe fn vpshufhw(&self, dst: XMMRegister, src: T, imm8: u8);
}

pub trait Construct<T, U>: Sized {
    unsafe fn construct(
        &self,
        p1: T,
        p2: U,
        p3: CodeObjectRequired,
        p4: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    );
}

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

rt::derives!(SharedMacroAssembler, base: SharedMacroAssemblerBase);

impl SharedMacroAssembler {
    #[inline]
    pub unsafe fn construct_2<T: Copy, U: Copy>(
        &self,
        p1: T,
        p2: U,
        p3: CodeObjectRequired,
        p4: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) where
        SharedMacroAssemblerBase: Construct<T, U>,
    {
        <SharedMacroAssemblerBase as Construct<T, U>>::construct(self, p1, p2, p3, p4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_MACRO_ASSEMBLER_VTABLE));
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        p1: Ptr<Isolate>,
        p2: CodeObjectRequired,
        p3: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        SharedMacroAssemblerBase::construct(self, p1, p2, p3);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_MACRO_ASSEMBLER_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_zone(
        &self,
        p1: Ptr<Isolate>,
        p2: variant_3<__traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>, UnionZone>,
        p3: AssemblerOptions,
        p4: CodeObjectRequired,
        p5: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        SharedMacroAssemblerBase::construct_zone_assembler_options(self, p1, p2, p3, p4, p5);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_MACRO_ASSEMBLER_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedMacroAssemblerBase::destroy(self); }

    #[inline]
    pub unsafe fn abspd(&self, dst: XMMRegister, src: XMMRegister, tmp: Register) {
        self.float_unop(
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
    pub unsafe fn absps(&self, dst: XMMRegister, src: XMMRegister, tmp: Register) {
        self.float_unop(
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
    pub unsafe fn absph(&self, dst: XMMRegister, src: XMMRegister, tmp: Register) {
        self.float_unop(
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
    pub unsafe fn negpd(&self, dst: XMMRegister, src: XMMRegister, tmp: Register) {
        self.float_unop(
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
    pub unsafe fn negps(&self, dst: XMMRegister, src: XMMRegister, tmp: Register) {
        self.float_unop(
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
    pub unsafe fn negph(&self, dst: XMMRegister, src: XMMRegister, tmp: Register) {
        self.float_unop(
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
    pub unsafe fn pextrd(&self, dst: Register, src: XMMRegister, imm8: u8) {
        if imm8 == 0 {
            self.movd::<Register, XMMRegister>(dst, src);
            return;
        }
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vpextrd(dst, src, imm8);
        } else if CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            Assembler::pextrd_register(self, dst, src, imm8);
        } else {
            // DCHECK_LT(imm8, 2);
            self.impl_().pextrd_pre_sse41(dst, src, imm8);
        }
    }

    #[inline]
    pub unsafe fn pinsrd_xmm_register_operand(
        &self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        imm8: u8,
        load_pc_offset: Ptr<u32>,
    ) {
        if CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            self.pinsr_helper_operand(
                self.p().cast(),
                rt::MemberFn::new(Assembler::vpinsrd_plain_operand as unsafe fn(*mut Assembler, u8, u8, Operand, u8)),
                rt::MemberFn::new(Assembler::pinsrd_plain_operand as unsafe fn(*mut Assembler, u8, Operand, u8)),
                dst,
                src1,
                src2,
                imm8,
                load_pc_offset,
                optional_2::from_value(CpuFeature::SSE4_1),
            );
        } else {
            if dst.ne(src1.base) {
                Assembler::movaps(self, dst, src1);
            }
            self.impl_().pinsrd_pre_sse41_operand(dst, src2, imm8, load_pc_offset);
        }
    }

    #[inline]
    pub unsafe fn pinsrd_xmm_register_register(
        &self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Register,
        imm8: u8,
        load_pc_offset: Ptr<u32>,
    ) {
        if CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            self.pinsr_helper_register(
                self.p().cast(),
                rt::MemberFn::new(Assembler::vpinsrd_plain as unsafe fn(*mut Assembler, u8, u8, u8, u8)),
                rt::MemberFn::new(Assembler::pinsrd_plain as unsafe fn(*mut Assembler, u8, u8, u8)),
                dst,
                src1,
                src2,
                imm8,
                load_pc_offset,
                optional_2::from_value(CpuFeature::SSE4_1),
            );
        } else {
            if dst.ne(src1.base) {
                Assembler::movaps(self, dst, src1);
            }
            self.impl_().pinsrd_pre_sse41(dst, src2, imm8, load_pc_offset);
        }
    }

    #[inline]
    pub unsafe fn pinsrd<Op: Copy>(&self, dst: XMMRegister, src: Op, imm8: u8, load_pc_offset: Ptr<u32>)
    where
        Self: Pinsrd<Op>,
    {
        <Self as Pinsrd<Op>>::pinsrd(self, dst, dst, src, imm8, load_pc_offset);
    }

    #[inline]
    pub unsafe fn f64x2_convert_low_i32x4_u(&self, dst: XMMRegister, mut src: XMMRegister, scratch: Register) {
        // dst = [ src_low, 0x43300000, src_high, 0x4330000 ];
        // 0x43300000'00000000 is a special double where the significand bits
        // precisely represents all uint32 numbers.
        if !CpuFeatures::is_supported(CpuFeature::AVX) && dst.ne(src.base) {
            Assembler::movaps(self, dst, src);
            src = dst;
        }
        self.unpcklps(
            dst,
            src,
            self.external_reference_as_operand(
                ExternalReference::address_of_wasm_f64x2_convert_low_i32x4_u_int_mask(),
                scratch,
            ),
        );
        self.subpd(
            dst,
            self.external_reference_as_operand(ExternalReference::address_of_wasm_double_2_power_52(), scratch),
        );
    }

    #[inline]
    pub unsafe fn i32x4_s_convert_f32x4(
        &self,
        dst: XMMRegister,
        src: XMMRegister,
        tmp: XMMRegister,
        scratch: Register,
    ) {
        let op =
            self.external_reference_as_operand(ExternalReference::address_of_wasm_int32_overflow_as_float(), scratch);
        // This algorithm works by:
        // 1. lanes with NaNs are zero-ed
        // 2. lanes ge than 2147483648.0f (MAX_INT32+1) set to 0xffff'ffff
        // 3. cvttps2dq sets all out of range lanes to 0x8000'0000
        //   a. correct for underflows (< MIN_INT32)
        //   b. wrong for overflow, and we know which lanes overflow from 2.
        // 4. adjust for 3b by xor-ing 2 and 3
        //   a. 0x8000'0000 xor 0xffff'ffff = 0x7fff'ffff (MAX_INT32)
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vcmpeqps(tmp, src, src);
            self.vandps(dst, src, tmp);
            self.vcmpgeps_operand(tmp, src, op);
            self.vcvttps2dq(dst, dst);
            self.vpxor(dst, dst, tmp);
        } else if src.eq(dst.base) {
            Assembler::movaps(self, tmp, src);
            self.cmpeqps(tmp, tmp);
            Assembler::andps(self, dst, tmp);
            Assembler::movaps_operand(self, tmp, op);
            Assembler::cmpleps(self, tmp, dst);
            Assembler::cvttps2dq_xmm_register(self, dst, dst);
            Assembler::xorps(self, dst, tmp);
        } else {
            Assembler::movaps_operand(self, tmp, op);
            Assembler::cmpleps(self, tmp, src);
            Assembler::cvttps2dq_xmm_register(self, dst, src);
            Assembler::xorps(self, dst, tmp);
            Assembler::movaps(self, tmp, src);
            self.cmpeqps(tmp, tmp);
            Assembler::andps(self, dst, tmp);
        }
    }

    #[inline]
    pub unsafe fn i32x4_trunc_sat_f64x2_s_zero(
        &self,
        mut dst: XMMRegister,
        src: XMMRegister,
        scratch: XMMRegister,
        tmp: Register,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            let original_dst = dst;
            // Make sure we don't overwrite src.
            if dst.eq(src.base) {
                // DCHECK_NE(src, scratch);
                dst = scratch;
            }
            // dst = 0 if src == NaN, else all ones.
            self.vcmpeqpd(dst, src, src);
            // dst = 0 if src == NaN, else INT32_MAX as double.
            self.vandpd_operand(
                dst,
                dst,
                self.external_reference_as_operand(ExternalReference::address_of_wasm_int32_max_as_double(), tmp),
            );
            // dst = 0 if src == NaN, src is saturated to INT32_MAX as double.
            self.vminpd(dst, src, dst);
            // Values > INT32_MAX already saturated, values < INT32_MIN raises an
            // exception, which is masked and returns 0x80000000.
            self.vcvttpd2dq(original_dst, dst);
        } else {
            if dst.ne(src.base) {
                Assembler::movaps(self, dst, src);
            }
            Assembler::movaps(self, scratch, dst);
            self.cmpeqpd(scratch, dst);
            Assembler::andps_operand(
                self,
                scratch,
                self.external_reference_as_operand(ExternalReference::address_of_wasm_int32_max_as_double(), tmp),
            );
            self.minpd(dst, scratch);
            Assembler::cvttpd2dq(self, dst, dst);
        }
    }

    #[inline]
    pub unsafe fn i32x4_trunc_sat_f64x2_u_zero(
        &self,
        dst: XMMRegister,
        src: XMMRegister,
        scratch: XMMRegister,
        tmp: Register,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vxorpd(scratch, scratch, scratch);
            // Saturate to 0.
            self.vmaxpd(dst, src, scratch);
            // Saturate to UINT32_MAX.
            self.vminpd_operand(
                dst,
                dst,
                self.external_reference_as_operand(ExternalReference::address_of_wasm_uint32_max_as_double(), tmp),
            );
            // Truncate.
            self.vroundpd(dst, dst, RoundingMode::RoundToZero);
            // Add to special double where significant bits == uint32.
            self.vaddpd_operand(
                dst,
                dst,
                self.external_reference_as_operand(ExternalReference::address_of_wasm_double_2_power_52(), tmp),
            );
            // Extract low 32 bits of each double's significand, zero top lanes.
            // dst = [dst[0], dst[2], 0, 0]
            self.vshufps(dst, dst, scratch, 0x88);
        } else {
            if dst.ne(src.base) {
                Assembler::movaps(self, dst, src);
            }
            Assembler::xorps(self, scratch, scratch);
            self.maxpd(dst, scratch);
            self.minpd_operand(
                dst,
                self.external_reference_as_operand(ExternalReference::address_of_wasm_uint32_max_as_double(), tmp),
            );
            Assembler::roundpd(self, dst, dst, RoundingMode::RoundToZero);
            self.addpd_operand(
                dst,
                self.external_reference_as_operand(ExternalReference::address_of_wasm_double_2_power_52(), tmp),
            );
            Assembler::shufps(self, dst, scratch, 0x88);
        }
    }

    #[inline]
    pub unsafe fn i32x4_trunc_f32x4_u(
        &self,
        dst: XMMRegister,
        src: XMMRegister,
        scratch1: XMMRegister,
        scratch2: XMMRegister,
    ) {
        // NAN->0, negative->0.
        self.pxor(scratch1, scratch1);
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vmaxps(dst, src, scratch1);
        } else {
            if dst.ne(src.base) {
                Assembler::movaps(self, dst, src);
            }
            self.maxps(dst, scratch1);
        }
        // scratch: float representation of max_signed.
        self.pcmpeqd(scratch1, scratch1);
        self.psrld(scratch1, 1); // 0x7fffffff
        self.cvtdq2ps(scratch1, scratch1); // 0x4f000000
        // scratch2: convert (src-max_signed).
        // Set positive overflow lanes to 0x7FFFFFFF.
        // Set negative lanes to 0.
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vsubps(scratch2, dst, scratch1);
        } else {
            Assembler::movaps(self, scratch2, dst);
            Assembler::subps(self, scratch2, scratch1);
        }
        self.cmpleps(scratch1, scratch2);
        self.cvttps2dq(scratch2, scratch2);
        self.pxor(scratch2, scratch1);
        self.pxor(scratch1, scratch1);
        self.pmaxsd(scratch2, scratch1);
        // Convert to int. Overflow lanes above max_signed will be 0x80000000.
        self.cvttps2dq(dst, dst);
        // Add (src-max_signed) for overflow lanes.
        self.paddd(dst, scratch2);
    }

    #[inline]
    pub unsafe fn i32x4_ext_add_pairwise_i16x8_s(&self, dst: XMMRegister, mut src: XMMRegister, scratch: Register) {
        let op = self.external_reference_as_operand(ExternalReference::address_of_wasm_i16x8_splat_0x0001(), scratch);
        // pmaddwd multiplies signed words in src and op, producing
        // signed doublewords, then adds pairwise.
        // src = |a|b|c|d|e|f|g|h|
        // dst = | a*1 + b*1 | c*1 + d*1 | e*1 + f*1 | g*1 + h*1 |
        if !CpuFeatures::is_supported(CpuFeature::AVX) && dst.ne(src.base) {
            Assembler::movaps(self, dst, src);
            src = dst;
        }
        self.pmaddwd_with_args(dst, src, op);
    }

    #[inline]
    pub unsafe fn i16x8_ext_add_pairwise_i8x16_s(
        &self,
        dst: XMMRegister,
        src: XMMRegister,
        scratch: XMMRegister,
        tmp: Register,
    ) {
        // pmaddubsw treats the first operand as unsigned, so pass the external
        // reference to it as the first operand.
        let op = self.external_reference_as_operand(ExternalReference::address_of_wasm_i8x16_splat_0x01(), tmp);
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vmovdqa(scratch, op);
            self.vpmaddubsw(dst, scratch, src);
        } else if dst.eq(src.base) {
            Assembler::movaps_operand(self, scratch, op);
            self.pmaddubsw(scratch, src);
            Assembler::movaps(self, dst, scratch);
        } else {
            Assembler::movaps_operand(self, dst, op);
            self.pmaddubsw(dst, src);
        }
    }

    #[inline]
    pub unsafe fn i16x8_ext_add_pairwise_i8x16_u(&self, dst: XMMRegister, src: XMMRegister, scratch: Register) {
        let op = self.external_reference_as_operand(ExternalReference::address_of_wasm_i8x16_splat_0x01(), scratch);
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vpmaddubsw_operand(dst, src, op);
        } else {
            if dst.ne(src.base) {
                Assembler::movaps(self, dst, src);
            }
            self.pmaddubsw_operand(dst, op);
        }
    }

    #[inline]
    pub unsafe fn i8x16_swizzle(
        &self,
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
            self.pshufb_with_mask::<XMMRegister>(dst, src, mask);
            return;
        }
        // Out-of-range indices should return 0, add 112 so that any value > 15
        // saturates to 128 (top bit set), so pshufb will zero that lane.
        let op = self.external_reference_as_operand(ExternalReference::address_of_wasm_i8x16_swizzle_mask(), tmp);
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vpaddusb_operand(scratch, mask, op);
            self.vpshufb(dst, src, scratch);
        } else {
            Assembler::movaps_operand(self, scratch, op);
            if dst.ne(src.base) {
                // DCHECK_NE(dst, mask);
                Assembler::movaps(self, dst, src);
            }
            self.paddusb(scratch, mask);
            Assembler::pshufb(self, dst, scratch);
        }
    }

    #[inline]
    pub unsafe fn i8x16_popcnt_pre_avx10(
        &self,
        dst: XMMRegister,
        src: XMMRegister,
        tmp1: XMMRegister,
        tmp2: XMMRegister,
        scratch: Register,
    ) {
        // DCHECK_NE(dst, tmp1);
        // DCHECK_NE(src, tmp1);
        // DCHECK_NE(dst, tmp2);
        // DCHECK_NE(src, tmp2);
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vmovdqa(
                tmp1,
                self.external_reference_as_operand(ExternalReference::address_of_wasm_i8x16_splat_0x0f(), scratch),
            );
            self.vpandn(tmp2, tmp1, src);
            self.vpand(dst, tmp1, src);
            self.vmovdqa(
                tmp1,
                self.external_reference_as_operand(ExternalReference::address_of_wasm_i8x16_popcnt_mask(), scratch),
            );
            self.vpsrlw_u8(tmp2, tmp2, 4);
            self.vpshufb(dst, tmp1, dst);
            self.vpshufb(tmp2, tmp1, tmp2);
            self.vpaddb(dst, dst, tmp2);
        } else if CpuFeatures::is_supported(CpuFeature::INTEL_ATOM) {
            // Pre-Goldmont low-power Intel microarchitectures have very slow
            // PSHUFB instruction, thus use PSHUFB-free divide-and-conquer
            // algorithm on these processors. ATOM CPU feature captures exactly
            // the right set of processors.
            Assembler::movaps(self, tmp1, src);
            Assembler::psrlw_u8(self, tmp1, 1);
            if dst.ne(src.base) {
                Assembler::movaps(self, dst, src);
            }
            Assembler::andps_operand(
                self,
                tmp1,
                self.external_reference_as_operand(ExternalReference::address_of_wasm_i8x16_splat_0x55(), scratch),
            );
            Assembler::psubb(self, dst, tmp1);
            let splat_0x33 =
                self.external_reference_as_operand(ExternalReference::address_of_wasm_i8x16_splat_0x33(), scratch);
            Assembler::movaps(self, tmp1, dst);
            Assembler::andps_operand(self, dst, splat_0x33);
            Assembler::psrlw_u8(self, tmp1, 2);
            Assembler::andps_operand(self, tmp1, splat_0x33);
            self.paddb(dst, tmp1);
            Assembler::movaps(self, tmp1, dst);
            Assembler::psrlw_u8(self, dst, 4);
            self.paddb(dst, tmp1);
            Assembler::andps_operand(
                self,
                dst,
                self.external_reference_as_operand(ExternalReference::address_of_wasm_i8x16_splat_0x0f(), scratch),
            );
        } else {
            Assembler::movaps_operand(
                self,
                tmp1,
                self.external_reference_as_operand(ExternalReference::address_of_wasm_i8x16_splat_0x0f(), scratch),
            );
            let mask =
                self.external_reference_as_operand(ExternalReference::address_of_wasm_i8x16_popcnt_mask(), scratch);
            if tmp2.ne(tmp1.base) {
                Assembler::movaps(self, tmp2, tmp1);
            }
            Assembler::andps(self, tmp1, src);
            Assembler::andnps(self, tmp2, src);
            Assembler::psrlw_u8(self, tmp2, 4);
            Assembler::movaps_operand(self, dst, mask);
            Assembler::pshufb(self, dst, tmp1);
            Assembler::movaps_operand(self, tmp1, mask);
            Assembler::pshufb(self, tmp1, tmp2);
            self.paddb(dst, tmp1);
        }
    }

    /// All implementation-specific methods must be called through this.
    #[inline]
    pub unsafe fn impl_(&self) -> Ptr<MacroAssembler> { self.p().cast() }

    #[inline]
    pub unsafe fn external_reference_as_operand(&self, reference: ExternalReference, scratch: Register) -> Operand {
        self.impl_().external_reference_as_operand_external_reference(reference, scratch)
    }

    #[inline]
    pub unsafe fn float_unop(
        &self,
        dst: XMMRegister,
        mut src: XMMRegister,
        tmp: Register,
        op: rt::MemberFn,
        ext: ExternalReference,
    ) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) && dst.ne(src.base) {
            Assembler::movaps(self, dst, src);
            src = dst;
        }
        let assm = self.p().cast::<SharedMacroAssemblerBase>();
        op.get::<unsafe fn(*mut SharedMacroAssemblerBase, u8, u8, Operand), _>(assm)(
            op.adjust(assm).raw(),
            rt::same_bytes(dst),
            rt::same_bytes(src),
            self.external_reference_as_operand(ext, tmp),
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
        type_info: ptr::null(),
        slots: SharedMacroAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            aborted_code_generation: |p0| unsafe { Ptr::new(p0 as *mut AssemblerBase).aborted_code_generation() },
            patch_in_heap_number_request: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Assembler).patch_in_heap_number_request(p1, rt::same_bytes(p2))
            },
            load_from_constants_table: |p0, p1, p2| rt::pure_virtual(),
            load_root_register_offset: |p0, p1, p2| rt::pure_virtual(),
            load_root_relative: |p0, p1, p2| rt::pure_virtual(),
            store_root_relative: |p0, p1, p2| rt::pure_virtual(),
            load_root: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

rt::forward!(SharedMacroAssembler as Pinsrd<Operand>: pinsrd(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand, imm8: u8, load_pc_offset: Ptr<u32>) = Self::pinsrd_xmm_register_operand);
rt::forward!(SharedMacroAssembler as Pinsrd<Register>: pinsrd(&self, dst: XMMRegister, src1: XMMRegister, src2: Register, imm8: u8, load_pc_offset: Ptr<u32>) = Self::pinsrd_xmm_register_register);

pub trait Pinsrd<Op>: Sized {
    unsafe fn pinsrd(&self, dst: XMMRegister, src1: XMMRegister, src2: Op, imm8: u8, load_pc_offset: Ptr<u32>);
}

impl SharedMacroAssemblerBase {
    // Operand on IA32 can be a wrapper for a single register, in which case they
    // should call i8x16_splat |src| being Register.

    pub unsafe fn move_(&self, dst: Register, src: u32) {
        self.movl::<Register, Immediate>(dst, Immediate::new(src as i32));
    }

    /// Move if registers are not identical.
    pub unsafe fn move_register(&self, dst: Register, src: Register) {
        // Helper to paper over the different assembler function names.
        if dst.ne(src.base) {
            self.movq::<Register, Register>(dst, src);
        }
    }

    pub unsafe fn add(&self, dst: Register, src: Immediate) { self.addq::<Register, Immediate>(dst, src); }

    pub unsafe fn and(&self, dst: Register, src: Immediate) {
        if is_uint32_i32(src.value()) {
            self.andl_register::<Immediate>(dst, src);
        } else {
            self.andq_register::<Immediate>(dst, src);
        }
    }

    /// Will move src1 to dst if AVX is not supported.
    pub unsafe fn movhps_xmm_register(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vmovhps_xmm_register(dst, src1, src2);
        } else {
            if dst.ne(src1.base) {
                Assembler::movaps(self, dst, src1);
            }
            Assembler::movhps(self, dst, src2);
        }
    }

    pub unsafe fn movlps_xmm_register(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vmovlps_xmm_register(dst, src1, src2);
        } else {
            if dst.ne(src1.base) {
                Assembler::movaps(self, dst, src1);
            }
            Assembler::movlps(self, dst, src2);
        }
    }

    pub unsafe fn blendvpd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, mask: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vblendvpd(dst, src1, src2, mask);
        } else {
            // DCHECK_EQ(mask, xmm0);
            // DCHECK_EQ(dst, src1);
            Assembler::blendvpd(self, dst, src2);
        }
    }

    pub unsafe fn blendvps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, mask: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vblendvps(dst, src1, src2, mask);
        } else {
            // DCHECK_EQ(mask, xmm0);
            // DCHECK_EQ(dst, src1);
            Assembler::blendvps(self, dst, src2);
        }
    }

    pub unsafe fn pblendvb(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, mask: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vpblendvb(dst, src1, src2, mask);
        } else {
            // DCHECK_EQ(mask, xmm0);
            // DCHECK_EQ(dst, src1);
            Assembler::pblendvb(self, dst, src2);
        }
    }

    /// Shufps that will mov src1 into dst if AVX is not supported.
    pub unsafe fn shufps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, imm8: u8) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vshufps(dst, src1, src2, imm8);
        } else {
            if dst.ne(src1.base) {
                Assembler::movaps(self, dst, src1);
            }
            Assembler::shufps(self, dst, src2, imm8);
        }
    }

    pub unsafe fn pshufd(&self, dst: XMMRegister, src: XMMRegister, shuffle: u8) {
        if shuffle == 0 && CpuFeatures::is_supported(CpuFeature::AVX2) && src.code() > 7 {
            self.vpbroadcastd_xmm_register::<XMMRegister>(dst, src);
            return;
        }
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vpshufd(dst, src, shuffle);
        } else {
            Assembler::pshufd(self, dst, src, shuffle);
        }
    }

    pub unsafe fn pshufd_operand(&self, dst: XMMRegister, src: Operand, shuffle: u8) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vpshufd_operand(dst, src, shuffle);
        } else {
            Assembler::pshufd_operand(self, dst, src, shuffle);
        }
    }

    pub unsafe fn f64x2_extract_lane(&self, dst: XMMRegister, src: XMMRegister, lane: u8) {
        if lane == 0 {
            if dst.ne(src.base) {
                self.movaps(dst, src);
            }
        } else if CpuFeatures::is_supported(CpuFeature::AVX) {
            // Pass src as operand to avoid false-dependency on dst.
            self.vmovhlps(dst, src, src);
        } else {
            Assembler::movhlps(self, dst, src);
        }
    }

    pub unsafe fn f64x2_replace_lane(&self, dst: XMMRegister, src: XMMRegister, rep: XMMRegister, lane: u8) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            if lane == 0 {
                self.vmovsd_xmm_register(dst, src, rep);
            } else {
                self.vmovlhps(dst, src, rep);
            }
        } else {
            if dst.ne(src.base) {
                // DCHECK_NE(dst, rep);  // Ensure rep is not overwritten.
                Assembler::movaps(self, dst, src);
            }
            if lane == 0 {
                Assembler::movsd_xmm_register(self, dst, rep);
            } else {
                self.movlhps(dst, rep);
            }
        }
    }

    pub unsafe fn f32x4_min(&self, dst: XMMRegister, mut lhs: XMMRegister, mut rhs: XMMRegister, scratch: XMMRegister) {
        // The minps instruction doesn't propagate NaNs and +0's in its first
        // operand. Perform minps in both orders, merge the results, and adjust.
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vminps(scratch, lhs, rhs);
            self.vminps(dst, rhs, lhs);
        } else if dst.eq(lhs.base) || dst.eq(rhs.base) {
            let src = *if dst.eq(lhs.base) { rhs.p() } else { lhs.p() };
            Assembler::movaps(self, scratch, src);
            self.minps(scratch, dst);
            self.minps(dst, src);
        } else {
            Assembler::movaps(self, scratch, lhs);
            self.minps(scratch, rhs);
            Assembler::movaps(self, dst, rhs);
            self.minps(dst, lhs);
        }
        // Propagate -0's and NaNs, which may be non-canonical.
        self.orps(scratch, dst);
        // Canonicalize NaNs by quieting and clearing the payload.
        self.cmpunordps(dst, dst, scratch);
        self.orps(scratch, dst);
        self.psrld_xmm_register(dst, dst, 10);
        self.andnps(dst, dst, scratch);
    }

    pub unsafe fn f32x4_max(&self, dst: XMMRegister, mut lhs: XMMRegister, mut rhs: XMMRegister, scratch: XMMRegister) {
        // The maxps instruction doesn't propagate NaNs and +0's in its first
        // operand. Perform maxps in both orders, merge the results, and adjust.
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vmaxps(scratch, lhs, rhs);
            self.vmaxps(dst, rhs, lhs);
        } else if dst.eq(lhs.base) || dst.eq(rhs.base) {
            let src = *if dst.eq(lhs.base) { rhs.p() } else { lhs.p() };
            Assembler::movaps(self, scratch, src);
            self.maxps(scratch, dst);
            self.maxps(dst, src);
        } else {
            Assembler::movaps(self, scratch, lhs);
            self.maxps(scratch, rhs);
            Assembler::movaps(self, dst, rhs);
            self.maxps(dst, lhs);
        }
        // Find discrepancies.
        self.xorps(dst, scratch);
        // Propagate NaNs, which may be non-canonical.
        self.orps(scratch, dst);
        // Propagate sign discrepancy and (subtle) quiet NaNs.
        self.subps(scratch, scratch, dst);
        // Canonicalize NaNs by clearing the payload. Sign is non-deterministic.
        self.cmpunordps(dst, dst, scratch);
        self.psrld_xmm_register(dst, dst, 10);
        self.andnps(dst, dst, scratch);
    }

    pub unsafe fn f64x2_min(&self, dst: XMMRegister, mut lhs: XMMRegister, mut rhs: XMMRegister, scratch: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            // The minpd instruction doesn't propagate NaNs and +0's in its first
            // operand. Perform minpd in both orders, merge the resuls, and adjust.
            self.vminpd(scratch, lhs, rhs);
            self.vminpd(dst, rhs, lhs);
            // propagate -0's and NaNs, which may be non-canonical.
            self.vorpd(scratch, scratch, dst);
            // Canonicalize NaNs by quieting and clearing the payload.
            self.vcmpunordpd(dst, dst, scratch);
            self.vorpd(scratch, scratch, dst);
            self.vpsrlq_u8(dst, dst, 13);
            self.vandnpd(dst, dst, scratch);
        } else {
            // Compare lhs with rhs, and rhs with lhs, and have the results in scratch
            // and dst. If dst overlaps with lhs or rhs, we can save a move.
            if dst.eq(lhs.base) || dst.eq(rhs.base) {
                let src = *if dst.eq(lhs.base) { rhs.p() } else { lhs.p() };
                Assembler::movaps(self, scratch, src);
                self.minpd(scratch, dst);
                self.minpd(dst, src);
            } else {
                Assembler::movaps(self, scratch, lhs);
                Assembler::movaps(self, dst, rhs);
                self.minpd(scratch, rhs);
                self.minpd(dst, lhs);
            }
            self.orpd(scratch, dst);
            self.cmpunordpd(dst, scratch);
            self.orpd(scratch, dst);
            Assembler::psrlq_u8(self, dst, 13);
            self.andnpd(dst, scratch);
        }
    }

    pub unsafe fn f64x2_max(&self, dst: XMMRegister, mut lhs: XMMRegister, mut rhs: XMMRegister, scratch: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            // The maxpd instruction doesn't propagate NaNs and +0's in its first
            // operand. Perform maxpd in both orders, merge the resuls, and adjust.
            self.vmaxpd(scratch, lhs, rhs);
            self.vmaxpd(dst, rhs, lhs);
            // Find discrepancies.
            self.vxorpd(dst, dst, scratch);
            // Propagate NaNs, which may be non-canonical.
            self.vorpd(scratch, scratch, dst);
            // Propagate sign discrepancy and (subtle) quiet NaNs.
            self.vsubpd(scratch, scratch, dst);
            // Canonicalize NaNs by clearing the payload. Sign is non-deterministic.
            self.vcmpunordpd(dst, dst, scratch);
            self.vpsrlq_u8(dst, dst, 13);
            self.vandnpd(dst, dst, scratch);
        } else {
            if dst.eq(lhs.base) || dst.eq(rhs.base) {
                let src = *if dst.eq(lhs.base) { rhs.p() } else { lhs.p() };
                Assembler::movaps(self, scratch, src);
                self.maxpd(scratch, dst);
                self.maxpd(dst, src);
            } else {
                Assembler::movaps(self, scratch, lhs);
                Assembler::movaps(self, dst, rhs);
                self.maxpd(scratch, rhs);
                self.maxpd(dst, lhs);
            }
            Assembler::xorpd(self, dst, scratch);
            self.orpd(scratch, dst);
            Assembler::subpd(self, scratch, dst);
            self.cmpunordpd(dst, scratch);
            Assembler::psrlq_u8(self, dst, 13);
            self.andnpd(dst, scratch);
        }
    }

    pub unsafe fn f32x4_splat(&self, dst: XMMRegister, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            self.vbroadcastss(dst, src);
        } else if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vshufps(dst, src, src, 0);
        } else if dst.eq(src.base) {
            // 1 byte shorter than pshufd.
            Assembler::shufps(self, dst, src, 0);
        } else {
            Assembler::pshufd(self, dst, src, 0);
        }
    }

    pub unsafe fn f32x4_extract_lane(&self, dst: XMMRegister, src: XMMRegister, lane: u8) {
        rt::dcheck!(lane < 4);
        // These instructions are shorter than insertps, but will leave junk in
        // the top lanes of dst.
        if lane == 0 {
            if dst.ne(src.base) {
                self.movaps(dst, src);
            }
        } else if lane == 1 {
            self.movshdup(dst, src);
        } else if lane == 2 && dst.eq(src.base) {
            // Check dst == src to avoid false dependency on dst.
            self.movhlps(dst, src);
        } else if dst.eq(src.base) {
            self.shufps(dst, src, src, lane);
        } else {
            self.pshufd(dst, src, lane);
        }
    }

    pub unsafe fn s128_store32_lane(&self, dst: Operand, src: XMMRegister, laneidx: u8) {
        if laneidx == 0 {
            self.movss(dst, src);
        } else {
            rt::dcheck!(3 >= laneidx);
            self.extractps(dst, src, laneidx);
        }
    }

    pub unsafe fn i8x16_splat(&self, dst: XMMRegister, src: Register, scratch: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            self.movd(scratch, src);
            self.vpbroadcastb_xmm_register::<XMMRegister>(dst, scratch);
        } else {
            self.i8x16_splat_pre_avx2(dst, src, scratch);
        }
    }

    pub unsafe fn i8x16_splat_operand(&self, dst: XMMRegister, src: Operand, scratch: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            self.vpbroadcastb_xmm_register::<Operand>(dst, src);
        } else {
            self.i8x16_splat_pre_avx2(dst, src, scratch);
        }
    }

    pub unsafe fn i8x16_shl(
        &self,
        dst: XMMRegister,
        mut src1: XMMRegister,
        src2: u8,
        tmp1: Register,
        tmp2: XMMRegister,
    ) {
        // DCHECK_NE(dst, tmp2);
        // Perform 16-bit shift, then mask away low bits.
        if !CpuFeatures::is_supported(CpuFeature::AVX) && dst.ne(src1.base) {
            Assembler::movaps(self, dst, src1);
            src1 = dst;
        }
        let shift = truncate_to_int3(src2);
        self.psllw(dst, src1, shift);
        let bmask = 0xffi32.wrapping_shl(shift as u32) as u8;
        let mask = ((bmask as u32) << 24) | ((bmask as u32) << 16) | ((bmask as u32) << 8) | bmask as u32;
        self.move_(tmp1, mask);
        self.movd(tmp2, tmp1);
        self.pshufd(tmp2, tmp2, 0);
        self.pand(dst, tmp2);
    }

    pub unsafe fn i8x16_shl_register(
        &self,
        dst: XMMRegister,
        mut src1: XMMRegister,
        src2: Register,
        tmp1: Register,
        tmp2: XMMRegister,
        tmp3: XMMRegister,
    ) {
        // DCHECK(!are_aliased(dst, tmp2, tmp3));
        // DCHECK(!are_aliased(src1, tmp2, tmp3));
        // Take shift value modulo 8.
        self.move_register(tmp1, src2);
        self.and(tmp1, Immediate::new(7));
        self.add(tmp1, Immediate::new(8));
        // Create a mask to unset high bits.
        self.movd(tmp3, tmp1);
        self.pcmpeqd(tmp2, tmp2);
        self.psrlw_xmm_register(tmp2, tmp2, tmp3);
        self.packuswb(tmp2, tmp2);
        if !CpuFeatures::is_supported(CpuFeature::AVX) && dst.ne(src1.base) {
            Assembler::movaps(self, dst, src1);
            src1 = dst;
        }
        // Mask off the unwanted bits before word-shifting.
        self.pand_with_args(dst, src1, tmp2);
        self.add(tmp1, Immediate::new(-8));
        self.movd(tmp3, tmp1);
        self.psllw(dst, dst, tmp3);
    }

    pub unsafe fn i8x16_shr_s(&self, dst: XMMRegister, src1: XMMRegister, src2: u8, tmp: XMMRegister) {
        // DCHECK_NE(dst, tmp);
        // DCHECK_NE(src1, tmp);
        let mut shift = truncate_to_int3(src2);
        // Optimization for shift == 7, replicating the sign bit across the vector.
        // This is a common pattern for sign extension.
        if shift == 7 {
            if dst.eq(src1.base) {
                self.pxor(tmp, tmp);
                self.pcmpgtb(tmp, src1);
                self.movaps(dst, tmp);
            } else {
                self.pxor(dst, dst);
                self.pcmpgtb(dst, src1);
            }
            return;
        }
        // Unpack bytes into words, do word (16-bit) shifts, and repack.
        shift = shift.wrapping_add(8);
        self.punpckhbw(tmp, src1);
        self.punpcklbw(dst, src1);
        self.psraw(tmp, shift);
        self.psraw(dst, shift);
        self.packsswb(dst, tmp);
    }

    pub unsafe fn i8x16_shr_s_register(
        &self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Register,
        tmp1: Register,
        tmp2: XMMRegister,
        tmp3: XMMRegister,
    ) {
        // DCHECK(!are_aliased(dst, tmp2, tmp3));
        // DCHECK_NE(src1, tmp2);
        // Unpack the bytes into words, do arithmetic shifts, and repack.
        self.punpckhbw(tmp2, src1);
        self.punpcklbw(dst, src1);
        // Prepare shift value
        self.move_register(tmp1, src2);
        // Take shift value modulo 8.
        self.and(tmp1, Immediate::new(7));
        self.add(tmp1, Immediate::new(8));
        self.movd(tmp3, tmp1);
        self.psraw(tmp2, tmp3);
        self.psraw(dst, tmp3);
        self.packsswb(dst, tmp2);
    }

    pub unsafe fn i8x16_shr_u(
        &self,
        dst: XMMRegister,
        mut src1: XMMRegister,
        src2: u8,
        tmp1: Register,
        tmp2: XMMRegister,
    ) {
        // DCHECK_NE(dst, tmp2);
        if !CpuFeatures::is_supported(CpuFeature::AVX) && dst.ne(src1.base) {
            Assembler::movaps(self, dst, src1);
            src1 = dst;
        }
        // Perform 16-bit shift, then mask away high bits.
        let shift = truncate_to_int3(src2);
        self.psrlw_xmm_register(dst, src1, shift);
        let bmask = 0xffi32.wrapping_shr(shift as u32) as u8;
        let mask = ((bmask as u32) << 24) | ((bmask as u32) << 16) | ((bmask as u32) << 8) | bmask as u32;
        self.move_(tmp1, mask);
        self.movd(tmp2, tmp1);
        self.pshufd(tmp2, tmp2, 0);
        self.pand(dst, tmp2);
    }

    pub unsafe fn i8x16_shr_u_register(
        &self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Register,
        tmp1: Register,
        tmp2: XMMRegister,
        tmp3: XMMRegister,
    ) {
        // DCHECK(!are_aliased(dst, tmp2, tmp3));
        // DCHECK_NE(src1, tmp2);
        // Unpack the bytes into words, do logical shifts, and repack.
        self.punpckhbw(tmp2, src1);
        self.punpcklbw(dst, src1);
        // Prepare shift value.
        self.move_register(tmp1, src2);
        // Take shift value modulo 8.
        self.and(tmp1, Immediate::new(7));
        self.add(tmp1, Immediate::new(8));
        self.movd(tmp3, tmp1);
        self.psrlw(tmp2, tmp3);
        self.psrlw(dst, tmp3);
        self.packuswb(dst, tmp2);
    }

    pub unsafe fn i16x8_splat(&self, dst: XMMRegister, src: Register) {
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            self.movd(dst, src);
            self.vpbroadcastw_xmm_register::<XMMRegister>(dst, dst);
        } else {
            self.i16x8_splat_pre_avx2(dst, src);
        }
    }

    pub unsafe fn i16x8_splat_operand(&self, dst: XMMRegister, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            self.vpbroadcastw_xmm_register::<Operand>(dst, src);
        } else {
            self.i16x8_splat_pre_avx2(dst, src);
        }
    }

    pub unsafe fn i16x8_ext_mul_low(
        &self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        scratch: XMMRegister,
        is_signed: bool,
    ) {
        if is_signed {
            self.pmovsxbw(scratch, src1);
        } else {
            self.pmovzxbw(scratch, src1);
        }
        if is_signed {
            self.pmovsxbw(dst, src2);
        } else {
            self.pmovzxbw(dst, src2);
        }
        self.pmullw(dst, scratch);
    }

    pub unsafe fn i16x8_ext_mul_high_s(
        &self,
        dst: XMMRegister,
        mut src1: XMMRegister,
        mut src2: XMMRegister,
        scratch: XMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vpunpckhbw(scratch, src1, src1);
            self.vpsraw_u8(scratch, scratch, 8);
            self.vpunpckhbw(dst, src2, src2);
            self.vpsraw_u8(dst, dst, 8);
            self.vpmullw(dst, dst, scratch);
        } else {
            if dst.eq(src2.base) && src1.ne(src2.base) {
                swap_mut(src1.p(), src2.p());
            } else if dst.ne(src1.base) {
                Assembler::movaps(self, dst, src1);
            }
            Assembler::movaps(self, scratch, src2);
            Assembler::punpckhbw(self, dst, dst);
            Assembler::psraw_u8(self, dst, 8);
            Assembler::punpckhbw(self, scratch, scratch);
            Assembler::psraw_u8(self, scratch, 8);
            Assembler::pmullw(self, dst, scratch);
        }
    }

    pub unsafe fn i16x8_ext_mul_high_u(
        &self,
        dst: XMMRegister,
        mut src1: XMMRegister,
        mut src2: XMMRegister,
        scratch: XMMRegister,
    ) {
        // The logic here is slightly complicated to handle all the cases of register
        // aliasing. This allows flexibility for callers in TurboFan and Liftoff.
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            if src1.eq(src2.base) {
                self.vpxor(scratch, scratch, scratch);
                self.vpunpckhbw(dst, src1, scratch);
                self.vpmullw(dst, dst, dst);
            } else {
                if dst.eq(src2.base) {
                    // We overwrite dst, then use src2, so swap src1 and src2.
                    swap_mut(src1.p(), src2.p());
                }
                self.vpxor(scratch, scratch, scratch);
                self.vpunpckhbw(dst, src1, scratch);
                self.vpunpckhbw(scratch, src2, scratch);
                self.vpmullw(dst, dst, scratch);
            }
        } else if src1.eq(src2.base) {
            Assembler::xorps(self, scratch, scratch);
            if dst.ne(src1.base) {
                Assembler::movaps(self, dst, src1);
            }
            Assembler::punpckhbw(self, dst, scratch);
            Assembler::pmullw(self, dst, dst);
        } else {
            // When dst == src1, nothing special needs to be done.
            // When dst == src2, swap src1 and src2, since we overwrite dst.
            // When dst is unique, copy src1 to dst first.
            if dst.eq(src2.base) {
                swap_mut(src1.p(), src2.p());
                // Now, dst == src1.
            } else if dst.ne(src1.base) {
                // dst != src1 && dst != src2.
                Assembler::movaps(self, dst, src1);
            }
            Assembler::xorps(self, scratch, scratch);
            Assembler::punpckhbw(self, dst, scratch);
            Assembler::punpckhbw(self, scratch, src2);
            Assembler::psrlw_u8(self, scratch, 8);
            Assembler::pmullw(self, dst, scratch);
        }
    }

    pub unsafe fn i16x8_s_convert_i8x16_high(&self, dst: XMMRegister, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            // src = |a|b|c|d|e|f|g|h|i|j|k|l|m|n|o|p| (high)
            // dst = |i|i|j|j|k|k|l|l|m|m|n|n|o|o|p|p|
            self.vpunpckhbw(dst, src, src);
            self.vpsraw_u8(dst, dst, 8);
        } else if dst.eq(src.base) {
            // 2 bytes shorter than pshufd, but has depdency on dst.
            Assembler::movhlps(self, dst, src);
            Assembler::pmovsxbw(self, dst, dst);
        } else {
            // No dependency on dst.
            Assembler::pshufd(self, dst, src, 0xEE);
            Assembler::pmovsxbw(self, dst, dst);
        }
    }

    pub unsafe fn i16x8_u_convert_i8x16_high(&self, mut dst: XMMRegister, src: XMMRegister, mut scratch: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            // tmp = |0|0|0|0|0|0|0|0 | 0|0|0|0|0|0|0|0|
            // src = |a|b|c|d|e|f|g|h | i|j|k|l|m|n|o|p|
            // dst = |0|a|0|b|0|c|0|d | 0|e|0|f|0|g|0|h|
            let tmp = *if dst.eq(src.base) { scratch.p() } else { dst.p() };
            self.vpxor(tmp, tmp, tmp);
            self.vpunpckhbw(dst, src, tmp);
        } else if dst.eq(src.base) {
            // xorps can be executed on more ports than pshufd.
            Assembler::xorps(self, scratch, scratch);
            Assembler::punpckhbw(self, dst, scratch);
        } else {
            // No dependency on dst.
            Assembler::pshufd(self, dst, src, 0xEE);
            Assembler::pmovzxbw(self, dst, dst);
        }
    }

    /// Will move src1 to dst if AVX is not supported.
    pub unsafe fn i16x8_q15_mul_r_sat_s(
        &self,
        dst: XMMRegister,
        mut src1: XMMRegister,
        mut src2: XMMRegister,
        scratch: XMMRegister,
    ) {
        // k = i16x8.splat(0x8000)
        self.pcmpeqd(scratch, scratch);
        self.psllw::<u8>(scratch, scratch, 15);
        if !CpuFeatures::is_supported(CpuFeature::AVX) && dst.ne(src1.base) {
            if dst.eq(src2.base) {
                swap_mut(src1.p(), src2.p());
            } else {
                Assembler::movaps(self, dst, src1);
                src1 = dst;
            }
        }
        self.pmulhrsw(dst, src1, src2);
        self.pcmpeqw(scratch, dst);
        self.pxor(dst, scratch);
    }

    pub unsafe fn i16x8_dot_i8x16_i7x16_s(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vpmaddubsw(dst, src2, src1);
        } else {
            if dst.ne(src2.base) {
                // DCHECK_NE(dst, src1);
                Assembler::movdqa_2_xmm_registers(self, dst, src2);
            }
            self.pmaddubsw(dst, src1);
        }
    }

    pub unsafe fn i32x4_dot_i8x16_i7x16_add_s(
        &self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        src3: XMMRegister,
        scratch: XMMRegister,
        splat_reg: XMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX_VNNI_INT8) {
            if dst.eq(src3.base) {
                self.vpdpbssd(dst, src2, src1);
            } else {
                // DCHECK_NE(dst, src1);
                // DCHECK_NE(dst, src2);
                self.movdqa(dst, src3);
                self.vpdpbssd(dst, src2, src1);
            }
            return;
        } else if CpuFeatures::is_supported(CpuFeature::AVX_VNNI) {
            if dst.eq(src3.base) {
                self.vpdpbusd(dst, src2, src1);
            } else {
                // DCHECK_NE(dst, src1);
                // DCHECK_NE(dst, src2);
                self.movdqa(dst, src3);
                self.vpdpbusd(dst, src2, src1);
            }
            return;
        }
        // k = i16x8.splat(1)
        self.pcmpeqd(splat_reg, splat_reg);
        self.psrlw_xmm_register::<u8>(splat_reg, splat_reg, 15);
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vpmaddubsw(scratch, src2, src1);
        } else {
            Assembler::movdqa_2_xmm_registers(self, scratch, src2);
            self.pmaddubsw(scratch, src1);
        }
        self.pmaddwd(scratch, splat_reg);
        if dst.eq(src3.base) {
            self.paddd(dst, scratch);
        } else {
            self.movdqa(dst, src3);
            self.paddd(dst, scratch);
        }
    }

    pub unsafe fn i32x4_ext_add_pairwise_i16x8_u(&self, dst: XMMRegister, src: XMMRegister, tmp: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            // src = |a|b|c|d|e|f|g|h| (low)
            // scratch = |0|a|0|c|0|e|0|g|
            self.vpsrld_u8(tmp, src, 16);
            // dst = |0|b|0|d|0|f|0|h|
            self.vpblendw(dst, src, tmp, 0xAA);
            // dst = |a+b|c+d|e+f|g+h|
            self.vpaddd(dst, tmp, dst);
        } else if CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            // There is a potentially better lowering if we get rip-relative
            // constants, see https://github.com/WebAssembly/simd/pull/380.
            Assembler::movaps(self, tmp, src);
            Assembler::psrld_u8(self, tmp, 16);
            if dst.ne(src.base) {
                Assembler::movaps(self, dst, src);
            }
            Assembler::pblendw_xmm_register(self, dst, tmp, 0xAA);
            Assembler::paddd(self, dst, tmp);
        } else {
            // src = |a|b|c|d|e|f|g|h|
            // tmp = i32x4.splat(0x0000FFFF)
            Assembler::pcmpeqd(self, tmp, tmp);
            Assembler::psrld_u8(self, tmp, 16);
            // tmp =|0|b|0|d|0|f|0|h|
            Assembler::andps(self, tmp, src);
            // dst = |0|a|0|c|0|e|0|g|
            if dst.ne(src.base) {
                Assembler::movaps(self, dst, src);
            }
            Assembler::psrld_u8(self, dst, 16);
            // dst = |a+b|c+d|e+f|g+h|
            Assembler::paddd(self, dst, tmp);
        }
    }

    /// Requires that dst == src1 if AVX is not supported.
    /// 1. Multiply low word into scratch.
    /// 2. Multiply high word (can be signed or unsigned) into dst.
    /// 3. Unpack and interleave scratch and dst into dst.
    pub unsafe fn i32x4_ext_mul(
        &self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        scratch: XMMRegister,
        low: bool,
        is_signed: bool,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vpmullw(scratch, src1, src2);
            if is_signed {
                self.vpmulhw(dst, src1, src2);
            } else {
                self.vpmulhuw(dst, src1, src2);
            }
            if low {
                self.vpunpcklwd(dst, scratch, dst);
            } else {
                self.vpunpckhwd(dst, scratch, dst);
            }
        } else {
            // DCHECK_EQ(dst, src1);
            Assembler::movaps(self, scratch, src1);
            Assembler::pmullw(self, dst, src2);
            if is_signed {
                self.pmulhw(scratch, src2);
            } else {
                self.pmulhuw(scratch, src2);
            }
            if low {
                self.punpcklwd(dst, scratch);
            } else {
                self.punpckhwd(dst, scratch);
            }
        }
    }

    pub unsafe fn i32x4_s_convert_i16x8_high(&self, dst: XMMRegister, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            // src = |a|b|c|d|e|f|g|h| (high)
            // dst = |e|e|f|f|g|g|h|h|
            self.vpunpckhwd(dst, src, src);
            self.vpsrad_u8(dst, dst, 16);
        } else if dst.eq(src.base) {
            // 2 bytes shorter than pshufd, but has depdency on dst.
            Assembler::movhlps(self, dst, src);
            Assembler::pmovsxwd(self, dst, dst);
        } else {
            // No dependency on dst.
            Assembler::pshufd(self, dst, src, 0xEE);
            Assembler::pmovsxwd(self, dst, dst);
        }
    }

    pub unsafe fn i32x4_u_convert_i16x8_high(&self, mut dst: XMMRegister, src: XMMRegister, mut scratch: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            // scratch = |0|0|0|0|0|0|0|0|
            // src     = |a|b|c|d|e|f|g|h|
            // dst     = |0|a|0|b|0|c|0|d|
            let tmp = *if dst.eq(src.base) { scratch.p() } else { dst.p() };
            self.vpxor(tmp, tmp, tmp);
            self.vpunpckhwd(dst, src, tmp);
        } else if dst.eq(src.base) {
            // xorps can be executed on more ports than pshufd.
            Assembler::xorps(self, scratch, scratch);
            self.punpckhwd(dst, scratch);
        } else {
            // No dependency on dst.
            Assembler::pshufd(self, dst, src, 0xEE);
            Assembler::pmovzxwd(self, dst, dst);
        }
    }

    pub unsafe fn i64x2_neg(&self, dst: XMMRegister, mut src: XMMRegister, mut scratch: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vpxor(scratch, scratch, scratch);
            self.vpsubq(dst, scratch, src);
        } else {
            if dst.eq(src.base) {
                Assembler::movaps(self, scratch, src);
                swap_mut(src.p(), scratch.p());
            }
            Assembler::pxor(self, dst, dst);
            Assembler::psubq(self, dst, src);
        }
    }

    pub unsafe fn i64x2_abs_pre_avx10(&self, mut dst: XMMRegister, src: XMMRegister, mut scratch: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            let tmp = *if dst.eq(src.base) { scratch.p() } else { dst.p() };
            self.vpxor(tmp, tmp, tmp);
            self.vpsubq(tmp, tmp, src);
            self.vblendvpd(dst, src, tmp, src);
        } else {
            Assembler::movshdup(self, scratch, src);
            if dst.ne(src.base) {
                Assembler::movaps(self, dst, src);
            }
            Assembler::psrad_u8(self, scratch, 31);
            Assembler::xorps(self, dst, scratch);
            Assembler::psubq(self, dst, scratch);
        }
    }

    pub unsafe fn i64x2_gt_s(&self, dst: XMMRegister, src0: XMMRegister, src1: XMMRegister, scratch: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vpcmpgtq(dst, src0, src1);
        } else if CpuFeatures::is_supported(CpuFeature::SSE4_2) {
            if dst.eq(src0.base) {
                self.pcmpgtq(dst, src1);
            } else if dst.eq(src1.base) {
                Assembler::movaps(self, scratch, src0);
                self.pcmpgtq(scratch, src1);
                Assembler::movaps(self, dst, scratch);
            } else {
                Assembler::movaps(self, dst, src0);
                self.pcmpgtq(dst, src1);
            }
        } else {
            // DCHECK_NE(dst, src0);
            // DCHECK_NE(dst, src1);
            Assembler::movaps(self, dst, src1);
            Assembler::movaps(self, scratch, src0);
            Assembler::psubq(self, dst, src0);
            Assembler::pcmpeqd(self, scratch, src1);
            Assembler::andps(self, dst, scratch);
            Assembler::movaps(self, scratch, src0);
            self.pcmpgtd(scratch, src1);
            Assembler::orps(self, dst, scratch);
            Assembler::movshdup(self, dst, dst);
        }
    }

    pub unsafe fn i64x2_ge_s(&self, dst: XMMRegister, src0: XMMRegister, src1: XMMRegister, scratch: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vpcmpgtq(dst, src1, src0);
            self.vpcmpeqd(scratch, scratch, scratch);
            self.vpxor(dst, dst, scratch);
        } else if CpuFeatures::is_supported(CpuFeature::SSE4_2) {
            // DCHECK_NE(dst, src0);
            if dst.ne(src1.base) {
                Assembler::movaps(self, dst, src1);
            }
            self.pcmpgtq(dst, src0);
            Assembler::pcmpeqd(self, scratch, scratch);
            Assembler::xorps(self, dst, scratch);
        } else {
            // DCHECK_NE(dst, src0);
            // DCHECK_NE(dst, src1);
            Assembler::movaps(self, dst, src0);
            Assembler::movaps(self, scratch, src1);
            Assembler::psubq(self, dst, src1);
            Assembler::pcmpeqd(self, scratch, src0);
            Assembler::andps(self, dst, scratch);
            Assembler::movaps(self, scratch, src1);
            self.pcmpgtd(scratch, src0);
            Assembler::orps(self, dst, scratch);
            Assembler::movshdup(self, dst, dst);
            Assembler::pcmpeqd(self, scratch, scratch);
            Assembler::xorps(self, dst, scratch);
        }
    }

    pub unsafe fn i64x2_shr_s_pre_avx10(
        &self,
        dst: XMMRegister,
        mut src: XMMRegister,
        shift: u8,
        xmm_tmp: XMMRegister,
    ) {
        rt::dcheck!(64 > shift);
        // DCHECK_NE(xmm_tmp, dst);
        // DCHECK_NE(xmm_tmp, src);
        // Optimization for shift == 63, replicating the sign bit across the vector.
        // This is a common pattern for sign extension.
        if shift == 63 {
            // Broadcast the sign bit (high dword) of each qword to both dwords.
            self.pshufd(dst, src, 0xf5);
            // Arithmetic shift to fill the entire lane with the sign bit.
            self.psrad(dst, 31);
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
        self.pcmpeqd(xmm_tmp, xmm_tmp);
        self.psllq(xmm_tmp, 63);
        if !CpuFeatures::is_supported(CpuFeature::AVX) && dst.ne(src.base) {
            Assembler::movaps(self, dst, src);
            src = dst;
        }
        // Add a bias of 2^63 to convert signed to unsigned.
        // Since only highest bit changes, use pxor instead of paddq.
        self.pxor_with_args(dst, src, xmm_tmp);
        // Logically shift both value and bias.
        self.psrlq(dst, shift);
        self.psrlq(xmm_tmp, shift);
        // Subtract shifted bias to convert back to signed value.
        self.psubq(dst, xmm_tmp);
    }

    pub unsafe fn i64x2_shr_s_pre_avx10_register(
        &self,
        dst: XMMRegister,
        mut src: XMMRegister,
        shift: Register,
        xmm_tmp: XMMRegister,
        xmm_shift: XMMRegister,
        tmp_shift: Register,
    ) {
        // DCHECK_NE(xmm_tmp, dst);
        // DCHECK_NE(xmm_tmp, src);
        // DCHECK_NE(xmm_shift, dst);
        // DCHECK_NE(xmm_shift, src);
        // DCHECK_NE(xmm_tmp, XMMRegister::no_reg());
        // DCHECK_NE(xmm_tmp, xmm_shift);
        // tmp_shift can alias shift since we don't use shift after masking it.

        // See i64x2_shr_s with constant shift for explanation of this algorithm.
        self.pcmpeqd(xmm_tmp, xmm_tmp);
        self.psllq(xmm_tmp, 63);
        // Shift modulo 64.
        self.move_register(tmp_shift, shift);
        self.and(tmp_shift, Immediate::new(0x3F));
        self.movd(xmm_shift, tmp_shift);
        if !CpuFeatures::is_supported(CpuFeature::AVX) && dst.ne(src.base) {
            Assembler::movaps(self, dst, src);
            src = dst;
        }
        self.pxor_with_args(dst, src, xmm_tmp);
        self.psrlq(dst, xmm_shift);
        self.psrlq(xmm_tmp, xmm_shift);
        self.psubq(dst, xmm_tmp);
    }

    pub unsafe fn i64x2_mul_pre_avx10(
        &self,
        dst: XMMRegister,
        lhs: XMMRegister,
        rhs: XMMRegister,
        tmp1: XMMRegister,
        tmp2: XMMRegister,
    ) {
        // DCHECK(!are_aliased(dst, tmp1, tmp2));
        // DCHECK(!are_aliased(lhs, tmp1, tmp2));
        // DCHECK(!are_aliased(rhs, tmp1, tmp2));
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            // 1. Multiply high dword of each qword of left with right.
            self.vpsrlq_u8(tmp1, lhs, 32);
            self.vpmuludq(tmp1, tmp1, rhs);
            // 2. Multiply high dword of each qword of right with left.
            self.vpsrlq_u8(tmp2, rhs, 32);
            self.vpmuludq(tmp2, tmp2, lhs);
            // 3. Add 1 and 2, then shift left by 32 (this is the high dword of result).
            self.vpaddq(tmp2, tmp2, tmp1);
            self.vpsllq_u8(tmp2, tmp2, 32);
            // 4. Multiply low dwords (this is the low dword of result).
            self.vpmuludq(dst, lhs, rhs);
            // 5. Add 3 and 4.
            self.vpaddq(dst, dst, tmp2);
        } else {
            // Same algorithm as AVX version, but with moves to not overwrite inputs.
            Assembler::movaps(self, tmp1, lhs);
            Assembler::movaps(self, tmp2, rhs);
            Assembler::psrlq_u8(self, tmp1, 32);
            self.pmuludq(tmp1, rhs);
            Assembler::psrlq_u8(self, tmp2, 32);
            self.pmuludq(tmp2, lhs);
            self.paddq(tmp2, tmp1);
            Assembler::psllq_u8(self, tmp2, 32);
            if dst.eq(rhs.base) {
                // pmuludq is commutative
                self.pmuludq(dst, lhs);
            } else {
                if dst.ne(lhs.base) {
                    Assembler::movaps(self, dst, lhs);
                }
                self.pmuludq(dst, rhs);
            }
            self.paddq(dst, tmp2);
        }
    }

    /// 1. Unpack src0, src1 into even-number elements of scratch.
    /// 2. Unpack src1, src0 into even-number elements of dst.
    /// 3. Multiply 1. with 2.
    /// For non-AVX, use non-destructive pshufd instead of punpckldq/punpckhdq.
    pub unsafe fn i64x2_ext_mul(
        &self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        scratch: XMMRegister,
        low: bool,
        is_signed: bool,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            if low {
                self.vpunpckldq(scratch, src1, src1);
                self.vpunpckldq(dst, src2, src2);
            } else {
                self.vpunpckhdq(scratch, src1, src1);
                self.vpunpckhdq(dst, src2, src2);
            }
            if is_signed {
                self.vpmuldq(dst, scratch, dst);
            } else {
                self.vpmuludq(dst, scratch, dst);
            }
        } else {
            let mask = if low { 0x50i32 } else { 0xFAi32 } as u8;
            Assembler::pshufd(self, scratch, src1, mask);
            Assembler::pshufd(self, dst, src2, mask);
            if is_signed {
                self.pmuldq(dst, scratch);
            } else {
                self.pmuludq(dst, scratch);
            }
        }
    }

    pub unsafe fn i64x2_s_convert_i32x4_high(&self, dst: XMMRegister, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vpunpckhqdq(dst, src, src);
            self.vpmovsxdq(dst, dst);
        } else {
            if dst.eq(src.base) {
                Assembler::movhlps(self, dst, src);
            } else {
                Assembler::pshufd(self, dst, src, 0xEE);
            }
            Assembler::pmovsxdq(self, dst, dst);
        }
    }

    pub unsafe fn i64x2_u_convert_i32x4_high(&self, dst: XMMRegister, src: XMMRegister, scratch: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vpxor(scratch, scratch, scratch);
            self.vpunpckhdq(dst, src, scratch);
        } else if dst.eq(src.base) {
            // xorps can be executed on more ports than pshufd.
            Assembler::xorps(self, scratch, scratch);
            self.punpckhdq(dst, scratch);
        } else {
            // No dependency on dst.
            Assembler::pshufd(self, dst, src, 0xEE);
            Assembler::pmovzxdq(self, dst, dst);
        }
    }

    pub unsafe fn s128_not_pre_avx10(&self, dst: XMMRegister, src: XMMRegister, scratch: XMMRegister) {
        if dst.eq(src.base) {
            self.pcmpeqd(scratch, scratch);
            self.pxor(dst, scratch);
        } else {
            self.pcmpeqd(dst, dst);
            self.pxor(dst, src);
        }
    }

    /// Requires dst == mask when AVX is not supported.
    pub unsafe fn s128_select_pre_avx10(
        &self,
        dst: XMMRegister,
        mask: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        scratch: XMMRegister,
    ) {
        // v128.select = v128.or(v128.and(v1, c), v128.andnot(v2, c)).
        // pandn(x, y) = !x & y, so we have to flip the mask and input.
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vpandn(scratch, mask, src2);
            self.vpand(dst, src1, mask);
            self.vpor(dst, dst, scratch);
        } else {
            // DCHECK_EQ(dst, mask);
            // Use float ops as they are 1 byte shorter than int ops.
            Assembler::movaps(self, scratch, mask);
            Assembler::andnps(self, scratch, src2);
            Assembler::andps(self, dst, src1);
            Assembler::orps(self, dst, scratch);
        }
    }

    pub unsafe fn s128_load8_splat(&self, dst: XMMRegister, src: Operand, scratch: XMMRegister) {
        // The trap handler uses the current pc to creating a landing, so that it can
        // determine if a trap occurred in Wasm code due to a OOB load. Make sure the
        // first instruction in each case below is the one that loads.
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            self.vpbroadcastb_xmm_register::<Operand>(dst, src);
        } else if CpuFeatures::is_supported(CpuFeature::AVX) {
            // Avoid dependency on previous value of dst.
            self.vpinsrb_operand(dst, scratch, src, 0);
            self.vpxor(scratch, scratch, scratch);
            self.vpshufb(dst, dst, scratch);
        } else {
            Assembler::pinsrb_operand(self, dst, src, 0);
            Assembler::xorps(self, scratch, scratch);
            Assembler::pshufb(self, dst, scratch);
        }
    }

    pub unsafe fn s128_load16_splat(&self, dst: XMMRegister, src: Operand, scratch: XMMRegister) {
        // The trap handler uses the current pc to creating a landing, so that it can
        // determine if a trap occurred in Wasm code due to a OOB load. Make sure the
        // first instruction in each case below is the one that loads.
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            self.vpbroadcastw_xmm_register::<Operand>(dst, src);
        } else if CpuFeatures::is_supported(CpuFeature::AVX) {
            // Avoid dependency on previous value of dst.
            self.vpinsrw_operand(dst, scratch, src, 0);
            self.vpshuflw(dst, dst, 0);
            self.vpunpcklqdq(dst, dst, dst);
        } else {
            Assembler::pinsrw_operand(self, dst, src, 0);
            Assembler::pshuflw(self, dst, dst, 0);
            self.movlhps(dst, dst);
        }
    }

    pub unsafe fn s128_load32_splat(&self, dst: XMMRegister, src: Operand) {
        // The trap handler uses the current pc to creating a landing, so that it can
        // determine if a trap occurred in Wasm code due to a OOB load. Make sure the
        // first instruction in each case below is the one that loads.
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vbroadcastss_operand(dst, src);
        } else {
            Assembler::movss_operand(self, dst, src);
            Assembler::shufps(self, dst, dst, 0);
        }
    }

    pub unsafe fn s128_store64_lane(&self, dst: Operand, src: XMMRegister, laneidx: u8) {
        if laneidx == 0 {
            self.movlps(dst, src);
        } else {
            rt::dcheck!(1 == laneidx);
            self.movhps(dst, src);
        }
    }

    pub unsafe fn f32x4_qfma(
        &self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        src3: XMMRegister,
        tmp: XMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::FMA3) {
            if dst.eq(src1.base) {
                self.vfmadd132ps(dst, src3, src2);
            } else if dst.eq(src2.base) {
                self.vfmadd213ps(dst, src1, src3);
            } else if dst.eq(src3.base) {
                self.vfmadd231ps(dst, src1, src2);
            } else {
                self.vmovups(dst, src2);
                self.vfmadd213ps(dst, src1, src3);
            }
        } else if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vmulps(tmp, src1, src2);
            self.vaddps(dst, tmp, src3);
        } else {
            Assembler::movaps(self, tmp, src1);
            self.mulps(tmp, src2);
            if dst.ne(src3.base) {
                Assembler::movaps(self, dst, src3);
            }
            Assembler::addps(self, dst, tmp);
        }
    }

    pub unsafe fn f32x4_qfms(
        &self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        src3: XMMRegister,
        tmp: XMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::FMA3) {
            if dst.eq(src1.base) {
                self.vfnmadd132ps(dst, src3, src2);
            } else if dst.eq(src2.base) {
                self.vfnmadd213ps(dst, src1, src3);
            } else if dst.eq(src3.base) {
                self.vfnmadd231ps(dst, src1, src2);
            } else {
                self.vmovups(dst, src2);
                self.vfnmadd213ps(dst, src1, src3);
            }
        } else if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vmulps(tmp, src1, src2);
            self.vsubps(dst, src3, tmp);
        } else {
            Assembler::movaps(self, tmp, src1);
            self.mulps(tmp, src2);
            if dst.ne(src3.base) {
                Assembler::movaps(self, dst, src3);
            }
            Assembler::subps(self, dst, tmp);
        }
    }

    pub unsafe fn f64x2_qfma(
        &self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        src3: XMMRegister,
        tmp: XMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::FMA3) {
            if dst.eq(src1.base) {
                self.vfmadd132pd(dst, src3, src2);
            } else if dst.eq(src2.base) {
                self.vfmadd213pd(dst, src1, src3);
            } else if dst.eq(src3.base) {
                self.vfmadd231pd(dst, src1, src2);
            } else {
                self.vmovups(dst, src2);
                self.vfmadd213pd(dst, src1, src3);
            }
        } else if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vmulpd(tmp, src1, src2);
            self.vaddpd(dst, tmp, src3);
        } else {
            Assembler::movaps(self, tmp, src1);
            self.mulpd(tmp, src2);
            if dst.ne(src3.base) {
                Assembler::movaps(self, dst, src3);
            }
            self.addpd(dst, tmp);
        }
    }

    pub unsafe fn f64x2_qfms(
        &self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        src3: XMMRegister,
        tmp: XMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::FMA3) {
            if dst.eq(src1.base) {
                self.vfnmadd132pd(dst, src3, src2);
            } else if dst.eq(src2.base) {
                self.vfnmadd213pd(dst, src1, src3);
            } else if dst.eq(src3.base) {
                self.vfnmadd231pd(dst, src1, src2);
            } else {
                self.vmovups(dst, src2);
                self.vfnmadd213pd(dst, src1, src3);
            }
        } else if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vmulpd(tmp, src1, src2);
            self.vsubpd(dst, src3, tmp);
        } else {
            Assembler::movaps(self, tmp, src1);
            self.mulpd(tmp, src2);
            if dst.ne(src3.base) {
                Assembler::movaps(self, dst, src3);
            }
            Assembler::subpd(self, dst, tmp);
        }
    }
}
