// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/growable-fixed-array-gen.cc, src/builtins/growable-fixed-array-gen.h

use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::base::flags::Flags;
use crate::src::builtins::copies::src::codegen::tnode::{
    PhiMachineRepresentationOf_FixedArray, PhiMachineRepresentationOf_IntPtrT,
};
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler, code_stub_assembler_extract_fixed_array_flag};
use crate::src::codegen::tnode::{BoolT, Int32T, IntPtrT, IntegralT, TNode, WordT};
use crate::src::common::globals::{branch_hint, goto_hint};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable, CodeAssembler_CheckedNode,
    TypedCodeAssemblerVariable,
};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::PACKED_ELEMENTS;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::tagged::ReadOnly;

impl GrowableFixedArray {
    pub unsafe fn Reserve(this: *mut Self, required_capacity: TNode<IntPtrT>) {
        rt::local!(out, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(out, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _out = rt::guard(out);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrGreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(
                    &raw const (*this).var_capacity_,
                )),
                TNode::<WordT>::new_T::<IntPtrT>(required_capacity),
            )),
            out,
            goto_hint::kNone,
        );
        // Gotta grow.
        rt::local!(var_new_capacity, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_new_capacity,
            TypedCodeAssemblerVariable::<IntPtrT>::value(&raw const (*this).var_capacity_),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_new_capacity = rt::guard(var_new_capacity);
        rt::local!(loop_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            loop_,
            &raw mut (*this).base.base_CodeAssembler,
            var_new_capacity as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(loop_);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, loop_);
        // First find the new capacity.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, loop_);
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            var_new_capacity,
            Self::NewCapacity(this, TypedCodeAssemblerVariable::<IntPtrT>::value(var_new_capacity)),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrLessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_new_capacity)),
                TNode::<WordT>::new_T::<IntPtrT>(required_capacity),
            )),
            loop_,
            goto_hint::kNone,
        );
        // Now grow.
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            &raw mut (*this).var_capacity_,
            TypedCodeAssemblerVariable::<IntPtrT>::value(var_new_capacity),
        );
        TypedCodeAssemblerVariable::<FixedArray>::op_assign(
            &raw mut (*this).var_array_,
            Self::ResizeFixedArray(
                this,
                TypedCodeAssemblerVariable::<IntPtrT>::value(&raw const (*this).var_length_),
                TypedCodeAssemblerVariable::<IntPtrT>::value(&raw const (*this).var_capacity_),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, out);
    }

    pub unsafe fn Push(this: *mut Self, value: TNode<Object>) {
        let length = TypedCodeAssemblerVariable::<IntPtrT>::value(&raw const (*this).var_length_);
        let capacity = TypedCodeAssemblerVariable::<IntPtrT>::value(&raw const (*this).var_capacity_);
        rt::local!(grow, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(grow, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _grow = rt::guard(grow);
        rt::local!(store, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(store, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _store = rt::guard(store);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(capacity),
                TNode::<WordT>::new_T::<IntPtrT>(length),
            )),
            grow,
            store,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, grow);
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            &raw mut (*this).var_capacity_,
            Self::NewCapacity(this, capacity),
        );
        TypedCodeAssemblerVariable::<FixedArray>::op_assign(
            &raw mut (*this).var_array_,
            Self::ResizeFixedArray(
                this,
                length,
                TypedCodeAssemblerVariable::<IntPtrT>::value(&raw const (*this).var_capacity_),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, store);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, store);
        let array = TypedCodeAssemblerVariable::<FixedArray>::value(&raw const (*this).var_array_);
        CodeStubAssembler::UnsafeStoreFixedArrayElement_TNode_FixedArray_TNode_IntPtrT_TNode_Object_Wri(
            this as *mut CodeStubAssembler,
            array,
            length,
            value,
            UPDATE_WRITE_BARRIER,
            0,
        );
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            &raw mut (*this).var_length_,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                length,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1),
            ),
        );
    }

    pub unsafe fn ToFixedArray(this: *mut Self) -> TNode<FixedArray> {
        Self::ResizeFixedArray(this, Self::length(this), Self::length(this))
    }

    pub unsafe fn ToJSArray(this: *mut Self, context: TNode<Context>) -> TNode<JSArray> {
        let kind = PACKED_ELEMENTS;
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let array_map = CodeStubAssembler::LoadJSArrayElementsMap(this as *mut CodeStubAssembler, kind, native_context);
        // Shrink to fit if necessary.
        {
            rt::local!(next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(next, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _next = rt::guard(next);
            let length = TypedCodeAssemblerVariable::<IntPtrT>::value(&raw const (*this).var_length_);
            let capacity = TypedCodeAssemblerVariable::<IntPtrT>::value(&raw const (*this).var_capacity_);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::WordEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(length),
                    TNode::<WordT>::new_T::<IntPtrT>(capacity),
                )),
                next,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable::<FixedArray>::op_assign(
                &raw mut (*this).var_array_,
                Self::ResizeFixedArray(this, length, length),
            );
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(&raw mut (*this).var_capacity_, length);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
        }
        let result_length = CodeStubAssembler::SmiTag(this as *mut CodeStubAssembler, Self::length(this));
        let result = CodeStubAssembler::AllocateJSArray_TNode_Map(
            this as *mut CodeStubAssembler,
            array_map,
            TNode::<FixedArrayBase>::new_T::<FixedArray>(TypedCodeAssemblerVariable::<FixedArray>::value(
                &raw const (*this).var_array_,
            )),
            result_length,
            __Cr_optional_15d95::<TNode<AllocationSite>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            JSArray::kHeaderSize,
        );
        result
    }

    pub unsafe fn NewCapacity(this: *mut Self, current_capacity: TNode<IntPtrT>) -> TNode<IntPtrT> {
        // Growth rate is analog to JSObject::NewElementsCapacity:
        // new_capacity = (current_capacity + (current_capacity >> 1)) + 16.

        let new_capacity = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                current_capacity,
                CodeAssembler::WordShr_TNode_IntPtrT(&raw mut (*this).base.base_CodeAssembler, current_capacity, 1),
            ),
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 16),
        );
        new_capacity
    }

    /// Creates a new array with {new_capacity} and copies the first
    /// {element_count} elements from the current array.
    pub unsafe fn ResizeFixedArray(
        this: *mut Self,
        element_count: TNode<IntPtrT>,
        new_capacity: TNode<IntPtrT>,
    ) -> TNode<FixedArray> {
        let from_array = TypedCodeAssemblerVariable::<FixedArray>::value(&raw const (*this).var_array_);
        let mut flags = <Flags<i32>>::base_new_c6769();
        <Flags<i32>>::base_op_or_assign_T_4c4fb(
            &raw mut flags,
            code_stub_assembler_extract_fixed_array_flag::kFixedArrays,
        );
        let to_array =
            <CodeAssembler_CheckedNode<FixedArrayBase, true>>::to_TNode_FixedArray(&mut CodeAssembler::Cast_T::<
                FixedArrayBase,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::ExtractFixedArray_IntPtrT(
                    this as *mut CodeStubAssembler,
                    TNode::<FixedArrayBase>::new_T::<FixedArray>(from_array),
                    __Cr_optional_15d95::<TNode<IntPtrT>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                    __Cr_optional_15d95::<TNode<IntPtrT>>::__Cr_new_T_389_124fd(element_count),
                    __Cr_optional_15d95::<TNode<IntPtrT>>::__Cr_new_T_389_124fd(new_capacity),
                    flags,
                    std::ptr::null_mut::<TypedCodeAssemblerVariable<BoolT>>(),
                    __Cr_optional_15d95::<TNode<Int32T>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                ),
                rt::EMPTY.as_ptr(),
            ));
        to_array
    }
}

