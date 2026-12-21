// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-tracer.h

use crate::lib::ostream::print_string;
use crate::lib::string::string;
use crate::src::compiler::heap_refs::{ScopeInfoRef, print_object_ref};
use crate::src::maglev::maglev_tracer::TraceLogger;
use crate::src::objects::objects::print_object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use rt::{Place as _, Ptr, Text as _};

impl TraceLogger {
    #[inline]
    pub unsafe fn shl_string(&self, value: Ptr<string>) -> Ptr<Self> {
        print_string(self.os.p().cast(), value);
        self.p()
    }

    #[inline]
    pub unsafe fn shl_shared_function_info(&self, value: Tagged<SharedFunctionInfo>) -> Ptr<Self> {
        print_object(self.os.p().cast(), TaggedObject::from_tagged_impl(value.base.base));
        self.p()
    }

    #[inline]
    pub unsafe fn shl_scope_info_ref(&self, value: ScopeInfoRef) -> Ptr<Self> {
        print_object_ref(self.os.p().cast(), value.base.base);
        self.p()
    }
}
