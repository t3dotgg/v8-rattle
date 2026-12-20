// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/scopes.cc, src/ast/scopes.h

use crate::include::v8_maybe::{Dtor, NewWithZone};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{
    MapConstIteratorSourceTextModuleDescriptorEntry_2, MapPairZoneAllocator, MultimapSourceTextModuleDescriptorEntry,
    ne_tree_const_iterator,
};
use crate::lib::memory::{UniquePtrArray_2, allocator};
use crate::lib::optional::optional;
use crate::lib::tree::TreeNodeSourceTextModuleDescriptorEntry_2;
use crate::lib::unordered_map::{UnorderedMapScopeInfoHandle, eq};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::ast::ast_value_factory;
use crate::src::ast::ast::{
    Assignment, AstNode, AstNodeFactory, BindingMode, Declaration, Expression, FunctionLiteral,
    NestedVariableDeclaration, SloppyBlockFunctionStatement, Statement, UnresolvedNext, VariableDeclaration,
    VariableProxy,
};
use crate::src::ast::ast_value_factory::{AstRawString, AstValueFactory};
use crate::src::ast::modules::{AstRawStringComparer, SourceTextModuleDescriptor, SourceTextModuleDescriptorEntry};
use crate::src::ast::variables::{ForceHoleInitializationFlag, HoleCheckState, Variable};
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_11, BIT_FIELD_SHIFT_12,
    BIT_FIELD_SHIFT_13, BIT_FIELD_SHIFT_14, BIT_FIELD_SHIFT_15, BIT_FIELD_SHIFT_16, BIT_FIELD_SHIFT_17,
    BIT_FIELD_SHIFT_18, BIT_FIELD_SHIFT_19, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_20, BIT_FIELD_SHIFT_21,
    BIT_FIELD_SHIFT_22, BIT_FIELD_SHIFT_23, BIT_FIELD_SHIFT_24, BIT_FIELD_SHIFT_25, BIT_FIELD_SHIFT_26,
    BIT_FIELD_SHIFT_27, BIT_FIELD_SHIFT_28, BIT_FIELD_SHIFT_29, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_30,
    BIT_FIELD_SHIFT_31, BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_5, BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_7, BIT_FIELD_SHIFT_8,
    BIT_FIELD_SHIFT_9, BitField,
};
use crate::src::base::hashmap::{PointerTemplateHashMapImpl, TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy};
use crate::src::base::hashmap_entry::TemplateHashMapEntry;
use crate::src::base::logging::{check, check_eq, check_eq_4, check_implies, v8_fatal};
use crate::src::base::platform::platform::OS;
use crate::src::base::pointer_with_payload::PointerWithPayload;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator, UnresolvedList};
use crate::src::codegen::compiler::AllocateScopeInfos;
use crate::src::common::assert_scope::AllowHandleDereference;
use crate::src::common::globals::{
    ACQUIRE_LOAD, CreateArgumentsType, HeapObjectReferenceType, InitializationFlag, IsStaticFlag, LANGUAGE_MODE_SIZE,
    LanguageMode, LookupHoistingMode, MaybeAssignedFlag, NO_SOURCE_POSITION, REPLMode, ScopeType, VariableKind,
    VariableLocation, VariableMode, is_lexical_variable_mode, is_private_method_or_accessor_variable_mode, is_sloppy,
    is_strict,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::base::logging::{cmp_eq_impl_scope_lookup_mode, cmp_eq_impl_scope_type};
use crate::src::execution::isolate::{Isolate, StackTraceFailureMessage, StackTraceMode};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, handle, handle_local_isolate};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory_base;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase, RootsTable};
use crate::src::heap::local_factory::LocalFactory;
use crate::src::init::v8::V8;
use crate::src::objects::casting::{CastTraitsImpl, cast, is};
use crate::src::objects::contexts::ContextField;
use crate::src::objects::fixed_array::{TaggedArrayBase, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::{
    FunctionKind, binds_super, is_accessor_function, is_arrow_function, is_class_constructor,
    is_class_initializer_function, is_concise_method, is_default_constructor, is_derived_constructor,
};
use crate::src::objects::heap_object::{HeapObject, is_string, is_string_heap_object};
use crate::src::objects::objects::{CastTraitsSharedFunctionInfo, Object};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::scope_info::{ScopeInfo, VariableLookupResult};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{SharedStringAccessGuardIfNeeded, String};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{MaybeObject, Union};
use crate::src::parsing::parse_info::ParseInfo;
use crate::src::parsing::parser::{DeserializeScopeChain, Parser};
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler;
use crate::src::parsing::preparse_data::{ConsumedPreparseData, PreparseDataBuilder};
use crate::src::parsing::token::TokenValue;
use crate::src::sandbox::check::sbxcheck;
use crate::src::zone::zone::{
    ConstructWithIsolate, ConstructWithZone, ConstructWithZoneAndScopeType, Zone, ZoneAllocationPolicy,
};
use crate::src::zone::zone_list::ZoneList;
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::Platform;
#[cfg(feature = "dchecks")]
use crate::{
    src::common::globals::is_declared_variable_mode, src::common::globals::is_dynamic_variable_mode,
    src::common::globals::is_immutable_lexical_or_private_variable_mode, src::objects::function_kind::is_module,
};

/// A hash map to support fast variable declaration and lookup.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableMap {
    pub base: PointerTemplateHashMapImpl<ZoneAllocationPolicy>,
}

impl VariableMap {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        <PointerTemplateHashMapImpl<ZoneAllocationPolicy>>::assign_move(
            &raw mut (*this).base,
            other as *mut PointerTemplateHashMapImpl<ZoneAllocationPolicy>,
        );
        this
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone {
        TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::allocator(&raw const (*this).base.base).zone()
    }
}

// Global invariants after AST construction: Each reference (i.e. identifier)
// to a JavaScript variable (including global properties) is represented by a
// VariableProxy node. Immediately after AST construction and before variable
// allocation, most VariableProxy nodes are "unresolved", i.e. not bound to a
// corresponding variable (though some are bound during parse time). Variable
// allocation binds each unresolved VariableProxy to one Variable and assigns
// a location. Note that many VariableProxy nodes may refer to the same Java-
// Script variable.

/// JS environments are represented in the parser using Scope, DeclarationScope
/// and ModuleScope. DeclarationScope is used for any scope that hosts 'var'
/// declarations. This includes script, module, eval, varblock, and function
/// scope. ModuleScope further specializes DeclarationScope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scope {
    /// Scope tree.
    /// the immediately enclosing outer scope, or nullptr
    pub outer_scope: *mut Scope,
    /// an inner scope of this scope
    pub inner_scope: *mut Scope,
    /// a sibling inner scope of the outer scope of this scope.
    pub sibling: *mut Scope,
    /// The variables declared in this scope:
    ///
    /// All user-declared variables (incl. parameters).  For script scopes
    /// variables may be implicitly 'declared' by being used (possibly in
    /// an inner scope) with no intervening with statements or eval calls.
    pub variables: VariableMap,
    /// In case of non-scopeinfo-backed scopes, this contains the variables of the
    /// map above in order of addition.
    pub locals: ThreadedListBase<Variable>,
    /// Unresolved variables referred to from this scope. The proxies themselves
    /// form a linked list of all unresolved proxies.
    pub unresolved_list: UnresolvedList,
    /// Declarations.
    pub decls: ThreadedListBase<Declaration>,
    /// Serialized scope info support.
    pub scope_info: Handle<ScopeInfo>,
    /// Source positions.
    pub start_position: i32,
    pub end_position: i32,
    /// Computed via allocate_variables.
    pub num_stack_slots: i32,
    pub num_heap_slots: i32,
    /// The scope type.
    pub scope_type: ScopeType,
    pub flags: u32,
}
// Scope-specific information computed during parsing.
//
// The language mode of this scope.
const _: () = assert!(LANGUAGE_MODE_SIZE == 2);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeSnapshot {
    pub outer_scope: *mut Scope,
    pub declaration_scope: *mut Scope,
    pub top_inner_scope: *mut Scope,
    pub top_unresolved: ThreadedListBaseIterator<VariableProxy, UnresolvedNext>,
    pub top_local: ThreadedListBaseIterator<Variable>,
    /// While the scope is active, the scope caches the flag values for
    /// outer_scope / declaration_scope they can be used to know what happened
    /// while parsing the arrow head. If this turns out to be an arrow head, new
    /// values on the respective scopes will be cleared and moved to the inner
    /// scope. Otherwise the cached flags will be merged with the flags from the
    /// arrow head.
    pub calls_eval: bool,
    pub declaration_scope_calls_eval: bool,
    pub sloppy_eval_can_extend_vars: bool,
}

impl ScopeSnapshot {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        // Restore eval flags from before the scope was active.
        if (*this).sloppy_eval_can_extend_vars {
            Scope::set_is_dynamic_scope((*this).declaration_scope, true);
            Scope::set_sloppy_eval_can_extend_vars((*this).declaration_scope, true);
        }
        if (*this).declaration_scope_calls_eval {
            Scope::set_calls_eval((*this).declaration_scope, true);
        }
        if (*this).calls_eval {
            Scope::set_calls_eval((*this).outer_scope, true);
        }
    }
}

