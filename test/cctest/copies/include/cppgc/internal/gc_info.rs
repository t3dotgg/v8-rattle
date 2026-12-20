// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/gc-info.h

use crate::include::cppgc::internal::gc_info::{GCInfo, GCInfoTableSection, GCInfoTrait, gc_info_section};
use crate::test_::cctest::test_api::{GCedWithCppHeapExternalJSRef, TestGarbagedCollectedData};
use crate::test_::cctest::test_api_array_buffer::TestArrayBuffer_DetachCallback_Wrapped_Wrapper;

impl GCInfoTrait<GCedWithCppHeapExternalJSRef> {
    #[inline(always)]
    pub unsafe fn internal_Index_16487() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_GCedWithCppHeapExternalJSRef_gc_info.p())
    }
}

impl GCInfoTrait<TestGarbagedCollectedData> {
    #[inline(always)]
    pub unsafe fn internal_Index_de941() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_TestGarbagedCollectedData_gc_info.p())
    }
}

impl GCInfoTrait<TestArrayBuffer_DetachCallback_Wrapped_Wrapper> {
    #[inline(always)]
    pub unsafe fn internal_Index_8b4ab() -> u16 { GCInfoTableSection::Index(GCInfoTrait_Wrapper_gc_info.p()) }
}

pub static GCInfoTrait_GCedWithCppHeapExternalJSRef_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 3);

pub static GCInfoTrait_TestGarbagedCollectedData_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 6);

pub static GCInfoTrait_Wrapper_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 7);
