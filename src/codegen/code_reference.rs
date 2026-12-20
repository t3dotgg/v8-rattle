// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/code-reference.cc, src/codegen/code-reference.h

use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::handles::handles::Handle;
use crate::src::objects::code::Code;
use crate::src::wasm::wasm_code_manager::WasmCode;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeOps {
    pub code: Handle<Code>,
}

impl CodeOps {
    #[inline]
    pub unsafe fn constant_pool(self) -> usize {
        Code::constant_pool(self.code.internal_op_arrow_const_e867b().op_arrow())
    }

    #[inline]
    pub unsafe fn instruction_start(self) -> usize {
        Code::instruction_start(self.code.internal_op_arrow_const_e867b().op_arrow())
    }

    #[inline]
    pub unsafe fn instruction_end(self) -> usize {
        Code::instruction_end(self.code.internal_op_arrow_const_e867b().op_arrow())
    }

    #[inline]
    pub unsafe fn instruction_size(self) -> i32 {
        Code::instruction_size(self.code.internal_op_arrow_const_e867b().op_arrow())
    }

    #[inline]
    pub unsafe fn relocation_start(self) -> *const u8 {
        Code::relocation_start(self.code.internal_op_arrow_const_e867b().op_arrow())
    }

    #[inline]
    pub unsafe fn relocation_end(self) -> *const u8 {
        Code::relocation_end(self.code.internal_op_arrow_const_e867b().op_arrow())
    }

    #[inline]
    pub unsafe fn relocation_size(self) -> i32 {
        Code::relocation_size(self.code.internal_op_arrow_const_e867b().op_arrow())
    }

    #[inline]
    pub unsafe fn code_comments(self) -> usize {
        Code::code_comments(self.code.internal_op_arrow_const_e867b().op_arrow())
    }

    #[inline]
    pub unsafe fn code_comments_size(self) -> i32 {
        Code::code_comments_size(self.code.internal_op_arrow_const_e867b().op_arrow())
    }

    #[inline]
    pub unsafe fn jump_table_info(self) -> usize {
        Code::jump_table_info(self.code.internal_op_arrow_const_e867b().op_arrow())
    }

