// Copyright 2006-2009 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/func-name-inferrer.cc, src/parsing/func-name-inferrer.h

use crate::include::v8_maybe::New;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::ast::ast_value_factory::{AstConsString, AstRawString, AstValueFactory};
use crate::src::base::logging::{check, check_gt_3, unreachable};
use crate::src::base::pointer_with_payload::PointerWithPayload;
use crate::src::base::small_vector::SmallVector;
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::strings::unicode::Uppercase;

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
    pub ast_value_factory: *mut AstValueFactory,
    pub names_stack: SmallVector<FuncNameInferrerName, 8>,
    pub funcs_to_infer: vector<*mut FunctionLiteral, allocator<*mut FunctionLiteral>>,
    pub scope_depth: usize,
}

impl FuncNameInferrer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut FunctionLiteral, allocator<*mut FunctionLiteral>>::destroy(&raw mut (*this).funcs_to_infer);
        <SmallVector<FuncNameInferrerName, 8>>::destroy(&raw mut (*this).names_stack);
    }
}

/// To enter function name inference state, put a FuncNameInferrer::State
/// on the stack.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferrerState {
    pub fni: *mut FuncNameInferrer,
    pub top: usize,
}

impl FuncNameInferrerState {
    #[inline]
    pub unsafe fn new(fni: *mut FuncNameInferrer) -> Self {
        let this = Self { fni, top: <SmallVector<FuncNameInferrerName, 8>>::size(&raw const (*fni).names_stack) };
        (*this.fni).scope_depth = (*this.fni).scope_depth.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <SmallVector<FuncNameInferrerName, 8>>::resize_2(&raw mut (*(*this).fni).names_stack, (*this).top);
        (*(*this).fni).scope_depth = (*(*this).fni).scope_depth.wrapping_sub(1);
    }
}

impl rt::Destroy for FuncNameInferrerState {
    #[inline(always)]
    unsafe fn destroy(this: *mut FuncNameInferrerState) { FuncNameInferrerState::destroy(this) }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NameType {
    EnclosingConstructorName,
    LiteralName,
    VariableName,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferrerName {
    pub name_and_type: PointerWithPayload<AstRawString, NameType, 2>,
}

impl FuncNameInferrerName {
    /// Needed for names_stack.resize()
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { name_and_type: PointerWithPayload::<AstRawString, NameType, 2>::new() };
        unreachable!()
    }

    #[inline]
    pub unsafe fn with_name(name: *const AstRawString, type_: NameType) -> Self {
        Self {
            name_and_type: PointerWithPayload::<AstRawString, NameType, 2>::with_pointer_and_payload::<
                *const AstRawString,
            >(name, type_),
        }
    }

    #[inline]
    pub unsafe fn name(self) -> *const AstRawString { self.name_and_type.get_pointer_ast_raw_string() }

    #[inline]
    pub unsafe fn type_(self) -> NameType { self.name_and_type.get_payload() }
}

impl FuncNameInferrer {
    /// Returns whether we have entered name collection state.
    #[inline]
    pub unsafe fn is_open(this: *const Self) -> bool { (*this).scope_depth > 0 }

    /// Adds a function to infer name for.
    #[inline]
    pub unsafe fn add_function(this: *mut Self, func_to_infer: *mut FunctionLiteral) {
        if Self::is_open(this) {
            vector::<*mut FunctionLiteral, allocator<*mut FunctionLiteral>>::push_back_copy(
                &raw mut (*this).funcs_to_infer,
                func_to_infer,
            );
        }
    }

    #[inline]
    pub unsafe fn remove_last_function(this: *mut Self) {
        if Self::is_open(this)
            && !vector::<*mut FunctionLiteral, allocator<*mut FunctionLiteral>>::empty(
                &raw const (*this).funcs_to_infer,
            )
        {
            vector::<*mut FunctionLiteral, allocator<*mut FunctionLiteral>>::pop_back(&raw mut (*this).funcs_to_infer);
        }
    }

    /// Infers a function name and leaves names collection state.
    #[inline]
    pub unsafe fn infer(this: *mut Self) {
        if !vector::<*mut FunctionLiteral, allocator<*mut FunctionLiteral>>::empty(&raw const (*this).funcs_to_infer) {
            Self::infer_functions_names(this);
        }
    }
}

impl NameType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::VariableName as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

rt::forward!(FuncNameInferrerName as New: new() -> Self = Self::new);

impl FuncNameInferrer {
    pub unsafe fn construct(this: *mut Self, ast_value_factory: *mut AstValueFactory) {
        (*this).ast_value_factory = ast_value_factory;
        <SmallVector<FuncNameInferrerName, 8>>::construct::<{ INLINE_SIZE_8 }>(&raw mut (*this).names_stack);
        (*this).funcs_to_infer = vector::<*mut FunctionLiteral, allocator<*mut FunctionLiteral>>::new();
        (*this).scope_depth = 0;
    }

