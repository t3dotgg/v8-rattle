// Copyright 2006-2009 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/func-name-inferrer.cc, src/parsing/func-name-inferrer.h

use crate::lib::__vector::vector::vector_FunctionLiteral_ptr;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::ast::ast_value_factory::{AstConsString, AstRawString, AstValueFactory};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::pointer_with_payload::{PointerWithPayload_const_AstRawString_NameType_2, base_kPayloadMask_c993f};
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_ff5f3};
use crate::src::copies::base::logging::CmpGTImpl_usize_i32;
use crate::src::strings::unicode::Uppercase;

impl FuncNameInferrer {
    pub unsafe fn ctor(this: *mut Self, ast_value_factory: *mut AstValueFactory) {
        (*this).ast_value_factory_ = ast_value_factory;
        <base_SmallVector_fb147<FuncNameInferrer_Name, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(
            &raw mut (*this).names_stack_,
        );
        (*this).funcs_to_infer_ = vector_FunctionLiteral_ptr::new();
        (*this).scope_depth_ = 0;
    }

    /// Pushes an enclosing the name of enclosing function onto names stack.
    pub unsafe fn PushEnclosingName(this: *mut Self, name: *const AstRawString) {
        // Enclosing name is a name of a constructor function. To check
        // that it is really a constructor, we check that it is not empty
        // and starts with a capital letter.
        if !AstRawString::IsEmpty(name) && Uppercase::Is(AstRawString::FirstCharacter(name) as u32) {
            <base_SmallVector_fb147<FuncNameInferrer_Name, 8>>::base_push_back_T_935c9(
                &raw mut (*this).names_stack_,
                FuncNameInferrer_Name::new_AstRawString_ptr(name, Self::kEnclosingConstructorName),
            );
        }
    }

    /// Pushes an encountered name onto names stack when in collection state.
    pub unsafe fn PushLiteralName(this: *mut Self, name: *const AstRawString) {
        if Self::IsOpen(this) && name != AstValueFactory::prototype_string((*this).ast_value_factory_) {
            <base_SmallVector_fb147<FuncNameInferrer_Name, 8>>::base_push_back_T_935c9(
                &raw mut (*this).names_stack_,
                FuncNameInferrer_Name::new_AstRawString_ptr(name, Self::kLiteralName),
            );
        }
    }

    pub unsafe fn PushVariableName(this: *mut Self, name: *const AstRawString) {
        if Self::IsOpen(this) && name != AstValueFactory::dot_result_string((*this).ast_value_factory_) {
            <base_SmallVector_fb147<FuncNameInferrer_Name, 8>>::base_push_back_T_935c9(
                &raw mut (*this).names_stack_,
                FuncNameInferrer_Name::new_AstRawString_ptr(name, Self::kVariableName),
            );
        }
    }

    pub unsafe fn RemoveAsyncKeywordFromEnd(this: *mut Self) {
        if Self::IsOpen(this) {
            let _cmp = CmpGTImpl_usize_i32(
                <base_SmallVector_fb147<FuncNameInferrer_Name, 8>>::size(&raw const (*this).names_stack_),
                0,
            );
            rt::check!(_cmp, V8_Fatal, c"names_stack_.size() > 0");
            rt::check!(
                AstRawString::IsOneByteEqualTo(
                    (*<base_SmallVector_fb147<FuncNameInferrer_Name, 8>>::back(&raw mut (*this).names_stack_)).name(),
                    c"async".as_ptr()
                ),
                V8_Fatal,
                c"names_stack_.back().name()->IsOneByteEqualTo(\"async\")"
            );
            <base_SmallVector_fb147<FuncNameInferrer_Name, 8>>::base_pop_back_usize_7af63(
                &raw mut (*this).names_stack_,
                1,
            );
        }
    }

    /// Constructs a full name in dotted notation from gathered names.
    pub unsafe fn MakeNameFromStack(this: *mut Self) -> *mut AstConsString {
        if <base_SmallVector_fb147<FuncNameInferrer_Name, 8>>::empty(&raw const (*this).names_stack_) {
            return AstValueFactory::empty_cons_string((*this).ast_value_factory_);
        }
        let result = AstValueFactory::NewConsString((*this).ast_value_factory_);
        let mut it = <base_SmallVector_fb147<FuncNameInferrer_Name, 8>>::begin(&raw mut (*this).names_stack_);
        while it != <base_SmallVector_fb147<FuncNameInferrer_Name, 8>>::end(&raw mut (*this).names_stack_) {
            // Advance the iterator to be able to peek the next value.
            let current = it;
            it = it.add(1);
            // Skip consecutive variable declarations.
            if it != <base_SmallVector_fb147<FuncNameInferrer_Name, 8>>::end(&raw mut (*this).names_stack_)
                && (*current).type_() == Self::kVariableName
                && (*it).type_() == Self::kVariableName
            {
                continue;
            }
            // Add name. Separate names with ".".
            let zone = AstValueFactory::single_parse_zone((*this).ast_value_factory_);
            if !AstConsString::IsEmpty(result) {
                AstConsString::AddString(result, zone, AstValueFactory::dot_string((*this).ast_value_factory_));
            }
            AstConsString::AddString(result, zone, (*current).name());
        }
        result
    }

