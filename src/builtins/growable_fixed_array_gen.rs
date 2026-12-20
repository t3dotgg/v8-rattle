// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/growable-fixed-array-gen.cc, src/builtins/growable-fixed-array-gen.h

use crate::lib::__optional::nullopt_t::nullopt;
use crate::src::builtins::copies::lib::__optional::optional::{
    optional_TNode_AllocationSite, optional_TNode_Int32T, optional_TNode_IntPtrT,
};
use crate::src::builtins::copies::src::base::flags::Flags_ExtractFixedArrayFlag_i32;
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_FixedArrayBase_1, TypedCodeAssemblerVariable_BoolT,
    TypedCodeAssemblerVariable_FixedArray, TypedCodeAssemblerVariable_IntPtrT,
};
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler, code_stub_assembler_extract_fixed_array_flag};
use crate::src::codegen::tnode::{
    TNode_Context, TNode_FixedArray, TNode_FixedArrayBase, TNode_IntPtrT, TNode_IntegralT, TNode_JSArray, TNode_Object,
    TNode_WordT,
};
use crate::src::common::globals::{branch_hint, goto_hint};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable};
use crate::src::objects::elements_kind::{ElementsKind, PACKED_ELEMENTS};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;

impl GrowableFixedArray {
    pub unsafe fn Reserve(this: *mut Self, required_capacity: TNode_IntPtrT) {
        let mut out = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut out,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _out = rt::guard(&raw mut out);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrGreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const (*this).var_capacity_)),
                TNode_WordT::new_IntPtrT(required_capacity),
            )),
            &raw mut out,
            goto_hint::kNone,
        );
        let mut var_new_capacity = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
            &raw mut var_new_capacity,
            TypedCodeAssemblerVariable_IntPtrT::value(&raw const (*this).var_capacity_),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_new_capacity = rt::guard(&raw mut var_new_capacity);
        let mut loop_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut loop_,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_new_capacity as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(&raw mut loop_);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut loop_);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut loop_);
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            &raw mut var_new_capacity,
            Self::NewCapacity(this, TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_new_capacity)),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_new_capacity)),
                TNode_WordT::new_IntPtrT(required_capacity),
            )),
            &raw mut loop_,
            goto_hint::kNone,
        );
        // Now grow.
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            &raw mut (*this).var_capacity_,
            TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_new_capacity),
        );
        TypedCodeAssemblerVariable_FixedArray::op_assign(
            &raw mut (*this).var_array_,
            Self::ResizeFixedArray(
                this,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const (*this).var_length_),
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const (*this).var_capacity_),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut out);
    }

    pub unsafe fn Push(this: *mut Self, value: TNode_Object) {
        let length = TypedCodeAssemblerVariable_IntPtrT::value(&raw const (*this).var_length_);
        let capacity = TypedCodeAssemblerVariable_IntPtrT::value(&raw const (*this).var_capacity_);
        let mut grow = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut grow,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _grow = rt::guard(&raw mut grow);
        let mut store = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut store,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _store = rt::guard(&raw mut store);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(capacity),
                TNode_WordT::new_IntPtrT(length),
            )),
            &raw mut grow,
            &raw mut store,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut grow);
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            &raw mut (*this).var_capacity_,
            Self::NewCapacity(this, capacity),
        );
        TypedCodeAssemblerVariable_FixedArray::op_assign(
            &raw mut (*this).var_array_,
            Self::ResizeFixedArray(
                this,
                length,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const (*this).var_capacity_),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut store);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut store);
        let array = TypedCodeAssemblerVariable_FixedArray::value(&raw const (*this).var_array_);
        CodeStubAssembler::UnsafeStoreFixedArrayElement_TNode_FixedArray_TNode_IntPtrT_TNode_Object_Wri(
            this as *mut CodeStubAssembler,
            array,
            length,
            value,
            UPDATE_WRITE_BARRIER,
            0,
        );
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            &raw mut (*this).var_length_,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                length,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1),
            ),
        );
    }

    pub unsafe fn ToFixedArray(this: *mut Self) -> TNode_FixedArray {
        Self::ResizeFixedArray(this, Self::length(this), Self::length(this))
    }

    pub unsafe fn ToJSArray(this: *mut Self, context: TNode_Context) -> TNode_JSArray {
        let kind: ElementsKind = PACKED_ELEMENTS;
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let array_map = CodeStubAssembler::LoadJSArrayElementsMap(this as *mut CodeStubAssembler, kind, native_context);
        // Shrink to fit if necessary.
        {
            let mut next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut next,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next = rt::guard(&raw mut next);
            let length = TypedCodeAssemblerVariable_IntPtrT::value(&raw const (*this).var_length_);
            let capacity = TypedCodeAssemblerVariable_IntPtrT::value(&raw const (*this).var_capacity_);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(length),
                    TNode_WordT::new_IntPtrT(capacity),
                )),
                &raw mut next,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_FixedArray::op_assign(
                &raw mut (*this).var_array_,
                Self::ResizeFixedArray(this, length, length),
            );
            TypedCodeAssemblerVariable_IntPtrT::op_assign(&raw mut (*this).var_capacity_, length);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
        }
        let result_length = CodeStubAssembler::SmiTag(this as *mut CodeStubAssembler, Self::length(this));
        let result = CodeStubAssembler::AllocateJSArray_TNode_Map(
            this as *mut CodeStubAssembler,
            array_map,
            TNode_FixedArrayBase::new_FixedArray(TypedCodeAssemblerVariable_FixedArray::value(
                &raw const (*this).var_array_,
            )),
            result_length,
            optional_TNode_AllocationSite::new(nullopt),
            JSArray::kHeaderSize,
        );
        result
    }

    pub unsafe fn NewCapacity(this: *mut Self, current_capacity: TNode_IntPtrT) -> TNode_IntPtrT {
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

    pub unsafe fn ResizeFixedArray(
        this: *mut Self,
        element_count: TNode_IntPtrT,
        new_capacity: TNode_IntPtrT,
    ) -> TNode_FixedArray {
        let from_array = TypedCodeAssemblerVariable_FixedArray::value(&raw const (*this).var_array_);
        let mut flags = Flags_ExtractFixedArrayFlag_i32::new();
        Flags_ExtractFixedArrayFlag_i32::op_or_assign(
            &raw mut flags,
            code_stub_assembler_extract_fixed_array_flag::kFixedArrays,
        );
        let to_array = CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedArray_FixedArray(
            &mut CodeAssembler::Cast_FixedArrayBase(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::ExtractFixedArray_IntPtrT(
                    this as *mut CodeStubAssembler,
                    TNode_FixedArrayBase::new_FixedArray(from_array),
                    optional_TNode_IntPtrT::new(nullopt),
                    optional_TNode_IntPtrT::__Cr_new_TNode_IntPtrT_ref_0_TNode_IntPtrT_ref_389_2c431(element_count),
                    optional_TNode_IntPtrT::__Cr_new_TNode_IntPtrT_ref_0_TNode_IntPtrT_ref_389_2c431(new_capacity),
                    flags,
                    std::ptr::null_mut::<TypedCodeAssemblerVariable_BoolT>(),
                    optional_TNode_Int32T::new(nullopt),
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        to_array
    }
}

// Utility class implementing a growable fixed array through CSA.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowableFixedArray {
    pub base: CodeStubAssembler,
    pub var_array_: TypedCodeAssemblerVariable_FixedArray,
    pub var_length_: TypedCodeAssemblerVariable_IntPtrT,
    pub var_capacity_: TypedCodeAssemblerVariable_IntPtrT,
}

impl rt::Destroy for GrowableFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut GrowableFixedArray) { GrowableFixedArray::dtor(this) }
}

