// Copyright 2007-2008 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/disasm.h

use crate::lib::array::__Cr_array_b7f31;

/// Interface and default implementation for converting addresses and
/// register-numbers to text.  The default implementation is machine
/// specific.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameConverter_vtable {
    pub destroy: unsafe fn(*mut NameConverter),
    pub delete: unsafe fn(*mut NameConverter),
    pub NameOfCPURegister: unsafe fn(*const NameConverter, i32) -> *const i8,
    pub NameOfByteCPURegister: unsafe fn(*const NameConverter, i32) -> *const i8,
    pub NameOfXMMRegister: unsafe fn(*const NameConverter, i32) -> *const i8,
    pub NameOfAddress: unsafe fn(*const NameConverter, *mut u8) -> *const i8,
    pub NameOfConstant: unsafe fn(*const NameConverter, *mut u8) -> *const i8,
    pub NameInCode: unsafe fn(*const NameConverter, *mut u8) -> *const i8,
    pub RootRelativeName: unsafe fn(*const NameConverter, i32) -> *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameConverter {
    pub vptr: *const rt::Table,
    pub tmp_buffer_: __Cr_array_b7f31<i8, 128>,
}

pub static NameConverter_VTABLE: rt::Const<(rt::VTable<NameConverter_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NameConverter_vtable {
        destroy: NameConverter::dtor,
        delete: |p0| unsafe {
            NameConverter::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        NameOfCPURegister: NameConverter::NameOfCPURegister,
        NameOfByteCPURegister: NameConverter::NameOfByteCPURegister,
        NameOfXMMRegister: NameConverter::NameOfXMMRegister,
        NameOfAddress: NameConverter::NameOfAddress,
        NameOfConstant: NameConverter::NameOfConstant,
        NameInCode: NameConverter::NameInCode,
        RootRelativeName: NameConverter::RootRelativeName,
    },
},));

impl NameConverter {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = &raw const NameConverter_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    /// Given a root-register-relative offset, returns either a name or nullptr if
    /// none is found.
    /// TODO(jgruber,v8:7989): This is a temporary solution until we can preserve
    /// code comments through snapshotting.
    #[inline]
    pub unsafe fn RootRelativeName(this: *const Self, offset: i32) -> *const i8 { std::ptr::null::<i8>() }
}

/// A generic Disassembler interface
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Disassembler {
    pub converter_: *const NameConverter,
    pub unimplemented_opcode_action_: Disassembler_UnimplementedOpcodeAction,
    pub hit_unimplemented_opcode_: bool,
}

pub type Disassembler_UnimplementedOpcodeAction = i8;
impl Disassembler {
    pub const kContinueOnUnimplementedOpcode: Disassembler_UnimplementedOpcodeAction = 0;
    pub const kAbortOnUnimplementedOpcode: Disassembler_UnimplementedOpcodeAction = 1;

    /// Caller deallocates converter.
    #[inline]
    pub unsafe fn new(
        converter: *const NameConverter,
        unimplemented_opcode_action: Disassembler_UnimplementedOpcodeAction,
    ) -> Self {
        Self {
            converter_: converter,
            unimplemented_opcode_action_: unimplemented_opcode_action,
            hit_unimplemented_opcode_: false,
        }
    }

    #[inline]
    pub unsafe fn unimplemented_opcode_action(this: *const Self) -> Disassembler_UnimplementedOpcodeAction {
        (*this).unimplemented_opcode_action_
    }
}
