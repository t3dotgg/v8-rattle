// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/gc-info.h

use crate::include::cppgc::internal::gc_info::{GCInfo, GC_INFO_MANAGED_GLOBAL_WRAPPABLE};
use rt::{Place as _, Ptr, Text as _};

pub static GC_INFO_G_CED_WITH_CPP_HEAP_EXTERNAL_JS_REF: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 3);

pub static GC_INFO_TEST_GARBAGED_COLLECTED_DATA: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 6);

pub static GC_INFO_TEST_ARRAY_BUFFER_DETACH_CALLBACK_WRAPPED_WRAPPER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 7);
