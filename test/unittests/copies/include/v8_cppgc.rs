// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-cppgc.h

use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_cppgc::JSVisitor;
use crate::test_::unittests::copies::include::v8_traced_handle::{
    TracedReference_Context, TracedReference_CppHeapExternal, TracedReference_Private,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTrait_TracedReference_Context {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTrait_TracedReference_CppHeapExternal {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTrait_TracedReference_Private {
    pub _empty: u8,
}

impl TraceTrait_TracedReference_Context {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        JSVisitor::Trace(visitor as *mut JSVisitor, &raw const (*(self_ as *const TracedReference_Context)).base.base);
    }
}

impl TraceTrait_TracedReference_CppHeapExternal {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        JSVisitor::Trace(
            visitor as *mut JSVisitor,
            &raw const (*(self_ as *const TracedReference_CppHeapExternal)).base.base,
        );
    }
}

impl TraceTrait_TracedReference_Private {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        JSVisitor::Trace(visitor as *mut JSVisitor, &raw const (*(self_ as *const TracedReference_Private)).base.base);
    }
}