impl GrowableFixedArray {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TypedCodeAssemblerVariable_IntPtrT::dtor(&raw mut (*this).var_capacity_);
        TypedCodeAssemblerVariable_IntPtrT::dtor(&raw mut (*this).var_length_);
        TypedCodeAssemblerVariable_FixedArray::dtor(&raw mut (*this).var_array_);
        CodeStubAssembler::dtor(this as *mut CodeStubAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
        TypedCodeAssemblerVariable_FixedArray::ctor(
            &raw mut (*this).var_array_,
            &raw mut (*this).base.base_CodeAssembler,
        );
        TypedCodeAssemblerVariable_IntPtrT::ctor(
            &raw mut (*this).var_length_,
            &raw mut (*this).base.base_CodeAssembler,
        );
        TypedCodeAssemblerVariable_IntPtrT::ctor(
            &raw mut (*this).var_capacity_,
            &raw mut (*this).base.base_CodeAssembler,
        );
        TypedCodeAssemblerVariable_FixedArray::op_assign(
            &raw mut (*this).var_array_,
            TNode_FixedArray::new_ReadOnly_FixedArray(CodeStubAssembler::EmptyFixedArrayConstant(
                this as *mut CodeStubAssembler,
            )),
        );
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            &raw mut (*this).var_capacity_,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
        );
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            &raw mut (*this).var_length_,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
        );
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> TNode_IntPtrT {
        TypedCodeAssemblerVariable_IntPtrT::value(&raw const (*this).var_length_)
    }

    #[inline]
    pub unsafe fn var_array(this: *mut Self) -> *mut TypedCodeAssemblerVariable_FixedArray {
        &raw mut (*this).var_array_
    }

    #[inline]
    pub unsafe fn var_length(this: *mut Self) -> *mut TypedCodeAssemblerVariable_IntPtrT {
        &raw mut (*this).var_length_
    }

    #[inline]
    pub unsafe fn var_capacity(this: *mut Self) -> *mut TypedCodeAssemblerVariable_IntPtrT {
        &raw mut (*this).var_capacity_
    }
}
