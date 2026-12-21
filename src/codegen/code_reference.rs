// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/code-reference.cc, src/codegen/code-reference.h

use crate::src::base::logging::v8_fatal;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::code::Code;
use crate::src::wasm::wasm_code_manager::WasmCode;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeReference {
    pub kind: CodeReferenceKind,
    pub null: Ptr<rt::c_void>,
}

impl CodeReference {
    #[inline(always)]
    pub unsafe fn wasm_code(&self) -> Ptr<Ptr<WasmCode>> { Ptr::new(&raw const self.null as *mut Ptr<WasmCode>) }

    #[inline(always)]
    pub unsafe fn code_desc(&self) -> Ptr<Ptr<CodeDesc>> { Ptr::new(&raw const self.null as *mut Ptr<CodeDesc>) }

    #[inline(always)]
    pub unsafe fn code(&self) -> Ptr<Handle_2<Code>> { Ptr::new(&raw const self.null as *mut Handle_2<Code>) }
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
    pub unsafe fn new() -> Self { Self { kind: CodeReferenceKind::NONE, null: Ptr::null() } }

    #[inline]
    pub unsafe fn with_code(code: Handle_2<Code>) -> Self {
        let this = Self { kind: CodeReferenceKind::CODE, null: Ptr::null() };
        *this.code().m() = code;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeOps {
    pub code: Handle_2<Code>,
}

impl CodeOps {
    #[inline]
    pub unsafe fn constant_pool(self) -> usize { self.code.constant_pool() }

    #[inline]
    pub unsafe fn instruction_start(self) -> usize { self.code.instruction_start() }

    #[inline]
    pub unsafe fn instruction_end(self) -> usize { self.code.instruction_end() }

    #[inline]
    pub unsafe fn instruction_size(self) -> i32 { self.code.instruction_size() }

    #[inline]
    pub unsafe fn relocation_start(self) -> Ptr<u8> { self.code.relocation_start() }

    #[inline]
    pub unsafe fn relocation_end(self) -> Ptr<u8> { self.code.relocation_end() }

    #[inline]
    pub unsafe fn relocation_size(self) -> i32 { self.code.relocation_size() }

    #[inline]
    pub unsafe fn code_comments(self) -> usize { self.code.code_comments() }

    #[inline]
    pub unsafe fn code_comments_size(self) -> i32 { self.code.code_comments_size() }

    #[inline]
    pub unsafe fn jump_table_info(self) -> usize { self.code.jump_table_info() }

    #[inline]
    pub unsafe fn jump_table_info_size(self) -> i32 { self.code.jump_table_info_size() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeOps {
    pub code: Ptr<WasmCode>,
}

impl WasmCodeOps {
    #[inline]
    pub unsafe fn constant_pool(self) -> usize { self.code.constant_pool() }

    #[inline]
    pub unsafe fn instruction_start(self) -> usize { self.code.instructions().begin().raw() as usize }

    #[inline]
    pub unsafe fn instruction_end(self) -> usize {
        self.code.instructions().begin().add(self.code.instructions().size()).raw() as usize
    }

    #[inline]
    pub unsafe fn instruction_size(self) -> i32 { self.code.instructions().length() }

    #[inline]
    pub unsafe fn relocation_start(self) -> Ptr<u8> { self.code.reloc_info().begin() }

    #[inline]
    pub unsafe fn relocation_end(self) -> Ptr<u8> {
        self.code.reloc_info().begin().offset(self.code.reloc_info().length() as isize)
    }

    #[inline]
    pub unsafe fn relocation_size(self) -> i32 { self.code.reloc_info().length() }

    #[inline]
    pub unsafe fn code_comments(self) -> usize { self.code.code_comments() }

    #[inline]
    pub unsafe fn code_comments_size(self) -> i32 { self.code.code_comments_size() }

    #[inline]
    pub unsafe fn jump_table_info(self) -> usize { self.code.jump_table_info() }

    #[inline]
    pub unsafe fn jump_table_info_size(self) -> i32 { self.code.jump_table_info_size() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeDescOps {
    pub code_desc: Ptr<CodeDesc>,
}

impl CodeDescOps {
    #[inline]
    pub unsafe fn constant_pool(self) -> usize {
        self.instruction_start().wrapping_add(self.code_desc.constant_pool_offset as usize)
    }

    #[inline]
    pub unsafe fn instruction_start(self) -> usize { self.code_desc.buffer.raw() as usize }

    #[inline]
    pub unsafe fn instruction_end(self) -> usize {
        self.instruction_start().wrapping_add(self.code_desc.instr_size as usize)
    }

    #[inline]
    pub unsafe fn instruction_size(self) -> i32 { self.code_desc.instr_size }

    #[inline]
    pub unsafe fn relocation_start(self) -> Ptr<u8> {
        self.code_desc.buffer.offset(self.code_desc.reloc_offset as isize)
    }

    #[inline]
    pub unsafe fn relocation_end(self) -> Ptr<u8> { self.code_desc.buffer.offset(self.code_desc.buffer_size as isize) }

    #[inline]
    pub unsafe fn relocation_size(self) -> i32 { self.code_desc.reloc_size }

    #[inline]
    pub unsafe fn code_comments(self) -> usize {
        self.instruction_start().wrapping_add(self.code_desc.code_comments_offset as usize)
    }

    #[inline]
    pub unsafe fn code_comments_size(self) -> i32 { self.code_desc.code_comments_size }

    #[inline]
    pub unsafe fn jump_table_info(self) -> usize {
        self.instruction_start().wrapping_add(self.code_desc.jump_table_info_offset as usize)
    }

    #[inline]
    pub unsafe fn jump_table_info_size(self) -> i32 { self.code_desc.jump_table_info_size }
}

impl CodeReference {
    pub unsafe fn constant_pool(&self) -> usize {
        // DCHECK(!is_null());
        match self.kind {
            CodeReferenceKind::CODE => CodeOps { code: *self.code() }.constant_pool(),
            CodeReferenceKind::WASM_CODE => WasmCodeOps { code: *self.wasm_code() }.constant_pool(),
            CodeReferenceKind::CODE_DESC => CodeDescOps { code_desc: *self.code_desc() }.constant_pool(),
            _ => rt::fatal!(v8_fatal, c"unreachable code"),
        }
    }

    pub unsafe fn instruction_start(&self) -> usize {
        // DCHECK(!is_null());
        match self.kind {
            CodeReferenceKind::CODE => CodeOps { code: *self.code() }.instruction_start(),
            CodeReferenceKind::WASM_CODE => WasmCodeOps { code: *self.wasm_code() }.instruction_start(),
            CodeReferenceKind::CODE_DESC => CodeDescOps { code_desc: *self.code_desc() }.instruction_start(),
            _ => rt::fatal!(v8_fatal, c"unreachable code"),
        }
    }

    pub unsafe fn instruction_end(&self) -> usize {
        // DCHECK(!is_null());
        match self.kind {
            CodeReferenceKind::CODE => CodeOps { code: *self.code() }.instruction_end(),
            CodeReferenceKind::WASM_CODE => WasmCodeOps { code: *self.wasm_code() }.instruction_end(),
            CodeReferenceKind::CODE_DESC => CodeDescOps { code_desc: *self.code_desc() }.instruction_end(),
            _ => rt::fatal!(v8_fatal, c"unreachable code"),
        }
    }

    pub unsafe fn instruction_size(&self) -> i32 {
        // DCHECK(!is_null());
        match self.kind {
            CodeReferenceKind::CODE => CodeOps { code: *self.code() }.instruction_size(),
            CodeReferenceKind::WASM_CODE => WasmCodeOps { code: *self.wasm_code() }.instruction_size(),
            CodeReferenceKind::CODE_DESC => CodeDescOps { code_desc: *self.code_desc() }.instruction_size(),
            _ => rt::fatal!(v8_fatal, c"unreachable code"),
        }
    }

    pub unsafe fn relocation_start(&self) -> Ptr<u8> {
        // DCHECK(!is_null());
        match self.kind {
            CodeReferenceKind::CODE => CodeOps { code: *self.code() }.relocation_start(),
            CodeReferenceKind::WASM_CODE => WasmCodeOps { code: *self.wasm_code() }.relocation_start(),
            CodeReferenceKind::CODE_DESC => CodeDescOps { code_desc: *self.code_desc() }.relocation_start(),
            _ => rt::fatal!(v8_fatal, c"unreachable code"),
        }
    }

    pub unsafe fn relocation_end(&self) -> Ptr<u8> {
        // DCHECK(!is_null());
        match self.kind {
            CodeReferenceKind::CODE => CodeOps { code: *self.code() }.relocation_end(),
            CodeReferenceKind::WASM_CODE => WasmCodeOps { code: *self.wasm_code() }.relocation_end(),
            CodeReferenceKind::CODE_DESC => CodeDescOps { code_desc: *self.code_desc() }.relocation_end(),
            _ => rt::fatal!(v8_fatal, c"unreachable code"),
        }
    }

    pub unsafe fn relocation_size(&self) -> i32 {
        // DCHECK(!is_null());
        match self.kind {
            CodeReferenceKind::CODE => CodeOps { code: *self.code() }.relocation_size(),
            CodeReferenceKind::WASM_CODE => WasmCodeOps { code: *self.wasm_code() }.relocation_size(),
            CodeReferenceKind::CODE_DESC => CodeDescOps { code_desc: *self.code_desc() }.relocation_size(),
            _ => rt::fatal!(v8_fatal, c"unreachable code"),
        }
    }

    pub unsafe fn code_comments(&self) -> usize {
        // DCHECK(!is_null());
        match self.kind {
            CodeReferenceKind::CODE => CodeOps { code: *self.code() }.code_comments(),
            CodeReferenceKind::WASM_CODE => WasmCodeOps { code: *self.wasm_code() }.code_comments(),
            CodeReferenceKind::CODE_DESC => CodeDescOps { code_desc: *self.code_desc() }.code_comments(),
            _ => rt::fatal!(v8_fatal, c"unreachable code"),
        }
    }

    pub unsafe fn code_comments_size(&self) -> i32 {
        // DCHECK(!is_null());
        match self.kind {
            CodeReferenceKind::CODE => CodeOps { code: *self.code() }.code_comments_size(),
            CodeReferenceKind::WASM_CODE => WasmCodeOps { code: *self.wasm_code() }.code_comments_size(),
            CodeReferenceKind::CODE_DESC => CodeDescOps { code_desc: *self.code_desc() }.code_comments_size(),
            _ => rt::fatal!(v8_fatal, c"unreachable code"),
        }
    }

    pub unsafe fn jump_table_info(&self) -> usize {
        // DCHECK(!is_null());
        match self.kind {
            CodeReferenceKind::CODE => CodeOps { code: *self.code() }.jump_table_info(),
            CodeReferenceKind::WASM_CODE => WasmCodeOps { code: *self.wasm_code() }.jump_table_info(),
            CodeReferenceKind::CODE_DESC => CodeDescOps { code_desc: *self.code_desc() }.jump_table_info(),
            _ => rt::fatal!(v8_fatal, c"unreachable code"),
        }
    }

    pub unsafe fn jump_table_info_size(&self) -> i32 {
        // DCHECK(!is_null());
        match self.kind {
            CodeReferenceKind::CODE => CodeOps { code: *self.code() }.jump_table_info_size(),
            CodeReferenceKind::WASM_CODE => WasmCodeOps { code: *self.wasm_code() }.jump_table_info_size(),
            CodeReferenceKind::CODE_DESC => CodeDescOps { code_desc: *self.code_desc() }.jump_table_info_size(),
            _ => rt::fatal!(v8_fatal, c"unreachable code"),
        }
    }
}
