// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/scope.cc, experimental/redline/fast/scope.h

use crate::experimental::redline::base::log::{Log, StringPrintf, log_level};
use crate::experimental::redline::copies::lib::__algorithm::remove_if::remove_if_37d3;
use crate::experimental::redline::copies::lib::__functional::function::__Cr_function_fn_acf67;
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_Binding_ptr_ptr, __wrap_iter_const_Expression_ptr_ptr, __wrap_iter_const_Identifier_ptr_ptr,
    __wrap_iter_const_Scope_ptr_ptr, op_eq___wrap_iter_const_Binding_ptr_ptr_ref,
    op_eq___wrap_iter_const_Expression_ptr_ptr_ref, op_eq___wrap_iter_const_Identifier_ptr_ptr_ref,
    op_eq___wrap_iter_const_Scope_ptr_ptr_ref,
};
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{
    make_unique_ScopeAnalysis_0, unique_ptr_ScopeAnalysis,
};
use crate::experimental::redline::copies::lib::__vector::vector::{
    vector_AnnexBFunction, vector_Binding_ptr, vector_Expression_ptr, vector_Identifier_ptr, vector_Node_ptr,
    vector_PendingReference, vector_Scope_ptr, vector_Statement_ptr, vector_SwitchCase_ptr, vector_TemplateElement_ptr,
    vector_VariableDeclarator_ptr,
};
use crate::experimental::redline::copies::lib::deque::{deque_Binding, deque_Scope};
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::flat_hash_map::{
    flat_hash_map_Scope_ptr_48fa, flat_hash_map_string_view_c067,
};
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_string_view_8258;
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    raw_hash_map_1f97, raw_hash_map_fb3f,
};
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_iterator_ref_iterator_ref_12394, container_internal_op_eq_iterator_ref_iterator_ref_78b03,
    container_internal_op_ne_const_iterator_ref_const_iterator_ref_1b2af,
    container_internal_op_ne_iterator_ref_iterator_ref_fdff5, raw_hash_set_5e23, raw_hash_set_5e23_const_iterator,
    raw_hash_set_5e23_iterator, raw_hash_set_FlatHashSetPolicy_string_view, raw_hash_set_ae75,
    raw_hash_set_ae75_iterator,
};
use crate::experimental::redline::fast::ast::{
    BlockStatement, ClassData, Expression, FunctionData, Identifier, Node, NodeKindName, Statement,
    VariableDeclaration, assign_op, fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_e0fa2,
    fast_Walk_Lambda_Node_ptr_Lambda_ref_752_ec2e8, node_kind, variable_kind,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, string};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::src::copies::lib::__vector::vector::vector_u8;
use crate::third_party::libc__::src::src::string::to_string_i32;

pub unsafe fn ScopeKindName(kind: ScopeKind) -> *const i8 {
    match kind {
        scope_kind::kScript => return c"script".as_ptr(),
        scope_kind::kFunction => return c"function".as_ptr(),
        scope_kind::kArrow => return c"arrow".as_ptr(),
        scope_kind::kFunctionBody => return c"function-body".as_ptr(),
        scope_kind::kBlock => return c"block".as_ptr(),
        scope_kind::kCatch => return c"catch".as_ptr(),
        scope_kind::kClass => return c"class".as_ptr(),
        scope_kind::kStaticBlock => return c"static-block".as_ptr(),
        scope_kind::kFieldInit => return c"field-init".as_ptr(),
        scope_kind::kWith => return c"with".as_ptr(),
        _ => {}
    }
    c"?".as_ptr()
}

pub unsafe fn BindingKindName(kind: BindingKind) -> *const i8 {
    match kind {
        binding_kind::kVar => return c"var".as_ptr(),
        binding_kind::kLet => return c"let".as_ptr(),
        binding_kind::kConst => return c"const".as_ptr(),
        binding_kind::kUsing => return c"using".as_ptr(),
        binding_kind::kAwaitUsing => return c"await-using".as_ptr(),
        binding_kind::kFunction => return c"function".as_ptr(),
        binding_kind::kClass => return c"class".as_ptr(),
        binding_kind::kParameter => return c"param".as_ptr(),
        binding_kind::kCatchParameter => return c"catch-param".as_ptr(),
        binding_kind::kFunctionName => return c"function-name".as_ptr(),
        binding_kind::kClassName => return c"class-name".as_ptr(),
        binding_kind::kImplicit => return c"implicit".as_ptr(),
        _ => {}
    }
    c"?".as_ptr()
}

impl Binding {
    pub unsafe fn safe_to_rename(this: *const Self) -> bool {
        if (*this).kind == binding_kind::kImplicit {
            return false;
        }
        if (*this).pinned || (*this).has_dynamic_reference {
            return false;
        }
        if (*this).scope.is_null() {
            return false;
        }
        if Scope::is_dynamic((*this).scope) || (*(*this).scope).dynamic_inside {
            return false;
        }
        // Declaring `arguments` changes whether and where the arguments object
        // exists; leave the name alone in either direction.
        if op_eq_i8_char_traits_i8_1((*this).name, string_view { __data_: c"arguments".as_ptr(), __size_: 9 }) {
            return false;
        }
        // Script-level bindings are reachable by name from outside the program
        // text: other scripts, `new Function` bodies, indirect eval, and for
        // `var`/function declarations also as properties of the global object.
        if (*(*this).scope).kind == scope_kind::kScript {
            return false;
        }
        true
    }
}

impl Scope {
    pub unsafe fn is_dynamic(this: *const Self) -> bool {
        let mut s = this;
        while !s.is_null() {
            if (*s).kind == scope_kind::kWith || (*s).has_direct_eval {
                return true;
            }
            s = (*s).parent;
        }
        false
    }

    pub unsafe fn var_scope(this: *mut Self) -> *mut Self {
        let mut s = this;
        while !Self::is_var_scope(s) && !(*s).parent.is_null() {
            s = (*s).parent;
        }
        s
    }

    pub unsafe fn var_scope_const(this: *const Self) -> *const Self { Self::var_scope(this as *mut Self) }

    pub unsafe fn this_scope(this: *const Self) -> *const Self {
        let mut s = this;
        while !s.is_null() {
            if (*s).kind == scope_kind::kFunction
                || (*s).kind == scope_kind::kStaticBlock
                || (*s).kind == scope_kind::kFieldInit
            {
                return s;
            }
            s = (*s).parent;
        }
        std::ptr::null::<Self>()
    }

    pub unsafe fn Lookup(this: *const Self, name: string_view) -> *mut Binding {
        let mut s = this;
        while !s.is_null() {
            let it = raw_hash_set_5e23::find_string_view_const(&raw const (*s).by_name.base.base, &raw const name);
            if container_internal_op_ne_const_iterator_ref_const_iterator_ref_1b2af(
                &raw const it,
                &raw_hash_set_5e23::end_const(&raw const (*s).by_name.base.base),
            ) {
                return (*raw_hash_set_5e23_const_iterator::op_arrow(&raw const it)).second;
            }
            s = (*s).parent;
        }
        std::ptr::null_mut::<Binding>()
    }

    pub unsafe fn Depth(this: *const Self) -> i32 {
        let mut depth: i32 = 0;
        let mut s = (*this).parent as *const Self;
        while !s.is_null() {
            depth = depth.wrapping_add(1);
            s = (*s).parent;
        }
        depth
    }
}

pub unsafe fn CollectBoundIdentifiers(pattern: *mut Node, out: *mut vector_Identifier_ptr) {
    if pattern.is_null() {
        return;
    }
    match (*pattern).kind {
        node_kind::kIdentifier => {
            vector_Identifier_ptr::__Cr_push_back_Identifier_ptr_ref_8f392(out, &mut Node::Cast_Identifier(pattern));
        }
        node_kind::kObjectPattern => {
            let range_1: *mut vector_Node_ptr = &raw mut (*Node::Cast_ObjectPattern(pattern)).properties;
            for property in rt::values(vector_Node_ptr::begin(range_1).__i_, vector_Node_ptr::end(range_1).__i_) {
                let p = Node::As_Property(property);
                if !p.is_null() {
                    CollectBoundIdentifiers((*p).value as *mut Node, out);
                } else {
                    CollectBoundIdentifiers(property, out);
                }
            }
        }
        node_kind::kArrayPattern => {
            let range_2: *mut vector_Expression_ptr = &raw mut (*Node::Cast_ArrayPattern(pattern)).elements;
            for element in
                rt::values(vector_Expression_ptr::begin(range_2).__i_, vector_Expression_ptr::end(range_2).__i_)
            {
                CollectBoundIdentifiers(element as *mut Node, out);
            }
        }
        node_kind::kAssignmentPattern => {
            CollectBoundIdentifiers((*Node::Cast_AssignmentPattern(pattern)).left as *mut Node, out);
        }
        node_kind::kRestElement => {
            CollectBoundIdentifiers((*Node::Cast_RestElement(pattern)).argument as *mut Node, out);
        }
        _ => {}
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeBuilder {
    pub analysis_: *mut ScopeAnalysis,
    pub current_: *mut Scope,
    pub pending_: vector_PendingReference,
    pub annex_b_functions_: vector_AnnexBFunction,
    pub names_function_ids_: vector_Identifier_ptr,
    // Names of the function declarations directly in a kFunctionBody scope.
    pub body_function_names_: flat_hash_map_Scope_ptr_48fa,
}

impl rt::Destroy for ScopeBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopeBuilder) { ScopeBuilder::dtor(this) }
}

