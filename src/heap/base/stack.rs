// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/stack.cc, src/heap/base/stack.h

use std::ptr;
use crate::include::v8_maybe::New;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::map::{MapStackSegment, ne, ne_tree_const_iterator};
use crate::lib::memory::allocator;
use crate::lib::tree::TreeNodeStackSegment;
use crate::lib::utility::pair;
use crate::src::base::logging::{check_eq, check_ge, check_not_null};
use crate::src::base::platform::platform;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::heap::base::asm::x64::push_registers_asm::push_all_registers_and_iterate_stack;
use crate::src::heap::base::memory_tagging::SuspendTagCheckingScope;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackVisitor {
    pub vptr: Ptr<rt::Table>,
}

impl StackVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(STACK_VISITOR_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn visit_pointer(&self, address: Ptr<rt::c_void>) {
        ((*self.p().cast::<Ptr<StackVisitorVtable>>()).visit_pointer)(self.p().raw(), address.raw())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackVisitorVtable {
    pub destroy: unsafe fn(*mut StackVisitor),
    pub delete: unsafe fn(*mut StackVisitor),
    pub visit_pointer: unsafe fn(*mut StackVisitor, *const rt::c_void),
}

pub static STACK_VISITOR_VTABLE: rt::Const<(rt::VTable<StackVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StackVisitorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_pointer: |p0, p1| rt::pure_virtual(),
    },
},));

/// Abstraction over the stack. Supports handling of:
/// - native stack;
/// - ASAN/MSAN;
/// - SafeStack: https://releases.llvm.org/10.0.0/tools/clang/docs/SafeStack.html
///
/// Stacks grow down, so throughout this class "start" refers the highest
/// address of the stack, and top/marker the lowest.
///
/// TODO(chromium:1056170): Consider adding a component that keeps track
/// of relevant GC stack regions where interesting pointers can be found.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stack {
    pub current_segment: StackSegment,
    pub check_for_tls: bool,
    pub lock: Mutex,
    pub background_stacks: MapStackSegment,
    pub scan_simulator_callback: Option<unsafe fn(*mut StackVisitor)>,
}

impl Stack {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().current_segment = StackSegment::new();
        self.m().check_for_tls = false;
        self.lock.construct();
        self.background_stacks.construct();
        self.m().scan_simulator_callback = None;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.background_stacks.destroy_3::<allocator<TreeNodeStackSegment>>();
        self.lock.destroy();
    }
}

/// Stack segments that may contain pointers and should be scanned.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackSegment {
    /// The start and top of the stack. It must be sp <= top <= start.
    /// The top pointer is generally a marker that signals the end of the
    /// interesting stack region in which on-heap pointers can be found.
    pub start: Ptr<rt::c_void>,
    pub top: Ptr<rt::c_void>,
}

impl StackSegment {
    #[inline]
    pub unsafe fn new() -> Self { Self { start: Ptr::null(), top: Ptr::null() } }

    #[inline]
    pub unsafe fn with_stack_start(stack_start: Ptr<rt::c_void>, stack_top: Ptr<rt::c_void>) -> Self {
        Self { start: stack_start, top: stack_top }
    }
}

impl Stack {
    /// Sets the start of the stack to the provided stack start.
    #[inline]
    pub unsafe fn set_stack_start(&self, stack_start: Ptr<rt::c_void>, check_for_tls: bool) {
        let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
        self.m().current_segment.start = stack_start;
        self.m().check_for_tls = check_for_tls;
    }

    #[inline]
    pub unsafe fn stack_start(&self) -> Ptr<rt::c_void> { self.current_segment.start }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback(&self, mut callback: FunctionRef<unsafe fn(usize)>) {
        self.trampoline_callback_helper(callback.p().cast(), Some(Self::set_marker_and_callback_impl_plain));
    }

    /// The same if there is no marker yet, or else only invoke the callback.
    #[inline(always)]
    pub unsafe fn set_marker_if_needed_and_callback(&self, mut callback: FunctionRef<unsafe fn(usize)>) {
        if !self.is_marker_set() {
            self.trampoline_callback_helper(callback.p().cast(), Some(Self::set_marker_and_callback_impl_plain));
        } else {
            // DCHECK(IsOnCurrentStack(current_segment.top));
            callback.call_fn();
        }
    }

