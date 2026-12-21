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
use crate::src::base::logging::{check, check_gt_2, unreachable};
use crate::src::base::pointer_with_payload::PointerWithPayload;
use crate::src::base::small_vector::SmallVector;
use crate::src::strings::unicode::Uppercase;
use rt::{Place as _, Ptr, Text as _};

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
    pub ast_value_factory: Ptr<AstValueFactory>,
    pub names_stack: SmallVector<FuncNameInferrerName, 8>,
    pub funcs_to_infer: vector<Ptr<FunctionLiteral>, allocator<Ptr<FunctionLiteral>>>,
    pub scope_depth: usize,
}

impl FuncNameInferrer {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.funcs_to_infer.destroy();
        self.names_stack.destroy();
    }
}

/// To enter function name inference state, put a FuncNameInferrer::State
/// on the stack.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferrerState {
    pub fni: Ptr<FuncNameInferrer>,
    pub top: usize,
}

impl FuncNameInferrerState {
    #[inline]
    pub unsafe fn new(fni: Ptr<FuncNameInferrer>) -> Self {
        let this = Self { fni, top: fni.names_stack.size() };
        this.fni.m().scope_depth = this.fni.scope_depth.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::dcheck!(self.fni.is_open());
        self.fni.names_stack.resize_2(self.top);
        self.fni.m().scope_depth = self.fni.scope_depth.wrapping_sub(1);
    }
}

impl rt::Destroy for FuncNameInferrerState {
    #[inline(always)]
    unsafe fn destroy(this: *mut FuncNameInferrerState) { FuncNameInferrerState::destroy(&*this) }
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
        let this = Self { name_and_type: PointerWithPayload::new() };
        unreachable!()
    }

    #[inline]
    pub unsafe fn with_name(name: Ptr<AstRawString>, type_: NameType) -> Self {
        Self { name_and_type: PointerWithPayload::with_pointer_and_payload(name, type_) }
    }

    #[inline]
    pub unsafe fn name(self) -> Ptr<AstRawString> {
        self.name_and_type
            .get_pointer::<AstRawString, { PointerWithPayload::<AstRawString, NameType, 2>::POINTER_MASK }>()
    }

    #[inline]
    pub unsafe fn type_(self) -> NameType { self.name_and_type.get_payload() }
}

impl FuncNameInferrer {
    /// Returns whether we have entered name collection state.
    #[inline]
    pub unsafe fn is_open(&self) -> bool { self.scope_depth > 0 }

    /// Adds a function to infer name for.
    #[inline]
    pub unsafe fn add_function(&self, func_to_infer: Ptr<FunctionLiteral>) {
        if self.is_open() {
            self.funcs_to_infer.push_back_copy(func_to_infer);
        }
    }

    #[inline]
    pub unsafe fn remove_last_function(&self) {
        if self.is_open() && !self.funcs_to_infer.empty() {
            self.funcs_to_infer.pop_back();
        }
    }

    /// Infers a function name and leaves names collection state.
    #[inline]
    pub unsafe fn infer(&self) {
        rt::dcheck!(self.is_open());
        if !self.funcs_to_infer.empty() {
            self.infer_functions_names();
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
    pub unsafe fn construct(&self, ast_value_factory: Ptr<AstValueFactory>) {
        self.m().ast_value_factory = ast_value_factory;
        self.names_stack.construct();
        self.m().funcs_to_infer = vector::<Ptr<FunctionLiteral>, allocator<Ptr<FunctionLiteral>>>::new();
        self.m().scope_depth = 0;
    }

    /// Pushes an enclosing the name of enclosing function onto names stack.
    pub unsafe fn push_enclosing_name(&self, name: Ptr<AstRawString>) {
        // Enclosing name is a name of a constructor function. To check
        // that it is really a constructor, we check that it is not empty
        // and starts with a capital letter.
        if !name.is_empty() && Uppercase::is(name.first_character() as u32) {
            self.names_stack.push_back(FuncNameInferrerName::with_name(name, NameType::EnclosingConstructorName));
        }
    }

    /// Pushes an encountered name onto names stack when in collection state.
    pub unsafe fn push_literal_name(&self, name: Ptr<AstRawString>) {
        if self.is_open() && name != self.ast_value_factory.prototype_string() {
            self.names_stack.push_back(FuncNameInferrerName::with_name(name, NameType::LiteralName));
        }
    }

    pub unsafe fn push_variable_name(&self, name: Ptr<AstRawString>) {
        if self.is_open() && name != self.ast_value_factory.dot_result_string() {
            self.names_stack.push_back(FuncNameInferrerName::with_name(name, NameType::VariableName));
        }
    }

    pub unsafe fn remove_async_keyword_from_end(&self) {
        if self.is_open() {
            check_gt_2!(self.names_stack.size(), 0, c"names_stack_.size() > 0");
            check!(
                self.names_stack.back_mut().name().is_one_byte_equal_to(c"async".p()),
                c"names_stack_.back().name()->IsOneByteEqualTo(\"async\")"
            );
            self.names_stack.pop_back(1);
        }
    }

    /// Constructs a full name in dotted notation from gathered names.
    pub unsafe fn make_name_from_stack(&self) -> Ptr<AstConsString> {
        if self.names_stack.empty() {
            return self.ast_value_factory.empty_cons_string();
        }
        let result = self.ast_value_factory.new_cons_string();
        let mut it = self.names_stack.begin_mut();
        while it != self.names_stack.end_mut() {
            // Advance the iterator to be able to peek the next value.
            let current = it;
            it = it.add(1);
            // Skip consecutive variable declarations.
            if it != self.names_stack.end_mut()
                && matches!(current.type_(), NameType::VariableName)
                && matches!(it.type_(), NameType::VariableName)
            {
                continue;
            }
            // Add name. Separate names with ".".
            let zone = self.ast_value_factory.single_parse_zone();
            if !result.is_empty() {
                result.add_string(zone, self.ast_value_factory.dot_string());
            }
            result.add_string(zone, current.name());
        }
        result
    }

    /// Performs name inferring for added functions.
    pub unsafe fn infer_functions_names(&self) {
        let func_name = self.make_name_from_stack();
        for func in rt::values(self.funcs_to_infer.begin_mut().__i, self.funcs_to_infer.end_mut().__i) {
            func.set_raw_inferred_name(func_name);
        }
        self.funcs_to_infer.resize(0);
    }
}
