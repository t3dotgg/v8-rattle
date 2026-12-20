// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-register-allocator.h

use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::interpreter::bytecode_register::{Register, RegisterList};
use crate::src::interpreter::bytecode_register_optimizer::BytecodeRegisterOptimizer;

/// A class that allows the allocation of contiguous temporary registers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocator {
    pub next_register_index_: i32,
    pub max_register_count_: i32,
    pub observer_: *mut BytecodeRegisterAllocator_Observer,
}

/// Enables observation of register allocation and free events.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocator_Observer_vtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterAllocator_Observer),
    pub delete: unsafe fn(*mut BytecodeRegisterAllocator_Observer),
    pub RegisterAllocateEvent: unsafe fn(*mut BytecodeRegisterAllocator_Observer, u32),
    pub RegisterListAllocateEvent: unsafe fn(*mut BytecodeRegisterAllocator_Observer, usize),
    pub RegisterListFreeEvent: unsafe fn(*mut BytecodeRegisterAllocator_Observer, usize),
    pub RegisterFreeEvent: unsafe fn(*mut BytecodeRegisterAllocator_Observer, u32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocator_Observer {
    pub vptr: *const rt::Table,
}

pub static BytecodeRegisterAllocator_Observer_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterAllocator_Observer_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeRegisterAllocator_Observer_vtable {
        destroy: BytecodeRegisterAllocator_Observer::dtor,
        delete: |p0| unsafe {
            BytecodeRegisterAllocator_Observer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RegisterAllocateEvent: |p0, p1| rt::pure_virtual(),
        RegisterListAllocateEvent: |p0, p1| rt::pure_virtual(),
        RegisterListFreeEvent: |p0, p1| rt::pure_virtual(),
        RegisterFreeEvent: |p0, p1| rt::pure_virtual(),
    },
},));

impl BytecodeRegisterAllocator_Observer {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const BytecodeRegisterAllocator_Observer_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl BytecodeRegisterAllocator {
    #[inline]
    pub unsafe fn new(start_index: i32) -> Self {
        Self {
            next_register_index_: start_index,
            max_register_count_: start_index,
            observer_: std::ptr::null_mut::<BytecodeRegisterAllocator_Observer>(),
        }
    }

    /// Returns a new register.
    #[inline]
    pub unsafe fn NewRegister(this: *mut Self) -> Register {
        let v_1 = (*this).next_register_index_;
        (*this).next_register_index_ = v_1.wrapping_add(1);
        let reg = Register::new(v_1);
        (*this).max_register_count_ = (*this).next_register_index_.max((*this).max_register_count_);
        if !(*this).observer_.is_null() {
            BytecodeRegisterOptimizer::RegisterAllocateEvent((*this).observer_ as *mut BytecodeRegisterOptimizer, reg);
        }
        reg
    }

    /// Returns a consecutive list of |count| new registers.
    #[inline]
    pub unsafe fn NewRegisterList(this: *mut Self, count: i32) -> RegisterList {
        let reg_list = RegisterList::new_i32((*this).next_register_index_, count);
        (*this).next_register_index_ = (*this).next_register_index_.wrapping_add(count);
        (*this).max_register_count_ = (*this).next_register_index_.max((*this).max_register_count_);
        if !(*this).observer_.is_null() {
            BytecodeRegisterOptimizer::RegisterListAllocateEvent(
                (*this).observer_ as *mut BytecodeRegisterOptimizer,
                reg_list,
            );
        }
        reg_list
    }

    /// Returns a growable register list.
    #[inline]
    pub unsafe fn NewGrowableRegisterList(this: *mut Self) -> RegisterList {
        let reg_list = RegisterList::new_i32((*this).next_register_index_, 0);
        reg_list
    }

    /// Appends a new register to |reg_list| increasing it's count by one and
    /// returning the register added.
    ///
    /// Note: no other new registers must be currently allocated since the register
    /// list was originally allocated.
    #[inline]
    pub unsafe fn GrowRegisterList(this: *mut Self, reg_list: *mut RegisterList) -> Register {
        let reg = Self::NewRegister(this);
        RegisterList::IncrementRegisterCount(reg_list);
        // If the following CHECK fails then a register was allocated (and not
        // freed) between the creation of the RegisterList and this call to add a
        // Register.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(reg.index(), (*reg_list).last_register().index());
        rt::check!(_cmp, V8_Fatal, c"reg.index() == reg_list->last_register().index()");
        reg
    }

    /// Release all registers above |register_index|.
    #[inline]
    pub unsafe fn ReleaseRegisters(this: *mut Self, register_index: i32) {
        let count = (*this).next_register_index_.wrapping_sub(register_index);
        (*this).next_register_index_ = register_index;
        if !(*this).observer_.is_null() {
            BytecodeRegisterOptimizer::RegisterListFreeEvent(
                (*this).observer_ as *mut BytecodeRegisterOptimizer,
                RegisterList::new_i32(register_index, count),
            );
        }
    }

    /// Release last allocated register
    #[inline]
    pub unsafe fn ReleaseRegister(this: *mut Self, reg: Register) {
        if !(*this).observer_.is_null() {
            BytecodeRegisterOptimizer::RegisterFreeEvent((*this).observer_ as *mut BytecodeRegisterOptimizer, reg);
        }
        (*this).next_register_index_ = (*this).next_register_index_.wrapping_sub(1);
    }

    /// Returns true if the register |reg| is a live register.
    #[inline]
    pub unsafe fn RegisterIsLive(this: *const Self, reg: Register) -> bool {
        reg.index() < (*this).next_register_index_
    }

    /// Returns a register list for all currently live registers.
    #[inline]
    pub unsafe fn AllLiveRegisters(this: *const Self) -> RegisterList {
        RegisterList::new_i32(0, Self::next_register_index(this))
    }

    #[inline]
    pub unsafe fn set_observer(this: *mut Self, observer: *mut BytecodeRegisterAllocator_Observer) {
        (*this).observer_ = observer;
    }

    #[inline]
    pub unsafe fn next_register_index(this: *const Self) -> i32 { (*this).next_register_index_ }

    #[inline]
    pub unsafe fn maximum_register_count(this: *const Self) -> i32 { (*this).max_register_count_ }
}
