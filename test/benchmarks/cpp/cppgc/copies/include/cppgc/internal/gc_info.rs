// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/gc-info.h

use crate::include::cppgc::internal::gc_info::{GCInfo, GCInfoTableSection, GCInfoTrait, gc_info_section};
use crate::test_::benchmarks::cpp::cppgc::allocation_perf::{LargeObject, TinyObject};
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;
use crate::test_::benchmarks::cpp::cppgc::trace_perf::{GCedWithMixin, Holder};

impl GCInfoTrait<TreeNode> {
    #[inline(always)]
    pub unsafe fn internal_Index_9d69e() -> u16 { GCInfoTableSection::Index(GCInfoTrait_TreeNode_gc_info.p()) }
}

impl GCInfoTrait<GCedWithMixin> {
    #[inline(always)]
    pub unsafe fn internal_Index_7ec99() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithMixin_gc_info.p()) }
}

impl GCInfoTrait<Holder> {
    #[inline(always)]
    pub unsafe fn internal_Index_b36cd() -> u16 { GCInfoTableSection::Index(GCInfoTrait_Holder_gc_info.p()) }
}

impl GCInfoTrait<LargeObject> {
    #[inline(always)]
    pub unsafe fn internal_Index_c8eff() -> u16 { GCInfoTableSection::Index(GCInfoTrait_LargeObject_gc_info.p()) }
}

impl GCInfoTrait<TinyObject> {
    #[inline(always)]
    pub unsafe fn internal_Index_ec126() -> u16 { GCInfoTableSection::Index(GCInfoTrait_TinyObject_gc_info.p()) }
}

pub static GCInfoTrait_TreeNode_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 2);

pub static GCInfoTrait_GCedWithMixin_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 120);

pub static GCInfoTrait_Holder_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 132);

pub static GCInfoTrait_LargeObject_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 138);

pub static GCInfoTrait_TinyObject_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 166);
