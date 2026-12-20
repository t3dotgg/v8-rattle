// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/stack.cc, src/heap/base/stack.h

use std::ptr;
use crate::include::v8_maybe::{Dtor, New};
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::map::{MapConstIteratorStackSegment, MapIteratorStackSegment, MapStackSegment, ne, ne_tree_const_iterator};
use crate::lib::memory::{Construct, allocator};
use crate::lib::tree::TreeNodeStackSegment;
use crate::lib::type_traits::Call_2;
use crate::lib::utility::pair;
use crate::src::base::logging::{check_not_null, v8_fatal};
use crate::src::base::platform::platform;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::copies::base::logging::{cmp_eq_impl_u32, cmp_ge_impl_void};
use crate::src::heap::base::asm::x64::push_registers_asm::push_all_registers_and_iterate_stack;
use crate::src::heap::base::memory_tagging::SuspendTagCheckingScope;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackVisitor {
    pub vptr: *const rt::Table,
}

impl StackVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(STACK_VISITOR_VTABLE) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn visit_pointer(this: *mut Self, address: *const rt::c_void) {
        ((**(this as *const *const StackVisitorVtable)).visit_pointer)(this, address)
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
        destroy: StackVisitor::destroy,
        delete: |p0| unsafe {
            StackVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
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
    pub unsafe fn construct(this: *mut Self) {
        (*this).current_segment = StackSegment::new();
        (*this).check_for_tls = false;
        Mutex::construct(&raw mut (*this).lock);
        MapStackSegment::construct(&raw mut (*this).background_stacks);
        (*this).scan_simulator_callback = None;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapStackSegment::destroy_2::<allocator<TreeNodeStackSegment>>(&raw mut (*this).background_stacks);
        Mutex::destroy(&raw mut (*this).lock);
    }
}

rt::forward!(Stack as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(Stack as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

/// Stack segments that may contain pointers and should be scanned.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackSegment {
    /// The start and top of the stack. It must be sp <= top <= start.
    /// The top pointer is generally a marker that signals the end of the
    /// interesting stack region in which on-heap pointers can be found.
    pub start: *const rt::c_void,
    pub top: *const rt::c_void,
}

impl StackSegment {
    #[inline]
    pub unsafe fn new() -> Self { Self { start: ptr::null(), top: ptr::null() } }

    #[inline]
    pub unsafe fn with_stack_start(stack_start: *const rt::c_void, stack_top: *const rt::c_void) -> Self {
        Self { start: stack_start, top: stack_top }
    }
}

impl Stack {
    /// Sets the start of the stack to the provided stack start.
    #[inline]
    pub unsafe fn set_stack_start(this: *mut Self, stack_start: *const rt::c_void, check_for_tls: bool) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock));
        (*this).current_segment.start = stack_start;
        (*this).check_for_tls = check_for_tls;
    }

    #[inline]
    pub unsafe fn stack_start(this: *const Self) -> *const rt::c_void { (*this).current_segment.start }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback(this: *mut Self, mut callback: FunctionRef<unsafe fn(usize)>) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl),
        );
    }

    /// The same if there is no marker yet, or else only invoke the callback.
    #[inline(always)]
    pub unsafe fn set_marker_if_needed_and_callback(this: *mut Self, mut callback: FunctionRef<unsafe fn(usize)>) {
        if !Self::is_marker_set(this) {
            Self::trampoline_callback_helper(
                this,
                &raw mut callback as *mut rt::c_void,
                Some(Self::set_marker_and_callback_impl),
            );
        } else {
            // DCHECK(IsOnCurrentStack(current_segment.top));
            callback.call_fn();
        }
    }

    /// The same on a thread that isn't the isolate's own.
    #[inline(always)]
    pub unsafe fn set_marker_for_background_thread_and_callback(
        this: *mut Self,
        thread: i32,
        mut callback: FunctionRef<unsafe fn(usize)>,
    ) {
        let mut info = pair::with_u1(thread, &raw mut callback);
        Self::trampoline_callback_helper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::set_marker_for_background_thread_and_callback_impl),
        );
    }

    #[inline]
    pub unsafe fn is_marker_set(this: *const Self) -> bool { !(*this).current_segment.top.is_null() }

    /// This method is only safe to use in a safepoint, as it does not take the
    /// mutex for background_stacks.
    #[inline]
    pub unsafe fn has_background_stacks(this: *const Self) -> bool {
        !MapStackSegment::empty(&raw const (*this).background_stacks)
    }

    #[inline]
    pub unsafe fn set_scan_simulator_callback(this: *mut Self, callback: Option<unsafe fn(*mut StackVisitor)>) {
        (*this).scan_simulator_callback = callback;
    }

    /// `argument` is the address of the callback.
    #[inline]
    pub unsafe fn set_marker_and_callback_impl(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut FunctionRef<unsafe fn(usize)>;
        (*callback).call_fn();
        (*stack).current_segment = previous_segment;
    }

    /// `argument` is the address of the thread's number and that of the callback.
    #[inline]
    pub unsafe fn set_marker_for_background_thread_and_callback_impl(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        // DCHECK(IsOnCurrentStack(stack_end));
        let pair { first: thread, second: callback } =
            *(argument as *mut pair<i32, *mut FunctionRef<unsafe fn(usize)>>);
        let background_stacks = &raw mut (*stack).background_stacks;
        let mut previous_segment = StackSegment::new();
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*stack).lock));
            let it = MapStackSegment::find_mut(background_stacks, &raw const thread);
            if ne(it, MapStackSegment::end_mut(background_stacks)) {
                previous_segment = (*MapIteratorStackSegment::arrow(&raw const it)).second;
                rt::dcheck!(!previous_segment.top.is_null());
                // DCHECK_NULL(previous_segment.top);
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment =
                StackSegment::with_stack_start(platform::Stack::get_effective_stack_start().to_void_ptr(), stack_end);
            platform::Stack::validate_stack_segment(segment.start, segment.top, (*stack).check_for_tls);
            *MapStackSegment::index_copy_3(background_stacks, &raw const thread) = segment;
        }
        (*callback).call_fn();
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*stack).lock));
            if !previous_segment.top.is_null() {
                *MapStackSegment::index_copy_3(background_stacks, &raw const thread) = previous_segment;
            } else {
                MapStackSegment::erase_value::<TreeNodeStackSegment, allocator<TreeNodeStackSegment>>(
                    background_stacks,
                    &raw const thread,
                );
            }
        }
    }
}