    /// The same on a thread that isn't the isolate's own.
    #[inline(always)]
    pub unsafe fn set_marker_for_background_thread_and_callback(
        &self,
        thread: i32,
        mut callback: FunctionRef<unsafe fn(usize)>,
    ) {
        let mut info = pair::with_u1(thread, callback.p());
        self.trampoline_callback_helper(
            info.p().cast(),
            Some(Self::set_marker_for_background_thread_and_callback_impl_plain),
        );
    }

    #[inline]
    pub unsafe fn is_marker_set(&self) -> bool { !self.current_segment.top.is_null() }

    /// This method is only safe to use in a safepoint, as it does not take the
    /// mutex for background_stacks.
    #[inline]
    pub unsafe fn has_background_stacks(&self) -> bool { !self.background_stacks.empty() }

    #[inline]
    pub unsafe fn set_scan_simulator_callback(&self, callback: Option<unsafe fn(*mut StackVisitor)>) {
        self.m().scan_simulator_callback = callback;
    }

    /// `argument` is the address of the callback.
    #[inline]
    pub unsafe fn set_marker_and_callback_impl(
        stack: Ptr<Self>,
        argument: Ptr<rt::c_void>,
        stack_end: Ptr<rt::c_void>,
    ) {
        let previous_segment = stack.current_segment;
        stack.m().current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            stack.current_segment.start,
            stack.current_segment.top,
            stack.check_for_tls,
        );
        let callback = argument.cast::<FunctionRef<unsafe fn(usize)>>();
        callback.call_fn();
        stack.m().current_segment = previous_segment;
    }

    pub unsafe fn set_marker_and_callback_impl_plain(p0: *mut Self, p1: *mut rt::c_void, p2: *const rt::c_void) {
        Self::set_marker_and_callback_impl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    /// `argument` is the address of the thread's number and that of the callback.
    #[inline]
    pub unsafe fn set_marker_for_background_thread_and_callback_impl(
        stack: Ptr<Self>,
        argument: Ptr<rt::c_void>,
        stack_end: Ptr<rt::c_void>,
    ) {
        // DCHECK(IsOnCurrentStack(stack_end));
        let pair { first: thread, second: callback } =
            *argument.cast::<pair<i32, Ptr<FunctionRef<unsafe fn(usize)>>>>();
        let background_stacks = stack.background_stacks.p();
        let mut previous_segment = StackSegment::new();
        {
            let _guard = rt::scoped(MutexGuard::new(stack.lock.p()));
            let it = background_stacks.find_mut(thread.p());
            if ne(it, background_stacks.end_mut()) {
                previous_segment = it.arrow().second;
                rt::dcheck!(!previous_segment.top.is_null());
                // DCHECK_NULL(previous_segment.top);
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment =
                StackSegment::with_stack_start(platform::Stack::get_effective_stack_start().to_void_ptr(), stack_end);
            platform::Stack::validate_stack_segment(segment.start, segment.top, stack.check_for_tls);
            *background_stacks.index_copy_3(thread.p()).m() = segment;
        }
        callback.call_fn();
        let _guard = rt::scoped(MutexGuard::new(stack.lock.p()));
        if !previous_segment.top.is_null() {
            *background_stacks.index_copy_3(thread.p()).m() = previous_segment;
        } else {
            background_stacks.erase_value::<TreeNodeStackSegment, allocator<TreeNodeStackSegment>>(thread.p());
        }
    }

    pub unsafe fn set_marker_for_background_thread_and_callback_impl_plain(
        p0: *mut Self,
        p1: *mut rt::c_void,
        p2: *const rt::c_void,
    ) {
        Self::set_marker_for_background_thread_and_callback_impl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }
}

rt::forward!(StackSegment as New: new() -> Self = Self::new);

impl Stack {
    /// Returns true if |slot| is part of the stack and false otherwise.
    /// It is a static method, ignoring the set stack start and marker, but it
    /// considers the ASAN stack and SafeStack.
    pub unsafe fn is_on_stack(slot: Ptr<rt::c_void>) -> bool {
        platform::Stack::get_current_stack_position().to_void_ptr() <= slot
            && slot <= platform::Stack::get_stack_start().to_void_ptr()
    }
}

/// This method should never be inlined to ensure that a possible redzone cannot
/// contain any data that needs to be scanned.
#[inline(never)]
#[cfg_attr(sanitizer, sanitize(address = "off", thread = "off"))]
pub unsafe fn iterate_pointers_in_stack(visitor: Ptr<StackVisitor>, segment: Ptr<StackSegment>) {
    check_not_null!(segment.top, c"(segment.top) != nullptr");
    check_not_null!(segment.start, c"(segment.start) != nullptr");
    check_ge!(segment.start, segment.top, c"segment.start >= segment.top");
    // All supported platforms should have their stack aligned to at least
    // sizeof(void*).
    check_eq!(
        0,
        segment.top.raw() as usize & (size_of::<Ptr<rt::c_void>>() - 1),
        c"0u == reinterpret_cast<uintptr_t>(segment.top) & (kMinStackAlignment - 1)"
    );
    check_eq!(
        0,
        segment.start.raw() as usize & (size_of::<Ptr<rt::c_void>>() - 1),
        c"0u == reinterpret_cast<uintptr_t>(segment.start) & (kMinStackAlignment - 1)"
    );
    let mut current = segment.top.cast::<Ptr<rt::c_void>>();
    while current.cast() < segment.start {
        'next: {
            // MSAN: Instead of unpoisoning the whole stack, the slot's value is copied
            // into a local which is unpoisoned.
            let address = *current;
            if address.is_null() {
                break 'next;
            }
            visitor.visit_pointer(address);
        }
        current = current.add(1);
    }
}

