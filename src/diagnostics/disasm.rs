// Copyright 2007-2008 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/disasm.h

use crate::lib::array::array;

/// Interface and default implementation for converting addresses and
/// register-numbers to text.  The default implementation is machine
/// specific.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameConverter {
    pub vptr: *const rt::Table,
    pub tmp_buffer: array<i8, 128>,
}

impl NameConverter {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = &raw const NAME_CONVERTER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    /// Given a root-register-relative offset, returns either a name or nullptr if
    /// none is found.
    /// TODO(jgruber,v8:7989): This is a temporary solution until we can preserve
    /// code comments through snapshotting.
    #[inline]
    pub unsafe fn root_relative_name(this: *const Self, offset: i32) -> *const i8 { std::ptr::null::<i8>() }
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
    type_info: std::ptr::null(),
    slots: NameConverterVtable {
        destroy: NameConverter::destroy,
        delete: |p0| unsafe {
            NameConverter::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name_of_cpu_register: NameConverter::name_of_cpu_register,
        name_of_byte_cpu_register: NameConverter::name_of_byte_cpu_register,
        name_of_xmm_register: NameConverter::name_of_xmm_register,
        name_of_address: NameConverter::name_of_address,
        name_of_constant: NameConverter::name_of_constant,
        name_in_code: NameConverter::name_in_code,
        root_relative_name: NameConverter::root_relative_name,
    },
},));

/// A generic Disassembler interface
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Disassembler {
    pub converter: *const NameConverter,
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
    pub unsafe fn new(converter: *const NameConverter, unimplemented_opcode_action: UnimplementedOpcodeAction) -> Self {
        Self { converter, unimplemented_opcode_action, hit_unimplemented_opcode: false }
    }

    #[inline]
    pub unsafe fn unimplemented_opcode_action(this: *const Self) -> UnimplementedOpcodeAction {
        (*this).unimplemented_opcode_action
    }
}