    /// Pushes an enclosing the name of enclosing function onto names stack.
    pub unsafe fn push_enclosing_name(this: *mut Self, name: *const AstRawString) {
        // Enclosing name is a name of a constructor function. To check
        // that it is really a constructor, we check that it is not empty
        // and starts with a capital letter.
        if !AstRawString::is_empty(name) && Uppercase::is(AstRawString::first_character(name) as u32) {
            <SmallVector<FuncNameInferrerName, 8>>::push_back(
                &raw mut (*this).names_stack,
                FuncNameInferrerName::with_name(name, NameType::EnclosingConstructorName),
            );
        }
    }

    /// Pushes an encountered name onto names stack when in collection state.
    pub unsafe fn push_literal_name(this: *mut Self, name: *const AstRawString) {
        if Self::is_open(this) && name != AstValueFactory::prototype_string((*this).ast_value_factory) {
            <SmallVector<FuncNameInferrerName, 8>>::push_back(
                &raw mut (*this).names_stack,
                FuncNameInferrerName::with_name(name, NameType::LiteralName),
            );
        }
    }

    pub unsafe fn push_variable_name(this: *mut Self, name: *const AstRawString) {
        if Self::is_open(this) && name != AstValueFactory::dot_result_string((*this).ast_value_factory) {
            <SmallVector<FuncNameInferrerName, 8>>::push_back(
                &raw mut (*this).names_stack,
                FuncNameInferrerName::with_name(name, NameType::VariableName),
            );
        }
    }

    pub unsafe fn remove_async_keyword_from_end(this: *mut Self) {
        if Self::is_open(this) {
            check_gt_3!(
                <SmallVector<FuncNameInferrerName, 8>>::size(&raw const (*this).names_stack),
                0,
                c"names_stack_.size() > 0"
            );
            check!(
                AstRawString::is_one_byte_equal_to(
                    (*<SmallVector<FuncNameInferrerName, 8>>::back_mut(&raw mut (*this).names_stack)).name(),
                    c"async".as_ptr()
                ),
                c"names_stack_.back().name()->IsOneByteEqualTo(\"async\")"
            );
            <SmallVector<FuncNameInferrerName, 8>>::pop_back(&raw mut (*this).names_stack, 1);
        }
    }

    /// Constructs a full name in dotted notation from gathered names.
    pub unsafe fn make_name_from_stack(this: *mut Self) -> *mut AstConsString {
        if <SmallVector<FuncNameInferrerName, 8>>::empty(&raw const (*this).names_stack) {
            return AstValueFactory::empty_cons_string((*this).ast_value_factory);
        }
        let result = AstValueFactory::new_cons_string((*this).ast_value_factory);
        let mut it = <SmallVector<FuncNameInferrerName, 8>>::begin_mut(&raw mut (*this).names_stack);
        while it != <SmallVector<FuncNameInferrerName, 8>>::end_mut(&raw mut (*this).names_stack) {
            // Advance the iterator to be able to peek the next value.
            let current = it;
            it = it.add(1);
            // Skip consecutive variable declarations.
            if it != <SmallVector<FuncNameInferrerName, 8>>::end_mut(&raw mut (*this).names_stack)
                && matches!((*current).type_(), NameType::VariableName)
                && matches!((*it).type_(), NameType::VariableName)
            {
                continue;
            }
            // Add name. Separate names with ".".
            let zone = AstValueFactory::single_parse_zone((*this).ast_value_factory);
            if !AstConsString::is_empty(result) {
                AstConsString::add_string(result, zone, AstValueFactory::dot_string((*this).ast_value_factory));
            }
            AstConsString::add_string(result, zone, (*current).name());
        }
        result
    }

    /// Performs name inferring for added functions.
    pub unsafe fn infer_functions_names(this: *mut Self) {
        let func_name = Self::make_name_from_stack(this);
        for func in rt::values(
            vector::<*mut FunctionLiteral, allocator<*mut FunctionLiteral>>::begin_mut(&raw mut (*this).funcs_to_infer)
                .__i,
            vector::<*mut FunctionLiteral, allocator<*mut FunctionLiteral>>::end_mut(&raw mut (*this).funcs_to_infer)
                .__i,
        ) {
            FunctionLiteral::set_raw_inferred_name(func, func_name);
        }
        vector::<*mut FunctionLiteral, allocator<*mut FunctionLiteral>>::resize(&raw mut (*this).funcs_to_infer, 0);
    }
}
