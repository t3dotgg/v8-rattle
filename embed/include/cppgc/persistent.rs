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
    pub unsafe fn construct_microtask_queue(&self, raw: Ptr<MicrotaskQueue>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_c_microtask_queue)),
        );
    }

    pub unsafe extern "C" fn trace_as_root_c_microtask_queue(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<CommandLineAPIScopeData, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_command_line_api_scope_data(&self, raw: Ptr<CommandLineAPIScopeData>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_c_command_line_api_scope_data)),
        );
    }

    pub unsafe extern "C" fn trace_as_root_c_command_line_api_scope_data(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<ManagedChannel, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_managed_channel(&self, raw: Ptr<ManagedChannel>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_c_managed_channel)),
        );
    }

    pub unsafe extern "C" fn trace_as_root_c_managed_channel(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl<T: Copy> BasicPersistent<T, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn trace_as_root(root_visitor: Ptr<RootVisitor>, ptr: Ptr<rt::c_void>)
    where
        RootVisitor: Trace_2<T>,
    {
        <RootVisitor as Trace_2<T>>::trace(&root_visitor, ptr.cast());
    }

    #[inline]
    pub unsafe fn trace_as_root_2(root_visitor: Ptr<RootVisitor>, ptr: Ptr<rt::c_void>)
    where
        RootVisitor: TraceMixin<T>,
    {
        <RootVisitor as TraceMixin<T>>::trace(&root_visitor, ptr.cast());
    }
}

impl BasicPersistent<v8_microtask_queue::MicrotaskQueue, WeakPersistentPolicy> {
    pub unsafe extern "C" fn trace_as_root_c_microtask_queue(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign(&self, ptr: Ptr<v8_microtask_queue::MicrotaskQueue>) {
        if self.is_valid() {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<v8_microtask_queue::MicrotaskQueue>() {
                // Simply assign the pointer reusing the existing node.
                self.p().cast::<PersistentBase>().set_value(ptr.cast());
                return;
            }
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .free_node(self.p().cast::<PersistentBase>().get_node());
            self.p().cast::<PersistentBase>().set_node(Ptr::null());
        }
        self.p().cast::<PersistentBase>().set_value(ptr.cast());
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_c_microtask_queue)),
        );
    }
}

impl BasicPersistent<ConsoleDelegate, StrongPersistentPolicy> {
    pub unsafe extern "C" fn trace_as_root_c_console_delegate(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root_2(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign(&self, ptr: Ptr<ConsoleDelegate>) {
        if self.is_valid() {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<ConsoleDelegate>() {
                // Simply assign the pointer reusing the existing node.
                self.p().cast::<PersistentBase>().set_value(ptr.cast());
                return;
            }
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .free_node(self.p().cast::<PersistentBase>().get_node());
            self.p().cast::<PersistentBase>().set_node(Ptr::null());
        }
        self.p().cast::<PersistentBase>().set_value(ptr.cast());
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_c_console_delegate)),
        );
    }
}

impl BasicPersistent<MicrotaskQueue, StrongPersistentPolicy> {
    pub unsafe extern "C" fn trace_as_root_c_microtask_queue(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign(&self, ptr: Ptr<MicrotaskQueue>) {
        if self.is_valid() {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<MicrotaskQueue>() {
                // Simply assign the pointer reusing the existing node.
                self.p().cast::<PersistentBase>().set_value(ptr.cast());
                return;
            }
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .free_node(self.p().cast::<PersistentBase>().get_node());
            self.p().cast::<PersistentBase>().set_node(Ptr::null());
        }
        self.p().cast::<PersistentBase>().set_value(ptr.cast());
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_c_microtask_queue)),
        );
    }
}

impl BasicPersistent<V8Console, StrongPersistentPolicy> {
    pub unsafe extern "C" fn trace_as_root_c_v8_console(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign(&self, ptr: Ptr<V8Console>) {
        if self.is_valid() {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<V8Console>() {
                // Simply assign the pointer reusing the existing node.
                self.p().cast::<PersistentBase>().set_value(ptr.cast());
                return;
            }
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .free_node(self.p().cast::<PersistentBase>().get_node());
            self.p().cast::<PersistentBase>().set_node(Ptr::null());
        }
        self.p().cast::<PersistentBase>().set_value(ptr.cast());
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_c_v8_console)),
        );
    }
}

pub trait Trace_2<T>: Sized {
    unsafe fn trace(&self, p: Ptr<BasicPersistent<T, StrongPersistentPolicy>>);
}

pub trait TraceMixin<T>: Sized {
    unsafe fn trace(&self, p: Ptr<BasicPersistent<T, StrongPersistentPolicy>>);
}