impl Stack {
    /// This method combines set_marker_and_callback with pointer iteration, including
    /// background stacks. Callee-saved registers are pushed to the stack and then
    /// a word-aligned iteration of the stack is performed. Slot values are passed
    /// on to `visitor`. To be used for testing.
    pub unsafe fn iterate_pointers_for_testing(&self, visitor: Ptr<StackVisitor>) {
        self.set_marker_and_callback(rt::function_ref!(move || {
            self.iterate_pointers_until_marker(visitor);
            self.iterate_background_stacks(visitor);
        }));
    }

    /// Word-aligned iteration of the stack, starting at the `stack_marker`
    /// and going to the stack start. Slot values are passed on to `visitor`.
    pub unsafe fn iterate_pointers_until_marker(&self, visitor: Ptr<StackVisitor>) {
        self.iterate_pointers_in_segment(visitor, self.current_segment);
    }

    /// Word-aligned iteration of the stack, starting at the `stack_marker`
    /// and going to the given address. Slot values are passed on to `visitor`.
    pub unsafe fn iterate_pointers_from_address_until_marker(
        &self,
        visitor: Ptr<StackVisitor>,
        address: Ptr<rt::c_void>,
    ) {
        rt::dcheck!(!address.is_null());
        // DCHECK(current_segment.Contains(address));
        let segment = StackSegment::with_stack_start(address, self.current_segment.top);
        self.iterate_pointers_in_segment(visitor, segment);
    }

    pub unsafe fn iterate_pointers_in_segment(&self, visitor: Ptr<StackVisitor>, segment: StackSegment) {
        // Temporarily stop checking MTE tags whilst scanning the stack (whilst V8
        // may not be tagging its portion of the stack, higher frames from the OS or
        // libc could be using stack tagging.)
        rt::object!(s = SuspendTagCheckingScope::construct());
        iterate_pointers_in_stack(visitor, segment.p());
        if self.scan_simulator_callback.is_some() {
            rt::known(self.scan_simulator_callback)(visitor.raw());
        }
    }

    /// Iterate just the background stacks, if any.
    pub unsafe fn iterate_background_stacks(&self, visitor: Ptr<StackVisitor>) {
        // Temporarily stop checking MTE tags whilst scanning the stack (whilst V8
        // may not be tagging its portion of the stack, higher frames from the OS or
        // libc could be using stack tagging.)
        rt::object!(s = SuspendTagCheckingScope::construct());
        let begin = self.background_stacks.begin();
        let end = self.background_stacks.end();
        while ne_tree_const_iterator(begin, end) {
            let parts = begin.deref();
            let segment = parts.second.p();
            // All supported platforms should have their stack aligned to at least
            // sizeof(void*).
            check_eq!(
                0,
                segment.top.raw() as usize & (size_of::<Ptr<rt::c_void>>() - 1),
                c"0u == reinterpret_cast<uintptr_t>(segment.top) & (kMinStackAlignment - 1)"
            );
            iterate_pointers_in_stack(visitor, segment);
            begin.inc();
        }
    }

    #[inline(never)]
    pub unsafe fn trampoline_callback_helper(
        &self,
        argument: Ptr<rt::c_void>,
        callback: Option<unsafe fn(*mut Self, *mut rt::c_void, *const rt::c_void)>,
    ) {
        push_all_registers_and_iterate_stack(self.p().raw(), argument.raw(), callback);
        // TODO(chromium:1056170): Add support for SIMD and/or filtering.
    }
}