    /// Performs name inferring for added functions.
    pub unsafe fn InferFunctionsNames(this: *mut Self) {
        let func_name = Self::MakeNameFromStack(this);
        for func in rt::values(
            vector_FunctionLiteral_ptr::begin(&raw mut (*this).funcs_to_infer_).__i_,
            vector_FunctionLiteral_ptr::end(&raw mut (*this).funcs_to_infer_).__i_,
        ) {
            FunctionLiteral::set_raw_inferred_name(func, func_name);
        }
        vector_FunctionLiteral_ptr::__Cr_resize_usize_7584b(&raw mut (*this).funcs_to_infer_, 0);
    }
}

/// FuncNameInferrer is a stateful class that is used to perform name
/// inference for anonymous functions during static analysis of source code.
/// Inference is performed in cases when an anonymous function is assigned
/// to a variable or a property (see test-func-name-inference.cc for examples.)
///
/// The basic idea is that during parsing of LHSs of certain expressions
/// (assignments, declarations, object literals) we collect name strings,
/// and during parsing of the RHS, a function literal can be collected. After
/// parsing the RHS we can infer a name for function literals that do not have
/// a name.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferrer {
    pub ast_value_factory_: *mut AstValueFactory,
    pub names_stack_: base_SmallVector_fb147<FuncNameInferrer_Name, 8>,
    pub funcs_to_infer_: vector_FunctionLiteral_ptr,
    pub scope_depth_: usize,
}

impl FuncNameInferrer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_FunctionLiteral_ptr::__Cr_dtor_6810b(&raw mut (*this).funcs_to_infer_);
        <base_SmallVector_fb147<FuncNameInferrer_Name, 8>>::base_dtor_3888b(&raw mut (*this).names_stack_);
    }
}

/// To enter function name inference state, put a FuncNameInferrer::State
/// on the stack.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferrer_State {
    pub fni_: *mut FuncNameInferrer,
    pub top_: usize,
}

impl rt::Destroy for FuncNameInferrer_State {
    #[inline(always)]
    unsafe fn destroy(this: *mut FuncNameInferrer_State) { FuncNameInferrer_State::dtor(this) }
}

impl FuncNameInferrer_State {
    #[inline]
    pub unsafe fn new(fni: *mut FuncNameInferrer) -> Self {
        let this = Self {
            fni_: fni,
            top_: <base_SmallVector_fb147<FuncNameInferrer_Name, 8>>::size(&raw const (*fni).names_stack_),
        };
        (*this.fni_).scope_depth_ = (*this.fni_).scope_depth_.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <base_SmallVector_fb147<FuncNameInferrer_Name, 8>>::base_resize_usize_12041(
            &raw mut (*(*this).fni_).names_stack_,
            (*this).top_,
        );
        (*(*this).fni_).scope_depth_ = (*(*this).fni_).scope_depth_.wrapping_sub(1);
    }
}

impl FuncNameInferrer {
    /// Returns whether we have entered name collection state.
    #[inline]
    pub unsafe fn IsOpen(this: *const Self) -> bool { (*this).scope_depth_ > 0 }

    /// Adds a function to infer name for.
    #[inline]
    pub unsafe fn AddFunction(this: *mut Self, func_to_infer: *mut FunctionLiteral) {
        if Self::IsOpen(this) {
            vector_FunctionLiteral_ptr::__Cr_push_back_T_7444b(&raw mut (*this).funcs_to_infer_, func_to_infer);
        }
    }

    #[inline]
    pub unsafe fn RemoveLastFunction(this: *mut Self) {
        if Self::IsOpen(this) && !vector_FunctionLiteral_ptr::empty(&raw const (*this).funcs_to_infer_) {
            vector_FunctionLiteral_ptr::__Cr_pop_back_a6347(&raw mut (*this).funcs_to_infer_);
        }
    }

    /// Infers a function name and leaves names collection state.
    #[inline]
    pub unsafe fn Infer(this: *mut Self) {
        if !vector_FunctionLiteral_ptr::empty(&raw const (*this).funcs_to_infer_) {
            Self::InferFunctionsNames(this);
        }
    }
}

pub type FuncNameInferrer_NameType = u8;
impl FuncNameInferrer {
    pub const kEnclosingConstructorName: FuncNameInferrer_NameType = 0;
    pub const kLiteralName: FuncNameInferrer_NameType = 1;
    pub const kVariableName: FuncNameInferrer_NameType = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferrer_Name {
    pub name_and_type_: PointerWithPayload_const_AstRawString_NameType_2,
}

impl FuncNameInferrer_Name {
    /// Needed for names_stack_.resize()
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { name_and_type_: PointerWithPayload_const_AstRawString_NameType_2::new() };
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn new_AstRawString_ptr(name: *const AstRawString, type_: FuncNameInferrer_NameType) -> Self {
        Self { name_and_type_: PointerWithPayload_const_AstRawString_NameType_2::new_AstRawString_ptr(name, type_) }
    }

    #[inline]
    pub unsafe fn name(self) -> *const AstRawString { self.name_and_type_.base_GetPointer_const_6d9d3() }

    #[inline]
    pub unsafe fn type_(self) -> FuncNameInferrer_NameType {
        self.name_and_type_.base_GetPayload_const_6a9f3::<{ base_kPayloadMask_c993f }>()
    }
}
