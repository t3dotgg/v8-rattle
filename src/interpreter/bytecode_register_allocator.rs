// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-register-allocator.h

use crate::src::base::logging::check_eq;
use crate::src::interpreter::bytecode_register::{Register, RegisterList};
use crate::src::interpreter::bytecode_register_optimizer::BytecodeRegisterOptimizer;

/// A class that allows the allocation of contiguous temporary registers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocator {
    pub next_register_index: i32,
    pub max_register_count: i32,
    pub observer: *mut BytecodeRegisterAllocatorObserver,
}

/// Enables observation of register allocation and free events.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocatorObserver {
    pub vptr: *const rt::Table,
}

impl BytecodeRegisterAllocatorObserver {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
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
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const BYTECODE_REGISTER_ALLOCATOR_OBSERVER_VTABLE.0.0.slots as *const rt::Table }
    }
}

pub static BYTECODE_REGISTER_ALLOCATOR_OBSERVER_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterAllocatorObserverVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeRegisterAllocatorObserverVtable {
        destroy: BytecodeRegisterAllocatorObserver::destroy,
        delete: |p0| unsafe {
            BytecodeRegisterAllocatorObserver::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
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
        Self {
            next_register_index: start_index,
            max_register_count: start_index,
            observer: std::ptr::null_mut::<BytecodeRegisterAllocatorObserver>(),
        }
    }

    /// Returns a new register.
    #[inline]
    pub unsafe fn new_register(this: *mut Self) -> Register {
        let v = (*this).next_register_index;
        (*this).next_register_index = v.wrapping_add(1);
        let reg = Register::new(v);
        (*this).max_register_count = (*this).next_register_index.max((*this).max_register_count);
        if !(*this).observer.is_null() {
            BytecodeRegisterOptimizer::register_allocate_event((*this).observer as *mut BytecodeRegisterOptimizer, reg);
        }
        reg
    }

    /// Returns a consecutive list of |count| new registers.
    #[inline]
    pub unsafe fn new_register_list(this: *mut Self, count: i32) -> RegisterList {
        let reg_list = RegisterList::with_first_reg_index((*this).next_register_index, count);
        (*this).next_register_index = (*this).next_register_index.wrapping_add(count);
        (*this).max_register_count = (*this).next_register_index.max((*this).max_register_count);
        if !(*this).observer.is_null() {
            BytecodeRegisterOptimizer::register_list_allocate_event(
                (*this).observer as *mut BytecodeRegisterOptimizer,
                reg_list,
            );
        }
        reg_list
    }

    /// Returns a growable register list.
    #[inline]
    pub unsafe fn new_growable_register_list(this: *mut Self) -> RegisterList {
        let reg_list = RegisterList::with_first_reg_index((*this).next_register_index, 0);
        reg_list
    }

    /// Appends a new register to |reg_list| increasing it's count by one and
    /// returning the register added.
    ///
    /// Note: no other new registers must be currently allocated since the register
    /// list was originally allocated.
    #[inline]
    pub unsafe fn grow_register_list(this: *mut Self, reg_list: *mut RegisterList) -> Register {
        let reg = Self::new_register(this);
        RegisterList::increment_register_count(reg_list);
        // If the following CHECK fails then a register was allocated (and not
        // freed) between the creation of the RegisterList and this call to add a
        // Register.
        check_eq!(
            reg.index(),
            (*reg_list).last_register().index(),
            c"reg.index() == reg_list->last_register().index()"
        );
        reg
    }

    /// Release all registers above |register_index|.
    #[inline]
    pub unsafe fn release_registers(this: *mut Self, register_index: i32) {
        let count = (*this).next_register_index.wrapping_sub(register_index);
        (*this).next_register_index = register_index;
        if !(*this).observer.is_null() {
            BytecodeRegisterOptimizer::register_list_free_event(
                (*this).observer as *mut BytecodeRegisterOptimizer,
                RegisterList::with_first_reg_index(register_index, count),
            );
        }
    }

    /// Release last allocated register
    #[inline]
    pub unsafe fn release_register(this: *mut Self, reg: Register) {
        if !(*this).observer.is_null() {
            BytecodeRegisterOptimizer::register_free_event((*this).observer as *mut BytecodeRegisterOptimizer, reg);
        }
        (*this).next_register_index = (*this).next_register_index.wrapping_sub(1);
    }

    /// Returns true if the register |reg| is a live register.
    #[inline]
    pub unsafe fn register_is_live(this: *const Self, reg: Register) -> bool {
        reg.index() < (*this).next_register_index
    }

    /// Returns a register list for all currently live registers.
    #[inline]
    pub unsafe fn all_live_registers(this: *const Self) -> RegisterList {
        RegisterList::with_first_reg_index(0, Self::next_register_index(this))
    }

    #[inline]
    pub unsafe fn set_observer(this: *mut Self, observer: *mut BytecodeRegisterAllocatorObserver) {
        (*this).observer = observer;
    }

    #[inline]
    pub unsafe fn next_register_index(this: *const Self) -> i32 { (*this).next_register_index }

    #[inline]
    pub unsafe fn maximum_register_count(this: *const Self) -> i32 { (*this).max_register_count }
}
