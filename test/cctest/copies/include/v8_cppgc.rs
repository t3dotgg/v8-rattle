// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-cppgc.h

use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_cppgc::JSVisitor;
use crate::test_::cctest::copies::include::v8_traced_handle::TracedReference_Data;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTrait_TracedReference_Data {
    pub _empty: u8,
}

impl TraceTrait_TracedReference_Data {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        JSVisitor::Trace(visitor as *mut JSVisitor, &raw const (*(self_ as *const TracedReference_Data)).base.base);
    }
}
