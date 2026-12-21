// Copyright 2007-2008 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/disasm.h

use std::ptr;
use crate::lib::array::array;
use rt::{Place as _, Ptr, Text as _};

/// Interface and default implementation for converting addresses and
/// register-numbers to text.  The default implementation is machine
/// specific.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameConverter {
    pub vptr: Ptr<rt::Table>,
    pub tmp_buffer: array<i8, 128>,
}

impl NameConverter {
    #[inline]
    pub unsafe fn construct(&self) { self.m().vptr = Ptr::new(rt::table!(NAME_CONVERTER_VTABLE)); }

    #[inline]
    pub unsafe fn destroy(&self) {}

    /// Given a root-register-relative offset, returns either a name or nullptr if
    /// none is found.
    /// TODO(jgruber,v8:7989): This is a temporary solution until we can preserve
    /// code comments through snapshotting.
    #[inline]
    pub unsafe fn root_relative_name(&self, offset: i32) -> Ptr<i8> { Ptr::null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameConverterVtable {
    pub destroy: unsafe fn(*mut NameConverter),
    pub delete: unsafe fn(*mut NameConverter),
    pub name_of_cpu_register: unsafe fn(*const NameConverter, i32) -> *const i8,
    pub name_of_byte_cpu_register: unsafe fn(*const NameConverter, i32) -> *const i8,
    pub name_of_xmm_register: unsafe fn(*const NameConverter, i32) -> *const i8,
    pub name_of_address: unsafe fn(*const NameConverter, *mut u8) -> *const i8,
    pub name_of_constant: unsafe fn(*const NameConverter, *mut u8) -> *const i8,
    pub name_in_code: unsafe fn(*const NameConverter, *mut u8) -> *const i8,
    pub root_relative_name: unsafe fn(*const NameConverter, i32) -> *const i8,
}

pub static NAME_CONVERTER_VTABLE: rt::Const<(rt::VTable<NameConverterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: NameConverterVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        name_of_cpu_register: |p0, p1| unsafe { (*p0).name_of_cpu_register(p1).raw() as *const i8 },
        name_of_byte_cpu_register: |p0, p1| unsafe { (*p0).name_of_byte_cpu_register(p1).raw() as *const i8 },
        name_of_xmm_register: |p0, p1| unsafe { (*p0).name_of_xmm_register(p1).raw() as *const i8 },
        name_of_address: |p0, p1| unsafe { (*p0).name_of_address(Ptr::new(p1)).raw() as *const i8 },
        name_of_constant: |p0, p1| unsafe { (*p0).name_of_constant(Ptr::new(p1)).raw() as *const i8 },
        name_in_code: |p0, p1| unsafe { (*p0).name_in_code(Ptr::new(p1)).raw() as *const i8 },
        root_relative_name: |p0, p1| unsafe { (*p0).root_relative_name(p1).raw() as *const i8 },
    },
},));

/// A generic Disassembler interface
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Disassembler {
    pub converter: Ptr<NameConverter>,
    pub unimplemented_opcode_action: UnimplementedOpcodeAction,
    pub hit_unimplemented_opcode: bool,
}

#[repr(i8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UnimplementedOpcodeAction {
    ContinueOnUnimplementedOpcode,
    AbortOnUnimplementedOpcode,
}

impl Disassembler {
    /// Caller deallocates converter.
    #[inline]
    pub unsafe fn new(converter: Ptr<NameConverter>, unimplemented_opcode_action: UnimplementedOpcodeAction) -> Self {
        Self { converter, unimplemented_opcode_action, hit_unimplemented_opcode: false }
    }

    #[inline]
    pub unsafe fn unimplemented_opcode_action(&self) -> UnimplementedOpcodeAction { self.unimplemented_opcode_action }
}
