// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/growable-fixed-array-gen.cc, src/builtins/growable-fixed-array-gen.h

use std::ptr;
use crate::lib::optional::{NULLOPT, optional};
use crate::src::base::flags::Flags;
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY, PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T,
};
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler, extract_fixed_array_flag};
use crate::src::codegen::tnode::{IntPtrT, TNode};
use crate::src::common::globals::{BranchHint, GotoHint};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, CodeAssemblerVariable,
    TypedCodeAssemblerVariable, cast,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::objects::{Object, WriteBarrierMode};

/// Utility class implementing a growable fixed array through CSA.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowableFixedArray {
    pub base: CodeStubAssembler,
    pub var_array: TypedCodeAssemblerVariable<FixedArray>,
    pub var_length: TypedCodeAssemblerVariable<IntPtrT>,
    pub var_capacity: TypedCodeAssemblerVariable<IntPtrT>,
}

impl GrowableFixedArray {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TypedCodeAssemblerVariable::destroy(&raw mut (*this).var_capacity);
        TypedCodeAssemblerVariable::destroy(&raw mut (*this).var_length);
        TypedCodeAssemblerVariable::destroy(&raw mut (*this).var_array);
        CodeStubAssembler::destroy(this as *mut CodeStubAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        TypedCodeAssemblerVariable::construct::<{ PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY as u8 }>(
            &raw mut (*this).var_array,
            &raw mut (*this).base.base_code_assembler,
        );
        TypedCodeAssemblerVariable::construct::<{ PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 }>(
            &raw mut (*this).var_length,
            &raw mut (*this).base.base_code_assembler,
        );
        TypedCodeAssemblerVariable::construct::<{ PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 }>(
            &raw mut (*this).var_capacity,
            &raw mut (*this).base.base_code_assembler,
        );
        TypedCodeAssemblerVariable::assign(
            &raw mut (*this).var_array,
            TNode::from_t_node_read_only(CodeStubAssembler::empty_fixed_array_constant(this as *mut CodeStubAssembler)),
        );
        TypedCodeAssemblerVariable::assign(
            &raw mut (*this).var_capacity,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
        );
        TypedCodeAssemblerVariable::assign(
            &raw mut (*this).var_length,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
        );
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> TNode<IntPtrT> {
        TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(&raw const (*this).var_length)
    }

    #[inline]
    pub unsafe fn var_array(this: *mut Self) -> *mut TypedCodeAssemblerVariable<FixedArray> {
        &raw mut (*this).var_array
    }

    #[inline]
    pub unsafe fn var_length(this: *mut Self) -> *mut TypedCodeAssemblerVariable<IntPtrT> {
        &raw mut (*this).var_length
    }

    #[inline]
    pub unsafe fn var_capacity(this: *mut Self) -> *mut TypedCodeAssemblerVariable<IntPtrT> {
        &raw mut (*this).var_capacity
    }
}

impl rt::Destroy for GrowableFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut GrowableFixedArray) { GrowableFixedArray::destroy(this) }
}

