// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/gc-info.h

use crate::include::cppgc::internal::gc_info::{GCInfo, GCInfoTableSection, GCInfoTrait, gc_info_section};
use crate::test_::benchmarks::cpp::bindings::{ManagedGlobalWrappable, ManagedWrappableValue};

impl GCInfoTrait<ManagedGlobalWrappable> {
    #[inline(always)]
    pub unsafe fn internal_Index_136d7() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_ManagedGlobalWrappable_gc_info.p())
    }
}

impl GCInfoTrait<ManagedWrappableValue> {
    #[inline(always)]
    pub unsafe fn internal_Index_d79dd() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_ManagedWrappableValue_gc_info.p())
    }
}

pub static GCInfoTrait_ManagedGlobalWrappable_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 0);

pub static GCInfoTrait_ManagedWrappableValue_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 1);
