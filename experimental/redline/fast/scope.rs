// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/scope.cc, experimental/redline/fast/scope.h

use crate::experimental::redline::base::log::{Log, StringPrintf, log_level};
use crate::experimental::redline::copies::lib::__algorithm::remove_if::remove_if_37d3;
use crate::experimental::redline::copies::lib::__memory::unique_ptr::make_unique_ScopeAnalysis_0;
use crate::experimental::redline::fast::ast::{
    ArrayExpression, ArrayPattern, ArrowFunctionExpression, AssignmentExpression, AssignmentPattern, AwaitExpression,
    BinaryExpression, BlockStatement, BreakStatement, CallExpression, ChainExpression, ClassData, ClassDeclaration,
    ClassExpression, ConditionalExpression, ContinueStatement, DoWhileStatement, Expression, ExpressionStatement,
    ForInStatement, ForOfStatement, ForStatement, FunctionData, FunctionDeclaration, FunctionExpression, Identifier,
    IfStatement, ImportExpression, LabeledStatement, LogicalExpression, MemberExpression, MethodDefinition,
    NativeCallExpression, NewExpression, Node, NodeKindName, ObjectExpression, ObjectPattern, PrivateIdentifier,
    Property, PropertyDefinition, RestElement, ReturnStatement, SequenceExpression, SpreadElement, Statement,
    StaticBlock, SwitchStatement, TaggedTemplateExpression, TemplateLiteral, ThrowStatement, TryStatement,
    UnaryExpression, UpdateExpression, VariableDeclaration, VariableDeclarator, WhileStatement, WithStatement,
    YieldExpression, assign_op, fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_e0fa2,
    fast_Walk_Node_ptr_Lambda_ref_752_2c8ff, node_kind, variable_kind,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::lib::__functional::function::__Cr_function_fn_acf67;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_ScopeAnalysis;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{
    __Cr_vector_Expression_ptr_1a37f, __Cr_vector_Identifier_ptr_0287e, __Cr_vector_Node_ptr_bfb49,
    __Cr_vector_Scope_ptr_89828, __Cr_vector_Statement_ptr_35b77, vector_AnnexBFunction, vector_Binding_ptr,
    vector_JsType, vector_PendingReference, vector_SwitchCase_ptr, vector_TemplateElement_ptr,
    vector_VariableDeclarator_ptr,
};
use crate::lib::deque::__Cr_deque_04573;
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, FlatHashMapPolicy_string_view_Binding_ptr, flat_hash_map_Scope_ptr_48fa,
    flat_hash_map_string_view_c067,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy_string_view, flat_hash_set_string_view_8258,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    map_slot_type, map_slot_type_string_view_Binding_ptr,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    container_internal_raw_hash_map_b3e01, raw_hash_map_1f97,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_iterator_ref_iterator_ref_4462b,
    container_internal_op_ne_const_iterator_ref_const_iterator_ref_2711f,
    container_internal_op_ne_iterator_ref_iterator_ref_2bc3d, container_internal_raw_hash_set_60269,
    container_internal_raw_hash_set_const_iterator_3b3d9, container_internal_raw_hash_set_iterator_4711d,
    raw_hash_set_ae75, raw_hash_set_ae75_iterator,
};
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
    /// True if renaming the binding and all its references cannot change the
    /// program's meaning: no dynamic scoping involved, not `arguments`, not a
    /// script-level binding (those are reachable by name from other scripts,
    /// `new Function` bodies and indirect eval), no Annex B interaction.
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
        if op_eq_i8_char_traits_i8_1(
            (*this).name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"arguments".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        ) {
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
    /// True if names in this scope or an enclosing one may be resolved
    /// dynamically (`with`, direct eval).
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

    /// The nearest enclosing function-like scope (or the script scope).
    pub unsafe fn var_scope(this: *mut Self) -> *mut Self {
        let mut s = this;
        while !Self::is_var_scope(s) && !(*s).parent.is_null() {
            s = (*s).parent;
        }
        s
    }

    pub unsafe fn var_scope_const(this: *const Self) -> *const Self { Self::var_scope(this as *mut Self) }

    /// The nearest enclosing non-arrow function scope, or nullptr at the
    /// script level: where `this`/`arguments`/`new.target` come from.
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

    pub unsafe fn Lookup(this: *const Self, name: basic_string_view<i8, char_traits_i8>) -> *mut Binding {
        let mut s = this;
        while !s.is_null() {
            let it = container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::container_internal_find_string_view_string_view_ref_const_3522_bc6dc(&raw const (*s).by_name.base.base, &raw const name);
            if container_internal_op_ne_const_iterator_ref_const_iterator_ref_2711f::<
                FlatHashMapPolicy_string_view_Binding_ptr,
                map_slot_type_string_view_Binding_ptr,
            >(
                &raw const it,
                &container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::end_const::<
                    map_slot_type_string_view_Binding_ptr,
                >(&raw const (*s).by_name.base.base),
            ) {
                return (*container_internal_raw_hash_set_const_iterator_3b3d9::<
                    FlatHashMapPolicy_string_view_Binding_ptr,
                    map_slot_type_string_view_Binding_ptr,
                >::op_arrow(&raw const it))
                .second;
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

/// Collects the binding identifiers of a pattern (Identifier, ObjectPattern,
/// ArrayPattern, AssignmentPattern, RestElement) in source order. Default
/// value expressions and computed keys are not descended into.
pub unsafe fn CollectBoundIdentifiers(pattern: *mut Node, out: *mut __Cr_vector_Identifier_ptr_0287e) {
    if pattern.is_null() {
        return;
    }
    match (*pattern).kind {
        node_kind::kIdentifier => {
            __Cr_vector_Identifier_ptr_0287e::__Cr_push_back_T_780bf(out, Node::Cast::<Identifier>(pattern));
        }
        node_kind::kObjectPattern => {
            let range_1 = &raw mut (*Node::Cast::<ObjectPattern>(pattern)).properties;
            for property in rt::values(
                __Cr_vector_Node_ptr_bfb49::begin(range_1).__i_,
                __Cr_vector_Node_ptr_bfb49::end(range_1).__i_,
            ) {
                let p = Node::As::<Property, { Property::kKind }>(property);
                if !p.is_null() {
                    CollectBoundIdentifiers((*p).value as *mut Node, out);
                } else {
                    CollectBoundIdentifiers(property, out);
                }
            }
        }
        node_kind::kArrayPattern => {
            let range_2 = &raw mut (*Node::Cast::<ArrayPattern>(pattern)).elements;
            for element in rt::values(
                __Cr_vector_Expression_ptr_1a37f::begin(range_2).__i_,
                __Cr_vector_Expression_ptr_1a37f::end(range_2).__i_,
            ) {
                CollectBoundIdentifiers(element as *mut Node, out);
            }
        }
        node_kind::kAssignmentPattern => {
            CollectBoundIdentifiers((*Node::Cast::<AssignmentPattern>(pattern)).left as *mut Node, out);
        }
        node_kind::kRestElement => {
            CollectBoundIdentifiers((*Node::Cast::<RestElement>(pattern)).argument as *mut Node, out);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeBuilder {
    pub analysis_: *mut ScopeAnalysis,
    pub current_: *mut Scope,
    pub pending_: vector_PendingReference,
    pub annex_b_functions_: vector_AnnexBFunction,
    pub names_function_ids_: __Cr_vector_Identifier_ptr_0287e,
    /// Names of the function declarations directly in a kFunctionBody scope.
    pub body_function_names_: flat_hash_map_Scope_ptr_48fa,
}

impl rt::Destroy for ScopeBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopeBuilder) { ScopeBuilder::dtor(this) }
}

impl ScopeBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        flat_hash_map_Scope_ptr_48fa::absl_dtor_f34f9(&raw mut (*this).body_function_names_);
        __Cr_vector_Identifier_ptr_0287e::__Cr_dtor_6810b(&raw mut (*this).names_function_ids_);
        vector_AnnexBFunction::__Cr_dtor_6810b(&raw mut (*this).annex_b_functions_);
        vector_PendingReference::__Cr_dtor_6810b(&raw mut (*this).pending_);
    }

    #[inline]
    pub unsafe fn new(analysis: *mut ScopeAnalysis) -> Self {
        Self {
            analysis_: analysis,
            current_: std::ptr::null_mut::<Scope>(),
            pending_: vector_PendingReference::new(),
            annex_b_functions_: vector_AnnexBFunction::new(),
            names_function_ids_: __Cr_vector_Identifier_ptr_0287e::new(),
            body_function_names_: flat_hash_map_Scope_ptr_48fa::absl_new_62f29(),
        }
    }

    #[inline]
    pub unsafe fn Build(this: *mut Self, tree: *mut Tree) {
        let program = Tree::root(tree);
        let root = Self::NewScope(this, scope_kind::kScript, program as *mut Node);
        (*root).strict = (*program).strict;
        (*(*this).analysis_).root_ = root;
        (*this).current_ = root;
        for statement in rt::values(
            __Cr_vector_Statement_ptr_35b77::begin(&raw mut (*program).body).__i_,
            __Cr_vector_Statement_ptr_35b77::end(&raw mut (*program).body).__i_,
        ) {
            Self::VisitStatement(this, statement);
        }
        Self::Resolve(this);
        Self::PinAnnexBFunctions(this);
        for identifier in rt::values(
            __Cr_vector_Identifier_ptr_0287e::begin(&raw mut (*this).names_function_ids_).__i_,
            __Cr_vector_Identifier_ptr_0287e::end(&raw mut (*this).names_function_ids_).__i_,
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
    // --- scopes and bindings ---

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
            __Cr_vector_Scope_ptr_89828::__Cr_push_back_T_7444b(&raw mut (*(*this).current_).children, scope);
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
    pub unsafe fn NoteName(this: *mut Self, name: basic_string_view<i8, char_traits_i8>) {
        container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::insert_string_view(
            &raw mut (*(*this).analysis_).all_names_.base,
            name,
        );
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
                __Cr_vector_Identifier_ptr_0287e::__Cr_push_back_T_7444b(&raw mut (*merged).declarations, identifier);
                ScopeAnalysis::SetBindingOf((*this).analysis_, identifier, merged);
                Self::PinCatchParameterRedeclaration(this, merged);
                return merged;
            }
        }
        let mut result: *mut Binding = std::ptr::null_mut::<Binding>();
        let it = container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::container_internal_find_string_view_string_view_ref_3509_0f7bc(&raw mut (*scope).by_name.base.base, &raw const (*identifier).name);
        if container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
            FlatHashMapPolicy_string_view_Binding_ptr,
            map_slot_type_string_view_Binding_ptr,
        >(
            &raw const it,
            &container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::end::<
                map_slot_type_string_view_Binding_ptr,
            >(&raw mut (*scope).by_name.base.base),
        ) {
            let existing = (*container_internal_raw_hash_set_iterator_4711d::<
                FlatHashMapPolicy_string_view_Binding_ptr,
                map_slot_type_string_view_Binding_ptr,
            >::op_arrow(&raw const it))
            .second;
            let existing_is_inner_name =
                (*existing).kind == binding_kind::kFunctionName || (*existing).kind == binding_kind::kClassName;
            if !existing_is_inner_name {
                // Redeclaration (`var x; var x;`, or an early error we tolerate):
                // one binding, several declaration sites. `var x; function x(){}`
                // is a function binding (its name is observable).
                __Cr_vector_Identifier_ptr_0287e::__Cr_push_back_T_7444b(&raw mut (*existing).declarations, identifier);
                if kind == binding_kind::kFunction && (*existing).kind == binding_kind::kVar {
                    (*existing).kind = binding_kind::kFunction;
                }
                ScopeAnalysis::SetBindingOf((*this).analysis_, identifier, existing);
                result = existing;
            }
            // Parameters and body declarations shadow a function expression's
            // own name; keep the inner-name binding around but hide it.
        }
        if result.is_null() {
            let binding = ScopeAnalysis::NewBinding((*this).analysis_);
            (*binding).name = (*identifier).name;
            (*binding).kind = kind;
            (*binding).scope = scope;
            (*binding).identifier = identifier;
            (*binding).declaration = declaration;
            __Cr_vector_Identifier_ptr_0287e::__Cr_push_back_T_7444b(&raw mut (*binding).declarations, identifier);
            result = binding;
            vector_Binding_ptr::__Cr_push_back_T_7444b(&raw mut (*scope).bindings, result);
            *container_internal_raw_hash_map_b3e01::<FlatHashMapPolicy_string_view_Binding_ptr>::op_index_string_view_75cc(&raw mut (*scope).by_name.base, &raw const (*result).name) = result;
            ScopeAnalysis::SetBindingOf((*this).analysis_, identifier, result);
        }
        if kind == binding_kind::kVar {
            Self::PinCatchParameterRedeclaration(this, result);
        }
        result
    }

    /// A `var` does not always create a binding of its own:
    /// - in the separate body scope of a function with non-simple parameters,
    ///   `var x` where `x` is a parameter creates a body binding that is
    ///   initialized from the parameter; treating both as one binding keeps
    ///   renaming sound (closures in parameter defaults do not observe body
    ///   writes, which a later dataflow analysis may want to model);
    /// - `var arguments` in a function keeps the implicit arguments object.
    #[inline]
    pub unsafe fn VarMergeTarget(
        this: *mut Self,
        name: basic_string_view<i8, char_traits_i8>,
        var_scope: *mut Scope,
    ) -> *mut Binding {
        let mut function_scope = var_scope;
        if (*var_scope).kind == scope_kind::kFunctionBody {
            function_scope = (*var_scope).parent;
            let it = container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::container_internal_find_string_view_string_view_ref_3509_0f7bc(&raw mut (*function_scope).by_name.base.base, &raw const name);
            if container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
                FlatHashMapPolicy_string_view_Binding_ptr,
                map_slot_type_string_view_Binding_ptr,
            >(
                &raw const it,
                &container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::end::<
                    map_slot_type_string_view_Binding_ptr,
                >(&raw mut (*function_scope).by_name.base.base),
            ) && (*(*container_internal_raw_hash_set_iterator_4711d::<
                FlatHashMapPolicy_string_view_Binding_ptr,
                map_slot_type_string_view_Binding_ptr,
            >::op_arrow(&raw const it))
            .second)
                .kind
                == binding_kind::kParameter
            {
                // Unless a function declaration in the body owns the name: then
                // the body binding starts out as that function, not the parameter.
                let names = raw_hash_set_ae75::container_internal_find_T_3509_5921d(
                    &raw mut (*this).body_function_names_.base.base,
                    &raw const var_scope,
                );
                if container_internal_op_eq_iterator_ref_iterator_ref_4462b::<
                    FlatHashMapPolicy<*mut Scope, flat_hash_set_string_view_8258>,
                    map_slot_type<*mut Scope, flat_hash_set_string_view_8258>,
                >(
                    &raw const names,
                    &raw_hash_set_ae75::end::<map_slot_type<*mut Scope, flat_hash_set_string_view_8258>>(
                        &raw mut (*this).body_function_names_.base.base,
                    ),
                ) || container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::count_string_view(
                    &raw mut (*raw_hash_set_ae75_iterator::op_arrow(&raw const names)).second
                        as *const container_internal_raw_hash_set_60269<FlatHashSetPolicy_string_view>,
                    &raw const name,
                ) == 0
                {
                    return (*container_internal_raw_hash_set_iterator_4711d::<
                        FlatHashMapPolicy_string_view_Binding_ptr,
                        map_slot_type_string_view_Binding_ptr,
                    >::op_arrow(&raw const it))
                    .second;
                }
            }
        }
        if op_eq_i8_char_traits_i8_1(
            name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"arguments".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        ) && (*function_scope).kind == scope_kind::kFunction
        {
            let it = container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::container_internal_find_string_view_string_view_ref_3509_0f7bc(&raw mut (*function_scope).by_name.base.base, &raw const name);
            if container_internal_op_eq_iterator_ref_iterator_ref_4462b::<
                FlatHashMapPolicy_string_view_Binding_ptr,
                map_slot_type_string_view_Binding_ptr,
            >(
                &raw const it,
                &container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::end::<
                    map_slot_type_string_view_Binding_ptr,
                >(&raw mut (*function_scope).by_name.base.base),
            ) {
                return Self::ImplicitArguments(this, function_scope);
            }
            if (*(*container_internal_raw_hash_set_iterator_4711d::<
                FlatHashMapPolicy_string_view_Binding_ptr,
                map_slot_type_string_view_Binding_ptr,
            >::op_arrow(&raw const it))
            .second)
                .kind
                == binding_kind::kImplicit
            {
                return (*container_internal_raw_hash_set_iterator_4711d::<
                    FlatHashMapPolicy_string_view_Binding_ptr,
                    map_slot_type_string_view_Binding_ptr,
                >::op_arrow(&raw const it))
                .second;
            }
        }
        std::ptr::null_mut::<Binding>()
    }

    /// Annex B.3.4: `var e` inside `catch (e)` is allowed in sloppy and strict
    /// code alike; the declaration hoists as usual but its initializer assigns
    /// the catch parameter. Neither binding can be renamed on its own.
    #[inline]
    pub unsafe fn PinCatchParameterRedeclaration(this: *mut Self, var_binding: *mut Binding) {
        let mut s = (*this).current_;
        while !s.is_null() && s != (*var_binding).scope {
            'next: {
                if (*s).kind != scope_kind::kCatch {
                    break 'next;
                }
                let it = container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::container_internal_find_string_view_string_view_ref_3509_0f7bc(&raw mut (*s).by_name.base.base, &raw const (*var_binding).name);
                if container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
                    FlatHashMapPolicy_string_view_Binding_ptr,
                    map_slot_type_string_view_Binding_ptr,
                >(
                    &raw const it,
                    &container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::end::<
                        map_slot_type_string_view_Binding_ptr,
                    >(&raw mut (*s).by_name.base.base),
                ) && (*(*container_internal_raw_hash_set_iterator_4711d::<
                    FlatHashMapPolicy_string_view_Binding_ptr,
                    map_slot_type_string_view_Binding_ptr,
                >::op_arrow(&raw const it))
                .second)
                    .kind
                    == binding_kind::kCatchParameter
                {
                    (*(*container_internal_raw_hash_set_iterator_4711d::<
                        FlatHashMapPolicy_string_view_Binding_ptr,
                        map_slot_type_string_view_Binding_ptr,
                    >::op_arrow(&raw const it))
                    .second)
                        .pinned = true;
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
        vector_PendingReference::__Cr_push_back_T_6da8b(
            &raw mut (*this).pending_,
            &mut ScopeBuilder_PendingReference { identifier, scope: (*this).current_, is_write },
        );
    }

    // --- statements ---

    #[inline]
    pub unsafe fn VisitStatements(this: *mut Self, statements: *const __Cr_vector_Statement_ptr_35b77) {
        for statement in rt::values(
            __Cr_vector_Statement_ptr_35b77::begin_const(statements).__i_,
            __Cr_vector_Statement_ptr_35b77::end_const(statements).__i_,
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
                Self::VisitExpression(this, (*Node::Cast::<ExpressionStatement>(statement as *mut Node)).expression);
            }
            node_kind::kBlockStatement => {
                Self::VisitBlock(this, Node::Cast::<BlockStatement>(statement as *mut Node));
            }
            node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
            node_kind::kWithStatement => {
                let s = Node::Cast::<WithStatement>(statement as *mut Node);
                Self::VisitExpression(this, (*s).object);
                let scope = Self::NewScope(this, scope_kind::kWith, &raw mut (*s).base.base);
                let _guard = rt::scoped(ScopeBuilder_ScopeGuard::new(this, scope));
                Self::VisitStatement(this, (*s).body);
            }
            node_kind::kReturnStatement => {
                Self::VisitExpression(this, (*Node::Cast::<ReturnStatement>(statement as *mut Node)).argument);
            }
            node_kind::kThrowStatement => {
                Self::VisitExpression(this, (*Node::Cast::<ThrowStatement>(statement as *mut Node)).argument);
            }
            node_kind::kLabeledStatement => {
                let s = Node::Cast::<LabeledStatement>(statement as *mut Node);
                Self::NoteName(this, (*(*s).label).name);
                Self::Enter(this, &raw mut (*(*s).label).base.base);
                Self::VisitStatement(this, (*s).body);
            }
            node_kind::kBreakStatement => {
                let s = Node::Cast::<BreakStatement>(statement as *mut Node);
                if !(*s).label.is_null() {
                    Self::NoteName(this, (*(*s).label).name);
                    Self::Enter(this, &raw mut (*(*s).label).base.base);
                }
            }
            node_kind::kContinueStatement => {
                let s = Node::Cast::<ContinueStatement>(statement as *mut Node);
                if !(*s).label.is_null() {
                    Self::NoteName(this, (*(*s).label).name);
                    Self::Enter(this, &raw mut (*(*s).label).base.base);
                }
            }
            node_kind::kIfStatement => {
                let s = Node::Cast::<IfStatement>(statement as *mut Node);
                Self::VisitExpression(this, (*s).test);
                Self::VisitStatement(this, (*s).consequent);
                Self::VisitStatement(this, (*s).alternate);
            }
            node_kind::kSwitchStatement => {
                let s = Node::Cast::<SwitchStatement>(statement as *mut Node);
                Self::VisitExpression(this, (*s).discriminant);
                let scope = Self::NewScope(this, scope_kind::kBlock, &raw mut (*s).base.base);
                let _guard_2 = rt::scoped(ScopeBuilder_ScopeGuard::new(this, scope));
                for switch_case in rt::values(
                    vector_SwitchCase_ptr::begin(&raw mut (*s).cases).__i_,
                    vector_SwitchCase_ptr::end(&raw mut (*s).cases).__i_,
                ) {
                    Self::Enter(this, switch_case as *mut Node);
                    Self::VisitExpression(this, (*switch_case).test);
                    Self::VisitStatements(this, &raw const (*switch_case).consequent);
                }
            }
            node_kind::kTryStatement => {
                let s = Node::Cast::<TryStatement>(statement as *mut Node);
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
                let s = Node::Cast::<WhileStatement>(statement as *mut Node);
                Self::VisitExpression(this, (*s).test);
                Self::VisitStatement(this, (*s).body);
            }
            node_kind::kDoWhileStatement => {
                let s = Node::Cast::<DoWhileStatement>(statement as *mut Node);
                Self::VisitStatement(this, (*s).body);
                Self::VisitExpression(this, (*s).test);
            }
            node_kind::kForStatement => {
                let s = Node::Cast::<ForStatement>(statement as *mut Node);
                let scope: *mut Scope = if Self::HasLexicalDeclaration((*s).init) {
                    Self::NewScope(this, scope_kind::kBlock, &raw mut (*s).base.base)
                } else {
                    (*this).current_
                };
                let _guard_4 = rt::scoped(ScopeBuilder_ScopeGuard::new(this, scope));
                if !(*s).init.is_null() {
                    let declaration = Node::As::<VariableDeclaration, { VariableDeclaration::kKind }>((*s).init);
                    if !declaration.is_null() {
                        Self::VisitVariableDeclaration(this, declaration);
                    } else {
                        Self::VisitExpression(this, Node::Cast::<Expression>((*s).init));
                    }
                }
                Self::VisitExpression(this, (*s).test);
                Self::VisitExpression(this, (*s).update);
                Self::VisitStatement(this, (*s).body);
            }
            node_kind::kForInStatement => {
                let s = Node::Cast::<ForInStatement>(statement as *mut Node);
                Self::VisitForEach(this, s as *mut Statement, (*s).left, (*s).right, (*s).body);
            }
            node_kind::kForOfStatement => {
                let s = Node::Cast::<ForOfStatement>(statement as *mut Node);
                Self::VisitForEach(this, s as *mut Statement, (*s).left, (*s).right, (*s).body);
            }
            node_kind::kFunctionDeclaration => {
                let fn_ = Node::Cast::<FunctionDeclaration>(statement as *mut Node);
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
                        vector_AnnexBFunction::__Cr_push_back_T_6da8b(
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
                    /* is_arrow= */ false,
                    /* is_expression= */ false,
                );
            }
            node_kind::kVariableDeclaration => {
                Self::VisitVariableDeclaration(this, Node::Cast::<VariableDeclaration>(statement as *mut Node));
            }
            node_kind::kClassDeclaration => {
                let cls = Node::Cast::<ClassDeclaration>(statement as *mut Node);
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
                    /* is_expression= */ false,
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
            Node::As::<VariableDeclaration, { VariableDeclaration::kKind }>(node)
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
        let declaration = Node::As::<VariableDeclaration, { VariableDeclaration::kKind }>(left);
        if !declaration.is_null() {
            Self::VisitVariableDeclaration(this, declaration);
        } else {
            Self::VisitAssignmentTarget(this, Node::Cast::<Expression>(left));
        }
        Self::VisitExpression(this, right);
        Self::VisitStatement(this, body);
    }

    #[inline]
    pub unsafe fn VisitVariableDeclaration(this: *mut Self, declaration: *mut VariableDeclaration) {
        Self::Enter(this, &raw mut (*declaration).base.base);
        let mut kind = binding_kind::kVar;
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
        for declarator in rt::values(
            vector_VariableDeclarator_ptr::begin(&raw mut (*declaration).declarations).__i_,
            vector_VariableDeclarator_ptr::end(&raw mut (*declaration).declarations).__i_,
        ) {
            Self::Enter(this, declarator as *mut Node);
            Self::VisitBindingPattern(this, (*declarator).target as *mut Node, kind, declarator as *mut Node);
            Self::VisitExpression(this, (*declarator).init);
            Self::NoteNameInference(this, (*declarator).target as *mut Node, (*declarator).init);
        }
    }

    /// `x = function() {}`, `let x = class {}`, `[x = () => {}] = a`: the
    /// function's `name` property is taken from the binding.
    #[inline]
    pub unsafe fn IsAnonymousFunctionDefinition(e: *mut Expression) -> bool {
        if e.is_null() {
            return false;
        }
        match (*e).base.kind {
            node_kind::kArrowFunctionExpression => true,
            node_kind::kFunctionExpression => {
                (*Node::Cast::<FunctionExpression>(e as *mut Node)).base_FunctionData.name.is_null()
            }
            node_kind::kClassExpression => {
                (*Node::Cast::<ClassExpression>(e as *mut Node)).base_ClassData.name.is_null()
            }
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
        __Cr_vector_Identifier_ptr_0287e::__Cr_push_back_T_780bf(
            &raw mut (*this).names_function_ids_,
            Node::Cast::<Identifier>(target),
        );
    }

    /// Declares the identifiers of a binding pattern; default values and
    /// computed keys are expressions evaluated in the current scope.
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
                Self::Declare(this, Node::Cast::<Identifier>(pattern), kind, declaration, scope);
            }
            node_kind::kObjectPattern => {
                let range_1 = &raw mut (*Node::Cast::<ObjectPattern>(pattern)).properties;
                for property in rt::values(
                    __Cr_vector_Node_ptr_bfb49::begin(range_1).__i_,
                    __Cr_vector_Node_ptr_bfb49::end(range_1).__i_,
                ) {
                    Self::Enter(this, property);
                    let p = Node::As::<Property, { Property::kKind }>(property);
                    if !p.is_null() {
                        Self::VisitPropertyKey(this, (*p).key, (*p).computed);
                        Self::VisitBindingPattern(this, (*p).value as *mut Node, kind, declaration);
                    } else {
                        Self::VisitBindingPattern(this, property, kind, declaration);
                    }
                }
            }
            node_kind::kArrayPattern => {
                let range_2 = &raw mut (*Node::Cast::<ArrayPattern>(pattern)).elements;
                for element in rt::values(
                    __Cr_vector_Expression_ptr_1a37f::begin(range_2).__i_,
                    __Cr_vector_Expression_ptr_1a37f::end(range_2).__i_,
                ) {
                    Self::VisitBindingPattern(this, element as *mut Node, kind, declaration);
                }
            }
            node_kind::kAssignmentPattern => {
                let p = Node::Cast::<AssignmentPattern>(pattern);
                Self::VisitBindingPattern(this, (*p).left as *mut Node, kind, declaration);
                Self::VisitExpression(this, (*p).right);
                Self::NoteNameInference(this, (*p).left as *mut Node, (*p).right);
            }
            node_kind::kRestElement => {
                Self::VisitBindingPattern(
                    this,
                    (*Node::Cast::<RestElement>(pattern)).argument as *mut Node,
                    kind,
                    declaration,
                );
            }
            _ => {
                // Not a pattern (e.g. a MemberExpression in a sloppy for-in head
                // that the parser let through): treat as an assignment target.
                Self::VisitAssignmentTarget(this, Node::Cast::<Expression>(pattern));
            }
        }
    }

    // --- expressions ---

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
        let id = Node::As::<Identifier, { Identifier::kKind }>(key as *mut Node);
        if !id.is_null() {
            Self::NoteName(this, (*id).name);
        }
        let id = Node::As::<PrivateIdentifier, { PrivateIdentifier::kKind }>(key as *mut Node);
        if !id.is_null() {
            Self::NoteName(this, (*id).name);
        }
    }

    #[inline]
    pub unsafe fn VisitExpressions(this: *mut Self, expressions: *const __Cr_vector_Expression_ptr_1a37f) {
        for expression in rt::values(
            __Cr_vector_Expression_ptr_1a37f::begin_const(expressions).__i_,
            __Cr_vector_Expression_ptr_1a37f::end_const(expressions).__i_,
        ) {
            Self::VisitExpression(this, expression);
        }
    }

    /// An expression in assignment-target position: identifiers are writes,
    /// patterns bind nothing (they assign to existing targets).
    #[inline]
    pub unsafe fn VisitAssignmentTarget(this: *mut Self, target: *mut Expression) {
        if target.is_null() {
            return;
        }
        Self::Enter(this, target as *mut Node);
        match (*target).base.kind {
            node_kind::kIdentifier => {
                Self::Reference(this, Node::Cast::<Identifier>(target as *mut Node), /* is_write= */ true);
            }
            node_kind::kObjectPattern => {
                let range_1 = &raw mut (*Node::Cast::<ObjectPattern>(target as *mut Node)).properties;
                for property in rt::values(
                    __Cr_vector_Node_ptr_bfb49::begin(range_1).__i_,
                    __Cr_vector_Node_ptr_bfb49::end(range_1).__i_,
                ) {
                    Self::Enter(this, property);
                    let p = Node::As::<Property, { Property::kKind }>(property);
                    if !p.is_null() {
                        Self::VisitPropertyKey(this, (*p).key, (*p).computed);
                        Self::VisitAssignmentTarget(this, (*p).value);
                    } else {
                        Self::VisitAssignmentTarget(this, Node::Cast::<Expression>(property));
                    }
                }
            }
            node_kind::kArrayPattern => {
                let range_2 = &raw mut (*Node::Cast::<ArrayPattern>(target as *mut Node)).elements;
                for element in rt::values(
                    __Cr_vector_Expression_ptr_1a37f::begin(range_2).__i_,
                    __Cr_vector_Expression_ptr_1a37f::end(range_2).__i_,
                ) {
                    Self::VisitAssignmentTarget(this, element);
                }
            }
            node_kind::kAssignmentPattern => {
                let p = Node::Cast::<AssignmentPattern>(target as *mut Node);
                Self::VisitAssignmentTarget(this, (*p).left);
                Self::VisitExpression(this, (*p).right);
                Self::NoteNameInference(this, (*p).left as *mut Node, (*p).right);
            }
            node_kind::kRestElement => {
                Self::VisitAssignmentTarget(this, (*Node::Cast::<RestElement>(target as *mut Node)).argument);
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
                Self::Reference(this, Node::Cast::<Identifier>(e as *mut Node), /* is_write= */ false);
            }
            node_kind::kPrivateIdentifier => {
                Self::NoteName(this, (*Node::Cast::<PrivateIdentifier>(e as *mut Node)).name);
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
                Self::VisitExpressions(this, &raw const (*Node::Cast::<ArrayExpression>(e as *mut Node)).elements);
            }
            node_kind::kObjectExpression => {
                let range_1 = &raw mut (*Node::Cast::<ObjectExpression>(e as *mut Node)).properties;
                for property in rt::values(
                    __Cr_vector_Node_ptr_bfb49::begin(range_1).__i_,
                    __Cr_vector_Node_ptr_bfb49::end(range_1).__i_,
                ) {
                    Self::Enter(this, property);
                    let p = Node::As::<Property, { Property::kKind }>(property);
                    if !p.is_null() {
                        Self::VisitPropertyKey(this, (*p).key, (*p).computed);
                        Self::VisitExpression(this, (*p).value);
                    } else {
                        Self::VisitExpression(this, Node::Cast::<Expression>(property));
                    }
                }
            }
            node_kind::kFunctionExpression => {
                let p_ = Node::Cast::<FunctionExpression>(e as *mut Node);
                Self::VisitFunction(
                    this,
                    if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                    e as *mut Node,
                    /* is_arrow= */ false,
                    /* is_expression= */ true,
                );
            }
            node_kind::kArrowFunctionExpression => {
                let p_ = Node::Cast::<ArrowFunctionExpression>(e as *mut Node);
                Self::VisitFunction(
                    this,
                    if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                    e as *mut Node,
                    /* is_arrow= */ true,
                    /* is_expression= */ true,
                );
            }
            node_kind::kClassExpression => {
                let p_ = Node::Cast::<ClassExpression>(e as *mut Node);
                Self::VisitClass(
                    this,
                    if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                    e as *mut Node,
                    /* is_expression= */ true,
                );
            }
            node_kind::kUnaryExpression => {
                Self::VisitExpression(this, (*Node::Cast::<UnaryExpression>(e as *mut Node)).argument);
            }
            node_kind::kUpdateExpression => {
                Self::VisitAssignmentTarget(this, (*Node::Cast::<UpdateExpression>(e as *mut Node)).argument);
            }
            node_kind::kBinaryExpression => {
                let b = Node::Cast::<BinaryExpression>(e as *mut Node);
                Self::VisitExpression(this, (*b).left);
                Self::VisitExpression(this, (*b).right);
            }
            node_kind::kLogicalExpression => {
                let l = Node::Cast::<LogicalExpression>(e as *mut Node);
                Self::VisitExpression(this, (*l).left);
                Self::VisitExpression(this, (*l).right);
            }
            node_kind::kAssignmentExpression => {
                let a = Node::Cast::<AssignmentExpression>(e as *mut Node);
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
                let m = Node::Cast::<MemberExpression>(e as *mut Node);
                Self::VisitExpression(this, (*m).object);
                Self::VisitPropertyKey(this, (*m).property, (*m).computed);
            }
            node_kind::kConditionalExpression => {
                let c = Node::Cast::<ConditionalExpression>(e as *mut Node);
                Self::VisitExpression(this, (*c).test);
                Self::VisitExpression(this, (*c).consequent);
                Self::VisitExpression(this, (*c).alternate);
            }
            node_kind::kCallExpression => {
                let c = Node::Cast::<CallExpression>(e as *mut Node);
                let callee = Node::As::<Identifier, { Identifier::kKind }>((*c).callee as *mut Node);
                if !callee.is_null() {
                    if op_eq_i8_char_traits_i8_1(
                        (*callee).name,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"eval".as_ptr(),
                            __size_: 4,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        (*(*this).current_).has_direct_eval = true;
                    }
                }
                Self::VisitExpression(this, (*c).callee);
                Self::VisitExpressions(this, &raw const (*c).arguments);
            }
            node_kind::kNewExpression => {
                let n = Node::Cast::<NewExpression>(e as *mut Node);
                Self::VisitExpression(this, (*n).callee);
                Self::VisitExpressions(this, &raw const (*n).arguments);
            }
            node_kind::kSequenceExpression => {
                Self::VisitExpressions(
                    this,
                    &raw const (*Node::Cast::<SequenceExpression>(e as *mut Node)).expressions,
                );
            }
            node_kind::kYieldExpression => {
                Self::VisitExpression(this, (*Node::Cast::<YieldExpression>(e as *mut Node)).argument);
            }
            node_kind::kAwaitExpression => {
                Self::VisitExpression(this, (*Node::Cast::<AwaitExpression>(e as *mut Node)).argument);
            }
            node_kind::kTemplateLiteral => {
                let t = Node::Cast::<TemplateLiteral>(e as *mut Node);
                for quasi in rt::values(
                    vector_TemplateElement_ptr::begin(&raw mut (*t).quasis).__i_,
                    vector_TemplateElement_ptr::end(&raw mut (*t).quasis).__i_,
                ) {
                    Self::Enter(this, quasi as *mut Node);
                }
                Self::VisitExpressions(this, &raw const (*t).expressions);
            }
            node_kind::kTaggedTemplateExpression => {
                let t = Node::Cast::<TaggedTemplateExpression>(e as *mut Node);
                Self::VisitExpression(this, (*t).tag);
                Self::VisitExpression(this, (*t).quasi as *mut Expression);
            }
            node_kind::kImportExpression => {
                let i = Node::Cast::<ImportExpression>(e as *mut Node);
                Self::VisitExpression(this, (*i).source);
                Self::VisitExpression(this, (*i).options);
            }
            node_kind::kChainExpression => {
                Self::VisitExpression(this, (*Node::Cast::<ChainExpression>(e as *mut Node)).expression);
            }
            node_kind::kSpreadElement => {
                Self::VisitExpression(this, (*Node::Cast::<SpreadElement>(e as *mut Node)).argument);
            }
            node_kind::kNativeCallExpression => {
                Self::VisitExpressions(
                    this,
                    &raw const (*Node::Cast::<NativeCallExpression>(e as *mut Node)).arguments,
                );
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

    // --- functions and classes ---

    #[inline]
    pub unsafe fn HasSimpleParameters(fn_: *const FunctionData) -> bool {
        let mut begin_1 = __Cr_vector_Expression_ptr_1a37f::begin_const(&raw const (*fn_).params);
        let end_1 = __Cr_vector_Expression_ptr_1a37f::end_const(&raw const (*fn_).params);
        while !__Cr_op_eq_T_T_1f82b::<*mut Expression>(begin_1, end_1) {
            let param = *begin_1.op_deref() as *const Expression;
            if param.is_null() || (*param).base.kind != node_kind::kIdentifier {
                return false;
            }
            __wrap_iter::<*const *mut Expression>::__Cr_op_inc_9f5ff(&raw mut begin_1);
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
        for param in rt::values(
            __Cr_vector_Expression_ptr_1a37f::begin(&raw mut (*fn_).params).__i_,
            __Cr_vector_Expression_ptr_1a37f::end(&raw mut (*fn_).params).__i_,
        ) {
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
            for statement in rt::values(
                __Cr_vector_Statement_ptr_35b77::begin(&raw mut (*(*fn_).body).body).__i_,
                __Cr_vector_Statement_ptr_35b77::end(&raw mut (*(*fn_).body).body).__i_,
            ) {
                let declaration =
                    Node::As::<FunctionDeclaration, { FunctionDeclaration::kKind }>(statement as *mut Node);
                if !declaration.is_null() {
                    if !(*declaration).base_FunctionData.name.is_null() {
                        container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::insert_string_view(
                            raw_hash_map_1f97::op_index_Scope_ptr_7377(
                                &raw mut (*this).body_function_names_.base,
                                &raw const body_scope,
                            )
                                as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy_string_view>,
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
        for member in rt::values(
            __Cr_vector_Node_ptr_bfb49::begin(&raw mut (*(*cls).body).members).__i_,
            __Cr_vector_Node_ptr_bfb49::end(&raw mut (*(*cls).body).members).__i_,
        ) {
            Self::Enter(this, member);
            match (*member).kind {
                node_kind::kMethodDefinition => {
                    let m = Node::Cast::<MethodDefinition>(member);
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
                            /* is_arrow= */ false,
                            /* is_expression= */ false,
                        );
                    }
                }
                node_kind::kPropertyDefinition => {
                    let p = Node::Cast::<PropertyDefinition>(member);
                    Self::VisitPropertyKey(this, (*p).key, (*p).computed);
                    if !(*p).value.is_null() {
                        let init_scope = Self::NewScope(this, scope_kind::kFieldInit, p as *mut Node);
                        let _init_guard = rt::scoped(ScopeBuilder_ScopeGuard::new(this, init_scope));
                        Self::VisitExpression(this, (*p).value);
                    }
                }
                node_kind::kStaticBlock => {
                    let block = Node::Cast::<StaticBlock>(member);
                    let block_scope = Self::NewScope(this, scope_kind::kStaticBlock, block as *mut Node);
                    let _block_guard = rt::scoped(ScopeBuilder_ScopeGuard::new(this, block_scope));
                    Self::VisitStatements(this, &raw const (*block).body);
                }
                _ => {}
            }
        }
    }

    // --- resolution ---

    #[inline]
    pub unsafe fn Resolve(this: *mut Self) {
        for reference in rt::each(
            vector_PendingReference::begin(&raw mut (*this).pending_).__i_,
            vector_PendingReference::end(&raw mut (*this).pending_).__i_,
        ) {
            let mut binding: *mut Binding = std::ptr::null_mut::<Binding>();
            let mut dynamic = false;
            let mut s = (*reference).scope;
            while !s.is_null() {
                if (*s).kind == scope_kind::kWith || (*s).has_direct_eval {
                    dynamic = true;
                }
                let it = container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::container_internal_find_string_view_string_view_ref_3509_0f7bc(&raw mut (*s).by_name.base.base, &raw const (*(*reference).identifier).name);
                if container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
                    FlatHashMapPolicy_string_view_Binding_ptr,
                    map_slot_type_string_view_Binding_ptr,
                >(
                    &raw const it,
                    &container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::end::<
                        map_slot_type_string_view_Binding_ptr,
                    >(&raw mut (*s).by_name.base.base),
                ) {
                    binding = (*container_internal_raw_hash_set_iterator_4711d::<
                        FlatHashMapPolicy_string_view_Binding_ptr,
                        map_slot_type_string_view_Binding_ptr,
                    >::op_arrow(&raw const it))
                    .second;
                    break;
                }
                if op_eq_i8_char_traits_i8_1(
                    (*(*reference).identifier).name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"arguments".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                ) && (*s).kind == scope_kind::kFunction
                {
                    binding = Self::ImplicitArguments(this, s);
                    break;
                }
                s = (*s).parent;
            }
            if binding.is_null() {
                __Cr_vector_Identifier_ptr_0287e::__Cr_push_back_T_7444b(
                    &raw mut (*(*this).analysis_).unresolved_,
                    (*reference).identifier,
                );
                continue;
            }
            ScopeAnalysis::SetBindingOf((*this).analysis_, (*reference).identifier, binding);
            __Cr_vector_Identifier_ptr_0287e::__Cr_push_back_T_7444b(
                &raw mut (*binding).references,
                (*reference).identifier,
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
        (*binding).name = basic_string_view::<i8, char_traits_i8> {
            __data_: c"arguments".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        };
        (*binding).kind = binding_kind::kImplicit;
        (*binding).scope = scope;
        vector_Binding_ptr::__Cr_push_back_T_7444b(&raw mut (*scope).bindings, binding);
        *container_internal_raw_hash_map_b3e01::<FlatHashMapPolicy_string_view_Binding_ptr>::op_index_string_view_75cc(&raw mut (*scope).by_name.base, &raw const (*binding).name) = binding;
        binding
    }

    /// Annex B.3.3, second half: whether a block-level function is hoisted
    /// depends on the lexical bindings of the same name between the block and
    /// the function scope, and the hoisted `var` merges with any var-scoped
    /// binding of that name. Pin all of them.
    #[inline]
    pub unsafe fn PinAnnexBFunctions(this: *mut Self) {
        for fn_ in rt::each(
            vector_AnnexBFunction::begin(&raw mut (*this).annex_b_functions_).__i_,
            vector_AnnexBFunction::end(&raw mut (*this).annex_b_functions_).__i_,
        ) {
            for binding in rt::values(
                vector_Binding_ptr::begin(&raw mut (*(*this).analysis_).bindings_).__i_,
                vector_Binding_ptr::end(&raw mut (*(*this).analysis_).bindings_).__i_,
            ) {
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

    /// Nodes the explicit visitor did not touch (holes, template elements,
    /// ...) inherit the scope of their parent.
    #[inline]
    pub unsafe fn FillMissingScopes(this: *mut Self, root: *mut Node) {
        fast_Walk_Node_ptr_Lambda_ref_752_2c8ff::<ScopeBuilder_FillMissingScopes_Lambda>(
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
        let mut dynamic = (*scope).kind == scope_kind::kWith || (*scope).has_direct_eval;
        for child in rt::values(
            __Cr_vector_Scope_ptr_89828::begin(&raw mut (*scope).children).__i_,
            __Cr_vector_Scope_ptr_89828::end(&raw mut (*scope).children).__i_,
        ) {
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
    pub name: basic_string_view<i8, char_traits_i8>,
}

impl ScopeAnalysis {
    // ---------------------------------------------------------------------------

    pub unsafe fn ctor(this: *mut Self) {
        (*this).root_ = std::ptr::null_mut::<Scope>();
        (*this).scope_storage_ = __Cr_deque_04573::<Scope>::new();
        (*this).binding_storage_ = __Cr_deque_04573::<Binding>::new();
        (*this).scopes_ = __Cr_vector_Scope_ptr_89828::new();
        (*this).bindings_ = vector_Binding_ptr::new();
        (*this).scope_of_ = __Cr_vector_Scope_ptr_89828::new();
        (*this).binding_of_ = vector_Binding_ptr::new();
        (*this).id_flags_ = vector_JsType::new();
        (*this).unresolved_ = __Cr_vector_Identifier_ptr_0287e::new();
        (*this).all_names_ = flat_hash_set_string_view_8258::absl_new_4ccbb();
    }

    pub unsafe fn dtor(this: *mut Self) {
        flat_hash_set_string_view_8258::absl_dtor_06353(&raw mut (*this).all_names_);
        __Cr_vector_Identifier_ptr_0287e::__Cr_dtor_6810b(&raw mut (*this).unresolved_);
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).id_flags_);
        vector_Binding_ptr::__Cr_dtor_6810b(&raw mut (*this).binding_of_);
        __Cr_vector_Scope_ptr_89828::__Cr_dtor_6810b(&raw mut (*this).scope_of_);
        vector_Binding_ptr::__Cr_dtor_6810b(&raw mut (*this).bindings_);
        __Cr_vector_Scope_ptr_89828::__Cr_dtor_6810b(&raw mut (*this).scopes_);
        __Cr_deque_04573::<Binding>::__Cr_dtor_a474e(&raw mut (*this).binding_storage_);
        __Cr_deque_04573::<Scope>::__Cr_dtor_4ee7d(&raw mut (*this).scope_storage_);
    }

    /// Analyzes the whole tree.
    pub unsafe fn Analyze(tree: *mut Tree) -> unique_ptr_ScopeAnalysis {
        let mut analysis = make_unique_ScopeAnalysis_0();
        let _analysis = rt::guard(&raw mut analysis);
        let ids = Tree::id_limit(tree) as usize;
        __Cr_vector_Scope_ptr_89828::__Cr_assign_usize_T_9111d(
            &raw mut (*analysis.op_arrow()).scope_of_,
            ids,
            &std::ptr::null_mut::<Scope>(),
        );
        vector_Binding_ptr::__Cr_assign_usize_T_9111d(
            &raw mut (*analysis.op_arrow()).binding_of_,
            ids,
            &std::ptr::null_mut::<Binding>(),
        );
        vector_JsType::__Cr_assign_usize_T_28f95(&raw mut (*analysis.op_arrow()).id_flags_, ids, &0);
        let mut builder = ScopeBuilder::new(analysis.get());
        let _builder = rt::guard(&raw mut builder);
        ScopeBuilder::Build(&raw mut builder, tree);
        core::mem::forget(_analysis);
        analysis
    }

    /// overwrites
    /// The tables are sized for the tree at Analyze() time; a node with a larger
    /// id was created afterwards (not a legal input, but keep the lookups total).
    pub unsafe fn SetScopeOf(this: *mut Self, node: *const Node, scope: *mut Scope) {
        if (*node).id as usize >= __Cr_vector_Scope_ptr_89828::size(&raw const (*this).scope_of_) {
            __Cr_vector_Scope_ptr_89828::resize_T(
                &raw mut (*this).scope_of_,
                (*node).id.wrapping_add(1) as usize,
                &std::ptr::null_mut::<Scope>(),
            );
        }
        *__Cr_vector_Scope_ptr_89828::op_index(&raw mut (*this).scope_of_, (*node).id as usize) = scope;
    }

    pub unsafe fn SetScopeIfUnset(this: *mut Self, node: *const Node, scope: *mut Scope) {
        if Self::ScopeOf(this, node).is_null() {
            Self::SetScopeOf(this, node, scope);
        }
    }

    pub unsafe fn SetBindingOf(this: *mut Self, identifier: *const Identifier, binding: *mut Binding) {
        if (*identifier).base.base.id as usize >= vector_Binding_ptr::size(&raw const (*this).binding_of_) {
            vector_Binding_ptr::resize_T(
                &raw mut (*this).binding_of_,
                (*identifier).base.base.id.wrapping_add(1) as usize,
                &std::ptr::null_mut::<Binding>(),
            );
        }
        *vector_Binding_ptr::op_index(&raw mut (*this).binding_of_, (*identifier).base.base.id as usize) = binding;
    }

    pub unsafe fn AddFlag(this: *mut Self, identifier: *const Identifier, flag: ScopeAnalysis_IdFlag) {
        if (*identifier).base.base.id as usize >= vector_JsType::size(&raw const (*this).id_flags_) {
            vector_JsType::resize_u8_ref(
                &raw mut (*this).id_flags_,
                (*identifier).base.base.id.wrapping_add(1) as usize,
                &0,
            );
        }
        *vector_JsType::op_index(&raw mut (*this).id_flags_, (*identifier).base.base.id as usize) =
            *vector_JsType::op_index(&raw mut (*this).id_flags_, (*identifier).base.base.id as usize) | flag;
    }

    pub unsafe fn HasFlag(this: *const Self, identifier: *const Identifier, flag: ScopeAnalysis_IdFlag) -> bool {
        ((*identifier).base.base.id as usize) < vector_JsType::size(&raw const (*this).id_flags_)
            && (*vector_JsType::op_index_const(&raw const (*this).id_flags_, (*identifier).base.base.id as usize)
                & flag)
                != 0
    }

    pub unsafe fn NewScope(this: *mut Self) -> *mut Scope {
        __Cr_vector_Scope_ptr_89828::__Cr_push_back_T_780bf(
            &raw mut (*this).scopes_,
            __Cr_deque_04573::<Scope>::__Cr_emplace_back_1636_b9cc1(&raw mut (*this).scope_storage_),
        );
        *__Cr_vector_Scope_ptr_89828::back(&raw mut (*this).scopes_)
    }

    pub unsafe fn NewBinding(this: *mut Self) -> *mut Binding {
        vector_Binding_ptr::__Cr_push_back_T_780bf(
            &raw mut (*this).bindings_,
            __Cr_deque_04573::<Binding>::__Cr_emplace_back_1636_5e03b(&raw mut (*this).binding_storage_),
        );
        *vector_Binding_ptr::back(&raw mut (*this).bindings_)
    }

    /// The innermost scope that contains `node` (for scope-introducing nodes:
    /// the scope they introduce). nullptr for nodes not in the analyzed tree.
    pub unsafe fn ScopeOf(this: *const Self, node: *const Node) -> *mut Scope {
        if ((*node).id as usize) < __Cr_vector_Scope_ptr_89828::size(&raw const (*this).scope_of_) {
            *__Cr_vector_Scope_ptr_89828::op_index_const(&raw const (*this).scope_of_, (*node).id as usize)
        } else {
            std::ptr::null_mut::<Scope>()
        }
    }

    /// The binding a reference resolves to, or nullptr for globals and for
    /// identifiers that are not references (property names, labels, ...).
    pub unsafe fn BindingOf(this: *const Self, identifier: *const Identifier) -> *mut Binding {
        if ((*identifier).base.base.id as usize) < vector_Binding_ptr::size(&raw const (*this).binding_of_) {
            *vector_Binding_ptr::op_index_const(&raw const (*this).binding_of_, (*identifier).base.base.id as usize)
        } else {
            std::ptr::null_mut::<Binding>()
        }
    }

    /// True if `identifier` is a variable reference (as opposed to a property
    /// name, label or binding identifier).
    pub unsafe fn IsReference(this: *const Self, identifier: *const Identifier) -> bool {
        Self::HasFlag(this, identifier, scope_analysis_id_flag::kIsReference)
    }

    /// True if `identifier` declares a binding.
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
        let mut seen = flat_hash_set_string_view_8258::absl_new_4ccbb();
        let _seen = rt::guard(&raw mut seen);
        let mut s = scope;
        while !s.is_null() {
            for binding in rt::values(
                vector_Binding_ptr::begin(&raw mut (*s).bindings).__i_,
                vector_Binding_ptr::end(&raw mut (*s).bindings).__i_,
            ) {
                if container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::count_string_view(
                    &raw const seen.base,
                    &raw const (*binding).name,
                ) != 0
                {
                    continue;
                }
                // Hidden inner names (shadowed function expression names).
                let it = container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::container_internal_find_string_view_string_view_ref_3509_0f7bc(&raw mut (*s).by_name.base.base, &raw const (*binding).name);
                if container_internal_op_eq_iterator_ref_iterator_ref_4462b::<
                    FlatHashMapPolicy_string_view_Binding_ptr,
                    map_slot_type_string_view_Binding_ptr,
                >(
                    &raw const it,
                    &container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::end::<
                        map_slot_type_string_view_Binding_ptr,
                    >(&raw mut (*s).by_name.base.base),
                ) || (*container_internal_raw_hash_set_iterator_4711d::<
                    FlatHashMapPolicy_string_view_Binding_ptr,
                    map_slot_type_string_view_Binding_ptr,
                >::op_arrow(&raw const it))
                .second
                    != binding
                {
                    continue;
                }
                if initialized_only
                    && Binding::is_lexical(binding)
                    && !(*binding).identifier.is_null()
                    && position >= 0
                    && (*(*binding).identifier).base.base.start > position
                {
                    container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::insert_string_view(
                        &raw mut seen.base,
                        (*binding).name,
                    ); // shadows outer ones all the same (TDZ)
                    continue;
                }
                container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::insert_string_view(
                    &raw mut seen.base,
                    (*binding).name,
                );
                vector_Binding_ptr::__Cr_push_back_T_7444b(ret, binding);
            }
            s = (*s).parent;
        }
        core::mem::forget(_result);
    }
}

/// True if evaluation of code in `inner` is deferred relative to `outer`
/// (a function boundary lies between them), so that a `let` whose
/// initializer contains the code may already be initialized when it runs.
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
    /// All bindings visible to an expression at `node` (i.e. to code replacing
    /// it), innermost first; shadowed bindings are omitted. For
    /// scope-introducing nodes (functions, classes, blocks, loops with lexical
    /// declarations, ...) this is the enclosing scope: code replacing a function
    /// expression does not see its parameters. With `initialized_only`, lexical
    /// bindings declared textually after `node` are omitted, as are `let`/`const`
    /// bindings whose own initializer contains `node` (TDZ approximation).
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
            core::mem::forget(_result);
            return;
        }
        // `let x = ...node...`: x is in its TDZ while the initializer runs, unless
        // the node sits in a nested function that runs later.
        vector_Binding_ptr::__Cr_erase_T_T_dadc1(
            ret,
            __wrap_iter::<*const *mut Binding>::new_T_56(remove_if_37d3(
                vector_Binding_ptr::begin(ret),
                vector_Binding_ptr::end(ret),
                ScopeAnalysis_VisibleAt_Lambda { node: &raw mut node, scope: &raw mut scope },
            )),
            __wrap_iter::<*const *mut Binding>::new_T_56(vector_Binding_ptr::end(ret)),
        );
        core::mem::forget(_result);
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
        if !(*declaration).Is::<{ VariableDeclarator::kKind }>() {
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
    /// All bindings visible to a statement inserted into the statement list of
    /// `owner` (Program, BlockStatement, SwitchCase, StaticBlock) at text
    /// position `position` (the end of the preceding statement, or the owner's
    /// start for the first slot): the scope `owner` holds its statements in plus
    /// the enclosing scopes. With `initialized_only`, lexical bindings declared
    /// after `position` are omitted (TDZ approximation).
    pub unsafe fn VisibleIn(
        ret: *mut vector_Binding_ptr,
        this: *const Self,
        owner: *const Node,
        position: i32,
        initialized_only: bool,
    ) {
        Self::CollectVisible(ret, this, Self::ScopeOf(this, owner), position, initialized_only);
    }

    /// True if no binding named `name` is visible at `node` and no reference
    /// to `name` resolves through `node`'s scope chain, i.e. introducing a
    /// declaration of `name` at `node` cannot change the meaning of existing
    /// code.
    pub unsafe fn IsNameFreeAt(
        this: *const Self,
        node: *const Node,
        name: basic_string_view<i8, char_traits_i8>,
    ) -> bool {
        let scope = Self::ScopeOf(this, node);
        if scope.is_null() {
            return container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::count_string_view(
                &raw const (*this).all_names_.base,
                &raw const name,
            ) == 0;
        }
        if !Scope::Lookup(scope, name).is_null() {
            return false;
        }
        // Any reference to `name` from inside this scope would be captured.
        let mut begin_1 = __Cr_vector_Identifier_ptr_0287e::begin_const(&raw const (*this).unresolved_);
        let end_1 = __Cr_vector_Identifier_ptr_0287e::end_const(&raw const (*this).unresolved_);
        while !__Cr_op_eq_T_T_1f82b::<*mut Identifier>(begin_1, end_1) {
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
            __wrap_iter::<*const *mut Identifier>::__Cr_op_inc_9f5ff(&raw mut begin_1);
        }
        let mut begin_2 = vector_Binding_ptr::begin_const(&raw const (*this).bindings_);
        let end_2 = vector_Binding_ptr::end_const(&raw const (*this).bindings_);
        while !__Cr_op_eq_T_T_1f82b::<*mut Binding>(begin_2, end_2) {
            'next: {
                let binding = *begin_2.op_deref() as *const Binding;
                if !op_eq_i8_char_traits_i8_1((*binding).name, name) {
                    break 'next;
                }
                for reference in rt::values(
                    __Cr_vector_Identifier_ptr_0287e::begin_const(&raw const (*binding).references).__i_,
                    __Cr_vector_Identifier_ptr_0287e::end_const(&raw const (*binding).references).__i_,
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
            __wrap_iter::<*const *mut Binding>::__Cr_op_inc_9f5ff(&raw mut begin_2);
        }
        true
    }

    /// A name of the form `<prefix><n>` that occurs nowhere in the program.
    pub unsafe fn FreshName(
        ret: *mut basic_string<i8>,
        this: *const Self,
        prefix: basic_string_view<i8, char_traits_i8>,
    ) {
        let mut i: i32 = 0;
        loop {
            {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), prefix, rt::zeroed!(allocator<i8>));
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(ret, t_1.live(), {
                        to_string_i32(t_2.p(), i);
                        t_2.live()
                    });
                }
                let _candidate = rt::guard(ret);
                if container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::count_string(
                    &raw const (*this).all_names_.base,
                    ret,
                ) == 0
                {
                    core::mem::forget(_candidate);
                    return;
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

/// Renames a binding: all its declaration sites and references. `new_name`
/// is interned in `tree`. The analysis stays consistent (names are updated
/// in place) except for all_names()/FreshName(), which keep the old name.
pub unsafe fn RenameBinding(tree: *mut Tree, binding: *mut Binding, new_name: basic_string_view<i8, char_traits_i8>) {
    let interned = Tree::Intern(tree, new_name);
    container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::erase_string_view(
        &raw mut (*(*binding).scope).by_name.base.base,
        &raw const (*binding).name,
    );
    (*binding).name = interned;
    *container_internal_raw_hash_map_b3e01::<FlatHashMapPolicy_string_view_Binding_ptr>::op_index_string_view_75cc(
        &raw mut (*(*binding).scope).by_name.base,
        &raw const interned,
    ) = binding;
    for identifier in rt::values(
        __Cr_vector_Identifier_ptr_0287e::begin(&raw mut (*binding).declarations).__i_,
        __Cr_vector_Identifier_ptr_0287e::end(&raw mut (*binding).declarations).__i_,
    ) {
        (*identifier).name = interned;
    }
    for identifier in rt::values(
        __Cr_vector_Identifier_ptr_0287e::begin(&raw mut (*binding).references).__i_,
        __Cr_vector_Identifier_ptr_0287e::end(&raw mut (*binding).references).__i_,
    ) {
        (*identifier).name = interned;
    }
}

/// Renames every binding that is safe to rename to `<prefix><n>`. Returns
/// the number of renamed bindings. Used as a behavioural self-test of the
/// scope analysis: the renamed program must behave like the original.
pub unsafe fn RenameAllBindings(
    tree: *mut Tree,
    analysis: *mut ScopeAnalysis,
    prefix: basic_string_view<i8, char_traits_i8>,
    which: RenameScope,
) -> usize {
    let mut renamed: usize = 0;
    let mut counter: i32 = 0;
    let range_1 = ScopeAnalysis::bindings(analysis);
    for binding in
        rt::values(vector_Binding_ptr::begin_const(range_1).__i_, vector_Binding_ptr::end_const(range_1).__i_)
    {
        if !Binding::safe_to_rename(binding) {
            continue;
        }
        let is_function_like = (*binding).kind == binding_kind::kFunction
            || (*binding).kind == binding_kind::kClass
            || (*binding).kind == binding_kind::kFunctionName
            || (*binding).kind == binding_kind::kClassName
            || (*binding).names_function;
        if which == rename_scope::kVariables && is_function_like {
            continue;
        }
        rt::local!(candidate, basic_string<i8>);
        <basic_string<i8>>::ctor(candidate);
        let _candidate = rt::guard(candidate);
        loop {
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                    t_1.p(),
                    {
                        <basic_string<i8>>::ctor_string_view_0(t_2.p(), prefix, rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    {
                        to_string_i32(t_3.p(), counter);
                        t_3.live()
                    },
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(candidate, t_1.live());
            }
            counter = counter.wrapping_add(1);
            if container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::count_string(
                ScopeAnalysis::all_names(analysis)
                    as *const container_internal_raw_hash_set_60269<FlatHashSetPolicy_string_view>,
                candidate,
            ) == 0
            {
                break;
            }
        }
        RenameBinding(tree, binding, <basic_string<i8>>::to_string_view(candidate));
        renamed = renamed.wrapping_add(1);
    }
    renamed
}

impl ScopeAnalysis {
    /// Human-readable dump (used by `redline parse --scopes`).
    pub unsafe fn Dump(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::ctor(ret);
        let _out = rt::guard(ret);
        rt::local!(dump, __Cr_function_fn_acf67);
        __Cr_function_fn_acf67::__Cr_ctor_Lambda_void_Lambda_647_97dec(
            dump,
            ScopeAnalysis_Dump_Lambda { out: ret, dump },
        );
        let _dump = rt::guard(dump);
        if !(*this).root_.is_null() {
            __Cr_function_fn_acf67::__Cr_call_T_T_const_0e045(dump, (*this).root_, 0);
        }
        if !__Cr_vector_Identifier_ptr_0287e::empty(&raw const (*this).unresolved_) {
            let mut names = flat_hash_set_string_view_8258::absl_new_4ccbb();
            let _names = rt::guard(&raw mut names);
            <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"globals:".as_ptr());
            let mut begin_1 = __Cr_vector_Identifier_ptr_0287e::begin_const(&raw const (*this).unresolved_);
            let end_1 = __Cr_vector_Identifier_ptr_0287e::end_const(&raw const (*this).unresolved_);
            while !__Cr_op_eq_T_T_1f82b::<*mut Identifier>(begin_1, end_1) {
                let id = *begin_1.op_deref() as *const Identifier;
                if container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::insert_string_view(
                    &raw mut names.base,
                    (*id).name,
                )
                .second
                {
                    {
                        rt::temp!(t_1, basic_string<i8>);
                        StringPrintf(t_1.p(), c" %.*s".as_ptr(), rt::va!((*id).name.size() as i32, (*id).name.data()));
                        <basic_string<i8>>::op_add_assign_string_ref(ret, t_1.live());
                    }
                }
                __wrap_iter::<*const *mut Identifier>::__Cr_op_inc_9f5ff(&raw mut begin_1);
            }
            <basic_string<i8>>::op_add_assign(ret, b'\n' as i8);
        }
        core::mem::forget(_out);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeAnalysis_Dump_Lambda {
    pub out: *mut basic_string<i8>,
    pub dump: *mut __Cr_function_fn_acf67,
}

impl ScopeAnalysis_Dump_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, scope: *const Scope, indent: i32) {
        <basic_string<i8>>::append_usize_i8((*this).out, (indent as usize).wrapping_mul(2), b' ' as i8);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::op_add_assign_string_ref((*this).out, {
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
            });
        }
        let mut begin_1 = vector_Binding_ptr::begin_const(&raw const (*scope).bindings);
        let end_1 = vector_Binding_ptr::end_const(&raw const (*scope).bindings);
        while !__Cr_op_eq_T_T_1f82b::<*mut Binding>(begin_1, end_1) {
            let binding = *begin_1.op_deref() as *const Binding;
            <basic_string<i8>>::append_usize_i8(
                (*this).out,
                (indent as usize).wrapping_mul(2).wrapping_add(2),
                b' ' as i8,
            );
            {
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::op_add_assign_string_ref((*this).out, {
                    StringPrintf(
                        t_2.p(),
                        c"%s %.*s".as_ptr(),
                        rt::va!(
                            BindingKindName((*binding).kind),
                            (*binding).name.size() as i32,
                            (*binding).name.data()
                        ),
                    );
                    t_2.live()
                });
            }
            if !(*binding).identifier.is_null() {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    <basic_string<i8>>::op_add_assign_string_ref((*this).out, {
                        StringPrintf(t_3.p(), c" (n%u)".as_ptr(), rt::va!((*(*binding).identifier).base.base.id));
                        t_3.live()
                    });
                }
            }
            {
                rt::temp!(t_4, basic_string<i8>);
                <basic_string<i8>>::op_add_assign_string_ref((*this).out, {
                    StringPrintf(
                        t_4.p(),
                        c": %zu refs%s%s%s".as_ptr(),
                        rt::va!(
                            __Cr_vector_Identifier_ptr_0287e::size(&raw const (*binding).references),
                            if (*binding).assigned { c", assigned".as_ptr() } else { rt::EMPTY.as_ptr() },
                            if (*binding).names_function { c", names-function".as_ptr() } else { rt::EMPTY.as_ptr() },
                            if Binding::safe_to_rename(binding) { rt::EMPTY.as_ptr() } else { c", pinned".as_ptr() }
                        ),
                    );
                    t_4.live()
                });
            }
            if !__Cr_vector_Identifier_ptr_0287e::empty(&raw const (*binding).references) {
                <basic_string<i8>>::op_add_assign_i8_ptr((*this).out, c" [".as_ptr());
                let mut i: usize = 0;
                while i < __Cr_vector_Identifier_ptr_0287e::size(&raw const (*binding).references) && i < 8 {
                    if i > 0 {
                        <basic_string<i8>>::op_add_assign((*this).out, b' ' as i8);
                    }
                    {
                        rt::temp!(t_5, basic_string<i8>);
                        <basic_string<i8>>::op_add_assign_string_ref((*this).out, {
                            StringPrintf(
                                t_5.p(),
                                c"n%u".as_ptr(),
                                rt::va!(
                                    (**__Cr_vector_Identifier_ptr_0287e::op_index_const(
                                        &raw const (*binding).references,
                                        i
                                    ))
                                    .base
                                    .base
                                    .id
                                ),
                            );
                            t_5.live()
                        });
                    }
                    i += 1;
                }
                if __Cr_vector_Identifier_ptr_0287e::size(&raw const (*binding).references) > 8 {
                    <basic_string<i8>>::op_add_assign_i8_ptr((*this).out, c" ...".as_ptr());
                }
                <basic_string<i8>>::op_add_assign((*this).out, b']' as i8);
            }
            <basic_string<i8>>::op_add_assign((*this).out, b'\n' as i8);
            __wrap_iter::<*const *mut Binding>::__Cr_op_inc_9f5ff(&raw mut begin_1);
        }
        let mut begin_2 = __Cr_vector_Scope_ptr_89828::begin_const(&raw const (*scope).children);
        let end_2 = __Cr_vector_Scope_ptr_89828::end_const(&raw const (*scope).children);
        while !__Cr_op_eq_T_T_1f82b::<*mut Scope>(begin_2, end_2) {
            let child = *begin_2.op_deref() as *const Scope;
            __Cr_function_fn_acf67::__Cr_call_T_T_const_0e045((*this).dump, child, indent.wrapping_add(1));
            __wrap_iter::<*const *mut Scope>::__Cr_op_inc_9f5ff(&raw mut begin_2);
        }
    }
}

// Scope analysis: which identifiers are declarations, which are references,
// and which declaration every reference resolves to. This is the substrate
// for every mutation that moves, deletes or introduces code: "what is
// visible here?", "is this name free?", "who uses this variable?".
//
// The analysis is deliberately a static approximation of the spec:
// - `var` and function declarations hoist to the nearest function/script
//   scope, lexical declarations (`let`, `const`, `class`, `using`) bind in
//   the nearest block scope.
// - A function with non-simple parameters gets a separate var scope for
//   its body (as in the spec and in V8's parser); a body `var` that
//   redeclares a parameter is treated as the same binding.
// - A class declaration has one binding (the outer, mutable one); the
//   immutable inner name binding is only modelled for class expressions.
// - Sloppy-mode Annex B function hoisting out of blocks and `var`
//   redeclarations of catch parameters are not modelled; the bindings
//   involved are flagged (Binding::pinned) instead.
// - Direct `eval` and `with` make scopes dynamic; such scopes are flagged
//   and references inside them resolve as usual but must be treated with
//   suspicion by callers (see Scope::is_dynamic()).
// - References that resolve to nothing are globals (builtins, properties
//   of the global object or runtime errors).
// Results are valid until the tree is modified.

pub type ScopeKind = i32;
pub mod scope_kind {
    /// the whole program
    pub const kScript: i32 = 0;
    /// function/method/getter/setter/constructor (params + body)
    pub const kFunction: i32 = 1;
    /// arrow function (no own this/arguments)
    pub const kArrow: i32 = 2;
    /// body of a function with non-simple parameters: its
    /// `var`s live in a scope of their own that parameter
    /// default expressions cannot see
    pub const kFunctionBody: i32 = 3;
    /// { } block, switch body, for-head lexical scope
    pub const kBlock: i32 = 4;
    /// catch (param) binding scope
    pub const kCatch: i32 = 5;
    /// class name binding visible inside the class body
    pub const kClass: i32 = 6;
    /// class static { } block (a var scope)
    pub const kStaticBlock: i32 = 7;
    /// class field initializer (a function-like scope)
    pub const kFieldInit: i32 = 8;
    /// with (o) { } body: dynamic
    pub const kWith: i32 = 9;
}

pub type BindingKind = i32;
pub mod binding_kind {
    pub const kVar: i32 = 0;
    pub const kLet: i32 = 1;
    pub const kConst: i32 = 2;
    pub const kUsing: i32 = 3;
    pub const kAwaitUsing: i32 = 4;
    /// function declaration
    pub const kFunction: i32 = 5;
    /// class declaration
    pub const kClass: i32 = 6;
    /// formal parameter (including rest and pattern parts)
    pub const kParameter: i32 = 7;
    pub const kCatchParameter: i32 = 8;
    /// the name of a named function expression (inner binding)
    pub const kFunctionName: i32 = 9;
    /// the inner binding of a (named) class
    pub const kClassName: i32 = 10;
    /// `arguments` in non-arrow functions
    pub const kImplicit: i32 = 11;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Binding {
    pub name: basic_string_view<i8, char_traits_i8>,
    pub kind: BindingKind,
    pub scope: *mut Scope,
    /// The Identifier node that declares the binding (nullptr for kImplicit).
    pub identifier: *mut Identifier,
    /// The declaring statement/parameter/function node (nullptr for kImplicit).
    pub declaration: *mut Node,
    /// Every declaring identifier (`var x; var x;` has two), first one is
    /// `identifier`.
    pub declarations: __Cr_vector_Identifier_ptr_0287e,
    /// All reference sites, in source order (reads, writes, updates).
    pub references: __Cr_vector_Identifier_ptr_0287e,
    /// True if some reference assigns to the binding.
    pub assigned: bool,
    /// True if some reference sits in a dynamic scope (`with` body, scope
    /// with direct eval), where it may not actually refer to this binding.
    pub has_dynamic_reference: bool,
    /// True if the binding takes part in a sloppy-mode Annex B interaction the
    /// analysis does not model precisely: a `var` redeclaring a catch
    /// parameter inside its catch block (the initializer assigns the
    /// parameter), or a block-level function declaration that is hoisted to
    /// the function scope unless a lexical binding of the same name is in the
    /// way. Renaming such bindings may change the program.
    pub pinned: bool,
    /// True if the binding's name is observable as the `name` of a function
    /// or class: `let f = function() {}`, `const C = class {}`,
    /// `x = () => {}`, `{f = function() {}} = o`.
    pub names_function: bool,
}

impl Binding {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            name: basic_string_view::<i8, char_traits_i8>::new(),
            kind: binding_kind::kVar,
            scope: std::ptr::null_mut::<Scope>(),
            identifier: std::ptr::null_mut::<Identifier>(),
            declaration: std::ptr::null_mut::<Node>(),
            declarations: __Cr_vector_Identifier_ptr_0287e::new(),
            references: __Cr_vector_Identifier_ptr_0287e::new(),
            assigned: false,
            has_dynamic_reference: false,
            pinned: false,
            names_function: false,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_Identifier_ptr_0287e::__Cr_dtor_6810b(&raw mut (*this).references);
        __Cr_vector_Identifier_ptr_0287e::__Cr_dtor_6810b(&raw mut (*this).declarations);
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
    /// The node that introduced the scope (Program, function, block, ...).
    pub node: *mut Node,
    pub children: __Cr_vector_Scope_ptr_89828,
    /// Bindings in declaration order.
    pub bindings: vector_Binding_ptr,
    /// Name lookup; for duplicate `var`s the first declaration wins. A flat
    /// table: one allocation per scope with bindings instead of one per name.
    pub by_name: flat_hash_map_string_view_c067,
    pub strict: bool,
    pub is_async: bool,
    pub is_generator: bool,
    /// A direct `eval(...)` call occurs in this scope (not in nested
    /// functions): any name may be introduced or read dynamically.
    pub has_direct_eval: bool,
    /// This scope or a nested one has direct eval or is a `with` scope, so
    /// bindings declared here may be accessed by name from such code.
    pub dynamic_inside: bool,
    /// Source range of the scope's node.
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
            children: __Cr_vector_Scope_ptr_89828::new(),
            bindings: vector_Binding_ptr::new(),
            by_name: flat_hash_map_string_view_c067::absl_new_62f29(),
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
        flat_hash_map_string_view_c067::absl_dtor_7492d(&raw mut (*this).by_name);
        vector_Binding_ptr::__Cr_dtor_6810b(&raw mut (*this).bindings);
        __Cr_vector_Scope_ptr_89828::__Cr_dtor_6810b(&raw mut (*this).children);
    }

    /// True for scopes that can declare `var`s: script, function (or its
    /// separate body scope), static block, field initializer.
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
    /// Object storage: a deque keeps addresses stable without one heap
    /// allocation per object. scopes_/bindings_ list the same objects in
    /// creation order.
    pub scope_storage_: __Cr_deque_04573<Scope>,
    pub binding_storage_: __Cr_deque_04573<Binding>,
    pub scopes_: __Cr_vector_Scope_ptr_89828,
    pub bindings_: vector_Binding_ptr,
    /// by Node::id
    pub scope_of_: __Cr_vector_Scope_ptr_89828,
    /// by Node::id
    pub binding_of_: vector_Binding_ptr,
    /// by Node::id, IdFlag bits
    pub id_flags_: vector_JsType,
    pub unresolved_: __Cr_vector_Identifier_ptr_0287e,
    pub all_names_: flat_hash_set_string_view_8258,
}

impl ScopeAnalysis {
    #[inline]
    pub unsafe fn root(this: *const Self) -> *mut Scope { (*this).root_ }

    /// All scopes / bindings in creation order (pre-order of the tree).
    #[inline]
    pub unsafe fn scopes(this: *const Self) -> *const __Cr_vector_Scope_ptr_89828 { &raw const (*this).scopes_ }

    #[inline]
    pub unsafe fn bindings(this: *const Self) -> *const vector_Binding_ptr { &raw const (*this).bindings_ }

    /// Reference identifiers that resolve to no binding (globals/builtins).
    #[inline]
    pub unsafe fn unresolved(this: *const Self) -> *const __Cr_vector_Identifier_ptr_0287e {
        &raw const (*this).unresolved_
    }

    /// Every identifier name in the program (declarations, references,
    /// property names, labels).
    #[inline]
    pub unsafe fn all_names(this: *const Self) -> *const flat_hash_set_string_view_8258 {
        &raw const (*this).all_names_
    }
}

/// Per-node facts are kept in vectors indexed by Node::id: ids are dense
/// (0 .. Tree::id_limit() at analysis time), so this replaces a hash lookup
/// and a heap node per entry by an array access. Nodes created after the
/// analysis have ids beyond the vectors and are simply unknown.
pub type ScopeAnalysis_IdFlag = u8;
pub mod scope_analysis_id_flag {
    pub const kIsReference: u8 = 1;
    pub const kIsDeclaration: u8 = 2;
}

pub type RenameScope = i32;
pub mod rename_scope {
    /// everything whose name is not observable through
    /// Function.prototype.name: no function/class names, no
    /// variables initialized with anonymous functions/classes
    pub const kVariables: i32 = 0;
    pub const kAll: i32 = 1;
}