/// Utility class implementing a growable fixed array through CSA.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowableFixedArray {
    pub base: CodeStubAssembler,
    pub var_array_: TypedCodeAssemblerVariable<FixedArray>,
    pub var_length_: TypedCodeAssemblerVariable<IntPtrT>,
    pub var_capacity_: TypedCodeAssemblerVariable<IntPtrT>,
}

impl rt::Destroy for GrowableFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut GrowableFixedArray) { GrowableFixedArray::dtor(this) }
}

impl GrowableFixedArray {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TypedCodeAssemblerVariable::<IntPtrT>::dtor(&raw mut (*this).var_capacity_);
        TypedCodeAssemblerVariable::<IntPtrT>::dtor(&raw mut (*this).var_length_);
        TypedCodeAssemblerVariable::<FixedArray>::dtor(&raw mut (*this).var_array_);
        CodeStubAssembler::dtor(this as *mut CodeStubAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
        TypedCodeAssemblerVariable::<FixedArray>::ctor::<{ PhiMachineRepresentationOf_FixedArray }>(
            &raw mut (*this).var_array_,
            &raw mut (*this).base.base_CodeAssembler,
        );
        TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
            &raw mut (*this).var_length_,
            &raw mut (*this).base.base_CodeAssembler,
        );
        TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
            &raw mut (*this).var_capacity_,
            &raw mut (*this).base.base_CodeAssembler,
        );
        TypedCodeAssemblerVariable::<FixedArray>::op_assign(
            &raw mut (*this).var_array_,
            TNode::<FixedArray>::new_T::<ReadOnly<FixedArray>>(CodeStubAssembler::EmptyFixedArrayConstant(
                this as *mut CodeStubAssembler,
            )),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            &raw mut (*this).var_capacity_,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            &raw mut (*this).var_length_,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
        );
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> TNode<IntPtrT> {
        TypedCodeAssemblerVariable::<IntPtrT>::value(&raw const (*this).var_length_)
    }

    #[inline]
    pub unsafe fn var_array(this: *mut Self) -> *mut TypedCodeAssemblerVariable<FixedArray> {
        &raw mut (*this).var_array_
    }

    #[inline]
    pub unsafe fn var_length(this: *mut Self) -> *mut TypedCodeAssemblerVariable<IntPtrT> {
        &raw mut (*this).var_length_
    }

    #[inline]
    pub unsafe fn var_capacity(this: *mut Self) -> *mut TypedCodeAssemblerVariable<IntPtrT> {
        &raw mut (*this).var_capacity_
    }
}
