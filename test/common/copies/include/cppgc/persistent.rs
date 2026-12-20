// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/persistent.h

use crate::include::cppgc::internal::persistent_node::PersistentRegion;
use crate::include::cppgc::internal::pointer_policies::{KeepLocationPolicy, StrongPersistentPolicy};
use crate::include::cppgc::persistent::{BasicPersistent, PersistentBase};
use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_source_location::SourceLocation;
use crate::test_::inspector::devtools_session::DevToolsSession;

impl BasicPersistent<DevToolsSession, StrongPersistentPolicy> {
    /// Raw value constructors.
    #[inline]
    pub unsafe fn construct_dev_tools_session(this: *mut Self, raw: *mut DevToolsSession, loc: SourceLocation) {
        *(this as *mut PersistentBase) = PersistentBase::with_raw(raw as *const rt::c_void);
        (*this).base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(this) {
            return;
        }
        PersistentBase::set_node(
            this as *mut PersistentBase,
            PersistentRegion::allocate_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_dev_tools_session),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_dev_tools_session(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<DevToolsSession>(root_visitor, ptr as *const Self);
    }
}
