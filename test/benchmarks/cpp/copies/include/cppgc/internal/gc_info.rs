// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/gc-info.h

use crate::include::cppgc::internal::gc_info;
use crate::include::cppgc::internal::gc_info::GCInfo;
use rt::{Place as _, Ptr, Text as _};

pub static GC_INFO_MANAGED_GLOBAL_WRAPPABLE: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info::GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 0);

pub static GC_INFO_MANAGED_WRAPPABLE_VALUE: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info::GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 1);
