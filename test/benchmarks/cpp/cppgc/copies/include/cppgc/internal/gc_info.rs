// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/gc-info.h

use crate::include::cppgc::internal::gc_info::{GCInfo, GC_INFO_MANAGED_GLOBAL_WRAPPABLE};
use rt::{Place as _, Ptr, Text as _};

pub static GC_INFO_TREE_NODE: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 2);

pub static GC_INFO_G_CED_WITH_MIXIN: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 116);

pub static GC_INFO_HOLDER: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 131);

pub static GC_INFO_LARGE_OBJECT: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 138);

pub static GC_INFO_TINY_OBJECT: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 166);
