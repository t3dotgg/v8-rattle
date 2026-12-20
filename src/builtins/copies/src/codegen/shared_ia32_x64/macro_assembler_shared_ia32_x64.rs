// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/shared-ia32-x64/macro-assembler-shared-ia32-x64.h

use crate::lib::__memory::unique_ptr::unique_ptr_AssemblerBuffer;
use crate::opaque::CodeObjectRequiredTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::{
    SharedMacroAssemblerBase, SharedMacroAssembler_MacroAssembler, SharedMacroAssembler_MacroAssembler_VTABLE,
};
use crate::src::execution::isolate::Isolate;

impl SharedMacroAssembler_MacroAssembler {
    #[inline]
    pub unsafe fn ctor_AssemblerOptions_ref(
        this: *mut Self,
        p1: *mut Isolate,
        p2: *const AssemblerOptions,
        p3: StrongAlias<CodeObjectRequiredTag, bool>,
        p4: unique_ptr_AssemblerBuffer,
    ) {
        SharedMacroAssemblerBase::ctor_AssemblerOptions_ref(this as *mut SharedMacroAssemblerBase, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) =
            &raw const SharedMacroAssembler_MacroAssembler_VTABLE.0.0.slots as *const rt::Table;
    }
}
