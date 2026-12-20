// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-array-gen.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::builtins::builtins_array_gen::{
    ArrayConstructorAssembler, ArrayConstructorImplAssembler, ArrayIncludesAssembler, ArrayIndexOfAssembler,
    ArrayNArgumentsConstructorAssembler, ArrayPrototypePopAssembler, ArrayPrototypePushAssembler,
    TypedArrayPrototypeMapAssembler,
};
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_124,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_64,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_65,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_69,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_70,
};
use crate::src::codegen::interface_descriptors::{
    ArrayConstructorDescriptorParameterIndices, ArrayNArgumentsConstructorDescriptorParameterIndices,
    JSTrampolineDescriptorParameterIndices,
};
use crate::src::codegen::tnode::{Int32T, TNode};
use crate::src::compiler::code_assembler::CodeAssembler;
use crate::src::objects::contexts::Context;

impl ArrayPrototypePopAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_69,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::parameter::<Context>(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_69,
    ) -> TNode<Int32T> {
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl ArrayPrototypePushAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_70,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::parameter::<Context>(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_70,
    ) -> TNode<Int32T> {
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl TypedArrayPrototypeMapAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_124,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::parameter::<Context>(this as *mut CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_124,
    ) -> TNode<Int32T> {
        CodeAssembler::unchecked_parameter::<Int32T>(this as *mut CodeAssembler, index as i32)
    }
}

impl ArrayIncludesAssembler {
    /// https://tc39.es/ecma262/#sec-array.prototype.includes
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_64,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-array.prototype.includes
        CodeAssembler::parameter::<Context>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_64,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-array.prototype.includes
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl ArrayIndexOfAssembler {
    /// https://tc39.es/ecma262/#sec-array.prototype.indexof
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_65,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-array.prototype.indexof
        CodeAssembler::parameter::<Context>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_65,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-array.prototype.indexof
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl ArrayConstructorAssembler {
    #[inline]
    pub unsafe fn unchecked_parameter(this: *mut Self, index: JSTrampolineDescriptorParameterIndices) -> TNode<Int32T> {
        CodeAssembler::unchecked_parameter::<Int32T>(this as *mut CodeAssembler, index as i32)
    }
}

impl ArrayConstructorImplAssembler {
    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: ArrayConstructorDescriptorParameterIndices,
    ) -> TNode<Int32T> {
        CodeAssembler::unchecked_parameter::<Int32T>(this as *mut CodeAssembler, index as i32)
    }
}

impl ArrayNArgumentsConstructorAssembler {
    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: ArrayNArgumentsConstructorDescriptorParameterIndices,
    ) -> TNode<Int32T> {
        CodeAssembler::unchecked_parameter::<Int32T>(this as *mut CodeAssembler, index as i32)
    }
}