rt::forward!(StackSegment as New: new() -> Self = Self::new);

impl Stack {
    /// Returns true if |slot| is part of the stack and false otherwise.
    /// It is a static method, ignoring the set stack start and marker, but it
    /// considers the ASAN stack and SafeStack.
    pub unsafe fn is_on_stack(slot: *const rt::c_void) -> bool {
        platform::Stack::get_current_stack_position().to_void_ptr() as *const rt::c_void <= slot
            && slot <= platform::Stack::get_stack_start().to_void_ptr() as *const rt::c_void
    }
}

/// This method should never be inlined to ensure that a possible redzone cannot
/// contain any data that needs to be scanned.
#[inline(never)]
pub unsafe fn iterate_pointers_in_stack(visitor: *mut StackVisitor, segment: *const StackSegment) {
    check_not_null!((*segment).top, c"(segment.top) != nullptr");
    check_not_null!((*segment).start, c"(segment.start) != nullptr");
    let _cmp = cmp_ge_impl_void((*segment).start, (*segment).top);
    rt::check!(_cmp, v8_fatal, c"segment.start >= segment.top");
    // All supported platforms should have their stack aligned to at least
    // sizeof(void*).
    let _cmp = cmp_eq_impl_u32(0, (*segment).top as usize & (size_of::<*mut rt::c_void>() - 1));
    rt::check!(_cmp, v8_fatal, c"0u == reinterpret_cast<uintptr_t>(segment.top) & (kMinStackAlignment - 1)");
    let _cmp = cmp_eq_impl_u32(0, (*segment).start as usize & (size_of::<*mut rt::c_void>() - 1));
    rt::check!(_cmp, v8_fatal, c"0u == reinterpret_cast<uintptr_t>(segment.start) & (kMinStackAlignment - 1)");
    let mut current = (*segment).top as *const *const rt::c_void;
    while (current as *const rt::c_void) < (*segment).start {
        'next: {
            // MSAN: Instead of unpoisoning the whole stack, the slot's value is copied
            // into a local which is unpoisoned.
            let address = *current;
            if address.is_null() {
                break 'next;
            }
            StackVisitor::visit_pointer(visitor, address);
        }
        current = current.add(1);
    }
}