impl GrowableFixedArray {
    pub unsafe fn reserve(this: *mut Self, required_capacity: TNode<IntPtrT>) {
        rt::object!(
            out = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::from_t_node(CodeAssembler::int_ptr_greater_than_or_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(
                    &raw const (*this).var_capacity,
                )),
                TNode::from_t_node_int_ptr_t(required_capacity),
            )),
            out,
            GotoHint::None,
        );
        // Gotta grow.
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_new_capacity = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(&raw const (*this).var_capacity),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_new_capacity as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, loop_);
        // First find the new capacity.
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, loop_);
        TypedCodeAssemblerVariable::assign(
            var_new_capacity,
            Self::new_capacity(this, TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_new_capacity)),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::from_t_node(CodeAssembler::int_ptr_less_than(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_new_capacity)),
                TNode::from_t_node_int_ptr_t(required_capacity),
            )),
            loop_,
            GotoHint::None,
        );
        // Now grow.
        TypedCodeAssemblerVariable::assign(
            &raw mut (*this).var_capacity,
            TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_new_capacity),
        );
        TypedCodeAssemblerVariable::assign(
            &raw mut (*this).var_array,
            Self::resize_fixed_array(
                this,
                TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(&raw const (*this).var_length),
                TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(&raw const (*this).var_capacity),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, out);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, out);
    }

    pub unsafe fn push(this: *mut Self, value: TNode<Object>) {
        let length = TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(&raw const (*this).var_length);
        let capacity = TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(&raw const (*this).var_capacity);
        rt::object!(
            grow = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            store = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::from_t_node(CodeAssembler::int_ptr_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node_int_ptr_t(capacity),
                TNode::from_t_node_int_ptr_t(length),
            )),
            grow,
            store,
            BranchHint::None,
        );
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, grow);
        TypedCodeAssemblerVariable::assign(&raw mut (*this).var_capacity, Self::new_capacity(this, capacity));
        TypedCodeAssemblerVariable::assign(
            &raw mut (*this).var_array,
            Self::resize_fixed_array(
                this,
                length,
                TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(&raw const (*this).var_capacity),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, store);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, store);
        let array = TypedCodeAssemblerVariable::value(&raw const (*this).var_array);
        CodeStubAssembler::unsafe_store_fixed_array_element_int_ptr_t_object(
            this as *mut CodeStubAssembler,
            array,
            length,
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            0,
        );
        TypedCodeAssemblerVariable::assign(
            &raw mut (*this).var_length,
            CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base_code_assembler,
                length,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 1),
            ),
        );
    }

    pub unsafe fn to_fixed_array(this: *mut Self) -> TNode<FixedArray> {
        Self::resize_fixed_array(this, Self::length(this), Self::length(this))
    }

    pub unsafe fn to_js_array(this: *mut Self, context: TNode<Context>) -> TNode<JSArray> {
        let kind = ElementsKind::PACKED_ELEMENTS;
        let native_context = CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context);
        let array_map = CodeStubAssembler::load_js_array_elements_map_elements_kind(
            this as *mut CodeStubAssembler,
            kind,
            native_context,
        );
        // Shrink to fit if necessary.
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let length = TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(&raw const (*this).var_length);
            let capacity = TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(&raw const (*this).var_capacity);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node(CodeAssembler::word_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::from_t_node_int_ptr_t(length),
                    TNode::from_t_node_int_ptr_t(capacity),
                )),
                next,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::assign(
                &raw mut (*this).var_array,
                Self::resize_fixed_array(this, length, length),
            );
            TypedCodeAssemblerVariable::assign(&raw mut (*this).var_capacity, length);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
            CodeStubAssembler::bind(this as *mut CodeStubAssembler, next);
        }
        let result_length = CodeStubAssembler::smi_tag(this as *mut CodeStubAssembler, Self::length(this));
        let result = CodeStubAssembler::allocate_js_array_map(
            this as *mut CodeStubAssembler,
            array_map,
            TNode::from_t_node_fixed_array(TypedCodeAssemblerVariable::value(&raw const (*this).var_array)),
            result_length,
            optional::from_nullopt_t(NULLOPT),
            JSArray::HEADER_SIZE,
        );
        result
    }

    pub unsafe fn new_capacity(this: *mut Self, current_capacity: TNode<IntPtrT>) -> TNode<IntPtrT> {
        // Growth rate is analog to JSObject::new_elements_capacity:
        // new_capacity = (current_capacity + (current_capacity >> 1)) + 16.

        let new_capacity = CodeAssembler::int_ptr_add(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base_code_assembler,
                current_capacity,
                CodeAssembler::word_shr_int_ptr_t(&raw mut (*this).base.base_code_assembler, current_capacity, 1),
            ),
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 16),
        );
        new_capacity
    }

    /// Creates a new array with {new_capacity} and copies the first
    /// {element_count} elements from the current array.
    pub unsafe fn resize_fixed_array(
        this: *mut Self,
        element_count: TNode<IntPtrT>,
        new_capacity: TNode<IntPtrT>,
    ) -> TNode<FixedArray> {
        let from_array = TypedCodeAssemblerVariable::value(&raw const (*this).var_array);
        let mut flags = Flags::<i32, i32, i32>::new();
        Flags::bitor_assign(&raw mut flags, extract_fixed_array_flag::FIXED_ARRAYS);
        let to_array = cast!(
            &raw mut (*this).base.base_code_assembler,
            CodeStubAssembler::extract_fixed_array(
                this as *mut CodeStubAssembler,
                TNode::from_t_node_fixed_array(from_array),
                optional::<TNode<IntPtrT>>::from_nullopt_t(NULLOPT),
                optional::from_value_2(element_count),
                optional::from_value_2(new_capacity),
                flags,
                ptr::null_mut(),
                optional::from_nullopt_t(NULLOPT)
            ),
            FixedArray
        );
        to_array
    }
}
