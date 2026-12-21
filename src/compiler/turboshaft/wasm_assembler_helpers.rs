// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-assembler-helpers.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

macro_rules! load_immutable_protected_instance_field {
    ($this:expr, $instance:expr) => {
        crate::src::compiler::turboshaft::index::V::<crate::src::objects::fixed_array::TrustedFixedArray>::cast($this.asm().cast::<u8>().add(size_of::<crate::src::compiler::turboshaft::assembler::AssemblerData>()).cast::<crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>().load_protected_pointer_field($instance, crate::src::compiler::turboshaft::operations::LoadOpKind::tagged_base().immutable(), crate::src::wasm::wasm_objects::WasmTrustedInstanceData::PROTECTED_TAGS_TABLE_OFFSET as i32))
    };
}
pub(crate) use load_immutable_protected_instance_field;

macro_rules! load_immutable_instance_field {
    ($this:expr, $instance:expr, $representation:expr, $t:ty) => {
        crate::src::compiler::turboshaft::index::V::<crate::src::objects::fixed_array::FixedArray>::from_op_index(
            $this
                .asm()
                .cast::<u8>()
                .add(size_of::<crate::src::compiler::turboshaft::assembler::AssemblerData>())
                .cast::<$t>()
                .load(
                    $instance,
                    crate::src::compiler::turboshaft::operations::LoadOpKind::tagged_base().immutable(),
                    $representation,
                    crate::src::wasm::wasm_objects::WasmTrustedInstanceData::FUNC_REFS_OFFSET as i32,
                ),
        )
    };
}
pub(crate) use load_immutable_instance_field;