impl Stack {
    /// This method combines set_marker_and_callback with pointer iteration, including
    /// background stacks. Callee-saved registers are pushed to the stack and then
    /// a word-aligned iteration of the stack is performed. Slot values are passed
    /// on to `visitor`. To be used for testing.
    pub unsafe fn iterate_pointers_for_testing(this: *mut Self, visitor: *mut StackVisitor) {
        Self::set_marker_and_callback(
            this,
            FunctionRef::new::<IteratePointersForTestingClosure, *mut IteratePointersForTestingClosure>(
                &mut IteratePointersForTestingClosure { this_: this, visitor },
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratePointersForTestingClosure {
    pub this_: *mut Stack,
    pub visitor: *mut StackVisitor,
}

impl IteratePointersForTestingClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        Stack::iterate_pointers_until_marker((*this).this_, (*this).visitor);
        Stack::iterate_background_stacks((*this).this_, (*this).visitor);
    }
}

rt::forward!(IteratePointersForTestingClosure as Call_2: call(this: *const Self) = Self::call);

impl Stack {
    /// Word-aligned iteration of the stack, starting at the `stack_marker`
    /// and going to the stack start. Slot values are passed on to `visitor`.
    pub unsafe fn iterate_pointers_until_marker(this: *const Self, visitor: *mut StackVisitor) {
        Self::iterate_pointers_in_segment(this, visitor, (*this).current_segment);
    }

    /// Word-aligned iteration of the stack, starting at the `stack_marker`
    /// and going to the given address. Slot values are passed on to `visitor`.
    pub unsafe fn iterate_pointers_from_address_until_marker(
        this: *const Self,
        visitor: *mut StackVisitor,
        address: *const rt::c_void,
    ) {
        rt::dcheck!(!address.is_null());
        // DCHECK(current_segment.Contains(address));
        let segment = StackSegment::with_stack_start(address, (*this).current_segment.top);
        Self::iterate_pointers_in_segment(this, visitor, segment);
    }

    pub unsafe fn iterate_pointers_in_segment(this: *const Self, visitor: *mut StackVisitor, segment: StackSegment) {
        // Temporarily stop checking MTE tags whilst scanning the stack (whilst V8
        // may not be tagging its portion of the stack, higher frames from the OS or
        // libc could be using stack tagging.)
        rt::object!(s = SuspendTagCheckingScope::construct());
        iterate_pointers_in_stack(visitor, &raw const segment);
        if (*this).scan_simulator_callback.is_some() {
            rt::known((*this).scan_simulator_callback)(visitor);
        }
    }

    /// Iterate just the background stacks, if any.
    pub unsafe fn iterate_background_stacks(this: *const Self, visitor: *mut StackVisitor) {
        // Temporarily stop checking MTE tags whilst scanning the stack (whilst V8
        // may not be tagging its portion of the stack, higher frames from the OS or
        // libc could be using stack tagging.)
        rt::object!(s = SuspendTagCheckingScope::construct());
        let mut begin = MapStackSegment::begin(&raw const (*this).background_stacks);
        let end = MapStackSegment::end(&raw const (*this).background_stacks);
        while ne_tree_const_iterator(begin, end) {
            let parts = MapConstIteratorStackSegment::deref(&raw const begin);
            let segment = &raw const (*parts).second;
            // All supported platforms should have their stack aligned to at least
            // sizeof(void*).
            let _cmp = cmp_eq_impl_u32(0, (*segment).top as usize & (size_of::<*mut rt::c_void>() - 1));
            rt::check!(_cmp, v8_fatal, c"0u == reinterpret_cast<uintptr_t>(segment.top) & (kMinStackAlignment - 1)");
            iterate_pointers_in_stack(visitor, segment);
            MapConstIteratorStackSegment::inc(&raw mut begin);
        }
    }

    #[inline(never)]
    pub unsafe fn trampoline_callback_helper(
        this: *mut Self,
        argument: *mut rt::c_void,
        callback: Option<unsafe fn(*mut Self, *mut rt::c_void, *const rt::c_void)>,
    ) {
        push_all_registers_and_iterate_stack(this, argument, callback);
        // TODO(chromium:1056170): Add support for SIMD and/or filtering.
    }
}
