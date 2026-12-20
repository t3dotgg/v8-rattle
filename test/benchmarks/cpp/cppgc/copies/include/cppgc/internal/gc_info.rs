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
pub struct GCInfoTrait_TreeNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedWithMixin {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_Holder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_LargeObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_TinyObject {
    pub _empty: u8,
}

impl GCInfoTrait_TreeNode {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_TreeNode_gc_info.p()) }
}

impl GCInfoTrait_GCedWithMixin {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithMixin_gc_info.p()) }
}

impl GCInfoTrait_Holder {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_Holder_gc_info.p()) }
}

impl GCInfoTrait_LargeObject {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_LargeObject_gc_info.p()) }
}

impl GCInfoTrait_TinyObject {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_TinyObject_gc_info.p()) }
}

pub static GCInfoTrait_TreeNode_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 2);

pub static GCInfoTrait_GCedWithMixin_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 120);

pub static GCInfoTrait_Holder_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 132);

pub static GCInfoTrait_LargeObject_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 138);

pub static GCInfoTrait_TinyObject_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 166);