impl rt::Destroy for ScopeSnapshot {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopeSnapshot) { ScopeSnapshot::destroy(this) }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DeserializationMode {
    IncludingVariables,
    ScopesOnly,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScopeIteration {
    /// Continue the iteration on the same level, do not recurse/descent into
    /// inner scopes.
    Continue,
    /// Recurse/descend into inner scopes.
    Descend,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScopeLookupMode {
    ParsedScope,
    DeserializedScope,
}

impl Scope {
    #[inline]
    pub unsafe fn from_scope_info(this: *const Self) -> bool { !(*this).scope_info.base.is_null() }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { VariableMap::zone(&raw const (*this).variables) }

    #[inline]
    pub unsafe fn set_must_use_preparse_data(this: *mut Self) {
        if Self::must_use_preparsed_scope_data(this) {
            return;
        }
        Self::set_must_use_preparsed_scope_data(this, true);
        if !(*this).outer_scope.is_null() {
            Self::set_must_use_preparse_data((*this).outer_scope);
        }
    }

    #[inline]
    pub unsafe fn must_use_preparsed_scope_data(this: *const Self) -> bool {
        <BitField<bool, 10, 1>>::decode::<{ <BitField<bool, 10, 1>>::MASK_BOOL }>((*this).flags)
    }

    // ---------------------------------------------------------------------------
    // Declarations

    /// Lookup a variable in this scope. Returns the variable or nullptr if not
    /// found.
    #[inline]
    // DCHECK(scope_info.is_null());
    pub unsafe fn lookup_local(this: *mut Self, name: *const AstRawString) -> *mut Variable {
        VariableMap::lookup(&raw mut (*this).variables, name)
    }

    /// Declarations list.
    #[inline]
    pub unsafe fn declarations(this: *mut Self) -> *mut ThreadedListBase<Declaration> { &raw mut (*this).decls }

    #[inline]
    pub unsafe fn locals(this: *mut Self) -> *mut ThreadedListBase<Variable> { &raw mut (*this).locals }

    /// Create a new unresolved variable.
    #[inline]
    pub unsafe fn new_unresolved(
        this: *mut Self,
        factory: *mut AstNodeFactory,
        name: *const AstRawString,
        start_pos: i32,
        kind: VariableKind,
    ) -> *mut VariableProxy {
        // DCHECK_IMPLIES(already_resolved, reparsing_for_class_initializer);
        rt::dcheck!(AstNodeFactory::zone(factory) == Self::zone(this));
        let proxy = AstNodeFactory::new_variable_proxy_ast_raw_string(factory, name, kind, start_pos);
        Self::add_unresolved(this, proxy);
        proxy
    }

    #[inline]
    pub unsafe fn record_inner_scope_eval_call(this: *mut Self) {
        Self::set_inner_scope_calls_eval(this, true);
        let mut scope = Self::outer_scope(this);
        while !scope.is_null() {
            if Self::inner_scope_calls_eval(scope) {
                return;
            }
            Self::set_inner_scope_calls_eval(scope, true);
            scope = Self::outer_scope(scope);
        }
    }

    /// Set the language mode flag (unless disabled by a global flag).
    #[inline]
    pub unsafe fn set_language_mode(this: *mut Self, language_mode: LanguageMode) {
        rt::dcheck!(!Self::is_module_scope(this) || is_strict(language_mode));
        Self::set_language_mode_2(this, language_mode);
    }

    /// Inform the scope that the scope may execute declarations nonlinearly.
    /// Currently, the only nonlinear scope is a switch statement. The name is
    /// more general in case something else comes up with similar control flow,
    /// for example the ability to break out of something which does not have
    /// its own lexical scope.
    /// The bit does not need to be stored on the ScopeInfo because none of
    /// the three compilers will perform hole check elimination on a variable
    /// located in VariableLocation::CONTEXT. So, direct eval and closures
    /// will not expose holes.
    #[inline]
    pub unsafe fn set_nonlinear(this: *mut Self) { Self::set_scope_nonlinear(this, true); }

    /// Position in the source where this scope begins and ends.
    ///
    /// * For the scope of a with statement
    ///     with (obj) stmt
    ///   start position: start position of first token of 'stmt'
    ///   end position: end position of last token of 'stmt'
    /// * For the scope of a block
    ///     { stmts }
    ///   start position: start position of '{'
    ///   end position: end position of '}'
    /// * For the scope of a function literal or decalaration
    ///     function fun(a,b) { stmts }
    ///   start position: start position of '('
    ///   end position: end position of '}'
    /// * For the scope of a catch block
    ///     try { stms } catch(e) { stmts }
    ///   start position: start position of '('
    ///   end position: end position of ')'
    /// * For the scope of a for-statement
    ///     for (let x ...) stmt
    ///   start position: start position of '('
    ///   end position: end position of last token of 'stmt'
    /// * For the scope of a switch statement
    ///     switch (tag) { cases }
    ///   start position: start position of '{'
    ///   end position: end position of '}'
    /// * For the scope of a class literal or declaration
    ///     class A extends B { body }
    ///   start position: start position of 'class'
    ///   end position: end position of '}'
    /// * For the scope of a class member initializer functions:
    ///     class A extends B { body }
    ///   start position: start position of '{'
    ///   end position: end position of '}'
    #[inline]
    pub unsafe fn start_position(this: *const Self) -> i32 { (*this).start_position }

    #[inline]
    pub unsafe fn set_start_position(this: *mut Self, statement_pos: i32) { (*this).start_position = statement_pos; }

    #[inline]
    pub unsafe fn end_position(this: *const Self) -> i32 { (*this).end_position }

    #[inline]
    pub unsafe fn set_end_position(this: *mut Self, statement_pos: i32) { (*this).end_position = statement_pos; }

    /// Scopes created for desugaring are hidden. I.e. not visible to the debugger.
    #[inline]
    pub unsafe fn is_hidden(this: *const Self) -> bool {
        <BitField<bool, 4, 1>>::decode::<{ <BitField<bool, 4, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn set_is_hidden(this: *mut Self) {
        (*this).flags = <BitField<bool, 4, 1>>::update::<{ <BitField<bool, 4, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_4 }, 0>(
            (*this).flags,
            true,
        );
    }

    #[inline]
    pub unsafe fn has_forced_context_allocation_for_parameters(this: *const Self) -> bool {
        <BitField<bool, 7, 1>>::decode::<{ <BitField<bool, 7, 1>>::MASK_BOOL }>((*this).flags)
    }

    // ---------------------------------------------------------------------------
    // Predicates.

    /// Specific scope types.
    #[inline]
    pub unsafe fn is_eval_scope(this: *const Self) -> bool { matches!((*this).scope_type, ScopeType::EVAL_SCOPE) }

    #[inline]
    pub unsafe fn is_function_scope(this: *const Self) -> bool {
        matches!((*this).scope_type, ScopeType::FUNCTION_SCOPE)
    }

    #[inline]
    pub unsafe fn is_module_scope(this: *const Self) -> bool { matches!((*this).scope_type, ScopeType::MODULE_SCOPE) }

    #[inline]
    pub unsafe fn is_script_scope(this: *const Self) -> bool {
        matches!((*this).scope_type, ScopeType::SCRIPT_SCOPE | ScopeType::REPL_MODE_SCOPE)
    }

    #[inline]
    pub unsafe fn is_catch_scope(this: *const Self) -> bool { matches!((*this).scope_type, ScopeType::CATCH_SCOPE) }

    #[inline]
    pub unsafe fn is_block_scope(this: *const Self) -> bool {
        matches!((*this).scope_type, ScopeType::BLOCK_SCOPE | ScopeType::CLASS_SCOPE)
    }

    #[inline]
    pub unsafe fn is_with_scope(this: *const Self) -> bool { matches!((*this).scope_type, ScopeType::WITH_SCOPE) }

    #[inline]
    pub unsafe fn is_declaration_scope(this: *const Self) -> bool {
        <BitField<bool, 8, 1>>::decode::<{ <BitField<bool, 8, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn is_closure_scope(this: *const Self) -> bool {
        Self::is_declaration_scope(this) && !Self::is_block_scope(this)
    }

    #[inline]
    pub unsafe fn is_class_scope(this: *const Self) -> bool { matches!((*this).scope_type, ScopeType::CLASS_SCOPE) }

    #[inline]
    pub unsafe fn is_home_object_scope(this: *const Self) -> bool {
        Self::is_class_scope(this) || (Self::is_block_scope(this) && Self::is_block_scope_for_object_literal(this))
    }

    #[inline]
    pub unsafe fn is_block_scope_for_object_literal(this: *const Self) -> bool {
        Self::is_block_scope(this)
            && <BitField<bool, 12, 1>>::decode::<{ <BitField<bool, 12, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn set_is_block_scope_for_object_literal(this: *mut Self) {
        rt::dcheck!(Self::is_block_scope(this));
        (*this).flags = <BitField<bool, 12, 1>>::update::<
            { <BitField<bool, 12, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_12 },
            0,
        >((*this).flags, true);
    }

    #[inline]
    pub unsafe fn inner_scope_calls_eval(this: *const Self) -> bool {
        <BitField<bool, 6, 1>>::decode::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn private_name_lookup_skips_outer_class(this: *const Self) -> bool {
        <BitField<bool, 9, 1>>::decode::<{ <BitField<bool, 9, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn has_using_declaration(this: *const Self) -> bool {
        <BitField<bool, 13, 1>>::decode::<{ <BitField<bool, 13, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn has_await_using_declaration(this: *const Self) -> bool {
        <BitField<bool, 14, 1>>::decode::<{ <BitField<bool, 14, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn has_context_cells(this: *const Self) -> bool {
        <BitField<bool, 15, 1>>::decode::<{ <BitField<bool, 15, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn is_wrapped_function(this: *const Self) -> bool {
        Self::is_function_scope(this)
            && <BitField<bool, 12, 1>>::decode::<{ <BitField<bool, 12, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn set_is_wrapped_function(this: *mut Self) {
        rt::dcheck!(Self::is_function_scope(this));
        (*this).flags = <BitField<bool, 12, 1>>::update::<
            { <BitField<bool, 12, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_12 },
            0,
        >((*this).flags, true);
    }

    #[inline]
    pub unsafe fn is_hoisted_in_context(this: *const Self) -> bool {
        <BitField<bool, 16, 1>>::decode::<{ <BitField<bool, 16, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn set_is_hoisted_in_context(this: *mut Self, value: bool) {
        (*this).flags = <BitField<bool, 16, 1>>::update::<
            { <BitField<bool, 16, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_16 },
            0,
        >((*this).flags, value);
    }

    /// Does this scope have the potential to execute declarations non-linearly?
    #[inline]
    pub unsafe fn is_nonlinear(this: *const Self) -> bool {
        <BitField<bool, 3, 1>>::decode::<{ <BitField<bool, 3, 1>>::MASK_BOOL }>((*this).flags)
    }

    /// Returns if we need to force a context because the current scope is stricter
    /// than the outerscope. We need this to properly track the language mode using
    /// the context. This is required in ICs where we lookup the language mode
    /// from the context.
    #[inline]
    pub unsafe fn force_context_for_language_mode(this: *const Self) -> bool {
        // For function scopes we need not force a context since the language mode
        // can be obtained from the closure. Script scopes always have a context.
        if matches!((*this).scope_type, ScopeType::FUNCTION_SCOPE) || Self::is_script_scope(this) {
            return false;
        }
        rt::dcheck!(!(*this).outer_scope.is_null());
        Self::language_mode(this) as u8 > Self::language_mode((*this).outer_scope) as u8
    }

    /// Whether this needs to be represented by a runtime context.
    #[inline]
    pub unsafe fn needs_context(this: *const Self) -> bool {
        // Catch scopes always have heap slots.
        rt::dcheck!(!Self::is_catch_scope(this) || Self::num_heap_slots(this) > 0);
        rt::dcheck!(!Self::is_with_scope(this) || Self::num_heap_slots(this) > 0);
        rt::dcheck!(!Self::force_context_for_language_mode(this) || Self::num_heap_slots(this) > 0);
        Self::num_heap_slots(this) > 0
    }

    // ---------------------------------------------------------------------------
    // Accessors.

    /// The type of this scope.
    #[inline]
    pub unsafe fn scope_type(this: *const Self) -> ScopeType { (*this).scope_type }

    /// The language mode of this scope.
    #[inline]
    pub unsafe fn language_mode(this: *const Self) -> LanguageMode {
        if <BitField<bool, 0, 1>>::decode::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>((*this).flags) {
            LanguageMode::Strict
        } else {
            LanguageMode::Sloppy
        }
    }

    /// inner_scope() and sibling() together implement the inner scope list of a
    /// scope. Inner scope points to the an inner scope of the function, and
    /// "sibling" points to a next inner scope of the outer scope of this scope.
    #[inline]
    pub unsafe fn inner_scope(this: *const Self) -> *mut Self { (*this).inner_scope }

    #[inline]
    pub unsafe fn sibling(this: *const Self) -> *mut Self { (*this).sibling }

    /// The scope immediately surrounding this scope, or nullptr.
    #[inline]
    pub unsafe fn outer_scope(this: *const Self) -> *mut Self { (*this).outer_scope }

    // ---------------------------------------------------------------------------
    // Variable allocation.

    /// Result of variable allocation.
    #[inline]
    pub unsafe fn num_stack_slots(this: *const Self) -> i32 { (*this).num_stack_slots }

    #[inline]
    pub unsafe fn num_heap_slots(this: *const Self) -> i32 { (*this).num_heap_slots }

    #[inline]
    pub unsafe fn has_context_extension_slot(this: *const Self) -> bool {
        match (*this).scope_type {
            // DebugEvaluateContext as well
            ScopeType::MODULE_SCOPE | ScopeType::WITH_SCOPE => true,
            // DCHECK_IMPLIES(sloppy_eval_can_extend_vars(), scope_type == FUNCTION_SCOPE || scope_type == EVAL_SCOPE ||
            //     scope_type == BLOCK_SCOPE);
            // DCHECK_IMPLIES(sloppy_eval_can_extend_vars(), is_declaration_scope());
            _ => Self::sloppy_eval_can_extend_vars(this),
        }
    }

    #[inline]
    pub unsafe fn context_header_length(this: *const Self) -> i32 {
        (if Self::has_context_extension_slot(this) {
            ContextField::MIN_CONTEXT_EXTENDED_SLOTS
        } else {
            ContextField::MIN_CONTEXT_SLOTS
        }) as i32
    }

    /// Analyze() must have been called once to create the ScopeInfo.
    #[inline]
    // DCHECK(!scope_info.is_null());
    pub unsafe fn scope_info(this: *const Self) -> Handle<ScopeInfo> { (*this).scope_info }

    #[inline]
    pub unsafe fn num_var(this: *const Self) -> i32 {
        TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::occupancy(&raw const (*this).variables.base.base)
            as i32
    }

    #[inline]
    pub unsafe fn unresolved_list(this: *mut Self) -> *mut UnresolvedList { &raw mut (*this).unresolved_list }

    #[inline]
    pub unsafe fn set_is_dynamic_scope(this: *mut Self, value: bool) {
        (*this).flags = <BitField<bool, 5, 1>>::update::<{ <BitField<bool, 5, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_5 }, 0>(
            (*this).flags,
            value,
        );
    }

    #[inline]
    pub unsafe fn is_dynamic_scope(this: *const Self) -> bool {
        <BitField<bool, 5, 1>>::decode::<{ <BitField<bool, 5, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn sloppy_eval_can_extend_vars(this: *const Self) -> bool {
        <BitField<bool, 2, 1>>::decode::<{ <BitField<bool, 2, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn is_repl_mode_scope(this: *const Self) -> bool {
        matches!((*this).scope_type, ScopeType::REPL_MODE_SCOPE)
    }

    #[inline]
    // DCHECK(is_home_object_scope());
    pub unsafe fn needs_home_object(this: *const Self) -> bool {
        <BitField<bool, 11, 1>>::decode::<{ <BitField<bool, 11, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn set_needs_home_object(this: *mut Self) {
        rt::dcheck!(Self::is_home_object_scope(this) || Self::from_scope_info(this) || Self::is_script_scope(this));
        (*this).flags = <BitField<bool, 11, 1>>::update::<
            { <BitField<bool, 11, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_11 },
            0,
        >((*this).flags, true);
    }

    #[inline]
    pub unsafe fn remove_inner_scope(this: *mut Self, inner_scope: *mut Self) -> bool {
        rt::dcheck!(!inner_scope.is_null());
        if inner_scope == (*this).inner_scope {
            (*this).inner_scope = (*(*this).inner_scope).sibling;
            return true;
        }
        let mut scope = (*this).inner_scope;
        while !scope.is_null() {
            if (*scope).sibling == inner_scope {
                (*scope).sibling = (*(*scope).sibling).sibling;
                return true;
            }
            scope = (*scope).sibling;
        }
        false
    }

    #[inline]
    pub unsafe fn lookup_in_scope_or_scope_info(
        this: *mut Self,
        name: *const AstRawString,
        cache: *mut Self,
    ) -> *mut Variable {
        let var = VariableMap::lookup(&raw mut (*this).variables, name);
        if !var.is_null() || (*this).scope_info.base.is_null() {
            return var;
        }
        Self::lookup_in_scope_info(this, name, cache)
    }

    #[inline]
    pub unsafe fn lookup_for_testing(this: *mut Self, name: *const AstRawString) -> *mut Variable {
        let mut scope = this;
        while !scope.is_null() {
            let var = Self::lookup_in_scope_or_scope_info(scope, name, scope);
            if !var.is_null() {
                return var;
            }
            scope = Self::outer_scope(scope);
        }
        ptr::null_mut()
    }

    #[inline]
    pub unsafe fn remove_dynamic(this: *mut Self) {
        rt::dcheck!(matches!((*this).scope_type, ScopeType::EVAL_SCOPE));
        VariableMap::remove_dynamic(&raw mut (*this).variables);
    }

    #[inline]
    pub unsafe fn set_scope_type(this: *mut Self, type_: ScopeType) {
        // The only case when a scope type is allowed to change is
        // SCRIPT_SCOPE->REPL_MODE_SCOPE update.
        rt::dcheck!(matches!((*this).scope_type, ScopeType::SCRIPT_SCOPE));
        rt::dcheck!(matches!(type_, ScopeType::REPL_MODE_SCOPE));
        (*this).scope_type = type_;
    }

    #[inline]
    pub unsafe fn set_language_mode_2(this: *mut Self, language_mode: LanguageMode) {
        (*this).flags = <BitField<bool, 0, 1>>::update::<{ <BitField<bool, 0, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0>(
            (*this).flags,
            is_strict(language_mode),
        );
    }

    #[inline]
    pub unsafe fn calls_eval(this: *const Self) -> bool {
        <BitField<bool, 1, 1>>::decode::<{ <BitField<bool, 1, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn set_calls_eval(this: *mut Self, value: bool) {
        (*this).flags = <BitField<bool, 1, 1>>::update::<{ <BitField<bool, 1, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_1 }, 0>(
            (*this).flags,
            value,
        );
    }

    #[inline]
    pub unsafe fn set_sloppy_eval_can_extend_vars(this: *mut Self, value: bool) {
        (*this).flags = <BitField<bool, 2, 1>>::update::<{ <BitField<bool, 2, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_2 }, 0>(
            (*this).flags,
            value,
        );
    }

    #[inline]
    pub unsafe fn set_inner_scope_calls_eval(this: *mut Self, value: bool) {
        (*this).flags = <BitField<bool, 6, 1>>::update::<{ <BitField<bool, 6, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_6 }, 0>(
            (*this).flags,
            value,
        );
    }

    #[inline]
    pub unsafe fn set_is_declaration_scope(this: *mut Self, value: bool) {
        (*this).flags = <BitField<bool, 8, 1>>::update::<{ <BitField<bool, 8, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_8 }, 0>(
            (*this).flags,
            value,
        );
    }

    #[inline]
    pub unsafe fn set_private_name_lookup_skips_outer_class(this: *mut Self, value: bool) {
        (*this).flags = <BitField<bool, 9, 1>>::update::<{ <BitField<bool, 9, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_9 }, 0>(
            (*this).flags,
            value,
        );
    }

    #[inline]
    pub unsafe fn set_is_block_scope_for_object_literal_with_value(this: *mut Self, value: bool) {
        (*this).flags = <BitField<bool, 12, 1>>::update::<
            { <BitField<bool, 12, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_12 },
            0,
        >((*this).flags, value);
    }

    #[inline]
    pub unsafe fn set_has_using_declaration(this: *mut Self, value: bool) {
        (*this).flags = <BitField<bool, 13, 1>>::update::<
            { <BitField<bool, 13, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_13 },
            0,
        >((*this).flags, value);
    }

    #[inline]
    pub unsafe fn set_has_await_using_declaration(this: *mut Self, value: bool) {
        (*this).flags = <BitField<bool, 14, 1>>::update::<
            { <BitField<bool, 14, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_14 },
            0,
        >((*this).flags, value);
    }

    #[inline]
    pub unsafe fn set_has_context_cells(this: *mut Self, value: bool) {
        (*this).flags = <BitField<bool, 15, 1>>::update::<
            { <BitField<bool, 15, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_15 },
            0,
        >((*this).flags, value);
    }

    #[inline]
    pub unsafe fn set_must_use_preparsed_scope_data(this: *mut Self, value: bool) {
        (*this).flags = <BitField<bool, 10, 1>>::update::<
            { <BitField<bool, 10, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_10 },
            0,
        >((*this).flags, value);
    }

    #[inline]
    pub unsafe fn set_scope_nonlinear(this: *mut Self, value: bool) {
        (*this).flags = <BitField<bool, 3, 1>>::update::<{ <BitField<bool, 3, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_3 }, 0>(
            (*this).flags,
            value,
        );
    }

    #[inline]
    pub unsafe fn declare(
        this: *mut Self,
        zone: *mut Zone,
        name: *const AstRawString,
        mode: VariableMode,
        kind: VariableKind,
        initialization_flag: InitializationFlag,
        maybe_assigned_flag: MaybeAssignedFlag,
        was_added: *mut bool,
    ) -> *mut Variable {
        // Static variables can only be declared using ClassScope methods.
        let result = VariableMap::declare(
            &raw mut (*this).variables,
            zone,
            this,
            name,
            mode,
            kind,
            initialization_flag,
            maybe_assigned_flag,
            IsStaticFlag::NotStatic,
            was_added,
        );
        if matches!(mode, VariableMode::Using) {
            Self::set_has_using_declaration(this, true);
        }
        if matches!(mode, VariableMode::AwaitUsing) {
            Self::set_has_await_using_declaration(this, true);
        }
        if *was_added {
            ThreadedListBase::add(&raw mut (*this).locals, result);
        }
        result
    }

    #[inline]
    pub unsafe fn add_inner_scope(this: *mut Self, inner_scope: *mut Self) {
        (*inner_scope).sibling = (*this).inner_scope;
        (*this).inner_scope = inner_scope;
        (*inner_scope).outer_scope = this;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclarationScope {
    pub base: Scope,
    /// If the scope is a function scope, this is the function kind.
    pub function_kind: FunctionKind,
    pub num_parameters: i32,
    pub eval_position: i32,
    /// Parameter list in source order.
    pub params: ZoneList<*mut Variable>,
    /// Map of function names to lists of functions defined in sloppy blocks
    pub sloppy_block_functions: ThreadedListBase<SloppyBlockFunctionStatement>,
    /// Convenience variable.
    pub receiver: *mut Variable,
    /// Function variable, if any; function scopes only.
    pub function: *mut Variable,
    /// new.target variable, function scopes only.
    pub new_target: *mut Variable,
    /// Convenience variable; function scopes only.
    pub arguments: *mut Variable,
    /// For producing the scope allocation data during preparsing.
    pub preparse_data_builder: *mut PreparseDataBuilder,
    pub rare_data: *mut DeclarationScopeRareData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclarationScopeRareData {
    /// Convenience variable; Subclass constructor only
    pub this_function: *mut Variable,
    /// Generator object, if any; generator function scopes and module scopes
    /// only.
    pub generator_object: *mut Variable,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RareVariable {
    ThisFunction = 0,
    GeneratorObject = 8,
}

impl DeclarationScope {
    #[inline]
    pub unsafe fn function_kind(this: *const Self) -> FunctionKind { (*this).function_kind }

    /// Inform the scope that the corresponding code uses "super".
    #[inline]
    pub unsafe fn record_super_property_usage(this: *mut Self) {
        rt::dcheck!(
            is_concise_method(Self::function_kind(this))
                || is_accessor_function(Self::function_kind(this))
                || is_class_constructor(Self::function_kind(this))
        );
        Self::set_uses_super_property(this, true);
        rt::dcheck!(
            !!Scope::from_scope_info(this as *const Scope) || Scope::is_home_object_scope((*this).base.outer_scope)
        );
        Scope::set_needs_home_object((*this).base.outer_scope);
    }

    #[inline]
    pub unsafe fn uses_super_property(this: *const Self) -> bool {
        <BitField<bool, 21, 1>>::decode::<{ <BitField<bool, 21, 1>>::MASK_BOOL }>((*this).base.flags)
    }

    #[inline]
    pub unsafe fn set_uses_super_property(this: *mut Self, value: bool) {
        (*this).base.flags = <BitField<bool, 21, 1>>::update::<
            { <BitField<bool, 21, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_21 },
            0,
        >((*this).base.flags, value);
    }

    #[inline]
    pub unsafe fn is_arrow_scope(this: *const Self) -> bool {
        Scope::is_function_scope(this as *const Scope) && is_arrow_function((*this).function_kind)
    }

    /// Inform the scope and outer scopes that the corresponding code contains an
    /// eval call.
    #[inline]
    pub unsafe fn record_declaration_scope_eval_call(this: *mut Self) {
        Scope::set_calls_eval(this as *mut Scope, true);
        // The caller already checked whether we're in sloppy mode.
        check!(is_sloppy(Scope::language_mode(this as *const Scope)), c"is_sloppy(language_mode())");
        // Sloppy eval in script scopes can only introduce global variables anyway,
        // so we don't care that it calls sloppy eval.
        if Scope::is_script_scope(this as *const Scope) {
            return;
        }
        // Sloppy eval in an eval scope can only introduce variables into the outer
        // (non-eval) declaration scope, not into this eval scope.
        if Scope::is_eval_scope(this as *const Scope) {
            return;
        }
        Scope::set_is_dynamic_scope(this as *mut Scope, true);
        Scope::set_sloppy_eval_can_extend_vars(this as *mut Scope, true);
    }

    #[inline]
    pub unsafe fn sloppy_eval_can_extend_vars(this: *const Self) -> bool {
        <BitField<bool, 2, 1>>::decode::<{ <BitField<bool, 2, 1>>::MASK_BOOL }>((*this).base.flags)
    }

    #[inline]
    pub unsafe fn was_lazily_parsed(this: *const Self) -> bool {
        <BitField<bool, 23, 1>>::decode::<{ <BitField<bool, 23, 1>>::MASK_BOOL }>((*this).base.flags)
    }

    #[inline]
    pub unsafe fn set_was_lazily_parsed(this: *mut Self, value: bool) {
        (*this).base.flags = <BitField<bool, 23, 1>>::update::<
            { <BitField<bool, 23, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_23 },
            0,
        >((*this).base.flags, value);
    }

    #[inline]
    pub unsafe fn lookup_in_module(this: *mut Self, name: *const AstRawString) -> *mut Variable {
        rt::dcheck!(Scope::is_module_scope(this as *const Scope));
        let var = VariableMap::lookup(&raw mut (*this).base.variables, name);
        rt::dcheck!(!var.is_null());
        var
    }

    #[inline]
    pub unsafe fn set_zone(this: *mut Self, zone: *mut Zone) {
        // Migrate variables' backing store to new zone.
        {
            rt::local!(t = VariableMap::construct_with_other(&raw const (*this).base.variables, zone));
            VariableMap::assign_move(&raw mut (*this).base.variables, t);
        }
    }

    #[inline]
    pub unsafe fn set_has_checked_syntax(this: *mut Self, value: bool) {
        (*this).base.flags = <BitField<bool, 26, 1>>::update::<
            { <BitField<bool, 26, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_26 },
            0,
        >((*this).base.flags, value);
    }

    #[inline]
    pub unsafe fn has_checked_syntax(this: *const Self) -> bool {
        <BitField<bool, 26, 1>>::decode::<{ <BitField<bool, 26, 1>>::MASK_BOOL }>((*this).base.flags)
    }

    #[inline]
    pub unsafe fn should_eager_compile(this: *const Self) -> bool {
        Self::force_eager_compilation(this) || Self::should_eager_compile_2(this)
    }

    #[inline]
    pub unsafe fn force_eager_compilation(this: *const Self) -> bool {
        <BitField<bool, 18, 1>>::decode::<{ <BitField<bool, 18, 1>>::MASK_BOOL }>((*this).base.flags)
    }

    #[inline]
    pub unsafe fn set_force_eager_compilation(this: *mut Self, value: bool) {
        (*this).base.flags = <BitField<bool, 18, 1>>::update::<
            { <BitField<bool, 18, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_18 },
            0,
        >((*this).base.flags, value);
    }

    #[inline]
    pub unsafe fn should_eager_compile_2(this: *const Self) -> bool {
        <BitField<bool, 22, 1>>::decode::<{ <BitField<bool, 22, 1>>::MASK_BOOL }>((*this).base.flags)
    }

    #[inline]
    pub unsafe fn set_should_eager_compile_with_value(this: *mut Self, value: bool) {
        (*this).base.flags = <BitField<bool, 22, 1>>::update::<
            { <BitField<bool, 22, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_22 },
            0,
        >((*this).base.flags, value);
    }

    #[inline]
    pub unsafe fn has_rest(this: *const Self) -> bool {
        <BitField<bool, 19, 1>>::decode::<{ <BitField<bool, 19, 1>>::MASK_BOOL }>((*this).base.flags)
    }

    #[inline]
    pub unsafe fn set_has_rest(this: *mut Self, value: bool) {
        (*this).base.flags = <BitField<bool, 19, 1>>::update::<
            { <BitField<bool, 19, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_19 },
            0,
        >((*this).base.flags, value);
    }

    #[inline]
    pub unsafe fn has_arguments_parameter(this: *const Self) -> bool {
        <BitField<bool, 20, 1>>::decode::<{ <BitField<bool, 20, 1>>::MASK_BOOL }>((*this).base.flags)
    }

    #[inline]
    pub unsafe fn set_has_arguments_parameter(this: *mut Self, value: bool) {
        (*this).base.flags = <BitField<bool, 20, 1>>::update::<
            { <BitField<bool, 20, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_20 },
            0,
        >((*this).base.flags, value);
    }

    #[inline]
    pub unsafe fn set_script_scope_info(this: *mut Self, scope_info: Handle<ScopeInfo>) {
        rt::dcheck!(Scope::is_script_scope(this as *const Scope));
        rt::dcheck!((*this).base.scope_info.base.is_null());
        (*this).base.scope_info = scope_info;
    }

    #[inline]
    pub unsafe fn should_ban_arguments(this: *const Self) -> bool {
        is_class_initializer_function(Self::function_kind(this))
    }

    #[inline]
    pub unsafe fn set_module_has_toplevel_await(this: *mut Self) {
        rt::dcheck!(is_module((*this).function_kind));
        (*this).function_kind = FunctionKind::ModuleWithTopLevelAwait;
    }

    /// The variable corresponding to the 'this' value.
    #[inline]
    // DCHECK(has_this_declaration() || is_script_scope());
    // DCHECK_NOT_NULL(receiver);
    pub unsafe fn receiver(this: *mut Self) -> *mut Variable { (*this).receiver }

    #[inline]
    pub unsafe fn has_this_declaration(this: *const Self) -> bool {
        <BitField<bool, 28, 1>>::decode::<{ <BitField<bool, 28, 1>>::MASK_BOOL }>((*this).base.flags)
    }

    #[inline]
    pub unsafe fn set_has_this_declaration(this: *mut Self, value: bool) {
        (*this).base.flags = <BitField<bool, 28, 1>>::update::<
            { <BitField<bool, 28, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_28 },
            0,
        >((*this).base.flags, value);
    }

    /// The variable corresponding to the 'new.target' value.
    #[inline]
    pub unsafe fn new_target_var(this: *mut Self) -> *mut Variable { (*this).new_target }

    /// The variable holding the function literal for named function
    /// literals, or nullptr.  Only valid for function scopes.
    #[inline]
    pub unsafe fn function_var(this: *const Self) -> *mut Variable { (*this).function }

    /// The variable holding the JSGeneratorObject for generator, async
    /// and async generator functions, and modules. Only valid for
    /// function, module and REPL mode script scopes.
    #[inline]
    // DCHECK(is_function_scope() || is_module_scope() || is_repl_mode_scope());
    pub unsafe fn generator_object_var(this: *const Self) -> *mut Variable {
        Self::get_rare_variable(this, RareVariable::GeneratorObject)
    }

    /// Parameters. The left-most parameter has index 0.
    /// Only valid for function and module scopes.
    #[inline]
    // DCHECK(is_function_scope() || is_module_scope());
    // DCHECK(!is_being_lazily_parsed);
    pub unsafe fn parameter(this: *const Self, index: i32) -> *mut Variable {
        *ZoneList::index(&raw const (*this).params, index)
    }

    /// Returns the number of formal parameters, excluding a possible rest
    /// parameter.  Examples:
    ///   function foo(a, b) {}         ==> 2
    ///   function foo(a, b, ...c) {}   ==> 2
    ///   function foo(a, b, c = 1) {}  ==> 3
    #[inline]
    pub unsafe fn num_parameters(this: *const Self) -> i32 { (*this).num_parameters }

    #[inline]
    pub unsafe fn eval_position(this: *const Self) -> i32 { (*this).eval_position }

    #[inline]
    pub unsafe fn set_eval_position(this: *mut Self, eval_position: i32) { (*this).eval_position = eval_position; }

    /// The function's rest parameter (nullptr if there is none).
    #[inline]
    pub unsafe fn rest_parameter(this: *const Self) -> *mut Variable {
        if Self::has_rest(this) {
            *ZoneList::index(&raw const (*this).params, ZoneList::length(&raw const (*this).params).wrapping_sub(1))
        } else {
            ptr::null_mut()
        }
    }

    #[inline]
    pub unsafe fn has_simple_parameters(this: *const Self) -> bool {
        <BitField<bool, 17, 1>>::decode::<{ <BitField<bool, 17, 1>>::MASK_BOOL }>((*this).base.flags)
    }

    #[inline]
    pub unsafe fn set_has_simple_parameters(this: *mut Self, value: bool) {
        (*this).base.flags = <BitField<bool, 17, 1>>::update::<
            { <BitField<bool, 17, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_17 },
            0,
        >((*this).base.flags, value);
    }

    /// TODO(caitp): manage this state in a better way. PreParser must be able to
    /// communicate that the scope is non-simple, without allocating any parameters
    /// as the Parser does. This is necessary to ensure that TC39's proposed early
    /// error can be reported consistently regardless of whether lazily parsed or
    /// not.
    #[inline]
    pub unsafe fn set_has_non_simple_parameters(this: *mut Self) {
        rt::dcheck!(Scope::is_function_scope(this as *const Scope));
        Self::set_has_simple_parameters(this, false);
    }

    #[inline]
    pub unsafe fn make_parameters_non_simple(this: *mut Self) {
        Self::set_has_non_simple_parameters(this);
        let mut p = TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::start(
            &raw const (*this).base.variables.base.base,
        );
        while !p.is_null() {
            let var = (*p).value as *mut Variable;
            if Variable::is_parameter_2(var) {
                Variable::make_parameter_non_simple(var);
            }
            p = TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::next(
                &raw const (*this).base.variables.base.base,
                p,
            );
        }
    }

    /// Returns whether the arguments object aliases formal parameters.
    #[inline]
    pub unsafe fn get_arguments_type(this: *const Self) -> CreateArgumentsType {
        rt::dcheck!(Scope::is_function_scope(this as *const Scope));
        rt::dcheck!(!Self::is_arrow_scope(this));
        rt::dcheck!(!(*this).arguments.is_null());
        if is_sloppy(Scope::language_mode(this as *const Scope)) && Self::has_simple_parameters(this) {
            CreateArgumentsType::MappedArguments
        } else {
            CreateArgumentsType::UnmappedArguments
        }
    }

    /// The local variable 'arguments' if we need to allocate it; nullptr
    /// otherwise.
    #[inline]
    // DCHECK_IMPLIES(is_arrow_scope(), arguments == nullptr);
    pub unsafe fn arguments(this: *const Self) -> *mut Variable { (*this).arguments }

    #[inline]
    pub unsafe fn this_function_var(this: *const Self) -> *mut Variable {
        let this_function = Self::get_rare_variable(this, RareVariable::ThisFunction);
        // This is only used in derived constructors atm.
        rt::dcheck!(
            this_function.is_null()
                || (Scope::is_function_scope(this as *const Scope)
                    && (is_class_constructor(Self::function_kind(this))
                        || is_concise_method(Self::function_kind(this))
                        || is_accessor_function(Self::function_kind(this))))
        );
        this_function
    }

    /// Make sure this closure and all outer closures are eagerly compiled.
    #[inline]
    pub unsafe fn force_eager_compilation_mut(this: *mut Self) {
        rt::dcheck!(this == Scope::get_closure_scope_mut(this as *mut Scope));
        let mut s = this;
        while !Scope::is_script_scope(s as *const Scope) {
            Self::set_force_eager_compilation(s, true);
            s = Scope::get_closure_scope_mut(Scope::outer_scope(s as *const Scope));
        }
        Self::set_force_eager_compilation(s, true);
    }

    #[inline]
    pub unsafe fn is_skipped_function(this: *const Self) -> bool {
        <BitField<bool, 24, 1>>::decode::<{ <BitField<bool, 24, 1>>::MASK_BOOL }>((*this).base.flags)
    }

    #[inline]
    pub unsafe fn set_is_skipped_function(this: *mut Self, value: bool) {
        (*this).base.flags = <BitField<bool, 24, 1>>::update::<
            { <BitField<bool, 24, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_24 },
            0,
        >((*this).base.flags, value);
    }

    #[inline]
    pub unsafe fn set_has_inferred_function_name(this: *mut Self, value: bool) {
        rt::dcheck!(Scope::is_function_scope(this as *const Scope));
        (*this).base.flags = <BitField<bool, 25, 1>>::update::<
            { <BitField<bool, 25, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_25 },
            0,
        >((*this).base.flags, value);
    }

    #[inline]
    pub unsafe fn set_preparse_data_builder(this: *mut Self, preparse_data_builder: *mut PreparseDataBuilder) {
        (*this).preparse_data_builder = preparse_data_builder;
    }

    #[inline]
    pub unsafe fn preparse_data_builder(this: *const Self) -> *mut PreparseDataBuilder { (*this).preparse_data_builder }

    #[inline]
    pub unsafe fn set_has_this_reference(this: *mut Self, value: bool) {
        (*this).base.flags = <BitField<bool, 27, 1>>::update::<
            { <BitField<bool, 27, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_27 },
            0,
        >((*this).base.flags, value);
    }

    #[inline]
    pub unsafe fn has_this_reference(this: *const Self) -> bool {
        <BitField<bool, 27, 1>>::decode::<{ <BitField<bool, 27, 1>>::MASK_BOOL }>((*this).base.flags)
    }

    #[inline]
    pub unsafe fn uses_this(this: *mut Self) {
        Self::set_has_this_reference(this, true);
        Variable::force_context_allocation(Self::receiver(Scope::get_receiver_scope(this as *mut Scope)));
    }

    #[inline]
    pub unsafe fn needs_private_name_context_chain_recalc(this: *const Self) -> bool {
        <BitField<bool, 29, 1>>::decode::<{ <BitField<bool, 29, 1>>::MASK_BOOL }>((*this).base.flags)
    }

    #[inline]
    pub unsafe fn set_needs_private_name_context_chain_recalc(this: *mut Self, value: bool) {
        (*this).base.flags = <BitField<bool, 29, 1>>::update::<
            { <BitField<bool, 29, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_29 },
            0,
        >((*this).base.flags, value);
    }

    #[inline]
    pub unsafe fn set_class_scope_has_private_brand(this: *mut Self, value: bool) {
        (*this).base.flags = <BitField<bool, 30, 1>>::update::<
            { <BitField<bool, 30, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_30 },
            0,
        >((*this).base.flags, value);
    }

    #[inline]
    pub unsafe fn class_scope_has_private_brand(this: *const Self) -> bool {
        <BitField<bool, 30, 1>>::decode::<{ <BitField<bool, 30, 1>>::MASK_BOOL }>((*this).base.flags)
    }

    #[inline]
    pub unsafe fn class_initializer_allows_await(this: *const Self) -> bool {
        <BitField<bool, 31, 1>>::decode::<{ <BitField<bool, 31, 1>>::MASK_BOOL }>((*this).base.flags)
    }

    #[inline]
    pub unsafe fn set_class_initializer_allows_await(this: *mut Self, value: bool) {
        (*this).base.flags = <BitField<bool, 31, 1>>::update::<
            { <BitField<bool, 31, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_31 },
            0,
        >((*this).base.flags, value);
    }
}

impl DeclarationScopeRareData {
    #[inline]
    pub unsafe fn new() -> Self { Self { this_function: ptr::null_mut(), generator_object: ptr::null_mut() } }
}

impl DeclarationScope {
    #[inline(always)]
    pub unsafe fn ensure_rare_data(this: *mut Self) -> *mut DeclarationScopeRareData {
        if (*this).rare_data.is_null() {
            (*this).rare_data = Zone::make(Scope::zone(this as *const Scope), DeclarationScopeRareData::new());
        }
        (*this).rare_data
    }

    #[inline(always)]
    pub unsafe fn get_rare_variable(this: *const Self, id: RareVariable) -> *mut Variable {
        if (*this).rare_data.is_null() {
            return ptr::null_mut();
        }
        *(((*this).rare_data as *mut u8).offset(id as isize) as *mut *mut Variable)
    }

    /// Set `var` to null if it's non-null and Predicate (Variable*) -> bool
    /// returns true.
    #[inline(always)]
    pub unsafe fn nullify_rare_variable_if(
        this: *mut Self,
        id: RareVariable,
        predicate: impl Fn(*mut Variable) -> bool + Copy,
    ) {
        if (*this).rare_data.is_null() {
            return;
        }
        let var = ((*this).rare_data as *mut u8).offset(id as isize) as *mut *mut Variable;
        if !(*var).is_null() && predicate(*var) {
            *var = ptr::null_mut();
        }
    }
}

impl Scope {
    // ---------------------------------------------------------------------------
    // Scope-specific info.

    /// Inform the scope and outer scopes that the corresponding code contains an
    /// eval call.
    #[inline]
    pub unsafe fn record_eval_call(this: *mut Self) {
        Self::set_calls_eval(this, true);
        if is_sloppy(Self::language_mode(this)) {
            DeclarationScope::record_declaration_scope_eval_call(Self::get_declaration_scope(this));
        }
        Self::record_inner_scope_eval_call(this);
        DeclarationScope::record_needs_private_name_context_chain_recalc(Self::get_closure_scope_mut(this));
        // The eval contents might access "super" (if it's inside a function that
        // binds super).
        let receiver_scope = Self::get_receiver_scope(this);
        rt::dcheck!(!DeclarationScope::is_arrow_scope(receiver_scope));
        let function_kind = DeclarationScope::function_kind(receiver_scope);
        if binds_super(function_kind) {
            DeclarationScope::record_super_property_usage(receiver_scope);
        }
    }
}

impl ScopeSnapshot {
    #[inline]
    pub unsafe fn new(scope: *mut Scope) -> Self {
        let mut this = Self {
            outer_scope: scope,
            declaration_scope: Scope::get_declaration_scope(scope) as *mut Scope,
            top_inner_scope: (*scope).inner_scope,
            top_unresolved: UnresolvedList::end_mut(&raw mut (*scope).unresolved_list),
            top_local: ThreadedListBase::end_mut(&raw mut (*Scope::get_closure_scope_mut(scope)).base.locals),
            calls_eval: false,
            declaration_scope_calls_eval: false,
            sloppy_eval_can_extend_vars: false,
        };
        this.calls_eval = Scope::calls_eval(this.outer_scope);
        this.declaration_scope_calls_eval = Scope::calls_eval(this.declaration_scope);
        this.sloppy_eval_can_extend_vars = Scope::sloppy_eval_can_extend_vars(this.declaration_scope);
        // Reset in order to record (sloppy) eval calls during this Snapshot's
        // lifetime.
        Scope::set_calls_eval(this.outer_scope, false);
        Scope::set_calls_eval(this.declaration_scope, false);
        Scope::set_sloppy_eval_can_extend_vars(this.declaration_scope, false);
        Scope::set_is_dynamic_scope(this.declaration_scope, false);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleScope {
    pub base: DeclarationScope,
    pub module_descriptor: *mut SourceTextModuleDescriptor,
}

impl ModuleScope {
    /// Returns nullptr in a deserialized scope.
    #[inline]
    pub unsafe fn module(this: *const Self) -> *mut SourceTextModuleDescriptor { (*this).module_descriptor }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassScope {
    pub base: Scope,
    pub rare_data_and_is_parsing_heritage: PointerWithPayload<ClassScopeRareData, bool, 1>,
    pub class_variable: *mut Variable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeritageParsingScope {
    pub class_scope: *mut ClassScope,
}

impl HeritageParsingScope {
    #[inline]
    pub unsafe fn new(class_scope: *mut ClassScope) -> Self {
        let this = Self { class_scope };
        ClassScope::set_is_parsing_heritage(this.class_scope, true);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ClassScope::set_is_parsing_heritage((*this).class_scope, false); }
}

impl rt::Destroy for HeritageParsingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut HeritageParsingScope) { HeritageParsingScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassScopeRareData {
    pub unresolved_private_names: UnresolvedList,
    pub private_name_map: VariableMap,
    pub brand: *mut Variable,
}

impl ClassScopeRareData {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        UnresolvedList::construct(&raw mut (*this).unresolved_private_names);
        VariableMap::construct(&raw mut (*this).private_name_map, zone);
        (*this).brand = ptr::null_mut();
    }
}

impl ClassScope {
    #[inline]
    pub unsafe fn brand(this: *mut Self) -> *mut Variable {
        if Self::get_rare_data(this).is_null() { ptr::null_mut() } else { (*Self::get_rare_data(this)).brand }
    }

    #[inline]
    pub unsafe fn class_variable(this: *mut Self) -> *mut Variable { (*this).class_variable }

    #[inline(always)]
    pub unsafe fn is_parsing_heritage(this: *mut Self) -> bool {
        (*this).rare_data_and_is_parsing_heritage.get_payload()
    }

    /// Only maintained when the scope is parsed, not when the scope is
    /// deserialized.
    #[inline]
    pub unsafe fn has_static_private_methods(this: *const Self) -> bool {
        <BitField<bool, 17, 1>>::decode::<{ <BitField<bool, 17, 1>>::MASK_BOOL }>((*this).base.flags)
    }

    #[inline]
    pub unsafe fn set_has_static_private_methods(this: *mut Self, value: bool) {
        (*this).base.flags = <BitField<bool, 17, 1>>::update::<
            { <BitField<bool, 17, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_17 },
            0,
        >((*this).base.flags, value);
    }

    /// Returns whether the index of class variable of this class scope should be
    /// recorded in the ScopeInfo.
    /// If any inner scope accesses static private names directly, the class
    /// variable will be forced to be context-allocated.
    /// The inner scope may also calls eval which may results in access to
    /// static private names.
    /// Only maintained when the scope is parsed.
    #[inline]
    pub unsafe fn should_save_class_variable(this: *const Self) -> bool {
        <BitField<bool, 20, 1>>::decode::<{ <BitField<bool, 20, 1>>::MASK_BOOL }>((*this).base.flags)
            || <BitField<bool, 18, 1>>::decode::<{ <BitField<bool, 18, 1>>::MASK_BOOL }>((*this).base.flags)
            || (Self::has_static_private_methods(this) && Scope::inner_scope_calls_eval(this as *const Scope))
    }

    /// Overriden during reparsing
    #[inline]
    pub unsafe fn set_should_save_class_variable(this: *mut Self) {
        (*this).base.flags = <BitField<bool, 20, 1>>::update::<
            { <BitField<bool, 20, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_20 },
            0,
        >((*this).base.flags, true);
    }

    #[inline]
    pub unsafe fn set_has_explicit_static_private_methods_access(this: *mut Self, value: bool) {
        (*this).base.flags = <BitField<bool, 18, 1>>::update::<
            { <BitField<bool, 18, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_18 },
            0,
        >((*this).base.flags, value);
    }

    #[inline]
    pub unsafe fn set_is_anonymous_class(this: *mut Self, value: bool) {
        (*this).base.flags = <BitField<bool, 19, 1>>::update::<
            { <BitField<bool, 19, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_19 },
            0,
        >((*this).base.flags, value);
    }

    #[inline(always)]
    pub unsafe fn get_rare_data(this: *mut Self) -> *mut ClassScopeRareData {
        (*this)
            .rare_data_and_is_parsing_heritage
            .get_pointer::<ClassScopeRareData, { PointerWithPayload::<ClassScopeRareData, bool, 1>::POINTER_MASK }>()
    }

    #[inline(always)]
    pub unsafe fn ensure_rare_data(this: *mut Self) -> *mut ClassScopeRareData {
        if Self::get_rare_data(this).is_null() {
            PointerWithPayload::<ClassScopeRareData, bool, 1>::set_pointer(
                &raw mut (*this).rare_data_and_is_parsing_heritage,
                Zone::make_zone::<ClassScopeRareData>(
                    Scope::zone(this as *const Scope),
                    Scope::zone(this as *const Scope),
                ),
            );
        }
        Self::get_rare_data(this)
    }

    #[inline(always)]
    pub unsafe fn set_is_parsing_heritage(this: *mut Self, v: bool) {
        PointerWithPayload::<ClassScopeRareData, bool, 1>::set_payload(
            &raw mut (*this).rare_data_and_is_parsing_heritage,
            v,
        );
    }
}

rt::forward!(HeritageParsingScope as NewWithZone<*mut ClassScope, (), false, (), (), false>: new(class_scope: *mut ClassScope) -> Self = Self::new);
rt::forward!(HeritageParsingScope as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);
rt::forward!(ClassScopeRareData as ConstructWithZone: construct(this: *mut Self, zone: *mut Zone) = Self::construct);

/// Iterate over the private name scope chain. The iteration proceeds from the
/// innermost private name scope outwards.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivateNameScopeIterator {
    pub skipped_any_scopes: bool,
    pub start_scope: *mut Scope,
    pub current_scope: *mut Scope,
}

impl PrivateNameScopeIterator {
    #[inline]
    pub unsafe fn done(this: *const Self) -> bool { (*this).current_scope.is_null() }

    #[inline]
    // DCHECK(!done());
    pub unsafe fn get_scope(this: *const Self) -> *mut ClassScope { Scope::as_class_scope_mut((*this).current_scope) }
}

// ----------------------------------------------------------------------------
// Implementation of LocalsMap
//
// Note: We are storing the handle locations as key values in the hash map.
//       When inserting a new variable via Declare(), we rely on the fact that
//       the handle location remains alive for the duration of that variable
//       use. Because a Variable holding a handle with the same location exists
//       this is ensured.
const _: () = assert!(
    size_of::<VariableMap>() == size_of::<*mut rt::c_void>() + 2 * size_of::<u32>() + size_of::<ZoneAllocationPolicy>(),
    "Empty base optimization didn't kick in for VariableMap"
);

impl VariableMap {
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        PointerTemplateHashMapImpl::construct(
            this as *mut PointerTemplateHashMapImpl<ZoneAllocationPolicy>,
            8,
            ZoneAllocationPolicy::with_zone(zone),
        );
    }

    pub unsafe fn construct_with_other(this: *mut Self, other: *const Self, zone: *mut Zone) {
        <PointerTemplateHashMapImpl<ZoneAllocationPolicy>>::construct_copy(
            this as *mut PointerTemplateHashMapImpl<ZoneAllocationPolicy>,
            other as *const PointerTemplateHashMapImpl<ZoneAllocationPolicy>,
            ZoneAllocationPolicy::with_zone(zone),
        );
    }

    pub unsafe fn declare(
        this: *mut Self,
        zone: *mut Zone,
        scope: *mut Scope,
        name: *const AstRawString,
        mode: VariableMode,
        kind: VariableKind,
        initialization_flag: InitializationFlag,
        maybe_assigned_flag: MaybeAssignedFlag,
        is_static_flag: IsStaticFlag,
        was_added: *mut bool,
    ) -> *mut Variable {
        rt::dcheck!(
            zone == TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::allocator(
                &raw const (*this).base.base
            )
            .zone()
        );
        // AstRawStrings are unambiguous, i.e., the same string is always represented
        // by the same AstRawString*.
        // FIXME(marja): fix the type of Lookup.
        let p = TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::lookup_or_insert(
            this as *mut TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy,
            &(name as *mut rt::c_void),
            AstRawString::hash(name),
        );
        *was_added = (*p).value.is_null();
        if *was_added {
            // The variable has not been declared yet -> insert it.
            rt::dcheck!(name as *const rt::c_void == (*p).key as *const rt::c_void);
            let variable = Zone::make(
                zone,
                Variable::new(scope, name, mode, kind, initialization_flag, maybe_assigned_flag, is_static_flag),
            );
            (*p).value = variable as *mut rt::c_void;
        }
        (*p).value as *mut Variable
    }

    pub unsafe fn remove(this: *mut Self, var: *mut Variable) {
        let name = Variable::raw_name(var);
        TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::remove_key(
            this as *mut TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy,
            &(name as *mut rt::c_void),
            AstRawString::hash(name),
        );
    }

    pub unsafe fn remove_dynamic(this: *mut Self) {
        let mut current = TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::start(
            this as *const TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy,
        );
        while !current.is_null() {
            let var = (*current).value as *mut Variable;
            if Variable::is_dynamic(var) {
                TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::remove(
                    this as *mut TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy,
                    current,
                );
                if TemplateHashMapEntry::exists_2(current) {
                    continue;
                }
            }
            current = TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::next(
                this as *const TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy,
                current,
            );
        }
    }

    pub unsafe fn add(this: *mut Self, var: *mut Variable) {
        let name = Variable::raw_name(var);
        let p = TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::lookup_or_insert(
            this as *mut TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy,
            &(name as *mut rt::c_void),
            AstRawString::hash(name),
        );
        rt::dcheck!((*p).value.is_null());
        rt::dcheck!(name as *const rt::c_void == (*p).key as *const rt::c_void);
        (*p).value = var as *mut rt::c_void;
    }

    pub unsafe fn lookup(this: *mut Self, name: *const AstRawString) -> *mut Variable {
        let p = TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::lookup(
            this as *const TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy,
            &(name as *mut rt::c_void),
            AstRawString::hash(name),
        );
        if !p.is_null() {
            rt::dcheck!((*p).key as *const AstRawString == name);
            rt::dcheck!(!(*p).value.is_null());
            return (*p).value as *mut Variable;
        }
        ptr::null_mut()
    }
}

impl Scope {
    // ----------------------------------------------------------------------------
    // Implementation of Scope

    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, scope_type: ScopeType) {
        (*this).outer_scope = ptr::null_mut();
        VariableMap::construct(&raw mut (*this).variables, zone);
        ThreadedListBase::construct(&raw mut (*this).locals);
        UnresolvedList::construct(&raw mut (*this).unresolved_list);
        ThreadedListBase::construct(&raw mut (*this).decls);
        (*this).scope_info = Handle::new();
        (*this).scope_type = scope_type;
        rt::dcheck!(Self::is_script_scope(this));
        Self::set_defaults(this);
    }

    // ---------------------------------------------------------------------------
    // Construction

    pub unsafe fn construct_with_outer_scope(
        this: *mut Self,
        zone: *mut Zone,
        outer_scope: *mut Self,
        scope_type: ScopeType,
    ) {
        (*this).outer_scope = outer_scope;
        VariableMap::construct(&raw mut (*this).variables, zone);
        ThreadedListBase::construct(&raw mut (*this).locals);
        UnresolvedList::construct(&raw mut (*this).unresolved_list);
        ThreadedListBase::construct(&raw mut (*this).decls);
        (*this).scope_info = Handle::new();
        (*this).scope_type = scope_type;
        rt::dcheck!(!Self::is_script_scope(this));
        Self::set_defaults(this);
        Self::set_language_mode_2(this, Self::language_mode(outer_scope));
        if Self::is_class_scope(outer_scope) && ClassScope::is_parsing_heritage(Self::as_class_scope_mut(outer_scope)) {
            Self::set_private_name_lookup_skips_outer_class(this, true);
            DeclarationScope::record_needs_private_name_context_chain_recalc(Self::get_closure_scope_mut(outer_scope));
        }
        Self::add_inner_scope((*this).outer_scope, this);
    }

    pub unsafe fn declare_home_object_variable(
        this: *mut Self,
        ast_value_factory: *mut AstValueFactory,
    ) -> *mut Variable {
        let mut was_added = false;
        let home_object_variable = Self::declare(
            this,
            Self::zone(this),
            AstValueFactory::dot_home_object_string(ast_value_factory),
            VariableMode::Const,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            &raw mut was_added,
        );
        rt::dcheck!(was_added);
        Variable::set_is_used(home_object_variable);
        Variable::force_context_allocation(home_object_variable);
        home_object_variable
    }

    pub unsafe fn declare_static_home_object_variable(
        this: *mut Self,
        ast_value_factory: *mut AstValueFactory,
    ) -> *mut Variable {
        let mut was_added = false;
        let static_home_object_variable = Self::declare(
            this,
            Self::zone(this),
            AstValueFactory::dot_static_home_object_string(ast_value_factory),
            VariableMode::Const,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            &raw mut was_added,
        );
        rt::dcheck!(was_added);
        Variable::set_is_used(static_home_object_variable);
        Variable::force_context_allocation(static_home_object_variable);
        static_home_object_variable
    }
}

impl DeclarationScope {
    /// Creates a script scope.
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        ast_value_factory: *mut AstValueFactory,
        repl_mode: REPLMode,
    ) {
        Scope::construct(
            this as *mut Scope,
            zone,
            if matches!(repl_mode, REPLMode::Yes) { ScopeType::REPL_MODE_SCOPE } else { ScopeType::SCRIPT_SCOPE },
        );
        (*this).function_kind =
            if matches!(repl_mode, REPLMode::Yes) { FunctionKind::AsyncFunction } else { FunctionKind::NormalFunction };
        (*this).num_parameters = 0;
        (*this).eval_position = NO_SOURCE_POSITION;
        (*this).params = ZoneList::new(4, zone);
        ThreadedListBase::construct(&raw mut (*this).sloppy_block_functions);
        (*this).rare_data = ptr::null_mut();
        rt::dcheck!(Scope::is_script_scope(this as *const Scope));
        Self::set_defaults(this);
        (*this).receiver = Self::declare_dynamic_global(
            this,
            AstValueFactory::this_string(ast_value_factory),
            VariableKind::THIS_VARIABLE,
            this as *mut Scope,
        );
    }

    pub unsafe fn switch_script_scope_to_repl_mode(this: *mut Self) {
        rt::dcheck!(Scope::is_script_scope(this as *const Scope));
        if matches!((*this).base.scope_type, ScopeType::REPL_MODE_SCOPE) {
            return;
        }
        rt::dcheck!(matches!((*this).base.scope_type, ScopeType::SCRIPT_SCOPE));
        Scope::set_scope_type(this as *mut Scope, ScopeType::REPL_MODE_SCOPE);
        (*this).function_kind = FunctionKind::AsyncFunction;
    }

    pub unsafe fn construct_with_outer_scope(
        this: *mut Self,
        zone: *mut Zone,
        outer_scope: *mut Scope,
        scope_type: ScopeType,
        function_kind: FunctionKind,
    ) {
        Scope::construct_with_outer_scope(this as *mut Scope, zone, outer_scope, scope_type);
        (*this).function_kind = function_kind;
        (*this).num_parameters = 0;
        (*this).eval_position = NO_SOURCE_POSITION;
        (*this).params = ZoneList::new(4, zone);
        ThreadedListBase::construct(&raw mut (*this).sloppy_block_functions);
        (*this).rare_data = ptr::null_mut();
        rt::dcheck!(!Scope::is_script_scope(this as *const Scope));
        Self::set_defaults(this);
        if Scope::private_name_lookup_skips_outer_class(this as *const Scope) {
            Self::record_needs_private_name_context_chain_recalc(this);
        }
    }
}

impl ModuleScope {
    pub unsafe fn construct(this: *mut Self, script_scope: *mut DeclarationScope, avfactory: *mut AstValueFactory) {
        DeclarationScope::construct_with_outer_scope(
            this as *mut DeclarationScope,
            AstValueFactory::single_parse_zone(avfactory),
            script_scope as *mut Scope,
            ScopeType::MODULE_SCOPE,
            FunctionKind::Module,
        );
        (*this).module_descriptor = Zone::make_zone::<SourceTextModuleDescriptor>(
            AstValueFactory::single_parse_zone(avfactory),
            AstValueFactory::single_parse_zone(avfactory),
        );
        Scope::set_language_mode_2(this as *mut Scope, LanguageMode::Strict);
        DeclarationScope::declare_this(this as *mut DeclarationScope, avfactory);
    }

    /// Deserialization. Does not restore the module descriptor.
    pub unsafe fn construct_with_scope_info(
        this: *mut Self,
        scope_info: Handle<ScopeInfo>,
        avfactory: *mut AstValueFactory,
    ) {
        DeclarationScope::construct_with_scope_type(
            this as *mut DeclarationScope,
            AstValueFactory::single_parse_zone(avfactory),
            ScopeType::MODULE_SCOPE,
            avfactory,
            scope_info,
        );
        (*this).module_descriptor = ptr::null_mut();
        Scope::set_language_mode_2(this as *mut Scope, LanguageMode::Strict);
    }
}

impl ClassScope {
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, outer_scope: *mut Scope, is_anonymous: bool) {
        Scope::construct_with_outer_scope(this as *mut Scope, zone, outer_scope, ScopeType::CLASS_SCOPE);
        (*this).rare_data_and_is_parsing_heritage = PointerWithPayload::with_pointer(ptr::null_mut());
        (*this).class_variable = ptr::null_mut();
        Scope::set_language_mode_2(this as *mut Scope, LanguageMode::Strict);
        Self::set_is_anonymous_class(this, is_anonymous);
    }

    /// Deserialization.
    pub unsafe fn construct_with_isolate_isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        ast_value_factory: *mut AstValueFactory,
        scope_info: Handle<ScopeInfo>,
    ) {
        Scope::construct_with_ast_value_factory(
            this as *mut Scope,
            zone,
            ScopeType::CLASS_SCOPE,
            ast_value_factory,
            scope_info,
        );
        (*this).rare_data_and_is_parsing_heritage = PointerWithPayload::with_pointer(ptr::null_mut());
        (*this).class_variable = ptr::null_mut();
        Scope::set_language_mode_2(this as *mut Scope, LanguageMode::Strict);
        if ScopeInfo::class_scope_has_private_brand(scope_info.arrow().arrow()) {
            let brand = Scope::lookup_in_scope_info(
                this as *mut Scope,
                AstValueFactory::dot_brand_string(ast_value_factory),
                this as *mut Scope,
            );
            // DCHECK_NOT_NULL(brand);
            (*Self::ensure_rare_data(this)).brand = brand;
        }
        // If the class variable is context-allocated and its index is
        // saved for deserialization, deserialize it.
        if ScopeInfo::has_saved_class_variable(scope_info.arrow().arrow()) {
            let pair { first: name, second: index } = ScopeInfo::saved_class_variable(scope_info.arrow().arrow());
            // DCHECK_EQ(scope_info->context_local_mode(index), VariableMode::kConst);
            // DCHECK_EQ(scope_info->context_local_init_flag(index), InitializationFlag::NeedsInitialization);
            // DCHECK_EQ(scope_info->context_local_maybe_assigned_flag(index), MaybeAssignedFlag::MaybeAssigned);
            let var = Self::declare_class_variable(
                this,
                ast_value_factory,
                AstValueFactory::get_string(
                    ast_value_factory,
                    name,
                    &rt::scoped(SharedStringAccessGuardIfNeeded::with_isolate(isolate)).0,
                ),
                ScopeInfo::end_position(scope_info.arrow().arrow()),
            );
            Variable::set_maybe_assigned(var);
            Variable::allocate_to(
                var,
                VariableLocation::CONTEXT,
                (ContextField::MIN_CONTEXT_SLOTS as i32).wrapping_add(index),
            );
        }
        // DCHECK(!scope_info->IsEmpty());
        Scope::set_start_position(this as *mut Scope, ScopeInfo::start_position(scope_info.arrow().arrow()));
        Scope::set_end_position(this as *mut Scope, ScopeInfo::end_position(scope_info.arrow().arrow()));
    }

    pub unsafe fn construct_with_isolate_local_isolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        zone: *mut Zone,
        ast_value_factory: *mut AstValueFactory,
        scope_info: Handle<ScopeInfo>,
    ) {
        Scope::construct_with_ast_value_factory(
            this as *mut Scope,
            zone,
            ScopeType::CLASS_SCOPE,
            ast_value_factory,
            scope_info,
        );
        (*this).rare_data_and_is_parsing_heritage = PointerWithPayload::with_pointer(ptr::null_mut());
        (*this).class_variable = ptr::null_mut();
        Scope::set_language_mode_2(this as *mut Scope, LanguageMode::Strict);
        if ScopeInfo::class_scope_has_private_brand(scope_info.arrow().arrow()) {
            let brand = Scope::lookup_in_scope_info(
                this as *mut Scope,
                AstValueFactory::dot_brand_string(ast_value_factory),
                this as *mut Scope,
            );
            // DCHECK_NOT_NULL(brand);
            (*Self::ensure_rare_data(this)).brand = brand;
        }
        // If the class variable is context-allocated and its index is
        // saved for deserialization, deserialize it.
        if ScopeInfo::has_saved_class_variable(scope_info.arrow().arrow()) {
            let pair { first: name, second: index } = ScopeInfo::saved_class_variable(scope_info.arrow().arrow());
            // DCHECK_EQ(scope_info->context_local_mode(index), VariableMode::kConst);
            // DCHECK_EQ(scope_info->context_local_init_flag(index), InitializationFlag::NeedsInitialization);
            // DCHECK_EQ(scope_info->context_local_maybe_assigned_flag(index), MaybeAssignedFlag::MaybeAssigned);
            let var: *mut Variable = {
                rt::temp!(t_2, SharedStringAccessGuardIfNeeded);
                Self::declare_class_variable(
                    this,
                    ast_value_factory,
                    AstValueFactory::get_string(ast_value_factory, name, {
                        SharedStringAccessGuardIfNeeded::construct(t_2.p(), isolate);
                        t_2.live()
                    }),
                    ScopeInfo::end_position(scope_info.arrow().arrow()),
                )
            };
            Variable::set_maybe_assigned(var);
            Variable::allocate_to(
                var,
                VariableLocation::CONTEXT,
                (ContextField::MIN_CONTEXT_SLOTS as i32).wrapping_add(index),
            );
        }
        // DCHECK(!scope_info->IsEmpty());
        Scope::set_start_position(this as *mut Scope, ScopeInfo::start_position(scope_info.arrow().arrow()));
        Scope::set_end_position(this as *mut Scope, ScopeInfo::end_position(scope_info.arrow().arrow()));
    }
}

rt::forward!(ClassScope as ConstructWithIsolate<Isolate>: construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, ast_value_factory: *mut AstValueFactory, scope_info: Handle<ScopeInfo>) = Self::construct_with_isolate_isolate);
rt::forward!(ClassScope as ConstructWithIsolate<LocalIsolate>: construct(this: *mut Self, isolate: *mut LocalIsolate, zone: *mut Zone, ast_value_factory: *mut AstValueFactory, scope_info: Handle<ScopeInfo>) = Self::construct_with_isolate_local_isolate);

impl Scope {
    /// Construct a scope based on the scope info.
    pub unsafe fn construct_with_ast_value_factory(
        this: *mut Self,
        zone: *mut Zone,
        scope_type: ScopeType,
        ast_value_factory: *mut AstValueFactory,
        scope_info: Handle<ScopeInfo>,
    ) {
        (*this).outer_scope = ptr::null_mut();
        VariableMap::construct(&raw mut (*this).variables, zone);
        ThreadedListBase::construct(&raw mut (*this).locals);
        UnresolvedList::construct(&raw mut (*this).unresolved_list);
        ThreadedListBase::construct(&raw mut (*this).decls);
        (*this).scope_info = scope_info;
        (*this).scope_type = scope_type;
        rt::dcheck!(!scope_info.base.is_null());
        Self::set_defaults(this);
        Self::set_language_mode_2(this, ScopeInfo::language_mode(scope_info.arrow().arrow()));
        Self::set_private_name_lookup_skips_outer_class(
            this,
            ScopeInfo::private_name_lookup_skips_outer_class(scope_info.arrow().arrow()),
        );
        // We don't really need to use the preparsed scope data; this is just to
        // shorten the recursion in set_must_use_preparse_data.
        Self::set_must_use_preparsed_scope_data(this, true);
        if matches!(scope_type, ScopeType::BLOCK_SCOPE) {
            // Set is_block_scope_for_object_literal based on the existence of the home
            // object variable (we don't store it explicitly).
            rt::dcheck!(!ast_value_factory.is_null());
            let home_object_index = ScopeInfo::context_slot_index(
                scope_info.arrow().arrow(),
                Tagged::from_tagged(
                    AstRawString::string(AstValueFactory::dot_home_object_string(ast_value_factory)).deref(),
                ),
            );
            rt::dcheck!(
                !(home_object_index >= 0) || matches!(scope_type, ScopeType::CLASS_SCOPE | ScopeType::BLOCK_SCOPE)
            );
            if home_object_index >= 0 {
                Self::set_is_block_scope_for_object_literal_with_value(this, true);
            }
        }
        Self::set_has_context_cells(this, ScopeInfo::has_context_cells(scope_info.arrow().arrow()));
        Self::set_is_hoisted_in_context(this, ScopeInfo::is_hoisted_in_context(scope_info.arrow().arrow()));
    }
}

rt::forward!(Scope as ConstructWithZoneAndScopeType: construct(this: *mut Self, zone: *mut Zone, scope_type: ScopeType, ast_value_factory: *mut AstValueFactory, scope_info: Handle<ScopeInfo>) = Self::construct_with_ast_value_factory);

impl DeclarationScope {
    pub unsafe fn construct_with_scope_type(
        this: *mut Self,
        zone: *mut Zone,
        scope_type: ScopeType,
        ast_value_factory: *mut AstValueFactory,
        scope_info: Handle<ScopeInfo>,
    ) {
        Scope::construct_with_ast_value_factory(this as *mut Scope, zone, scope_type, ast_value_factory, scope_info);
        (*this).function_kind = ScopeInfo::function_kind(scope_info.arrow().arrow());
        (*this).num_parameters = 0;
        (*this).eval_position = NO_SOURCE_POSITION;
        (*this).params = ZoneList::new(0, zone);
        ThreadedListBase::construct(&raw mut (*this).sloppy_block_functions);
        (*this).rare_data = ptr::null_mut();
        rt::dcheck!(!Scope::is_script_scope(this as *const Scope));
        Self::set_defaults(this);
        if ScopeInfo::sloppy_eval_can_extend_vars(scope_info.arrow().arrow()) {
            rt::dcheck!(!Scope::is_eval_scope(this as *const Scope));
            Scope::set_sloppy_eval_can_extend_vars(this as *mut Scope, true);
            Scope::set_is_dynamic_scope(this as *mut Scope, true);
        }
        if ScopeInfo::class_scope_has_private_brand(scope_info.arrow().arrow()) {
            rt::dcheck!(is_class_constructor(Self::function_kind(this)));
            Self::set_class_scope_has_private_brand(this, true);
        }
        if Scope::is_function_scope(this as *const Scope)
            && !ScopeInfo::has_simple_parameters(scope_info.arrow().arrow())
        {
            Self::set_has_non_simple_parameters(this);
        }
        if Scope::private_name_lookup_skips_outer_class(this as *const Scope) {
            Self::record_needs_private_name_context_chain_recalc(this);
        }
    }
}

rt::forward!(DeclarationScope as ConstructWithZoneAndScopeType: construct(this: *mut Self, zone: *mut Zone, scope_type: ScopeType, ast_value_factory: *mut AstValueFactory, scope_info: Handle<ScopeInfo>) = Self::construct_with_scope_type);

impl Scope {
    /// Construct a catch scope with a binding for the name.
    pub unsafe fn construct_with_catch_variable_name(
        this: *mut Self,
        zone: *mut Zone,
        catch_variable_name: *const AstRawString,
        maybe_assigned: MaybeAssignedFlag,
        scope_info: Handle<ScopeInfo>,
    ) {
        Self::construct_with_ast_value_factory(this, zone, ScopeType::CATCH_SCOPE, ptr::null_mut(), scope_info);
        // Cache the catch variable, even though it's also available via the
        // scope_info, as the parser expects that a catch scope always has the catch
        // variable as first and only variable.
        let mut was_added = false;
        let variable = Self::declare(
            this,
            zone,
            catch_variable_name,
            VariableMode::Var,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            maybe_assigned,
            &raw mut was_added,
        );
        rt::dcheck!(was_added);
        Self::allocate_heap_slot(this, variable);
    }
}

impl DeclarationScope {
    pub unsafe fn set_defaults(this: *mut Self) {
        Scope::set_is_declaration_scope(this as *mut Scope, true);
        Self::set_has_simple_parameters(this, true);
        Self::set_force_eager_compilation(this, false);
        Self::set_has_rest(this, false);
        Self::set_has_arguments_parameter(this, false);
        Self::set_uses_super_property(this, false);
        Self::set_should_eager_compile_with_value(this, false);
        Self::set_was_lazily_parsed(this, false);
        Self::set_is_skipped_function(this, false);
        Self::set_has_checked_syntax(this, false);
        Self::set_has_this_reference(this, false);
        Self::set_has_this_declaration(
            this,
            (Scope::is_function_scope(this as *const Scope) && !Self::is_arrow_scope(this))
                || Scope::is_module_scope(this as *const Scope),
        );
        Self::set_needs_private_name_context_chain_recalc(this, false);
        Self::set_class_scope_has_private_brand(this, false);
        Self::set_class_initializer_allows_await(this, false);
        (*this).receiver = ptr::null_mut();
        (*this).new_target = ptr::null_mut();
        (*this).function = ptr::null_mut();
        (*this).arguments = ptr::null_mut();
        (*this).rare_data = ptr::null_mut();
        (*this).preparse_data_builder = ptr::null_mut();
    }
}

impl Scope {
    pub unsafe fn set_defaults(this: *mut Self) {
        (*this).inner_scope = ptr::null_mut();
        (*this).sibling = ptr::null_mut();
        UnresolvedList::clear(&raw mut (*this).unresolved_list);
        (*this).start_position = NO_SOURCE_POSITION;
        (*this).end_position = NO_SOURCE_POSITION;
        let is_dynamic_scope = matches!((*this).scope_type, ScopeType::WITH_SCOPE);
        let has_context_cells = (Self::is_script_scope(this) && V8_FLAGS.script_context_cells.to_value())
            || (Self::is_function_scope(this) && V8_FLAGS.function_context_cells.to_value());
        (*this).flags = <BitField<bool, 0, 1>>::encode::<{ BIT_FIELD_SHIFT_0 }>(false)
            | <BitField<bool, 1, 1>>::encode::<{ BIT_FIELD_SHIFT_1 }>(false)
            | <BitField<bool, 2, 1>>::encode::<{ BIT_FIELD_SHIFT_2 }>(false)
            | <BitField<bool, 3, 1>>::encode::<{ BIT_FIELD_SHIFT_3 }>(false)
            | <BitField<bool, 4, 1>>::encode::<{ BIT_FIELD_SHIFT_4 }>(false)
            | <BitField<bool, 5, 1>>::encode::<{ BIT_FIELD_SHIFT_5 }>(is_dynamic_scope)
            | <BitField<bool, 6, 1>>::encode::<{ BIT_FIELD_SHIFT_6 }>(false)
            | <BitField<bool, 7, 1>>::encode::<{ BIT_FIELD_SHIFT_7 }>(false)
            | <BitField<bool, 8, 1>>::encode::<{ BIT_FIELD_SHIFT_8 }>(false)
            | <BitField<bool, 9, 1>>::encode::<{ BIT_FIELD_SHIFT_9 }>(false)
            | <BitField<bool, 10, 1>>::encode::<{ BIT_FIELD_SHIFT_10 }>(false)
            | <BitField<bool, 11, 1>>::encode::<{ BIT_FIELD_SHIFT_11 }>(false)
            | <BitField<bool, 12, 1>>::encode::<{ BIT_FIELD_SHIFT_12 }>(false)
            | <BitField<bool, 13, 1>>::encode::<{ BIT_FIELD_SHIFT_13 }>(false)
            | <BitField<bool, 14, 1>>::encode::<{ BIT_FIELD_SHIFT_14 }>(false)
            | <BitField<bool, 12, 1>>::encode::<{ BIT_FIELD_SHIFT_12 }>(false)
            | <BitField<bool, 15, 1>>::encode::<{ BIT_FIELD_SHIFT_15 }>(has_context_cells)
            | <BitField<bool, 16, 1>>::encode::<{ BIT_FIELD_SHIFT_16 }>(false);
        (*this).num_stack_slots = 0;
        (*this).num_heap_slots = 0;
        Self::set_language_mode_2(this, LanguageMode::Sloppy);
    }

    /// Retrieve `IsSimpleParameterList` of current or outer function.
    pub unsafe fn has_simple_parameters(this: *mut Self) -> bool {
        let scope = Self::get_closure_scope_mut(this);
        !Self::is_function_scope(scope as *const Self) || DeclarationScope::has_simple_parameters(scope)
    }
}

impl DeclarationScope {
    pub unsafe fn set_should_eager_compile(this: *mut Self) {
        Self::set_should_eager_compile_with_value(this, !Self::was_lazily_parsed(this));
    }
}

impl Scope {
    pub unsafe fn is_debug_evaluate_scope(this: *const Self) -> bool {
        <BitField<bool, 5, 1>>::decode::<{ <BitField<bool, 5, 1>>::MASK_BOOL }>((*this).flags)
            && ScopeInfo::is_debug_evaluate_scope((*this).scope_info.arrow().arrow())
    }

    pub unsafe fn deserialize_scope_chain_isolate(
        isolate: *mut Isolate,
        zone: *mut Zone,
        mut scope_info: Tagged<ScopeInfo>,
        script_scope: *mut DeclarationScope,
        ast_value_factory: *mut AstValueFactory,
        deserialization_mode: DeserializationMode,
        mut script: Tagged<Script>,
        mut eval_outer_info: Tagged<ScopeInfo>,
        parse_info: *mut ParseInfo,
    ) -> *mut Self {
        check_implies!(
            !parse_info.is_null() && (*ParseInfo::flags(parse_info)).is_toplevel(),
            (*ParseInfo::flags(parse_info)).is_eval(),
            c"parse_info != nullptr && parse_info->flags().is_toplevel() implies parse_info->flags().is_eval()"
        );
        // Reconstruct the outer scope chain from a closure's context chain.
        let mut current_scope: *mut Self = ptr::null_mut();
        let mut innermost_scope: *mut Self = ptr::null_mut();
        let mut outer_scope: *mut Self = ptr::null_mut();
        let mut has_debug_evaluate_scope = false;
        while !scope_info.base.is_null() {
            if scope_info.base.base.eq(eval_outer_info.base.base) {
                // This block handles the reconstruction of `eval` scopes during
                // deserialization. The `ScopeInfo` chain for `eval`'d code doesn't always
                // contain a scope for the `eval` call itself. We need to inject a
                // synthetic `EVAL_SCOPE` into the deserialized scope chain to represent
                // it.
                //
                // `eval_outer_info` holds the `ScopeInfo` of the scope *from which* the
                // `eval` was called. When the deserialization process (walking up the
                // `scope_info` chain) reaches this outer scope, we know it's time to
                // inject our synthetic `EVAL_SCOPE`.
                //
                // This also handles nested `evals`. After injecting a scope, `script` and
                // `eval_outer_info` are updated to point to the next outer `eval`'s
                // context, allowing us to correctly reconstruct the entire chain of
                // nested `eval` calls.
                //
                // Evals that do have a scope in the chain are handled below.
                let eval_scope = Zone::make_zone_scope_type::<DeclarationScope>(
                    zone,
                    zone,
                    ScopeType::EVAL_SCOPE,
                    ast_value_factory,
                    FactoryBase::empty_scope_info::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
                );
                let position = Script::eval_from_position(script.arrow());
                Self::set_start_position(eval_scope as *mut Self, position);
                Self::set_end_position(eval_scope as *mut Self, position);
                DeclarationScope::set_eval_position(eval_scope, position);
                if !current_scope.is_null() {
                    Self::set_private_name_lookup_skips_outer_class(
                        eval_scope as *mut Self,
                        Self::private_name_lookup_skips_outer_class(current_scope),
                    );
                    Self::set_private_name_lookup_skips_outer_class(current_scope, false);
                    Self::add_inner_scope(eval_scope as *mut Self, current_scope);
                } else if !parse_info.is_null() {
                    Self::set_private_name_lookup_skips_outer_class(
                        eval_scope as *mut Self,
                        (*ParseInfo::flags(parse_info)).private_name_lookup_skips_outer_class(),
                    );
                }
                current_scope = eval_scope as *mut Self;
                if innermost_scope.is_null() {
                    innermost_scope = current_scope;
                }
                if Script::has_eval_from_shared(script.arrow()) {
                    script = cast::<Script, HeapObject, _, Tagged<Script>>(SharedFunctionInfo::script(
                        Script::eval_from_shared(script.arrow()).arrow(),
                    ));
                    eval_outer_info = if Script::has_eval_from_scope_info(script.arrow()) {
                        cast::<ScopeInfo, Object, _, Tagged<ScopeInfo>>(Script::eval_from_scope_info(script.arrow()))
                    } else {
                        <Tagged<ScopeInfo>>::new()
                    };
                } else {
                    script = <Tagged<Script>>::new();
                    eval_outer_info = <Tagged<ScopeInfo>>::new();
                }
                continue;
            }
            if matches!(ScopeInfo::scope_type(scope_info.arrow()), ScopeType::FUNCTION_SCOPE) {
                outer_scope = Zone::make_zone_scope_type::<DeclarationScope>(
                    zone,
                    zone,
                    ScopeType::FUNCTION_SCOPE,
                    ast_value_factory,
                    handle::<ScopeInfo, Tagged<ScopeInfo>>(scope_info, isolate),
                ) as *mut Self;
            } else if matches!(ScopeInfo::scope_type(scope_info.arrow()), ScopeType::CLASS_SCOPE) {
                outer_scope = Zone::make_class_scope_ptr(
                    zone,
                    isolate,
                    zone,
                    ast_value_factory,
                    handle::<ScopeInfo, Tagged<ScopeInfo>>(scope_info, isolate),
                ) as *mut Self;
            } else if matches!(ScopeInfo::scope_type(scope_info.arrow()), ScopeType::BLOCK_SCOPE) {
                if ScopeInfo::is_declaration_scope(scope_info.arrow()) {
                    outer_scope = Zone::make_zone_scope_type::<DeclarationScope>(
                        zone,
                        zone,
                        ScopeType::BLOCK_SCOPE,
                        ast_value_factory,
                        handle::<ScopeInfo, Tagged<ScopeInfo>>(scope_info, isolate),
                    ) as *mut Self;
                } else {
                    outer_scope = Zone::make_zone_scope_type::<Self>(
                        zone,
                        zone,
                        ScopeType::BLOCK_SCOPE,
                        ast_value_factory,
                        handle::<ScopeInfo, Tagged<ScopeInfo>>(scope_info, isolate),
                    );
                }
            } else if ScopeInfo::is_script_scope(scope_info.arrow()) {
                // If we reach a script scope, it's the outermost scope. Install the
                // scope info of this script context onto the existing script scope to
                // avoid nesting script scopes.
                if matches!(ScopeInfo::scope_type(scope_info.arrow()), ScopeType::REPL_MODE_SCOPE) {
                    DeclarationScope::switch_script_scope_to_repl_mode(script_scope);
                }
                if matches!(deserialization_mode, DeserializationMode::IncludingVariables) {
                    DeclarationScope::set_script_scope_info(
                        script_scope,
                        handle::<ScopeInfo, Tagged<ScopeInfo>>(scope_info, isolate),
                    );
                }
                Self::set_has_context_cells(
                    script_scope as *mut Self,
                    ScopeInfo::has_context_cells(scope_info.arrow()),
                );
                Self::set_is_hoisted_in_context(
                    script_scope as *mut Self,
                    ScopeInfo::is_hoisted_in_context(scope_info.arrow()),
                );
                (*script_scope).base.num_heap_slots = ScopeInfo::context_length(scope_info.arrow());
                Self::set_start_position(script_scope as *mut Self, ScopeInfo::start_position(scope_info.arrow()));
                Self::set_end_position(script_scope as *mut Self, ScopeInfo::end_position(scope_info.arrow()));
                // DCHECK(!scope_info->has_outer_scope_info());
                break;
            } else if matches!(ScopeInfo::scope_type(scope_info.arrow()), ScopeType::EVAL_SCOPE) {
                outer_scope = Zone::make_zone_scope_type::<DeclarationScope>(
                    zone,
                    zone,
                    ScopeType::EVAL_SCOPE,
                    ast_value_factory,
                    handle::<ScopeInfo, Tagged<ScopeInfo>>(scope_info, isolate),
                ) as *mut Self;
                if !script.base.is_null() && Script::has_eval_from_shared(script.arrow()) {
                    DeclarationScope::set_eval_position(
                        Self::as_declaration_scope_mut(outer_scope),
                        Script::eval_from_position(script.arrow()),
                    );
                    script = cast::<Script, HeapObject, _, Tagged<Script>>(SharedFunctionInfo::script(
                        Script::eval_from_shared(script.arrow()).arrow(),
                    ));
                    eval_outer_info = if Script::has_eval_from_scope_info(script.arrow()) {
                        cast::<ScopeInfo, Object, _, Tagged<ScopeInfo>>(Script::eval_from_scope_info(script.arrow()))
                    } else {
                        <Tagged<ScopeInfo>>::new()
                    };
                } else {
                    script = <Tagged<Script>>::new();
                    eval_outer_info = <Tagged<ScopeInfo>>::new();
                }
            } else if matches!(ScopeInfo::scope_type(scope_info.arrow()), ScopeType::WITH_SCOPE) {
                if ScopeInfo::is_debug_evaluate_scope(scope_info.arrow()) {
                    outer_scope = Zone::make_zone_scope_type::<DeclarationScope>(
                        zone,
                        zone,
                        ScopeType::FUNCTION_SCOPE,
                        ast_value_factory,
                        handle::<ScopeInfo, Tagged<ScopeInfo>>(scope_info, isolate),
                    ) as *mut Self;
                    Self::set_is_dynamic_scope(outer_scope, true);
                    has_debug_evaluate_scope = true;
                } else {
                    // For scope analysis, debug-evaluate is equivalent to a with scope.
                    outer_scope = Zone::make_zone_scope_type::<Self>(
                        zone,
                        zone,
                        ScopeType::WITH_SCOPE,
                        ast_value_factory,
                        handle::<ScopeInfo, Tagged<ScopeInfo>>(scope_info, isolate),
                    );
                }
            } else if matches!(ScopeInfo::scope_type(scope_info.arrow()), ScopeType::MODULE_SCOPE) {
                outer_scope = Zone::make_module_scope_scope_info(
                    zone,
                    handle::<ScopeInfo, Tagged<ScopeInfo>>(scope_info, isolate),
                    ast_value_factory,
                ) as *mut Self;
                if !parse_info.is_null() && has_debug_evaluate_scope {
                    ParseInfo::set_has_module_in_scope_chain(parse_info);
                }
            } else {
                // DCHECK_EQ(scope_info->scope_type(), CATCH_SCOPE);
                // DCHECK_EQ(scope_info->context_local_count(), 1);
                // DCHECK_EQ(scope_info->context_local_mode(0), VariableMode::Var);
                // DCHECK_EQ(scope_info->context_local_init_flag(0), CreatedInitialized);
                // DCHECK(scope_info->has_inlined_local_names());
                let name = ScopeInfo::context_inlined_local_name(scope_info.arrow(), 0);
                let maybe_assigned = ScopeInfo::context_local_maybe_assigned_flag(scope_info.arrow(), 0);
                outer_scope = Zone::make_scope_ast_raw_string(
                    zone,
                    zone,
                    AstValueFactory::get_string(
                        ast_value_factory,
                        name,
                        &rt::scoped(SharedStringAccessGuardIfNeeded::with_isolate(isolate)).0,
                    ),
                    maybe_assigned,
                    handle::<ScopeInfo, Tagged<ScopeInfo>>(scope_info, isolate),
                );
            }
            if matches!(deserialization_mode, DeserializationMode::ScopesOnly) {
                (*outer_scope).scope_info = Handle::null();
            }
            if !current_scope.is_null() {
                Self::add_inner_scope(outer_scope, current_scope);
            }
            (*outer_scope).num_heap_slots = ScopeInfo::context_length(scope_info.arrow());
            Self::set_start_position(outer_scope, ScopeInfo::start_position(scope_info.arrow()));
            Self::set_end_position(outer_scope, ScopeInfo::end_position(scope_info.arrow()));
            current_scope = outer_scope;
            if innermost_scope.is_null() {
                innermost_scope = current_scope;
            }
            scope_info = if ScopeInfo::has_outer_scope_info(scope_info.arrow()) {
                ScopeInfo::outer_scope_info_2(scope_info.arrow())
            } else {
                <Tagged<ScopeInfo>>::new()
            };
        }
        if matches!(deserialization_mode, DeserializationMode::IncludingVariables) {
            Self::set_script_scope_info(isolate, script_scope);
        }
        if innermost_scope.is_null() {
            return script_scope as *mut Self;
        }
        Self::add_inner_scope(script_scope as *mut Self, current_scope);
        innermost_scope
    }

    pub unsafe fn deserialize_scope_chain_local_isolate(
        isolate: *mut LocalIsolate,
        zone: *mut Zone,
        mut scope_info: Tagged<ScopeInfo>,
        script_scope: *mut DeclarationScope,
        ast_value_factory: *mut AstValueFactory,
        deserialization_mode: DeserializationMode,
        mut script: Tagged<Script>,
        mut eval_outer_info: Tagged<ScopeInfo>,
        parse_info: *mut ParseInfo,
    ) -> *mut Self {
        check_implies!(
            !parse_info.is_null() && (*ParseInfo::flags(parse_info)).is_toplevel(),
            (*ParseInfo::flags(parse_info)).is_eval(),
            c"parse_info != nullptr && parse_info->flags().is_toplevel() implies parse_info->flags().is_eval()"
        );
        // Reconstruct the outer scope chain from a closure's context chain.
        let mut current_scope: *mut Self = ptr::null_mut();
        let mut innermost_scope: *mut Self = ptr::null_mut();
        let mut outer_scope: *mut Self = ptr::null_mut();
        let mut has_debug_evaluate_scope = false;
        while !scope_info.base.is_null() {
            if scope_info.base.base.eq(eval_outer_info.base.base) {
                // This block handles the reconstruction of `eval` scopes during
                // deserialization. The `ScopeInfo` chain for `eval`'d code doesn't always
                // contain a scope for the `eval` call itself. We need to inject a
                // synthetic `EVAL_SCOPE` into the deserialized scope chain to represent
                // it.
                //
                // `eval_outer_info` holds the `ScopeInfo` of the scope *from which* the
                // `eval` was called. When the deserialization process (walking up the
                // `scope_info` chain) reaches this outer scope, we know it's time to
                // inject our synthetic `EVAL_SCOPE`.
                //
                // This also handles nested `evals`. After injecting a scope, `script` and
                // `eval_outer_info` are updated to point to the next outer `eval`'s
                // context, allowing us to correctly reconstruct the entire chain of
                // nested `eval` calls.
                //
                // Evals that do have a scope in the chain are handled below.
                let eval_scope = Zone::make_zone_scope_type::<DeclarationScope>(
                    zone,
                    zone,
                    ScopeType::EVAL_SCOPE,
                    ast_value_factory,
                    FactoryBase::empty_scope_info::<LocalIsolate>(
                        LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
                    ),
                );
                let position = Script::eval_from_position(script.arrow());
                Self::set_start_position(eval_scope as *mut Self, position);
                Self::set_end_position(eval_scope as *mut Self, position);
                DeclarationScope::set_eval_position(eval_scope, position);
                if !current_scope.is_null() {
                    Self::set_private_name_lookup_skips_outer_class(
                        eval_scope as *mut Self,
                        Self::private_name_lookup_skips_outer_class(current_scope),
                    );
                    Self::set_private_name_lookup_skips_outer_class(current_scope, false);
                    Self::add_inner_scope(eval_scope as *mut Self, current_scope);
                } else if !parse_info.is_null() {
                    Self::set_private_name_lookup_skips_outer_class(
                        eval_scope as *mut Self,
                        (*ParseInfo::flags(parse_info)).private_name_lookup_skips_outer_class(),
                    );
                }
                current_scope = eval_scope as *mut Self;
                if innermost_scope.is_null() {
                    innermost_scope = current_scope;
                }
                if Script::has_eval_from_shared(script.arrow()) {
                    script = cast::<Script, HeapObject, _, Tagged<Script>>(SharedFunctionInfo::script(
                        Script::eval_from_shared(script.arrow()).arrow(),
                    ));
                    eval_outer_info = if Script::has_eval_from_scope_info(script.arrow()) {
                        cast::<ScopeInfo, Object, _, Tagged<ScopeInfo>>(Script::eval_from_scope_info(script.arrow()))
                    } else {
                        <Tagged<ScopeInfo>>::new()
                    };
                } else {
                    script = <Tagged<Script>>::new();
                    eval_outer_info = <Tagged<ScopeInfo>>::new();
                }
                continue;
            }
            if matches!(ScopeInfo::scope_type(scope_info.arrow()), ScopeType::FUNCTION_SCOPE) {
                outer_scope = Zone::make_zone_scope_type::<DeclarationScope>(
                    zone,
                    zone,
                    ScopeType::FUNCTION_SCOPE,
                    ast_value_factory,
                    handle_local_isolate::<ScopeInfo, Tagged<ScopeInfo>>(scope_info, isolate),
                ) as *mut Self;
            } else if matches!(ScopeInfo::scope_type(scope_info.arrow()), ScopeType::CLASS_SCOPE) {
                outer_scope = Zone::make_class_scope_ptr(
                    zone,
                    isolate,
                    zone,
                    ast_value_factory,
                    handle_local_isolate::<ScopeInfo, Tagged<ScopeInfo>>(scope_info, isolate),
                ) as *mut Self;
            } else if matches!(ScopeInfo::scope_type(scope_info.arrow()), ScopeType::BLOCK_SCOPE) {
                if ScopeInfo::is_declaration_scope(scope_info.arrow()) {
                    outer_scope = Zone::make_zone_scope_type::<DeclarationScope>(
                        zone,
                        zone,
                        ScopeType::BLOCK_SCOPE,
                        ast_value_factory,
                        handle_local_isolate::<ScopeInfo, Tagged<ScopeInfo>>(scope_info, isolate),
                    ) as *mut Self;
                } else {
                    outer_scope = Zone::make_zone_scope_type::<Self>(
                        zone,
                        zone,
                        ScopeType::BLOCK_SCOPE,
                        ast_value_factory,
                        handle_local_isolate::<ScopeInfo, Tagged<ScopeInfo>>(scope_info, isolate),
                    );
                }
            } else if ScopeInfo::is_script_scope(scope_info.arrow()) {
                // If we reach a script scope, it's the outermost scope. Install the
                // scope info of this script context onto the existing script scope to
                // avoid nesting script scopes.
                if matches!(ScopeInfo::scope_type(scope_info.arrow()), ScopeType::REPL_MODE_SCOPE) {
                    DeclarationScope::switch_script_scope_to_repl_mode(script_scope);
                }
                if matches!(deserialization_mode, DeserializationMode::IncludingVariables) {
                    DeclarationScope::set_script_scope_info(
                        script_scope,
                        handle_local_isolate::<ScopeInfo, Tagged<ScopeInfo>>(scope_info, isolate),
                    );
                }
                Self::set_has_context_cells(
                    script_scope as *mut Self,
                    ScopeInfo::has_context_cells(scope_info.arrow()),
                );
                Self::set_is_hoisted_in_context(
                    script_scope as *mut Self,
                    ScopeInfo::is_hoisted_in_context(scope_info.arrow()),
                );
                (*script_scope).base.num_heap_slots = ScopeInfo::context_length(scope_info.arrow());
                Self::set_start_position(script_scope as *mut Self, ScopeInfo::start_position(scope_info.arrow()));
                Self::set_end_position(script_scope as *mut Self, ScopeInfo::end_position(scope_info.arrow()));
                // DCHECK(!scope_info->has_outer_scope_info());
                break;
            } else if matches!(ScopeInfo::scope_type(scope_info.arrow()), ScopeType::EVAL_SCOPE) {
                outer_scope = Zone::make_zone_scope_type::<DeclarationScope>(
                    zone,
                    zone,
                    ScopeType::EVAL_SCOPE,
                    ast_value_factory,
                    handle_local_isolate::<ScopeInfo, Tagged<ScopeInfo>>(scope_info, isolate),
                ) as *mut Self;
                if !script.base.is_null() && Script::has_eval_from_shared(script.arrow()) {
                    DeclarationScope::set_eval_position(
                        Self::as_declaration_scope_mut(outer_scope),
                        Script::eval_from_position(script.arrow()),
                    );
                    script = cast::<Script, HeapObject, _, Tagged<Script>>(SharedFunctionInfo::script(
                        Script::eval_from_shared(script.arrow()).arrow(),
                    ));
                    eval_outer_info = if Script::has_eval_from_scope_info(script.arrow()) {
                        cast::<ScopeInfo, Object, _, Tagged<ScopeInfo>>(Script::eval_from_scope_info(script.arrow()))
                    } else {
                        <Tagged<ScopeInfo>>::new()
                    };
                } else {
                    script = <Tagged<Script>>::new();
                    eval_outer_info = <Tagged<ScopeInfo>>::new();
                }
            } else if matches!(ScopeInfo::scope_type(scope_info.arrow()), ScopeType::WITH_SCOPE) {
                if ScopeInfo::is_debug_evaluate_scope(scope_info.arrow()) {
                    outer_scope = Zone::make_zone_scope_type::<DeclarationScope>(
                        zone,
                        zone,
                        ScopeType::FUNCTION_SCOPE,
                        ast_value_factory,
                        handle_local_isolate::<ScopeInfo, Tagged<ScopeInfo>>(scope_info, isolate),
                    ) as *mut Self;
                    Self::set_is_dynamic_scope(outer_scope, true);
                    has_debug_evaluate_scope = true;
                } else {
                    // For scope analysis, debug-evaluate is equivalent to a with scope.
                    outer_scope = Zone::make_zone_scope_type::<Self>(
                        zone,
                        zone,
                        ScopeType::WITH_SCOPE,
                        ast_value_factory,
                        handle_local_isolate::<ScopeInfo, Tagged<ScopeInfo>>(scope_info, isolate),
                    );
                }
            } else if matches!(ScopeInfo::scope_type(scope_info.arrow()), ScopeType::MODULE_SCOPE) {
                outer_scope = Zone::make_module_scope_scope_info(
                    zone,
                    handle_local_isolate::<ScopeInfo, Tagged<ScopeInfo>>(scope_info, isolate),
                    ast_value_factory,
                ) as *mut Self;
                if !parse_info.is_null() && has_debug_evaluate_scope {
                    ParseInfo::set_has_module_in_scope_chain(parse_info);
                }
            } else {
                // DCHECK_EQ(scope_info->scope_type(), CATCH_SCOPE);
                // DCHECK_EQ(scope_info->context_local_count(), 1);
                // DCHECK_EQ(scope_info->context_local_mode(0), VariableMode::Var);
                // DCHECK_EQ(scope_info->context_local_init_flag(0), CreatedInitialized);
                // DCHECK(scope_info->has_inlined_local_names());
                let name = ScopeInfo::context_inlined_local_name(scope_info.arrow(), 0);
                let maybe_assigned = ScopeInfo::context_local_maybe_assigned_flag(scope_info.arrow(), 0);
                {
                    rt::temp!(t, SharedStringAccessGuardIfNeeded);
                    SharedStringAccessGuardIfNeeded::construct(t.p(), isolate);
                    outer_scope = Zone::make_scope_ast_raw_string(
                        zone,
                        zone,
                        AstValueFactory::get_string(ast_value_factory, name, t.live()),
                        maybe_assigned,
                        handle_local_isolate::<ScopeInfo, Tagged<ScopeInfo>>(scope_info, isolate),
                    );
                }
            }
            if matches!(deserialization_mode, DeserializationMode::ScopesOnly) {
                (*outer_scope).scope_info = Handle::null();
            }
            if !current_scope.is_null() {
                Self::add_inner_scope(outer_scope, current_scope);
            }
            (*outer_scope).num_heap_slots = ScopeInfo::context_length(scope_info.arrow());
            Self::set_start_position(outer_scope, ScopeInfo::start_position(scope_info.arrow()));
            Self::set_end_position(outer_scope, ScopeInfo::end_position(scope_info.arrow()));
            current_scope = outer_scope;
            if innermost_scope.is_null() {
                innermost_scope = current_scope;
            }
            scope_info = if ScopeInfo::has_outer_scope_info(scope_info.arrow()) {
                ScopeInfo::outer_scope_info_2(scope_info.arrow())
            } else {
                <Tagged<ScopeInfo>>::new()
            };
        }
        if matches!(deserialization_mode, DeserializationMode::IncludingVariables) {
            Self::set_script_scope_info(isolate, script_scope);
        }
        if innermost_scope.is_null() {
            return script_scope as *mut Self;
        }
        Self::add_inner_scope(script_scope as *mut Self, current_scope);
        innermost_scope
    }
}

rt::forward!(Scope as DeserializeScopeChain<Isolate>: deserialize_scope_chain(isolate: *mut Isolate, zone: *mut Zone, scope_info: Tagged<ScopeInfo>, script_scope: *mut DeclarationScope, ast_value_factory: *mut AstValueFactory, deserialization_mode: DeserializationMode, script: Tagged<Script>, eval_outer_info: Tagged<ScopeInfo>, parse_info: *mut ParseInfo) -> *mut Self = Self::deserialize_scope_chain_isolate);
rt::forward!(Scope as DeserializeScopeChain<LocalIsolate>: deserialize_scope_chain(isolate: *mut LocalIsolate, zone: *mut Zone, scope_info: Tagged<ScopeInfo>, script_scope: *mut DeclarationScope, ast_value_factory: *mut AstValueFactory, deserialization_mode: DeserializationMode, script: Tagged<Script>, eval_outer_info: Tagged<ScopeInfo>, parse_info: *mut ParseInfo) -> *mut Self = Self::deserialize_scope_chain_local_isolate);

impl Scope {
    pub unsafe fn set_script_scope_info<IsolateT: Copy, T: Copy>(
        isolate: *mut IsolateT,
        script_scope: *mut DeclarationScope,
    ) where
        IsolateT: RootsTable + ast_value_factory::Factory<T>,
        FactoryBase<T>: factory_base::Isolate<IsolateT>,
    {
        if (*script_scope).base.scope_info.base.is_null() {
            DeclarationScope::set_script_scope_info(
                script_scope,
                FactoryBase::<T>::global_this_binding_scope_info::<IsolateT>(<IsolateT as ast_value_factory::Factory<
                    T,
                >>::factory(isolate)
                    as *mut FactoryBase<T>),
            );
        }
    }

    /// Use Scope::ForEach for depth first traversal of scopes.
    /// Before:
    /// void Scope::VisitRecursively() {
    ///   DoSomething();
    ///   for (Scope* s = inner_scope; s != nullptr; s = s->sibling) {
    ///     if (s->should_continue()) continue;
    ///     s->VisitRecursively();
    ///   }
    /// }
    ///
    /// After:
    /// void Scope::VisitIteratively() {
    ///   this->ForEach([](Scope* s) {
    ///      s->DoSomething();
    ///      return s->ShouldContinue() ? kContinue : kDescend;
    ///   });
    /// }
    #[inline(always)]
    pub unsafe fn for_each(this: *mut Self, callback: impl Fn(*mut Self) -> ScopeIteration + Copy) {
        let mut scope = this;
        loop {
            let iteration: ScopeIteration = callback(scope);
            // Try to descend into inner scopes first.
            if matches!(iteration, ScopeIteration::Descend) && !(*scope).inner_scope.is_null() {
                scope = (*scope).inner_scope;
            } else {
                // Find the next outer scope with a sibling.
                while (*scope).sibling.is_null() {
                    if scope == this {
                        return;
                    }
                    scope = (*scope).outer_scope;
                }
                if scope == this {
                    return;
                }
                scope = (*scope).sibling;
            }
        }
    }

    pub unsafe fn allocate_scope_infos_recursively<IsolateT: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        outer_scope: MaybeHandle<ScopeInfo>,
        scope_infos_to_reuse: *mut UnorderedMapScopeInfoHandle,
    ) where
        ScopeInfo: Create<IsolateT>,
    {
        // DCHECK(scope_info.is_null());
        let mut next_outer_scope = outer_scope;
        let it = UnorderedMapScopeInfoHandle::find_mut_2(scope_infos_to_reuse, &Self::unique_id_in_script(this));
        if !eq(it, UnorderedMapScopeInfoHandle::end_mut(scope_infos_to_reuse)) {
            (*this).scope_info = (*it.arrow()).second;
            // DCHECK(!scope_info.is_null());
            let _cmp =
                cmp_eq_impl_scope_type(ScopeInfo::scope_type((*this).scope_info.arrow().arrow()), (*this).scope_type);
            rt::check!(_cmp, v8_fatal, c"scope_info_->scope_type() == scope_type_");
            check_eq_4!(
                ScopeInfo::has_context((*this).scope_info.arrow().arrow()),
                Self::needs_context(this),
                c"scope_info_->HasContext() == NeedsContext()"
            );
            check_eq!(
                ScopeInfo::context_length((*this).scope_info.arrow().arrow()),
                (*this).num_heap_slots,
                c"scope_info_->ContextLength() == num_heap_slots_"
            );
            if Self::is_function_scope(this) {
                let function_scope = Self::as_declaration_scope_mut(this);
                check_eq_4!(
                    ScopeInfo::has_simple_parameters((*this).scope_info.arrow().arrow()),
                    DeclarationScope::has_simple_parameters(function_scope),
                    c"scope_info_->HasSimpleParameters() == function_scope->has_simple_parameters()"
                );
                check_eq!(
                    ScopeInfo::parameter_count((*this).scope_info.arrow().arrow()),
                    DeclarationScope::num_parameters(function_scope),
                    c"scope_info_->ParameterCount() == function_scope->num_parameters()"
                );
            }
        } else if Self::needs_scope_info(this) {
            (*this).scope_info = <ScopeInfo as Create<IsolateT>>::create(
                isolate,
                Self::zone(this),
                this,
                MaybeDirectHandle::from_maybe_handle(outer_scope),
            );
        }
        // The ScopeInfo chain mirrors the context chain, so we only link to the
        // next outer scope that needs a context.
        if Self::needs_context(this) {
            next_outer_scope = MaybeHandle::<ScopeInfo>::from_handle((*this).scope_info);
        }
        // Allocate ScopeInfos for inner scopes.
        let mut scope = (*this).inner_scope;
        while !scope.is_null() {
            if !Self::needs_context(this) {
                Self::set_is_hoisted_in_context(scope, Self::is_hoisted_in_context(this));
            }
            if !Self::is_function_scope(scope)
                || DeclarationScope::should_eager_compile(Self::as_declaration_scope_mut(scope))
            {
                Self::allocate_scope_infos_recursively(scope, isolate, next_outer_scope, scope_infos_to_reuse);
            } else {
                let scope_it =
                    UnorderedMapScopeInfoHandle::find_mut_2(scope_infos_to_reuse, &Self::unique_id_in_script(scope));
                if !eq(scope_it, UnorderedMapScopeInfoHandle::end_mut(scope_infos_to_reuse)) {
                    (*scope).scope_info = (*scope_it.arrow()).second;
                }
            }
            scope = (*scope).sibling;
        }
    }

    pub unsafe fn as_declaration_scope_mut(this: *mut Self) -> *mut DeclarationScope {
        // Here and below: if an attacker corrupts the in-sandox SFI::unique_id or
        // fields of a Script object, we can get confused about which type of scope
        // we're operating on. These CHECKs defend against that.
        sbxcheck!(Self::is_declaration_scope(this), c"is_declaration_scope()");
        this as *mut DeclarationScope
    }

    pub unsafe fn as_declaration_scope(this: *const Self) -> *const DeclarationScope {
        sbxcheck!(Self::is_declaration_scope(this), c"is_declaration_scope()");
        this as *const DeclarationScope
    }

    pub unsafe fn as_module_scope_mut(this: *mut Self) -> *mut ModuleScope {
        sbxcheck!(Self::is_module_scope(this), c"is_module_scope()");
        this as *mut ModuleScope
    }

    pub unsafe fn as_module_scope(this: *const Self) -> *const ModuleScope {
        sbxcheck!(Self::is_module_scope(this), c"is_module_scope()");
        this as *const ModuleScope
    }

    pub unsafe fn as_class_scope_mut(this: *mut Self) -> *mut ClassScope {
        sbxcheck!(Self::is_class_scope(this), c"is_class_scope()");
        this as *mut ClassScope
    }

    pub unsafe fn as_class_scope(this: *const Self) -> *const ClassScope {
        sbxcheck!(Self::is_class_scope(this), c"is_class_scope()");
        this as *const ClassScope
    }
}

impl DeclarationScope {
    pub unsafe fn declare_sloppy_block_function(
        this: *mut Self,
        sloppy_block_function: *mut SloppyBlockFunctionStatement,
    ) {
        ThreadedListBase::add(&raw mut (*this).sloppy_block_functions, sloppy_block_function);
    }
}

/// Whether {var}, a binding in {scope}, conflicts with a var declaration of the
/// same name in {scope} or an inner scope. Besides lexical bindings, this is the
/// case for the implicit 'arguments' binding in the parameter scope of a
/// function with non-simple parameters: it has Var mode, but var declarations
/// in direct eval inside parameter initializers conflict with it.
pub unsafe fn conflicts_with_var_declaration(scope: *mut Scope, var: *mut Variable) -> bool {
    if is_lexical_variable_mode(Variable::mode(var)) {
        return true;
    }
    if matches!(Variable::mode(var), VariableMode::Var)
        && Scope::is_function_scope(scope)
        && !DeclarationScope::has_simple_parameters(Scope::as_declaration_scope_mut(scope))
    {
        // Formal parameters were made lexical by make_parameters_non_simple and
        // body-level vars live in the inner var block scope.
        rt::dcheck!(AstRawString::is_one_byte_equal_to(Variable::raw_name(var), c"arguments".as_ptr()));
        return true;
    }
    false
}

impl DeclarationScope {
    /// Go through sloppy_block_functions and hoist those (into this scope)
    /// which should be hoisted.
    pub unsafe fn hoist_sloppy_block_functions(this: *mut Self, factory: *mut AstNodeFactory) {
        rt::dcheck!(is_sloppy(Scope::language_mode(this as *const Scope)));
        rt::dcheck!(
            Scope::is_function_scope(this as *const Scope)
                || Scope::is_eval_scope(this as *const Scope)
                || Scope::is_script_scope(this as *const Scope)
                || (Scope::is_block_scope(this as *const Scope)
                    && Scope::is_function_scope(Scope::outer_scope(this as *const Scope)))
        );
        // DCHECK(has_simple_parameters() || is_block_scope() || is_being_lazily_parsed);
        // DCHECK_EQ(factory == nullptr, is_being_lazily_parsed);
        if ThreadedListBase::is_empty(&raw const (*this).sloppy_block_functions) {
            return;
        }
        // In case of complex parameters the current scope is the body scope and the
        // parameters are stored in the outer scope.
        let parameter_scope: *mut Scope = if Scope::has_simple_parameters(this as *mut Scope) {
            this as *mut Scope
        } else {
            (*this).base.outer_scope
        };
        rt::dcheck!(
            Scope::is_function_scope(parameter_scope)
                || Scope::is_eval_scope(this as *const Scope)
                || Scope::is_script_scope(this as *const Scope)
        );
        let decl_scope = Scope::get_non_eval_declaration_scope(this as *mut Scope);
        let outer_scope = Scope::outer_scope(decl_scope as *const Scope);
        // For each variable which is used as a function declaration in a sloppy
        // block,
        let mut begin = ThreadedListBase::begin_mut(&raw mut (*this).sloppy_block_functions);
        let end = ThreadedListBase::end_mut(&raw mut (*this).sloppy_block_functions);
        while !begin.eq(end) {
            'next: {
                let sloppy_block_function = *ThreadedListBaseIterator::deref(&raw mut begin);
                let name = SloppyBlockFunctionStatement::name(sloppy_block_function);
                // If the variable wouldn't conflict with a lexical declaration
                // or parameter,

                // Check if there's a conflict with a parameter.
                let maybe_parameter = Scope::lookup_local(parameter_scope, name);
                if !maybe_parameter.is_null() && Variable::is_parameter_2(maybe_parameter) {
                    break 'next;
                }
                // Check if there's a conflict with a lexical declaration
                let mut query_scope = Scope::outer_scope(SloppyBlockFunctionStatement::scope(sloppy_block_function));
                let mut should_hoist = true;
                // It is not sufficient to just do a Lookup on query_scope: for
                // example, that does not prevent hoisting of the function in
                // `{ let e; try {} catch (e) { function e(){} } }`
                //
                // Don't use a generic cache scope, as the cache scope would be the outer
                // scope and we terminate the iteration there anyway.
                loop {
                    let mut var = Scope::lookup_in_scope_or_scope_info(query_scope, name, query_scope);
                    if !var.is_null()
                        && conflicts_with_var_declaration(query_scope, var)
                        && !Variable::is_sloppy_block_function(var)
                    {
                        should_hoist = false;
                        break;
                    }
                    query_scope = Scope::outer_scope(query_scope);
                    if query_scope == outer_scope {
                        break;
                    }
                }
                if !should_hoist {
                    break 'next;
                }
                let var: *mut Variable;
                if !factory.is_null() {
                    // DCHECK(!is_being_lazily_parsed);
                    let pos = (*sloppy_block_function).base.base.position();
                    let mut ok = true;
                    let mut was_added = false;
                    let declaration = AstNodeFactory::new_variable_declaration(factory, pos);
                    // Based on the preceding checks, it doesn't matter what we pass as
                    // sloppy_mode_block_scope_function_redefinition.
                    //
                    // This synthesized var for Annex B functions-in-block (FiB) may be
                    // declared multiple times for the same var scope, such as in the case of
                    // shadowed functions-in-block like the following:
                    //
                    // {
                    //    function f() {}
                    //    { function f() {} }
                    // }
                    //
                    // Redeclarations for vars do not create new bindings, but the
                    // redeclarations' initializers are still run. That is, shadowed FiB will
                    // result in multiple assignments to the same synthesized var.
                    var = Scope::declare_variable(
                        this as *mut Scope,
                        declaration as *mut Declaration,
                        name,
                        pos,
                        VariableMode::Var,
                        VariableKind::NORMAL_VARIABLE,
                        Variable::default_initialization_flag(VariableMode::Var),
                        &raw mut was_added,
                        ptr::null_mut(),
                        &raw mut ok,
                    );
                    rt::dcheck!(ok);
                    let source = AstNodeFactory::new_variable_proxy(
                        factory,
                        SloppyBlockFunctionStatement::var(sloppy_block_function),
                        NO_SOURCE_POSITION,
                    );
                    let target = AstNodeFactory::new_variable_proxy(factory, var, NO_SOURCE_POSITION);
                    let assignment = AstNodeFactory::new_assignment(
                        factory,
                        SloppyBlockFunctionStatement::init(sloppy_block_function),
                        target as *mut Expression,
                        source as *mut Expression,
                        pos,
                    );
                    Assignment::set_lookup_hoisting_mode(assignment, LookupHoistingMode::LegacySloppy);
                    let statement =
                        AstNodeFactory::new_expression_statement(factory, assignment as *mut Expression, pos)
                            as *mut Statement;
                    SloppyBlockFunctionStatement::set_statement(sloppy_block_function, statement);
                } else {
                    // DCHECK(is_being_lazily_parsed);
                    let mut was_added = false;
                    var = Scope::declare_variable_name(
                        this as *mut Scope,
                        name,
                        VariableMode::Var,
                        &raw mut was_added,
                        VariableKind::NORMAL_VARIABLE,
                    );
                }
                if matches!(SloppyBlockFunctionStatement::init(sloppy_block_function), TokenValue::Assign) {
                    Variable::set_maybe_assigned_2(var);
                }
            }
            ThreadedListBaseIterator::inc(&raw mut begin);
        }
    }

    /// Compute top scope and allocate variables. For lazy compilation the top
    /// scope only contains the single lazily compiled function, so this
    /// doesn't re-allocate variables repeatedly.
    ///
    /// Returns false if private names can not be resolved and
    /// ParseInfo's pending_error_handler will be populated with an
    /// error. Otherwise, returns true.
    pub unsafe fn analyze(info: *mut ParseInfo) -> bool {
        rt::dcheck!(!ParseInfo::literal(info).is_null());
        let scope = FunctionLiteral::scope(ParseInfo::literal(info));
        let mut allow_deref = optional::<AllowHandleDereference>::new();
        if Scope::is_eval_scope(scope as *const Scope) && is_sloppy(Scope::language_mode(scope as *const Scope)) {
            let mut factory = AstNodeFactory::new(ParseInfo::ast_value_factory(info), ParseInfo::zone(info));
            Self::hoist_sloppy_block_functions(scope, &raw mut factory);
            Scope::remove_dynamic(scope as *mut Scope);
        }
        // We are compiling one of four cases:
        // 1) top-level code,
        // 2) a function/eval/module on the top-level
        // 4) a class member initializer function scope
        // 3) 4 function/eval in a scope that was already resolved.
        // DCHECK(scope->is_script_scope() || scope->outer_scope()->is_script_scope() ||
        //     scope->outer_scope()->already_resolved);
        // The outer scope is never lazy.
        Self::set_should_eager_compile(scope);
        if Scope::must_use_preparsed_scope_data(scope as *const Scope) {
            rt::dcheck!(matches!((*scope).base.scope_type, ScopeType::FUNCTION_SCOPE));
            optional::emplace_0_3(&raw mut allow_deref);
            ConsumedPreparseData::restore_scope_allocation_data(
                ParseInfo::consumed_preparse_data(info),
                scope,
                ParseInfo::ast_value_factory(info),
                ParseInfo::zone(info),
            );
        }
        if !Self::allocate_variables(scope, info) {
            return false;
        }
        Scope::rewrite_repl_global_variables(scope as *mut Scope);
        true
    }

    pub unsafe fn declare_this(this: *mut Self, ast_value_factory: *mut AstValueFactory) {
        rt::dcheck!(Self::has_this_declaration(this));
        let derived_constructor = is_derived_constructor((*this).function_kind);
        (*this).receiver = Zone::make(
            Scope::zone(this as *const Scope),
            Variable::new(
                this as *mut Scope,
                AstValueFactory::this_string(ast_value_factory),
                if derived_constructor { VariableMode::Const } else { VariableMode::Var },
                VariableKind::THIS_VARIABLE,
                if derived_constructor {
                    InitializationFlag::NeedsInitialization
                } else {
                    InitializationFlag::CreatedInitialized
                },
                MaybeAssignedFlag::NotAssigned,
                IsStaticFlag::NotStatic,
            ),
        );
        // Derived constructors have hole checks when calling super. Mark the 'this'
        // variable as having hole initialization forced so that TDZ elision analysis
        // applies and numbers the variable.
        if derived_constructor {
            Variable::force_hole_initialization(
                (*this).receiver,
                ForceHoleInitializationFlag::HasHoleCheckUseInUnknownScope,
            );
        }
        ThreadedListBase::add(&raw mut (*this).base.locals, (*this).receiver);
    }

    pub unsafe fn declare_arguments(this: *mut Self, ast_value_factory: *mut AstValueFactory) {
        rt::dcheck!(Scope::is_function_scope(this as *const Scope));
        rt::dcheck!(!Self::is_arrow_scope(this));
        // Because when arguments is not nullptr, we already declared
        // "arguments exotic object" to add it into parameters before
        // impl()->insert_shadowing_var_binding_initializers, so here
        // only declare "arguments exotic object" when arguments
        // is nullptr
        if !(*this).arguments.is_null() {
            return;
        }
        // Declare 'arguments' variable which exists in all non arrow functions.  Note
        // that it might never be accessed, in which case it won't be allocated during
        // variable allocation.
        let mut was_added = false;
        (*this).arguments = Scope::declare(
            this as *mut Scope,
            Scope::zone(this as *const Scope),
            AstValueFactory::arguments_string(ast_value_factory),
            VariableMode::Var,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            &raw mut was_added,
        );
        // According to https://tc39.es/ecma262/#sec-functiondeclarationinstantiation
        // step 18 we should set argumentsObjectNeeded to false if has lexical
        // declared arguments only when hasParameterExpressions is false
        if !was_added {
            if is_lexical_variable_mode(Variable::mode((*this).arguments)) && Self::has_simple_parameters(this) {
                // Check if there's lexically declared variable named arguments to avoid
                // redeclaration. See
                // https://tc39.es/ecma262/#sec-functiondeclarationinstantiation, step 20.
                (*this).arguments = ptr::null_mut();
            } else {
                Variable::set_maybe_assigned_2((*this).arguments);
            }
        }
    }

    pub unsafe fn declare_default_function_variables(this: *mut Self, ast_value_factory: *mut AstValueFactory) {
        rt::dcheck!(Scope::is_function_scope(this as *const Scope));
        rt::dcheck!(!Self::is_arrow_scope(this));
        Self::declare_this(this, ast_value_factory);
        let mut was_added = false;
        (*this).new_target = Scope::declare(
            this as *mut Scope,
            Scope::zone(this as *const Scope),
            AstValueFactory::dot_new_target_string(ast_value_factory),
            VariableMode::Const,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            &raw mut was_added,
        );
        rt::dcheck!(was_added);
        if is_concise_method((*this).function_kind)
            || is_class_constructor((*this).function_kind)
            || is_accessor_function((*this).function_kind)
        {
            (*Self::ensure_rare_data(this)).this_function = Scope::declare(
                this as *mut Scope,
                Scope::zone(this as *const Scope),
                AstValueFactory::dot_this_function_string(ast_value_factory),
                VariableMode::Const,
                VariableKind::NORMAL_VARIABLE,
                InitializationFlag::CreatedInitialized,
                MaybeAssignedFlag::NotAssigned,
                &raw mut was_added,
            );
            rt::dcheck!(was_added);
        }
    }

    /// Declare the function variable for a function literal. This variable
    /// is in an intermediate scope between this function scope and the
    /// outer scope. Only possible for function scopes; at most one variable.
    ///
    /// This function needs to be called after all other variables have been
    /// declared in the scope. It will add a variable for {name} to {variables};
    /// either the function variable itself, or a non-local in case the function
    /// calls sloppy eval.
    pub unsafe fn declare_function_var(
        this: *mut Self,
        name: *const AstRawString,
        mut cache: *mut Scope,
    ) -> *mut Variable {
        rt::dcheck!(Scope::is_function_scope(this as *const Scope));
        if cache.is_null() {
            rt::dcheck!((*this).function.is_null());
            cache = this as *mut Scope;
        }
        rt::dcheck!(Scope::is_outer_scope_of(this as *const Scope, cache));
        rt::dcheck!(VariableMap::lookup(&raw mut (*cache).variables, name).is_null());
        if (*this).function.is_null() {
            let kind: VariableKind = if is_sloppy(Scope::language_mode(this as *const Scope)) {
                VariableKind::SLOPPY_FUNCTION_NAME_VARIABLE
            } else {
                VariableKind::NORMAL_VARIABLE
            };
            (*this).function = Zone::make(
                Scope::zone(this as *const Scope),
                Variable::new(
                    this as *mut Scope,
                    name,
                    VariableMode::Const,
                    kind,
                    InitializationFlag::CreatedInitialized,
                    MaybeAssignedFlag::NotAssigned,
                    IsStaticFlag::NotStatic,
                ),
            );
        }
        if Self::sloppy_eval_can_extend_vars(this) {
            Scope::non_local(cache, name, VariableMode::Dynamic);
        } else {
            VariableMap::add(&raw mut (*cache).variables, (*this).function);
        }
        (*this).function
    }

    /// Declare some special internal variables which must be accessible to
    /// Ignition without ScopeInfo.
    pub unsafe fn declare_generator_object_var(this: *mut Self, name: *const AstRawString) -> *mut Variable {
        rt::dcheck!(
            Scope::is_function_scope(this as *const Scope)
                || Scope::is_module_scope(this as *const Scope)
                || Scope::is_repl_mode_scope(this as *const Scope)
        );
        rt::dcheck!(Self::generator_object_var(this).is_null());
        let v = Scope::new_temporary_with_maybe_assigned(this as *mut Scope, name, MaybeAssignedFlag::NotAssigned);
        let p = &raw mut (*Self::ensure_rare_data(this)).generator_object;
        *p = v;
        let result = *p;
        Variable::set_is_used(result);
        result
    }
}

impl Scope {
    /// Checks if the block scope is redundant, i.e. it does not contain any
    /// block scoped declarations. In that case it is removed from the scope
    /// tree and its children are reparented.
    pub unsafe fn finalize_block_scope(this: *mut Self) -> *mut Self {
        rt::dcheck!(Self::is_block_scope(this));
        if TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::occupancy(
            &raw const (*this).variables.base.base,
        ) > 0
            || (Self::is_declaration_scope(this)
                && DeclarationScope::sloppy_eval_can_extend_vars(Self::as_declaration_scope_mut(this)))
        {
            return this;
        }
        rt::dcheck!(!Self::is_class_scope(this));
        // Remove this scope from outer scope.
        Self::remove_inner_scope(Self::outer_scope(this), this);
        // Reparent inner scopes.
        if !(*this).inner_scope.is_null() {
            let mut scope = (*this).inner_scope;
            loop {
                (*scope).outer_scope = Self::outer_scope(this);
                if Self::private_name_lookup_skips_outer_class(this) {
                    Self::set_private_name_lookup_skips_outer_class(scope, true);
                    DeclarationScope::record_needs_private_name_context_chain_recalc(Self::get_closure_scope_mut(
                        scope,
                    ));
                }
                if Self::is_function_scope(scope) {
                    Self::set_is_hoisted_in_context(scope, false);
                }
                if (*scope).sibling.is_null() {
                    break;
                }
                scope = (*scope).sibling;
            }
            (*scope).sibling = (*Self::outer_scope(this)).inner_scope;
            (*Self::outer_scope(this)).inner_scope = (*this).inner_scope;
            (*this).inner_scope = ptr::null_mut();
        }
        // Move unresolved variables
        if !UnresolvedList::is_empty(&raw const (*this).unresolved_list) {
            UnresolvedList::append(
                &raw mut (*Self::outer_scope(this)).unresolved_list,
                &raw mut (*this).unresolved_list,
            );
            UnresolvedList::clear(&raw mut (*this).unresolved_list);
        }
        if Self::inner_scope_calls_eval(this) {
            Self::set_inner_scope_calls_eval(Self::outer_scope(this), true);
        }
        // No need to propagate sloppy_eval_can_extend_vars, since if it was relevant
        // to this scope we would have had to bail out at the top.
        rt::dcheck!(
            !Self::is_declaration_scope(this)
                || !DeclarationScope::sloppy_eval_can_extend_vars(Self::as_declaration_scope_mut(this))
        );
        // This block does not need a context.
        rt::dcheck!(0 == (*this).num_heap_slots);
        ptr::null_mut()
    }
}

impl DeclarationScope {
    /// Adds a local variable in this scope's locals list. This is for adjusting
    /// the scope of temporaries and do-expression vars when desugaring parameter
    /// initializers.
    pub unsafe fn add_local(this: *mut Self, var: *mut Variable) {
        // DCHECK(!already_resolved);
        // Temporaries are only placed in ClosureScopes.
        rt::dcheck!(Scope::get_closure_scope_mut(this as *mut Scope) == this);
        ThreadedListBase::add(&raw mut (*this).base.locals, var);
    }
}

impl ScopeSnapshot {
    pub unsafe fn reparent(this: *mut Self, new_parent: *mut DeclarationScope) {
        rt::dcheck!(new_parent as *mut Scope == (*(*this).outer_scope).inner_scope);
        rt::dcheck!((*new_parent).base.outer_scope == (*this).outer_scope);
        rt::dcheck!(new_parent == Scope::get_closure_scope_mut(new_parent as *mut Scope));
        rt::dcheck!((*new_parent).base.inner_scope.is_null());
        // DCHECK(new_parent->unresolved_list.is_empty());
        let mut inner_scope = (*new_parent).base.sibling;
        if inner_scope != (*this).top_inner_scope {
            while Scope::sibling(inner_scope) != (*this).top_inner_scope {
                (*inner_scope).outer_scope = new_parent as *mut Scope;
                Scope::set_private_name_lookup_skips_outer_class(inner_scope, false);
                if Scope::inner_scope_calls_eval(inner_scope) {
                    Scope::set_inner_scope_calls_eval(new_parent as *mut Scope, true);
                }
                rt::dcheck!(inner_scope != new_parent as *mut Scope);
                inner_scope = Scope::sibling(inner_scope);
            }
            (*inner_scope).outer_scope = new_parent as *mut Scope;
            Scope::set_private_name_lookup_skips_outer_class(inner_scope, false);
            if Scope::inner_scope_calls_eval(inner_scope) {
                Scope::set_inner_scope_calls_eval(new_parent as *mut Scope, true);
            }
            (*new_parent).base.inner_scope = (*new_parent).base.sibling;
            (*inner_scope).sibling = ptr::null_mut();
            // Reset the sibling rather than the inner_scope since we
            // want to keep new_parent there.
            (*new_parent).base.sibling = (*this).top_inner_scope;
        }
        UnresolvedList::move_tail(
            &raw mut (*new_parent).base.unresolved_list,
            &raw mut (*(*this).outer_scope).unresolved_list,
            (*this).top_unresolved,
        );
        // Move temporaries allocated for complex parameter initializers.
        let outer_closure = Scope::get_closure_scope_mut((*this).outer_scope);
        let mut it = (*this).top_local;
        while !{
            let a = ThreadedListBase::end_mut(Scope::locals(outer_closure as *mut Scope));
            it.eq(a)
        } {
            let local = *ThreadedListBaseIterator::deref(&raw mut it);
            rt::dcheck!(matches!(Variable::mode(local), VariableMode::Temporary));
            rt::dcheck!(Variable::scope(local) == Scope::get_closure_scope_mut(Variable::scope(local)) as *mut Scope);
            rt::dcheck!(Variable::scope(local) != new_parent as *mut Scope);
            Variable::set_scope(local, new_parent as *mut Scope);
            ThreadedListBaseIterator::inc(&raw mut it);
        }
        ThreadedListBase::move_tail(
            &raw mut (*new_parent).base.locals,
            Scope::locals(outer_closure as *mut Scope),
            (*this).top_local,
        );
        ThreadedListBase::rewind(&raw mut (*outer_closure).base.locals, (*this).top_local);
        // Move eval calls since Snapshot's creation into new_parent.
        if Scope::calls_eval((*this).outer_scope) {
            Scope::record_eval_call(new_parent as *mut Scope);
            Scope::set_calls_eval((*this).outer_scope, false);
            Scope::set_calls_eval((*this).declaration_scope, false);
            Scope::set_sloppy_eval_can_extend_vars((*this).declaration_scope, false);
            Scope::set_is_dynamic_scope((*this).declaration_scope, false);
        }
    }
}

impl Scope {
    pub unsafe fn lookup_in_scope_info(this: *mut Self, name: *const AstRawString, cache: *mut Self) -> *mut Variable {
        rt::dcheck!(!(*this).scope_info.base.is_null());
        rt::dcheck!(Self::is_outer_scope_of(this, cache));
        rt::dcheck!(VariableMap::lookup(&raw mut (*cache).variables, name).is_null());
        let tagged_name = <Tagged<String>>::from_tagged(AstRawString::string(name).deref());
        let scope_info = (*this).scope_info.deref();
        // The Scope is backed up by ScopeInfo. This means it cannot operate in a
        // heap-independent mode, and all strings must be internalized immediately. So
        // it's ok to get the Handle<String> here.
        let mut location = VariableLocation::UNALLOCATED;
        let mut lookup_result = rt::room!(VariableLookupResult);
        lookup_result.initializer_position = NO_SOURCE_POSITION;
        location = VariableLocation::CONTEXT;
        let mut index =
            ScopeInfo::context_slot_index_with_lookup_result(scope_info.arrow(), tagged_name, &raw mut lookup_result);
        let mut found = index >= 0;
        if !found && Self::is_module_scope(this) {
            location = VariableLocation::MODULE;
            index = ScopeInfo::module_index(
                scope_info.arrow(),
                tagged_name,
                &raw mut lookup_result.mode,
                &raw mut lookup_result.init_flag,
                &raw mut lookup_result.maybe_assigned_flag,
                &raw mut lookup_result.initializer_position,
            );
            found = index != 0;
        }
        if !found {
            index = ScopeInfo::function_context_slot_index_with_name(scope_info.arrow(), tagged_name);
            if index < 0 {
                // Nowhere found.
                return ptr::null_mut();
            }
            let var = DeclarationScope::declare_function_var(Self::as_declaration_scope_mut(this), name, cache);
            rt::dcheck!(matches!(Variable::mode(var), VariableMode::Const));
            Variable::allocate_to(var, VariableLocation::CONTEXT, index);
            return VariableMap::lookup(&raw mut (*cache).variables, name);
        }
        // DCHECK_NE(index, scope_info->receiver_context_slot_index());
        if !Self::is_module_scope(this) {}
        if Self::is_class_scope(this) && ScopeInfo::has_saved_class_variable(scope_info.arrow()) {
            let pair { first: class_name, second: class_index } = ScopeInfo::saved_class_variable(scope_info.arrow());
            if class_name.base.base.eq(tagged_name.base.base) {
                VariableMap::add(
                    &raw mut (*cache).variables,
                    ClassScope::class_variable(Self::as_class_scope_mut(this)),
                );
                return ClassScope::class_variable(Self::as_class_scope_mut(this));
            }
        }
        let mut was_added = false;
        let var = VariableMap::declare(
            &raw mut (*cache).variables,
            Self::zone(this),
            this,
            name,
            lookup_result.mode,
            VariableKind::NORMAL_VARIABLE,
            lookup_result.init_flag,
            lookup_result.maybe_assigned_flag,
            IsStaticFlag::NotStatic,
            &raw mut was_added,
        );
        rt::dcheck!(was_added);
        Variable::allocate_to(var, location, index);
        Variable::set_initializer_position(var, lookup_result.initializer_position);
        var
    }
}

impl DeclarationScope {
    /// Declare a parameter in this scope.  When there are duplicated
    /// parameters the rightmost one 'wins'.  However, the implementation
    /// expects all parameters to be declared and from left to right.
    pub unsafe fn declare_parameter(
        this: *mut Self,
        name: *const AstRawString,
        mode: VariableMode,
        is_optional: bool,
        is_rest: bool,
        ast_value_factory: *mut AstValueFactory,
        position: i32,
    ) -> *mut Variable {
        // DCHECK(!already_resolved);
        rt::dcheck!(Scope::is_function_scope(this as *const Scope) || Scope::is_module_scope(this as *const Scope));
        rt::dcheck!(!Self::has_rest(this));
        rt::dcheck!(!is_optional || !is_rest);
        // DCHECK(!is_being_lazily_parsed);
        rt::dcheck!(!Self::was_lazily_parsed(this));
        let var: *mut Variable = if matches!(mode, VariableMode::Temporary) {
            Scope::new_temporary(this as *mut Scope, name)
        } else {
            Scope::lookup_local(this as *mut Scope, name)
        };
        Self::set_has_rest(this, is_rest);
        Variable::set_initializer_position(var, position);
        ZoneList::add_2(&raw mut (*this).params, var, Scope::zone(this as *const Scope));
        if !is_rest {
            (*this).num_parameters = (*this).num_parameters.wrapping_add(1);
        }
        if name == AstValueFactory::arguments_string(ast_value_factory) {
            Self::set_has_arguments_parameter(this, true);
        }
        var
    }

    /// Makes sure that num_parameters and has_rest is correct for the preparser.
    pub unsafe fn record_parameter(this: *mut Self, is_rest: bool) {
        // DCHECK(!already_resolved);
        rt::dcheck!(Scope::is_function_scope(this as *const Scope) || Scope::is_module_scope(this as *const Scope));
        // DCHECK(is_being_lazily_parsed);
        rt::dcheck!(!Self::has_rest(this));
        Self::set_has_rest(this, is_rest);
        if !is_rest {
            (*this).num_parameters = (*this).num_parameters.wrapping_add(1);
        }
    }
}

impl Scope {
    /// Declare a local variable in this scope. If the variable has been
    /// declared before, the previously declared variable is returned.
    pub unsafe fn declare_local(
        this: *mut Self,
        name: *const AstRawString,
        mode: VariableMode,
        kind: VariableKind,
        was_added: *mut bool,
        init_flag: InitializationFlag,
    ) -> *mut Variable {
        // DCHECK(!already_resolved);
        // Private methods should be declared with ClassScope::declare_private_name()
        rt::dcheck!(!is_private_method_or_accessor_variable_mode(mode));
        // This function handles VariableMode::Var, VariableMode::Let,
        // VariableMode::kConst, VariableMode::Using, and VariableMode::AwaitUsing
        // modes. VariableMode::Dynamic variables are introduced during variable
        // allocation, and VariableMode::Temporary variables are allocated via
        // new_temporary().
        rt::dcheck!(is_declared_variable_mode(mode));
        // DCHECK_IMPLIES(get_declaration_scope()->is_being_lazily_parsed(), mode == VariableMode::Var || mode ==
        //     VariableMode::Let || mode == VariableMode::kConst || mode == VariableMode::Using || mode ==
        //     VariableMode::AwaitUsing);
        rt::dcheck!(!DeclarationScope::was_lazily_parsed(Self::get_declaration_scope(this)));
        let var = Self::declare(
            this,
            Self::zone(this),
            name,
            mode,
            kind,
            init_flag,
            MaybeAssignedFlag::NotAssigned,
            was_added,
        );
        var
    }

    pub unsafe fn declare_variable(
        this: *mut Self,
        declaration: *mut Declaration,
        name: *const AstRawString,
        pos: i32,
        mode: VariableMode,
        kind: VariableKind,
        init: InitializationFlag,
        was_added: *mut bool,
        sloppy_mode_block_scope_function_redefinition: *mut bool,
        ok: *mut bool,
    ) -> *mut Variable {
        // Private methods should be declared with ClassScope::declare_private_name()
        rt::dcheck!(!is_private_method_or_accessor_variable_mode(mode));
        rt::dcheck!(is_declared_variable_mode(mode));
        // DCHECK(!already_resolved);
        // DCHECK(!get_declaration_scope()->is_being_lazily_parsed());
        rt::dcheck!(!DeclarationScope::was_lazily_parsed(Self::get_declaration_scope(this)));
        if matches!(mode, VariableMode::Var) && !Self::is_declaration_scope(this) {
            return Self::declare_variable(
                Self::get_declaration_scope(this) as *mut Self,
                declaration,
                name,
                pos,
                mode,
                kind,
                init,
                was_added,
                sloppy_mode_block_scope_function_redefinition,
                ok,
            );
        }
        rt::dcheck!(!Self::is_catch_scope(this));
        rt::dcheck!(!Self::is_with_scope(this));
        rt::dcheck!(Self::is_declaration_scope(this) || (is_lexical_variable_mode(mode) && Self::is_block_scope(this)));
        rt::dcheck!(!name.is_null());
        let mut var = Self::lookup_local(this, name);
        // Declare the variable in the declaration scope.
        *was_added = var.is_null();
        if *was_added {
            if Self::is_eval_scope(this) && is_sloppy(Self::language_mode(this)) && matches!(mode, VariableMode::Var) {
                // In a var binding in a sloppy direct eval, pollute the enclosing scope
                // with this new binding by doing the following:
                // The proxy is bound to a lookup variable to force a dynamic declaration
                // using the DeclareEvalVar or DeclareEvalFunction runtime functions.
                rt::dcheck!(matches!(kind, VariableKind::NORMAL_VARIABLE));
                var = Self::non_local(this, name, VariableMode::Dynamic);
                // Mark the var as used in case anyone outside the eval wants to use it.
                Variable::set_is_used(var);
            } else {
                // Declare the name.
                var = Self::declare_local(this, name, mode, kind, was_added, init);
                rt::dcheck!(*was_added);
            }
        } else {
            Variable::set_maybe_assigned_2(var);
            if is_lexical_variable_mode(mode) || is_lexical_variable_mode(Variable::mode(var)) {
                // The name was declared in this scope before; check for conflicting
                // re-declarations. We have a conflict if either of the declarations is
                // not a var (in script scope, we also have to ignore legacy const for
                // compatibility). There is similar code in runtime.cc in the Declare
                // functions. The function check_conflicting_var_declarations checks for
                // var and let bindings from different scopes whereas this is a check
                // for conflicting declarations within the same scope. This check also
                // covers the special case
                //
                // function () { let x; { var x; } }
                //
                // because the var declaration is hoisted to the function scope where
                // 'x' is already bound.
                //
                // In harmony we treat re-declarations as early errors. See ES5 16 for a
                // definition of early errors.
                //
                // Allow duplicate function decls for web compat, see bug 4693.
                *ok = Variable::is_sloppy_block_function(var)
                    && matches!(kind, VariableKind::SLOPPY_BLOCK_FUNCTION_VARIABLE);
                *sloppy_mode_block_scope_function_redefinition = *ok;
            }
        }
        rt::dcheck!(!var.is_null());
        // We add a declaration node for every declaration. The compiler
        // will only generate code if necessary. In particular, declarations
        // for inner local variables that do not represent functions won't
        // result in any generated code.
        //
        // This will lead to multiple declaration nodes for the
        // same variable if it is declared several times. This is not a
        // semantic issue, but it may be a performance issue since it may
        // lead to repeated DeclareEvalVar or DeclareEvalFunction calls.
        ThreadedListBase::add(&raw mut (*this).decls, declaration);
        Declaration::set_var(declaration, var);
        var
    }

    /// Returns nullptr if there was a declaration conflict.
    pub unsafe fn declare_variable_name(
        this: *mut Self,
        name: *const AstRawString,
        mode: VariableMode,
        was_added: *mut bool,
        kind: VariableKind,
    ) -> *mut Variable {
        rt::dcheck!(is_declared_variable_mode(mode));
        // DCHECK(!already_resolved);
        // DCHECK(get_declaration_scope()->is_being_lazily_parsed());
        // Private methods should be declared with ClassScope::declare_private_name()
        rt::dcheck!(!is_private_method_or_accessor_variable_mode(mode));
        if matches!(mode, VariableMode::Var) && !Self::is_declaration_scope(this) {
            return Self::declare_variable_name(
                Self::get_declaration_scope(this) as *mut Self,
                name,
                mode,
                was_added,
                kind,
            );
        }
        rt::dcheck!(!Self::is_with_scope(this));
        rt::dcheck!(!Self::is_eval_scope(this));
        rt::dcheck!(Self::is_declaration_scope(this) || is_lexical_variable_mode(mode));
        rt::dcheck!((*this).scope_info.base.is_null());
        // Declare the variable in the declaration scope.
        let var = Self::declare_local(this, name, mode, kind, was_added, InitializationFlag::CreatedInitialized);
        if !*was_added {
            if is_lexical_variable_mode(mode) || is_lexical_variable_mode(Variable::mode(var)) {
                if !Variable::is_sloppy_block_function(var)
                    || !matches!(kind, VariableKind::SLOPPY_BLOCK_FUNCTION_VARIABLE)
                {
                    // Duplicate functions are allowed in the sloppy mode, but if this is
                    // not a function declaration, it's an error. This is an error PreParser
                    // hasn't previously detected.
                    return ptr::null_mut();
                }
                // Sloppy block function redefinition.
            }
            Variable::set_maybe_assigned_2(var);
        }
        Variable::set_is_used(var);
        var
    }

    pub unsafe fn declare_catch_variable_name(this: *mut Self, name: *const AstRawString) -> *mut Variable {
        // DCHECK(!already_resolved);
        rt::dcheck!(Self::is_catch_scope(this));
        rt::dcheck!((*this).scope_info.base.is_null());
        let mut was_added = false;
        let result = Self::declare(
            this,
            Self::zone(this),
            name,
            VariableMode::Var,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            &raw mut was_added,
        );
        rt::dcheck!(was_added);
        Variable::set_is_used(result);
        result
    }

    pub unsafe fn add_unresolved(this: *mut Self, proxy: *mut VariableProxy) {
        // The scope is only allowed to already be resolved if we're reparsing a class
        // initializer. Class initializers will manually resolve these references
        // separate from regular variable resolution.
        // DCHECK_IMPLIES(already_resolved, reparsing_for_class_initializer);
        rt::dcheck!(!VariableProxy::is_resolved(proxy));
        UnresolvedList::add(&raw mut (*this).unresolved_list, proxy);
    }
}

impl DeclarationScope {
    /// Declare an implicit global variable in this scope which must be a
    /// script scope.  The variable was introduced (possibly from an inner
    /// scope) by a reference to an unresolved variable with no intervening
    /// with statements or eval calls.
    pub unsafe fn declare_dynamic_global(
        this: *mut Self,
        name: *const AstRawString,
        kind: VariableKind,
        cache: *mut Scope,
    ) -> *mut Variable {
        rt::dcheck!(Scope::is_script_scope(this as *const Scope));
        let mut was_added = false;
        VariableMap::declare(
            &raw mut (*cache).variables,
            Scope::zone(this as *const Scope),
            this as *mut Scope,
            name,
            VariableMode::DynamicGlobal,
            kind,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            IsStaticFlag::NotStatic,
            &raw mut was_added,
        )
    }
}

impl Scope {
    /// Deletes an unresolved variable. The variable proxy cannot be reused for
    /// another list later. During parsing, an unresolved variable may have been
    /// added optimistically, but then only the variable name was used (typically
    /// for labels and arrow function parameters). If the variable was not
    /// declared, the addition introduced a new unresolved variable which may end
    /// up being allocated globally as a "ghost" variable. delete_unresolved removes
    /// such a variable again if it was added; otherwise this is a no-op.
    pub unsafe fn delete_unresolved(this: *mut Self, var: *mut VariableProxy) {
        // DCHECK(unresolved_list.Contains(var));
        VariableProxy::mark_removed_from_unresolved(var);
    }

    /// Creates a new temporary variable in this scope's TemporaryScope.  The
    /// name is only used for printing and cannot be used to find the variable.
    /// In particular, the only way to get hold of the temporary is by keeping the
    /// Variable* around.  The name should not clash with a legitimate variable
    /// names.
    /// TODO(verwaest): Move to DeclarationScope?
    pub unsafe fn new_temporary(this: *mut Self, name: *const AstRawString) -> *mut Variable {
        Self::new_temporary_with_maybe_assigned(this, name, MaybeAssignedFlag::MaybeAssigned)
    }

    pub unsafe fn new_temporary_with_maybe_assigned(
        this: *mut Self,
        name: *const AstRawString,
        maybe_assigned: MaybeAssignedFlag,
    ) -> *mut Variable {
        let scope = Self::get_closure_scope_mut(this);
        let var = Zone::make(
            Self::zone(this),
            Variable::new(
                scope as *mut Self,
                name,
                VariableMode::Temporary,
                VariableKind::NORMAL_VARIABLE,
                InitializationFlag::CreatedInitialized,
                MaybeAssignedFlag::NotAssigned,
                IsStaticFlag::NotStatic,
            ),
        );
        DeclarationScope::add_local(scope, var);
        if matches!(maybe_assigned, MaybeAssignedFlag::MaybeAssigned) {
            Variable::set_maybe_assigned_2(var);
        }
        var
    }
}

impl DeclarationScope {
    // ---------------------------------------------------------------------------
    // Illegal redeclaration support.

    /// Check if the scope has conflicting var
    /// declarations, i.e. a var declaration that has been hoisted from a nested
    /// scope over a let binding of the same name.
    pub unsafe fn check_conflicting_var_declarations(
        this: *mut Self,
        allowed_catch_binding_var_redeclaration: *mut bool,
    ) -> *mut Declaration {
        if Self::has_checked_syntax(this) {
            return ptr::null_mut();
        }
        let mut begin = ThreadedListBase::begin_mut(&raw mut (*this).base.decls);
        let end_2 = ThreadedListBase::end_mut(&raw mut (*this).base.decls);
        while !begin.eq(end_2) {
            'next: {
                let decl = *ThreadedListBaseIterator::deref(&raw mut begin);
                // Lexical vs lexical conflicts within the same scope have already been
                // captured in Parser::Declare. The only conflicts we still need to check
                // are lexical vs nested var.
                if (*decl).base.is_variable_declaration()
                    && !VariableDeclaration::as_nested(AstNode::as_variable_declaration(decl as *mut AstNode)).is_null()
                {
                    let mut current = NestedVariableDeclaration::scope(VariableDeclaration::as_nested(
                        AstNode::as_variable_declaration(decl as *mut AstNode),
                    ));
                    if !matches!(Variable::mode(Declaration::var(decl)), VariableMode::Var)
                        && !matches!(Variable::mode(Declaration::var(decl)), VariableMode::Dynamic)
                    {
                        break 'next;
                    }
                    // Iterate through all scopes until the declaration scope.
                    loop {
                        'next2: {
                            // There is a conflict if there exists a non-VAR binding.
                            let other_var = Scope::lookup_local(current, Variable::raw_name(Declaration::var(decl)));
                            if Scope::is_catch_scope(current) {
                                *allowed_catch_binding_var_redeclaration |= !other_var.is_null();
                                current = Scope::outer_scope(current);
                                break 'next2;
                            }
                            if !other_var.is_null() {
                                rt::dcheck!(is_lexical_variable_mode(Variable::mode(other_var)));
                                return decl;
                            }
                            current = Scope::outer_scope(current);
                        }
                        if current == this as *mut Scope {
                            break;
                        }
                    }
                }
            }
            ThreadedListBaseIterator::inc(&raw mut begin);
        }
        if !Scope::is_eval_scope(this as *const Scope) {
            return ptr::null_mut();
        }
        if !is_sloppy(Scope::language_mode(this as *const Scope)) {
            return ptr::null_mut();
        }
        // Var declarations in sloppy eval are hoisted to the first non-eval
        // declaration scope. Check for conflicts between the eval scope that
        // declaration scope.
        let end = Scope::outer_scope(
            Scope::get_non_eval_declaration_scope(Scope::outer_scope(this as *const Scope)) as *const Scope
        );
        let mut begin_2 = ThreadedListBase::begin_mut(&raw mut (*this).base.decls);
        let end_3 = ThreadedListBase::end_mut(&raw mut (*this).base.decls);
        while !begin_2.eq(end_3) {
            'next: {
                let decl = *ThreadedListBaseIterator::deref(&raw mut begin_2);
                if is_lexical_variable_mode(Variable::mode(Declaration::var(decl))) {
                    break 'next;
                }
                let mut current = (*this).base.outer_scope;
                // Iterate through all scopes until and including the declaration scope.
                loop {
                    // There is a conflict if there exists a non-VAR binding up to the
                    // declaration scope in which this sloppy-eval runs.
                    //
                    // Use the current scope as the cache. We can't use the regular cache
                    // since catch scope vars don't result in conflicts, but they will mask
                    // variables for regular scope resolution. We have to make sure to not put
                    // masked variables in the cache used for regular lookup.
                    let other_var = Scope::lookup_in_scope_or_scope_info(
                        current,
                        Variable::raw_name(Declaration::var(decl)),
                        current,
                    );
                    if !other_var.is_null() && !Scope::is_catch_scope(current) {
                        if conflicts_with_var_declaration(current, other_var) {
                            return decl;
                        }
                        // Otherwise {other_var} is a var-like binding that does not conflict
                        // with anything, so neither can {decl}. Catch scope bindings are
                        // handled by the if above.
                        break;
                    }
                    current = Scope::outer_scope(current);
                    if current == end {
                        break;
                    }
                }
            }
            ThreadedListBaseIterator::inc(&raw mut begin_2);
        }
        ptr::null_mut()
    }
}

impl Scope {
    /// Find variable with (variable->mode() <= |mode_limit|) that was declared in
    /// |scope|. This is used to catch patterns like `try{}catch(e){let e;}` and
    /// function([e]) { let e }, which are errors even though the two 'e's are each
    /// time declared in different scopes. Returns the first duplicate variable
    /// name if there is one, nullptr otherwise.
    pub unsafe fn find_variable_declared_in(
        this: *mut Self,
        scope: *mut Self,
        mode_limit: VariableMode,
    ) -> *const AstRawString {
        let variables = &raw const (*scope).variables;
        let mut p =
            TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::start(&raw const (*variables).base.base);
        while !p.is_null() {
            let name = (*p).key as *const AstRawString;
            let var = Self::lookup_local(this, name);
            if !var.is_null() && Variable::mode(var) as u8 <= mode_limit as u8 {
                return name;
            }
            p = TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::next(
                &raw const (*variables).base.base,
                p,
            );
        }
        ptr::null()
    }
}

impl DeclarationScope {
    pub unsafe fn deserialize_receiver(this: *mut Self, ast_value_factory: *mut AstValueFactory) {
        if Scope::is_script_scope(this as *const Scope) {
            rt::dcheck!(!(*this).receiver.is_null());
            return;
        }
        rt::dcheck!(Self::has_this_declaration(this));
        Self::declare_this(this, ast_value_factory);
        if Scope::is_debug_evaluate_scope(this as *const Scope) {
            Variable::allocate_to((*this).receiver, VariableLocation::LOOKUP, -1);
        } else {
            Variable::allocate_to(
                (*this).receiver,
                VariableLocation::CONTEXT,
                ScopeInfo::receiver_context_slot_index((*this).base.scope_info.arrow().arrow()),
            );
        }
    }

    /// Resolve and fill in the allocation information for all variables
    /// in this scopes. Must be called *after* all scopes have been
    /// processed (parsed) to ensure that unresolved variables can be
    /// resolved properly.
    ///
    /// In the case of code compiled and run using 'eval', the context
    /// parameter is the context in which eval was called.  In all other
    /// cases the context parameter is an empty handle.
    ///
    /// Returns false if private names can not be resolved.
    pub unsafe fn allocate_variables(this: *mut Self, info: *mut ParseInfo) -> bool {
        // Module variables must be allocated before variable resolution
        // to ensure that update_needs_hole_check() can detect import variables.
        if Scope::is_module_scope(this as *const Scope) {
            ModuleScope::allocate_module_variables(Scope::as_module_scope_mut(this as *mut Scope));
        }
        rt::local!(private_name_scope_iter = PrivateNameScopeIterator::construct(this as *mut Scope));
        if !PrivateNameScopeIterator::done(private_name_scope_iter)
            && !ClassScope::resolve_private_names(PrivateNameScopeIterator::get_scope(private_name_scope_iter), info)
        {
            rt::dcheck!(PendingCompilationErrorHandler::has_pending_error(ParseInfo::pending_error_handler(info)));
            return false;
        }
        if !Scope::resolve_variables_recursively(this as *mut Scope, ParseInfo::scope(info) as *mut Scope) {
            rt::dcheck!(PendingCompilationErrorHandler::has_pending_error(ParseInfo::pending_error_handler(info)));
            return false;
        }
        // Don't allocate variables of preparsed scopes.
        if !Self::was_lazily_parsed(this) {
            Scope::allocate_variables_recursively(this as *mut Scope);
            if Self::needs_private_name_context_chain_recalc(this) {
                Self::recalc_private_name_context_chain(this);
            }
        }
        true
    }
}

impl Scope {
    pub unsafe fn has_receiver_to_deserialize(this: *const Self) -> bool {
        !(*this).scope_info.base.is_null() && ScopeInfo::has_allocated_receiver((*this).scope_info.arrow().arrow())
    }

    pub unsafe fn has_this_reference(this: *const Self) -> bool {
        if Self::is_declaration_scope(this) && DeclarationScope::has_this_reference(Self::as_declaration_scope(this)) {
            return true;
        }
        let mut scope = (*this).inner_scope;
        while !scope.is_null() {
            if !Self::is_declaration_scope(scope)
                || !DeclarationScope::has_this_declaration(Self::as_declaration_scope_mut(scope))
            {
                if Self::has_this_reference(scope) {
                    return true;
                }
            }
            scope = (*scope).sibling;
        }
        false
    }

    /// Determine if we can parse a function literal in this scope lazily without
    /// caring about the unresolved variables within.
    pub unsafe fn allows_lazy_parsing_without_unresolved_variables(this: *const Self, outer: *const Self) -> bool {
        // If none of the outer scopes need to decide whether to context allocate
        // specific variables, we can preparse inner functions without unresolved
        // variables. Otherwise we need to find unresolved variables to force context
        // allocation of the matching declarations. We can stop at the outer scope for
        // the parse, since context allocation of those variables is already
        // guaranteed to be correct.
        let mut s = this;
        while s != outer {
            'next: {
                // Eval forces context allocation on all outer scopes, so we don't need to
                // look at those scopes. Sloppy eval makes top-level non-lexical variables
                // dynamic, whereas strict-mode requires context allocation.
                if Self::is_eval_scope(s) {
                    return is_sloppy(Self::language_mode(s));
                }
                // Catch scopes force context allocation of all variables.
                if Self::is_catch_scope(s) {
                    break 'next;
                }
                // With scopes do not introduce variables that need allocation.
                if Self::is_with_scope(s) {
                    break 'next;
                }
                rt::dcheck!(Self::is_module_scope(s) || Self::is_block_scope(s) || Self::is_function_scope(s));
                return false;
            }
            s = (*s).outer_scope;
        }
        true
    }
}

impl DeclarationScope {
    /// Determine if we can use lazy compilation for this scope.
    pub unsafe fn allows_lazy_compilation(this: *const Self) -> bool {
        // Functions which force eager compilation and class member initializer
        // functions are not lazily compilable.
        !Self::force_eager_compilation(this) && !is_class_initializer_function(Self::function_kind(this))
    }
}

impl Scope {
    /// The number of contexts between this and scope; zero if this == scope.
    pub unsafe fn context_chain_length(this: *const Self, scope: *mut Self) -> i32 {
        let mut n: i32 = 0;
        let mut s = this;
        while s != scope as *const Self {
            rt::dcheck!(!s.is_null()); // scope must be in the scope chain
            if Self::needs_context(s) {
                n = n.wrapping_add(1);
            }
            s = (*s).outer_scope;
        }
        n
    }

    /// The number of contexts between this and the outermost context that has a
    /// sloppy eval call. One if this->sloppy_eval_can_extend_vars().
    pub unsafe fn context_chain_length_until_outermost_sloppy_eval(this: *const Self) -> i32 {
        let mut result: i32 = 0;
        let mut length: i32 = 0;
        let mut s = this;
        while !s.is_null() {
            'next: {
                if !Self::needs_context(s) {
                    break 'next;
                }
                length = length.wrapping_add(1);
                if Self::is_declaration_scope(s)
                    && DeclarationScope::sloppy_eval_can_extend_vars(Self::as_declaration_scope(s))
                {
                    result = length;
                }
            }
            s = Self::outer_scope(s);
        }
        result
    }

    /// Find the first function, script, eval or (declaration) block scope. This is
    /// the scope where var declarations will be hoisted to in the implementation.
    pub unsafe fn get_declaration_scope(this: *mut Self) -> *mut DeclarationScope {
        let mut scope = this;
        while !Self::is_declaration_scope(scope) {
            scope = Self::outer_scope(scope);
        }
        Self::as_declaration_scope_mut(scope)
    }

    /// Find the first function, script, or (declaration) block scope.
    /// This is the scope where var declarations will be hoisted to in the
    /// implementation, including vars in direct sloppy eval calls.
    ///
    /// TODO(leszeks): Check how often we skip eval scopes in get_declaration_scope,
    /// and possibly merge this with get_declaration_scope.
    pub unsafe fn get_non_eval_declaration_scope(this: *mut Self) -> *mut DeclarationScope {
        let mut scope = this;
        while !Self::is_declaration_scope(scope) || Self::is_eval_scope(scope) {
            scope = Self::outer_scope(scope);
        }
        Self::as_declaration_scope_mut(scope)
    }

    pub unsafe fn get_closure_scope(this: *const Self) -> *const DeclarationScope {
        let mut scope = this;
        while !Self::is_closure_scope(scope) {
            scope = Self::outer_scope(scope);
        }
        Self::as_declaration_scope(scope)
    }

    /// Find the first non-block declaration scope. This should be either a script,
    /// function, or eval scope. Same as DeclarationScope(), but skips declaration
    /// "block" scopes. Used for differentiating associated function objects (i.e.,
    /// the scope for which a function prologue allocates a context) or declaring
    /// temporaries.
    pub unsafe fn get_closure_scope_mut(this: *mut Self) -> *mut DeclarationScope {
        let mut scope = this;
        while !Self::is_closure_scope(scope) {
            scope = Self::outer_scope(scope);
        }
        Self::as_declaration_scope_mut(scope)
    }

    /// This method should only be invoked on scopes created during parsing (i.e.,
    /// not deserialized from a context). Also, since needs_context() is only
    /// returning a valid result after variables are resolved, needs_scope_info()
    /// should also be invoked after resolution.
    pub unsafe fn needs_scope_info(this: *const Self) -> bool {
        // DCHECK(!already_resolved);
        rt::dcheck!(DeclarationScope::should_eager_compile(Self::get_closure_scope(this)));
        // The debugger expects all functions to have scope infos.
        // TODO(yangguo): Remove this requirement.
        if Self::is_function_scope(this) {
            return true;
        }
        Self::needs_context(this)
    }

    pub unsafe fn should_ban_arguments(this: *mut Self) -> bool {
        DeclarationScope::should_ban_arguments(Self::get_receiver_scope(this))
            && !Self::from_scope_info(Self::get_closure_scope_mut(this) as *const Self)
    }

    /// Find the first (non-arrow) function or script scope.  This is where
    /// 'this' is bound, and what determines the function kind.
    pub unsafe fn get_receiver_scope(this: *mut Self) -> *mut DeclarationScope {
        let mut scope = this;
        while !Self::is_declaration_scope(scope)
            || (!Self::is_script_scope(scope)
                && !DeclarationScope::has_this_declaration(Self::as_declaration_scope_mut(scope)))
        {
            scope = Self::outer_scope(scope);
        }
        Self::as_declaration_scope_mut(scope)
    }

    /// Find the first constructor scope. Its outer scope is where the instance
    /// members that should be initialized right after super() is called
    /// are declared.
    pub unsafe fn get_constructor_scope(this: *mut Self) -> *mut DeclarationScope {
        let mut scope = this;
        while !scope.is_null() && !Self::is_constructor_scope(scope) {
            scope = Self::outer_scope(scope);
        }
        if scope.is_null() {
            return ptr::null_mut();
        }
        rt::dcheck!(Self::is_constructor_scope(scope));
        Self::as_declaration_scope_mut(scope)
    }

    /// Find the first class scope or object literal block scope. This is where
    /// 'super' is bound.
    pub unsafe fn get_home_object_scope(this: *mut Self) -> *mut Self {
        let scope = Self::get_receiver_scope(this) as *mut Self;
        rt::dcheck!(Self::is_function_scope(scope));
        let kind = DeclarationScope::function_kind(Self::as_declaration_scope_mut(scope));
        // "super" in arrow functions binds outside the arrow function. Arrow
        // functions are also never receiver scopes since they close over the
        // receiver.
        rt::dcheck!(!is_arrow_function(kind));
        // If we find a function which doesn't bind "super" (is not a method etc.), we
        // know "super" here doesn't bind anywhere and we can return nullptr.
        if !binds_super(kind) {
            return ptr::null_mut();
        }
        // Functions that bind "super" can only syntactically occur nested inside home
        // object scopes (i.e. class scopes and object literal scopes), so directly
        // return the outer scope.
        let outer_scope = Self::outer_scope(scope);
        check!(Self::is_home_object_scope(outer_scope), c"outer_scope->is_home_object_scope()");
        outer_scope
    }

    pub unsafe fn get_script_scope(this: *mut Self) -> *mut DeclarationScope {
        let mut scope = this;
        while !Self::is_script_scope(scope) {
            scope = Self::outer_scope(scope);
        }
        Self::as_declaration_scope_mut(scope)
    }

    /// Find the innermost outer scope that needs a context.
    pub unsafe fn get_outer_scope_with_context(this: *mut Self) -> *mut Self {
        let mut scope = (*this).outer_scope;
        while !scope.is_null() && !Self::needs_context(scope) {
            scope = Self::outer_scope(scope);
        }
        scope
    }
}

pub unsafe fn was_lazily_parsed(scope: *mut Scope) -> bool {
    Scope::is_declaration_scope(scope) && DeclarationScope::was_lazily_parsed(Scope::as_declaration_scope_mut(scope))
}

impl Scope {
    pub unsafe fn is_constructor_scope(this: *const Self) -> bool {
        Self::is_declaration_scope(this)
            && is_class_constructor(DeclarationScope::function_kind(Self::as_declaration_scope(this)))
    }

    /// Check is this scope is an outer scope of the given scope.
    pub unsafe fn is_outer_scope_of(this: *const Self, other: *mut Self) -> bool {
        let mut scope = other;
        while !scope.is_null() {
            if scope as *const Self == this {
                return true;
            }
            scope = Self::outer_scope(scope);
        }
        false
    }

    /// Returns true if this scope is an outer scope of the given scope, up to
    /// and including the closure scope of the given scope.
    pub unsafe fn is_outer_scope_up_to_closure_scope_of(this: *const Self, scope: *mut Self) -> bool {
        let mut s = scope;
        loop {
            if s as *const Self == this {
                return true;
            }
            if Self::is_declaration_scope(s) && Self::is_closure_scope(Self::as_declaration_scope_mut(s) as *const Self)
            {
                return false;
            }
            s = Self::outer_scope(s);
        }
    }

    /// Finds free variables of this scope. This mutates the unresolved variables
    /// list along the way, so full resolution cannot be done afterwards.
    pub unsafe fn analyze_partially(
        this: *mut Self,
        max_outer_scope: *mut DeclarationScope,
        ast_node_factory: *mut AstNodeFactory,
        new_unresolved_list: *mut UnresolvedList,
        maybe_in_arrowhead: bool,
    ) {
        Self::for_each(this, move |scope: *mut Self| -> ScopeIteration {
            // Functions inside arrowheads may have already been lazily parsed. Their
            // unresolved variables were already resolved against their own scope, so
            // continue resolving them from their outer scope.
            let was_lazily_parsed = self::was_lazily_parsed(scope);
            rt::dcheck!(!was_lazily_parsed || DeclarationScope::is_arrow_scope(max_outer_scope));
            let lookup_scope: *mut Self = if was_lazily_parsed { Self::outer_scope(scope) } else { scope };
            let mut proxy = UnresolvedList::first(&raw const (*scope).unresolved_list);
            while !proxy.is_null() {
                'next: {
                    if VariableProxy::is_removed_from_unresolved(proxy) {
                        break 'next;
                    }
                    rt::dcheck!(!VariableProxy::is_resolved(proxy));
                    let mut access_position = (*proxy).base.base.position();
                    let var = Self::lookup_parsed_scope(
                        proxy,
                        lookup_scope,
                        Self::outer_scope(max_outer_scope as *const Self),
                        &raw mut access_position,
                        ptr::null_mut(),
                        false,
                    );
                    if var.is_null() {
                        // Don't copy unresolved references to the script scope, unless it's a
                        // reference to a private name or method. In that case keep it so we
                        // can fail later.
                        if !Self::is_script_scope(Self::outer_scope(max_outer_scope as *const Self))
                            || maybe_in_arrowhead
                        {
                            let copy = AstNodeFactory::copy_variable_proxy(ast_node_factory, proxy);
                            UnresolvedList::add(new_unresolved_list, copy);
                        }
                    } else {
                        Variable::set_is_used(var);
                        if VariableProxy::is_assigned(proxy) {
                            Variable::set_maybe_assigned_2(var);
                        }
                    }
                }
                proxy = VariableProxy::next_unresolved(proxy);
            }
            // Clear unresolved_list as it's in an inconsistent state.
            UnresolvedList::clear(&raw mut (*scope).unresolved_list);
            if was_lazily_parsed { ScopeIteration::Continue } else { ScopeIteration::Descend }
        });
    }
}

impl DeclarationScope {
    pub unsafe fn reset_after_preparsing(this: *mut Self, ast_value_factory: *mut AstValueFactory, aborted: bool) {
        rt::dcheck!(Scope::is_function_scope(this as *const Scope));
        // Reset all non-trivial members.
        ZoneList::drop_and_clear(&raw mut (*this).params);
        (*this).num_parameters = 0;
        ThreadedListBase::clear(&raw mut (*this).base.decls);
        ThreadedListBase::clear(&raw mut (*this).base.locals);
        (*this).base.inner_scope = ptr::null_mut();
        UnresolvedList::clear(&raw mut (*this).base.unresolved_list);
        ThreadedListBase::clear(&raw mut (*this).sloppy_block_functions);
        (*this).rare_data = ptr::null_mut();
        Self::set_has_rest(this, false);
        Scope::set_has_using_declaration(this as *mut Scope, false);
        Scope::set_has_await_using_declaration(this as *mut Scope, false);
        (*this).function = ptr::null_mut();
        rt::dcheck!(Scope::zone(this as *const Scope) != AstValueFactory::single_parse_zone(ast_value_factory));
        // Make sure this scope and zone aren't used for allocation anymore.
        // Get the zone, while variables is still valid
        let zone = Scope::zone(this as *const Scope);
        TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::invalidate(
            &raw mut (*this).base.variables.base.base,
        );
        Zone::reset(zone);
        if aborted {
            // Prepare scope for use in the outer zone.
            {
                let mut t = rt::room!(VariableMap);
                VariableMap::construct(&raw mut t, AstValueFactory::single_parse_zone(ast_value_factory));
                VariableMap::assign_move(&raw mut (*this).base.variables, &raw mut t);
            }
            if !is_arrow_function((*this).function_kind) {
                Self::set_has_simple_parameters(this, true);
                Self::declare_default_function_variables(this, ast_value_factory);
            }
        }
        Self::set_was_lazily_parsed(this, !aborted);
    }
}

impl Scope {
    pub unsafe fn is_skippable_function_scope(this: *mut Self) -> bool {
        // Lazy non-arrow function scopes are skippable. Lazy functions are exactly
        // those Scopes which have their own PreparseDataBuilder object. This
        // logic ensures that the scope allocation data is consistent with the
        // skippable function data (both agree on where the lazy function boundaries
        // are).
        if !Self::is_function_scope(this) {
            return false;
        }
        let declaration_scope = Self::as_declaration_scope_mut(this);
        !DeclarationScope::is_arrow_scope(declaration_scope)
            && !DeclarationScope::preparse_data_builder(declaration_scope).is_null()
    }

    /// Walk the scope chain to find DeclarationScopes; call
    /// save_preparse_data_for_declaration_scope for each.
    pub unsafe fn save_preparse_data(this: *mut Self, parser: *mut Parser) {
        Self::for_each(this, move |scope: *mut Self| -> ScopeIteration {
            // Save preparse data for every skippable scope, unless it was already
            // previously saved (this can happen with functions inside arrowheads).
            if Self::is_skippable_function_scope(scope)
                && !DeclarationScope::was_lazily_parsed(Self::as_declaration_scope_mut(scope))
            {
                DeclarationScope::save_preparse_data_for_declaration_scope(
                    Self::as_declaration_scope_mut(scope),
                    parser,
                );
            }
            ScopeIteration::Descend
        });
    }
}

impl DeclarationScope {
    /// Save data describing the context allocation of the variables in this scope
    /// and its subscopes (except scopes at the laziness boundary). The data is
    /// saved in produced_preparse_data.
    pub unsafe fn save_preparse_data_for_declaration_scope(this: *mut Self, parser: *mut Parser) {
        if (*this).preparse_data_builder.is_null() {
            return;
        }
        PreparseDataBuilder::save_scope_allocation_data((*this).preparse_data_builder, this, parser);
    }

    /// To be called during parsing. Do just enough scope analysis that we can
    /// discard the Scope contents for lazily compiled functions. In particular,
    /// this records variables which cannot be resolved inside the Scope (we don't
    /// yet know what they will resolve to since the outer Scopes are incomplete)
    /// and recreates them with the correct Zone with ast_node_factory.
    pub unsafe fn analyze_partially(
        this: *mut Self,
        parser: *mut Parser,
        ast_node_factory: *mut AstNodeFactory,
        maybe_in_arrowhead: bool,
    ) {
        rt::dcheck!(!Self::force_eager_compilation(this));
        rt::local!(new_unresolved_list = UnresolvedList::construct());
        // We don't need to do partial analysis for top level functions, since they
        // can only access values in the global scope, and we can't track assignments
        // for these since they're accessible across scripts.
        //
        // If the top level function has inner functions though, we do still want to
        // analyze those to save their preparse data.
        //
        // Additionally, functions in potential arrowheads _need_ to be analyzed, in
        // case they do end up being in an arrowhead and the arrow function needs to
        // know about context acceses. For example, in
        //
        //     (a, b=function foo(){ a = 1 }) => { b(); return a}
        //
        // `function foo(){ a = 1 }` is "maybe_in_arrowhead" but still top-level when
        // parsed, and is re-scoped to the arrow function when that one is parsed. The
        // arrow function needs to know that `a` needs to be context allocated, so
        // that the call to `b()` correctly updates the `a` parameter.
        let is_top_level_function = Scope::is_script_scope((*this).base.outer_scope);
        let has_inner_functions = !(*this).preparse_data_builder.is_null()
            && PreparseDataBuilder::has_inner_functions((*this).preparse_data_builder);
        if maybe_in_arrowhead || !is_top_level_function || has_inner_functions {
            // Try to resolve unresolved variables for this Scope and migrate those
            // which cannot be resolved inside. It doesn't make sense to try to resolve
            // them in the outer Scopes here, because they are incomplete.
            Scope::analyze_partially(
                this as *mut Scope,
                this,
                ast_node_factory,
                new_unresolved_list,
                maybe_in_arrowhead,
            );
            // Migrate function to the right Zone.
            if !(*this).function.is_null() {
                (*this).function = AstNodeFactory::copy_variable(ast_node_factory, (*this).function);
            }
            Scope::save_preparse_data(this as *mut Scope, parser);
        }
        Self::reset_after_preparsing(this, AstNodeFactory::ast_value_factory(ast_node_factory), false);
        UnresolvedList::assign_move(&raw mut (*this).base.unresolved_list, new_unresolved_list);
    }
}

impl Scope {
    /// Re-writes the {VariableLocation} of top-level 'let' bindings from CONTEXT
    /// to REPL_GLOBAL. Should only be called on REPL scripts.
    pub unsafe fn rewrite_repl_global_variables(this: *mut Self) {
        if !Self::is_repl_mode_scope(Self::get_script_scope(this) as *const Self) {
            return;
        }
        let mut scope = this;
        while !scope.is_null() {
            let mut p = TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::start(
                &raw const (*scope).variables.base.base,
            );
            while !p.is_null() {
                let var = (*p).value as *mut Variable;
                if Self::is_repl_mode_scope(Variable::scope(var)) {
                    Variable::rewrite_location_for_repl(var);
                }
                p = TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::next(
                    &raw const (*scope).variables.base.base,
                    p,
                );
            }
            scope = (*scope).outer_scope;
        }
    }

    /// Create a non-local variable with a given name.
    /// These variables are looked up dynamically at runtime.
    pub unsafe fn non_local(this: *mut Self, name: *const AstRawString, mode: VariableMode) -> *mut Variable {
        // Declare a new non-local.
        rt::dcheck!(is_dynamic_variable_mode(mode));
        let mut was_added = false;
        let var = VariableMap::declare(
            &raw mut (*this).variables,
            Self::zone(this),
            this,
            name,
            mode,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            IsStaticFlag::NotStatic,
            &raw mut was_added,
        );
        // Allocate it by giving it a dynamic lookup.
        Variable::allocate_to(var, VariableLocation::LOOKUP, -1);
        var
    }

    pub unsafe fn force_dynamic_lookup(this: *mut Self, proxy: *mut VariableProxy) {
        // At the moment this is only used for looking up private names dynamically
        // in debug-evaluate from top-level scope.
        rt::dcheck!(VariableProxy::is_private_name(proxy));
        rt::dcheck!(Self::is_script_scope(this) || Self::is_module_scope(this) || Self::is_eval_scope(this));
        let dynamic = Self::non_local(this, VariableProxy::raw_name(proxy), VariableMode::Dynamic);
        VariableProxy::bind_to(proxy, dynamic, BindingMode::MarkUse);
    }

    /// Variable resolution.
    /// Lookup a variable reference given by name starting with this scope, and
    /// stopping when reaching the outer_scope_end scope. If the code is executed
    /// because of a call to 'eval', the context parameter should be set to the
    /// calling context of 'eval'.
    pub unsafe fn lookup_deserialized_scope(
        proxy: *mut VariableProxy,
        mut scope: *mut Self,
        outer_scope_end: *mut Self,
        access_position: *mut i32,
        cache_scope: *mut Self,
        mut force_context_allocation: bool,
    ) -> *mut Variable {
        // If we have already passed the cache scope in earlier recursions, we should
        // first quickly check if the current scope uses the cache scope before
        // continuing.
        if ScopeLookupMode::DeserializedScope == ScopeLookupMode::DeserializedScope {
            let var = VariableMap::lookup(&raw mut (*cache_scope).variables, VariableProxy::raw_name(proxy));
            if !var.is_null() {
                return var;
            }
        }
        loop {
            // Try to find the variable in this scope.
            let var = Self::lookup_in_scope_info(scope, VariableProxy::raw_name(proxy), cache_scope);
            // We found a variable and we are done. (Even if there is an 'eval' in this
            // scope which introduces the same variable again, the resulting variable
            // remains the same.)
            if !var.is_null() {
                return var;
            }
            if (*scope).outer_scope == outer_scope_end {
                break;
            }
            if Self::is_hoisted_in_context(scope) {
                *access_position = Self::start_position(Self::outer_scope(scope));
            } else if Self::is_eval_scope(scope) {
                *access_position = DeclarationScope::eval_position(Self::as_declaration_scope_mut(scope));
            }
            if Self::is_dynamic_scope(scope) {
                // DCHECK(!scope->is_script_scope());
                if Self::is_declaration_scope(scope)
                    && DeclarationScope::sloppy_eval_can_extend_vars(Self::as_declaration_scope_mut(scope))
                {
                    return Self::lookup_sloppy_eval(
                        proxy,
                        scope,
                        outer_scope_end,
                        access_position,
                        cache_scope,
                        force_context_allocation,
                    );
                }
                if Self::is_with_scope(scope) {
                    return Self::lookup_with(
                        proxy,
                        scope,
                        outer_scope_end,
                        access_position,
                        cache_scope,
                        force_context_allocation,
                    );
                }
                let _cmp = cmp_eq_impl_scope_lookup_mode(
                    ScopeLookupMode::DeserializedScope,
                    ScopeLookupMode::DeserializedScope,
                );
                rt::check!(_cmp, v8_fatal, c"mode == kDeserializedScope");
                check!(Self::is_debug_evaluate_scope(scope), c"scope->is_debug_evaluate_scope()");
                return Self::non_local(cache_scope, VariableProxy::raw_name(proxy), VariableMode::Dynamic);
            }
            force_context_allocation |= Self::is_function_scope(scope);
            scope = (*scope).outer_scope;
            // TODO(verwaest): Separate through analyze_partially.
            if ScopeLookupMode::DeserializedScope == ScopeLookupMode::ParsedScope && !(*scope).scope_info.base.is_null()
            {
                // DCHECK_NULL(cache_scope);
                return Self::lookup_deserialized_scope(proxy, scope, outer_scope_end, access_position, scope, false);
            }
        }
        // We may just be trying to find all free variables. In that case, don't
        // declare them in the outer scope.
        // TODO(marja): Separate Lookup for preparsed scopes better.
        if ScopeLookupMode::DeserializedScope == ScopeLookupMode::ParsedScope && !Self::is_script_scope(scope) {
            return ptr::null_mut();
        }
        // No binding has been found. Declare a variable on the global object.
        DeclarationScope::declare_dynamic_global(
            Self::as_declaration_scope_mut(scope),
            VariableProxy::raw_name(proxy),
            VariableKind::NORMAL_VARIABLE,
            if ScopeLookupMode::DeserializedScope == ScopeLookupMode::DeserializedScope { cache_scope } else { scope },
        )
    }

    pub unsafe fn lookup_parsed_scope(
        proxy: *mut VariableProxy,
        mut scope: *mut Self,
        outer_scope_end: *mut Self,
        access_position: *mut i32,
        cache_scope: *mut Self,
        mut force_context_allocation: bool,
    ) -> *mut Variable {
        // If we have already passed the cache scope in earlier recursions, we should
        // first quickly check if the current scope uses the cache scope before
        // continuing.
        if ScopeLookupMode::ParsedScope == ScopeLookupMode::DeserializedScope {
            let var = VariableMap::lookup(&raw mut (*cache_scope).variables, VariableProxy::raw_name(proxy));
            if !var.is_null() {
                return var;
            }
        }
        loop {
            // Try to find the variable in this scope.
            let var = Self::lookup_local(scope, VariableProxy::raw_name(proxy));
            // We found a variable and we are done. (Even if there is an 'eval' in this
            // scope which introduces the same variable again, the resulting variable
            // remains the same.)
            if !var.is_null() {
                if force_context_allocation && !Variable::is_dynamic(var) {
                    Variable::force_context_allocation(var);
                }
                return var;
            }
            if (*scope).outer_scope == outer_scope_end {
                break;
            }
            if Self::is_hoisted_in_context(scope) {
                *access_position = Self::start_position(Self::outer_scope(scope));
            } else if Self::is_eval_scope(scope) {
                *access_position = DeclarationScope::eval_position(Self::as_declaration_scope_mut(scope));
            }
            if Self::is_dynamic_scope(scope) {
                // DCHECK(!scope->is_script_scope());
                if Self::is_declaration_scope(scope)
                    && DeclarationScope::sloppy_eval_can_extend_vars(Self::as_declaration_scope_mut(scope))
                {
                    return Self::lookup_sloppy_eval(
                        proxy,
                        scope,
                        outer_scope_end,
                        access_position,
                        cache_scope,
                        force_context_allocation,
                    );
                }
                if Self::is_with_scope(scope) {
                    return Self::lookup_with(
                        proxy,
                        scope,
                        outer_scope_end,
                        access_position,
                        cache_scope,
                        force_context_allocation,
                    );
                }
                let _cmp =
                    cmp_eq_impl_scope_lookup_mode(ScopeLookupMode::ParsedScope, ScopeLookupMode::DeserializedScope);
                rt::check!(_cmp, v8_fatal, c"mode == kDeserializedScope");
                check!(Self::is_debug_evaluate_scope(scope), c"scope->is_debug_evaluate_scope()");
                return Self::non_local(cache_scope, VariableProxy::raw_name(proxy), VariableMode::Dynamic);
            }
            force_context_allocation |= Self::is_function_scope(scope);
            scope = (*scope).outer_scope;
            // TODO(verwaest): Separate through analyze_partially.
            if ScopeLookupMode::ParsedScope == ScopeLookupMode::ParsedScope && !(*scope).scope_info.base.is_null() {
                // DCHECK_NULL(cache_scope);
                return Self::lookup_deserialized_scope(proxy, scope, outer_scope_end, access_position, scope, false);
            }
        }
        // We may just be trying to find all free variables. In that case, don't
        // declare them in the outer scope.
        // TODO(marja): Separate Lookup for preparsed scopes better.
        if ScopeLookupMode::ParsedScope == ScopeLookupMode::ParsedScope && !Self::is_script_scope(scope) {
            return ptr::null_mut();
        }
        // No binding has been found. Declare a variable on the global object.
        DeclarationScope::declare_dynamic_global(
            Self::as_declaration_scope_mut(scope),
            VariableProxy::raw_name(proxy),
            VariableKind::NORMAL_VARIABLE,
            if ScopeLookupMode::ParsedScope == ScopeLookupMode::DeserializedScope { cache_scope } else { scope },
        )
    }

    pub unsafe fn lookup_with(
        proxy: *mut VariableProxy,
        scope: *mut Self,
        outer_scope_end: *mut Self,
        access_position: *mut i32,
        cache_scope: *mut Self,
        force_context_allocation: bool,
    ) -> *mut Variable {
        rt::dcheck!(Self::is_with_scope(scope));
        let var: *mut Variable = if (*(*scope).outer_scope).scope_info.base.is_null() {
            Self::lookup_parsed_scope(
                proxy,
                (*scope).outer_scope,
                outer_scope_end,
                access_position,
                ptr::null_mut(),
                force_context_allocation,
            )
        } else {
            Self::lookup_deserialized_scope(
                proxy,
                (*scope).outer_scope,
                outer_scope_end,
                access_position,
                cache_scope,
                false,
            )
        };
        if var.is_null() {
            return var;
        }
        // The current scope is a with scope, so the variable binding can not be
        // statically resolved. However, note that it was necessary to do a lookup
        // in the outer scope anyway, because if a binding exists in an outer
        // scope, the associated variable has to be marked as potentially being
        // accessed from inside of an inner with scope (the property may not be in
        // the 'with' object).
        if !Variable::is_dynamic(var) && Variable::is_unallocated(var) {
            // DCHECK(!scope->already_resolved);
            Variable::set_is_used(var);
            Variable::force_context_allocation(var);
            if VariableProxy::is_assigned(proxy) {
                Variable::set_maybe_assigned_2(var);
            }
        }
        if !cache_scope.is_null() {
            VariableMap::remove(&raw mut (*cache_scope).variables, var);
        }
        let target: *mut Self = if cache_scope.is_null() { scope } else { cache_scope };
        let dynamic = Self::non_local(target, VariableProxy::raw_name(proxy), VariableMode::Dynamic);
        Variable::set_local_if_not_shadowed(dynamic, var);
        dynamic
    }

    pub unsafe fn lookup_sloppy_eval(
        proxy: *mut VariableProxy,
        scope: *mut Self,
        outer_scope_end: *mut Self,
        access_position: *mut i32,
        cache_scope: *mut Self,
        force_context_allocation: bool,
    ) -> *mut Variable {
        rt::dcheck!(
            Self::is_declaration_scope(scope)
                && DeclarationScope::sloppy_eval_can_extend_vars(Self::as_declaration_scope_mut(scope))
        );
        // If we're compiling eval, it's possible that the outer scope is the first
        // ScopeInfo-backed scope. We use the next declaration scope as the cache for
        // this case, to avoid complexity around sloppy block function hoisting and
        // conflict detection through catch scopes in the eval.
        let entry_cache: *mut Self = if cache_scope.is_null() { Self::outer_scope(scope) } else { cache_scope };
        let mut var: *mut Variable = if (*(*scope).outer_scope).scope_info.base.is_null() {
            Self::lookup_parsed_scope(
                proxy,
                (*scope).outer_scope,
                outer_scope_end,
                access_position,
                ptr::null_mut(),
                force_context_allocation,
            )
        } else {
            Self::lookup_deserialized_scope(
                proxy,
                (*scope).outer_scope,
                outer_scope_end,
                access_position,
                entry_cache,
                false,
            )
        };
        if var.is_null() {
            return var;
        }
        // A variable binding may have been found in an outer scope, but the current
        // scope makes a sloppy 'eval' call, so the found variable may not be the
        // correct one (the 'eval' may introduce a binding with the same name). In
        // that case, change the lookup result to reflect this situation. Only
        // scopes that can host var bindings (declaration scopes) need be considered
        // here (this excludes block and catch scopes), and variable lookups at
        // script scope are always dynamic.
        if Variable::is_global_object_property(var) {
            let target: *mut Self = if cache_scope.is_null() { scope } else { cache_scope };
            var = Self::non_local(target, VariableProxy::raw_name(proxy), VariableMode::DynamicGlobal);
        }
        if Variable::is_dynamic(var) {
            return var;
        }
        let invalidated = var;
        if !cache_scope.is_null() {
            VariableMap::remove(&raw mut (*cache_scope).variables, invalidated);
        }
        let target: *mut Self = if cache_scope.is_null() { scope } else { cache_scope };
        if Variable::is_repl_global(invalidated) {
            // Top-level lexical variables in REPL mode can be redeclared across
            // scripts and are looked up globally via the ScriptContextTable rather
            // than at a fixed context slot index, so treat them as DynamicGlobal.
            return Self::non_local(target, VariableProxy::raw_name(proxy), VariableMode::DynamicGlobal);
        }
        var = Self::non_local(target, VariableProxy::raw_name(proxy), VariableMode::DynamicLocal);
        Variable::set_local_if_not_shadowed(var, invalidated);
        var
    }

    pub unsafe fn resolve_variable(this: *mut Self, proxy: *mut VariableProxy) {
        rt::dcheck!(!VariableProxy::is_resolved(proxy));
        let mut access_position = (*proxy).base.base.position();
        let var: *mut Variable = if VariableProxy::is_home_object(proxy) {
            // VariableProxies of the home object cannot be resolved like a normal
            // variable. Consider the case of a super.property usage in heritage
            // position:
            //
            //   class C extends super.foo { m() { super.bar(); } }
            //
            // The super.foo property access is logically nested under C's class scope,
            // which also has a home object due to its own method m's usage of
            // super.bar(). However, super.foo must resolve super in C's outer scope.
            //
            // Because of the above, start resolving home objects directly at the home
            // object scope instead of the current scope.
            let scope = Self::get_home_object_scope(this);
            rt::dcheck!(!scope.is_null());
            if (*scope).scope_info.base.is_null() {
                Self::lookup_parsed_scope(
                    proxy,
                    scope,
                    ptr::null_mut(),
                    &raw mut access_position,
                    ptr::null_mut(),
                    false,
                )
            } else {
                Self::lookup_deserialized_scope(proxy, scope, ptr::null_mut(), &raw mut access_position, scope, false)
            }
        } else {
            Self::lookup_parsed_scope(proxy, this, ptr::null_mut(), &raw mut access_position, ptr::null_mut(), false)
        };
        rt::dcheck!(!var.is_null());
        Self::resolve_to(this, proxy, var, access_position);
    }
}

pub unsafe fn set_needs_hole_check(var: *mut Variable, proxy: *mut VariableProxy, flag: ForceHoleInitializationFlag) {
    VariableProxy::set_needs_hole_check(proxy);
    if Scope::from_scope_info(Variable::scope(var)) {
        Variable::set_hole_check_state(var, HoleCheckState::Force);
    }
    Variable::force_hole_initialization(var, flag);
}

pub unsafe fn update_needs_hole_check(
    var: *mut Variable,
    proxy: *mut VariableProxy,
    scope: *mut Scope,
    access_position: i32,
) -> bool {
    match Variable::hole_check_state(var) {
        HoleCheckState::Skip => {
            // DCHECK_NE(var->scope(), scope);
            if !matches!(Variable::mode(var), VariableMode::DynamicLocal) {}
            return false;
        }
        HoleCheckState::Force => {
            let mut target = var;
            if matches!(Variable::mode(var), VariableMode::DynamicLocal) {
                target = Variable::local_if_not_shadowed(var);
                rt::dcheck!(!Scope::is_outer_scope_up_to_closure_scope_of(Variable::scope(target), scope));
                // DCHECK_NE(var->scope(), scope);
            }
            set_needs_hole_check(target, proxy, ForceHoleInitializationFlag::HasHoleCheckUseInDifferentClosureScope);
            return true;
        }
        HoleCheckState::Uncached => {}
    }
    if matches!(Variable::mode(var), VariableMode::DynamicLocal) {
        // Dynamically introduced variables never need a hole check (since they're
        // VariableMode::Var bindings, either from var or function declarations),
        // but the variable they shadow might need a hole check, which we want to do
        // if we decide that no shadowing variable was dynamically introduced.
        rt::dcheck!(matches!(Variable::initialization_flag(var), InitializationFlag::CreatedInitialized));
        let mut target = Variable::local_if_not_shadowed(var);
        if Scope::is_outer_scope_up_to_closure_scope_of(Variable::scope(target), Variable::scope(var)) {
            // When the shadowed variable is in the same closure scope as the
            // DynamicLocal variable (e.g., a non-simple parameter in FUNCTION_SCOPE
            // shadowed by a DynamicLocal in the body's VarBlock), HoleCheckState is
            // not scope-independent because the DynamicLocal variable can be shared
            // across references in the body and references in inner closures.
            return update_needs_hole_check(target, proxy, scope, access_position);
        }
        // The access_position passed to the recursive call is the closest access
        // position to the underlying variable (since it was updated during the
        // lookup traversal).
        let needs_check = update_needs_hole_check(target, proxy, scope, access_position);
        if needs_check {
            Variable::set_hole_check_state(var, HoleCheckState::Force);
        } else {
            Variable::set_hole_check_state(var, HoleCheckState::Skip);
        }
        return needs_check;
    }
    if matches!(Variable::mode(var), VariableMode::Dynamic) {
        if Variable::has_local_if_not_shadowed(var) {
            let needs_check =
                update_needs_hole_check(Variable::local_if_not_shadowed(var), proxy, scope, access_position);
            if needs_check {
                // Dynamic variables are fully handled in the runtime so don't need a
                // hole check.
                VariableProxy::clear_needs_hole_check(proxy, var);
            }
        }
        return false;
    }
    if matches!(Variable::initialization_flag(var), InitializationFlag::CreatedInitialized) {
        return false;
    }
    // It's impossible to eliminate module import hole checks here, because it's
    // unknown at compilation time whether the binding referred to in the
    // exporting module itself requires hole checks.
    if matches!(Variable::location(var), VariableLocation::MODULE) && !Variable::is_export(var) {
        set_needs_hole_check(var, proxy, ForceHoleInitializationFlag::HasHoleCheckUseInUnknownScope);
        return true;
    }
    // We should always have valid source positions.
    rt::dcheck!(Variable::initializer_position(var) != NO_SOURCE_POSITION);
    rt::dcheck!(access_position != NO_SOURCE_POSITION);
    let same_closure_scope = Scope::is_outer_scope_up_to_closure_scope_of(Variable::scope(var), scope);
    if Variable::initializer_position(var) >= access_position {
        set_needs_hole_check(
            var,
            proxy,
            if same_closure_scope {
                ForceHoleInitializationFlag::HasHoleCheckUseInSameClosureScope
            } else {
                ForceHoleInitializationFlag::HasHoleCheckUseInDifferentClosureScope
            },
        );
        return true;
    }
    if !same_closure_scope {
        let start_pos = Scope::start_position(Variable::scope(var));
        rt::dcheck!(start_pos != NO_SOURCE_POSITION);
        if Variable::initializer_position(var).wrapping_sub(start_pos) >= ScopeInfo::MAX_VARIABLE_POSITION_DISTANCE {
            set_needs_hole_check(var, proxy, ForceHoleInitializationFlag::HasHoleCheckUseInDifferentClosureScope);
            return true;
        }
    }
    if Scope::from_scope_info(Variable::scope(var)) {
        Variable::set_hole_check_state(var, HoleCheckState::Skip);
    }
    false
}

impl Scope {
    pub unsafe fn resolve_to(this: *mut Self, proxy: *mut VariableProxy, var: *mut Variable, access_position: i32) {
        rt::dcheck!(!var.is_null());
        update_needs_hole_check(var, proxy, this, access_position);
        VariableProxy::bind_to(proxy, var, BindingMode::MarkUse);
    }

    pub unsafe fn resolve_preparsed_variable(proxy: *mut VariableProxy, scope: *mut Self, end: *mut Self) {
        // Resolve the variable in all parsed scopes to force context allocation.
        let mut s = (*scope).outer_scope;
        while s != end {
            let var = Self::lookup_local(s, VariableProxy::raw_name(proxy));
            if !var.is_null() {
                Variable::set_is_used(var);
                if !Variable::is_dynamic(var) {
                    Variable::force_context_allocation(var);
                    if VariableProxy::is_assigned(proxy) {
                        Variable::set_maybe_assigned_2(var);
                    }
                    return;
                }
            }
            s = (*s).outer_scope;
        }
    }

    pub unsafe fn resolve_variables_recursively(this: *mut Self, mut end: *mut Self) -> bool {
        // Lazy parsed declaration scopes are already partially analyzed. If there are
        // unresolved references remaining, they just need to be resolved in outer
        // scopes.
        if was_lazily_parsed(this) {
            // DCHECK_EQ(variables.occupancy(), 0);
            // Resolve in all parsed scopes except for the script scope.
            if !Self::is_script_scope(end) {
                end = Self::outer_scope(end);
            }
            let mut begin = UnresolvedList::begin_mut_variable_proxy(&raw mut (*this).unresolved_list);
            let end_2 = UnresolvedList::end_mut(&raw mut (*this).unresolved_list);
            while !begin.eq(end_2) {
                let proxy = *ThreadedListBaseIterator::deref(&raw mut begin);
                Self::resolve_preparsed_variable(proxy, this, end);
                ThreadedListBaseIterator::inc(&raw mut begin);
            }
        } else {
            // Resolve unresolved variables for this scope.
            let mut begin = UnresolvedList::begin_mut_variable_proxy(&raw mut (*this).unresolved_list);
            let end_2 = UnresolvedList::end_mut(&raw mut (*this).unresolved_list);
            while !begin.eq(end_2) {
                let proxy = *ThreadedListBaseIterator::deref(&raw mut begin);
                Self::resolve_variable(this, proxy);
                ThreadedListBaseIterator::inc(&raw mut begin);
            }
            // Resolve unresolved variables for inner scopes.
            let mut scope = (*this).inner_scope;
            while !scope.is_null() {
                if !Self::resolve_variables_recursively(scope, end) {
                    return false;
                }
                scope = (*scope).sibling;
            }
        }
        true
    }

    /// Mark a variable as used and maybe-assigned if it might be dynamically
    /// accessed by name (e.g. via eval(), in a catch scope, or script scope).
    pub unsafe fn mark_maybe_assigned_if_eval(this: *mut Self, var: *mut Variable) {
        // Give var a read/write use if there is a chance it might be accessed
        // via an eval() call.  This is only possible if the variable has a
        // visible name.
        if !AstRawString::is_empty(Variable::raw_name(var)) && Self::inner_scope_calls_eval(this) {
            Variable::set_is_used(var);
            if !Variable::is_this(var) {
                Variable::set_maybe_assigned_2(var);
            }
        }
    }

    /// Predicates.
    pub unsafe fn must_allocate(this: *mut Self, var: *mut Variable) -> bool {
        rt::dcheck!(!matches!(Variable::location(var), VariableLocation::MODULE));
        check!(
            !Variable::has_forced_context_allocation(var) || Variable::is_used(var),
            c"!var->has_forced_context_allocation() || var->is_used()"
        );
        // Global variables do not need to be allocated.
        !Variable::is_global_object_property(var) && Variable::is_used(var)
    }

    pub unsafe fn must_allocate_in_context(this: *mut Self, var: *mut Variable) -> bool {
        // If var is accessed from an inner scope, or if there is a possibility
        // that it might be accessed from the current or an inner scope (through
        // an eval() call or a runtime with lookup), it must be allocated in the
        // context.
        //
        // Temporary variables are always stack-allocated.  Catch-bound variables are
        // always context-allocated.
        let mode = Variable::mode(var);
        if matches!(mode, VariableMode::Temporary) {
            return false;
        }
        if Self::is_catch_scope(this) {
            return true;
        }
        if Self::is_script_scope(this) || Self::is_eval_scope(this) {
            if is_lexical_variable_mode(mode) {
                return true;
            }
        }
        Variable::has_forced_context_allocation(var) || Self::inner_scope_calls_eval(this)
    }

    /// Variable allocation.
    pub unsafe fn allocate_stack_slot(this: *mut Self, var: *mut Variable) {
        if Self::is_block_scope(this) {
            Self::allocate_stack_slot(Self::get_declaration_scope(Self::outer_scope(this)) as *mut Self, var);
        } else {
            let v = (*this).num_stack_slots;
            (*this).num_stack_slots = v.wrapping_add(1);
            Variable::allocate_to(var, VariableLocation::LOCAL, v);
        }
    }

    #[inline(always)]
    pub unsafe fn allocate_heap_slot(this: *mut Self, var: *mut Variable) {
        Variable::allocate_to(
            var,
            VariableLocation::CONTEXT,
            Self::context_header_length(this).wrapping_add({
                let v = (*this).num_heap_slots;
                (*this).num_heap_slots = v.wrapping_add(1);
                v
            }),
        );
    }
}

impl DeclarationScope {
    #[inline(always)]
    pub unsafe fn allocate_parameter_locals(this: *mut Self) {
        rt::dcheck!(Scope::is_function_scope(this as *const Scope));
        let mut has_mapped_arguments = false;
        if !(*this).arguments.is_null() {
            rt::dcheck!(!Self::is_arrow_scope(this));
            Scope::mark_maybe_assigned_if_eval(this as *mut Scope, (*this).arguments);
            if Scope::must_allocate(this as *mut Scope, (*this).arguments) && !Self::has_arguments_parameter(this) {
                // 'arguments' is used and does not refer to a function
                // parameter of the same name. If the arguments object
                // aliases formal parameters, we conservatively allocate
                // them specially in the loop below.
                has_mapped_arguments = matches!(Self::get_arguments_type(this), CreateArgumentsType::MappedArguments);
            } else {
                // 'arguments' is unused. Tell the code generator that it does not need to
                // allocate the arguments object by nulling out arguments.
                (*this).arguments = ptr::null_mut();
            }
        }
        // The same parameter may occur multiple times in the parameters list.
        // If it does, and if it is not copied into the context object, it must
        // receive the highest parameter index for that parameter; thus iteration
        // order is relevant!
        let mut i = Self::num_parameters(this).wrapping_sub(1);
        while i >= 0 {
            let var = *ZoneList::index(&raw const (*this).params, i);
            rt::dcheck!(!var.is_null());
            rt::dcheck!(!Self::has_rest(this) || var != Self::rest_parameter(this));
            rt::dcheck!(this as *mut Scope == Variable::scope(var));
            // Parameter is reachable through arguments.
            if !(*this).arguments.is_null() {
                Variable::set_is_used(var);
                if has_mapped_arguments {
                    Variable::set_maybe_assigned_2(var);
                    Variable::force_context_allocation(var);
                }
            }
            Self::allocate_parameter(this, var, i);
            i -= 1;
        }
        // If we have mapped arguments, do not use context cells.
        if has_mapped_arguments {
            Scope::set_has_context_cells(this as *mut Scope, false);
        }
    }

    #[inline(always)]
    pub unsafe fn allocate_parameter(this: *mut Self, var: *mut Variable, index: i32) {
        Scope::mark_maybe_assigned_if_eval(this as *mut Scope, var);
        if Scope::has_forced_context_allocation_for_parameters(this as *const Scope)
            || Scope::must_allocate_in_context(this as *mut Scope, var)
        {
            rt::dcheck!(Variable::is_unallocated(var) || Variable::is_context_slot(var));
            if Variable::is_unallocated(var) {
                Scope::allocate_heap_slot(this as *mut Scope, var);
            }
        } else if Variable::is_unallocated(var) {
            Variable::allocate_to(var, VariableLocation::PARAMETER, index);
        }
    }

    #[inline(always)]
    pub unsafe fn allocate_receiver(this: *mut Self) {
        if !Self::has_this_declaration(this) {
            return;
        }
        rt::dcheck!(!Self::receiver(this).is_null());
        rt::dcheck!(Variable::scope(Self::receiver(this)) == this as *mut Scope);
        Self::allocate_parameter(this, Self::receiver(this), -1);
    }
}

impl Scope {
    pub unsafe fn allocate_non_parameter_local(this: *mut Self, var: *mut Variable) {
        rt::dcheck!(Variable::scope(var) == this);
        if !Variable::is_unallocated(var) {
            return;
        }
        Self::mark_maybe_assigned_if_eval(this, var);
        if Self::must_allocate(this, var) {
            if Self::must_allocate_in_context(this, var) {
                Self::allocate_heap_slot(this, var);
                rt::dcheck!(
                    !Self::is_catch_scope(this) || Variable::index(var) == ContextField::THROWN_OBJECT_INDEX as i32
                );
            } else {
                Self::allocate_stack_slot(this, var);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn allocate_non_parameter_locals_and_declared_globals(this: *mut Self) {
        if Self::is_declaration_scope(this) && DeclarationScope::is_arrow_scope(Self::as_declaration_scope_mut(this)) {
            // In arrow functions, allocate non-temporaries first and then all the
            // temporaries to make the local variable ordering stable when reparsing to
            // collect source positions.
            let mut begin = ThreadedListBase::begin_mut(&raw mut (*this).locals);
            let end = ThreadedListBase::end_mut(&raw mut (*this).locals);
            while !begin.eq(end) {
                let local = *ThreadedListBaseIterator::deref(&raw mut begin);
                if !matches!(Variable::mode(local), VariableMode::Temporary) {
                    Self::allocate_non_parameter_local(this, local);
                }
                ThreadedListBaseIterator::inc(&raw mut begin);
            }
            let mut begin_2 = ThreadedListBase::begin_mut(&raw mut (*this).locals);
            let end_2 = ThreadedListBase::end_mut(&raw mut (*this).locals);
            while !begin_2.eq(end_2) {
                let local = *ThreadedListBaseIterator::deref(&raw mut begin_2);
                if matches!(Variable::mode(local), VariableMode::Temporary) {
                    Self::allocate_non_parameter_local(this, local);
                }
                ThreadedListBaseIterator::inc(&raw mut begin_2);
            }
        } else {
            let mut begin = ThreadedListBase::begin_mut(&raw mut (*this).locals);
            let end = ThreadedListBase::end_mut(&raw mut (*this).locals);
            while !begin.eq(end) {
                let local = *ThreadedListBaseIterator::deref(&raw mut begin);
                Self::allocate_non_parameter_local(this, local);
                ThreadedListBaseIterator::inc(&raw mut begin);
            }
        }
        if Self::is_declaration_scope(this) {
            DeclarationScope::allocate_locals(Self::as_declaration_scope_mut(this));
        }
    }
}

impl DeclarationScope {
    #[inline(always)]
    pub unsafe fn allocate_locals(this: *mut Self) {
        // For now, function must be allocated at the very end.  If it gets
        // allocated in the context, it must be the last slot in the context,
        // because of the current ScopeInfo implementation (see
        // ScopeInfo::ScopeInfo(FunctionScope* scope) constructor).
        if !(*this).function.is_null() {
            Scope::mark_maybe_assigned_if_eval(this as *mut Scope, (*this).function);
            if Scope::must_allocate(this as *mut Scope, (*this).function) {
                Scope::allocate_non_parameter_local(this as *mut Scope, (*this).function);
            } else {
                (*this).function = ptr::null_mut();
            }
        }
        rt::dcheck!(
            !Self::has_rest(this)
                || !Scope::must_allocate(this as *mut Scope, Self::rest_parameter(this))
                || !Variable::is_unallocated(Self::rest_parameter(this))
        );
        if !(*this).new_target.is_null() {
            Scope::mark_maybe_assigned_if_eval(this as *mut Scope, (*this).new_target);
            if !Scope::must_allocate(this as *mut Scope, (*this).new_target) {
                (*this).new_target = ptr::null_mut();
            }
        }
        Self::nullify_rare_variable_if(this, RareVariable::ThisFunction, move |var: *mut Variable| -> bool {
            Scope::mark_maybe_assigned_if_eval(this as *mut Scope, var);
            !Scope::must_allocate(this as *mut Scope, var)
        });
    }
}

impl ModuleScope {
    /// Set MODULE as VariableLocation for all variables that will live in a
    /// module's export table.
    pub unsafe fn allocate_module_variables(this: *mut Self) {
        let range = SourceTextModuleDescriptor::regular_imports(Self::module(this));
        let mut begin = MapPairZoneAllocator::begin(
            range
                as *const MapPairZoneAllocator<
                    *const AstRawString,
                    *mut SourceTextModuleDescriptorEntry,
                    AstRawStringComparer,
                    TreeNodeSourceTextModuleDescriptorEntry_2,
                >,
        );
        let end = MapPairZoneAllocator::end(
            range
                as *const MapPairZoneAllocator<
                    *const AstRawString,
                    *mut SourceTextModuleDescriptorEntry,
                    AstRawStringComparer,
                    TreeNodeSourceTextModuleDescriptorEntry_2,
                >,
        );
        while ne_tree_const_iterator(begin, end) {
            let it = MapConstIteratorSourceTextModuleDescriptorEntry_2::deref(&raw const begin);
            let var = Scope::lookup_local(this as *mut Scope, (*it).first);
            Variable::allocate_to(var, VariableLocation::MODULE, (*(*it).second).cell_index);
            rt::dcheck!(!Variable::is_export(var));
            MapConstIteratorSourceTextModuleDescriptorEntry_2::inc(&raw mut begin);
        }
        let range_2 = SourceTextModuleDescriptor::regular_exports(Self::module(this));
        let mut begin_2 =
            MultimapSourceTextModuleDescriptorEntry::begin(range_2 as *const MultimapSourceTextModuleDescriptorEntry);
        let end_2 =
            MultimapSourceTextModuleDescriptorEntry::end(range_2 as *const MultimapSourceTextModuleDescriptorEntry);
        while ne_tree_const_iterator(begin_2, end_2) {
            let it = MapConstIteratorSourceTextModuleDescriptorEntry_2::deref(&raw const begin_2);
            let var = Scope::lookup_local(this as *mut Scope, (*it).first);
            Variable::allocate_to(var, VariableLocation::MODULE, (*(*it).second).cell_index);
            rt::dcheck!(Variable::is_export(var));
            MapConstIteratorSourceTextModuleDescriptorEntry_2::inc(&raw mut begin_2);
        }
    }
}

impl Scope {
    /// An ID that uniquely identifies this scope within the script. Inner scopes
    /// have a higher ID than their outer scopes. ScopeInfo created from a scope
    /// has the same ID as the scope.
    /// Needs to be kept in sync with ScopeInfo::unique_id_in_script and
    /// SharedFunctionInfo::unique_id_in_script.
    pub unsafe fn unique_id_in_script(this: *const Self) -> i32 {
        // Script scopes start "before" the script to avoid clashing with a scope that
        // starts on character 0.
        if Self::is_script_scope(this)
            || matches!(Self::scope_type(this), ScopeType::EVAL_SCOPE)
            || matches!(Self::scope_type(this), ScopeType::MODULE_SCOPE)
        {
            return -2;
        }
        // Wrapped functions start before the function body, but after the script
        // start, to avoid clashing with a scope starting on character 0.
        if Self::is_wrapped_function(this) {
            return -1;
        }
        if Self::is_declaration_scope(this) {
            // Default constructors have the same start position as their parent class
            // scope. Use the next char position to distinguish this scope.
            return Self::start_position(this).wrapping_add(is_default_constructor(DeclarationScope::function_kind(
                Self::as_declaration_scope(this),
            )) as i32);
        }
        Self::start_position(this)
    }

    pub unsafe fn allocate_variables_recursively(this: *mut Self) {
        Self::for_each(this, |scope: *mut Self| -> ScopeIteration {
            // DCHECK(!scope->already_resolved);
            if was_lazily_parsed(scope) {
                return ScopeIteration::Continue;
            }
            rt::dcheck!(0 == (*scope).num_heap_slots);
            // Allocate variables for this scope.
            // Parameters must be allocated first, if any.
            if Self::is_declaration_scope(scope) {
                DeclarationScope::allocate_receiver(Self::as_declaration_scope_mut(scope));
                if Self::is_function_scope(scope) {
                    DeclarationScope::allocate_parameter_locals(Self::as_declaration_scope_mut(scope));
                }
            }
            Self::allocate_non_parameter_locals_and_declared_globals(scope);
            // If we need a context, ensure num_heap_slots includes space for the
            // context header.
            if (*scope).num_heap_slots > 0
                || Self::has_context_extension_slot(scope)
                || Self::force_context_for_language_mode(scope)
            {
                (*scope).num_heap_slots = (*scope).num_heap_slots.wrapping_add(Self::context_header_length(scope));
            }
            // If the number of context slots are over the function context threshold,
            // do not allocate context cells.
            if Self::is_function_scope(scope)
                && Self::context_local_count(scope) > V8_FLAGS.function_context_cells_max_size.to_value()
            {
                Self::set_has_context_cells(scope, false);
            }
            ScopeIteration::Descend
        });
    }
}

pub trait Create<IsolateT>: Sized {
    unsafe fn create(
        isolate: *mut IsolateT,
        zone: *mut Zone,
        scope: *mut Scope,
        outer_scope: MaybeDirectHandle<ScopeInfo>,
    ) -> Handle<ScopeInfo>;
}

impl DeclarationScope {
    /// Recalculate the private name context chain from the existing skip bit in
    /// preparation for AllocateScopeInfos. Because the private name scope is
    /// implemented with a skip bit for scopes in heritage position, that bit may
    /// need to be recomputed due scopes that do not need contexts.
    pub unsafe fn recalc_private_name_context_chain(this: *mut Self) {
        // The outermost scope in a class heritage expression is marked to skip the
        // class scope during private name resolution. It is possible, however, that
        // either the class scope won't require a Context and ScopeInfo, or the
        // outermost scope in the heritage position won't. Simply copying the bit from
        // full parse into the ScopeInfo will break lazy compilation. In the former
        // case the scope that is marked to skip its outer scope will incorrectly skip
        // a different class scope than the one we intended to skip. In the latter
        // case variables resolved through an inner scope will incorrectly check the
        // class scope since we lost the skip bit from the outermost heritage scope.
        //
        // This method fixes both cases by, in outermost to innermost order, copying
        // the value of the skip bit from outer scopes that don't require a Context.
        rt::dcheck!(Self::needs_private_name_context_chain_recalc(this));
        Scope::for_each(this as *mut Scope, |scope: *mut Scope| -> ScopeIteration {
            let outer = Scope::outer_scope(scope);
            if outer.is_null() {
                return ScopeIteration::Descend;
            }
            if !Scope::needs_context(outer) {
                Scope::set_private_name_lookup_skips_outer_class(
                    scope,
                    Scope::private_name_lookup_skips_outer_class(outer),
                );
            }
            if !Scope::is_function_scope(scope) || Self::should_eager_compile(Scope::as_declaration_scope_mut(scope)) {
                return ScopeIteration::Descend;
            }
            ScopeIteration::Continue
        });
    }

    pub unsafe fn record_needs_private_name_context_chain_recalc(this: *mut Self) {
        rt::dcheck!(Scope::get_closure_scope_mut(this as *mut Scope) == this);
        let mut scope = this;
        while !scope.is_null() {
            if Self::needs_private_name_context_chain_recalc(scope) {
                return;
            }
            Self::set_needs_private_name_context_chain_recalc(scope, true);
            scope = if !Scope::outer_scope(scope as *const Scope).is_null() {
                Scope::get_closure_scope_mut(Scope::outer_scope(scope as *const Scope))
            } else {
                ptr::null_mut()
            };
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Allocate ScopeInfos for top scope and any inner scopes that need them.
    /// Does nothing if ScopeInfo is already allocated.
    pub unsafe fn allocate_scope_infos_isolate(
        parse_info: *mut ParseInfo,
        script: DirectHandle<Script>,
        isolate: *mut Isolate,
    ) {
        let scope = FunctionLiteral::scope(ParseInfo::literal(parse_info));
        // No one else should have allocated a scope info for this scope yet.
        // DCHECK(scope->scope_info.is_null());
        let mut outer_scope = MaybeHandle::<ScopeInfo>::new();
        if !(*scope).base.outer_scope.is_null() {
            let outer = Scope::get_outer_scope_with_context(scope as *mut Scope);
            if !outer.is_null() {
                // DCHECK((std::is_same_v<Isolate, v8::internal::Isolate>));
                outer_scope = MaybeHandle::<ScopeInfo>::from_handle((*outer).scope_info);
                check!(
                    !ScopeInfo::is_empty(outer_scope.to_handle_checked().arrow().arrow()),
                    c"!outer_scope.ToHandleChecked()->IsEmpty()"
                );
            }
        }
        let infos = Script::infos(script.arrow().arrow().arrow());
        rt::scoped!(UnorderedMapScopeInfoHandle, scope_infos_to_reuse = UnorderedMapScopeInfoHandle::new());
        if *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(infos.arrow() as *const FixedArrayBase)) != 0 {
            let parse_info_sfi = FunctionLiteral::shared_function_info(ParseInfo::literal(parse_info)).deref();
            let outer: Tagged<ScopeInfo> = if SharedFunctionInfo::has_outer_scope_info(parse_info_sfi.arrow()) {
                SharedFunctionInfo::get_outer_scope_info(parse_info_sfi.arrow())
            } else {
                <Tagged<ScopeInfo>>::new()
            };
            // Look at all inner functions whether they have scope infos that we should
            // reuse. Also look at the compiled function itself, and reuse its function
            // scope info if it exists.
            let mut i = FunctionLiteral::function_literal_id(ParseInfo::literal(parse_info));
            while i <= ParseInfo::max_info_id(parse_info) {
                'next: {
                    let maybe_info =
                        TaggedArrayBase::get_with_acquire_load_tag::<
                            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
                        >(
                            infos.arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>, i as u32, ACQUIRE_LOAD
                        );
                    if maybe_info.base.is_weak_weak() {
                        let info =
                            TaggedObject::from_tagged_impl(maybe_info.base.get_heap_object_assume_weak_weak().base);
                        let mut scope_info: Tagged<ScopeInfo> = if is::<
                            Object,
                            _,
                            CastTraitsImpl<SharedFunctionInfo>,
                            CastTraitsSharedFunctionInfo,
                            (),
                            false,
                            (),
                            CastTraitsSharedFunctionInfo,
                            (),
                            _,
                            _,
                            _,
                            _,
                            _,
                        >(info)
                        {
                            let sfi = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(info);
                            if SharedFunctionInfo::has_scope_info(sfi.arrow()) {
                                SharedFunctionInfo::scope_info(sfi.arrow())
                            } else if SharedFunctionInfo::has_outer_scope_info(sfi.arrow()) {
                                SharedFunctionInfo::get_outer_scope_info(sfi.arrow())
                            } else {
                                break 'next;
                            }
                        } else {
                            cast::<ScopeInfo, Object, _, Tagged<ScopeInfo>>(info)
                        };
                        loop {
                            if scope_info.base.base.eq(outer.base.base) {
                                break;
                            }
                            let id = ScopeInfo::unique_id_in_script(scope_info.arrow());
                            let it =
                                UnorderedMapScopeInfoHandle::find_mut_2(&raw mut scope_infos_to_reuse, &raw const id);
                            if !eq(it, UnorderedMapScopeInfoHandle::end_mut(&raw mut scope_infos_to_reuse)) {
                                if (*it.arrow()).second.deref().base.base.eq(scope_info.base.base) {
                                    break;
                                }
                                // TODO(crbug.com/401059828): remove once crashes are gone.
                                let mut last_checked_field_index: i32 = 0;
                                let equal_scopes = ScopeInfo::equals(
                                    (*it.arrow()).second.arrow().arrow(),
                                    scope_info,
                                    &raw mut last_checked_field_index,
                                );
                                rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, script_name_or_url = UniquePtrArray_2::<[i8; 0], *mut i8>::new());
                                let mut script_name_or_url_length: usize = 0;
                                if is_string(Script::get_name_or_source_url(script.arrow().arrow().arrow())) {
                                    UniquePtrArray_2::assign_move(
                                        &raw mut script_name_or_url,
                                        &mut rt::scoped(String::to_c_string(
                                            cast::<String, Object, _, Tagged<String>>(Script::get_name_or_source_url(
                                                script.arrow().arrow().arrow(),
                                            ))
                                            .arrow(),
                                            &raw mut script_name_or_url_length,
                                        ))
                                        .0,
                                    );
                                }
                                rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, script_source = UniquePtrArray_2::<[i8; 0], *mut i8>::new());
                                let mut script_source_length: usize = 0;
                                rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, function_source = UniquePtrArray_2::<[i8; 0], *mut i8>::new());
                                let mut function_source_length: usize = 0;
                                if is_string_heap_object(Script::source(script.arrow().arrow().arrow()).base) {
                                    UniquePtrArray_2::assign_move(
                                        &raw mut script_source,
                                        &mut rt::scoped(String::to_c_string(
                                            cast::<String, Union<String, Undefined>, _, Tagged<String>>(
                                                Script::source(script.arrow().arrow().arrow()),
                                            )
                                            .arrow(),
                                            &raw mut script_source_length,
                                        ))
                                        .0,
                                    );
                                    UniquePtrArray_2::assign_move(
                                        &raw mut function_source,
                                        &mut rt::scoped(String::to_c_string_u32(
                                            cast::<String, Union<String, Undefined>, _, Tagged<String>>(
                                                Script::source(script.arrow().arrow().arrow()),
                                            )
                                            .arrow(),
                                            SharedFunctionInfo::start_position(parse_info_sfi.arrow()) as u32,
                                            SharedFunctionInfo::end_position(parse_info_sfi.arrow()).wrapping_sub(
                                                SharedFunctionInfo::start_position(parse_info_sfi.arrow()),
                                            ) as u32,
                                            &raw mut function_source_length,
                                        ))
                                        .0,
                                    );
                                }
                                rt::scoped!(vector<usize, allocator<usize>>, data = vector::from_initializer_list(initializer_list::of(&[
                                    HeapObject::ptr(scope_info.arrow() as *const HeapObject),
                                    HeapObject::ptr((*it.arrow()).second.arrow().arrow() as *const HeapObject),
                                    equal_scopes as usize,
                                    last_checked_field_index as usize,
                                    parse_info_sfi.base.base.ptr(),
                                    outer.base.base.ptr(),
                                    0xcafe0000,
                                    infos.base.base.ptr(),
                                    FunctionLiteral::function_literal_id(ParseInfo::literal(parse_info)) as usize,
                                    ParseInfo::max_info_id(parse_info) as usize,
                                    i as usize,
                                    0xcafe0001,
                                    info.base.ptr(),
                                    id as usize,
                                    if outer_scope.base.is_null() { 0 } else { HeapObject::ptr(outer_scope.to_handle_checked().arrow().arrow() as *const HeapObject) },
                                    0xcafe0002,
                                    if ScopeInfo::has_outer_scope_info(scope_info.arrow()) { ScopeInfo::outer_scope_info_2(scope_info.arrow()).base.base.ptr() } else { 0 },
                                    if ScopeInfo::has_outer_scope_info((*it.arrow()).second.arrow().arrow()) { ScopeInfo::outer_scope_info_2((*it.arrow()).second.arrow().arrow()).base.base.ptr() } else { 0 },
                                    0xcafe0003,
                                    HeapObject::ptr(script.arrow().arrow().arrow() as *const HeapObject),
                                    Script::get_name_or_source_url(script.arrow().arrow().arrow()).base.ptr(),
                                    SharedFunctionInfo::start_position(parse_info_sfi.arrow()) as usize,
                                    SharedFunctionInfo::end_position(parse_info_sfi.arrow()) as usize,
                                    0xcafe0004,
                                    Script::source(script.arrow().arrow().arrow()).base.base.ptr(),
                                    script_source.get() as usize,
                                    script_source_length,
                                    script_source.get().offset(SharedFunctionInfo::start_position(parse_info_sfi.arrow()) as isize) as usize,
                                    script_source.get().offset(SharedFunctionInfo::end_position(parse_info_sfi.arrow()) as isize) as usize,
                                    0xcafe0005,
                                    SharedFunctionInfo::name(parse_info_sfi.arrow()).base.base.ptr(),
                                    function_source.get() as usize,
                                    function_source_length,
                                    function_source.get().add(function_source_length) as usize,
                                    0xcafe0006,
                                    script_name_or_url_length,
                                    script_name_or_url.get() as usize,
                                    script_name_or_url.get().add(script_name_or_url_length) as usize,
                                    0xcafeffff,
                                ])));
                                let main_thread_isolate = Isolate::get_main_thread_isolate_unsafe(isolate);
                                let mode = StackTraceMode::IncludeStackTrace;
                                rt::local!(
                                    message = StackTraceFailureMessage::construct_usize(
                                        main_thread_isolate,
                                        mode,
                                        vector::index_mut(&raw mut data, 0),
                                        vector::size(&raw const data)
                                    )
                                );
                                StackTraceFailureMessage::print(message);
                                if equal_scopes {
                                    // Proceed execution if the scopes are structurally equal.
                                    // isolate->push_stack_trace_and_continue(...);
                                    Platform::dyn_dump_without_crashing(V8::get_current_platform());
                                    break;
                                }
                                // The scopes are different, stop here.
                                // isolate->push_stack_trace_and_die(...);
                                OS::abort();
                            }
                            *UnorderedMapScopeInfoHandle::index_copy_scope_info(
                                &raw mut scope_infos_to_reuse,
                                &raw const id,
                            ) = handle::<ScopeInfo, Tagged<ScopeInfo>>(scope_info, isolate);
                            if !ScopeInfo::has_outer_scope_info(scope_info.arrow()) {
                                break;
                            }
                            scope_info = ScopeInfo::outer_scope_info_2(scope_info.arrow());
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        Scope::allocate_scope_infos_recursively(
            scope as *mut Scope,
            isolate,
            outer_scope,
            &raw mut scope_infos_to_reuse,
        );
        // The debugger expects all shared function infos to contain a scope info.
        // Since the top-most scope will end up in a shared function info, make sure
        // it has one, even if it doesn't need a scope info.
        // TODO(yangguo): Remove this requirement.
        if (*scope).base.scope_info.base.is_null() {
            (*scope).base.scope_info = ScopeInfo::create_isolate(
                isolate,
                Scope::zone(scope as *const Scope),
                scope as *mut Scope,
                MaybeDirectHandle::from_maybe_handle(outer_scope),
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn allocate_scope_infos_local_isolate(
        parse_info: *mut ParseInfo,
        script: DirectHandle<Script>,
        isolate: *mut LocalIsolate,
    ) {
        let scope = FunctionLiteral::scope(ParseInfo::literal(parse_info));
        // No one else should have allocated a scope info for this scope yet.
        // DCHECK(scope->scope_info.is_null());
        let mut outer_scope = MaybeHandle::<ScopeInfo>::new();
        if !(*scope).base.outer_scope.is_null() {
            let outer = Scope::get_outer_scope_with_context(scope as *mut Scope);
            if !outer.is_null() {
                // DCHECK((std::is_same_v<Isolate, v8::internal::Isolate>));
                outer_scope = MaybeHandle::<ScopeInfo>::from_handle((*outer).scope_info);
                check!(
                    !ScopeInfo::is_empty(outer_scope.to_handle_checked().arrow().arrow()),
                    c"!outer_scope.ToHandleChecked()->IsEmpty()"
                );
            }
        }
        let infos = Script::infos(script.arrow().arrow().arrow());
        rt::scoped!(UnorderedMapScopeInfoHandle, scope_infos_to_reuse = UnorderedMapScopeInfoHandle::new());
        if *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(infos.arrow() as *const FixedArrayBase)) != 0 {
            let parse_info_sfi = FunctionLiteral::shared_function_info(ParseInfo::literal(parse_info)).deref();
            let outer: Tagged<ScopeInfo> = if SharedFunctionInfo::has_outer_scope_info(parse_info_sfi.arrow()) {
                SharedFunctionInfo::get_outer_scope_info(parse_info_sfi.arrow())
            } else {
                <Tagged<ScopeInfo>>::new()
            };
            // Look at all inner functions whether they have scope infos that we should
            // reuse. Also look at the compiled function itself, and reuse its function
            // scope info if it exists.
            let mut i = FunctionLiteral::function_literal_id(ParseInfo::literal(parse_info));
            while i <= ParseInfo::max_info_id(parse_info) {
                'next: {
                    let maybe_info =
                        TaggedArrayBase::get_with_acquire_load_tag::<
                            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
                        >(
                            infos.arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>, i as u32, ACQUIRE_LOAD
                        );
                    if maybe_info.base.is_weak_weak() {
                        let info =
                            TaggedObject::from_tagged_impl(maybe_info.base.get_heap_object_assume_weak_weak().base);
                        let mut scope_info: Tagged<ScopeInfo> = if is::<
                            Object,
                            _,
                            CastTraitsImpl<SharedFunctionInfo>,
                            CastTraitsSharedFunctionInfo,
                            (),
                            false,
                            (),
                            CastTraitsSharedFunctionInfo,
                            (),
                            _,
                            _,
                            _,
                            _,
                            _,
                        >(info)
                        {
                            let sfi = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(info);
                            if SharedFunctionInfo::has_scope_info(sfi.arrow()) {
                                SharedFunctionInfo::scope_info(sfi.arrow())
                            } else if SharedFunctionInfo::has_outer_scope_info(sfi.arrow()) {
                                SharedFunctionInfo::get_outer_scope_info(sfi.arrow())
                            } else {
                                break 'next;
                            }
                        } else {
                            cast::<ScopeInfo, Object, _, Tagged<ScopeInfo>>(info)
                        };
                        loop {
                            if scope_info.base.base.eq(outer.base.base) {
                                break;
                            }
                            let id = ScopeInfo::unique_id_in_script(scope_info.arrow());
                            let it =
                                UnorderedMapScopeInfoHandle::find_mut_2(&raw mut scope_infos_to_reuse, &raw const id);
                            if !eq(it, UnorderedMapScopeInfoHandle::end_mut(&raw mut scope_infos_to_reuse)) {
                                if (*it.arrow()).second.deref().base.base.eq(scope_info.base.base) {
                                    break;
                                }
                                // TODO(crbug.com/401059828): remove once crashes are gone.
                                let mut last_checked_field_index: i32 = 0;
                                let equal_scopes = ScopeInfo::equals(
                                    (*it.arrow()).second.arrow().arrow(),
                                    scope_info,
                                    &raw mut last_checked_field_index,
                                );
                                rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, script_name_or_url = UniquePtrArray_2::<[i8; 0], *mut i8>::new());
                                let mut script_name_or_url_length: usize = 0;
                                if is_string(Script::get_name_or_source_url(script.arrow().arrow().arrow())) {
                                    UniquePtrArray_2::assign_move(
                                        &raw mut script_name_or_url,
                                        &mut rt::scoped(String::to_c_string(
                                            cast::<String, Object, _, Tagged<String>>(Script::get_name_or_source_url(
                                                script.arrow().arrow().arrow(),
                                            ))
                                            .arrow(),
                                            &raw mut script_name_or_url_length,
                                        ))
                                        .0,
                                    );
                                }
                                rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, script_source = UniquePtrArray_2::<[i8; 0], *mut i8>::new());
                                let mut script_source_length: usize = 0;
                                rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, function_source = UniquePtrArray_2::<[i8; 0], *mut i8>::new());
                                let mut function_source_length: usize = 0;
                                if is_string_heap_object(Script::source(script.arrow().arrow().arrow()).base) {
                                    UniquePtrArray_2::assign_move(
                                        &raw mut script_source,
                                        &mut rt::scoped(String::to_c_string(
                                            cast::<String, Union<String, Undefined>, _, Tagged<String>>(
                                                Script::source(script.arrow().arrow().arrow()),
                                            )
                                            .arrow(),
                                            &raw mut script_source_length,
                                        ))
                                        .0,
                                    );
                                    UniquePtrArray_2::assign_move(
                                        &raw mut function_source,
                                        &mut rt::scoped(String::to_c_string_u32(
                                            cast::<String, Union<String, Undefined>, _, Tagged<String>>(
                                                Script::source(script.arrow().arrow().arrow()),
                                            )
                                            .arrow(),
                                            SharedFunctionInfo::start_position(parse_info_sfi.arrow()) as u32,
                                            SharedFunctionInfo::end_position(parse_info_sfi.arrow()).wrapping_sub(
                                                SharedFunctionInfo::start_position(parse_info_sfi.arrow()),
                                            ) as u32,
                                            &raw mut function_source_length,
                                        ))
                                        .0,
                                    );
                                }
                                rt::scoped!(vector<usize, allocator<usize>>, data = vector::from_initializer_list(initializer_list::of(&[
                                    HeapObject::ptr(scope_info.arrow() as *const HeapObject),
                                    HeapObject::ptr((*it.arrow()).second.arrow().arrow() as *const HeapObject),
                                    equal_scopes as usize,
                                    last_checked_field_index as usize,
                                    parse_info_sfi.base.base.ptr(),
                                    outer.base.base.ptr(),
                                    0xcafe0000,
                                    infos.base.base.ptr(),
                                    FunctionLiteral::function_literal_id(ParseInfo::literal(parse_info)) as usize,
                                    ParseInfo::max_info_id(parse_info) as usize,
                                    i as usize,
                                    0xcafe0001,
                                    info.base.ptr(),
                                    id as usize,
                                    if outer_scope.base.is_null() { 0 } else { HeapObject::ptr(outer_scope.to_handle_checked().arrow().arrow() as *const HeapObject) },
                                    0xcafe0002,
                                    if ScopeInfo::has_outer_scope_info(scope_info.arrow()) { ScopeInfo::outer_scope_info_2(scope_info.arrow()).base.base.ptr() } else { 0 },
                                    if ScopeInfo::has_outer_scope_info((*it.arrow()).second.arrow().arrow()) { ScopeInfo::outer_scope_info_2((*it.arrow()).second.arrow().arrow()).base.base.ptr() } else { 0 },
                                    0xcafe0003,
                                    HeapObject::ptr(script.arrow().arrow().arrow() as *const HeapObject),
                                    Script::get_name_or_source_url(script.arrow().arrow().arrow()).base.ptr(),
                                    SharedFunctionInfo::start_position(parse_info_sfi.arrow()) as usize,
                                    SharedFunctionInfo::end_position(parse_info_sfi.arrow()) as usize,
                                    0xcafe0004,
                                    Script::source(script.arrow().arrow().arrow()).base.base.ptr(),
                                    script_source.get() as usize,
                                    script_source_length,
                                    script_source.get().offset(SharedFunctionInfo::start_position(parse_info_sfi.arrow()) as isize) as usize,
                                    script_source.get().offset(SharedFunctionInfo::end_position(parse_info_sfi.arrow()) as isize) as usize,
                                    0xcafe0005,
                                    SharedFunctionInfo::name(parse_info_sfi.arrow()).base.base.ptr(),
                                    function_source.get() as usize,
                                    function_source_length,
                                    function_source.get().add(function_source_length) as usize,
                                    0xcafe0006,
                                    script_name_or_url_length,
                                    script_name_or_url.get() as usize,
                                    script_name_or_url.get().add(script_name_or_url_length) as usize,
                                    0xcafeffff,
                                ])));
                                let main_thread_isolate = LocalIsolate::get_main_thread_isolate_unsafe(isolate);
                                let mode = StackTraceMode::DontIncludeStackTrace;
                                rt::local!(
                                    message = StackTraceFailureMessage::construct_usize(
                                        main_thread_isolate,
                                        mode,
                                        vector::index_mut(&raw mut data, 0),
                                        vector::size(&raw const data)
                                    )
                                );
                                StackTraceFailureMessage::print(message);
                                if equal_scopes {
                                    // Proceed execution if the scopes are structurally equal.
                                    // isolate->push_stack_trace_and_continue(...);
                                    Platform::dyn_dump_without_crashing(V8::get_current_platform());
                                    break;
                                }
                                // The scopes are different, stop here.
                                // isolate->push_stack_trace_and_die(...);
                                OS::abort();
                            }
                            *UnorderedMapScopeInfoHandle::index_copy_scope_info(
                                &raw mut scope_infos_to_reuse,
                                &raw const id,
                            ) = handle_local_isolate::<ScopeInfo, Tagged<ScopeInfo>>(scope_info, isolate);
                            if !ScopeInfo::has_outer_scope_info(scope_info.arrow()) {
                                break;
                            }
                            scope_info = ScopeInfo::outer_scope_info_2(scope_info.arrow());
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        Scope::allocate_scope_infos_recursively(
            scope as *mut Scope,
            isolate,
            outer_scope,
            &raw mut scope_infos_to_reuse,
        );
        // The debugger expects all shared function infos to contain a scope info.
        // Since the top-most scope will end up in a shared function info, make sure
        // it has one, even if it doesn't need a scope info.
        // TODO(yangguo): Remove this requirement.
        if (*scope).base.scope_info.base.is_null() {
            (*scope).base.scope_info = ScopeInfo::create_local_isolate(
                isolate,
                Scope::zone(scope as *const Scope),
                scope as *mut Scope,
                MaybeDirectHandle::from_maybe_handle(outer_scope),
            );
        }
    }
}

rt::forward!(DeclarationScope as AllocateScopeInfos<Isolate>: allocate_scope_infos(parse_info: *mut ParseInfo, script: DirectHandle<Script>, isolate: *mut Isolate) = Self::allocate_scope_infos_isolate);
rt::forward!(DeclarationScope as AllocateScopeInfos<LocalIsolate>: allocate_scope_infos(parse_info: *mut ParseInfo, script: DirectHandle<Script>, isolate: *mut LocalIsolate) = Self::allocate_scope_infos_local_isolate);

impl Scope {
    pub unsafe fn context_local_count(this: *const Self) -> i32 {
        rt::dcheck!(!Self::from_scope_info(this));
        if Self::num_heap_slots(this) == 0 {
            return 0;
        }
        let function: *mut Variable = if Self::is_function_scope(this) {
            DeclarationScope::function_var(Self::as_declaration_scope(this))
        } else {
            ptr::null_mut()
        };
        let is_function_var_in_context = !function.is_null() && Variable::is_context_slot(function);
        Self::num_heap_slots(this)
            .wrapping_sub(Self::context_header_length(this))
            .wrapping_sub(if is_function_var_in_context { 1 } else { 0 })
    }
}

pub unsafe fn is_complementary_accessor_pair(a: VariableMode, b: VariableMode) -> bool {
    match a {
        VariableMode::PrivateGetterOnly => matches!(b, VariableMode::PrivateSetterOnly),
        VariableMode::PrivateSetterOnly => matches!(b, VariableMode::PrivateGetterOnly),
        _ => false,
    }
}

impl ClassScope {
    /// Declare a private name in the private name map and add it to the
    /// local variables of this scope.
    pub unsafe fn declare_private_name(
        this: *mut Self,
        name: *const AstRawString,
        mode: VariableMode,
        is_static_flag: IsStaticFlag,
        was_added: *mut bool,
    ) -> *mut Variable {
        let result = VariableMap::declare(
            &raw mut (*Self::ensure_rare_data(this)).private_name_map,
            Scope::zone(this as *const Scope),
            this as *mut Scope,
            name,
            mode,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::NeedsInitialization,
            MaybeAssignedFlag::NotAssigned,
            is_static_flag,
            was_added,
        );
        if *was_added {
            ThreadedListBase::add(&raw mut (*this).base.locals, result);
            if Variable::is_static(result) && is_private_method_or_accessor_variable_mode(Variable::mode(result)) {
                Self::set_has_static_private_methods(this, true);
            }
        } else if is_complementary_accessor_pair(Variable::mode(result), mode)
            && Variable::is_static_flag(result) == is_static_flag
        {
            *was_added = true;
            Variable::set_mode(result, VariableMode::PrivateGetterAndSetter);
        }
        Variable::force_context_allocation(result);
        result
    }

    /// Lookup a private name from the local private name map of the current
    /// scope.
    pub unsafe fn lookup_local_private_name(this: *mut Self, name: *const AstRawString) -> *mut Variable {
        let rare_data = Self::get_rare_data(this);
        if rare_data.is_null() {
            return ptr::null_mut();
        }
        VariableMap::lookup(&raw mut (*rare_data).private_name_map, name)
    }

    /// Get the current tail of unresolved private names to be used to
    /// reset the tail.
    pub unsafe fn get_unresolved_private_name_tail(
        this: *mut Self,
    ) -> ThreadedListBaseIterator<VariableProxy, UnresolvedNext> {
        let rare_data = Self::get_rare_data(this);
        if rare_data.is_null() {
            return ThreadedListBaseIterator::<VariableProxy, UnresolvedNext>::new();
        }
        UnresolvedList::end_mut(&raw mut (*rare_data).unresolved_private_names)
    }

    /// Reset the tail of unresolved private names, discard everything
    /// between the tail passed into this method and the current tail.
    pub unsafe fn reset_unresolved_private_name_tail(
        this: *mut Self,
        tail: ThreadedListBaseIterator<VariableProxy, UnresolvedNext>,
    ) {
        let rare_data = Self::get_rare_data(this);
        if rare_data.is_null() || UnresolvedList::end_mut(&raw mut (*rare_data).unresolved_private_names).eq(tail) {
            return;
        }
        let tail_is_empty = tail.eq(ThreadedListBaseIterator::<VariableProxy, UnresolvedNext>::new());
        if tail_is_empty {
            // If the saved tail is empty, the list used to be empty, so clear it.
            UnresolvedList::clear(&raw mut (*rare_data).unresolved_private_names);
        } else {
            UnresolvedList::rewind(&raw mut (*rare_data).unresolved_private_names, tail);
        }
    }

    /// Migrate private names added between the tail passed into this method
    /// and the current tail.
    pub unsafe fn migrate_unresolved_private_name_tail(
        this: *mut Self,
        ast_node_factory: *mut AstNodeFactory,
        tail: ThreadedListBaseIterator<VariableProxy, UnresolvedNext>,
    ) {
        let rare_data = Self::get_rare_data(this);
        if rare_data.is_null() || UnresolvedList::end_mut(&raw mut (*rare_data).unresolved_private_names).eq(tail) {
            return;
        }
        rt::local!(migrated_names = UnresolvedList::construct());
        // If the saved tail is empty, the list used to be empty, so we should
        // migrate everything after the head.
        let tail_is_empty = tail.eq(ThreadedListBaseIterator::<VariableProxy, UnresolvedNext>::new());
        let mut it: ThreadedListBaseIterator<VariableProxy, UnresolvedNext> = if tail_is_empty {
            UnresolvedList::begin_mut_variable_proxy(&raw mut (*rare_data).unresolved_private_names)
        } else {
            tail
        };
        while !{
            let a = UnresolvedList::end_mut(&raw mut (*rare_data).unresolved_private_names);
            it.eq(a)
        } {
            let proxy = *ThreadedListBaseIterator::deref(&raw mut it);
            let copy = AstNodeFactory::copy_variable_proxy(ast_node_factory, proxy);
            UnresolvedList::add(migrated_names, copy);
            ThreadedListBaseIterator::inc(&raw mut it);
        }
        // Replace with the migrated copies.
        if tail_is_empty {
            UnresolvedList::clear(&raw mut (*rare_data).unresolved_private_names);
        } else {
            UnresolvedList::rewind(&raw mut (*rare_data).unresolved_private_names, tail);
        }
        UnresolvedList::append(&raw mut (*rare_data).unresolved_private_names, migrated_names);
    }

    /// Lookup a private name from the scope info of the current scope.
    pub unsafe fn lookup_private_name_in_scope_info(this: *mut Self, name: *const AstRawString) -> *mut Variable {
        rt::dcheck!(!(*this).base.scope_info.base.is_null());
        rt::dcheck!(Self::lookup_local_private_name(this, name).is_null());
        let mut lookup_result = rt::room!(VariableLookupResult);
        let index = ScopeInfo::context_slot_index_with_lookup_result(
            (*this).base.scope_info.arrow().arrow(),
            Tagged::from_tagged(AstRawString::string(name).deref()),
            &raw mut lookup_result,
        );
        if index < 0 {
            return ptr::null_mut();
        }
        rt::dcheck!(is_immutable_lexical_or_private_variable_mode(lookup_result.mode));
        rt::dcheck!(matches!(lookup_result.init_flag, InitializationFlag::NeedsInitialization));
        rt::dcheck!(matches!(lookup_result.maybe_assigned_flag, MaybeAssignedFlag::NotAssigned));
        // Add the found private name to the map to speed up subsequent
        // lookups for the same name.
        let mut was_added = false;
        let var = Self::declare_private_name(
            this,
            name,
            lookup_result.mode,
            lookup_result.is_static_flag,
            &raw mut was_added,
        );
        rt::dcheck!(was_added);
        Variable::allocate_to(var, VariableLocation::CONTEXT, index);
        var
    }

    /// Find the private name declared in the private name map first,
    /// if it cannot be found there, try scope info if there is any.
    /// Returns nullptr if it cannot be found.
    pub unsafe fn lookup_private_name(this: *mut Self, proxy: *mut VariableProxy) -> *mut Variable {
        rt::dcheck!(!VariableProxy::is_resolved(proxy));
        {
            rt::local!(scope_iter = PrivateNameScopeIterator::construct(this as *mut Scope));
            while !PrivateNameScopeIterator::done(scope_iter) {
                let scope = PrivateNameScopeIterator::get_scope(scope_iter);
                // Try finding it in the private name map first, if it can't be found,
                // try the deserialized scope info.
                let mut var = Self::lookup_local_private_name(scope, VariableProxy::raw_name(proxy));
                if var.is_null() && !(*scope).base.scope_info.base.is_null() {
                    var = Self::lookup_private_name_in_scope_info(scope, VariableProxy::raw_name(proxy));
                }
                if !var.is_null() {
                    return var;
                }
                PrivateNameScopeIterator::next(scope_iter);
            }
        }
        ptr::null_mut()
    }

    /// Try resolving all unresolved private names found in the current scope.
    /// Called from DeclarationScope::allocate_variables() when reparsing a
    /// method to generate code or when eval() is called to access private names.
    /// If there are any private names that cannot be resolved, returns false.
    pub unsafe fn resolve_private_names(this: *mut Self, info: *mut ParseInfo) -> bool {
        let rare_data = Self::get_rare_data(this);
        if rare_data.is_null() || UnresolvedList::is_empty(&raw const (*rare_data).unresolved_private_names) {
            return true;
        }
        let list = &raw mut (*rare_data).unresolved_private_names;
        let mut begin = UnresolvedList::begin_mut_variable_proxy(list);
        let end = UnresolvedList::end_mut(list);
        while !begin.eq(end) {
            let proxy = *ThreadedListBaseIterator::deref(&raw mut begin);
            let var = Self::lookup_private_name(this, proxy);
            if var.is_null() {
                // It's only possible to fail to resolve private names here if
                // this is at the top level or the private name is accessed through eval.
                rt::dcheck!((*ParseInfo::flags(info)).is_eval() || Scope::is_script_scope((*this).base.outer_scope));
                let loc = VariableProxy::location(proxy);
                PendingCompilationErrorHandler::report_message_at_ast_raw_string(
                    ParseInfo::pending_error_handler(info),
                    loc.beg_pos,
                    loc.end_pos,
                    MessageTemplate::InvalidPrivateFieldResolution,
                    VariableProxy::raw_name(proxy),
                );
                return false;
            } else {
                VariableProxy::bind_to(proxy, var, BindingMode::MarkUse);
            }
            ThreadedListBaseIterator::inc(&raw mut begin);
        }
        // By now all unresolved private names should be resolved so
        // clear the list.
        UnresolvedList::clear(list);
        true
    }

    /// Called after the entire class literal is parsed.
    /// - If we are certain a private name cannot be resolve, return that
    ///   variable proxy.
    /// - If we find the private name in the scope chain, return nullptr.
    ///   If the name is found in the current class scope, resolve it
    ///   immediately.
    /// - If we are not sure if the private name can be resolved or not yet,
    ///   return nullptr.
    pub unsafe fn resolve_private_names_partially(this: *mut Self) -> *mut VariableProxy {
        let rare_data = Self::get_rare_data(this);
        if rare_data.is_null() || UnresolvedList::is_empty(&raw const (*rare_data).unresolved_private_names) {
            return ptr::null_mut();
        }
        rt::local!(private_name_scope_iter = PrivateNameScopeIterator::construct(this as *mut Scope));
        PrivateNameScopeIterator::next(private_name_scope_iter);
        let unresolved = &raw mut (*rare_data).unresolved_private_names;
        let has_private_names = TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::capacity(
            &raw const (*rare_data).private_name_map.base.base,
        ) > 0;
        // If the class itself does not have private names, nor does it have
        // an outer private name scope, then we are certain any private name access
        // inside cannot be resolved.
        if !has_private_names
            && PrivateNameScopeIterator::done(private_name_scope_iter)
            && !UnresolvedList::is_empty(unresolved)
        {
            return UnresolvedList::first(unresolved);
        }
        let mut proxy = UnresolvedList::first(unresolved);
        while !proxy.is_null() {
            rt::dcheck!(VariableProxy::is_private_name(proxy));
            let next = VariableProxy::next_unresolved(proxy);
            UnresolvedList::remove(unresolved, proxy);
            let mut var: *mut Variable = ptr::null_mut();
            // If we can find private name in the current class scope, we can bind
            // them immediately because it's going to shadow any outer private names.
            if has_private_names {
                var = Self::lookup_local_private_name(this, VariableProxy::raw_name(proxy));
                if !var.is_null() {
                    Variable::set_is_used(var);
                    VariableProxy::bind_to(proxy, var, BindingMode::MarkUse);
                    // If the variable being accessed is a static private method, we need to
                    // save the class variable in the context to check that the receiver is
                    // the class during runtime.
                    if Variable::is_static(var) && is_private_method_or_accessor_variable_mode(Variable::mode(var)) {
                        Self::set_has_explicit_static_private_methods_access(this, true);
                    }
                }
            }
            // If the current scope does not have declared private names,
            // try looking from the outer class scope later.
            if var.is_null() {
                // There's no outer private name scope so we are certain that the variable
                // cannot be resolved later.
                if PrivateNameScopeIterator::done(private_name_scope_iter) {
                    return proxy;
                }
                // The private name may be found later in the outer private name scope, so
                // push it to the outer scope.
                PrivateNameScopeIterator::add_unresolved_private_name(private_name_scope_iter, proxy);
            }
            proxy = next;
        }
        // DCHECK(unresolved.is_empty());
        ptr::null_mut()
    }

    pub unsafe fn declare_brand_variable(
        this: *mut Self,
        ast_value_factory: *mut AstValueFactory,
        is_static_flag: IsStaticFlag,
        class_token_pos: i32,
    ) -> *mut Variable {
        rt::dcheck!(!!Self::get_rare_data(this).is_null() || (*Self::get_rare_data(this)).brand.is_null());
        let mut was_added = false;
        let brand = Scope::declare(
            this as *mut Scope,
            Scope::zone(this as *const Scope),
            AstValueFactory::dot_brand_string(ast_value_factory),
            VariableMode::Const,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::NeedsInitialization,
            MaybeAssignedFlag::NotAssigned,
            &raw mut was_added,
        );
        rt::dcheck!(was_added);
        Variable::set_is_static_flag(brand, is_static_flag);
        Variable::force_context_allocation(brand);
        Variable::set_is_used(brand);
        (*Self::ensure_rare_data(this)).brand = brand;
        Variable::set_initializer_position(brand, class_token_pos);
        brand
    }

    pub unsafe fn declare_class_variable(
        this: *mut Self,
        ast_value_factory: *mut AstValueFactory,
        name: *const AstRawString,
        class_token_pos: i32,
    ) -> *mut Variable {
        rt::dcheck!((*this).class_variable.is_null());
        rt::dcheck!(!name.is_null());
        let mut was_added = false;
        (*this).class_variable = Scope::declare(
            this as *mut Scope,
            Scope::zone(this as *const Scope),
            if AstRawString::is_empty(name) { AstValueFactory::dot_string(ast_value_factory) } else { name },
            VariableMode::Const,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::NeedsInitialization,
            MaybeAssignedFlag::NotAssigned,
            &raw mut was_added,
        );
        rt::dcheck!(was_added);
        Variable::set_initializer_position((*this).class_variable, class_token_pos);
        (*this).class_variable
    }
}

impl PrivateNameScopeIterator {
    pub unsafe fn construct(this: *mut Self, start: *mut Scope) {
        (*this).skipped_any_scopes = false;
        (*this).start_scope = start;
        (*this).current_scope = start;
        if !Scope::is_class_scope(start) || ClassScope::is_parsing_heritage(Scope::as_class_scope_mut(start)) {
            Self::next(this);
        }
    }

    pub unsafe fn next(this: *mut Self) {
        rt::dcheck!(!Self::done(this));
        let mut inner = (*this).current_scope;
        let mut scope = Scope::outer_scope(inner);
        while !scope.is_null() {
            if Scope::is_class_scope(scope) {
                if !Scope::private_name_lookup_skips_outer_class(inner) {
                    (*this).current_scope = scope;
                    return;
                }
                (*this).skipped_any_scopes = true;
            }
            inner = scope;
            scope = Scope::outer_scope(scope);
        }
        (*this).current_scope = ptr::null_mut();
    }

    /// Add an unresolved private name to the current scope.
    pub unsafe fn add_unresolved_private_name(this: *mut Self, proxy: *mut VariableProxy) {
        // During a reparse, current_scope->already_resolved may be true here,
        // because the class scope is deserialized while the function scope inside may
        // be new.
        rt::dcheck!(!VariableProxy::is_resolved(proxy));
        rt::dcheck!(VariableProxy::is_private_name(proxy));
        // Use dynamic lookup for top-level scopes in debug-evaluate.
        if Self::done(this) {
            Scope::force_dynamic_lookup((*this).start_scope, proxy);
            return;
        }
        UnresolvedList::add(
            &raw mut (*ClassScope::ensure_rare_data(Self::get_scope(this))).unresolved_private_names,
            proxy,
        );
        // Any closure scope that contain uses of private names that skips over a
        // class scope due to heritage expressions need private name context chain
        // recalculation, since not all scopes require a Context or ScopeInfo. See
        // comment in DeclarationScope::recalc_private_name_context_chain.
        if (*this).skipped_any_scopes {
            DeclarationScope::record_needs_private_name_context_chain_recalc(Scope::get_closure_scope_mut(
                (*this).start_scope,
            ));
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/ast/scopes.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
