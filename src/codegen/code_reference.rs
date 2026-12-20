// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/code-reference.cc, src/codegen/code-reference.h

use std::ptr;
use crate::src::base::logging::v8_fatal;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::handles::handles::Handle;
use crate::src::objects::code::Code;
use crate::src::wasm::wasm_code_manager::WasmCode;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeReference {
    pub kind: CodeReferenceKind,
    pub null: *mut rt::c_void,
}

impl CodeReference {
    #[inline(always)]
    pub unsafe fn wasm_code(&self) -> *mut *const WasmCode { &raw const self.null as *mut *const WasmCode }

    #[inline(always)]
    pub unsafe fn code_desc(&self) -> *mut *const CodeDesc { &raw const self.null as *mut *const CodeDesc }

    #[inline(always)]
    pub unsafe fn code(&self) -> *mut Handle<Code> { &raw const self.null as *mut Handle<Code> }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CodeReferenceKind {
    NONE,
    CODE,
    WASM_CODE,
    CODE_DESC,
}

impl CodeReference {
    #[inline]
    pub unsafe fn new() -> Self { Self { kind: CodeReferenceKind::NONE, null: ptr::null_mut() } }

    #[inline]
    pub unsafe fn with_code(code: Handle<Code>) -> Self {
        let mut this = Self { kind: CodeReferenceKind::CODE, null: ptr::null_mut() };
        *this.code() = code;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeOps {
    pub code: Handle<Code>,
}

impl CodeOps {
    #[inline]
    pub unsafe fn constant_pool(self) -> usize { Code::constant_pool(self.code.arrow().arrow()) }

    #[inline]
    pub unsafe fn instruction_start(self) -> usize { Code::instruction_start(self.code.arrow().arrow()) }

    #[inline]
    pub unsafe fn instruction_end(self) -> usize { Code::instruction_end(self.code.arrow().arrow()) }

    #[inline]
    pub unsafe fn instruction_size(self) -> i32 { Code::instruction_size(self.code.arrow().arrow()) }

    #[inline]
    pub unsafe fn relocation_start(self) -> *const u8 { Code::relocation_start(self.code.arrow().arrow()) }

    #[inline]
    pub unsafe fn relocation_end(self) -> *const u8 { Code::relocation_end(self.code.arrow().arrow()) }

    #[inline]
    pub unsafe fn relocation_size(self) -> i32 { Code::relocation_size(self.code.arrow().arrow()) }

    #[inline]
    pub unsafe fn code_comments(self) -> usize { Code::code_comments(self.code.arrow().arrow()) }

    #[inline]
    pub unsafe fn code_comments_size(self) -> i32 { Code::code_comments_size(self.code.arrow().arrow()) }

    #[inline]
    pub unsafe fn jump_table_info(self) -> usize { Code::jump_table_info(self.code.arrow().arrow()) }

    #[inline]
    pub unsafe fn jump_table_info_size(self) -> i32 { Code::jump_table_info_size(self.code.arrow().arrow()) }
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
        // DCHECK(!is_null());
        match (*this).kind {
            CodeReferenceKind::CODE => CodeOps { code: *(*this).code() }.constant_pool(),
            CodeReferenceKind::WASM_CODE => WasmCodeOps { code: *(*this).wasm_code() }.constant_pool(),
            CodeReferenceKind::CODE_DESC => CodeDescOps { code_desc: *(*this).code_desc() }.constant_pool(),
            _ => rt::fatal!(v8_fatal, c"unreachable code"),
        }
    }

    pub unsafe fn instruction_start(this: *const Self) -> usize {
        // DCHECK(!is_null());
        match (*this).kind {
            CodeReferenceKind::CODE => CodeOps { code: *(*this).code() }.instruction_start(),
            CodeReferenceKind::WASM_CODE => WasmCodeOps { code: *(*this).wasm_code() }.instruction_start(),
            CodeReferenceKind::CODE_DESC => CodeDescOps { code_desc: *(*this).code_desc() }.instruction_start(),
            _ => rt::fatal!(v8_fatal, c"unreachable code"),
        }
    }

    pub unsafe fn instruction_end(this: *const Self) -> usize {
        // DCHECK(!is_null());
        match (*this).kind {
            CodeReferenceKind::CODE => CodeOps { code: *(*this).code() }.instruction_end(),
            CodeReferenceKind::WASM_CODE => WasmCodeOps { code: *(*this).wasm_code() }.instruction_end(),
            CodeReferenceKind::CODE_DESC => CodeDescOps { code_desc: *(*this).code_desc() }.instruction_end(),
            _ => rt::fatal!(v8_fatal, c"unreachable code"),
        }
    }

    pub unsafe fn instruction_size(this: *const Self) -> i32 {
        // DCHECK(!is_null());
        match (*this).kind {
            CodeReferenceKind::CODE => CodeOps { code: *(*this).code() }.instruction_size(),
            CodeReferenceKind::WASM_CODE => WasmCodeOps { code: *(*this).wasm_code() }.instruction_size(),
            CodeReferenceKind::CODE_DESC => CodeDescOps { code_desc: *(*this).code_desc() }.instruction_size(),
            _ => rt::fatal!(v8_fatal, c"unreachable code"),
        }
    }

    pub unsafe fn relocation_start(this: *const Self) -> *const u8 {
        // DCHECK(!is_null());
        match (*this).kind {
            CodeReferenceKind::CODE => CodeOps { code: *(*this).code() }.relocation_start(),
            CodeReferenceKind::WASM_CODE => WasmCodeOps { code: *(*this).wasm_code() }.relocation_start(),
            CodeReferenceKind::CODE_DESC => CodeDescOps { code_desc: *(*this).code_desc() }.relocation_start(),
            _ => rt::fatal!(v8_fatal, c"unreachable code"),
        }
    }

    pub unsafe fn relocation_end(this: *const Self) -> *const u8 {
        // DCHECK(!is_null());
        match (*this).kind {
            CodeReferenceKind::CODE => CodeOps { code: *(*this).code() }.relocation_end(),
            CodeReferenceKind::WASM_CODE => WasmCodeOps { code: *(*this).wasm_code() }.relocation_end(),
            CodeReferenceKind::CODE_DESC => CodeDescOps { code_desc: *(*this).code_desc() }.relocation_end(),
            _ => rt::fatal!(v8_fatal, c"unreachable code"),
        }
    }

    pub unsafe fn relocation_size(this: *const Self) -> i32 {
        // DCHECK(!is_null());
        match (*this).kind {
            CodeReferenceKind::CODE => CodeOps { code: *(*this).code() }.relocation_size(),
            CodeReferenceKind::WASM_CODE => WasmCodeOps { code: *(*this).wasm_code() }.relocation_size(),
            CodeReferenceKind::CODE_DESC => CodeDescOps { code_desc: *(*this).code_desc() }.relocation_size(),
            _ => rt::fatal!(v8_fatal, c"unreachable code"),
        }
    }

    pub unsafe fn code_comments(this: *const Self) -> usize {
        // DCHECK(!is_null());
        match (*this).kind {
            CodeReferenceKind::CODE => CodeOps { code: *(*this).code() }.code_comments(),
            CodeReferenceKind::WASM_CODE => WasmCodeOps { code: *(*this).wasm_code() }.code_comments(),
            CodeReferenceKind::CODE_DESC => CodeDescOps { code_desc: *(*this).code_desc() }.code_comments(),
            _ => rt::fatal!(v8_fatal, c"unreachable code"),
        }
    }

    pub unsafe fn code_comments_size(this: *const Self) -> i32 {
        // DCHECK(!is_null());
        match (*this).kind {
            CodeReferenceKind::CODE => CodeOps { code: *(*this).code() }.code_comments_size(),
            CodeReferenceKind::WASM_CODE => WasmCodeOps { code: *(*this).wasm_code() }.code_comments_size(),
            CodeReferenceKind::CODE_DESC => CodeDescOps { code_desc: *(*this).code_desc() }.code_comments_size(),
            _ => rt::fatal!(v8_fatal, c"unreachable code"),
        }
    }

    pub unsafe fn jump_table_info(this: *const Self) -> usize {
        // DCHECK(!is_null());
        match (*this).kind {
            CodeReferenceKind::CODE => CodeOps { code: *(*this).code() }.jump_table_info(),
            CodeReferenceKind::WASM_CODE => WasmCodeOps { code: *(*this).wasm_code() }.jump_table_info(),
            CodeReferenceKind::CODE_DESC => CodeDescOps { code_desc: *(*this).code_desc() }.jump_table_info(),
            _ => rt::fatal!(v8_fatal, c"unreachable code"),
        }
    }

    pub unsafe fn jump_table_info_size(this: *const Self) -> i32 {
        // DCHECK(!is_null());
        match (*this).kind {
            CodeReferenceKind::CODE => CodeOps { code: *(*this).code() }.jump_table_info_size(),
            CodeReferenceKind::WASM_CODE => WasmCodeOps { code: *(*this).wasm_code() }.jump_table_info_size(),
            CodeReferenceKind::CODE_DESC => CodeDescOps { code_desc: *(*this).code_desc() }.jump_table_info_size(),
            _ => rt::fatal!(v8_fatal, c"unreachable code"),
        }
    }
}