    #[inline]
    pub unsafe fn jump_table_info_size(self) -> i32 {
        Code::jump_table_info_size(self.code.internal_op_arrow_const_e867b().op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeOps {
    pub code: *const WasmCode,
}

impl WasmCodeOps {
    #[inline]
    pub unsafe fn constant_pool(self) -> usize { WasmCode::constant_pool(self.code) }

    #[inline]
    pub unsafe fn instruction_start(self) -> usize { WasmCode::instructions(self.code).begin() as usize }

    #[inline]
    pub unsafe fn instruction_end(self) -> usize {
        WasmCode::instructions(self.code).begin().add(WasmCode::instructions(self.code).size()) as usize
    }

    #[inline]
    pub unsafe fn instruction_size(self) -> i32 { WasmCode::instructions(self.code).length() }

    #[inline]
    pub unsafe fn relocation_start(self) -> *const u8 { WasmCode::reloc_info(self.code).begin() }

    #[inline]
    pub unsafe fn relocation_end(self) -> *const u8 {
        WasmCode::reloc_info(self.code).begin().offset(WasmCode::reloc_info(self.code).length() as isize)
    }

    #[inline]
    pub unsafe fn relocation_size(self) -> i32 { WasmCode::reloc_info(self.code).length() }

    #[inline]
    pub unsafe fn code_comments(self) -> usize { WasmCode::code_comments(self.code) }

    #[inline]
    pub unsafe fn code_comments_size(self) -> i32 { WasmCode::code_comments_size(self.code) }

    #[inline]
    pub unsafe fn jump_table_info(self) -> usize { WasmCode::jump_table_info(self.code) }

    #[inline]
    pub unsafe fn jump_table_info_size(self) -> i32 { WasmCode::jump_table_info_size(self.code) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeDescOps {
    pub code_desc: *const CodeDesc,
}

impl CodeDescOps {
    #[inline]
    pub unsafe fn constant_pool(self) -> usize {
        self.instruction_start().wrapping_add((*self.code_desc).constant_pool_offset as usize)
    }

    #[inline]
    pub unsafe fn instruction_start(self) -> usize { (*self.code_desc).buffer as usize }

    #[inline]
    pub unsafe fn instruction_end(self) -> usize {
        self.instruction_start().wrapping_add((*self.code_desc).instr_size as usize)
    }

    #[inline]
    pub unsafe fn instruction_size(self) -> i32 { (*self.code_desc).instr_size }

    #[inline]
    pub unsafe fn relocation_start(self) -> *const u8 {
        (*self.code_desc).buffer.offset((*self.code_desc).reloc_offset as isize)
    }

    #[inline]
    pub unsafe fn relocation_end(self) -> *const u8 {
        (*self.code_desc).buffer.offset((*self.code_desc).buffer_size as isize)
    }

    #[inline]
    pub unsafe fn relocation_size(self) -> i32 { (*self.code_desc).reloc_size }

    #[inline]
    pub unsafe fn code_comments(self) -> usize {
        self.instruction_start().wrapping_add((*self.code_desc).code_comments_offset as usize)
    }

    #[inline]
    pub unsafe fn code_comments_size(self) -> i32 { (*self.code_desc).code_comments_size }

    #[inline]
    pub unsafe fn jump_table_info(self) -> usize {
        self.instruction_start().wrapping_add((*self.code_desc).jump_table_info_offset as usize)
    }

    #[inline]
    pub unsafe fn jump_table_info_size(self) -> i32 { (*self.code_desc).jump_table_info_size }
}

impl CodeReference {
    pub unsafe fn constant_pool(this: *const Self) -> usize {
        match (*this).kind_ {
            code_reference_kind::CODE => CodeOps { code: *(*this).code_() }.constant_pool(),
            code_reference_kind::WASM_CODE => WasmCodeOps { code: *(*this).wasm_code_() }.constant_pool(),
            code_reference_kind::CODE_DESC => CodeDescOps { code_desc: *(*this).code_desc_() }.constant_pool(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn instruction_start(this: *const Self) -> usize {
        match (*this).kind_ {
            code_reference_kind::CODE => CodeOps { code: *(*this).code_() }.instruction_start(),
            code_reference_kind::WASM_CODE => WasmCodeOps { code: *(*this).wasm_code_() }.instruction_start(),
            code_reference_kind::CODE_DESC => CodeDescOps { code_desc: *(*this).code_desc_() }.instruction_start(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn instruction_end(this: *const Self) -> usize {
        match (*this).kind_ {
            code_reference_kind::CODE => CodeOps { code: *(*this).code_() }.instruction_end(),
            code_reference_kind::WASM_CODE => WasmCodeOps { code: *(*this).wasm_code_() }.instruction_end(),
            code_reference_kind::CODE_DESC => CodeDescOps { code_desc: *(*this).code_desc_() }.instruction_end(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn instruction_size(this: *const Self) -> i32 {
        match (*this).kind_ {
            code_reference_kind::CODE => CodeOps { code: *(*this).code_() }.instruction_size(),
            code_reference_kind::WASM_CODE => WasmCodeOps { code: *(*this).wasm_code_() }.instruction_size(),
            code_reference_kind::CODE_DESC => CodeDescOps { code_desc: *(*this).code_desc_() }.instruction_size(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn relocation_start(this: *const Self) -> *const u8 {
        match (*this).kind_ {
            code_reference_kind::CODE => CodeOps { code: *(*this).code_() }.relocation_start(),
            code_reference_kind::WASM_CODE => WasmCodeOps { code: *(*this).wasm_code_() }.relocation_start(),
            code_reference_kind::CODE_DESC => CodeDescOps { code_desc: *(*this).code_desc_() }.relocation_start(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn relocation_end(this: *const Self) -> *const u8 {
        match (*this).kind_ {
            code_reference_kind::CODE => CodeOps { code: *(*this).code_() }.relocation_end(),
            code_reference_kind::WASM_CODE => WasmCodeOps { code: *(*this).wasm_code_() }.relocation_end(),
            code_reference_kind::CODE_DESC => CodeDescOps { code_desc: *(*this).code_desc_() }.relocation_end(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn relocation_size(this: *const Self) -> i32 {
        match (*this).kind_ {
            code_reference_kind::CODE => CodeOps { code: *(*this).code_() }.relocation_size(),
            code_reference_kind::WASM_CODE => WasmCodeOps { code: *(*this).wasm_code_() }.relocation_size(),
            code_reference_kind::CODE_DESC => CodeDescOps { code_desc: *(*this).code_desc_() }.relocation_size(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn code_comments(this: *const Self) -> usize {
        match (*this).kind_ {
            code_reference_kind::CODE => CodeOps { code: *(*this).code_() }.code_comments(),
            code_reference_kind::WASM_CODE => WasmCodeOps { code: *(*this).wasm_code_() }.code_comments(),
            code_reference_kind::CODE_DESC => CodeDescOps { code_desc: *(*this).code_desc_() }.code_comments(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn code_comments_size(this: *const Self) -> i32 {
        match (*this).kind_ {
            code_reference_kind::CODE => CodeOps { code: *(*this).code_() }.code_comments_size(),
            code_reference_kind::WASM_CODE => WasmCodeOps { code: *(*this).wasm_code_() }.code_comments_size(),
            code_reference_kind::CODE_DESC => CodeDescOps { code_desc: *(*this).code_desc_() }.code_comments_size(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn jump_table_info(this: *const Self) -> usize {
        match (*this).kind_ {
            code_reference_kind::CODE => CodeOps { code: *(*this).code_() }.jump_table_info(),
            code_reference_kind::WASM_CODE => WasmCodeOps { code: *(*this).wasm_code_() }.jump_table_info(),
            code_reference_kind::CODE_DESC => CodeDescOps { code_desc: *(*this).code_desc_() }.jump_table_info(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn jump_table_info_size(this: *const Self) -> i32 {
        match (*this).kind_ {
            code_reference_kind::CODE => CodeOps { code: *(*this).code_() }.jump_table_info_size(),
            code_reference_kind::WASM_CODE => WasmCodeOps { code: *(*this).wasm_code_() }.jump_table_info_size(),
            code_reference_kind::CODE_DESC => CodeDescOps { code_desc: *(*this).code_desc_() }.jump_table_info_size(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeReference {
    pub kind_: CodeReference_Kind,
    pub null_: *mut rt::c_void,
}

impl CodeReference {
    #[inline(always)]
    pub unsafe fn wasm_code_(&self) -> *mut *const WasmCode {
        (&raw const *self as *mut u8).add(8) as *mut *const WasmCode
    }

    #[inline(always)]
    pub unsafe fn code_desc_(&self) -> *mut *const CodeDesc {
        (&raw const *self as *mut u8).add(8) as *mut *const CodeDesc
    }

    #[inline(always)]
    pub unsafe fn code_(&self) -> *mut Handle<Code> { (&raw const *self as *mut u8).add(8) as *mut Handle<Code> }
}

impl CodeReference {
    #[inline]
    pub unsafe fn new() -> Self { Self { kind_: code_reference_kind::NONE, null_: std::ptr::null_mut::<rt::c_void>() } }

    #[inline]
    pub unsafe fn new_Handle_Code(code: Handle<Code>) -> Self {
        let mut this = Self { kind_: code_reference_kind::CODE, null_: std::ptr::null_mut::<rt::c_void>() };
        *this.code_() = code;
        this
    }
}

pub type CodeReference_Kind = i32;
pub mod code_reference_kind {
    pub const NONE: i32 = 0;
    pub const CODE: i32 = 1;
    pub const WASM_CODE: i32 = 2;
    pub const CODE_DESC: i32 = 3;
}
