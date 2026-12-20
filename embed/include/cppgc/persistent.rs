// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/persistent.h
// What libv8.so has in another form than include/cppgc/persistent.rs, or alone.

use super::*;

impl BasicPersistent<MicrotaskQueue, WeakPersistentPolicy> {
    /// Raw value constructors.
    #[inline]
    pub unsafe fn construct_microtask_queue(this: *mut Self, raw: *mut MicrotaskQueue, loc: SourceLocation) {
        *(this as *mut PersistentBase) = PersistentBase::with_raw(raw as *const rt::c_void);
        (*this).base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(this) {
            return;
        }
        PersistentBase::set_node(
            this as *mut PersistentBase,
            PersistentRegion::allocate_node(
                WeakPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_c_microtask_queue),
            ),
        );
    }

    pub unsafe extern "C" fn trace_as_root_c_microtask_queue(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root_microtask_queue(p0, p1)
    }
}

impl BasicPersistent<CommandLineAPIScopeData, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_command_line_api_scope_data(
        this: *mut Self,
        raw: *mut CommandLineAPIScopeData,
        loc: SourceLocation,
    ) {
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
                Some(Self::trace_as_root_c_command_line_api_scope_data),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_command_line_api_scope_data(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_command_line_api_scope_data(root_visitor, ptr as *const Self);
    }

    pub unsafe extern "C" fn trace_as_root_c_command_line_api_scope_data(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root_command_line_api_scope_data(p0, p1)
    }
}

impl BasicPersistent<ManagedChannel, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_managed_channel(this: *mut Self, raw: *mut ManagedChannel, loc: SourceLocation) {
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
                Some(Self::trace_as_root_c_managed_channel),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_managed_channel(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_managed_channel(root_visitor, ptr as *const Self);
    }

    pub unsafe extern "C" fn trace_as_root_c_managed_channel(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root_managed_channel(p0, p1)
    }
}

impl BasicPersistent<v8_microtask_queue::MicrotaskQueue, WeakPersistentPolicy> {
    pub unsafe extern "C" fn trace_as_root_c_microtask_queue(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root_microtask_queue(p0, p1)
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut v8_microtask_queue::MicrotaskQueue) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<v8_microtask_queue::MicrotaskQueue>() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::free_node(
                WeakPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                PersistentBase::get_node(this as *const PersistentBase),
            );
            PersistentBase::set_node(this as *mut PersistentBase, ptr::null_mut());
        }
        PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::is_valid(this) {
            return;
        }
        PersistentBase::set_node(
            this as *mut PersistentBase,
            PersistentRegion::allocate_node(
                WeakPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_c_microtask_queue),
            ),
        );
    }
}

impl BasicPersistent<ConsoleDelegate, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn trace_as_root_console_delegate(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_console_delegate(root_visitor, ptr as *const Self);
    }

    pub unsafe extern "C" fn trace_as_root_c_console_delegate(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root_console_delegate(p0, p1)
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut ConsoleDelegate) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<ConsoleDelegate>() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::free_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                PersistentBase::get_node(this as *const PersistentBase),
            );
            PersistentBase::set_node(this as *mut PersistentBase, ptr::null_mut());
        }
        PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::is_valid(this) {
            return;
        }
        PersistentBase::set_node(
            this as *mut PersistentBase,
            PersistentRegion::allocate_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_c_console_delegate),
            ),
        );
    }
}

impl BasicPersistent<MicrotaskQueue, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn trace_as_root_microtask_queue(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_microtask_queue_3(root_visitor, ptr as *const Self);
    }

    pub unsafe extern "C" fn trace_as_root_c_microtask_queue(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root_microtask_queue(p0, p1)
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut MicrotaskQueue) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<MicrotaskQueue>() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::free_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                PersistentBase::get_node(this as *const PersistentBase),
            );
            PersistentBase::set_node(this as *mut PersistentBase, ptr::null_mut());
        }
        PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::is_valid(this) {
            return;
        }
        PersistentBase::set_node(
            this as *mut PersistentBase,
            PersistentRegion::allocate_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_c_microtask_queue),
            ),
        );
    }
}

impl BasicPersistent<V8Console, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn trace_as_root_v8_console(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_v8_console(root_visitor, ptr as *const Self);
    }

    pub unsafe extern "C" fn trace_as_root_c_v8_console(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root_v8_console(p0, p1)
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut V8Console) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<V8Console>() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::free_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                PersistentBase::get_node(this as *const PersistentBase),
            );
            PersistentBase::set_node(this as *mut PersistentBase, ptr::null_mut());
        }
        PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::is_valid(this) {
            return;
        }
        PersistentBase::set_node(
            this as *mut PersistentBase,
            PersistentRegion::allocate_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_c_v8_console),
            ),
        );
    }
}