impl ScopeBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        flat_hash_map_Scope_ptr_48fa::dtor(&raw mut (*this).body_function_names_);
        vector_Identifier_ptr::dtor(&raw mut (*this).names_function_ids_);
        vector_AnnexBFunction::dtor(&raw mut (*this).annex_b_functions_);
        vector_PendingReference::dtor(&raw mut (*this).pending_);
    }

    #[inline]
    pub unsafe fn new(analysis: *mut ScopeAnalysis) -> Self {
        Self {
            analysis_: analysis,
            current_: std::ptr::null_mut::<Scope>(),
            pending_: vector_PendingReference::new(),
            annex_b_functions_: vector_AnnexBFunction::new(),
            names_function_ids_: vector_Identifier_ptr::new(),
            body_function_names_: flat_hash_map_Scope_ptr_48fa::new(),
        }
    }

    #[inline]
    pub unsafe fn Build(this: *mut Self, tree: *mut Tree) {
        let program = Tree::root(tree);
        let root = Self::NewScope(this, scope_kind::kScript, program as *mut Node);
        (*root).strict = (*program).strict;
        (*(*this).analysis_).root_ = root;
        (*this).current_ = root;
        let range_1: *mut vector_Statement_ptr = &raw mut (*program).body;
        for statement in rt::values(vector_Statement_ptr::begin(range_1).__i_, vector_Statement_ptr::end(range_1).__i_)
        {
            Self::VisitStatement(this, statement);
        }
        Self::Resolve(this);
        Self::PinAnnexBFunctions(this);
        for identifier in rt::values(
            vector_Identifier_ptr::begin(&raw mut (*this).names_function_ids_).__i_,
            vector_Identifier_ptr::end(&raw mut (*this).names_function_ids_).__i_,
        ) {
            let binding = ScopeAnalysis::BindingOf((*this).analysis_, identifier);
            if !binding.is_null() {
                (*binding).names_function = true;
            }
        }
        Self::FillMissingScopes(this, program as *mut Node);
        Self::PropagateDynamic(root);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeBuilder_PendingReference {
    pub identifier: *mut Identifier,
    pub scope: *mut Scope,
    pub is_write: bool,
}

impl ScopeBuilder {
    #[inline]
    pub unsafe fn NewScope(this: *mut Self, kind: ScopeKind, node: *mut Node) -> *mut Scope {
        let scope = ScopeAnalysis::NewScope((*this).analysis_);
        (*scope).kind = kind;
        (*scope).node = node;
        (*scope).parent = (*this).current_;
        (*scope).start = (*node).start;
        (*scope).end = (*node).end;
        if !(*this).current_.is_null() {
            (*scope).strict = (*(*this).current_).strict;
            (*scope).is_async = (*(*this).current_).is_async;
            (*scope).is_generator = (*(*this).current_).is_generator;
            vector_Scope_ptr::__Cr_push_back_Scope_ptr_ref_d39f9(
                &raw mut (*(*this).current_).children,
                &raw const scope,
            );
        }
        if !node.is_null() {
            ScopeAnalysis::SetScopeOf((*this).analysis_, node, scope);
        }
        scope
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeBuilder_ScopeGuard {
    pub builder_: *mut ScopeBuilder,
    pub saved_: *mut Scope,
}

impl rt::Destroy for ScopeBuilder_ScopeGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopeBuilder_ScopeGuard) { ScopeBuilder_ScopeGuard::dtor(this) }
}

impl ScopeBuilder_ScopeGuard {
    #[inline]
    pub unsafe fn new(builder: *mut ScopeBuilder, scope: *mut Scope) -> Self {
        let this = Self { builder_: builder, saved_: (*builder).current_ };
        (*this.builder_).current_ = scope;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { (*(*this).builder_).current_ = (*this).saved_; }
}

impl ScopeBuilder {
    #[inline]
    pub unsafe fn Enter(this: *mut Self, node: *mut Node) {
        if !node.is_null() {
            ScopeAnalysis::SetScopeIfUnset((*this).analysis_, node, (*this).current_);
        }
    }

    #[inline]
    pub unsafe fn NoteName(this: *mut Self, name: string_view) {
        raw_hash_set_FlatHashSetPolicy_string_view::insert(&raw mut (*(*this).analysis_).all_names_.base, name);
    }

    #[inline]
    pub unsafe fn Declare(
        this: *mut Self,
        identifier: *mut Identifier,
        kind: BindingKind,
        declaration: *mut Node,
        scope: *mut Scope,
    ) -> *mut Binding {
        Self::NoteName(this, (*identifier).name);
        ScopeAnalysis::AddFlag((*this).analysis_, identifier, scope_analysis_id_flag::kIsDeclaration);
        if kind == binding_kind::kVar {
            let merged = Self::VarMergeTarget(this, (*identifier).name, scope);
            if !merged.is_null() {
                vector_Identifier_ptr::__Cr_push_back_Identifier_ptr_ref_91cb7(
                    &raw mut (*merged).declarations,
                    &raw const identifier,
                );
                ScopeAnalysis::SetBindingOf((*this).analysis_, identifier, merged);
                Self::PinCatchParameterRedeclaration(this, merged);
                return merged;
            }
        }
        let mut result: *mut Binding = std::ptr::null_mut::<Binding>();
        let it =
            raw_hash_set_5e23::find_string_view(&raw mut (*scope).by_name.base.base, &raw const (*identifier).name);
        if container_internal_op_ne_iterator_ref_iterator_ref_fdff5(
            &raw const it,
            &raw_hash_set_5e23::end(&raw mut (*scope).by_name.base.base),
        ) {
            let existing = (*raw_hash_set_5e23_iterator::op_arrow(&raw const it)).second;
            let existing_is_inner_name: bool =
                (*existing).kind == binding_kind::kFunctionName || (*existing).kind == binding_kind::kClassName;
            if !existing_is_inner_name {
                // Redeclaration (`var x; var x;`, or an early error we tolerate):
                // one binding, several declaration sites. `var x; function x(){}`
                // is a function binding (its name is observable).
                vector_Identifier_ptr::__Cr_push_back_Identifier_ptr_ref_91cb7(
                    &raw mut (*existing).declarations,
                    &raw const identifier,
                );
                if kind == binding_kind::kFunction && (*existing).kind == binding_kind::kVar {
                    (*existing).kind = binding_kind::kFunction;
                }
                ScopeAnalysis::SetBindingOf((*this).analysis_, identifier, existing);
                result = existing;
            }
        }
        if result.is_null() {
            let binding = ScopeAnalysis::NewBinding((*this).analysis_);
            (*binding).name = (*identifier).name;
            (*binding).kind = kind;
            (*binding).scope = scope;
            (*binding).identifier = identifier;
            (*binding).declaration = declaration;
            vector_Identifier_ptr::__Cr_push_back_Identifier_ptr_ref_91cb7(
                &raw mut (*binding).declarations,
                &raw const identifier,
            );
            result = binding;
            vector_Binding_ptr::__Cr_push_back_Binding_ptr_ref_6a382(&raw mut (*scope).bindings, &raw const result);
            *raw_hash_map_fb3f::op_index_string_view_75cc(&raw mut (*scope).by_name.base, &raw const (*result).name) =
                result;
            ScopeAnalysis::SetBindingOf((*this).analysis_, identifier, result);
        }
        if kind == binding_kind::kVar {
            Self::PinCatchParameterRedeclaration(this, result);
        }
        result
    }

    // A `var` does not always create a binding of its own:
    // - in the separate body scope of a function with non-simple parameters,
    //   `var x` where `x` is a parameter creates a body binding that is
    //   initialized from the parameter; treating both as one binding keeps
    //   renaming sound (closures in parameter defaults do not observe body
    //   writes, which a later dataflow analysis may want to model);
    // - `var arguments` in a function keeps the implicit arguments object.
    #[inline]
    pub unsafe fn VarMergeTarget(this: *mut Self, name: string_view, var_scope: *mut Scope) -> *mut Binding {
        let mut function_scope = var_scope;
        if (*var_scope).kind == scope_kind::kFunctionBody {
            function_scope = (*var_scope).parent;
            let it = raw_hash_set_5e23::find_string_view(&raw mut (*function_scope).by_name.base.base, &raw const name);
            if container_internal_op_ne_iterator_ref_iterator_ref_fdff5(
                &raw const it,
                &raw_hash_set_5e23::end(&raw mut (*function_scope).by_name.base.base),
            ) && (*(*raw_hash_set_5e23_iterator::op_arrow(&raw const it)).second).kind == binding_kind::kParameter
            {
                // Unless a function declaration in the body owns the name: then
                // the body binding starts out as that function, not the parameter.
                let names = raw_hash_set_ae75::find_Scope_ptr(
                    &raw mut (*this).body_function_names_.base.base,
                    &raw const var_scope,
                );
                if container_internal_op_eq_iterator_ref_iterator_ref_12394(
                    &raw const names,
                    &raw_hash_set_ae75::end(&raw mut (*this).body_function_names_.base.base),
                ) || raw_hash_set_FlatHashSetPolicy_string_view::count_string_view(
                    &raw const (*raw_hash_set_ae75_iterator::op_arrow(&raw const names)).second.base,
                    &raw const name,
                ) == 0
                {
                    return (*raw_hash_set_5e23_iterator::op_arrow(&raw const it)).second;
                }
            }
        }
        if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"arguments".as_ptr(), __size_: 9 })
            && (*function_scope).kind == scope_kind::kFunction
        {
            let it = raw_hash_set_5e23::find_string_view(&raw mut (*function_scope).by_name.base.base, &raw const name);
            if container_internal_op_eq_iterator_ref_iterator_ref_78b03(
                &raw const it,
                &raw_hash_set_5e23::end(&raw mut (*function_scope).by_name.base.base),
            ) {
                return Self::ImplicitArguments(this, function_scope);
            }
            if (*(*raw_hash_set_5e23_iterator::op_arrow(&raw const it)).second).kind == binding_kind::kImplicit {
                return (*raw_hash_set_5e23_iterator::op_arrow(&raw const it)).second;
            }
        }
        std::ptr::null_mut::<Binding>()
    }

    // Annex B.3.4: `var e` inside `catch (e)` is allowed in sloppy and strict
    // code alike; the declaration hoists as usual but its initializer assigns
    // the catch parameter. Neither binding can be renamed on its own.
    #[inline]
    pub unsafe fn PinCatchParameterRedeclaration(this: *mut Self, var_binding: *mut Binding) {
        let mut s = (*this).current_;
        while !s.is_null() && s != (*var_binding).scope {
            'next: {
                if (*s).kind != scope_kind::kCatch {
                    break 'next;
                }
                let it = raw_hash_set_5e23::find_string_view(
                    &raw mut (*s).by_name.base.base,
                    &raw const (*var_binding).name,
                );
                if container_internal_op_ne_iterator_ref_iterator_ref_fdff5(
                    &raw const it,
                    &raw_hash_set_5e23::end(&raw mut (*s).by_name.base.base),
                ) && (*(*raw_hash_set_5e23_iterator::op_arrow(&raw const it)).second).kind
                    == binding_kind::kCatchParameter
                {
                    (*(*raw_hash_set_5e23_iterator::op_arrow(&raw const it)).second).pinned = true;
                    (*var_binding).pinned = true;
                }
            }
            s = (*s).parent;
        }
    }

    #[inline]
    pub unsafe fn Reference(this: *mut Self, identifier: *mut Identifier, is_write: bool) {
        Self::NoteName(this, (*identifier).name);
        Self::Enter(this, &raw mut (*identifier).base.base);
        ScopeAnalysis::AddFlag((*this).analysis_, identifier, scope_analysis_id_flag::kIsReference);
        vector_PendingReference::push_back(
            &raw mut (*this).pending_,
            &mut ScopeBuilder_PendingReference { identifier, scope: (*this).current_, is_write },
        );
    }

    #[inline]
    pub unsafe fn VisitStatements(this: *mut Self, statements: *const vector_Statement_ptr) {
        for statement in rt::values(
            vector_Statement_ptr::begin_const(statements).__i_,
            vector_Statement_ptr::end_const(statements).__i_,
        ) {
            Self::VisitStatement(this, statement);
        }
    }

    #[inline]
    pub unsafe fn VisitBlockBody(this: *mut Self, block: *mut BlockStatement) {
        // The statements of a block whose scope was already created.
        Self::Enter(this, &raw mut (*block).base.base);
        Self::VisitStatements(this, &raw const (*block).body);
    }

    #[inline]
    pub unsafe fn VisitBlock(this: *mut Self, block: *mut BlockStatement) {
        let scope = Self::NewScope(this, scope_kind::kBlock, &raw mut (*block).base.base);
        let _guard = rt::scoped(ScopeBuilder_ScopeGuard::new(this, scope));
        Self::VisitStatements(this, &raw const (*block).body);
    }

    #[inline]
    pub unsafe fn VisitStatement(this: *mut Self, statement: *mut Statement) {
        if statement.is_null() {
            return;
        }
        Self::Enter(this, statement as *mut Node);
        match (*statement).base.kind {
            node_kind::kExpressionStatement => {
                Self::VisitExpression(this, (*Node::Cast_ExpressionStatement(statement as *mut Node)).expression);
            }
            node_kind::kBlockStatement => {
                Self::VisitBlock(this, Node::Cast_BlockStatement(statement as *mut Node));
            }
            node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
            node_kind::kWithStatement => {
                let s = Node::Cast_WithStatement(statement as *mut Node);
                Self::VisitExpression(this, (*s).object);
                let scope = Self::NewScope(this, scope_kind::kWith, &raw mut (*s).base.base);
                let _guard = rt::scoped(ScopeBuilder_ScopeGuard::new(this, scope));
                Self::VisitStatement(this, (*s).body);
            }
            node_kind::kReturnStatement => {
                Self::VisitExpression(this, (*Node::Cast_ReturnStatement(statement as *mut Node)).argument);
            }
            node_kind::kThrowStatement => {
                Self::VisitExpression(this, (*Node::Cast_ThrowStatement(statement as *mut Node)).argument);
            }
            node_kind::kLabeledStatement => {
                let s = Node::Cast_LabeledStatement(statement as *mut Node);
                Self::NoteName(this, (*(*s).label).name);
                Self::Enter(this, &raw mut (*(*s).label).base.base);
                Self::VisitStatement(this, (*s).body);
            }
            node_kind::kBreakStatement => {
                let s = Node::Cast_BreakStatement(statement as *mut Node);
                if !(*s).label.is_null() {
                    Self::NoteName(this, (*(*s).label).name);
                    Self::Enter(this, &raw mut (*(*s).label).base.base);
                }
            }
            node_kind::kContinueStatement => {
                let s = Node::Cast_ContinueStatement(statement as *mut Node);
                if !(*s).label.is_null() {
                    Self::NoteName(this, (*(*s).label).name);
                    Self::Enter(this, &raw mut (*(*s).label).base.base);
                }
            }
            node_kind::kIfStatement => {
                let s = Node::Cast_IfStatement(statement as *mut Node);
                Self::VisitExpression(this, (*s).test);
                Self::VisitStatement(this, (*s).consequent);
                Self::VisitStatement(this, (*s).alternate);
            }
            node_kind::kSwitchStatement => {
                let s = Node::Cast_SwitchStatement(statement as *mut Node);
                Self::VisitExpression(this, (*s).discriminant);
                let scope = Self::NewScope(this, scope_kind::kBlock, &raw mut (*s).base.base);
                let _guard_2 = rt::scoped(ScopeBuilder_ScopeGuard::new(this, scope));
                let range_1: *mut vector_SwitchCase_ptr = &raw mut (*s).cases;
                for switch_case in
                    rt::values(vector_SwitchCase_ptr::begin(range_1).__i_, vector_SwitchCase_ptr::end(range_1).__i_)
                {
                    Self::Enter(this, switch_case as *mut Node);
                    Self::VisitExpression(this, (*switch_case).test);
                    Self::VisitStatements(this, &raw const (*switch_case).consequent);
                }
            }
            node_kind::kTryStatement => {
                let s = Node::Cast_TryStatement(statement as *mut Node);
                Self::VisitBlock(this, (*s).block);
                if !(*s).handler.is_null() {
                    let scope = Self::NewScope(this, scope_kind::kCatch, (*s).handler as *mut Node);
                    let _guard_3 = rt::scoped(ScopeBuilder_ScopeGuard::new(this, scope));
                    if !(*(*s).handler).param.is_null() {
                        Self::VisitBindingPattern(
                            this,
                            (*(*s).handler).param as *mut Node,
                            binding_kind::kCatchParameter,
                            (*s).handler as *mut Node,
                        );
                    }
                    Self::VisitBlock(this, (*(*s).handler).body);
                }
                if !(*s).finalizer.is_null() {
                    Self::VisitBlock(this, (*s).finalizer);
                }
            }
            node_kind::kWhileStatement => {
                let s = Node::Cast_WhileStatement(statement as *mut Node);
                Self::VisitExpression(this, (*s).test);
                Self::VisitStatement(this, (*s).body);
            }
            node_kind::kDoWhileStatement => {
                let s = Node::Cast_DoWhileStatement(statement as *mut Node);
                Self::VisitStatement(this, (*s).body);
                Self::VisitExpression(this, (*s).test);
            }
            node_kind::kForStatement => {
                let s = Node::Cast_ForStatement(statement as *mut Node);
                let scope: *mut Scope = if Self::HasLexicalDeclaration((*s).init) {
                    Self::NewScope(this, scope_kind::kBlock, &raw mut (*s).base.base)
                } else {
                    (*this).current_
                };
                let _guard_4 = rt::scoped(ScopeBuilder_ScopeGuard::new(this, scope));
                if !(*s).init.is_null() {
                    let declaration = Node::As_VariableDeclaration((*s).init);
                    if !declaration.is_null() {
                        Self::VisitVariableDeclaration(this, declaration);
                    } else {
                        Self::VisitExpression(this, Node::Cast_Expression((*s).init));
                    }
                }
                Self::VisitExpression(this, (*s).test);
                Self::VisitExpression(this, (*s).update);
                Self::VisitStatement(this, (*s).body);
            }
            node_kind::kForInStatement => {
                let s = Node::Cast_ForInStatement(statement as *mut Node);
                Self::VisitForEach(this, s as *mut Statement, (*s).left, (*s).right, (*s).body);
            }
            node_kind::kForOfStatement => {
                let s = Node::Cast_ForOfStatement(statement as *mut Node);
                Self::VisitForEach(this, s as *mut Statement, (*s).left, (*s).right, (*s).body);
            }
            node_kind::kFunctionDeclaration => {
                let fn_ = Node::Cast_FunctionDeclaration(statement as *mut Node);
                if !(*fn_).base_FunctionData.name.is_null() {
                    let binding = Self::Declare(
                        this,
                        (*fn_).base_FunctionData.name,
                        binding_kind::kFunction,
                        fn_ as *mut Node,
                        (*this).current_,
                    );
                    Self::Enter(this, &raw mut (*(*fn_).base_FunctionData.name).base.base);
                    // Annex B.3.3: in sloppy code a plain function declared in a block
                    // is also hoisted as a `var` to the enclosing function scope,
                    // unless a lexical declaration of the same name is in the way.
                    if !(*(*this).current_).strict
                        && !Scope::is_var_scope((*this).current_)
                        && !(*fn_).base_FunctionData.is_async
                        && !(*fn_).base_FunctionData.is_generator
                    {
                        (*binding).pinned = true;
                        vector_AnnexBFunction::push_back(
                            &raw mut (*this).annex_b_functions_,
                            &mut ScopeBuilder_AnnexBFunction {
                                var_scope: Scope::var_scope((*this).current_),
                                name: (*(*fn_).base_FunctionData.name).name,
                            },
                        );
                    }
                }
                Self::VisitFunction(
                    this,
                    if fn_.is_null() {
                        std::ptr::null_mut::<FunctionData>()
                    } else {
                        &raw mut (*fn_).base_FunctionData
                    },
                    fn_ as *mut Node,
                    false,
                    false,
                );
            }
            node_kind::kVariableDeclaration => {
                Self::VisitVariableDeclaration(this, Node::Cast_VariableDeclaration(statement as *mut Node));
            }
            node_kind::kClassDeclaration => {
                let cls = Node::Cast_ClassDeclaration(statement as *mut Node);
                if !(*cls).base_ClassData.name.is_null() {
                    Self::Declare(
                        this,
                        (*cls).base_ClassData.name,
                        binding_kind::kClass,
                        &raw mut (*cls).base_Statement.base,
                        (*this).current_,
                    );
                    Self::Enter(this, &raw mut (*(*cls).base_ClassData.name).base.base);
                }
                Self::VisitClass(
                    this,
                    if cls.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*cls).base_ClassData },
                    &raw mut (*cls).base_Statement.base,
                    false,
                );
            }
            _ => {
                Log(
                    log_level::kWarning,
                    c"scope".as_ptr(),
                    c"Unhandled statement kind %s".as_ptr(),
                    rt::va!(NodeKindName((*statement).base.kind)),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn HasLexicalDeclaration(node: *mut Node) -> bool {
        let declaration: *mut VariableDeclaration = if node.is_null() {
            std::ptr::null_mut::<VariableDeclaration>()
        } else {
            Node::As_VariableDeclaration(node)
        };
        !declaration.is_null() && (*declaration).declaration_kind != variable_kind::kVar
    }

    #[inline]
    pub unsafe fn VisitForEach(
        this: *mut Self,
        loop_: *mut Statement,
        left: *mut Node,
        right: *mut Expression,
        body: *mut Statement,
    ) {
        let scope: *mut Scope = if Self::HasLexicalDeclaration(left) {
            Self::NewScope(this, scope_kind::kBlock, loop_ as *mut Node)
        } else {
            (*this).current_
        };
        let _guard = rt::scoped(ScopeBuilder_ScopeGuard::new(this, scope));
        let declaration = Node::As_VariableDeclaration(left);
        if !declaration.is_null() {
            Self::VisitVariableDeclaration(this, declaration);
        } else {
            Self::VisitAssignmentTarget(this, Node::Cast_Expression(left));
        }
        Self::VisitExpression(this, right);
        Self::VisitStatement(this, body);
    }

    #[inline]
    pub unsafe fn VisitVariableDeclaration(this: *mut Self, declaration: *mut VariableDeclaration) {
        Self::Enter(this, &raw mut (*declaration).base.base);
        let mut kind: BindingKind = binding_kind::kVar;
        match (*declaration).declaration_kind {
            variable_kind::kVar => {
                kind = binding_kind::kVar;
            }
            variable_kind::kLet => {
                kind = binding_kind::kLet;
            }
            variable_kind::kConst => {
                kind = binding_kind::kConst;
            }
            variable_kind::kUsing => {
                kind = binding_kind::kUsing;
            }
            variable_kind::kAwaitUsing => {
                kind = binding_kind::kAwaitUsing;
            }
            _ => {}
        }
        let range_1: *mut vector_VariableDeclarator_ptr = &raw mut (*declaration).declarations;
        for declarator in rt::values(
            vector_VariableDeclarator_ptr::begin(range_1).__i_,
            vector_VariableDeclarator_ptr::end(range_1).__i_,
        ) {
            Self::Enter(this, declarator as *mut Node);
            Self::VisitBindingPattern(this, (*declarator).target as *mut Node, kind, declarator as *mut Node);
            Self::VisitExpression(this, (*declarator).init);
            Self::NoteNameInference(this, (*declarator).target as *mut Node, (*declarator).init);
        }
    }

    // `x = function() {}`, `let x = class {}`, `[x = () => {}] = a`: the
    // function's `name` property is taken from the binding.
    #[inline]
    pub unsafe fn IsAnonymousFunctionDefinition(e: *mut Expression) -> bool {
        if e.is_null() {
            return false;
        }
        match (*e).base.kind {
            node_kind::kArrowFunctionExpression => true,
            node_kind::kFunctionExpression => {
                (*Node::Cast_FunctionExpression(e as *mut Node)).base_FunctionData.name.is_null()
            }
            node_kind::kClassExpression => (*Node::Cast_ClassExpression(e as *mut Node)).base_ClassData.name.is_null(),
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn NoteNameInference(this: *mut Self, target: *mut Node, value: *mut Expression) {
        if target.is_null() || (*target).kind != node_kind::kIdentifier {
            return;
        }
        if !Self::IsAnonymousFunctionDefinition(value) {
            return;
        }
        vector_Identifier_ptr::__Cr_push_back_Identifier_ptr_ref_8f392(
            &raw mut (*this).names_function_ids_,
            &mut Node::Cast_Identifier(target),
        );
    }

    // Declares the identifiers of a binding pattern; default values and
    // computed keys are expressions evaluated in the current scope.
    #[inline]
    pub unsafe fn VisitBindingPattern(this: *mut Self, pattern: *mut Node, kind: BindingKind, declaration: *mut Node) {
        if pattern.is_null() {
            return;
        }
        Self::Enter(this, pattern);
        match (*pattern).kind {
            node_kind::kIdentifier => {
                let scope: *mut Scope =
                    if kind == binding_kind::kVar { Scope::var_scope((*this).current_) } else { (*this).current_ };
                Self::Declare(this, Node::Cast_Identifier(pattern), kind, declaration, scope);
            }
            node_kind::kObjectPattern => {
                let range_1: *mut vector_Node_ptr = &raw mut (*Node::Cast_ObjectPattern(pattern)).properties;
                for property in rt::values(vector_Node_ptr::begin(range_1).__i_, vector_Node_ptr::end(range_1).__i_) {
                    Self::Enter(this, property);
                    let p = Node::As_Property(property);
                    if !p.is_null() {
                        Self::VisitPropertyKey(this, (*p).key, (*p).computed);
                        Self::VisitBindingPattern(this, (*p).value as *mut Node, kind, declaration);
                    } else {
                        Self::VisitBindingPattern(this, property, kind, declaration);
                    }
                }
            }
            node_kind::kArrayPattern => {
                let range_2: *mut vector_Expression_ptr = &raw mut (*Node::Cast_ArrayPattern(pattern)).elements;
                for element in
                    rt::values(vector_Expression_ptr::begin(range_2).__i_, vector_Expression_ptr::end(range_2).__i_)
                {
                    Self::VisitBindingPattern(this, element as *mut Node, kind, declaration);
                }
            }
            node_kind::kAssignmentPattern => {
                let p = Node::Cast_AssignmentPattern(pattern);
                Self::VisitBindingPattern(this, (*p).left as *mut Node, kind, declaration);
                Self::VisitExpression(this, (*p).right);
                Self::NoteNameInference(this, (*p).left as *mut Node, (*p).right);
            }
            node_kind::kRestElement => {
                Self::VisitBindingPattern(
                    this,
                    (*Node::Cast_RestElement(pattern)).argument as *mut Node,
                    kind,
                    declaration,
                );
            }
            _ => {
                // Not a pattern (e.g. a MemberExpression in a sloppy for-in head
                // that the parser let through): treat as an assignment target.
                Self::VisitAssignmentTarget(this, Node::Cast_Expression(pattern));
            }
        }
    }

    #[inline]
    pub unsafe fn VisitPropertyKey(this: *mut Self, key: *mut Expression, computed: bool) {
        if key.is_null() {
            return;
        }
        if computed {
            Self::VisitExpression(this, key);
            return;
        }
        Self::Enter(this, key as *mut Node);
        let id = Node::As_Identifier(key as *mut Node);
        if !id.is_null() {
            Self::NoteName(this, (*id).name);
        }
        let id = Node::As_PrivateIdentifier(key as *mut Node);
        if !id.is_null() {
            Self::NoteName(this, (*id).name);
        }
    }

    #[inline]
    pub unsafe fn VisitExpressions(this: *mut Self, expressions: *const vector_Expression_ptr) {
        for expression in rt::values(
            vector_Expression_ptr::begin_const(expressions).__i_,
            vector_Expression_ptr::end_const(expressions).__i_,
        ) {
            Self::VisitExpression(this, expression);
        }
    }

    // An expression in assignment-target position: identifiers are writes,
    // patterns bind nothing (they assign to existing targets).
    #[inline]
    pub unsafe fn VisitAssignmentTarget(this: *mut Self, target: *mut Expression) {
        if target.is_null() {
            return;
        }
        Self::Enter(this, target as *mut Node);
        match (*target).base.kind {
            node_kind::kIdentifier => {
                Self::Reference(this, Node::Cast_Identifier(target as *mut Node), true);
            }
            node_kind::kObjectPattern => {
                let range_1: *mut vector_Node_ptr =
                    &raw mut (*Node::Cast_ObjectPattern(target as *mut Node)).properties;
                for property in rt::values(vector_Node_ptr::begin(range_1).__i_, vector_Node_ptr::end(range_1).__i_) {
                    Self::Enter(this, property);
                    let p = Node::As_Property(property);
                    if !p.is_null() {
                        Self::VisitPropertyKey(this, (*p).key, (*p).computed);
                        Self::VisitAssignmentTarget(this, (*p).value);
                    } else {
                        Self::VisitAssignmentTarget(this, Node::Cast_Expression(property));
                    }
                }
            }
            node_kind::kArrayPattern => {
                let range_2: *mut vector_Expression_ptr =
                    &raw mut (*Node::Cast_ArrayPattern(target as *mut Node)).elements;
                for element in
                    rt::values(vector_Expression_ptr::begin(range_2).__i_, vector_Expression_ptr::end(range_2).__i_)
                {
                    Self::VisitAssignmentTarget(this, element);
                }
            }
            node_kind::kAssignmentPattern => {
                let p = Node::Cast_AssignmentPattern(target as *mut Node);
                Self::VisitAssignmentTarget(this, (*p).left);
                Self::VisitExpression(this, (*p).right);
                Self::NoteNameInference(this, (*p).left as *mut Node, (*p).right);
            }
            node_kind::kRestElement => {
                Self::VisitAssignmentTarget(this, (*Node::Cast_RestElement(target as *mut Node)).argument);
            }
            _ => {
                Self::VisitExpression(this, target);
            }
        }
    }

    #[inline]
    pub unsafe fn VisitExpression(this: *mut Self, e: *mut Expression) {
        if e.is_null() {
            return;
        }
        Self::Enter(this, e as *mut Node);
        match (*e).base.kind {
            node_kind::kIdentifier => {
                Self::Reference(this, Node::Cast_Identifier(e as *mut Node), false);
            }
            node_kind::kPrivateIdentifier => {
                Self::NoteName(this, (*Node::Cast_PrivateIdentifier(e as *mut Node)).name);
            }
            node_kind::kNullLiteral
            | node_kind::kBooleanLiteral
            | node_kind::kNumericLiteral
            | node_kind::kBigIntLiteral
            | node_kind::kStringLiteral
            | node_kind::kRegExpLiteral
            | node_kind::kThisExpression
            | node_kind::kSuper
            | node_kind::kMetaProperty => {}
            node_kind::kArrayExpression => {
                Self::VisitExpressions(this, &raw const (*Node::Cast_ArrayExpression(e as *mut Node)).elements);
            }
            node_kind::kObjectExpression => {
                let range_1: *mut vector_Node_ptr = &raw mut (*Node::Cast_ObjectExpression(e as *mut Node)).properties;
                for property in rt::values(vector_Node_ptr::begin(range_1).__i_, vector_Node_ptr::end(range_1).__i_) {
                    Self::Enter(this, property);
                    let p = Node::As_Property(property);
                    if !p.is_null() {
                        Self::VisitPropertyKey(this, (*p).key, (*p).computed);
                        Self::VisitExpression(this, (*p).value);
                    } else {
                        Self::VisitExpression(this, Node::Cast_Expression(property));
                    }
                }
            }
            node_kind::kFunctionExpression => {
                let p_ = Node::Cast_FunctionExpression(e as *mut Node);
                Self::VisitFunction(
                    this,
                    if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                    e as *mut Node,
                    false,
                    true,
                );
            }
            node_kind::kArrowFunctionExpression => {
                let p_ = Node::Cast_ArrowFunctionExpression(e as *mut Node);
                Self::VisitFunction(
                    this,
                    if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                    e as *mut Node,
                    true,
                    true,
                );
            }
            node_kind::kClassExpression => {
                let p_ = Node::Cast_ClassExpression(e as *mut Node);
                Self::VisitClass(
                    this,
                    if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                    e as *mut Node,
                    true,
                );
            }
            node_kind::kUnaryExpression => {
                Self::VisitExpression(this, (*Node::Cast_UnaryExpression(e as *mut Node)).argument);
            }
            node_kind::kUpdateExpression => {
                Self::VisitAssignmentTarget(this, (*Node::Cast_UpdateExpression(e as *mut Node)).argument);
            }
            node_kind::kBinaryExpression => {
                let b = Node::Cast_BinaryExpression(e as *mut Node);
                Self::VisitExpression(this, (*b).left);
                Self::VisitExpression(this, (*b).right);
            }
            node_kind::kLogicalExpression => {
                let l = Node::Cast_LogicalExpression(e as *mut Node);
                Self::VisitExpression(this, (*l).left);
                Self::VisitExpression(this, (*l).right);
            }
            node_kind::kAssignmentExpression => {
                let a = Node::Cast_AssignmentExpression(e as *mut Node);
                Self::VisitAssignmentTarget(this, (*a).left);
                Self::VisitExpression(this, (*a).right);
                if (*a).op == assign_op::kAssign
                    || (*a).op == assign_op::kOrAssign
                    || (*a).op == assign_op::kAndAssign
                    || (*a).op == assign_op::kNullishAssign
                {
                    Self::NoteNameInference(this, (*a).left as *mut Node, (*a).right);
                }
            }
            node_kind::kMemberExpression => {
                let m = Node::Cast_MemberExpression(e as *mut Node);
                Self::VisitExpression(this, (*m).object);
                Self::VisitPropertyKey(this, (*m).property, (*m).computed);
            }
            node_kind::kConditionalExpression => {
                let c = Node::Cast_ConditionalExpression(e as *mut Node);
                Self::VisitExpression(this, (*c).test);
                Self::VisitExpression(this, (*c).consequent);
                Self::VisitExpression(this, (*c).alternate);
            }
            node_kind::kCallExpression => {
                let c = Node::Cast_CallExpression(e as *mut Node);
                let callee = Node::As_Identifier((*c).callee as *mut Node);
                if !callee.is_null() {
                    if op_eq_i8_char_traits_i8_1((*callee).name, string_view { __data_: c"eval".as_ptr(), __size_: 4 })
                    {
                        (*(*this).current_).has_direct_eval = true;
                    }
                }
                Self::VisitExpression(this, (*c).callee);
                Self::VisitExpressions(this, &raw const (*c).arguments);
            }
            node_kind::kNewExpression => {
                let n = Node::Cast_NewExpression(e as *mut Node);
                Self::VisitExpression(this, (*n).callee);
                Self::VisitExpressions(this, &raw const (*n).arguments);
            }
            node_kind::kSequenceExpression => {
                Self::VisitExpressions(this, &raw const (*Node::Cast_SequenceExpression(e as *mut Node)).expressions);
            }
            node_kind::kYieldExpression => {
                Self::VisitExpression(this, (*Node::Cast_YieldExpression(e as *mut Node)).argument);
            }
            node_kind::kAwaitExpression => {
                Self::VisitExpression(this, (*Node::Cast_AwaitExpression(e as *mut Node)).argument);
            }
            node_kind::kTemplateLiteral => {
                let t = Node::Cast_TemplateLiteral(e as *mut Node);
                let range_2: *mut vector_TemplateElement_ptr = &raw mut (*t).quasis;
                for quasi in rt::values(
                    vector_TemplateElement_ptr::begin(range_2).__i_,
                    vector_TemplateElement_ptr::end(range_2).__i_,
                ) {
                    Self::Enter(this, quasi as *mut Node);
                }
                Self::VisitExpressions(this, &raw const (*t).expressions);
            }
            node_kind::kTaggedTemplateExpression => {
                let t = Node::Cast_TaggedTemplateExpression(e as *mut Node);
                Self::VisitExpression(this, (*t).tag);
                Self::VisitExpression(this, (*t).quasi as *mut Expression);
            }
            node_kind::kImportExpression => {
                let i = Node::Cast_ImportExpression(e as *mut Node);
                Self::VisitExpression(this, (*i).source);
                Self::VisitExpression(this, (*i).options);
            }
            node_kind::kChainExpression => {
                Self::VisitExpression(this, (*Node::Cast_ChainExpression(e as *mut Node)).expression);
            }
            node_kind::kSpreadElement => {
                Self::VisitExpression(this, (*Node::Cast_SpreadElement(e as *mut Node)).argument);
            }
            node_kind::kNativeCallExpression => {
                Self::VisitExpressions(this, &raw const (*Node::Cast_NativeCallExpression(e as *mut Node)).arguments);
            }
            node_kind::kObjectPattern
            | node_kind::kArrayPattern
            | node_kind::kAssignmentPattern
            | node_kind::kRestElement => {
                // Patterns only occur in target positions; be robust anyway.
                Self::VisitAssignmentTarget(this, e);
            }
            _ => {
                Log(
                    log_level::kWarning,
                    c"scope".as_ptr(),
                    c"Unhandled expression kind %s".as_ptr(),
                    rt::va!(NodeKindName((*e).base.kind)),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn HasSimpleParameters(fn_: *const FunctionData) -> bool {
        let range_1: *const vector_Expression_ptr = &raw const (*fn_).params;
        let mut begin_1 = vector_Expression_ptr::begin_const(range_1);
        let end_1 = vector_Expression_ptr::end_const(range_1);
        while !op_eq___wrap_iter_const_Expression_ptr_ptr_ref(begin_1, end_1) {
            let param = *begin_1.op_deref() as *const Expression;
            if param.is_null() || (*param).base.kind != node_kind::kIdentifier {
                return false;
            }
            __wrap_iter_const_Expression_ptr_ptr::op_inc(&raw mut begin_1);
        }
        true
    }

    #[inline]
    pub unsafe fn VisitFunction(
        this: *mut Self,
        fn_: *mut FunctionData,
        node: *mut Node,
        is_arrow: bool,
        is_expression: bool,
    ) {
        let scope = Self::NewScope(this, if is_arrow { scope_kind::kArrow } else { scope_kind::kFunction }, node);
        (*scope).strict = (*scope).strict || (*fn_).strict;
        (*scope).is_async = (*fn_).is_async;
        (*scope).is_generator = (*fn_).is_generator;
        let _guard = rt::scoped(ScopeBuilder_ScopeGuard::new(this, scope));
        if is_expression && !(*fn_).name.is_null() {
            Self::Declare(this, (*fn_).name, binding_kind::kFunctionName, node, scope);
            Self::Enter(this, &raw mut (*(*fn_).name).base.base);
        }
        let range_1: *mut vector_Expression_ptr = &raw mut (*fn_).params;
        for param in rt::values(vector_Expression_ptr::begin(range_1).__i_, vector_Expression_ptr::end(range_1).__i_) {
            Self::VisitBindingPattern(this, param as *mut Node, binding_kind::kParameter, node);
        }
        if (*fn_).body.is_null() {
            Self::VisitExpression(this, (*fn_).expression_body);
        } else if Self::HasSimpleParameters(fn_) {
            Self::VisitBlockBody(this, (*fn_).body);
        } else {
            // Parameter expressions (defaults, computed keys) must not see the
            // body's declarations: the body gets a var scope of its own.
            let body_scope = Self::NewScope(this, scope_kind::kFunctionBody, &raw mut (*(*fn_).body).base.base);
            let _body_guard = rt::scoped(ScopeBuilder_ScopeGuard::new(this, body_scope));
            let range_2: *mut vector_Statement_ptr = &raw mut (*(*fn_).body).body;
            for statement in
                rt::values(vector_Statement_ptr::begin(range_2).__i_, vector_Statement_ptr::end(range_2).__i_)
            {
                let declaration = Node::As_FunctionDeclaration(statement as *mut Node);
                if !declaration.is_null() {
                    if !(*declaration).base_FunctionData.name.is_null() {
                        raw_hash_set_FlatHashSetPolicy_string_view::insert(
                            raw_hash_map_1f97::op_index_Scope_ptr_7377(
                                &raw mut (*this).body_function_names_.base,
                                &raw const body_scope,
                            ) as *mut raw_hash_set_FlatHashSetPolicy_string_view,
                            (*(*declaration).base_FunctionData.name).name,
                        );
                    }
                }
            }
            Self::VisitStatements(this, &raw const (*(*fn_).body).body);
        }
    }

    #[inline]
    pub unsafe fn VisitClass(this: *mut Self, cls: *mut ClassData, node: *mut Node, is_expression: bool) {
        let scope = Self::NewScope(this, scope_kind::kClass, node);
        (*scope).strict = true;
        let _guard = rt::scoped(ScopeBuilder_ScopeGuard::new(this, scope));
        if is_expression && !(*cls).name.is_null() {
            Self::Declare(this, (*cls).name, binding_kind::kClassName, node, scope);
            Self::Enter(this, &raw mut (*(*cls).name).base.base);
        }
        // The heritage is evaluated inside the class scope, where the class's
        // own name is in its temporal dead zone (`class x extends x {}`).
        Self::VisitExpression(this, (*cls).super_class);
        if (*cls).body.is_null() {
            return;
        }
        Self::Enter(this, (*cls).body as *mut Node);
        let range_1: *mut vector_Node_ptr = &raw mut (*(*cls).body).members;
        for member in rt::values(vector_Node_ptr::begin(range_1).__i_, vector_Node_ptr::end(range_1).__i_) {
            Self::Enter(this, member);
            match (*member).kind {
                node_kind::kMethodDefinition => {
                    let m = Node::Cast_MethodDefinition(member);
                    Self::VisitPropertyKey(this, (*m).key, (*m).computed);
                    if !(*m).value.is_null() {
                        Self::VisitFunction(
                            this,
                            if (*m).value.is_null() {
                                std::ptr::null_mut::<FunctionData>()
                            } else {
                                &raw mut (*(*m).value).base_FunctionData
                            },
                            (*m).value as *mut Node,
                            false,
                            false,
                        );
                    }
                }
                node_kind::kPropertyDefinition => {
                    let p = Node::Cast_PropertyDefinition(member);
                    Self::VisitPropertyKey(this, (*p).key, (*p).computed);
                    if !(*p).value.is_null() {
                        let init_scope = Self::NewScope(this, scope_kind::kFieldInit, p as *mut Node);
                        let _init_guard = rt::scoped(ScopeBuilder_ScopeGuard::new(this, init_scope));
                        Self::VisitExpression(this, (*p).value);
                    }
                }
                node_kind::kStaticBlock => {
                    let block = Node::Cast_StaticBlock(member);
                    let block_scope = Self::NewScope(this, scope_kind::kStaticBlock, block as *mut Node);
                    let _block_guard = rt::scoped(ScopeBuilder_ScopeGuard::new(this, block_scope));
                    Self::VisitStatements(this, &raw const (*block).body);
                }
                _ => {}
            }
        }
    }

    #[inline]
    pub unsafe fn Resolve(this: *mut Self) {
        for reference in rt::each(
            vector_PendingReference::begin(&raw mut (*this).pending_).__i_,
            vector_PendingReference::end(&raw mut (*this).pending_).__i_,
        ) {
            let mut binding: *mut Binding = std::ptr::null_mut::<Binding>();
            let mut dynamic: bool = false;
            let mut s = (*reference).scope;
            while !s.is_null() {
                if (*s).kind == scope_kind::kWith || (*s).has_direct_eval {
                    dynamic = true;
                }
                let it = raw_hash_set_5e23::find_string_view(
                    &raw mut (*s).by_name.base.base,
                    &raw const (*(*reference).identifier).name,
                );
                if container_internal_op_ne_iterator_ref_iterator_ref_fdff5(
                    &raw const it,
                    &raw_hash_set_5e23::end(&raw mut (*s).by_name.base.base),
                ) {
                    binding = (*raw_hash_set_5e23_iterator::op_arrow(&raw const it)).second;
                    break;
                }
                if op_eq_i8_char_traits_i8_1(
                    (*(*reference).identifier).name,
                    string_view { __data_: c"arguments".as_ptr(), __size_: 9 },
                ) && (*s).kind == scope_kind::kFunction
                {
                    binding = Self::ImplicitArguments(this, s);
                    break;
                }
                s = (*s).parent;
            }
            if binding.is_null() {
                vector_Identifier_ptr::__Cr_push_back_Identifier_ptr_ref_91cb7(
                    &raw mut (*(*this).analysis_).unresolved_,
                    &raw const (*reference).identifier,
                );
                continue;
            }
            ScopeAnalysis::SetBindingOf((*this).analysis_, (*reference).identifier, binding);
            vector_Identifier_ptr::__Cr_push_back_Identifier_ptr_ref_91cb7(
                &raw mut (*binding).references,
                &raw const (*reference).identifier,
            );
            if (*reference).is_write {
                (*binding).assigned = true;
            }
            if dynamic {
                (*binding).has_dynamic_reference = true;
            }
        }
    }

    #[inline]
    pub unsafe fn ImplicitArguments(this: *mut Self, scope: *mut Scope) -> *mut Binding {
        let binding = ScopeAnalysis::NewBinding((*this).analysis_);
        (*binding).name = string_view { __data_: c"arguments".as_ptr(), __size_: 9 };
        (*binding).kind = binding_kind::kImplicit;
        (*binding).scope = scope;
        vector_Binding_ptr::__Cr_push_back_Binding_ptr_ref_6a382(&raw mut (*scope).bindings, &raw const binding);
        *raw_hash_map_fb3f::op_index_string_view_75cc(&raw mut (*scope).by_name.base, &raw const (*binding).name) =
            binding;
        binding
    }

    // Annex B.3.3, second half: whether a block-level function is hoisted
    // depends on the lexical bindings of the same name between the block and
    // the function scope, and the hoisted `var` merges with any var-scoped
    // binding of that name. Pin all of them.
    #[inline]
    pub unsafe fn PinAnnexBFunctions(this: *mut Self) {
        for fn_ in rt::each(
            vector_AnnexBFunction::begin(&raw mut (*this).annex_b_functions_).__i_,
            vector_AnnexBFunction::end(&raw mut (*this).annex_b_functions_).__i_,
        ) {
            let range_2: *mut vector_Binding_ptr = &raw mut (*(*this).analysis_).bindings_;
            for binding in rt::values(vector_Binding_ptr::begin(range_2).__i_, vector_Binding_ptr::end(range_2).__i_) {
                if !op_eq_i8_char_traits_i8_1((*binding).name, (*fn_).name) {
                    continue;
                }
                let mut s = (*binding).scope;
                while !s.is_null() {
                    if s == (*fn_).var_scope {
                        (*binding).pinned = true;
                        break;
                    }
                    s = (*s).parent;
                }
            }
        }
    }

    // Nodes the explicit visitor did not touch (holes, template elements,
    // ...) inherit the scope of their parent.
    #[inline]
    pub unsafe fn FillMissingScopes(this: *mut Self, root: *mut Node) {
        fast_Walk_Lambda_Node_ptr_Lambda_ref_752_ec2e8(
            root,
            &mut ScopeBuilder_FillMissingScopes_Lambda { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeBuilder_FillMissingScopes_Lambda {
    pub this_: *mut ScopeBuilder,
}

impl ScopeBuilder_FillMissingScopes_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node) -> bool {
        let mut scope = ScopeAnalysis::ScopeOf((*(*this).this_).analysis_, node);
        if scope.is_null() {
            scope = (*(*this).this_).current_;
        }
        fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_e0fa2(
            node,
            &mut ScopeBuilder_FillMissingScopes_Lambda_call_Lambda { this_: (*this).this_, scope: &raw mut scope },
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeBuilder_FillMissingScopes_Lambda_call_Lambda {
    pub this_: *mut ScopeBuilder,
    pub scope: *mut *mut Scope,
}

impl ScopeBuilder_FillMissingScopes_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        ScopeAnalysis::SetScopeIfUnset((*(*this).this_).analysis_, child, *(*this).scope);
    }
}

impl ScopeBuilder {
    #[inline]
    pub unsafe fn PropagateDynamic(scope: *mut Scope) -> bool {
        let mut dynamic: bool = (*scope).kind == scope_kind::kWith || (*scope).has_direct_eval;
        let range_1: *mut vector_Scope_ptr = &raw mut (*scope).children;
        for child in rt::values(vector_Scope_ptr::begin(range_1).__i_, vector_Scope_ptr::end(range_1).__i_) {
            if Self::PropagateDynamic(child) {
                dynamic = true;
            }
        }
        (*scope).dynamic_inside = dynamic;
        dynamic
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeBuilder_AnnexBFunction {
    pub var_scope: *mut Scope,
    pub name: string_view,
}

impl ScopeAnalysis {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).root_ = std::ptr::null_mut::<Scope>();
        (*this).scope_storage_ = deque_Scope::new();
        (*this).binding_storage_ = deque_Binding::new();
        (*this).scopes_ = vector_Scope_ptr::new();
        (*this).bindings_ = vector_Binding_ptr::new();
        (*this).scope_of_ = vector_Scope_ptr::new();
        (*this).binding_of_ = vector_Binding_ptr::new();
        (*this).id_flags_ = vector_u8::new();
        (*this).unresolved_ = vector_Identifier_ptr::new();
        (*this).all_names_ = flat_hash_set_string_view_8258::new();
    }

    pub unsafe fn dtor(this: *mut Self) {
        flat_hash_set_string_view_8258::dtor(&raw mut (*this).all_names_);
        vector_Identifier_ptr::dtor(&raw mut (*this).unresolved_);
        vector_u8::dtor(&raw mut (*this).id_flags_);
        vector_Binding_ptr::dtor(&raw mut (*this).binding_of_);
        vector_Scope_ptr::dtor(&raw mut (*this).scope_of_);
        vector_Binding_ptr::dtor(&raw mut (*this).bindings_);
        vector_Scope_ptr::dtor(&raw mut (*this).scopes_);
        deque_Binding::dtor(&raw mut (*this).binding_storage_);
        deque_Scope::dtor(&raw mut (*this).scope_storage_);
    }

    pub unsafe fn Analyze(tree: *mut Tree) -> unique_ptr_ScopeAnalysis {
        let mut analysis = make_unique_ScopeAnalysis_0();
        let _analysis = rt::guard(&raw mut analysis);
        let ids = Tree::id_limit(tree) as usize;
        vector_Scope_ptr::assign(&raw mut (*analysis.op_arrow()).scope_of_, ids, &std::ptr::null_mut::<Scope>());
        vector_Binding_ptr::assign(&raw mut (*analysis.op_arrow()).binding_of_, ids, &std::ptr::null_mut::<Binding>());
        vector_u8::assign(&raw mut (*analysis.op_arrow()).id_flags_, ids, &0);
        let mut builder = ScopeBuilder::new(analysis.get());
        let _builder = rt::guard(&raw mut builder);
        ScopeBuilder::Build(&raw mut builder, tree);
        _analysis.forget();
        analysis
    }

    // The tables are sized for the tree at Analyze() time; a node with a larger
    // id was created afterwards (not a legal input, but keep the lookups total).
    pub unsafe fn SetScopeOf(this: *mut Self, node: *const Node, scope: *mut Scope) {
        if (*node).id as usize >= vector_Scope_ptr::size(&raw const (*this).scope_of_) {
            vector_Scope_ptr::resize(
                &raw mut (*this).scope_of_,
                (*node).id.wrapping_add(1) as usize,
                &std::ptr::null_mut::<Scope>(),
            );
        }
        *vector_Scope_ptr::op_index(&raw mut (*this).scope_of_, (*node).id as usize) = scope;
    }

    pub unsafe fn SetScopeIfUnset(this: *mut Self, node: *const Node, scope: *mut Scope) {
        if Self::ScopeOf(this, node).is_null() {
            Self::SetScopeOf(this, node, scope);
        }
    }

    pub unsafe fn SetBindingOf(this: *mut Self, identifier: *const Identifier, binding: *mut Binding) {
        if (*identifier).base.base.id as usize >= vector_Binding_ptr::size(&raw const (*this).binding_of_) {
            vector_Binding_ptr::resize(
                &raw mut (*this).binding_of_,
                (*identifier).base.base.id.wrapping_add(1) as usize,
                &std::ptr::null_mut::<Binding>(),
            );
        }
        *vector_Binding_ptr::op_index(&raw mut (*this).binding_of_, (*identifier).base.base.id as usize) = binding;
    }

    pub unsafe fn AddFlag(this: *mut Self, identifier: *const Identifier, flag: ScopeAnalysis_IdFlag) {
        if (*identifier).base.base.id as usize >= vector_u8::size(&raw const (*this).id_flags_) {
            vector_u8::resize_u8_ref(
                &raw mut (*this).id_flags_,
                (*identifier).base.base.id.wrapping_add(1) as usize,
                &0,
            );
        }
        *vector_u8::op_index(&raw mut (*this).id_flags_, (*identifier).base.base.id as usize) =
            *vector_u8::op_index(&raw mut (*this).id_flags_, (*identifier).base.base.id as usize) | flag;
    }

    pub unsafe fn HasFlag(this: *const Self, identifier: *const Identifier, flag: ScopeAnalysis_IdFlag) -> bool {
        ((*identifier).base.base.id as usize) < vector_u8::size(&raw const (*this).id_flags_)
            && (*vector_u8::op_index_const(&raw const (*this).id_flags_, (*identifier).base.base.id as usize) & flag)
                != 0
    }

    pub unsafe fn NewScope(this: *mut Self) -> *mut Scope {
        vector_Scope_ptr::__Cr_push_back_Scope_ptr_ref_cd202(
            &raw mut (*this).scopes_,
            &mut deque_Scope::emplace_back(&raw mut (*this).scope_storage_),
        );
        *vector_Scope_ptr::back(&raw mut (*this).scopes_)
    }

    pub unsafe fn NewBinding(this: *mut Self) -> *mut Binding {
        vector_Binding_ptr::__Cr_push_back_Binding_ptr_ref_d51da(
            &raw mut (*this).bindings_,
            &mut deque_Binding::emplace_back(&raw mut (*this).binding_storage_),
        );
        *vector_Binding_ptr::back(&raw mut (*this).bindings_)
    }

    pub unsafe fn ScopeOf(this: *const Self, node: *const Node) -> *mut Scope {
        if ((*node).id as usize) < vector_Scope_ptr::size(&raw const (*this).scope_of_) {
            *vector_Scope_ptr::op_index_const(&raw const (*this).scope_of_, (*node).id as usize)
        } else {
            std::ptr::null_mut::<Scope>()
        }
    }

    pub unsafe fn BindingOf(this: *const Self, identifier: *const Identifier) -> *mut Binding {
        if ((*identifier).base.base.id as usize) < vector_Binding_ptr::size(&raw const (*this).binding_of_) {
            *vector_Binding_ptr::op_index_const(&raw const (*this).binding_of_, (*identifier).base.base.id as usize)
        } else {
            std::ptr::null_mut::<Binding>()
        }
    }

    pub unsafe fn IsReference(this: *const Self, identifier: *const Identifier) -> bool {
        Self::HasFlag(this, identifier, scope_analysis_id_flag::kIsReference)
    }

    pub unsafe fn IsDeclaration(this: *const Self, identifier: *const Identifier) -> bool {
        Self::HasFlag(this, identifier, scope_analysis_id_flag::kIsDeclaration)
    }

    pub unsafe fn CollectVisible(
        ret: *mut vector_Binding_ptr,
        this: *const Self,
        scope: *mut Scope,
        position: i32,
        initialized_only: bool,
    ) {
        *ret = vector_Binding_ptr::new();
        let _result = rt::guard(ret);
        let mut seen = flat_hash_set_string_view_8258::new();
        let _seen = rt::guard(&raw mut seen);
        let mut s = scope;
        while !s.is_null() {
            let range_1: *mut vector_Binding_ptr = &raw mut (*s).bindings;
            for binding in rt::values(vector_Binding_ptr::begin(range_1).__i_, vector_Binding_ptr::end(range_1).__i_) {
                if raw_hash_set_FlatHashSetPolicy_string_view::count_string_view(
                    &raw const seen.base,
                    &raw const (*binding).name,
                ) != 0
                {
                    continue;
                }
                // Hidden inner names (shadowed function expression names).
                let it =
                    raw_hash_set_5e23::find_string_view(&raw mut (*s).by_name.base.base, &raw const (*binding).name);
                if container_internal_op_eq_iterator_ref_iterator_ref_78b03(
                    &raw const it,
                    &raw_hash_set_5e23::end(&raw mut (*s).by_name.base.base),
                ) || (*raw_hash_set_5e23_iterator::op_arrow(&raw const it)).second != binding
                {
                    continue;
                }
                if initialized_only
                    && Binding::is_lexical(binding)
                    && !(*binding).identifier.is_null()
                    && position >= 0
                    && (*(*binding).identifier).base.base.start > position
                {
                    raw_hash_set_FlatHashSetPolicy_string_view::insert(&raw mut seen.base, (*binding).name);
                    continue;
                }
                raw_hash_set_FlatHashSetPolicy_string_view::insert(&raw mut seen.base, (*binding).name);
                vector_Binding_ptr::__Cr_push_back_Binding_ptr_ref_6a382(ret, &raw const binding);
            }
            s = (*s).parent;
        }
        _result.forget();
    }
}

// True if evaluation of code in `inner` is deferred relative to `outer`
// (a function boundary lies between them), so that a `let` whose
// initializer contains the code may already be initialized when it runs.
pub unsafe fn CrossesFunction(inner: *const Scope, outer: *const Scope) -> bool {
    let mut s = inner;
    while !s.is_null() && s != outer {
        if (*s).kind == scope_kind::kFunction
            || (*s).kind == scope_kind::kArrow
            || (*s).kind == scope_kind::kFunctionBody
        {
            return true;
        }
        s = (*s).parent;
    }
    false
}

impl ScopeAnalysis {
    pub unsafe fn VisibleAt(
        ret: *mut vector_Binding_ptr,
        this: *const Self,
        mut node: *const Node,
        initialized_only: bool,
    ) {
        let mut scope = Self::ScopeOf(this, node);
        // A node that introduces a scope is itself evaluated in the enclosing one.
        if !scope.is_null() && (*scope).node as *const Node == node && !(*scope).parent.is_null() {
            scope = (*scope).parent;
        }
        Self::CollectVisible(ret, this, scope, (*node).start, initialized_only);
        let _result = rt::guard(ret);
        if !initialized_only || (*node).start < 0 {
            _result.forget();
            return;
        }
        // `let x = ...node...`: x is in its TDZ while the initializer runs, unless
        // the node sits in a nested function that runs later.
        vector_Binding_ptr::erase(
            ret,
            __wrap_iter_const_Binding_ptr_ptr::new_Binding_ptr_ptr_0(remove_if_37d3(
                vector_Binding_ptr::begin(ret),
                vector_Binding_ptr::end(ret),
                ScopeAnalysis_VisibleAt_Lambda { node: &raw mut node, scope: &raw mut scope },
            )),
            __wrap_iter_const_Binding_ptr_ptr::new_Binding_ptr_ptr_0(vector_Binding_ptr::end(ret)),
        );
        _result.forget();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeAnalysis_VisibleAt_Lambda {
    pub node: *mut *const Node,
    pub scope: *mut *mut Scope,
}

impl ScopeAnalysis_VisibleAt_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, binding: *mut Binding) -> bool {
        if !Binding::is_lexical(binding) || (*binding).declaration.is_null() {
            return false;
        }
        let declaration = (*binding).declaration as *const Node;
        if !(*declaration).Is_VariableDeclarator() {
            return false;
        }
        if (*declaration).start < 0
            || (*declaration).start > (**(*this).node).start
            || (**(*this).node).end > (*declaration).end
        {
            return false;
        }
        !CrossesFunction(*(*this).scope, (*binding).scope)
    }
}

impl ScopeAnalysis {
    pub unsafe fn VisibleIn(
        ret: *mut vector_Binding_ptr,
        this: *const Self,
        owner: *const Node,
        position: i32,
        initialized_only: bool,
    ) {
        Self::CollectVisible(ret, this, Self::ScopeOf(this, owner), position, initialized_only);
    }

    pub unsafe fn IsNameFreeAt(this: *const Self, node: *const Node, name: string_view) -> bool {
        let scope = Self::ScopeOf(this, node);
        if scope.is_null() {
            return raw_hash_set_FlatHashSetPolicy_string_view::count_string_view(
                &raw const (*this).all_names_.base,
                &raw const name,
            ) == 0;
        }
        if !Scope::Lookup(scope, name).is_null() {
            return false;
        }
        // Any reference to `name` from inside this scope would be captured.
        let mut begin_1 = vector_Identifier_ptr::begin_const(&raw const (*this).unresolved_);
        let end_1 = vector_Identifier_ptr::end_const(&raw const (*this).unresolved_);
        while !op_eq___wrap_iter_const_Identifier_ptr_ptr_ref(begin_1, end_1) {
            'next: {
                let reference = *begin_1.op_deref() as *const Identifier;
                if !op_eq_i8_char_traits_i8_1((*reference).name, name) {
                    break 'next;
                }
                let mut s = Self::ScopeOf(this, &raw const (*reference).base.base);
                while !s.is_null() {
                    if s == scope {
                        return false;
                    }
                    s = (*s).parent;
                }
            }
            __wrap_iter_const_Identifier_ptr_ptr::op_inc(&raw mut begin_1);
        }
        let mut begin_2 = vector_Binding_ptr::begin_const(&raw const (*this).bindings_);
        let end_2 = vector_Binding_ptr::end_const(&raw const (*this).bindings_);
        while !op_eq___wrap_iter_const_Binding_ptr_ptr_ref(begin_2, end_2) {
            'next: {
                let binding = *begin_2.op_deref() as *const Binding;
                if !op_eq_i8_char_traits_i8_1((*binding).name, name) {
                    break 'next;
                }
                let range_3: *const vector_Identifier_ptr = &raw const (*binding).references;
                for reference in rt::values(
                    vector_Identifier_ptr::begin_const(range_3).__i_,
                    vector_Identifier_ptr::end_const(range_3).__i_,
                ) {
                    let mut s = Self::ScopeOf(this, &raw const (*reference).base.base);
                    while !s.is_null() {
                        if s == scope {
                            return false;
                        }
                        s = (*s).parent;
                    }
                }
            }
            __wrap_iter_const_Binding_ptr_ptr::op_inc(&raw mut begin_2);
        }
        true
    }

    pub unsafe fn FreshName(ret: *mut string, this: *const Self, prefix: string_view) {
        let mut i: i32 = 0;
        loop {
            {
                {
                    rt::temp!(t_1, string);
                    rt::temp!(t_2, string);
                    string::ctor_string_view_0(t_1.p(), prefix, rt::zeroed!(allocator_i8));
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(ret, t_1.live(), {
                        to_string_i32(t_2.p(), i);
                        t_2.live()
                    });
                }
                let _candidate = rt::guard(ret);
                if raw_hash_set_FlatHashSetPolicy_string_view::count_string(&raw const (*this).all_names_.base, ret)
                    == 0
                {
                    _candidate.forget();
                    return;
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub unsafe fn RenameBinding(tree: *mut Tree, binding: *mut Binding, new_name: string_view) {
    let interned = Tree::Intern(tree, new_name);
    raw_hash_set_5e23::erase_string_view(&raw mut (*(*binding).scope).by_name.base.base, &raw const (*binding).name);
    (*binding).name = interned;
    *raw_hash_map_fb3f::op_index_string_view_75cc(&raw mut (*(*binding).scope).by_name.base, &raw const interned) =
        binding;
    let range_1: *mut vector_Identifier_ptr = &raw mut (*binding).declarations;
    for identifier in rt::values(vector_Identifier_ptr::begin(range_1).__i_, vector_Identifier_ptr::end(range_1).__i_) {
        (*identifier).name = interned;
    }
    let range_2: *mut vector_Identifier_ptr = &raw mut (*binding).references;
    for identifier in rt::values(vector_Identifier_ptr::begin(range_2).__i_, vector_Identifier_ptr::end(range_2).__i_) {
        (*identifier).name = interned;
    }
}

pub unsafe fn RenameAllBindings(
    tree: *mut Tree,
    analysis: *mut ScopeAnalysis,
    prefix: string_view,
    which: RenameScope,
) -> usize {
    let mut renamed: usize = 0;
    let mut counter: i32 = 0;
    let range_1: *const vector_Binding_ptr = ScopeAnalysis::bindings(analysis);
    for binding in
        rt::values(vector_Binding_ptr::begin_const(range_1).__i_, vector_Binding_ptr::end_const(range_1).__i_)
    {
        if !Binding::safe_to_rename(binding) {
            continue;
        }
        let is_function_like: bool = (*binding).kind == binding_kind::kFunction
            || (*binding).kind == binding_kind::kClass
            || (*binding).kind == binding_kind::kFunctionName
            || (*binding).kind == binding_kind::kClassName
            || (*binding).names_function;
        if which == rename_scope::kVariables && is_function_like {
            continue;
        }
        let mut candidate = rt::room!(string);
        string::ctor(&raw mut candidate);
        let _candidate = rt::guard(&raw mut candidate);
        loop {
            {
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                    t_1.p(),
                    {
                        string::ctor_string_view_0(t_2.p(), prefix, rt::zeroed!(allocator_i8));
                        t_2.live()
                    },
                    {
                        to_string_i32(t_3.p(), counter);
                        t_3.live()
                    },
                );
                string::__Cr_op_assign_string_ref_7549b(&raw mut candidate, t_1.live())
            };
            counter = counter.wrapping_add(1);
            if raw_hash_set_FlatHashSetPolicy_string_view::count_string(
                ScopeAnalysis::all_names(analysis) as *const raw_hash_set_FlatHashSetPolicy_string_view,
                &raw const candidate,
            ) == 0
            {
                break;
            }
        }
        RenameBinding(tree, binding, string::to_string_view(&raw const candidate));
        renamed = renamed.wrapping_add(1);
    }
    renamed
}

impl ScopeAnalysis {
    pub unsafe fn Dump(ret: *mut string, this: *const Self) {
        string::ctor(ret);
        let _out = rt::guard(ret);
        rt::large!(dump, __Cr_function_fn_acf67);
        __Cr_function_fn_acf67::ctor_Lambda_void(dump, ScopeAnalysis_Dump_Lambda { out: ret, dump });
        let _dump = rt::guard(dump);
        if !(*this).root_.is_null() {
            __Cr_function_fn_acf67::call(dump, (*this).root_, 0);
        }
        if !vector_Identifier_ptr::empty(&raw const (*this).unresolved_) {
            let mut names = flat_hash_set_string_view_8258::new();
            let _names = rt::guard(&raw mut names);
            string::op_add_assign_i8_ptr(ret, c"globals:".as_ptr());
            let mut begin_1 = vector_Identifier_ptr::begin_const(&raw const (*this).unresolved_);
            let end_1 = vector_Identifier_ptr::end_const(&raw const (*this).unresolved_);
            while !op_eq___wrap_iter_const_Identifier_ptr_ptr_ref(begin_1, end_1) {
                let id = *begin_1.op_deref() as *const Identifier;
                if raw_hash_set_FlatHashSetPolicy_string_view::insert(&raw mut names.base, (*id).name).second {
                    {
                        rt::temp!(t_1, string);
                        StringPrintf(
                            t_1.p(),
                            c" %.*s".as_ptr(),
                            rt::va!((*id).name.__Cr_size_const_ed89c() as i32, (*id).name.__Cr_data_const_6cc5d()),
                        );
                        string::op_add_assign_string_ref(ret, t_1.live())
                    };
                }
                __wrap_iter_const_Identifier_ptr_ptr::op_inc(&raw mut begin_1);
            }
            string::op_add_assign(ret, b'\n' as i8);
        }
        _out.forget();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeAnalysis_Dump_Lambda {
    pub out: *mut string,
    pub dump: *mut __Cr_function_fn_acf67,
}

impl ScopeAnalysis_Dump_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, scope: *const Scope, indent: i32) {
        string::append_usize_i8((*this).out, (indent as usize).wrapping_mul(2), b' ' as i8);
        {
            rt::temp!(t_1, string);
            string::op_add_assign_string_ref((*this).out, {
                StringPrintf(
                    t_1.p(),
                    c"%s scope n%u (%s)%s%s%s%s\n".as_ptr(),
                    rt::va!(
                        ScopeKindName((*scope).kind),
                        (*(*scope).node).id,
                        NodeKindName((*(*scope).node).kind),
                        if (*scope).strict { c" strict".as_ptr() } else { rt::EMPTY.as_ptr() },
                        if (*scope).is_async { c" async".as_ptr() } else { rt::EMPTY.as_ptr() },
                        if (*scope).is_generator { c" generator".as_ptr() } else { rt::EMPTY.as_ptr() },
                        if (*scope).has_direct_eval { c" direct-eval".as_ptr() } else { rt::EMPTY.as_ptr() }
                    ),
                );
                t_1.live()
            })
        };
        let range_1: *const vector_Binding_ptr = &raw const (*scope).bindings;
        let mut begin_1 = vector_Binding_ptr::begin_const(range_1);
        let end_1 = vector_Binding_ptr::end_const(range_1);
        while !op_eq___wrap_iter_const_Binding_ptr_ptr_ref(begin_1, end_1) {
            let binding = *begin_1.op_deref() as *const Binding;
            string::append_usize_i8((*this).out, (indent as usize).wrapping_mul(2).wrapping_add(2), b' ' as i8);
            {
                rt::temp!(t_2, string);
                string::op_add_assign_string_ref((*this).out, {
                    StringPrintf(
                        t_2.p(),
                        c"%s %.*s".as_ptr(),
                        rt::va!(
                            BindingKindName((*binding).kind),
                            (*binding).name.__Cr_size_const_ed89c() as i32,
                            (*binding).name.__Cr_data_const_6cc5d()
                        ),
                    );
                    t_2.live()
                })
            };
            if !(*binding).identifier.is_null() {
                {
                    rt::temp!(t_3, string);
                    string::op_add_assign_string_ref((*this).out, {
                        StringPrintf(t_3.p(), c" (n%u)".as_ptr(), rt::va!((*(*binding).identifier).base.base.id));
                        t_3.live()
                    })
                };
            }
            {
                rt::temp!(t_4, string);
                string::op_add_assign_string_ref((*this).out, {
                    StringPrintf(
                        t_4.p(),
                        c": %zu refs%s%s%s".as_ptr(),
                        rt::va!(
                            vector_Identifier_ptr::size(&raw const (*binding).references),
                            if (*binding).assigned { c", assigned".as_ptr() } else { rt::EMPTY.as_ptr() },
                            if (*binding).names_function { c", names-function".as_ptr() } else { rt::EMPTY.as_ptr() },
                            if Binding::safe_to_rename(binding) { rt::EMPTY.as_ptr() } else { c", pinned".as_ptr() }
                        ),
                    );
                    t_4.live()
                })
            };
            if !vector_Identifier_ptr::empty(&raw const (*binding).references) {
                string::op_add_assign_i8_ptr((*this).out, c" [".as_ptr());
                let mut i: usize = 0;
                while i < vector_Identifier_ptr::size(&raw const (*binding).references) && i < 8 {
                    if i > 0 {
                        string::op_add_assign((*this).out, b' ' as i8);
                    }
                    {
                        rt::temp!(t_5, string);
                        string::op_add_assign_string_ref((*this).out, {
                            StringPrintf(
                                t_5.p(),
                                c"n%u".as_ptr(),
                                rt::va!(
                                    (**vector_Identifier_ptr::op_index(&raw const (*binding).references, i))
                                        .base
                                        .base
                                        .id
                                ),
                            );
                            t_5.live()
                        })
                    };
                    i = i.wrapping_add(1);
                }
                if vector_Identifier_ptr::size(&raw const (*binding).references) > 8 {
                    string::op_add_assign_i8_ptr((*this).out, c" ...".as_ptr());
                }
                string::op_add_assign((*this).out, b']' as i8);
            }
            string::op_add_assign((*this).out, b'\n' as i8);
            __wrap_iter_const_Binding_ptr_ptr::op_inc(&raw mut begin_1);
        }
        let range_2: *const vector_Scope_ptr = &raw const (*scope).children;
        let mut begin_2 = vector_Scope_ptr::begin_const(range_2);
        let end_2 = vector_Scope_ptr::end_const(range_2);
        while !op_eq___wrap_iter_const_Scope_ptr_ptr_ref(begin_2, end_2) {
            let child = *begin_2.op_deref() as *const Scope;
            __Cr_function_fn_acf67::call((*this).dump, child, indent.wrapping_add(1));
            __wrap_iter_const_Scope_ptr_ptr::op_inc(&raw mut begin_2);
        }
    }
}

pub type ScopeKind = i32;
pub mod scope_kind {
    pub const kScript: i32 = 0;
    pub const kFunction: i32 = 1;
    pub const kArrow: i32 = 2;
    pub const kFunctionBody: i32 = 3;
    pub const kBlock: i32 = 4;
    pub const kCatch: i32 = 5;
    pub const kClass: i32 = 6;
    pub const kStaticBlock: i32 = 7;
    pub const kFieldInit: i32 = 8;
    pub const kWith: i32 = 9;
}

pub type BindingKind = i32;
pub mod binding_kind {
    pub const kVar: i32 = 0;
    pub const kLet: i32 = 1;
    pub const kConst: i32 = 2;
    pub const kUsing: i32 = 3;
    pub const kAwaitUsing: i32 = 4;
    pub const kFunction: i32 = 5;
    pub const kClass: i32 = 6;
    pub const kParameter: i32 = 7;
    pub const kCatchParameter: i32 = 8;
    pub const kFunctionName: i32 = 9;
    pub const kClassName: i32 = 10;
    pub const kImplicit: i32 = 11;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Binding {
    pub name: string_view,
    pub kind: BindingKind,
    pub scope: *mut Scope,
    // The Identifier node that declares the binding (nullptr for kImplicit).
    pub identifier: *mut Identifier,
    // The declaring statement/parameter/function node (nullptr for kImplicit).
    pub declaration: *mut Node,
    // Every declaring identifier (`var x; var x;` has two), first one is
    // `identifier`.
    pub declarations: vector_Identifier_ptr,
    // All reference sites, in source order (reads, writes, updates).
    pub references: vector_Identifier_ptr,
    // True if some reference assigns to the binding.
    pub assigned: bool,
    // True if some reference sits in a dynamic scope (`with` body, scope
    // with direct eval), where it may not actually refer to this binding.
    pub has_dynamic_reference: bool,
    // True if the binding takes part in a sloppy-mode Annex B interaction the
    // analysis does not model precisely: a `var` redeclaring a catch
    // parameter inside its catch block (the initializer assigns the
    // parameter), or a block-level function declaration that is hoisted to
    // the function scope unless a lexical binding of the same name is in the
    // way. Renaming such bindings may change the program.
    pub pinned: bool,
    // True if the binding's name is observable as the `name` of a function
    // or class: `let f = function() {}`, `const C = class {}`,
    // `x = () => {}`, `{f = function() {}} = o`.
    pub names_function: bool,
}

impl Binding {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            name: string_view::__Cr_new_41bb1(),
            kind: binding_kind::kVar,
            scope: std::ptr::null_mut::<Scope>(),
            identifier: std::ptr::null_mut::<Identifier>(),
            declaration: std::ptr::null_mut::<Node>(),
            declarations: vector_Identifier_ptr::new(),
            references: vector_Identifier_ptr::new(),
            assigned: false,
            has_dynamic_reference: false,
            pinned: false,
            names_function: false,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Identifier_ptr::dtor(&raw mut (*this).references);
        vector_Identifier_ptr::dtor(&raw mut (*this).declarations);
    }

    #[inline]
    pub unsafe fn is_lexical(this: *const Self) -> bool {
        (*this).kind == binding_kind::kLet
            || (*this).kind == binding_kind::kConst
            || (*this).kind == binding_kind::kUsing
            || (*this).kind == binding_kind::kAwaitUsing
            || (*this).kind == binding_kind::kClass
    }

    #[inline]
    pub unsafe fn is_constant(this: *const Self) -> bool {
        (*this).kind == binding_kind::kConst
            || (*this).kind == binding_kind::kUsing
            || (*this).kind == binding_kind::kAwaitUsing
            || (*this).kind == binding_kind::kFunctionName
            || (*this).kind == binding_kind::kClassName
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scope {
    pub kind: ScopeKind,
    pub parent: *mut Scope,
    // The node that introduced the scope (Program, function, block, ...).
    pub node: *mut Node,
    pub children: vector_Scope_ptr,
    // Bindings in declaration order.
    pub bindings: vector_Binding_ptr,
    // Name lookup; for duplicate `var`s the first declaration wins. A flat
    // table: one allocation per scope with bindings instead of one per name.
    pub by_name: flat_hash_map_string_view_c067,
    pub strict: bool,
    pub is_async: bool,
    pub is_generator: bool,
    // A direct `eval(...)` call occurs in this scope (not in nested
    // functions): any name may be introduced or read dynamically.
    pub has_direct_eval: bool,
    // This scope or a nested one has direct eval or is a `with` scope, so
    // bindings declared here may be accessed by name from such code.
    pub dynamic_inside: bool,
    // Source range of the scope's node.
    pub start: i32,
    pub end: i32,
}

impl Scope {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            kind: scope_kind::kBlock,
            parent: std::ptr::null_mut::<Self>(),
            node: std::ptr::null_mut::<Node>(),
            children: vector_Scope_ptr::new(),
            bindings: vector_Binding_ptr::new(),
            by_name: flat_hash_map_string_view_c067::new(),
            strict: false,
            is_async: false,
            is_generator: false,
            has_direct_eval: false,
            dynamic_inside: false,
            start: -1,
            end: -1,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        flat_hash_map_string_view_c067::dtor(&raw mut (*this).by_name);
        vector_Binding_ptr::dtor(&raw mut (*this).bindings);
        vector_Scope_ptr::dtor(&raw mut (*this).children);
    }

    // True for scopes that can declare `var`s: script, function (or its
    // separate body scope), static block, field initializer.
    #[inline]
    pub unsafe fn is_var_scope(this: *const Self) -> bool {
        (*this).kind == scope_kind::kScript
            || (*this).kind == scope_kind::kFunction
            || (*this).kind == scope_kind::kArrow
            || (*this).kind == scope_kind::kFunctionBody
            || (*this).kind == scope_kind::kStaticBlock
            || (*this).kind == scope_kind::kFieldInit
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeAnalysis {
    pub root_: *mut Scope,
    // Object storage: a deque keeps addresses stable without one heap
    // allocation per object. scopes_/bindings_ list the same objects in
    // creation order.
    pub scope_storage_: deque_Scope,
    pub binding_storage_: deque_Binding,
    pub scopes_: vector_Scope_ptr,
    pub bindings_: vector_Binding_ptr,
    pub scope_of_: vector_Scope_ptr,
    pub binding_of_: vector_Binding_ptr,
    pub id_flags_: vector_u8,
    pub unresolved_: vector_Identifier_ptr,
    pub all_names_: flat_hash_set_string_view_8258,
}

impl ScopeAnalysis {
    #[inline]
    pub unsafe fn root(this: *const Self) -> *mut Scope { (*this).root_ }

    // All scopes / bindings in creation order (pre-order of the tree).
    #[inline]
    pub unsafe fn scopes(this: *const Self) -> *const vector_Scope_ptr { &raw const (*this).scopes_ }

    #[inline]
    pub unsafe fn bindings(this: *const Self) -> *const vector_Binding_ptr { &raw const (*this).bindings_ }

    // Reference identifiers that resolve to no binding (globals/builtins).
    #[inline]
    pub unsafe fn unresolved(this: *const Self) -> *const vector_Identifier_ptr { &raw const (*this).unresolved_ }

    // Every identifier name in the program (declarations, references,
    // property names, labels).
    #[inline]
    pub unsafe fn all_names(this: *const Self) -> *const flat_hash_set_string_view_8258 {
        &raw const (*this).all_names_
    }
}

// Per-node facts are kept in vectors indexed by Node::id: ids are dense
// (0 .. Tree::id_limit() at analysis time), so this replaces a hash lookup
// and a heap node per entry by an array access. Nodes created after the
// analysis have ids beyond the vectors and are simply unknown.
pub type ScopeAnalysis_IdFlag = u8;
pub mod scope_analysis_id_flag {
    pub const kIsReference: u8 = 1;
    pub const kIsDeclaration: u8 = 2;
}

pub type RenameScope = i32;
pub mod rename_scope {
    pub const kVariables: i32 = 0;
    pub const kAll: i32 = 1;
}
