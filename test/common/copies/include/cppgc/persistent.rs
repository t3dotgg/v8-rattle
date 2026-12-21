// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/persistent.h

use crate::include::cppgc::internal::pointer_policies::{KeepLocationPolicy, StrongPersistentPolicy};
use crate::include::cppgc::persistent::{BasicPersistent, PersistentBase};
use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_source_location::SourceLocation;
use crate::test_::inspector::devtools_session::DevToolsSession;
use rt::{Place as _, Ptr, Text as _};

impl BasicPersistent<DevToolsSession, StrongPersistentPolicy> {
    /// Raw value constructors.
    #[inline]
    pub unsafe fn construct_dev_tools_session(&self, raw: Ptr<DevToolsSession>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_dev_tools_session)),
        );
    }

    pub unsafe fn trace_as_root_plain_dev_tools_session(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}
