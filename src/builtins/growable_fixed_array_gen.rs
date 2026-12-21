// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/growable-fixed-array-gen.cc, src/builtins/growable-fixed-array-gen.h

use crate::lib::optional::{NULLOPT, optional_3};
use crate::src::base::flags::Flags;
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY, PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T,
};
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler, extract_fixed_array_flag};
use crate::src::codegen::tnode::{IntPtrT, TNode};
use crate::src::common::globals::{BranchHint, GotoHint};
use crate::src::compiler::code_assembler::{
    CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, TypedCodeAssemblerVariable, cast,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use rt::{Place as _, Ptr, Text as _};

/// Utility class implementing a growable fixed array through CSA.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowableFixedArray {
    pub base: CodeStubAssembler,
    pub var_array: TypedCodeAssemblerVariable<FixedArray>,
    pub var_length: TypedCodeAssemblerVariable<IntPtrT>,
    pub var_capacity: TypedCodeAssemblerVariable<IntPtrT>,
}

rt::derives!(GrowableFixedArray, base: CodeStubAssembler);

impl GrowableFixedArray {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.var_capacity.destroy();
        self.var_length.destroy();
        self.var_array.destroy();
        CodeStubAssembler::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        self.var_array.construct::<{ PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY as u8 }>(self.base_code_assembler.p());
        self.var_length.construct::<{ PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 }>(self.base_code_assembler.p());
        self.var_capacity.construct::<{ PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 }>(self.base_code_assembler.p());
        self.var_array.assign(TNode::from_t_node_read_only(self.empty_fixed_array_constant()));
        self.var_capacity.assign(self.int_ptr_constant(0));
        self.var_length.assign(self.int_ptr_constant(0));
    }

    #[inline]
    pub unsafe fn length(&self) -> TNode<IntPtrT> { self.var_length.value() }

    #[inline]
    pub unsafe fn var_array(&self) -> Ptr<TypedCodeAssemblerVariable<FixedArray>> { self.var_array.p() }

    #[inline]
    pub unsafe fn var_length(&self) -> Ptr<TypedCodeAssemblerVariable<IntPtrT>> { self.var_length.p() }

    #[inline]
    pub unsafe fn var_capacity(&self) -> Ptr<TypedCodeAssemblerVariable<IntPtrT>> { self.var_capacity.p() }
}

impl rt::Destroy for GrowableFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut GrowableFixedArray) { GrowableFixedArray::destroy(&*this) }
}

impl GrowableFixedArray {
    pub unsafe fn reserve(&self, required_capacity: TNode<IntPtrT>) {
        rt::object!(
            out = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.int_ptr_greater_than_or_equal(
                TNode::from_t_node_int_ptr_t(self.var_capacity.value()),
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
            >(self.var_capacity.value(), self.base_code_assembler.p())
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_new_capacity.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        self.goto(loop_);
        // First find the new capacity.
        self.bind(loop_);
        var_new_capacity.assign(self.new_capacity(var_new_capacity.value()));
        self.goto_if(
            TNode::from_t_node(self.int_ptr_less_than(
                TNode::from_t_node_int_ptr_t(var_new_capacity.value()),
                TNode::from_t_node_int_ptr_t(required_capacity),
            )),
            loop_,
            GotoHint::None,
        );
        // Now grow.
        self.var_capacity.assign(var_new_capacity.value());
        self.var_array.assign(self.resize_fixed_array(self.var_length.value(), self.var_capacity.value()));
        self.goto(out);
        self.bind(out);
    }

    pub unsafe fn push(&self, value: TNode<Object>) {
        let length = self.var_length.value();
        let capacity = self.var_capacity.value();
        rt::object!(
            grow = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            store = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(
                self.int_ptr_equal(TNode::from_t_node_int_ptr_t(capacity), TNode::from_t_node_int_ptr_t(length)),
            ),
            grow,
            store,
            BranchHint::None,
        );
        self.bind(grow);
        self.var_capacity.assign(self.new_capacity(capacity));
        self.var_array.assign(self.resize_fixed_array(length, self.var_capacity.value()));
        self.goto(store);
        self.bind(store);
        let array = self.var_array.value();
        self.unsafe_store_fixed_array_element_int_ptr_t_object(
            array,
            length,
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            0,
        );
        self.var_length.assign(self.int_ptr_add(length, self.int_ptr_constant(1)));
    }

    pub unsafe fn to_fixed_array(&self) -> TNode<FixedArray> { self.resize_fixed_array(self.length(), self.length()) }

    pub unsafe fn to_js_array(&self, context: TNode<Context>) -> TNode<JSArray> {
        let kind = ElementsKind::PACKED_ELEMENTS;
        let native_context = self.load_native_context(context);
        let array_map = self.load_js_array_elements_map_elements_kind(kind, native_context);
        // Shrink to fit if necessary.
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let length = self.var_length.value();
            let capacity = self.var_capacity.value();
            self.goto_if(
                TNode::from_t_node(
                    self.word_equal(TNode::from_t_node_int_ptr_t(length), TNode::from_t_node_int_ptr_t(capacity)),
                ),
                next,
                GotoHint::None,
            );
            self.var_array.assign(self.resize_fixed_array(length, length));
            self.var_capacity.assign(length);
            self.goto(next);
            self.bind(next);
        }
        let result_length = self.smi_tag(self.length());
        let result = self.allocate_js_array_map(
            array_map,
            TNode::from_t_node_fixed_array(self.var_array.value()),
            result_length,
            optional_3::from_nullopt_t(NULLOPT),
            JSArray::HEADER_SIZE,
        );
        result
    }

    pub unsafe fn new_capacity(&self, current_capacity: TNode<IntPtrT>) -> TNode<IntPtrT> {
        // Growth rate is analog to JSObject::new_elements_capacity:
        // new_capacity = (current_capacity + (current_capacity >> 1)) + 16.

        let new_capacity = self.int_ptr_add(
            self.int_ptr_add(current_capacity, self.word_shr_int_ptr_t(current_capacity, 1)),
            self.int_ptr_constant(16),
        );
        new_capacity
    }

    /// Creates a new array with {new_capacity} and copies the first
    /// {element_count} elements from the current array.
    pub unsafe fn resize_fixed_array(
        &self,
        element_count: TNode<IntPtrT>,
        new_capacity: TNode<IntPtrT>,
    ) -> TNode<FixedArray> {
        let from_array = self.var_array.value();
        let flags = Flags::<i32, i32, i32>::new();
        flags.bitor_assign(extract_fixed_array_flag::FIXED_ARRAYS);
        let to_array = cast!(
            self,
            self.extract_fixed_array::<IntPtrT>(
                TNode::from_t_node_fixed_array(from_array),
                optional_3::<TNode<IntPtrT>>::from_nullopt_t(NULLOPT),
                optional_3::from_value_2(element_count),
                optional_3::from_value_2(new_capacity),
                flags,
                Ptr::null(),
                optional_3::from_nullopt_t(NULLOPT)
            ),
            FixedArrayBase,
            FixedArray
        );
        to_array
    }
}
