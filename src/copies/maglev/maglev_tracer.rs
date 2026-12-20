// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-tracer.h

use crate::lib::ostream::{ostream, print_string};
use crate::lib::string::string;
use crate::src::compiler::heap_refs::{ScopeInfoRef, print_object_ref};
use crate::src::maglev::maglev_tracer::TraceLogger;
use crate::src::objects::objects::print_object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedObject};

impl TraceLogger {
    #[inline]
    pub unsafe fn shl_string(this: *mut Self, value: *const string) -> *mut Self {
        print_string(&raw mut (*this).os as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn shl_shared_function_info(this: *mut Self, value: Tagged<SharedFunctionInfo>) -> *mut Self {
        print_object(&raw mut (*this).os as *mut ostream, TaggedObject::from_tagged_impl(value.base.base));
        this
    }

    #[inline]
    pub unsafe fn shl_scope_info_ref(this: *mut Self, value: ScopeInfoRef) -> *mut Self {
        print_object_ref(&raw mut (*this).os as *mut ostream, value.base.base);
        this
    }
}
