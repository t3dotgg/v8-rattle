// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/gc-info.h

use crate::include::cppgc::internal::gc_info::{GCInfo, GCInfoTableSection, gc_info_section};

// Trait determines how the garbage collector treats objects wrt. to traversing,
// finalization, and naming.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedWithCppHeapExternalJSRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_TestGarbagedCollectedData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_Wrapper {
    pub _empty: u8,
}

impl GCInfoTrait_GCedWithCppHeapExternalJSRef {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithCppHeapExternalJSRef_gc_info.p()) }
}

impl GCInfoTrait_TestGarbagedCollectedData {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_TestGarbagedCollectedData_gc_info.p()) }
}

impl GCInfoTrait_Wrapper {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_Wrapper_gc_info.p()) }
}

pub static GCInfoTrait_GCedWithCppHeapExternalJSRef_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 3);

pub static GCInfoTrait_TestGarbagedCollectedData_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 6);

pub static GCInfoTrait_Wrapper_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 7);
