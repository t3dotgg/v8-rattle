// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-register-allocator.h

use std::ptr;
use crate::src::base::logging::check_eq;
use crate::src::interpreter::bytecode_register::{Register, RegisterList};
use crate::src::interpreter::bytecode_register_optimizer::BytecodeRegisterOptimizer;
use rt::{Place as _, Ptr, Text as _};

/// A class that allows the allocation of contiguous temporary registers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocator {
    pub next_register_index: i32,
    pub max_register_count: i32,
    pub observer: Ptr<BytecodeRegisterAllocatorObserver>,
}

/// Enables observation of register allocation and free events.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocatorObserver {
    pub vptr: Ptr<rt::Table>,
}

impl BytecodeRegisterAllocatorObserver {
    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocatorObserverVtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterAllocatorObserver),
    pub delete: unsafe fn(*mut BytecodeRegisterAllocatorObserver),
    pub register_allocate_event: unsafe fn(*mut BytecodeRegisterAllocatorObserver, u32),
    pub register_list_allocate_event: unsafe fn(*mut BytecodeRegisterAllocatorObserver, usize),
    pub register_list_free_event: unsafe fn(*mut BytecodeRegisterAllocatorObserver, usize),
    pub register_free_event: unsafe fn(*mut BytecodeRegisterAllocatorObserver, u32),
}

impl BytecodeRegisterAllocatorObserver {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(BYTECODE_REGISTER_ALLOCATOR_OBSERVER_VTABLE)) } }
}

pub static BYTECODE_REGISTER_ALLOCATOR_OBSERVER_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterAllocatorObserverVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BytecodeRegisterAllocatorObserverVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        register_allocate_event: |p0, p1| rt::pure_virtual(),
        register_list_allocate_event: |p0, p1| rt::pure_virtual(),
        register_list_free_event: |p0, p1| rt::pure_virtual(),
        register_free_event: |p0, p1| rt::pure_virtual(),
    },
},));

impl BytecodeRegisterAllocator {
    #[inline]
    pub unsafe fn new(start_index: i32) -> Self {
        Self { next_register_index: start_index, max_register_count: start_index, observer: Ptr::null() }
    }

    /// Returns a new register.
    #[inline]
    pub unsafe fn new_register(&self) -> Register {
        let v = self.next_register_index;
        self.m().next_register_index = v.wrapping_add(1);
        let reg = Register::new(v);
        self.m().max_register_count = self.next_register_index.max(self.max_register_count);
        if !self.observer.is_null() {
            self.observer.cast::<BytecodeRegisterOptimizer>().register_allocate_event(reg);
        }
        reg
    }

    /// Returns a consecutive list of |count| new registers.
    #[inline]
    pub unsafe fn new_register_list(&self, count: i32) -> RegisterList {
        let reg_list = RegisterList::with_first_reg_index(self.next_register_index, count);
        self.m().next_register_index = self.next_register_index.wrapping_add(count);
        self.m().max_register_count = self.next_register_index.max(self.max_register_count);
        if !self.observer.is_null() {
            self.observer.cast::<BytecodeRegisterOptimizer>().register_list_allocate_event(reg_list);
        }
        reg_list
    }

    /// Returns a growable register list.
    #[inline]
    pub unsafe fn new_growable_register_list(&self) -> RegisterList {
        let reg_list = RegisterList::with_first_reg_index(self.next_register_index, 0);
        reg_list
    }

    /// Appends a new register to |reg_list| increasing it's count by one and
    /// returning the register added.
    ///
    /// Note: no other new registers must be currently allocated since the register
    /// list was originally allocated.
    #[inline]
    pub unsafe fn grow_register_list(&self, reg_list: Ptr<RegisterList>) -> Register {
        let reg = self.new_register();
        reg_list.increment_register_count();
        // If the following CHECK fails then a register was allocated (and not
        // freed) between the creation of the RegisterList and this call to add a
        // Register.
        check_eq!(reg.index(), reg_list.last_register().index(), c"reg.index() == reg_list->last_register().index()");
        reg
    }

    /// Release all registers above |register_index|.
    #[inline]
    pub unsafe fn release_registers(&self, register_index: i32) {
        let count = self.next_register_index.wrapping_sub(register_index);
        self.m().next_register_index = register_index;
        if !self.observer.is_null() {
            self.observer
                .cast::<BytecodeRegisterOptimizer>()
                .register_list_free_event(RegisterList::with_first_reg_index(register_index, count));
        }
    }

    /// Release last allocated register
    #[inline]
    pub unsafe fn release_register(&self, reg: Register) {
        rt::dcheck!(self.next_register_index.wrapping_sub(1) == reg.index());
        if !self.observer.is_null() {
            self.observer.cast::<BytecodeRegisterOptimizer>().register_free_event(reg);
        }
        self.m().next_register_index = self.next_register_index.wrapping_sub(1);
    }

    /// Returns true if the register |reg| is a live register.
    #[inline]
    pub unsafe fn register_is_live(&self, reg: Register) -> bool { reg.index() < self.next_register_index }

    /// Returns a register list for all currently live registers.
    #[inline]
    pub unsafe fn all_live_registers(&self) -> RegisterList {
        RegisterList::with_first_reg_index(0, self.next_register_index())
    }

    #[inline]
    pub unsafe fn set_observer(&self, observer: Ptr<BytecodeRegisterAllocatorObserver>) {
        self.m().observer = observer;
    }

    #[inline]
    pub unsafe fn next_register_index(&self) -> i32 { self.next_register_index }

    #[inline]
    pub unsafe fn maximum_register_count(&self) -> i32 { self.max_register_count }
}
