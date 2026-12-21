// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/scopes.cc, src/ast/scopes.h

use crate::include::v8_maybe::NewWithZone;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::ne_tree_const_iterator;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator};
use crate::lib::optional::optional_3;
use crate::lib::unordered_map::{UnorderedMapScopeInfoHandle, eq};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::ast::ast::{
    AstNodeFactory, BindingMode, Declaration, SloppyBlockFunctionStatement, Statement, UnresolvedNext, VariableProxy,
};
use crate::src::ast::ast_value_factory::{AstRawString, AstValueFactory};
use crate::src::ast::modules::SourceTextModuleDescriptor;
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
use crate::src::base::logging::{check, check_eq, check_implies};
use crate::src::base::platform::platform::OS;
use crate::src::base::pointer_with_payload::PointerWithPayload;
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator, UnresolvedList};
use crate::src::base::vector::{Vector, vector_of};
use crate::src::common::assert_scope::AllowHandleDereference;
use crate::src::common::globals::{
    ACQUIRE_LOAD, CreateArgumentsType, InitializationFlag, IsStaticFlag, LANGUAGE_MODE_SIZE, LanguageMode,
    LookupHoistingMode, MaybeAssignedFlag, NO_SOURCE_POSITION, REPLMode, ScopeType, VariableKind, VariableLocation,
    VariableMode, is_lexical_variable_mode, is_private_method_or_accessor_variable_mode, is_sloppy, is_strict,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, StackTraceFailureMessage, StackTraceMode};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle_2, handle, handle_local_isolate};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::init::v8::V8;
use crate::src::objects::casting::{CastTraitsImpl, cast, is};
use crate::src::objects::contexts::ContextField;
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
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::Union;
use crate::src::parsing::parse_info::ParseInfo;
use crate::src::parsing::parser::{DeserializeScopeChain, Parser};
use crate::src::parsing::preparse_data::PreparseDataBuilder;
use crate::src::parsing::token::TokenValue;
use crate::src::sandbox::check::sbxcheck;
use crate::src::zone::zone::{Construct, Zone, ZoneAllocationPolicy};
use crate::src::zone::zone_list::ZoneList;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::common::globals::is_declared_variable_mode, src::common::globals::is_dynamic_variable_mode,
    src::common::globals::is_immutable_lexical_or_private_variable_mode, src::objects::function_kind::is_module,
};

/// The free variables of an inner function that the PreParser has just finished,
/// on their way to the scope around it. That scope gets most names once only,
/// however often its inner functions use them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeVariables {
    pub references: vector<FreeVariablesReference, allocator<FreeVariablesReference>>,
    pub seen: [FreeVariablesSeen; FreeVariables::SEEN_SIZE as usize],
    /// The scope that got the last free variables, or nullptr.
    pub scope: Ptr<Scope>,
    pub round: u32,
}
const _: () = assert!(FreeVariables::SEEN_SIZE > 0 && (FreeVariables::SEEN_SIZE & (FreeVariables::SEEN_SIZE - 1)) == 0);

impl FreeVariables {
    #[inline]
    pub unsafe fn destroy(&self) { self.references.destroy(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeVariablesReference {
    pub name: Ptr<AstRawString>,
    pub position: i32,
    pub is_assigned: bool,
}

/// What {scope} got already. A new name takes the place of an older one with
/// the same hash bits, which then can get into the list a second time.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeVariablesSeen {
    pub name: Ptr<AstRawString>,
    pub round: u32,
    pub is_assigned: bool,
}

impl FreeVariables {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().references = vector::<FreeVariablesReference, allocator<FreeVariablesReference>>::new();
        rt::construct_array(self.seen.p().cast::<FreeVariablesSeen>(), rt::len(self.seen.p()), |e_1| {
            *e_1.m() = FreeVariablesSeen::new()
        });
        self.m().scope = Ptr::null();
        self.m().round = 0;
    }

    #[inline]
    pub unsafe fn add(&self, proxy: Ptr<VariableProxy>) {
        self.add_free_variables_reference(FreeVariablesReference {
            name: proxy.raw_name(),
            position: proxy.position(),
            is_assigned: proxy.is_assigned(),
        });
    }

    #[inline]
    pub unsafe fn add_free_variables_reference(&self, reference: FreeVariablesReference) {
        self.references.push_back_copy(reference);
    }

    /// Has to be called when the last scope that got variables lost its unresolved
    /// list, or its memory.
    #[inline]
    pub unsafe fn forget_scope(&self) { self.m().scope = Ptr::null(); }
}

impl FreeVariablesSeen {
    #[inline]
    pub unsafe fn new() -> Self { Self { name: Ptr::null(), round: 0, is_assigned: false } }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().name = other.name;
        self.m().round = other.round;
        self.m().is_assigned = other.is_assigned;
        self.p()
    }
}

impl FreeVariables {
    pub const SEEN_SIZE: i32 = 128;

    /// Whether nothing like this was added in this round.
    #[inline]
    pub unsafe fn is_new(&self, reference: FreeVariablesReference) -> bool {
        let seen = self
            .seen
            .p()
            .cast::<FreeVariablesSeen>()
            .offset((reference.name.hash() & (Self::SEEN_SIZE - 1) as u32) as isize);
        if seen.name == reference.name && seen.round == self.round && (seen.is_assigned || !reference.is_assigned) {
            return false;
        }
        seen.assign_move(Ptr::to(&mut FreeVariablesSeen {
            name: reference.name,
            round: self.round,
            is_assigned: reference.is_assigned,
        }));
        true
    }
}

/// A hash map to support fast variable declaration and lookup.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableMap {
    pub base: PointerTemplateHashMapImpl<ZoneAllocationPolicy>,
}

rt::derives!(VariableMap, base: PointerTemplateHashMapImpl<ZoneAllocationPolicy>);

impl VariableMap {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        <PointerTemplateHashMapImpl<ZoneAllocationPolicy>>::assign_move(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.allocator().zone() }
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
    pub outer_scope: Ptr<Scope>,
    /// an inner scope of this scope
    pub inner_scope: Ptr<Scope>,
    /// a sibling inner scope of the outer scope of this scope.
    pub sibling: Ptr<Scope>,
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
    pub scope_info: Handle_2<ScopeInfo>,
    /// Source positions.
    pub start_position: i32,
    pub end_position: i32,
    /// Computed via allocate_variables.
    pub num_stack_slots: i32,
    pub num_heap_slots: i32,
    /// The scope type.
    pub scope_type: ScopeType,
    pub has_removed_inner_function: bool,
    /// Whether this is an arrow function that uses the |this| of a function around
    /// it, itself or in an arrow function inside.
    pub uses_outer_this: bool,
    pub flags: u32,
}
// Scope-specific information computed during parsing.
//
// The language mode of this scope.
const _: () = assert!(LANGUAGE_MODE_SIZE == 2);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeSnapshot {
    pub outer_scope: Ptr<Scope>,
    pub declaration_scope: Ptr<Scope>,
    pub top_inner_scope: Ptr<Scope>,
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
    pub unsafe fn destroy(&self) {
        // Restore eval flags from before the scope was active.
        if self.sloppy_eval_can_extend_vars {
            self.declaration_scope.set_is_dynamic_scope(true);
            self.declaration_scope.set_sloppy_eval_can_extend_vars(true);
        }
        if self.declaration_scope_calls_eval {
            self.declaration_scope.set_calls_eval(true);
        }
        if self.calls_eval {
            self.outer_scope.set_calls_eval(true);
        }
    }
}

impl rt::Destroy for ScopeSnapshot {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopeSnapshot) { ScopeSnapshot::destroy(&*this) }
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
    pub unsafe fn from_scope_info(&self) -> bool { !self.scope_info.base.is_null() }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.variables.zone() }

    #[inline]
    pub unsafe fn set_must_use_preparse_data(&self) {
        if self.must_use_preparsed_scope_data() {
            return;
        }
        self.set_must_use_preparsed_scope_data(true);
        if !self.outer_scope.is_null() {
            self.outer_scope.set_must_use_preparse_data();
        }
    }

    #[inline]
    pub unsafe fn must_use_preparsed_scope_data(&self) -> bool {
        <BitField<bool, 10, 1>>::decode::<{ <BitField<bool, 10, 1>>::MASK_BOOL }>(self.flags)
    }

    // ---------------------------------------------------------------------------
    // Declarations

    /// Lookup a variable in this scope. Returns the variable or nullptr if not
    /// found.
    #[inline]
    // DCHECK(scope_info.is_null());
    pub unsafe fn lookup_local(&self, name: Ptr<AstRawString>) -> Ptr<Variable> { self.variables.lookup(name) }

    /// Declarations list.
    #[inline]
    pub unsafe fn declarations(&self) -> Ptr<ThreadedListBase<Declaration>> { self.decls.p() }

    #[inline]
    pub unsafe fn locals(&self) -> Ptr<ThreadedListBase<Variable>> { self.locals.p() }

    /// Create a new unresolved variable.
    #[inline]
    pub unsafe fn new_unresolved(
        &self,
        factory: Ptr<AstNodeFactory>,
        name: Ptr<AstRawString>,
        start_pos: i32,
        kind: VariableKind,
    ) -> Ptr<VariableProxy> {
        // DCHECK_IMPLIES(already_resolved, reparsing_for_class_initializer);
        rt::dcheck!(factory.zone() == self.zone());
        let proxy = factory.new_variable_proxy_ast_raw_string(name, kind, start_pos);
        self.add_unresolved(proxy);
        proxy
    }

    #[inline]
    pub unsafe fn record_inner_scope_eval_call(&self) {
        self.set_inner_scope_calls_eval(true);
        let mut scope = self.outer_scope();
        while !scope.is_null() {
            if scope.inner_scope_calls_eval() {
                return;
            }
            scope.set_inner_scope_calls_eval(true);
            scope = scope.outer_scope();
        }
    }

    /// Set the language mode flag (unless disabled by a global flag).
    #[inline]
    pub unsafe fn set_language_mode(&self, language_mode: LanguageMode) {
        rt::dcheck!(!self.is_module_scope() || is_strict(language_mode));
        self.set_language_mode_2(language_mode);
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
    pub unsafe fn set_nonlinear(&self) { self.set_scope_nonlinear(true); }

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
    pub unsafe fn start_position(&self) -> i32 { self.start_position }

    #[inline]
    pub unsafe fn set_start_position(&self, statement_pos: i32) { self.m().start_position = statement_pos; }

    #[inline]
    pub unsafe fn end_position(&self) -> i32 { self.end_position }

    #[inline]
    pub unsafe fn set_end_position(&self, statement_pos: i32) { self.m().end_position = statement_pos; }

    /// Scopes created for desugaring are hidden. I.e. not visible to the debugger.
    #[inline]
    pub unsafe fn is_hidden(&self) -> bool {
        <BitField<bool, 4, 1>>::decode::<{ <BitField<bool, 4, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_is_hidden(&self) {
        self.m().flags =
            <BitField<bool, 4, 1>>::update::<{ <BitField<bool, 4, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_4 }>(
                self.flags, true,
            );
    }

    #[inline]
    pub unsafe fn has_forced_context_allocation_for_parameters(&self) -> bool {
        <BitField<bool, 7, 1>>::decode::<{ <BitField<bool, 7, 1>>::MASK_BOOL }>(self.flags)
    }

    // ---------------------------------------------------------------------------
    // Predicates.

    /// Specific scope types.
    #[inline]
    pub unsafe fn is_eval_scope(&self) -> bool { matches!(self.scope_type, ScopeType::EVAL_SCOPE) }

    #[inline]
    pub unsafe fn is_function_scope(&self) -> bool { matches!(self.scope_type, ScopeType::FUNCTION_SCOPE) }

    #[inline]
    pub unsafe fn is_module_scope(&self) -> bool { matches!(self.scope_type, ScopeType::MODULE_SCOPE) }

    #[inline]
    pub unsafe fn is_script_scope(&self) -> bool {
        matches!(self.scope_type, ScopeType::SCRIPT_SCOPE | ScopeType::REPL_MODE_SCOPE)
    }

    #[inline]
    pub unsafe fn is_catch_scope(&self) -> bool { matches!(self.scope_type, ScopeType::CATCH_SCOPE) }

    #[inline]
    pub unsafe fn is_block_scope(&self) -> bool {
        matches!(self.scope_type, ScopeType::BLOCK_SCOPE | ScopeType::CLASS_SCOPE)
    }

    #[inline]
    pub unsafe fn is_with_scope(&self) -> bool { matches!(self.scope_type, ScopeType::WITH_SCOPE) }

    #[inline]
    pub unsafe fn is_declaration_scope(&self) -> bool {
        <BitField<bool, 8, 1>>::decode::<{ <BitField<bool, 8, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn is_closure_scope(&self) -> bool { self.is_declaration_scope() && !self.is_block_scope() }

    #[inline]
    pub unsafe fn is_class_scope(&self) -> bool { matches!(self.scope_type, ScopeType::CLASS_SCOPE) }

    #[inline]
    pub unsafe fn is_home_object_scope(&self) -> bool {
        self.is_class_scope() || (self.is_block_scope() && self.is_block_scope_for_object_literal())
    }

    #[inline]
    pub unsafe fn is_block_scope_for_object_literal(&self) -> bool {
        self.is_block_scope() && <BitField<bool, 12, 1>>::decode::<{ <BitField<bool, 12, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_is_block_scope_for_object_literal(&self) {
        rt::dcheck!(self.is_block_scope());
        self.m().flags =
            <BitField<bool, 12, 1>>::update::<{ <BitField<bool, 12, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_12 }>(
                self.flags, true,
            );
    }

    #[inline]
    pub unsafe fn inner_scope_calls_eval(&self) -> bool {
        <BitField<bool, 6, 1>>::decode::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn private_name_lookup_skips_outer_class(&self) -> bool {
        <BitField<bool, 9, 1>>::decode::<{ <BitField<bool, 9, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn has_using_declaration(&self) -> bool {
        <BitField<bool, 13, 1>>::decode::<{ <BitField<bool, 13, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn has_await_using_declaration(&self) -> bool {
        <BitField<bool, 14, 1>>::decode::<{ <BitField<bool, 14, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn has_context_cells(&self) -> bool {
        <BitField<bool, 15, 1>>::decode::<{ <BitField<bool, 15, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn is_wrapped_function(&self) -> bool {
        self.is_function_scope()
            && <BitField<bool, 12, 1>>::decode::<{ <BitField<bool, 12, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_is_wrapped_function(&self) {
        rt::dcheck!(self.is_function_scope());
        self.m().flags =
            <BitField<bool, 12, 1>>::update::<{ <BitField<bool, 12, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_12 }>(
                self.flags, true,
            );
    }

    #[inline]
    pub unsafe fn is_hoisted_in_context(&self) -> bool {
        <BitField<bool, 16, 1>>::decode::<{ <BitField<bool, 16, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_is_hoisted_in_context(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 16, 1>>::update::<{ <BitField<bool, 16, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_16 }>(
                self.flags, value,
            );
    }

    /// Does this scope have the potential to execute declarations non-linearly?
    #[inline]
    pub unsafe fn is_nonlinear(&self) -> bool {
        <BitField<bool, 3, 1>>::decode::<{ <BitField<bool, 3, 1>>::MASK_BOOL }>(self.flags)
    }

    /// Returns if we need to force a context because the current scope is stricter
    /// than the outerscope. We need this to properly track the language mode using
    /// the context. This is required in ICs where we lookup the language mode
    /// from the context.
    #[inline]
    pub unsafe fn force_context_for_language_mode(&self) -> bool {
        // For function scopes we need not force a context since the language mode
        // can be obtained from the closure. Script scopes always have a context.
        if matches!(self.scope_type, ScopeType::FUNCTION_SCOPE) || self.is_script_scope() {
            return false;
        }
        rt::dcheck!(!self.outer_scope.is_null());
        self.language_mode() as u8 > self.outer_scope.language_mode() as u8
    }

    /// Whether this needs to be represented by a runtime context.
    #[inline]
    pub unsafe fn needs_context(&self) -> bool {
        // Catch scopes always have heap slots.
        rt::dcheck!(!self.is_catch_scope() || self.num_heap_slots() > 0);
        rt::dcheck!(!self.is_with_scope() || self.num_heap_slots() > 0);
        rt::dcheck!(!self.force_context_for_language_mode() || self.num_heap_slots() > 0);
        self.num_heap_slots() > 0
    }

    // ---------------------------------------------------------------------------
    // Accessors.

    /// The type of this scope.
    #[inline]
    pub unsafe fn scope_type(&self) -> ScopeType { self.scope_type }

    /// The language mode of this scope.
    #[inline]
    pub unsafe fn language_mode(&self) -> LanguageMode {
        if <BitField<bool, 0, 1>>::decode::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(self.flags) {
            LanguageMode::Strict
        } else {
            LanguageMode::Sloppy
        }
    }

    /// inner_scope() and sibling() together implement the inner scope list of a
    /// scope. Inner scope points to the an inner scope of the function, and
    /// "sibling" points to a next inner scope of the outer scope of this scope.
    #[inline]
    pub unsafe fn inner_scope(&self) -> Ptr<Self> { self.inner_scope }

    #[inline]
    pub unsafe fn sibling(&self) -> Ptr<Self> { self.sibling }

    /// The scope immediately surrounding this scope, or nullptr.
    #[inline]
    pub unsafe fn outer_scope(&self) -> Ptr<Self> { self.outer_scope }

    // ---------------------------------------------------------------------------
    // Variable allocation.

    /// Result of variable allocation.
    #[inline]
    pub unsafe fn num_stack_slots(&self) -> i32 { self.num_stack_slots }

    #[inline]
    pub unsafe fn num_heap_slots(&self) -> i32 { self.num_heap_slots }

    #[inline]
    pub unsafe fn has_context_extension_slot(&self) -> bool {
        match self.scope_type {
            // DebugEvaluateContext as well
            ScopeType::MODULE_SCOPE | ScopeType::WITH_SCOPE => true,
            // DCHECK_IMPLIES(sloppy_eval_can_extend_vars(), scope_type == FUNCTION_SCOPE || scope_type == EVAL_SCOPE ||
            //     scope_type == BLOCK_SCOPE);
            // DCHECK_IMPLIES(sloppy_eval_can_extend_vars(), is_declaration_scope());
            _ => self.sloppy_eval_can_extend_vars(),
        }
    }

    #[inline]
    pub unsafe fn context_header_length(&self) -> i32 {
        (if self.has_context_extension_slot() {
            ContextField::MIN_CONTEXT_EXTENDED_SLOTS
        } else {
            ContextField::MIN_CONTEXT_SLOTS
        }) as i32
    }

    /// Analyze() must have been called once to create the ScopeInfo.
    #[inline]
    // DCHECK(!scope_info.is_null());
    pub unsafe fn scope_info(&self) -> Handle_2<ScopeInfo> { self.scope_info }

    #[inline]
    pub unsafe fn num_var(&self) -> i32 { self.variables.occupancy() as i32 }

    #[inline]
    pub unsafe fn unresolved_list(&self) -> Ptr<UnresolvedList> { self.unresolved_list.p() }

    #[inline]
    pub unsafe fn set_is_dynamic_scope(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 5, 1>>::update::<{ <BitField<bool, 5, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_5 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn is_dynamic_scope(&self) -> bool {
        <BitField<bool, 5, 1>>::decode::<{ <BitField<bool, 5, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn sloppy_eval_can_extend_vars(&self) -> bool {
        <BitField<bool, 2, 1>>::decode::<{ <BitField<bool, 2, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn is_repl_mode_scope(&self) -> bool { matches!(self.scope_type, ScopeType::REPL_MODE_SCOPE) }

    #[inline]
    // DCHECK(is_home_object_scope());
    pub unsafe fn needs_home_object(&self) -> bool {
        <BitField<bool, 11, 1>>::decode::<{ <BitField<bool, 11, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_needs_home_object(&self) {
        rt::dcheck!(self.is_home_object_scope() || self.from_scope_info() || self.is_script_scope());
        self.m().flags =
            <BitField<bool, 11, 1>>::update::<{ <BitField<bool, 11, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_11 }>(
                self.flags, true,
            );
    }

    /// Whether the PreParser took inner functions out of this scope, because it was
    /// done with them. PreparseData has to be the same as if they were still here.
    #[inline]
    pub unsafe fn has_removed_inner_function(&self) -> bool { self.has_removed_inner_function }

    #[inline]
    pub unsafe fn set_has_removed_inner_function(&self) { self.m().has_removed_inner_function = true; }

    #[inline]
    pub unsafe fn remove_inner_scope(&self, inner_scope: Ptr<Self>) -> bool {
        rt::dcheck!(!inner_scope.is_null());
        if inner_scope == self.inner_scope {
            self.m().inner_scope = self.inner_scope.sibling;
            return true;
        }
        let mut scope = self.inner_scope;
        while !scope.is_null() {
            if scope.sibling == inner_scope {
                scope.m().sibling = scope.sibling.sibling;
                return true;
            }
            scope = scope.sibling;
        }
        false
    }

    #[inline]
    pub unsafe fn lookup_in_scope_or_scope_info(&self, name: Ptr<AstRawString>, cache: Ptr<Self>) -> Ptr<Variable> {
        let var = self.variables.lookup(name);
        if !var.is_null() || self.scope_info.base.is_null() {
            return var;
        }
        self.lookup_in_scope_info(name, cache)
    }

    #[inline]
    pub unsafe fn lookup_for_testing(&self, name: Ptr<AstRawString>) -> Ptr<Variable> {
        let mut scope = self.p();
        while !scope.is_null() {
            let var = scope.lookup_in_scope_or_scope_info(name, scope);
            if !var.is_null() {
                return var;
            }
            scope = scope.outer_scope();
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn remove_dynamic(&self) {
        rt::dcheck!(matches!(self.scope_type, ScopeType::EVAL_SCOPE));
        self.variables.remove_dynamic();
    }

    #[inline]
    pub unsafe fn set_scope_type(&self, type_: ScopeType) {
        // The only case when a scope type is allowed to change is
        // SCRIPT_SCOPE->REPL_MODE_SCOPE update.
        rt::dcheck!(matches!(self.scope_type, ScopeType::SCRIPT_SCOPE));
        rt::dcheck!(matches!(type_, ScopeType::REPL_MODE_SCOPE));
        self.m().scope_type = type_;
    }

    #[inline]
    pub unsafe fn set_language_mode_2(&self, language_mode: LanguageMode) {
        self.m().flags = <BitField<bool, 0, 1>>::update::<
            { <BitField<bool, 0, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_0 },
        >(self.flags, is_strict(language_mode));
    }

    #[inline]
    pub unsafe fn calls_eval(&self) -> bool {
        <BitField<bool, 1, 1>>::decode::<{ <BitField<bool, 1, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_calls_eval(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 1, 1>>::update::<{ <BitField<bool, 1, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_1 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn set_sloppy_eval_can_extend_vars(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 2, 1>>::update::<{ <BitField<bool, 2, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_2 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn set_inner_scope_calls_eval(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 6, 1>>::update::<{ <BitField<bool, 6, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_6 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn set_is_declaration_scope(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 8, 1>>::update::<{ <BitField<bool, 8, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_8 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn set_private_name_lookup_skips_outer_class(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 9, 1>>::update::<{ <BitField<bool, 9, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_9 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn set_is_block_scope_for_object_literal_with_value(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 12, 1>>::update::<{ <BitField<bool, 12, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_12 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn set_has_using_declaration(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 13, 1>>::update::<{ <BitField<bool, 13, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_13 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn set_has_await_using_declaration(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 14, 1>>::update::<{ <BitField<bool, 14, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_14 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn set_has_context_cells(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 15, 1>>::update::<{ <BitField<bool, 15, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_15 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn set_must_use_preparsed_scope_data(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 10, 1>>::update::<{ <BitField<bool, 10, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_10 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn set_scope_nonlinear(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 3, 1>>::update::<{ <BitField<bool, 3, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_3 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn declare(
        &self,
        zone: Ptr<Zone>,
        name: Ptr<AstRawString>,
        mode: VariableMode,
        kind: VariableKind,
        initialization_flag: InitializationFlag,
        maybe_assigned_flag: MaybeAssignedFlag,
        was_added: Ptr<bool>,
    ) -> Ptr<Variable> {
        // Static variables can only be declared using ClassScope methods.
        let result = self.variables.declare(
            zone,
            self.p(),
            name,
            mode,
            kind,
            initialization_flag,
            maybe_assigned_flag,
            IsStaticFlag::NotStatic,
            was_added,
        );
        if matches!(mode, VariableMode::Using) {
            self.set_has_using_declaration(true);
        }
        if matches!(mode, VariableMode::AwaitUsing) {
            self.set_has_await_using_declaration(true);
        }
        if *was_added {
            self.locals.add(result);
        }
        result
    }

    #[inline]
    pub unsafe fn add_inner_scope(&self, inner_scope: Ptr<Self>) {
        inner_scope.m().sibling = self.inner_scope;
        self.m().inner_scope = inner_scope;
        inner_scope.m().outer_scope = self.p();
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
    pub params: ZoneList<Ptr<Variable>>,
    /// Map of function names to lists of functions defined in sloppy blocks
    pub sloppy_block_functions: ThreadedListBase<SloppyBlockFunctionStatement>,
    /// Convenience variable.
    pub receiver: Ptr<Variable>,
    /// Function variable, if any; function scopes only.
    pub function: Ptr<Variable>,
    /// new.target variable, function scopes only.
    pub new_target: Ptr<Variable>,
    /// Convenience variable; function scopes only.
    pub arguments: Ptr<Variable>,
    /// For producing the scope allocation data during preparsing.
    pub preparse_data_builder: Ptr<PreparseDataBuilder>,
    pub rare_data: Ptr<DeclarationScopeRareData>,
}

rt::derives!(DeclarationScope, base: Scope);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclarationScopeRareData {
    /// Convenience variable; Subclass constructor only
    pub this_function: Ptr<Variable>,
    /// Generator object, if any; generator function scopes and module scopes
    /// only.
    pub generator_object: Ptr<Variable>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RareVariable {
    ThisFunction = 0,
    GeneratorObject = 8,
}

impl DeclarationScope {
    #[inline]
    pub unsafe fn function_kind(&self) -> FunctionKind { self.function_kind }

    /// Inform the scope that the corresponding code uses "super".
    #[inline]
    pub unsafe fn record_super_property_usage(&self) {
        rt::dcheck!(
            is_concise_method(self.function_kind())
                || is_accessor_function(self.function_kind())
                || is_class_constructor(self.function_kind())
        );
        self.set_uses_super_property(true);
        rt::dcheck!(!!Scope::from_scope_info(self) || self.outer_scope.is_home_object_scope());
        self.outer_scope.set_needs_home_object();
    }

    #[inline]
    pub unsafe fn uses_super_property(&self) -> bool {
        <BitField<bool, 21, 1>>::decode::<{ <BitField<bool, 21, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_uses_super_property(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 21, 1>>::update::<{ <BitField<bool, 21, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_21 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn is_arrow_scope(&self) -> bool { self.is_function_scope() && is_arrow_function(self.function_kind) }

    /// Inform the scope and outer scopes that the corresponding code contains an
    /// eval call.
    #[inline]
    pub unsafe fn record_declaration_scope_eval_call(&self) {
        self.set_calls_eval(true);
        // The caller already checked whether we're in sloppy mode.
        check!(is_sloppy(self.language_mode()), c"is_sloppy(language_mode())");
        // Sloppy eval in script scopes can only introduce global variables anyway,
        // so we don't care that it calls sloppy eval.
        if self.is_script_scope() {
            return;
        }
        // Sloppy eval in an eval scope can only introduce variables into the outer
        // (non-eval) declaration scope, not into this eval scope.
        if self.is_eval_scope() {
            return;
        }
        self.set_is_dynamic_scope(true);
        self.set_sloppy_eval_can_extend_vars(true);
    }

    #[inline]
    pub unsafe fn sloppy_eval_can_extend_vars(&self) -> bool {
        <BitField<bool, 2, 1>>::decode::<{ <BitField<bool, 2, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn was_lazily_parsed(&self) -> bool {
        <BitField<bool, 23, 1>>::decode::<{ <BitField<bool, 23, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_was_lazily_parsed(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 23, 1>>::update::<{ <BitField<bool, 23, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_23 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn lookup_in_module(&self, name: Ptr<AstRawString>) -> Ptr<Variable> {
        rt::dcheck!(Scope::is_module_scope(self));
        let var = self.variables.lookup(name);
        rt::dcheck!(!var.is_null());
        var
    }

    #[inline]
    pub unsafe fn set_zone(&self, zone: Ptr<Zone>) {
        // Migrate variables' backing store to new zone.
        rt::local!(t, VariableMap);
        self.variables.assign_move({
            t.construct_with_other(self.variables.p(), zone);
            t
        });
    }

    #[inline]
    pub unsafe fn set_has_checked_syntax(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 26, 1>>::update::<{ <BitField<bool, 26, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_26 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn has_checked_syntax(&self) -> bool {
        <BitField<bool, 26, 1>>::decode::<{ <BitField<bool, 26, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn should_eager_compile(&self) -> bool {
        self.force_eager_compilation() || self.should_eager_compile_2()
    }

    #[inline]
    pub unsafe fn force_eager_compilation(&self) -> bool {
        <BitField<bool, 18, 1>>::decode::<{ <BitField<bool, 18, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_force_eager_compilation(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 18, 1>>::update::<{ <BitField<bool, 18, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_18 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn should_eager_compile_2(&self) -> bool {
        <BitField<bool, 22, 1>>::decode::<{ <BitField<bool, 22, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_should_eager_compile_with_value(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 22, 1>>::update::<{ <BitField<bool, 22, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_22 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn has_rest(&self) -> bool {
        <BitField<bool, 19, 1>>::decode::<{ <BitField<bool, 19, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_has_rest(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 19, 1>>::update::<{ <BitField<bool, 19, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_19 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn has_arguments_parameter(&self) -> bool {
        <BitField<bool, 20, 1>>::decode::<{ <BitField<bool, 20, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_has_arguments_parameter(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 20, 1>>::update::<{ <BitField<bool, 20, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_20 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn set_script_scope_info(&self, scope_info: Handle_2<ScopeInfo>) {
        rt::dcheck!(Scope::is_script_scope(self));
        rt::dcheck!(self.scope_info.base.is_null());
        self.m().scope_info = scope_info;
    }

    #[inline]
    pub unsafe fn should_ban_arguments(&self) -> bool { is_class_initializer_function(self.function_kind()) }

    #[inline]
    pub unsafe fn set_module_has_toplevel_await(&self) {
        rt::dcheck!(is_module(self.function_kind));
        self.m().function_kind = FunctionKind::ModuleWithTopLevelAwait;
    }

    /// The variable corresponding to the 'this' value.
    #[inline]
    // DCHECK(has_this_declaration() || is_script_scope());
    // DCHECK_NOT_NULL(receiver);
    pub unsafe fn receiver(&self) -> Ptr<Variable> { self.receiver }

    #[inline]
    pub unsafe fn has_this_declaration(&self) -> bool {
        <BitField<bool, 28, 1>>::decode::<{ <BitField<bool, 28, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_has_this_declaration(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 28, 1>>::update::<{ <BitField<bool, 28, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_28 }>(
                self.flags, value,
            );
    }

    /// The variable corresponding to the 'new.target' value.
    #[inline]
    pub unsafe fn new_target_var(&self) -> Ptr<Variable> { self.new_target }

    /// The variable holding the function literal for named function
    /// literals, or nullptr.  Only valid for function scopes.
    #[inline]
    pub unsafe fn function_var(&self) -> Ptr<Variable> { self.function }

    /// The variable holding the JSGeneratorObject for generator, async
    /// and async generator functions, and modules. Only valid for
    /// function, module and REPL mode script scopes.
    #[inline]
    // DCHECK(is_function_scope() || is_module_scope() || is_repl_mode_scope());
    pub unsafe fn generator_object_var(&self) -> Ptr<Variable> { self.get_rare_variable(RareVariable::GeneratorObject) }

    /// Parameters. The left-most parameter has index 0.
    /// Only valid for function and module scopes.
    #[inline]
    // DCHECK(is_function_scope() || is_module_scope());
    // DCHECK(!is_being_lazily_parsed);
    pub unsafe fn parameter(&self, index: i32) -> Ptr<Variable> { *self.params.index(index) }

    /// Returns the number of formal parameters, excluding a possible rest
    /// parameter.  Examples:
    ///   function foo(a, b) {}         ==> 2
    ///   function foo(a, b, ...c) {}   ==> 2
    ///   function foo(a, b, c = 1) {}  ==> 3
    #[inline]
    pub unsafe fn num_parameters(&self) -> i32 { self.num_parameters }

    #[inline]
    pub unsafe fn eval_position(&self) -> i32 { self.eval_position }

    #[inline]
    pub unsafe fn set_eval_position(&self, eval_position: i32) { self.m().eval_position = eval_position; }

    /// The function's rest parameter (nullptr if there is none).
    #[inline]
    pub unsafe fn rest_parameter(&self) -> Ptr<Variable> {
        if self.has_rest() { *self.params.index(self.params.length().wrapping_sub(1)) } else { Ptr::null() }
    }

    #[inline]
    pub unsafe fn has_simple_parameters(&self) -> bool {
        <BitField<bool, 17, 1>>::decode::<{ <BitField<bool, 17, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_has_simple_parameters(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 17, 1>>::update::<{ <BitField<bool, 17, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_17 }>(
                self.flags, value,
            );
    }

    /// TODO(caitp): manage this state in a better way. PreParser must be able to
    /// communicate that the scope is non-simple, without allocating any parameters
    /// as the Parser does. This is necessary to ensure that TC39's proposed early
    /// error can be reported consistently regardless of whether lazily parsed or
    /// not.
    #[inline]
    pub unsafe fn set_has_non_simple_parameters(&self) {
        rt::dcheck!(Scope::is_function_scope(self));
        self.set_has_simple_parameters(false);
    }

    #[inline]
    pub unsafe fn make_parameters_non_simple(&self) {
        self.set_has_non_simple_parameters();
        let mut p = self.variables.start();
        while !p.is_null() {
            let var = p.value.cast::<Variable>();
            if var.is_parameter_2() {
                var.make_parameter_non_simple();
            }
            p = self.variables.next(p);
        }
    }

    /// Returns whether the arguments object aliases formal parameters.
    #[inline]
    pub unsafe fn get_arguments_type(&self) -> CreateArgumentsType {
        rt::dcheck!(Scope::is_function_scope(self));
        rt::dcheck!(!self.is_arrow_scope());
        rt::dcheck!(!self.arguments.is_null());
        if is_sloppy(self.language_mode()) && self.has_simple_parameters() {
            CreateArgumentsType::MappedArguments
        } else {
            CreateArgumentsType::UnmappedArguments
        }
    }

    /// The local variable 'arguments' if we need to allocate it; nullptr
    /// otherwise.
    #[inline]
    // DCHECK_IMPLIES(is_arrow_scope(), arguments == nullptr);
    pub unsafe fn arguments(&self) -> Ptr<Variable> { self.arguments }

    #[inline]
    pub unsafe fn this_function_var(&self) -> Ptr<Variable> {
        let this_function = self.get_rare_variable(RareVariable::ThisFunction);
        // This is only used in derived constructors atm.
        rt::dcheck!(
            this_function.is_null()
                || (Scope::is_function_scope(self)
                    && (is_class_constructor(self.function_kind())
                        || is_concise_method(self.function_kind())
                        || is_accessor_function(self.function_kind())))
        );
        this_function
    }

    /// Make sure this closure and all outer closures are eagerly compiled.
    #[inline]
    pub unsafe fn force_eager_compilation_mut(&self) {
        rt::dcheck!(self.p() == Scope::get_closure_scope_mut(self));
        let mut s = self.p();
        while !s.is_script_scope() {
            s.set_force_eager_compilation(true);
            s = s.outer_scope().get_closure_scope_mut();
        }
        s.set_force_eager_compilation(true);
    }

    #[inline]
    pub unsafe fn is_skipped_function(&self) -> bool {
        <BitField<bool, 24, 1>>::decode::<{ <BitField<bool, 24, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_is_skipped_function(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 24, 1>>::update::<{ <BitField<bool, 24, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_24 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn set_has_inferred_function_name(&self, value: bool) {
        rt::dcheck!(Scope::is_function_scope(self));
        self.m().flags =
            <BitField<bool, 25, 1>>::update::<{ <BitField<bool, 25, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_25 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn set_preparse_data_builder(&self, preparse_data_builder: Ptr<PreparseDataBuilder>) {
        self.m().preparse_data_builder = preparse_data_builder;
    }

    #[inline]
    pub unsafe fn preparse_data_builder(&self) -> Ptr<PreparseDataBuilder> { self.preparse_data_builder }

    #[inline]
    pub unsafe fn set_has_this_reference(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 27, 1>>::update::<{ <BitField<bool, 27, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_27 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn has_this_reference(&self) -> bool {
        <BitField<bool, 27, 1>>::decode::<{ <BitField<bool, 27, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn uses_this(&self) {
        self.set_has_this_reference(true);
        self.get_receiver_scope().receiver().force_context_allocation();
    }

    /// For code in a function without a |this| or |super| of its own. What an
    /// arrow function uses is also saved about itself, because the functions
    /// around it have to know that when it is skipped.
    #[inline]
    pub unsafe fn uses_outer_this(&self) -> bool { self.uses_outer_this }

    #[inline]
    pub unsafe fn record_outer_this_usage(&self) {
        let var = self.get_receiver_scope().receiver();
        var.set_is_used();
        var.force_context_allocation();
        let mut scope = self.p();
        while scope.is_arrow_scope() && !scope.uses_outer_this {
            scope.m().uses_outer_this = true;
            scope = scope.outer_scope().get_closure_scope_mut();
        }
    }

    #[inline]
    pub unsafe fn record_outer_super_property_usage(&self) {
        self.get_receiver_scope().record_super_property_usage();
        let mut scope = self.p();
        while scope.is_arrow_scope() && !scope.uses_super_property() {
            scope.set_uses_super_property(true);
            scope = scope.outer_scope().get_closure_scope_mut();
        }
    }

    #[inline]
    pub unsafe fn needs_private_name_context_chain_recalc(&self) -> bool {
        <BitField<bool, 29, 1>>::decode::<{ <BitField<bool, 29, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_needs_private_name_context_chain_recalc(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 29, 1>>::update::<{ <BitField<bool, 29, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_29 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn set_class_scope_has_private_brand(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 30, 1>>::update::<{ <BitField<bool, 30, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_30 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn class_scope_has_private_brand(&self) -> bool {
        <BitField<bool, 30, 1>>::decode::<{ <BitField<bool, 30, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn class_initializer_allows_await(&self) -> bool {
        <BitField<bool, 31, 1>>::decode::<{ <BitField<bool, 31, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_class_initializer_allows_await(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 31, 1>>::update::<{ <BitField<bool, 31, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_31 }>(
                self.flags, value,
            );
    }
}

impl DeclarationScopeRareData {
    #[inline]
    pub unsafe fn new() -> Self { Self { this_function: Ptr::null(), generator_object: Ptr::null() } }
}

impl DeclarationScope {
    #[inline(always)]
    pub unsafe fn ensure_rare_data(&self) -> Ptr<DeclarationScopeRareData> {
        if self.rare_data.is_null() {
            self.m().rare_data = self.zone().make(DeclarationScopeRareData::new());
        }
        self.rare_data
    }

    #[inline(always)]
    pub unsafe fn get_rare_variable(&self, id: RareVariable) -> Ptr<Variable> {
        if self.rare_data.is_null() {
            return Ptr::null();
        }
        *self.rare_data.cast::<u8>().offset(id as isize).cast::<Ptr<Variable>>()
    }

    /// Set `var` to null if it's non-null and Predicate (Variable*) -> bool
    /// returns true.
    #[inline(always)]
    pub unsafe fn nullify_rare_variable_if(&self, id: RareVariable, predicate: impl Fn(Ptr<Variable>) -> bool + Copy) {
        if self.rare_data.is_null() {
            return;
        }
        let var = self.rare_data.cast::<u8>().offset(id as isize).cast::<Ptr<Variable>>();
        if !(*var).is_null() && predicate(*var) {
            *var.m() = Ptr::null();
        }
    }
}

impl Scope {
    // ---------------------------------------------------------------------------
    // Scope-specific info.

    /// Inform the scope and outer scopes that the corresponding code contains an
    /// eval call.
    #[inline]
    pub unsafe fn record_eval_call(&self) {
        self.set_calls_eval(true);
        if is_sloppy(self.language_mode()) {
            self.get_declaration_scope().record_declaration_scope_eval_call();
        }
        self.record_inner_scope_eval_call();
        self.get_closure_scope_mut().record_needs_private_name_context_chain_recalc();
        // The eval contents might access "super" (if it's inside a function that
        // binds super).
        let receiver_scope = self.get_receiver_scope();
        rt::dcheck!(!receiver_scope.is_arrow_scope());
        let function_kind = receiver_scope.function_kind();
        if binds_super(function_kind) {
            self.get_closure_scope_mut().record_outer_super_property_usage();
        }
    }
}

impl ScopeSnapshot {
    #[inline]
    pub unsafe fn new(scope: Ptr<Scope>) -> Self {
        let mut this = Self {
            outer_scope: scope,
            declaration_scope: scope.get_declaration_scope().cast(),
            top_inner_scope: scope.inner_scope,
            top_unresolved: scope.unresolved_list.end_mut(),
            top_local: scope.get_closure_scope_mut().locals.end_mut(),
            calls_eval: false,
            declaration_scope_calls_eval: false,
            sloppy_eval_can_extend_vars: false,
        };
        this.calls_eval = this.outer_scope.calls_eval();
        this.declaration_scope_calls_eval = this.declaration_scope.calls_eval();
        this.sloppy_eval_can_extend_vars = this.declaration_scope.sloppy_eval_can_extend_vars();
        // Reset in order to record (sloppy) eval calls during this Snapshot's
        // lifetime.
        this.outer_scope.set_calls_eval(false);
        this.declaration_scope.set_calls_eval(false);
        this.declaration_scope.set_sloppy_eval_can_extend_vars(false);
        this.declaration_scope.set_is_dynamic_scope(false);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleScope {
    pub base: DeclarationScope,
    pub module_descriptor: Ptr<SourceTextModuleDescriptor>,
}

rt::derives!(ModuleScope, base: DeclarationScope);

impl ModuleScope {
    /// Returns nullptr in a deserialized scope.
    #[inline]
    pub unsafe fn module(&self) -> Ptr<SourceTextModuleDescriptor> { self.module_descriptor }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassScope {
    pub base: Scope,
    pub rare_data_and_is_parsing_heritage: PointerWithPayload<ClassScopeRareData, bool, 1>,
    pub class_variable: Ptr<Variable>,
}

rt::derives!(ClassScope, base: Scope);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeritageParsingScope {
    pub class_scope: Ptr<ClassScope>,
}

impl HeritageParsingScope {
    #[inline]
    pub unsafe fn new(class_scope: Ptr<ClassScope>) -> Self {
        let this = Self { class_scope };
        this.class_scope.set_is_parsing_heritage(true);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.class_scope.set_is_parsing_heritage(false); }
}

impl rt::Destroy for HeritageParsingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut HeritageParsingScope) { HeritageParsingScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassScopeRareData {
    pub unresolved_private_names: UnresolvedList,
    pub private_name_map: VariableMap,
    pub brand: Ptr<Variable>,
}

impl ClassScopeRareData {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.unresolved_private_names.construct();
        self.private_name_map.construct(zone);
        self.m().brand = Ptr::null();
    }
}

impl ClassScope {
    /// The private names that nothing has resolved so far, or nullptr.
    #[inline]
    pub unsafe fn unresolved_private_names(&self) -> Ptr<UnresolvedList> {
        let rare_data = self.get_rare_data();
        if rare_data.is_null() { Ptr::null() } else { rare_data.unresolved_private_names.p() }
    }

    #[inline]
    pub unsafe fn brand(&self) -> Ptr<Variable> {
        if self.get_rare_data().is_null() { Ptr::null() } else { self.get_rare_data().brand }
    }

    #[inline]
    pub unsafe fn class_variable(&self) -> Ptr<Variable> { self.class_variable }

    #[inline(always)]
    pub unsafe fn is_parsing_heritage(&self) -> bool { self.rare_data_and_is_parsing_heritage.get_payload() }

    /// Only maintained when the scope is parsed, not when the scope is
    /// deserialized.
    #[inline]
    pub unsafe fn has_static_private_methods(&self) -> bool {
        <BitField<bool, 17, 1>>::decode::<{ <BitField<bool, 17, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_has_static_private_methods(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 17, 1>>::update::<{ <BitField<bool, 17, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_17 }>(
                self.flags, value,
            );
    }

    /// Returns whether the index of class variable of this class scope should be
    /// recorded in the ScopeInfo.
    /// If any inner scope accesses static private names directly, the class
    /// variable will be forced to be context-allocated.
    /// The inner scope may also calls eval which may results in access to
    /// static private names.
    /// Only maintained when the scope is parsed.
    #[inline]
    pub unsafe fn should_save_class_variable(&self) -> bool {
        <BitField<bool, 20, 1>>::decode::<{ <BitField<bool, 20, 1>>::MASK_BOOL }>(self.flags)
            || <BitField<bool, 18, 1>>::decode::<{ <BitField<bool, 18, 1>>::MASK_BOOL }>(self.flags)
            || (self.has_static_private_methods() && self.inner_scope_calls_eval())
    }

    /// Overriden during reparsing
    #[inline]
    pub unsafe fn set_should_save_class_variable(&self) {
        self.m().flags =
            <BitField<bool, 20, 1>>::update::<{ <BitField<bool, 20, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_20 }>(
                self.flags, true,
            );
    }

    #[inline]
    pub unsafe fn set_has_explicit_static_private_methods_access(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 18, 1>>::update::<{ <BitField<bool, 18, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_18 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn set_is_anonymous_class(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 19, 1>>::update::<{ <BitField<bool, 19, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_19 }>(
                self.flags, value,
            );
    }

    #[inline(always)]
    pub unsafe fn get_rare_data(&self) -> Ptr<ClassScopeRareData> {
        self.rare_data_and_is_parsing_heritage
            .get_pointer::<ClassScopeRareData, { PointerWithPayload::<ClassScopeRareData, bool, 1>::POINTER_MASK }>()
    }

    #[inline(always)]
    pub unsafe fn ensure_rare_data(&self) -> Ptr<ClassScopeRareData> {
        if self.get_rare_data().is_null() {
            self.rare_data_and_is_parsing_heritage.set_pointer(self.zone().make_rare_data(self.zone()));
        }
        self.get_rare_data()
    }

    #[inline(always)]
    pub unsafe fn set_is_parsing_heritage(&self, v: bool) { self.rare_data_and_is_parsing_heritage.set_payload(v); }
}

rt::forward!(HeritageParsingScope as NewWithZone<Ptr<ClassScope>, false, (), (), (), false>: new(class_scope: Ptr<ClassScope>) -> Self = Self::new);

/// Iterate over the private name scope chain. The iteration proceeds from the
/// innermost private name scope outwards.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivateNameScopeIterator {
    pub skipped_any_scopes: bool,
    pub start_scope: Ptr<Scope>,
    pub current_scope: Ptr<Scope>,
}

impl PrivateNameScopeIterator {
    #[inline]
    pub unsafe fn done(&self) -> bool { self.current_scope.is_null() }

    #[inline]
    pub unsafe fn skipped_any_scopes(&self) -> bool { self.skipped_any_scopes }

    #[inline]
    // DCHECK(!done());
    pub unsafe fn get_scope(&self) -> Ptr<ClassScope> { self.current_scope.as_class_scope_mut() }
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
    size_of::<VariableMap>() == size_of::<Ptr<rt::c_void>>() + 2 * size_of::<u32>() + size_of::<ZoneAllocationPolicy>(),
    "Empty base optimization didn't kick in for VariableMap"
);

impl VariableMap {
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        <PointerTemplateHashMapImpl<ZoneAllocationPolicy>>::construct(self, 8, ZoneAllocationPolicy::with_zone(zone));
    }

    pub unsafe fn construct_with_other(&self, other: Ptr<Self>, zone: Ptr<Zone>) {
        <PointerTemplateHashMapImpl<ZoneAllocationPolicy>>::construct_copy(
            self,
            other.cast(),
            ZoneAllocationPolicy::with_zone(zone),
        );
    }

    pub unsafe fn declare(
        &self,
        zone: Ptr<Zone>,
        scope: Ptr<Scope>,
        name: Ptr<AstRawString>,
        mode: VariableMode,
        kind: VariableKind,
        initialization_flag: InitializationFlag,
        maybe_assigned_flag: MaybeAssignedFlag,
        is_static_flag: IsStaticFlag,
        was_added: Ptr<bool>,
    ) -> Ptr<Variable> {
        rt::dcheck!(zone == TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::allocator(self).zone());
        // AstRawStrings are unambiguous, i.e., the same string is always represented
        // by the same AstRawString*.
        // FIXME(marja): fix the type of Lookup.
        let p = self.lookup_or_insert(Ptr::to(&mut name.cast()), name.hash());
        *was_added.m() = p.value.is_null();
        if *was_added {
            // The variable has not been declared yet -> insert it.
            rt::dcheck!(name.cast() == p.key);
            let variable = zone.make(Variable::new(
                scope,
                name,
                mode,
                kind,
                initialization_flag,
                maybe_assigned_flag,
                is_static_flag,
            ));
            p.m().value = variable.cast();
        }
        p.value.cast()
    }

    pub unsafe fn remove(&self, var: Ptr<Variable>) {
        let name = var.raw_name();
        TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::remove_key(
            self,
            Ptr::to(&mut name.cast()),
            name.hash(),
        );
    }

    pub unsafe fn remove_dynamic(&self) {
        let mut current = self.start();
        while !current.is_null() {
            let var = current.value.cast::<Variable>();
            if var.is_dynamic() {
                TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::remove(self, current);
                if current.exists_2() {
                    continue;
                }
            }
            current = self.next(current);
        }
    }

    pub unsafe fn add(&self, var: Ptr<Variable>) {
        let name = var.raw_name();
        let p = self.lookup_or_insert(Ptr::to(&mut name.cast()), name.hash());
        rt::dcheck!(p.value.is_null());
        rt::dcheck!(name.cast() == p.key);
        p.m().value = var.cast();
    }

    pub unsafe fn lookup(&self, name: Ptr<AstRawString>) -> Ptr<Variable> {
        let p = TemplateHashMapImplVoidKeyEqualityMatcherZoneAllocationPolicy::lookup(
            self,
            Ptr::to(&mut name.cast()),
            name.hash(),
        );
        if !p.is_null() {
            rt::dcheck!(p.key.cast() == name);
            rt::dcheck!(!p.value.is_null());
            return p.value.cast();
        }
        Ptr::null()
    }
}

impl Scope {
    // ----------------------------------------------------------------------------
    // Implementation of Scope

    pub unsafe fn construct(&self, zone: Ptr<Zone>, scope_type: ScopeType) {
        self.m().outer_scope = Ptr::null();
        self.variables.construct(zone);
        self.locals.construct();
        self.unresolved_list.construct();
        self.decls.construct();
        self.m().scope_info = Handle_2::<ScopeInfo>::new();
        self.m().scope_type = scope_type;
        self.m().has_removed_inner_function = false;
        self.m().uses_outer_this = false;
        rt::dcheck!(self.is_script_scope());
        self.set_defaults();
    }

    // ---------------------------------------------------------------------------
    // Construction

    pub unsafe fn construct_with_outer_scope(&self, zone: Ptr<Zone>, outer_scope: Ptr<Self>, scope_type: ScopeType) {
        self.m().outer_scope = outer_scope;
        self.variables.construct(zone);
        self.locals.construct();
        self.unresolved_list.construct();
        self.decls.construct();
        self.m().scope_info = Handle_2::<ScopeInfo>::new();
        self.m().scope_type = scope_type;
        self.m().has_removed_inner_function = false;
        self.m().uses_outer_this = false;
        rt::dcheck!(!self.is_script_scope());
        self.set_defaults();
        self.set_language_mode_2(outer_scope.language_mode());
        if outer_scope.is_class_scope() && outer_scope.as_class_scope_mut().is_parsing_heritage() {
            self.set_private_name_lookup_skips_outer_class(true);
            outer_scope.get_closure_scope_mut().record_needs_private_name_context_chain_recalc();
        }
        self.outer_scope.add_inner_scope(self.p());
    }

    pub unsafe fn declare_home_object_variable(&self, ast_value_factory: Ptr<AstValueFactory>) -> Ptr<Variable> {
        let mut was_added = false;
        let home_object_variable = self.declare(
            self.zone(),
            ast_value_factory.dot_home_object_string(),
            VariableMode::Const,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            was_added.p(),
        );
        rt::dcheck!(was_added);
        home_object_variable.set_is_used();
        home_object_variable.force_context_allocation();
        home_object_variable
    }

    pub unsafe fn declare_static_home_object_variable(&self, ast_value_factory: Ptr<AstValueFactory>) -> Ptr<Variable> {
        let mut was_added = false;
        let static_home_object_variable = self.declare(
            self.zone(),
            ast_value_factory.dot_static_home_object_string(),
            VariableMode::Const,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            was_added.p(),
        );
        rt::dcheck!(was_added);
        static_home_object_variable.set_is_used();
        static_home_object_variable.force_context_allocation();
        static_home_object_variable
    }
}

impl DeclarationScope {
    /// Creates a script scope.
    pub unsafe fn construct(&self, zone: Ptr<Zone>, ast_value_factory: Ptr<AstValueFactory>, repl_mode: REPLMode) {
        Scope::construct(
            self,
            zone,
            if matches!(repl_mode, REPLMode::Yes) { ScopeType::REPL_MODE_SCOPE } else { ScopeType::SCRIPT_SCOPE },
        );
        self.m().function_kind =
            if matches!(repl_mode, REPLMode::Yes) { FunctionKind::AsyncFunction } else { FunctionKind::NormalFunction };
        self.m().num_parameters = 0;
        self.m().eval_position = NO_SOURCE_POSITION;
        self.m().params = ZoneList::<Ptr<Variable>>::new(4, zone);
        self.sloppy_block_functions.construct();
        self.m().rare_data = Ptr::null();
        rt::dcheck!(Scope::is_script_scope(self));
        self.set_defaults();
        self.m().receiver =
            self.declare_dynamic_global(ast_value_factory.this_string(), VariableKind::THIS_VARIABLE, self.p().cast());
    }

    pub unsafe fn switch_script_scope_to_repl_mode(&self) {
        rt::dcheck!(Scope::is_script_scope(self));
        if matches!(self.scope_type, ScopeType::REPL_MODE_SCOPE) {
            return;
        }
        rt::dcheck!(matches!(self.scope_type, ScopeType::SCRIPT_SCOPE));
        self.set_scope_type(ScopeType::REPL_MODE_SCOPE);
        self.m().function_kind = FunctionKind::AsyncFunction;
    }

    pub unsafe fn construct_with_outer_scope(
        &self,
        zone: Ptr<Zone>,
        outer_scope: Ptr<Scope>,
        scope_type: ScopeType,
        function_kind: FunctionKind,
    ) {
        Scope::construct_with_outer_scope(self, zone, outer_scope, scope_type);
        self.m().function_kind = function_kind;
        self.m().num_parameters = 0;
        self.m().eval_position = NO_SOURCE_POSITION;
        self.m().params = ZoneList::<Ptr<Variable>>::new(4, zone);
        self.sloppy_block_functions.construct();
        self.m().rare_data = Ptr::null();
        rt::dcheck!(!Scope::is_script_scope(self));
        self.set_defaults();
        if self.private_name_lookup_skips_outer_class() {
            self.record_needs_private_name_context_chain_recalc();
        }
    }
}

impl ModuleScope {
    pub unsafe fn construct(&self, script_scope: Ptr<DeclarationScope>, avfactory: Ptr<AstValueFactory>) {
        DeclarationScope::construct_with_outer_scope(
            self,
            avfactory.single_parse_zone(),
            script_scope.cast(),
            ScopeType::MODULE_SCOPE,
            FunctionKind::Module,
        );
        self.m().module_descriptor =
            avfactory.single_parse_zone().make_source_text_module_descriptor(avfactory.single_parse_zone());
        self.set_language_mode_2(LanguageMode::Strict);
        self.declare_this(avfactory);
    }

    /// Deserialization. Does not restore the module descriptor.
    pub unsafe fn construct_with_scope_info(&self, scope_info: Handle_2<ScopeInfo>, avfactory: Ptr<AstValueFactory>) {
        DeclarationScope::construct_with_scope_type(
            self,
            avfactory.single_parse_zone(),
            ScopeType::MODULE_SCOPE,
            avfactory,
            scope_info,
        );
        self.m().module_descriptor = Ptr::null();
        self.set_language_mode_2(LanguageMode::Strict);
    }
}

impl ClassScope {
    pub unsafe fn construct(&self, zone: Ptr<Zone>, outer_scope: Ptr<Scope>, is_anonymous: bool) {
        Scope::construct_with_outer_scope(self, zone, outer_scope, ScopeType::CLASS_SCOPE);
        self.m().rare_data_and_is_parsing_heritage =
            PointerWithPayload::<ClassScopeRareData, bool, 1>::with_pointer(Ptr::null());
        self.m().class_variable = Ptr::null();
        self.set_language_mode_2(LanguageMode::Strict);
        self.set_is_anonymous_class(is_anonymous);
    }

    /// Deserialization.
    pub unsafe fn construct_with_isolate_isolate(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        ast_value_factory: Ptr<AstValueFactory>,
        scope_info: Handle_2<ScopeInfo>,
    ) {
        Scope::construct_with_ast_value_factory(self, zone, ScopeType::CLASS_SCOPE, ast_value_factory, scope_info);
        self.m().rare_data_and_is_parsing_heritage =
            PointerWithPayload::<ClassScopeRareData, bool, 1>::with_pointer(Ptr::null());
        self.m().class_variable = Ptr::null();
        self.set_language_mode_2(LanguageMode::Strict);
        if scope_info.class_scope_has_private_brand() {
            let brand = self.lookup_in_scope_info(ast_value_factory.dot_brand_string(), self.p().cast());
            // DCHECK_NOT_NULL(brand);
            self.ensure_rare_data().m().brand = brand;
        }
        // If the class variable is context-allocated and its index is
        // saved for deserialization, deserialize it.
        if scope_info.has_saved_class_variable() {
            let pair { first: name, second: index } = scope_info.saved_class_variable();
            // DCHECK_EQ(scope_info->context_local_mode(index), VariableMode::kConst);
            // DCHECK_EQ(scope_info->context_local_init_flag(index), InitializationFlag::NeedsInitialization);
            // DCHECK_EQ(scope_info->context_local_maybe_assigned_flag(index), MaybeAssignedFlag::MaybeAssigned);
            let var = self.declare_class_variable(
                ast_value_factory,
                ast_value_factory.get_string(
                    name,
                    Ptr::to(&mut rt::scoped(SharedStringAccessGuardIfNeeded::with_isolate(isolate)).0),
                ),
                scope_info.end_position(),
            );
            var.set_maybe_assigned();
            var.allocate_to(VariableLocation::CONTEXT, (ContextField::MIN_CONTEXT_SLOTS as i32).wrapping_add(index));
        }
        // DCHECK(!scope_info->is_empty());
        self.set_start_position(scope_info.start_position());
        self.set_end_position(scope_info.end_position());
    }

    pub unsafe fn construct_with_isolate_local_isolate(
        &self,
        isolate: Ptr<LocalIsolate>,
        zone: Ptr<Zone>,
        ast_value_factory: Ptr<AstValueFactory>,
        scope_info: Handle_2<ScopeInfo>,
    ) {
        Scope::construct_with_ast_value_factory(self, zone, ScopeType::CLASS_SCOPE, ast_value_factory, scope_info);
        self.m().rare_data_and_is_parsing_heritage =
            PointerWithPayload::<ClassScopeRareData, bool, 1>::with_pointer(Ptr::null());
        self.m().class_variable = Ptr::null();
        self.set_language_mode_2(LanguageMode::Strict);
        if scope_info.class_scope_has_private_brand() {
            let brand = self.lookup_in_scope_info(ast_value_factory.dot_brand_string(), self.p().cast());
            // DCHECK_NOT_NULL(brand);
            self.ensure_rare_data().m().brand = brand;
        }
        // If the class variable is context-allocated and its index is
        // saved for deserialization, deserialize it.
        if scope_info.has_saved_class_variable() {
            let pair { first: name, second: index } = scope_info.saved_class_variable();
            // DCHECK_EQ(scope_info->context_local_mode(index), VariableMode::kConst);
            // DCHECK_EQ(scope_info->context_local_init_flag(index), InitializationFlag::NeedsInitialization);
            // DCHECK_EQ(scope_info->context_local_maybe_assigned_flag(index), MaybeAssignedFlag::MaybeAssigned);
            let var: Ptr<Variable> = {
                rt::object!(t_2 = SharedStringAccessGuardIfNeeded::construct(isolate));
                self.declare_class_variable(
                    ast_value_factory,
                    ast_value_factory.get_string(name, t_2),
                    scope_info.end_position(),
                )
            };
            var.set_maybe_assigned();
            var.allocate_to(VariableLocation::CONTEXT, (ContextField::MIN_CONTEXT_SLOTS as i32).wrapping_add(index));
        }
        // DCHECK(!scope_info->is_empty());
        self.set_start_position(scope_info.start_position());
        self.set_end_position(scope_info.end_position());
    }
}

rt::forward!(ClassScope as Construct<Isolate>: construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, ast_value_factory: Ptr<AstValueFactory>, scope_info: Handle_2<ScopeInfo>) = Self::construct_with_isolate_isolate);
rt::forward!(ClassScope as Construct<LocalIsolate>: construct(&self, isolate: Ptr<LocalIsolate>, zone: Ptr<Zone>, ast_value_factory: Ptr<AstValueFactory>, scope_info: Handle_2<ScopeInfo>) = Self::construct_with_isolate_local_isolate);

impl Scope {
    /// Construct a scope based on the scope info.
    pub unsafe fn construct_with_ast_value_factory(
        &self,
        zone: Ptr<Zone>,
        scope_type: ScopeType,
        ast_value_factory: Ptr<AstValueFactory>,
        scope_info: Handle_2<ScopeInfo>,
    ) {
        self.m().outer_scope = Ptr::null();
        self.variables.construct(zone);
        self.locals.construct();
        self.unresolved_list.construct();
        self.decls.construct();
        self.m().scope_info = scope_info;
        self.m().scope_type = scope_type;
        self.m().has_removed_inner_function = false;
        self.m().uses_outer_this = false;
        rt::dcheck!(!scope_info.base.is_null());
        self.set_defaults();
        self.set_language_mode_2(scope_info.language_mode());
        self.set_private_name_lookup_skips_outer_class(scope_info.private_name_lookup_skips_outer_class());
        // We don't really need to use the preparsed scope data; this is just to
        // shorten the recursion in set_must_use_preparse_data.
        self.set_must_use_preparsed_scope_data(true);
        if matches!(scope_type, ScopeType::BLOCK_SCOPE) {
            // Set is_block_scope_for_object_literal based on the existence of the home
            // object variable (we don't store it explicitly).
            rt::dcheck!(!ast_value_factory.is_null());
            let home_object_index = scope_info
                .context_slot_index(Tagged::from_tagged(ast_value_factory.dot_home_object_string().string().deref()));
            rt::dcheck!(
                !(home_object_index >= 0) || matches!(scope_type, ScopeType::CLASS_SCOPE | ScopeType::BLOCK_SCOPE)
            );
            if home_object_index >= 0 {
                self.set_is_block_scope_for_object_literal_with_value(true);
            }
        }
        self.set_has_context_cells(scope_info.has_context_cells());
        self.set_is_hoisted_in_context(scope_info.is_hoisted_in_context());
    }
}

impl DeclarationScope {
    pub unsafe fn construct_with_scope_type(
        &self,
        zone: Ptr<Zone>,
        scope_type: ScopeType,
        ast_value_factory: Ptr<AstValueFactory>,
        scope_info: Handle_2<ScopeInfo>,
    ) {
        Scope::construct_with_ast_value_factory(self, zone, scope_type, ast_value_factory, scope_info);
        self.m().function_kind = scope_info.function_kind();
        self.m().num_parameters = 0;
        self.m().eval_position = NO_SOURCE_POSITION;
        self.m().params = ZoneList::<Ptr<Variable>>::new(0, zone);
        self.sloppy_block_functions.construct();
        self.m().rare_data = Ptr::null();
        rt::dcheck!(!Scope::is_script_scope(self));
        self.set_defaults();
        if scope_info.sloppy_eval_can_extend_vars() {
            rt::dcheck!(!Scope::is_eval_scope(self));
            self.set_sloppy_eval_can_extend_vars(true);
            self.set_is_dynamic_scope(true);
        }
        if scope_info.class_scope_has_private_brand() {
            rt::dcheck!(is_class_constructor(self.function_kind()));
            self.set_class_scope_has_private_brand(true);
        }
        if self.is_function_scope() && !scope_info.has_simple_parameters() {
            self.set_has_non_simple_parameters();
        }
        if self.private_name_lookup_skips_outer_class() {
            self.record_needs_private_name_context_chain_recalc();
        }
    }
}

impl Scope {
    /// Construct a catch scope with a binding for the name.
    pub unsafe fn construct_with_catch_variable_name(
        &self,
        zone: Ptr<Zone>,
        catch_variable_name: Ptr<AstRawString>,
        maybe_assigned: MaybeAssignedFlag,
        scope_info: Handle_2<ScopeInfo>,
    ) {
        self.construct_with_ast_value_factory(zone, ScopeType::CATCH_SCOPE, Ptr::null(), scope_info);
        // Cache the catch variable, even though it's also available via the
        // scope_info, as the parser expects that a catch scope always has the catch
        // variable as first and only variable.
        let mut was_added = false;
        let variable = self.declare(
            zone,
            catch_variable_name,
            VariableMode::Var,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            maybe_assigned,
            was_added.p(),
        );
        rt::dcheck!(was_added);
        self.allocate_heap_slot(variable);
    }
}

impl DeclarationScope {
    pub unsafe fn set_defaults(&self) {
        self.set_is_declaration_scope(true);
        self.set_has_simple_parameters(true);
        self.set_force_eager_compilation(false);
        self.set_has_rest(false);
        self.set_has_arguments_parameter(false);
        self.set_uses_super_property(false);
        self.set_should_eager_compile_with_value(false);
        self.set_was_lazily_parsed(false);
        self.set_is_skipped_function(false);
        self.set_has_checked_syntax(false);
        self.set_has_this_reference(false);
        self.set_has_this_declaration((self.is_function_scope() && !self.is_arrow_scope()) || self.is_module_scope());
        self.set_needs_private_name_context_chain_recalc(false);
        self.set_class_scope_has_private_brand(false);
        self.set_class_initializer_allows_await(false);
        self.m().receiver = Ptr::null();
        self.m().new_target = Ptr::null();
        self.m().function = Ptr::null();
        self.m().arguments = Ptr::null();
        self.m().rare_data = Ptr::null();
        self.m().preparse_data_builder = Ptr::null();
    }
}

impl Scope {
    pub unsafe fn set_defaults(&self) {
        self.m().inner_scope = Ptr::null();
        self.m().sibling = Ptr::null();
        self.unresolved_list.clear();
        self.m().start_position = NO_SOURCE_POSITION;
        self.m().end_position = NO_SOURCE_POSITION;
        let is_dynamic_scope = matches!(self.scope_type, ScopeType::WITH_SCOPE);
        let has_context_cells = (self.is_script_scope() && V8_FLAGS.script_context_cells.to_value())
            || (self.is_function_scope() && V8_FLAGS.function_context_cells.to_value());
        self.m().flags = <BitField<bool, 0, 1>>::encode::<{ BIT_FIELD_SHIFT_0 }>(false)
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
        self.m().num_stack_slots = 0;
        self.m().num_heap_slots = 0;
        self.set_language_mode_2(LanguageMode::Sloppy);
    }

    /// Retrieve `IsSimpleParameterList` of current or outer function.
    pub unsafe fn has_simple_parameters(&self) -> bool {
        let scope = self.get_closure_scope_mut();
        !scope.is_function_scope() || scope.has_simple_parameters()
    }
}

impl DeclarationScope {
    pub unsafe fn set_should_eager_compile(&self) {
        self.set_should_eager_compile_with_value(!self.was_lazily_parsed());
    }
}

impl Scope {
    pub unsafe fn is_debug_evaluate_scope(&self) -> bool {
        <BitField<bool, 5, 1>>::decode::<{ <BitField<bool, 5, 1>>::MASK_BOOL }>(self.flags)
            && self.scope_info.is_debug_evaluate_scope()
    }

    pub unsafe fn deserialize_scope_chain_isolate(
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        mut scope_info: Tagged<ScopeInfo>,
        script_scope: Ptr<DeclarationScope>,
        ast_value_factory: Ptr<AstValueFactory>,
        deserialization_mode: DeserializationMode,
        mut script: Tagged<Script>,
        mut eval_outer_info: Tagged<ScopeInfo>,
        parse_info: Ptr<ParseInfo>,
    ) -> Ptr<Self> {
        check_implies!(
            !parse_info.is_null() && parse_info.flags().is_toplevel(),
            parse_info.flags().is_eval(),
            c"parse_info != nullptr && parse_info->flags().is_toplevel() implies parse_info->flags().is_eval()"
        );
        // Reconstruct the outer scope chain from a closure's context chain.
        let mut current_scope: Ptr<Self> = Ptr::null();
        let mut innermost_scope: Ptr<Self> = Ptr::null();
        let mut outer_scope: Ptr<Self> = Ptr::null();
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
                let eval_scope = zone.make_declaration_scope_scope_type(
                    zone,
                    ScopeType::EVAL_SCOPE,
                    ast_value_factory,
                    isolate.factory().empty_scope_info(),
                );
                let position = script.eval_from_position();
                eval_scope.set_start_position(position);
                eval_scope.set_end_position(position);
                eval_scope.set_eval_position(position);
                if !current_scope.is_null() {
                    eval_scope.set_private_name_lookup_skips_outer_class(
                        current_scope.private_name_lookup_skips_outer_class(),
                    );
                    current_scope.set_private_name_lookup_skips_outer_class(false);
                    eval_scope.add_inner_scope(current_scope);
                } else if !parse_info.is_null() {
                    eval_scope.set_private_name_lookup_skips_outer_class(
                        parse_info.flags().private_name_lookup_skips_outer_class(),
                    );
                }
                current_scope = eval_scope.cast();
                if innermost_scope.is_null() {
                    innermost_scope = current_scope;
                }
                if script.has_eval_from_shared() {
                    script = cast::<Script, HeapObject, _, Tagged<Script>>(script.eval_from_shared().script());
                    eval_outer_info = if script.has_eval_from_scope_info() {
                        cast::<ScopeInfo, Object, _, Tagged<ScopeInfo>>(script.eval_from_scope_info())
                    } else {
                        <Tagged<ScopeInfo>>::new()
                    };
                } else {
                    script = <Tagged<Script>>::new();
                    eval_outer_info = <Tagged<ScopeInfo>>::new();
                }
                continue;
            }
            if matches!(scope_info.scope_type(), ScopeType::FUNCTION_SCOPE) {
                outer_scope = zone
                    .make_declaration_scope_scope_type(
                        zone,
                        ScopeType::FUNCTION_SCOPE,
                        ast_value_factory,
                        handle(scope_info, isolate),
                    )
                    .cast();
            } else if matches!(scope_info.scope_type(), ScopeType::CLASS_SCOPE) {
                outer_scope =
                    zone.make_class_scope_ptr(isolate, zone, ast_value_factory, handle(scope_info, isolate)).cast();
            } else if matches!(scope_info.scope_type(), ScopeType::BLOCK_SCOPE) {
                if scope_info.is_declaration_scope() {
                    outer_scope = zone
                        .make_declaration_scope_scope_type(
                            zone,
                            ScopeType::BLOCK_SCOPE,
                            ast_value_factory,
                            handle(scope_info, isolate),
                        )
                        .cast();
                } else {
                    outer_scope = zone.make_scope_scope_type(
                        zone,
                        ScopeType::BLOCK_SCOPE,
                        ast_value_factory,
                        handle(scope_info, isolate),
                    );
                }
            } else if scope_info.is_script_scope() {
                // If we reach a script scope, it's the outermost scope. Install the
                // scope info of this script context onto the existing script scope to
                // avoid nesting script scopes.
                if matches!(scope_info.scope_type(), ScopeType::REPL_MODE_SCOPE) {
                    script_scope.switch_script_scope_to_repl_mode();
                }
                if matches!(deserialization_mode, DeserializationMode::IncludingVariables) {
                    script_scope.set_script_scope_info(handle(scope_info, isolate));
                }
                script_scope.set_has_context_cells(scope_info.has_context_cells());
                script_scope.set_is_hoisted_in_context(scope_info.is_hoisted_in_context());
                script_scope.m().num_heap_slots = scope_info.context_length();
                script_scope.set_start_position(scope_info.start_position());
                script_scope.set_end_position(scope_info.end_position());
                // DCHECK(!scope_info->has_outer_scope_info());
                break;
            } else if matches!(scope_info.scope_type(), ScopeType::EVAL_SCOPE) {
                outer_scope = zone
                    .make_declaration_scope_scope_type(
                        zone,
                        ScopeType::EVAL_SCOPE,
                        ast_value_factory,
                        handle(scope_info, isolate),
                    )
                    .cast();
                if !script.base.is_null() && script.has_eval_from_shared() {
                    outer_scope.as_declaration_scope_mut().set_eval_position(script.eval_from_position());
                    script = cast::<Script, HeapObject, _, Tagged<Script>>(script.eval_from_shared().script());
                    eval_outer_info = if script.has_eval_from_scope_info() {
                        cast::<ScopeInfo, Object, _, Tagged<ScopeInfo>>(script.eval_from_scope_info())
                    } else {
                        <Tagged<ScopeInfo>>::new()
                    };
                } else {
                    script = <Tagged<Script>>::new();
                    eval_outer_info = <Tagged<ScopeInfo>>::new();
                }
            } else if matches!(scope_info.scope_type(), ScopeType::WITH_SCOPE) {
                if scope_info.is_debug_evaluate_scope() {
                    outer_scope = zone
                        .make_declaration_scope_scope_type(
                            zone,
                            ScopeType::FUNCTION_SCOPE,
                            ast_value_factory,
                            handle(scope_info, isolate),
                        )
                        .cast();
                    outer_scope.set_is_dynamic_scope(true);
                    has_debug_evaluate_scope = true;
                } else {
                    // For scope analysis, debug-evaluate is equivalent to a with scope.
                    outer_scope = zone.make_scope_scope_type(
                        zone,
                        ScopeType::WITH_SCOPE,
                        ast_value_factory,
                        handle(scope_info, isolate),
                    );
                }
            } else if matches!(scope_info.scope_type(), ScopeType::MODULE_SCOPE) {
                outer_scope = zone.make_module_scope_scope_info(handle(scope_info, isolate), ast_value_factory).cast();
                if !parse_info.is_null() && has_debug_evaluate_scope {
                    parse_info.set_has_module_in_scope_chain();
                }
            } else {
                // DCHECK_EQ(scope_info->scope_type(), CATCH_SCOPE);
                // DCHECK_EQ(scope_info->context_local_count(), 1);
                // DCHECK_EQ(scope_info->context_local_mode(0), VariableMode::Var);
                // DCHECK_EQ(scope_info->context_local_init_flag(0), CreatedInitialized);
                // DCHECK(scope_info->has_inlined_local_names());
                let name = scope_info.context_inlined_local_name(0);
                let maybe_assigned = scope_info.context_local_maybe_assigned_flag(0);
                outer_scope = zone.make_scope_ast_raw_string(
                    zone,
                    ast_value_factory.get_string(
                        name,
                        Ptr::to(&mut rt::scoped(SharedStringAccessGuardIfNeeded::with_isolate(isolate)).0),
                    ),
                    maybe_assigned,
                    handle(scope_info, isolate),
                );
            }
            if matches!(deserialization_mode, DeserializationMode::ScopesOnly) {
                outer_scope.m().scope_info = Handle_2::<ScopeInfo>::null();
            }
            if !current_scope.is_null() {
                outer_scope.add_inner_scope(current_scope);
            }
            outer_scope.m().num_heap_slots = scope_info.context_length();
            outer_scope.set_start_position(scope_info.start_position());
            outer_scope.set_end_position(scope_info.end_position());
            current_scope = outer_scope;
            if innermost_scope.is_null() {
                innermost_scope = current_scope;
            }
            scope_info = if scope_info.has_outer_scope_info() {
                scope_info.outer_scope_info_2()
            } else {
                <Tagged<ScopeInfo>>::new()
            };
        }
        if matches!(deserialization_mode, DeserializationMode::IncludingVariables) {
            Self::set_script_scope_info_isolate(isolate, script_scope);
        }
        if innermost_scope.is_null() {
            return script_scope.cast();
        }
        script_scope.add_inner_scope(current_scope);
        innermost_scope
    }

    pub unsafe fn deserialize_scope_chain_local_isolate(
        isolate: Ptr<LocalIsolate>,
        zone: Ptr<Zone>,
        mut scope_info: Tagged<ScopeInfo>,
        script_scope: Ptr<DeclarationScope>,
        ast_value_factory: Ptr<AstValueFactory>,
        deserialization_mode: DeserializationMode,
        mut script: Tagged<Script>,
        mut eval_outer_info: Tagged<ScopeInfo>,
        parse_info: Ptr<ParseInfo>,
    ) -> Ptr<Self> {
        check_implies!(
            !parse_info.is_null() && parse_info.flags().is_toplevel(),
            parse_info.flags().is_eval(),
            c"parse_info != nullptr && parse_info->flags().is_toplevel() implies parse_info->flags().is_eval()"
        );
        // Reconstruct the outer scope chain from a closure's context chain.
        let mut current_scope: Ptr<Self> = Ptr::null();
        let mut innermost_scope: Ptr<Self> = Ptr::null();
        let mut outer_scope: Ptr<Self> = Ptr::null();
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
                let eval_scope = zone.make_declaration_scope_scope_type(
                    zone,
                    ScopeType::EVAL_SCOPE,
                    ast_value_factory,
                    isolate.factory().empty_scope_info(),
                );
                let position = script.eval_from_position();
                eval_scope.set_start_position(position);
                eval_scope.set_end_position(position);
                eval_scope.set_eval_position(position);
                if !current_scope.is_null() {
                    eval_scope.set_private_name_lookup_skips_outer_class(
                        current_scope.private_name_lookup_skips_outer_class(),
                    );
                    current_scope.set_private_name_lookup_skips_outer_class(false);
                    eval_scope.add_inner_scope(current_scope);
                } else if !parse_info.is_null() {
                    eval_scope.set_private_name_lookup_skips_outer_class(
                        parse_info.flags().private_name_lookup_skips_outer_class(),
                    );
                }
                current_scope = eval_scope.cast();
                if innermost_scope.is_null() {
                    innermost_scope = current_scope;
                }
                if script.has_eval_from_shared() {
                    script = cast::<Script, HeapObject, _, Tagged<Script>>(script.eval_from_shared().script());
                    eval_outer_info = if script.has_eval_from_scope_info() {
                        cast::<ScopeInfo, Object, _, Tagged<ScopeInfo>>(script.eval_from_scope_info())
                    } else {
                        <Tagged<ScopeInfo>>::new()
                    };
                } else {
                    script = <Tagged<Script>>::new();
                    eval_outer_info = <Tagged<ScopeInfo>>::new();
                }
                continue;
            }
            if matches!(scope_info.scope_type(), ScopeType::FUNCTION_SCOPE) {
                outer_scope = zone
                    .make_declaration_scope_scope_type(
                        zone,
                        ScopeType::FUNCTION_SCOPE,
                        ast_value_factory,
                        handle_local_isolate(scope_info, isolate),
                    )
                    .cast();
            } else if matches!(scope_info.scope_type(), ScopeType::CLASS_SCOPE) {
                outer_scope = zone
                    .make_class_scope_ptr(isolate, zone, ast_value_factory, handle_local_isolate(scope_info, isolate))
                    .cast();
            } else if matches!(scope_info.scope_type(), ScopeType::BLOCK_SCOPE) {
                if scope_info.is_declaration_scope() {
                    outer_scope = zone
                        .make_declaration_scope_scope_type(
                            zone,
                            ScopeType::BLOCK_SCOPE,
                            ast_value_factory,
                            handle_local_isolate(scope_info, isolate),
                        )
                        .cast();
                } else {
                    outer_scope = zone.make_scope_scope_type(
                        zone,
                        ScopeType::BLOCK_SCOPE,
                        ast_value_factory,
                        handle_local_isolate(scope_info, isolate),
                    );
                }
            } else if scope_info.is_script_scope() {
                // If we reach a script scope, it's the outermost scope. Install the
                // scope info of this script context onto the existing script scope to
                // avoid nesting script scopes.
                if matches!(scope_info.scope_type(), ScopeType::REPL_MODE_SCOPE) {
                    script_scope.switch_script_scope_to_repl_mode();
                }
                if matches!(deserialization_mode, DeserializationMode::IncludingVariables) {
                    script_scope.set_script_scope_info(handle_local_isolate(scope_info, isolate));
                }
                script_scope.set_has_context_cells(scope_info.has_context_cells());
                script_scope.set_is_hoisted_in_context(scope_info.is_hoisted_in_context());
                script_scope.m().num_heap_slots = scope_info.context_length();
                script_scope.set_start_position(scope_info.start_position());
                script_scope.set_end_position(scope_info.end_position());
                // DCHECK(!scope_info->has_outer_scope_info());
                break;
            } else if matches!(scope_info.scope_type(), ScopeType::EVAL_SCOPE) {
                outer_scope = zone
                    .make_declaration_scope_scope_type(
                        zone,
                        ScopeType::EVAL_SCOPE,
                        ast_value_factory,
                        handle_local_isolate(scope_info, isolate),
                    )
                    .cast();
                if !script.base.is_null() && script.has_eval_from_shared() {
                    outer_scope.as_declaration_scope_mut().set_eval_position(script.eval_from_position());
                    script = cast::<Script, HeapObject, _, Tagged<Script>>(script.eval_from_shared().script());
                    eval_outer_info = if script.has_eval_from_scope_info() {
                        cast::<ScopeInfo, Object, _, Tagged<ScopeInfo>>(script.eval_from_scope_info())
                    } else {
                        <Tagged<ScopeInfo>>::new()
                    };
                } else {
                    script = <Tagged<Script>>::new();
                    eval_outer_info = <Tagged<ScopeInfo>>::new();
                }
            } else if matches!(scope_info.scope_type(), ScopeType::WITH_SCOPE) {
                if scope_info.is_debug_evaluate_scope() {
                    outer_scope = zone
                        .make_declaration_scope_scope_type(
                            zone,
                            ScopeType::FUNCTION_SCOPE,
                            ast_value_factory,
                            handle_local_isolate(scope_info, isolate),
                        )
                        .cast();
                    outer_scope.set_is_dynamic_scope(true);
                    has_debug_evaluate_scope = true;
                } else {
                    // For scope analysis, debug-evaluate is equivalent to a with scope.
                    outer_scope = zone.make_scope_scope_type(
                        zone,
                        ScopeType::WITH_SCOPE,
                        ast_value_factory,
                        handle_local_isolate(scope_info, isolate),
                    );
                }
            } else if matches!(scope_info.scope_type(), ScopeType::MODULE_SCOPE) {
                outer_scope = zone
                    .make_module_scope_scope_info(handle_local_isolate(scope_info, isolate), ast_value_factory)
                    .cast();
                if !parse_info.is_null() && has_debug_evaluate_scope {
                    parse_info.set_has_module_in_scope_chain();
                }
            } else {
                // DCHECK_EQ(scope_info->scope_type(), CATCH_SCOPE);
                // DCHECK_EQ(scope_info->context_local_count(), 1);
                // DCHECK_EQ(scope_info->context_local_mode(0), VariableMode::Var);
                // DCHECK_EQ(scope_info->context_local_init_flag(0), CreatedInitialized);
                // DCHECK(scope_info->has_inlined_local_names());
                let name = scope_info.context_inlined_local_name(0);
                let maybe_assigned = scope_info.context_local_maybe_assigned_flag(0);
                rt::object!(t = SharedStringAccessGuardIfNeeded::construct(isolate));
                outer_scope = zone.make_scope_ast_raw_string(
                    zone,
                    ast_value_factory.get_string(name, t),
                    maybe_assigned,
                    handle_local_isolate(scope_info, isolate),
                );
            }
            if matches!(deserialization_mode, DeserializationMode::ScopesOnly) {
                outer_scope.m().scope_info = Handle_2::<ScopeInfo>::null();
            }
            if !current_scope.is_null() {
                outer_scope.add_inner_scope(current_scope);
            }
            outer_scope.m().num_heap_slots = scope_info.context_length();
            outer_scope.set_start_position(scope_info.start_position());
            outer_scope.set_end_position(scope_info.end_position());
            current_scope = outer_scope;
            if innermost_scope.is_null() {
                innermost_scope = current_scope;
            }
            scope_info = if scope_info.has_outer_scope_info() {
                scope_info.outer_scope_info_2()
            } else {
                <Tagged<ScopeInfo>>::new()
            };
        }
        if matches!(deserialization_mode, DeserializationMode::IncludingVariables) {
            Self::set_script_scope_info_local_isolate(isolate, script_scope);
        }
        if innermost_scope.is_null() {
            return script_scope.cast();
        }
        script_scope.add_inner_scope(current_scope);
        innermost_scope
    }
}

rt::forward!(Scope as DeserializeScopeChain<Isolate>: deserialize_scope_chain(isolate: Ptr<Isolate>, zone: Ptr<Zone>, scope_info: Tagged<ScopeInfo>, script_scope: Ptr<DeclarationScope>, ast_value_factory: Ptr<AstValueFactory>, deserialization_mode: DeserializationMode, script: Tagged<Script>, eval_outer_info: Tagged<ScopeInfo>, parse_info: Ptr<ParseInfo>) -> Ptr<Scope> = Self::deserialize_scope_chain_isolate);
rt::forward!(Scope as DeserializeScopeChain<LocalIsolate>: deserialize_scope_chain(isolate: Ptr<LocalIsolate>, zone: Ptr<Zone>, scope_info: Tagged<ScopeInfo>, script_scope: Ptr<DeclarationScope>, ast_value_factory: Ptr<AstValueFactory>, deserialization_mode: DeserializationMode, script: Tagged<Script>, eval_outer_info: Tagged<ScopeInfo>, parse_info: Ptr<ParseInfo>) -> Ptr<Scope> = Self::deserialize_scope_chain_local_isolate);

impl Scope {
    pub unsafe fn set_script_scope_info_isolate(isolate: Ptr<Isolate>, script_scope: Ptr<DeclarationScope>) {
        if script_scope.scope_info.base.is_null() {
            script_scope.set_script_scope_info(isolate.factory().global_this_binding_scope_info());
        }
    }

    pub unsafe fn set_script_scope_info_local_isolate(isolate: Ptr<LocalIsolate>, script_scope: Ptr<DeclarationScope>) {
        if script_scope.scope_info.base.is_null() {
            script_scope.set_script_scope_info(isolate.factory().global_this_binding_scope_info());
        }
    }

    pub unsafe fn as_declaration_scope_mut(&self) -> Ptr<DeclarationScope> {
        // Here and below: if an attacker corrupts the in-sandox SFI::unique_id or
        // fields of a Script object, we can get confused about which type of scope
        // we're operating on. These CHECKs defend against that.
        sbxcheck!(self.is_declaration_scope(), c"is_declaration_scope()");
        self.p().cast()
    }

    pub unsafe fn as_declaration_scope(&self) -> Ptr<DeclarationScope> {
        sbxcheck!(self.is_declaration_scope(), c"is_declaration_scope()");
        self.p().cast()
    }

    pub unsafe fn as_module_scope_mut(&self) -> Ptr<ModuleScope> {
        sbxcheck!(self.is_module_scope(), c"is_module_scope()");
        self.p().cast()
    }

    pub unsafe fn as_module_scope(&self) -> Ptr<ModuleScope> {
        sbxcheck!(self.is_module_scope(), c"is_module_scope()");
        self.p().cast()
    }

    pub unsafe fn as_class_scope_mut(&self) -> Ptr<ClassScope> {
        sbxcheck!(self.is_class_scope(), c"is_class_scope()");
        self.p().cast()
    }

    pub unsafe fn as_class_scope(&self) -> Ptr<ClassScope> {
        sbxcheck!(self.is_class_scope(), c"is_class_scope()");
        self.p().cast()
    }
}

impl DeclarationScope {
    pub unsafe fn declare_sloppy_block_function(&self, sloppy_block_function: Ptr<SloppyBlockFunctionStatement>) {
        self.sloppy_block_functions.add(sloppy_block_function);
    }
}

/// Whether {var}, a binding in {scope}, conflicts with a var declaration of the
/// same name in {scope} or an inner scope. Besides lexical bindings, this is the
/// case for the implicit 'arguments' binding in the parameter scope of a
/// function with non-simple parameters: it has Var mode, but var declarations
/// in direct eval inside parameter initializers conflict with it.
pub unsafe fn conflicts_with_var_declaration(scope: Ptr<Scope>, var: Ptr<Variable>) -> bool {
    if is_lexical_variable_mode(var.mode()) {
        return true;
    }
    if matches!(var.mode(), VariableMode::Var)
        && scope.is_function_scope()
        && !scope.as_declaration_scope_mut().has_simple_parameters()
    {
        // Formal parameters were made lexical by make_parameters_non_simple and
        // body-level vars live in the inner var block scope.
        rt::dcheck!(var.raw_name().is_one_byte_equal_to(c"arguments".p()));
        return true;
    }
    false
}

impl DeclarationScope {
    /// Go through sloppy_block_functions and hoist those (into this scope)
    /// which should be hoisted.
    pub unsafe fn hoist_sloppy_block_functions(&self, factory: Ptr<AstNodeFactory>) {
        rt::dcheck!(is_sloppy(Scope::language_mode(self)));
        rt::dcheck!(
            Scope::is_function_scope(self)
                || Scope::is_eval_scope(self)
                || Scope::is_script_scope(self)
                || (Scope::is_block_scope(self) && Scope::outer_scope(self).is_function_scope())
        );
        // DCHECK(has_simple_parameters() || is_block_scope() || is_being_lazily_parsed);
        // DCHECK_EQ(factory == nullptr, is_being_lazily_parsed);
        if self.sloppy_block_functions.is_empty() {
            return;
        }
        // In case of complex parameters the current scope is the body scope and the
        // parameters are stored in the outer scope.
        let parameter_scope: Ptr<Scope> =
            if Scope::has_simple_parameters(self) { self.p().cast() } else { self.outer_scope };
        rt::dcheck!(parameter_scope.is_function_scope() || Scope::is_eval_scope(self) || Scope::is_script_scope(self));
        let decl_scope = self.get_non_eval_declaration_scope();
        let outer_scope = decl_scope.outer_scope();
        // For each variable which is used as a function declaration in a sloppy
        // block,
        let begin = self.sloppy_block_functions.begin_mut();
        let end = self.sloppy_block_functions.end_mut();
        while !begin.eq(end) {
            'next: {
                let sloppy_block_function = *begin.deref();
                let name = sloppy_block_function.name();
                // If the variable wouldn't conflict with a lexical declaration
                // or parameter,

                // Check if there's a conflict with a parameter.
                let maybe_parameter = parameter_scope.lookup_local(name);
                if !maybe_parameter.is_null() && maybe_parameter.is_parameter_2() {
                    break 'next;
                }
                // Check if there's a conflict with a lexical declaration
                let mut query_scope = sloppy_block_function.scope().outer_scope();
                let mut should_hoist = true;
                // It is not sufficient to just do a Lookup on query_scope: for
                // example, that does not prevent hoisting of the function in
                // `{ let e; try {} catch (e) { function e(){} } }`
                //
                // Don't use a generic cache scope, as the cache scope would be the outer
                // scope and we terminate the iteration there anyway.
                loop {
                    let mut var = query_scope.lookup_in_scope_or_scope_info(name, query_scope);
                    if !var.is_null()
                        && conflicts_with_var_declaration(query_scope, var)
                        && !var.is_sloppy_block_function()
                    {
                        should_hoist = false;
                        break;
                    }
                    query_scope = query_scope.outer_scope();
                    if query_scope == outer_scope {
                        break;
                    }
                }
                if !should_hoist {
                    break 'next;
                }
                let var: Ptr<Variable>;
                if !factory.is_null() {
                    // DCHECK(!is_being_lazily_parsed);
                    let pos = sloppy_block_function.position();
                    let mut ok = true;
                    let mut was_added = false;
                    let declaration = factory.new_variable_declaration(pos);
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
                    var = self.declare_variable(
                        declaration.cast(),
                        name,
                        pos,
                        VariableMode::Var,
                        VariableKind::NORMAL_VARIABLE,
                        Variable::default_initialization_flag(VariableMode::Var),
                        was_added.p(),
                        Ptr::null(),
                        ok.p(),
                    );
                    rt::dcheck!(ok);
                    let source = factory.new_variable_proxy(sloppy_block_function.var(), NO_SOURCE_POSITION);
                    let target = factory.new_variable_proxy(var, NO_SOURCE_POSITION);
                    let assignment =
                        factory.new_assignment(sloppy_block_function.init(), target.cast(), source.cast(), pos);
                    assignment.set_lookup_hoisting_mode(LookupHoistingMode::LegacySloppy);
                    let statement = factory.new_expression_statement(assignment.cast(), pos).cast::<Statement>();
                    sloppy_block_function.set_statement(statement);
                } else {
                    // DCHECK(is_being_lazily_parsed);
                    let mut was_added = false;
                    var = self.declare_variable_name(
                        name,
                        VariableMode::Var,
                        was_added.p(),
                        VariableKind::NORMAL_VARIABLE,
                    );
                }
                if matches!(sloppy_block_function.init(), TokenValue::Assign) {
                    var.set_maybe_assigned_2();
                }
            }
            begin.inc();
        }
    }

    /// Compute top scope and allocate variables. For lazy compilation the top
    /// scope only contains the single lazily compiled function, so this
    /// doesn't re-allocate variables repeatedly.
    ///
    /// Returns false if private names can not be resolved and
    /// ParseInfo's pending_error_handler will be populated with an
    /// error. Otherwise, returns true.
    pub unsafe fn analyze(info: Ptr<ParseInfo>) -> bool {
        rt::dcheck!(!info.literal().is_null());
        let scope = info.literal().scope();
        let allow_deref = optional_3::<AllowHandleDereference>::new();
        if scope.is_eval_scope() && is_sloppy(scope.language_mode()) {
            let mut factory = AstNodeFactory::new(info.ast_value_factory(), info.zone());
            scope.hoist_sloppy_block_functions(factory.p());
            scope.remove_dynamic();
        }
        // We are compiling one of four cases:
        // 1) top-level code,
        // 2) a function/eval/module on the top-level
        // 4) a class member initializer function scope
        // 3) 4 function/eval in a scope that was already resolved.
        // DCHECK(scope->is_script_scope() || scope->outer_scope()->is_script_scope() ||
        //     scope->outer_scope()->already_resolved);
        // The outer scope is never lazy.
        scope.set_should_eager_compile();
        if scope.must_use_preparsed_scope_data() {
            rt::dcheck!(matches!(scope.scope_type, ScopeType::FUNCTION_SCOPE));
            allow_deref.emplace_2();
            info.consumed_preparse_data().restore_scope_allocation_data(scope, info.ast_value_factory(), info.zone());
        }
        if !scope.allocate_variables(info) {
            return false;
        }
        scope.rewrite_repl_global_variables();
        true
    }

    pub unsafe fn declare_this(&self, ast_value_factory: Ptr<AstValueFactory>) {
        rt::dcheck!(self.has_this_declaration());
        let derived_constructor = is_derived_constructor(self.function_kind);
        self.m().receiver = self.zone().make(Variable::new(
            self.p().cast(),
            ast_value_factory.this_string(),
            if derived_constructor { VariableMode::Const } else { VariableMode::Var },
            VariableKind::THIS_VARIABLE,
            if derived_constructor {
                InitializationFlag::NeedsInitialization
            } else {
                InitializationFlag::CreatedInitialized
            },
            MaybeAssignedFlag::NotAssigned,
            IsStaticFlag::NotStatic,
        ));
        // Derived constructors have hole checks when calling super. Mark the 'this'
        // variable as having hole initialization forced so that TDZ elision analysis
        // applies and numbers the variable.
        if derived_constructor {
            self.receiver.force_hole_initialization(ForceHoleInitializationFlag::HasHoleCheckUseInUnknownScope);
        }
        self.locals.add(self.receiver);
    }

    pub unsafe fn declare_arguments(&self, ast_value_factory: Ptr<AstValueFactory>) {
        rt::dcheck!(Scope::is_function_scope(self));
        rt::dcheck!(!self.is_arrow_scope());
        // Because when arguments is not nullptr, we already declared
        // "arguments exotic object" to add it into parameters before
        // impl()->insert_shadowing_var_binding_initializers, so here
        // only declare "arguments exotic object" when arguments
        // is nullptr
        if !self.arguments.is_null() {
            return;
        }
        // Declare 'arguments' variable which exists in all non arrow functions.  Note
        // that it might never be accessed, in which case it won't be allocated during
        // variable allocation.
        let mut was_added = false;
        self.m().arguments = self.declare(
            self.zone(),
            ast_value_factory.arguments_string(),
            VariableMode::Var,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            was_added.p(),
        );
        // According to https://tc39.es/ecma262/#sec-functiondeclarationinstantiation
        // step 18 we should set argumentsObjectNeeded to false if has lexical
        // declared arguments only when hasParameterExpressions is false
        if !was_added {
            if is_lexical_variable_mode(self.arguments.mode()) && self.has_simple_parameters() {
                // Check if there's lexically declared variable named arguments to avoid
                // redeclaration. See
                // https://tc39.es/ecma262/#sec-functiondeclarationinstantiation, step 20.
                self.m().arguments = Ptr::null();
            } else {
                self.arguments.set_maybe_assigned_2();
            }
        }
    }

    pub unsafe fn declare_default_function_variables(&self, ast_value_factory: Ptr<AstValueFactory>) {
        rt::dcheck!(Scope::is_function_scope(self));
        rt::dcheck!(!self.is_arrow_scope());
        self.declare_this(ast_value_factory);
        let mut was_added = false;
        self.m().new_target = self.declare(
            self.zone(),
            ast_value_factory.dot_new_target_string(),
            VariableMode::Const,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            was_added.p(),
        );
        rt::dcheck!(was_added);
        if is_concise_method(self.function_kind)
            || is_class_constructor(self.function_kind)
            || is_accessor_function(self.function_kind)
        {
            self.ensure_rare_data().m().this_function = self.declare(
                self.zone(),
                ast_value_factory.dot_this_function_string(),
                VariableMode::Const,
                VariableKind::NORMAL_VARIABLE,
                InitializationFlag::CreatedInitialized,
                MaybeAssignedFlag::NotAssigned,
                was_added.p(),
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
    pub unsafe fn declare_function_var(&self, name: Ptr<AstRawString>, mut cache: Ptr<Scope>) -> Ptr<Variable> {
        rt::dcheck!(Scope::is_function_scope(self));
        if cache.is_null() {
            rt::dcheck!(self.function.is_null());
            cache = self.p().cast();
        }
        rt::dcheck!(Scope::is_outer_scope_of(self, cache));
        rt::dcheck!(cache.variables.lookup(name).is_null());
        if self.function.is_null() {
            let kind: VariableKind = if is_sloppy(self.language_mode()) {
                VariableKind::SLOPPY_FUNCTION_NAME_VARIABLE
            } else {
                VariableKind::NORMAL_VARIABLE
            };
            self.m().function = self.zone().make(Variable::new(
                self.p().cast(),
                name,
                VariableMode::Const,
                kind,
                InitializationFlag::CreatedInitialized,
                MaybeAssignedFlag::NotAssigned,
                IsStaticFlag::NotStatic,
            ));
        }
        if self.sloppy_eval_can_extend_vars() {
            cache.non_local(name, VariableMode::Dynamic);
        } else {
            cache.variables.add(self.function);
        }
        self.function
    }

    /// Declare some special internal variables which must be accessible to
    /// Ignition without ScopeInfo.
    pub unsafe fn declare_generator_object_var(&self, name: Ptr<AstRawString>) -> Ptr<Variable> {
        rt::dcheck!(Scope::is_function_scope(self) || Scope::is_module_scope(self) || Scope::is_repl_mode_scope(self));
        rt::dcheck!(self.generator_object_var().is_null());
        let v = self.new_temporary_with_maybe_assigned(name, MaybeAssignedFlag::NotAssigned);
        let p = self.ensure_rare_data().generator_object.p();
        *p.m() = v;
        let result = *p;
        result.set_is_used();
        result
    }
}

impl Scope {
    /// Checks if the block scope is redundant, i.e. it does not contain any
    /// block scoped declarations. In that case it is removed from the scope
    /// tree and its children are reparented.
    pub unsafe fn finalize_block_scope(&self) -> Ptr<Self> {
        rt::dcheck!(self.is_block_scope());
        if self.variables.occupancy() > 0
            || (self.is_declaration_scope() && self.as_declaration_scope_mut().sloppy_eval_can_extend_vars())
        {
            return self.p();
        }
        rt::dcheck!(!self.is_class_scope());
        // Remove this scope from outer scope.
        self.outer_scope().remove_inner_scope(self.p());
        // Reparent inner scopes.
        if !self.inner_scope.is_null() {
            let mut scope = self.inner_scope;
            loop {
                scope.m().outer_scope = self.outer_scope();
                if self.private_name_lookup_skips_outer_class() {
                    scope.set_private_name_lookup_skips_outer_class(true);
                    scope.get_closure_scope_mut().record_needs_private_name_context_chain_recalc();
                }
                if scope.is_function_scope() {
                    scope.set_is_hoisted_in_context(false);
                }
                if scope.sibling.is_null() {
                    break;
                }
                scope = scope.sibling;
            }
            scope.m().sibling = self.outer_scope().inner_scope;
            self.outer_scope().m().inner_scope = self.inner_scope;
            self.m().inner_scope = Ptr::null();
        }
        // Move unresolved variables
        if !self.unresolved_list.is_empty() {
            self.outer_scope().unresolved_list.append(self.unresolved_list.p());
            self.unresolved_list.clear();
        }
        if self.inner_scope_calls_eval() {
            self.outer_scope().set_inner_scope_calls_eval(true);
        }
        if self.has_removed_inner_function {
            self.outer_scope().m().has_removed_inner_function = true;
        }
        // No need to propagate sloppy_eval_can_extend_vars, since if it was relevant
        // to this scope we would have had to bail out at the top.
        rt::dcheck!(!self.is_declaration_scope() || !self.as_declaration_scope_mut().sloppy_eval_can_extend_vars());
        // This block does not need a context.
        rt::dcheck!(0 == self.num_heap_slots);
        Ptr::null()
    }
}

impl DeclarationScope {
    /// Adds a local variable in this scope's locals list. This is for adjusting
    /// the scope of temporaries and do-expression vars when desugaring parameter
    /// initializers.
    pub unsafe fn add_local(&self, var: Ptr<Variable>) {
        // DCHECK(!already_resolved);
        // Temporaries are only placed in ClosureScopes.
        rt::dcheck!(Scope::get_closure_scope_mut(self) == self.p());
        self.locals.add(var);
    }
}

impl ScopeSnapshot {
    pub unsafe fn reparent(&self, new_parent: Ptr<DeclarationScope>) {
        rt::dcheck!(new_parent.cast() == self.outer_scope.inner_scope);
        rt::dcheck!(new_parent.outer_scope == self.outer_scope);
        rt::dcheck!(new_parent == Scope::get_closure_scope_mut(&*new_parent));
        rt::dcheck!(new_parent.inner_scope.is_null());
        // DCHECK(new_parent->unresolved_list.is_empty());
        let mut inner_scope = new_parent.sibling;
        if inner_scope != self.top_inner_scope {
            while inner_scope.sibling() != self.top_inner_scope {
                inner_scope.m().outer_scope = new_parent.cast();
                inner_scope.set_private_name_lookup_skips_outer_class(false);
                if inner_scope.inner_scope_calls_eval() {
                    new_parent.set_inner_scope_calls_eval(true);
                }
                rt::dcheck!(inner_scope != new_parent.cast());
                inner_scope = inner_scope.sibling();
            }
            inner_scope.m().outer_scope = new_parent.cast();
            inner_scope.set_private_name_lookup_skips_outer_class(false);
            if inner_scope.inner_scope_calls_eval() {
                new_parent.set_inner_scope_calls_eval(true);
            }
            new_parent.m().inner_scope = new_parent.sibling;
            inner_scope.m().sibling = Ptr::null();
            // Reset the sibling rather than the inner_scope since we
            // want to keep new_parent there.
            new_parent.m().sibling = self.top_inner_scope;
        }
        new_parent.unresolved_list.move_tail(self.outer_scope.unresolved_list.p(), self.top_unresolved);
        // Move temporaries allocated for complex parameter initializers.
        let outer_closure = self.outer_scope.get_closure_scope_mut();
        let it = self.top_local;
        while !{
            let a = outer_closure.locals().end_mut();
            it.eq(a)
        } {
            let local = *it.deref();
            rt::dcheck!(matches!(local.mode(), VariableMode::Temporary));
            rt::dcheck!(local.scope() == local.scope().get_closure_scope_mut().cast());
            rt::dcheck!(local.scope() != new_parent.cast());
            local.set_scope(new_parent.cast());
            it.inc();
        }
        new_parent.locals.move_tail(outer_closure.locals(), self.top_local);
        outer_closure.locals.rewind(self.top_local);
        // Move eval calls since Snapshot's creation into new_parent.
        if self.outer_scope.calls_eval() {
            new_parent.record_eval_call();
            self.outer_scope.set_calls_eval(false);
            self.declaration_scope.set_calls_eval(false);
            self.declaration_scope.set_sloppy_eval_can_extend_vars(false);
            self.declaration_scope.set_is_dynamic_scope(false);
        }
    }
}

impl Scope {
    pub unsafe fn lookup_in_scope_info(&self, name: Ptr<AstRawString>, cache: Ptr<Self>) -> Ptr<Variable> {
        rt::dcheck!(!self.scope_info.base.is_null());
        rt::dcheck!(self.is_outer_scope_of(cache));
        rt::dcheck!(cache.variables.lookup(name).is_null());
        let tagged_name = <Tagged<String>>::from_tagged(name.string().deref());
        let scope_info = self.scope_info.deref();
        // The Scope is backed up by ScopeInfo. This means it cannot operate in a
        // heap-independent mode, and all strings must be internalized immediately. So
        // it's ok to get the Handle<String> here.
        let mut location = VariableLocation::UNALLOCATED;
        let mut lookup_result = rt::room!(VariableLookupResult);
        lookup_result.initializer_position = NO_SOURCE_POSITION;
        location = VariableLocation::CONTEXT;
        let mut index = scope_info.context_slot_index_with_lookup_result(tagged_name, lookup_result.p());
        let mut found = index >= 0;
        if !found && self.is_module_scope() {
            location = VariableLocation::MODULE;
            index = scope_info.module_index(
                tagged_name,
                lookup_result.mode.p(),
                lookup_result.init_flag.p(),
                lookup_result.maybe_assigned_flag.p(),
                lookup_result.initializer_position.p(),
            );
            found = index != 0;
        }
        if !found {
            index = scope_info.function_context_slot_index_with_name(tagged_name);
            if index < 0 {
                // Nowhere found.
                return Ptr::null();
            }
            let var = self.as_declaration_scope_mut().declare_function_var(name, cache);
            rt::dcheck!(matches!(var.mode(), VariableMode::Const));
            var.allocate_to(VariableLocation::CONTEXT, index);
            return cache.variables.lookup(name);
        }
        // DCHECK_NE(index, scope_info->receiver_context_slot_index());
        if !self.is_module_scope() {}
        if self.is_class_scope() && scope_info.has_saved_class_variable() {
            let pair { first: class_name, second: class_index } = scope_info.saved_class_variable();
            if class_name.base.base.eq(tagged_name.base.base) {
                cache.variables.add(self.as_class_scope_mut().class_variable());
                return self.as_class_scope_mut().class_variable();
            }
        }
        let mut was_added = false;
        let var = cache.variables.declare(
            self.zone(),
            self.p(),
            name,
            lookup_result.mode,
            VariableKind::NORMAL_VARIABLE,
            lookup_result.init_flag,
            lookup_result.maybe_assigned_flag,
            IsStaticFlag::NotStatic,
            was_added.p(),
        );
        rt::dcheck!(was_added);
        var.allocate_to(location, index);
        var.set_initializer_position(lookup_result.initializer_position);
        var
    }
}

impl DeclarationScope {
    /// Declare a parameter in this scope.  When there are duplicated
    /// parameters the rightmost one 'wins'.  However, the implementation
    /// expects all parameters to be declared and from left to right.
    pub unsafe fn declare_parameter(
        &self,
        name: Ptr<AstRawString>,
        mode: VariableMode,
        is_optional: bool,
        is_rest: bool,
        ast_value_factory: Ptr<AstValueFactory>,
        position: i32,
    ) -> Ptr<Variable> {
        // DCHECK(!already_resolved);
        rt::dcheck!(Scope::is_function_scope(self) || Scope::is_module_scope(self));
        rt::dcheck!(!self.has_rest());
        rt::dcheck!(!is_optional || !is_rest);
        // DCHECK(!is_being_lazily_parsed);
        rt::dcheck!(!self.was_lazily_parsed());
        let var: Ptr<Variable> =
            if matches!(mode, VariableMode::Temporary) { self.new_temporary(name) } else { self.lookup_local(name) };
        self.set_has_rest(is_rest);
        var.set_initializer_position(position);
        self.params.add_2(var, self.zone());
        if !is_rest {
            self.m().num_parameters = self.num_parameters.wrapping_add(1);
        }
        if name == ast_value_factory.arguments_string() {
            self.set_has_arguments_parameter(true);
        }
        var
    }

    /// Makes sure that num_parameters and has_rest is correct for the preparser.
    pub unsafe fn record_parameter(&self, is_rest: bool) {
        // DCHECK(!already_resolved);
        rt::dcheck!(Scope::is_function_scope(self) || Scope::is_module_scope(self));
        // DCHECK(is_being_lazily_parsed);
        rt::dcheck!(!self.has_rest());
        self.set_has_rest(is_rest);
        if !is_rest {
            self.m().num_parameters = self.num_parameters.wrapping_add(1);
        }
    }
}

impl Scope {
    /// Declare a local variable in this scope. If the variable has been
    /// declared before, the previously declared variable is returned.
    pub unsafe fn declare_local(
        &self,
        name: Ptr<AstRawString>,
        mode: VariableMode,
        kind: VariableKind,
        was_added: Ptr<bool>,
        init_flag: InitializationFlag,
    ) -> Ptr<Variable> {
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
        rt::dcheck!(!self.get_declaration_scope().was_lazily_parsed());
        let var = self.declare(self.zone(), name, mode, kind, init_flag, MaybeAssignedFlag::NotAssigned, was_added);
        var
    }

    pub unsafe fn declare_variable(
        &self,
        declaration: Ptr<Declaration>,
        name: Ptr<AstRawString>,
        pos: i32,
        mode: VariableMode,
        kind: VariableKind,
        init: InitializationFlag,
        was_added: Ptr<bool>,
        sloppy_mode_block_scope_function_redefinition: Ptr<bool>,
        ok: Ptr<bool>,
    ) -> Ptr<Variable> {
        // Private methods should be declared with ClassScope::declare_private_name()
        rt::dcheck!(!is_private_method_or_accessor_variable_mode(mode));
        rt::dcheck!(is_declared_variable_mode(mode));
        // DCHECK(!already_resolved);
        // DCHECK(!get_declaration_scope()->is_being_lazily_parsed());
        rt::dcheck!(!self.get_declaration_scope().was_lazily_parsed());
        if matches!(mode, VariableMode::Var) && !self.is_declaration_scope() {
            return self.get_declaration_scope().declare_variable(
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
        rt::dcheck!(!self.is_catch_scope());
        rt::dcheck!(!self.is_with_scope());
        rt::dcheck!(self.is_declaration_scope() || (is_lexical_variable_mode(mode) && self.is_block_scope()));
        rt::dcheck!(!name.is_null());
        let mut var = self.lookup_local(name);
        // Declare the variable in the declaration scope.
        *was_added.m() = var.is_null();
        if *was_added {
            if self.is_eval_scope() && is_sloppy(self.language_mode()) && matches!(mode, VariableMode::Var) {
                // In a var binding in a sloppy direct eval, pollute the enclosing scope
                // with this new binding by doing the following:
                // The proxy is bound to a lookup variable to force a dynamic declaration
                // using the DeclareEvalVar or DeclareEvalFunction runtime functions.
                rt::dcheck!(matches!(kind, VariableKind::NORMAL_VARIABLE));
                var = self.non_local(name, VariableMode::Dynamic);
                // Mark the var as used in case anyone outside the eval wants to use it.
                var.set_is_used();
            } else {
                // Declare the name.
                var = self.declare_local(name, mode, kind, was_added, init);
                rt::dcheck!(*was_added);
            }
        } else {
            var.set_maybe_assigned_2();
            if is_lexical_variable_mode(mode) || is_lexical_variable_mode(var.mode()) {
                // The name was declared in this scope before; check for conflicting
                // re-declarations. We have a conflict if either of the declarations is
                // not a var (in script scope, we also have to ignore legacy const for
                // compatibility). There is similar code in runtime.cc in the Declare
                // functions. The function CheckConflictingVarDeclarations checks for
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
                *ok.m() =
                    var.is_sloppy_block_function() && matches!(kind, VariableKind::SLOPPY_BLOCK_FUNCTION_VARIABLE);
                *sloppy_mode_block_scope_function_redefinition.m() = *ok;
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
        self.decls.add(declaration);
        declaration.set_var(var);
        var
    }

    /// Returns nullptr if there was a declaration conflict.
    pub unsafe fn declare_variable_name(
        &self,
        name: Ptr<AstRawString>,
        mode: VariableMode,
        was_added: Ptr<bool>,
        kind: VariableKind,
    ) -> Ptr<Variable> {
        rt::dcheck!(is_declared_variable_mode(mode));
        // DCHECK(!already_resolved);
        // DCHECK(get_declaration_scope()->is_being_lazily_parsed());
        // Private methods should be declared with ClassScope::declare_private_name()
        rt::dcheck!(!is_private_method_or_accessor_variable_mode(mode));
        if matches!(mode, VariableMode::Var) && !self.is_declaration_scope() {
            return self.get_declaration_scope().declare_variable_name(name, mode, was_added, kind);
        }
        rt::dcheck!(!self.is_with_scope());
        rt::dcheck!(!self.is_eval_scope());
        rt::dcheck!(self.is_declaration_scope() || is_lexical_variable_mode(mode));
        rt::dcheck!(self.scope_info.base.is_null());
        // Declare the variable in the declaration scope.
        let var = self.declare_local(name, mode, kind, was_added, InitializationFlag::CreatedInitialized);
        if !*was_added {
            if is_lexical_variable_mode(mode) || is_lexical_variable_mode(var.mode()) {
                if !var.is_sloppy_block_function() || !matches!(kind, VariableKind::SLOPPY_BLOCK_FUNCTION_VARIABLE) {
                    // Duplicate functions are allowed in the sloppy mode, but if this is
                    // not a function declaration, it's an error. This is an error PreParser
                    // hasn't previously detected.
                    return Ptr::null();
                }
                // Sloppy block function redefinition.
            }
            var.set_maybe_assigned_2();
        }
        var.set_is_used();
        var
    }

    pub unsafe fn declare_catch_variable_name(&self, name: Ptr<AstRawString>) -> Ptr<Variable> {
        // DCHECK(!already_resolved);
        rt::dcheck!(self.is_catch_scope());
        rt::dcheck!(self.scope_info.base.is_null());
        let mut was_added = false;
        let result = self.declare(
            self.zone(),
            name,
            VariableMode::Var,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            was_added.p(),
        );
        rt::dcheck!(was_added);
        result.set_is_used();
        result
    }

    pub unsafe fn add_unresolved(&self, proxy: Ptr<VariableProxy>) {
        // The scope is only allowed to already be resolved if we're reparsing a class
        // initializer. Class initializers will manually resolve these references
        // separate from regular variable resolution.
        // DCHECK_IMPLIES(already_resolved, reparsing_for_class_initializer);
        rt::dcheck!(!proxy.is_resolved());
        self.unresolved_list.add(proxy);
    }
}

impl DeclarationScope {
    /// Declare an implicit global variable in this scope which must be a
    /// script scope.  The variable was introduced (possibly from an inner
    /// scope) by a reference to an unresolved variable with no intervening
    /// with statements or eval calls.
    pub unsafe fn declare_dynamic_global(
        &self,
        name: Ptr<AstRawString>,
        kind: VariableKind,
        cache: Ptr<Scope>,
    ) -> Ptr<Variable> {
        rt::dcheck!(Scope::is_script_scope(self));
        let mut was_added = false;
        cache.variables.declare(
            self.zone(),
            self.p().cast(),
            name,
            VariableMode::DynamicGlobal,
            kind,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            IsStaticFlag::NotStatic,
            was_added.p(),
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
    pub unsafe fn delete_unresolved(&self, var: Ptr<VariableProxy>) {
        // DCHECK(unresolved_list.Contains(var));
        var.mark_removed_from_unresolved();
    }

    /// Creates a new temporary variable in this scope's TemporaryScope.  The
    /// name is only used for printing and cannot be used to find the variable.
    /// In particular, the only way to get hold of the temporary is by keeping the
    /// Variable* around.  The name should not clash with a legitimate variable
    /// names.
    /// TODO(verwaest): Move to DeclarationScope?
    pub unsafe fn new_temporary(&self, name: Ptr<AstRawString>) -> Ptr<Variable> {
        self.new_temporary_with_maybe_assigned(name, MaybeAssignedFlag::MaybeAssigned)
    }

    pub unsafe fn new_temporary_with_maybe_assigned(
        &self,
        name: Ptr<AstRawString>,
        maybe_assigned: MaybeAssignedFlag,
    ) -> Ptr<Variable> {
        let scope = self.get_closure_scope_mut();
        let var = self.zone().make(Variable::new(
            scope.cast(),
            name,
            VariableMode::Temporary,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            IsStaticFlag::NotStatic,
        ));
        scope.add_local(var);
        if matches!(maybe_assigned, MaybeAssignedFlag::MaybeAssigned) {
            var.set_maybe_assigned_2();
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
        &self,
        allowed_catch_binding_var_redeclaration: Ptr<bool>,
    ) -> Ptr<Declaration> {
        if self.has_checked_syntax() {
            return Ptr::null();
        }
        let begin = self.decls.begin_mut();
        let end_2 = self.decls.end_mut();
        while !begin.eq(end_2) {
            'next: {
                let decl = *begin.deref();
                // Lexical vs lexical conflicts within the same scope have already been
                // captured in Parser::Declare. The only conflicts we still need to check
                // are lexical vs nested var.
                if decl.is_variable_declaration() && !decl.as_variable_declaration().as_nested().is_null() {
                    let mut current = decl.as_variable_declaration().as_nested().scope();
                    if !matches!(decl.var().mode(), VariableMode::Var)
                        && !matches!(decl.var().mode(), VariableMode::Dynamic)
                    {
                        break 'next;
                    }
                    // Iterate through all scopes until the declaration scope.
                    loop {
                        'next2: {
                            // There is a conflict if there exists a non-VAR binding.
                            let other_var = current.lookup_local(decl.var().raw_name());
                            if current.is_catch_scope() {
                                *allowed_catch_binding_var_redeclaration.m() |= !other_var.is_null();
                                current = current.outer_scope();
                                break 'next2;
                            }
                            if !other_var.is_null() {
                                rt::dcheck!(is_lexical_variable_mode(other_var.mode()));
                                return decl;
                            }
                            current = current.outer_scope();
                        }
                        if current == self.p().cast() {
                            break;
                        }
                    }
                }
            }
            begin.inc();
        }
        if !self.is_eval_scope() {
            return Ptr::null();
        }
        if !is_sloppy(self.language_mode()) {
            return Ptr::null();
        }
        // Var declarations in sloppy eval are hoisted to the first non-eval
        // declaration scope. Check for conflicts between the eval scope that
        // declaration scope.
        let end = self.outer_scope().get_non_eval_declaration_scope().outer_scope();
        let begin_2 = self.decls.begin_mut();
        let end_3 = self.decls.end_mut();
        while !begin_2.eq(end_3) {
            'next: {
                let decl = *begin_2.deref();
                if is_lexical_variable_mode(decl.var().mode()) {
                    break 'next;
                }
                let mut current = self.outer_scope;
                // Iterate through all scopes until and including the declaration scope.
                loop {
                    // There is a conflict if there exists a non-VAR binding up to the
                    // declaration scope in which this sloppy-eval runs.
                    //
                    // Use the current scope as the cache. We can't use the regular cache
                    // since catch scope vars don't result in conflicts, but they will mask
                    // variables for regular scope resolution. We have to make sure to not put
                    // masked variables in the cache used for regular lookup.
                    let other_var = current.lookup_in_scope_or_scope_info(decl.var().raw_name(), current);
                    if !other_var.is_null() && !current.is_catch_scope() {
                        if conflicts_with_var_declaration(current, other_var) {
                            return decl;
                        }
                        // Otherwise {other_var} is a var-like binding that does not conflict
                        // with anything, so neither can {decl}. Catch scope bindings are
                        // handled by the if above.
                        break;
                    }
                    current = current.outer_scope();
                    if current == end {
                        break;
                    }
                }
            }
            begin_2.inc();
        }
        Ptr::null()
    }
}

impl Scope {
    /// Find variable with (variable->mode() <= |mode_limit|) that was declared in
    /// |scope|. This is used to catch patterns like `try{}catch(e){let e;}` and
    /// function([e]) { let e }, which are errors even though the two 'e's are each
    /// time declared in different scopes. Returns the first duplicate variable
    /// name if there is one, nullptr otherwise.
    pub unsafe fn find_variable_declared_in(&self, scope: Ptr<Self>, mode_limit: VariableMode) -> Ptr<AstRawString> {
        let variables = scope.variables.p();
        let mut p = variables.start();
        while !p.is_null() {
            let name = p.key.cast::<AstRawString>();
            let var = self.lookup_local(name);
            if !var.is_null() && var.mode() as u8 <= mode_limit as u8 {
                return name;
            }
            p = variables.next(p);
        }
        Ptr::null()
    }
}

impl DeclarationScope {
    pub unsafe fn deserialize_receiver(&self, ast_value_factory: Ptr<AstValueFactory>) {
        if self.is_script_scope() {
            rt::dcheck!(!self.receiver.is_null());
            return;
        }
        rt::dcheck!(self.has_this_declaration());
        self.declare_this(ast_value_factory);
        if self.is_debug_evaluate_scope() {
            self.receiver.allocate_to(VariableLocation::LOOKUP, -1);
        } else {
            self.receiver.allocate_to(VariableLocation::CONTEXT, self.scope_info.receiver_context_slot_index());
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
    pub unsafe fn allocate_variables(&self, info: Ptr<ParseInfo>) -> bool {
        // Module variables must be allocated before variable resolution
        // to ensure that update_needs_hole_check() can detect import variables.
        if self.is_module_scope() {
            self.as_module_scope_mut().allocate_module_variables();
        }
        rt::local!(private_name_scope_iter = PrivateNameScopeIterator::construct(self.p().cast()));
        if !private_name_scope_iter.done() && !private_name_scope_iter.get_scope().resolve_private_names(info) {
            rt::dcheck!(info.pending_error_handler().has_pending_error());
            return false;
        }
        if !self.resolve_variables_recursively(info.scope().cast()) {
            rt::dcheck!(info.pending_error_handler().has_pending_error());
            return false;
        }
        // Don't allocate variables of preparsed scopes.
        if !self.was_lazily_parsed() {
            self.allocate_variables_recursively();
            if self.needs_private_name_context_chain_recalc() {
                self.recalc_private_name_context_chain();
            }
        }
        true
    }
}

impl Scope {
    pub unsafe fn has_receiver_to_deserialize(&self) -> bool {
        !self.scope_info.base.is_null() && self.scope_info.has_allocated_receiver()
    }

    pub unsafe fn has_this_reference(&self) -> bool {
        if self.is_declaration_scope() && self.as_declaration_scope().has_this_reference() {
            return true;
        }
        let mut scope = self.inner_scope;
        while !scope.is_null() {
            if !scope.is_declaration_scope() || !scope.as_declaration_scope_mut().has_this_declaration() {
                if scope.has_this_reference() {
                    return true;
                }
            }
            scope = scope.sibling;
        }
        false
    }

    /// Determine if we can parse a function literal in this scope lazily without
    /// caring about the unresolved variables within.
    pub unsafe fn allows_lazy_parsing_without_unresolved_variables(&self, outer: Ptr<Self>) -> bool {
        // If none of the outer scopes need to decide whether to context allocate
        // specific variables, we can preparse inner functions without unresolved
        // variables. Otherwise we need to find unresolved variables to force context
        // allocation of the matching declarations. We can stop at the outer scope for
        // the parse, since context allocation of those variables is already
        // guaranteed to be correct.
        let mut s = self.p();
        while s != outer {
            'next: {
                // Eval forces context allocation on all outer scopes, so we don't need to
                // look at those scopes. Sloppy eval makes top-level non-lexical variables
                // dynamic, whereas strict-mode requires context allocation.
                if s.is_eval_scope() {
                    return is_sloppy(s.language_mode());
                }
                // Catch scopes force context allocation of all variables.
                if s.is_catch_scope() {
                    break 'next;
                }
                // With scopes do not introduce variables that need allocation.
                if s.is_with_scope() {
                    break 'next;
                }
                rt::dcheck!(s.is_module_scope() || s.is_block_scope() || s.is_function_scope());
                return false;
            }
            s = s.outer_scope;
        }
        true
    }
}

impl DeclarationScope {
    /// Determine if we can use lazy compilation for this scope.
    pub unsafe fn allows_lazy_compilation(&self) -> bool {
        // Functions which force eager compilation and class member initializer
        // functions are not lazily compilable.
        !self.force_eager_compilation() && !is_class_initializer_function(self.function_kind())
    }
}

impl Scope {
    /// The number of contexts between this and scope; zero if this == scope.
    pub unsafe fn context_chain_length(&self, scope: Ptr<Self>) -> i32 {
        let mut n: i32 = 0;
        let mut s = self.p();
        while s != scope {
            rt::dcheck!(!s.is_null()); // scope must be in the scope chain
            if s.needs_context() {
                n = n.wrapping_add(1);
            }
            s = s.outer_scope;
        }
        n
    }

    /// The number of contexts between this and the outermost context that has a
    /// sloppy eval call. One if this->sloppy_eval_can_extend_vars().
    pub unsafe fn context_chain_length_until_outermost_sloppy_eval(&self) -> i32 {
        let mut result: i32 = 0;
        let mut length: i32 = 0;
        let mut s = self.p();
        while !s.is_null() {
            'next: {
                if !s.needs_context() {
                    break 'next;
                }
                length = length.wrapping_add(1);
                if s.is_declaration_scope() && s.as_declaration_scope().sloppy_eval_can_extend_vars() {
                    result = length;
                }
            }
            s = s.outer_scope();
        }
        result
    }

    /// Find the first function, script, eval or (declaration) block scope. This is
    /// the scope where var declarations will be hoisted to in the implementation.
    pub unsafe fn get_declaration_scope(&self) -> Ptr<DeclarationScope> {
        let mut scope = self.p();
        while !scope.is_declaration_scope() {
            scope = scope.outer_scope();
        }
        scope.as_declaration_scope_mut()
    }

    /// Find the first function, script, or (declaration) block scope.
    /// This is the scope where var declarations will be hoisted to in the
    /// implementation, including vars in direct sloppy eval calls.
    ///
    /// TODO(leszeks): Check how often we skip eval scopes in get_declaration_scope,
    /// and possibly merge this with get_declaration_scope.
    pub unsafe fn get_non_eval_declaration_scope(&self) -> Ptr<DeclarationScope> {
        let mut scope = self.p();
        while !scope.is_declaration_scope() || scope.is_eval_scope() {
            scope = scope.outer_scope();
        }
        scope.as_declaration_scope_mut()
    }

    pub unsafe fn get_closure_scope(&self) -> Ptr<DeclarationScope> {
        let mut scope = self.p();
        while !scope.is_closure_scope() {
            scope = scope.outer_scope();
        }
        scope.as_declaration_scope()
    }

    /// Find the first non-block declaration scope. This should be either a script,
    /// function, or eval scope. Same as DeclarationScope(), but skips declaration
    /// "block" scopes. Used for differentiating associated function objects (i.e.,
    /// the scope for which a function prologue allocates a context) or declaring
    /// temporaries.
    pub unsafe fn get_closure_scope_mut(&self) -> Ptr<DeclarationScope> {
        let mut scope = self.p();
        while !scope.is_closure_scope() {
            scope = scope.outer_scope();
        }
        scope.as_declaration_scope_mut()
    }

    /// This method should only be invoked on scopes created during parsing (i.e.,
    /// not deserialized from a context). Also, since needs_context() is only
    /// returning a valid result after variables are resolved, needs_scope_info()
    /// should also be invoked after resolution.
    pub unsafe fn needs_scope_info(&self) -> bool {
        // DCHECK(!already_resolved);
        rt::dcheck!(self.get_closure_scope().should_eager_compile());
        // The debugger expects all functions to have scope infos.
        // TODO(yangguo): Remove this requirement.
        if self.is_function_scope() {
            return true;
        }
        self.needs_context()
    }

    pub unsafe fn should_ban_arguments(&self) -> bool {
        self.get_receiver_scope().should_ban_arguments() && !self.get_closure_scope_mut().from_scope_info()
    }

    /// Find the first (non-arrow) function or script scope.  This is where
    /// 'this' is bound, and what determines the function kind.
    pub unsafe fn get_receiver_scope(&self) -> Ptr<DeclarationScope> {
        let mut scope = self.p();
        while !scope.is_declaration_scope()
            || (!scope.is_script_scope() && !scope.as_declaration_scope_mut().has_this_declaration())
        {
            scope = scope.outer_scope();
        }
        scope.as_declaration_scope_mut()
    }

    /// Find the first constructor scope. Its outer scope is where the instance
    /// members that should be initialized right after super() is called
    /// are declared.
    pub unsafe fn get_constructor_scope(&self) -> Ptr<DeclarationScope> {
        let mut scope = self.p();
        while !scope.is_null() && !scope.is_constructor_scope() {
            scope = scope.outer_scope();
        }
        if scope.is_null() {
            return Ptr::null();
        }
        rt::dcheck!(scope.is_constructor_scope());
        scope.as_declaration_scope_mut()
    }

    /// Find the first class scope or object literal block scope. This is where
    /// 'super' is bound.
    pub unsafe fn get_home_object_scope(&self) -> Ptr<Self> {
        let scope = self.get_receiver_scope().cast::<Self>();
        rt::dcheck!(scope.is_function_scope());
        let kind = scope.as_declaration_scope_mut().function_kind();
        // "super" in arrow functions binds outside the arrow function. Arrow
        // functions are also never receiver scopes since they close over the
        // receiver.
        rt::dcheck!(!is_arrow_function(kind));
        // If we find a function which doesn't bind "super" (is not a method etc.), we
        // know "super" here doesn't bind anywhere and we can return nullptr.
        if !binds_super(kind) {
            return Ptr::null();
        }
        // Functions that bind "super" can only syntactically occur nested inside home
        // object scopes (i.e. class scopes and object literal scopes), so directly
        // return the outer scope.
        let outer_scope = scope.outer_scope();
        check!(outer_scope.is_home_object_scope(), c"outer_scope->is_home_object_scope()");
        outer_scope
    }

    pub unsafe fn get_script_scope(&self) -> Ptr<DeclarationScope> {
        let mut scope = self.p();
        while !scope.is_script_scope() {
            scope = scope.outer_scope();
        }
        scope.as_declaration_scope_mut()
    }

    /// Find the innermost outer scope that needs a context.
    pub unsafe fn get_outer_scope_with_context(&self) -> Ptr<Self> {
        let mut scope = self.outer_scope;
        while !scope.is_null() && !scope.needs_context() {
            scope = scope.outer_scope();
        }
        scope
    }
}

pub unsafe fn was_lazily_parsed(scope: Ptr<Scope>) -> bool {
    scope.is_declaration_scope() && scope.as_declaration_scope_mut().was_lazily_parsed()
}

impl Scope {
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
    pub unsafe fn for_each(&self, callback: impl Fn(Ptr<Self>) -> ScopeIteration + Copy) {
        let mut scope = self.p();
        loop {
            let iteration: ScopeIteration = callback(scope);
            // Try to descend into inner scopes first.
            if matches!(iteration, ScopeIteration::Descend) && !scope.inner_scope.is_null() {
                scope = scope.inner_scope;
            } else {
                // Find the next outer scope with a sibling.
                while scope.sibling.is_null() {
                    if scope == self.p() {
                        return;
                    }
                    scope = scope.outer_scope;
                }
                if scope == self.p() {
                    return;
                }
                scope = scope.sibling;
            }
        }
    }

    /// Finds free variables of this scope, and calls {free_variable} for each
    /// reference to one. This mutates the unresolved variables list along the way,
    /// so full resolution cannot be done afterwards.
    pub unsafe fn analyze_partially(
        &self,
        max_outer_scope: Ptr<DeclarationScope>,
        free_variable: impl Fn(Ptr<VariableProxy>) + Copy,
    ) {
        self.for_each(move |scope: Ptr<Self>| -> ScopeIteration {
            // Functions inside arrowheads may have already been lazily parsed. Their
            // unresolved variables were already resolved against their own scope, so
            // continue resolving them from their outer scope.
            let was_lazily_parsed = self::was_lazily_parsed(scope);
            // DCHECK_IMPLIES(was_lazily_parsed, max_outer_scope->is_arrow_scope());
            let lookup_scope: Ptr<Self> = if was_lazily_parsed { scope.outer_scope() } else { scope };
            let mut proxy = scope.unresolved_list.first();
            while !proxy.is_null() {
                'next: {
                    if proxy.is_removed_from_unresolved() {
                        break 'next;
                    }
                    // DCHECK(!proxy->is_resolved());
                    let mut access_position = proxy.position();
                    let var = Self::lookup_parsed_scope(
                        proxy,
                        lookup_scope,
                        max_outer_scope.outer_scope(),
                        access_position.p(),
                        Ptr::null(),
                        proxy.is_from_inner_function(),
                    );
                    if var.is_null() {
                        free_variable(proxy);
                    } else {
                        var.set_is_used();
                        if proxy.is_assigned() {
                            var.set_maybe_assigned_2();
                        }
                    }
                }
                proxy = proxy.next_unresolved();
            }
            // Clear unresolved_list as it's in an inconsistent state.
            scope.unresolved_list.clear();
            if was_lazily_parsed { ScopeIteration::Continue } else { ScopeIteration::Descend }
        });
    }

    pub unsafe fn allocate_scope_infos_recursively<IsolateT: Copy>(
        &self,
        isolate: Ptr<IsolateT>,
        outer_scope: MaybeHandle<ScopeInfo>,
        scope_infos_to_reuse: Ptr<UnorderedMapScopeInfoHandle>,
    ) where
        ScopeInfo: Create<IsolateT>,
    {
        // DCHECK(scope_info.is_null());
        let mut next_outer_scope = outer_scope;
        let it = scope_infos_to_reuse.find_mut_2(Ptr::to(&mut self.unique_id_in_script()));
        if !eq(it, scope_infos_to_reuse.end_mut()) {
            self.m().scope_info = it.second;
            // DCHECK(!scope_info.is_null());
            check_eq!(self.scope_info.scope_type(), self.scope_type, c"scope_info_->scope_type() == scope_type_");
            check_eq!(
                self.scope_info.has_context(),
                self.needs_context(),
                c"scope_info_->HasContext() == NeedsContext()"
            );
            check_eq!(
                self.scope_info.context_length(),
                self.num_heap_slots,
                c"scope_info_->ContextLength() == num_heap_slots_"
            );
            if self.is_function_scope() {
                let function_scope = self.as_declaration_scope_mut();
                check_eq!(
                    self.scope_info.has_simple_parameters(),
                    function_scope.has_simple_parameters(),
                    c"scope_info_->HasSimpleParameters() == function_scope->has_simple_parameters()"
                );
                check_eq!(
                    self.scope_info.parameter_count(),
                    function_scope.num_parameters(),
                    c"scope_info_->ParameterCount() == function_scope->num_parameters()"
                );
            }
        } else if self.needs_scope_info() {
            self.m().scope_info = <ScopeInfo as Create<IsolateT>>::create(
                isolate,
                self.zone(),
                self.p(),
                MaybeDirectHandle::from_maybe_handle(outer_scope),
            );
        }
        // The ScopeInfo chain mirrors the context chain, so we only link to the
        // next outer scope that needs a context.
        if self.needs_context() {
            next_outer_scope = MaybeHandle::<ScopeInfo>::from_handle(self.scope_info);
        }
        // Allocate ScopeInfos for inner scopes.
        let mut scope = self.inner_scope;
        while !scope.is_null() {
            if !self.needs_context() {
                scope.set_is_hoisted_in_context(self.is_hoisted_in_context());
            }
            if !scope.is_function_scope() || scope.as_declaration_scope_mut().should_eager_compile() {
                scope.allocate_scope_infos_recursively(isolate, next_outer_scope, scope_infos_to_reuse);
            } else {
                let scope_it = scope_infos_to_reuse.find_mut_2(Ptr::to(&mut scope.unique_id_in_script()));
                if !eq(scope_it, scope_infos_to_reuse.end_mut()) {
                    scope.m().scope_info = scope_it.second;
                }
            }
            scope = scope.sibling;
        }
    }

    pub unsafe fn is_constructor_scope(&self) -> bool {
        self.is_declaration_scope() && is_class_constructor(self.as_declaration_scope().function_kind())
    }

    /// Check is this scope is an outer scope of the given scope.
    pub unsafe fn is_outer_scope_of(&self, other: Ptr<Self>) -> bool {
        let mut scope = other;
        while !scope.is_null() {
            if scope == self.p() {
                return true;
            }
            scope = scope.outer_scope();
        }
        false
    }

    /// Returns true if this scope is an outer scope of the given scope, up to
    /// and including the closure scope of the given scope.
    pub unsafe fn is_outer_scope_up_to_closure_scope_of(&self, scope: Ptr<Self>) -> bool {
        let mut s = scope;
        loop {
            if s == self.p() {
                return true;
            }
            if s.is_declaration_scope() && s.as_declaration_scope_mut().is_closure_scope() {
                return false;
            }
            s = s.outer_scope();
        }
    }
}

impl FreeVariables {
    /// Moves all of them to the unresolved list of {scope}. While the parser may
    /// be in the head of an arrow function, the end of that list may still move to
    /// another scope. So names from before don't count then.
    pub unsafe fn move_to_scope(&self, scope: Ptr<Scope>, factory: Ptr<AstNodeFactory>, maybe_in_arrowhead: bool) {
        if scope != self.scope || maybe_in_arrowhead {
            self.m().round = self.round.wrapping_add(1);
        }
        self.m().scope = if maybe_in_arrowhead { Ptr::null() } else { scope };
        for reference in rt::each(self.references.begin_mut().__i, self.references.end_mut().__i) {
            if !self.is_new(*reference) {
                continue;
            }
            let proxy = factory.new_variable_proxy_ast_raw_string(
                reference.name,
                VariableKind::NORMAL_VARIABLE,
                reference.position,
            );
            if reference.is_assigned {
                proxy.set_is_assigned();
            }
            proxy.set_is_from_inner_function();
            scope.add_unresolved(proxy);
        }
        self.references.clear();
    }

    /// Moves all of them to {zone}, for a scope that isn't known yet.
    pub unsafe fn move_to(&self, zone: Ptr<Zone>) -> Vector<FreeVariablesReference> {
        self.m().round = self.round.wrapping_add(1);
        self.m().scope = Ptr::null();
        let mut count: usize = 0;
        for reference in rt::each(self.references.begin_mut().__i, self.references.end_mut().__i) {
            if self.is_new(*reference) {
                *self.references.index_mut(count).m() = *reference;
                count = count.wrapping_add(1);
            }
        }
        self.references.resize(count);
        let result = zone.clone_vector::<FreeVariablesReference>(vector_of(self.references.p())).to_vector();
        self.references.clear();
        result
    }
}

impl DeclarationScope {
    pub unsafe fn reset_after_preparsing(&self, ast_value_factory: Ptr<AstValueFactory>, aborted: bool) {
        rt::dcheck!(Scope::is_function_scope(self));
        // Reset all non-trivial members.
        self.params.drop_and_clear();
        self.m().num_parameters = 0;
        self.decls.clear();
        self.locals.clear();
        self.m().inner_scope = Ptr::null();
        self.unresolved_list.clear();
        self.sloppy_block_functions.clear();
        self.m().rare_data = Ptr::null();
        self.set_has_rest(false);
        self.set_has_using_declaration(false);
        self.set_has_await_using_declaration(false);
        self.m().function = Ptr::null();
        rt::dcheck!(Scope::zone(self) != ast_value_factory.single_parse_zone());
        // Make sure this scope and zone aren't used for allocation anymore.
        // Get the zone, while variables is still valid
        let zone = self.zone();
        self.variables.invalidate();
        zone.reset();
        if aborted {
            // Prepare scope for use in the outer zone.
            {
                let mut t = rt::room!(VariableMap);
                self.variables.assign_move({
                    t.construct(ast_value_factory.single_parse_zone());
                    t.p()
                });
            }
            if !is_arrow_function(self.function_kind) {
                self.set_has_simple_parameters(true);
                self.declare_default_function_variables(ast_value_factory);
            }
        }
        self.set_was_lazily_parsed(!aborted);
    }
}

impl Scope {
    pub unsafe fn is_skippable_function_scope(&self) -> bool {
        // Lazy function scopes are skippable. Lazy functions are exactly those Scopes
        // which have their own PreparseDataBuilder object. This logic ensures that
        // the scope allocation data is consistent with the skippable function data
        // (both agree on where the lazy function boundaries are).
        self.is_function_scope() && !self.as_declaration_scope_mut().preparse_data_builder().is_null()
    }

    /// Walk the scope chain to find DeclarationScopes; call
    /// save_preparse_data_for_declaration_scope for each.
    pub unsafe fn save_preparse_data(&self, buffer: Ptr<vector<u8, allocator<u8>>>, zone: Ptr<Zone>) {
        self.for_each(move |scope: Ptr<Self>| -> ScopeIteration {
            // Save preparse data for every skippable scope, unless it was already
            // previously saved (this can happen with functions inside arrowheads).
            if scope.is_skippable_function_scope() && !scope.as_declaration_scope_mut().was_lazily_parsed() {
                scope.as_declaration_scope_mut().save_preparse_data_for_declaration_scope(buffer, zone);
            }
            ScopeIteration::Descend
        });
    }
}

impl DeclarationScope {
    /// Save data describing the context allocation of the variables in this scope
    /// and its subscopes (except scopes at the laziness boundary). The data is
    /// saved in produced_preparse_data.
    pub unsafe fn save_preparse_data_for_declaration_scope(
        &self,
        buffer: Ptr<vector<u8, allocator<u8>>>,
        zone: Ptr<Zone>,
    ) {
        if self.preparse_data_builder.is_null() {
            return;
        }
        self.preparse_data_builder.save_scope_allocation_data(self.p(), buffer, zone);
    }

    /// The same for a function inside of a function that is being preparsed, at the
    /// end of the inner one. Removes it from its outer scope. Nothing in the zone
    /// of the scope is needed afterwards.
    pub unsafe fn analyze_inner_function(
        &self,
        free_variables: Ptr<FreeVariables>,
        preparse_data_buffer: Ptr<vector<u8, allocator<u8>>>,
        preparse_data_zone: Ptr<Zone>,
    ) {
        rt::dcheck!(Scope::is_function_scope(self));
        rt::dcheck!(!self.was_lazily_parsed());
        Scope::analyze_partially(self, self.p(), move |proxy: Ptr<VariableProxy>| {
            (*free_variables).add(proxy);
        });
        self.save_preparse_data(preparse_data_buffer, preparse_data_zone);
        self.outer_scope.remove_inner_scope(self.p().cast());
        self.outer_scope.m().has_removed_inner_function = true;
    }

    /// To be called during parsing. Do just enough scope analysis that we can
    /// discard the Scope contents for lazily compiled functions. In particular,
    /// this records variables which cannot be resolved inside the Scope (we don't
    /// yet know what they will resolve to since the outer Scopes are incomplete)
    /// and recreates them with the correct Zone with ast_node_factory.
    pub unsafe fn analyze_partially(
        &self,
        parser: Ptr<Parser>,
        ast_node_factory: Ptr<AstNodeFactory>,
        maybe_in_arrowhead: bool,
    ) {
        rt::dcheck!(!self.force_eager_compilation());
        let free_variables = parser.free_variables();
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
        let is_top_level_function = self.outer_scope.is_script_scope();
        let has_inner_functions =
            !self.preparse_data_builder.is_null() && self.preparse_data_builder.has_inner_functions();
        if maybe_in_arrowhead || !is_top_level_function || has_inner_functions {
            // Try to resolve unresolved variables for this Scope and migrate those
            // which cannot be resolved inside. It doesn't make sense to try to resolve
            // them in the outer Scopes here, because they are incomplete.
            //
            // Don't copy unresolved references to the script scope, unless it's a
            // reference to a private name or method. In that case keep it so we can
            // fail later.
            let copy_free_variables = !is_top_level_function || maybe_in_arrowhead;
            Scope::analyze_partially(self, self.p(), move |proxy: Ptr<VariableProxy>| {
                if copy_free_variables {
                    (*free_variables).add(proxy);
                }
            });
            // Migrate function to the right Zone.
            if !self.function.is_null() {
                self.m().function = ast_node_factory.copy_variable(self.function);
            }
            self.save_preparse_data(parser.preparse_data_buffer(), ast_node_factory.zone());
        }
        self.reset_after_preparsing(ast_node_factory.ast_value_factory(), false);
        // What inner functions added to the unresolved list of this scope is gone.
        free_variables.forget_scope();
        free_variables.move_to_scope(self.p().cast(), ast_node_factory, false);
    }
}

impl Scope {
    /// Re-writes the {VariableLocation} of top-level 'let' bindings from CONTEXT
    /// to REPL_GLOBAL. Should only be called on REPL scripts.
    pub unsafe fn rewrite_repl_global_variables(&self) {
        if !self.get_script_scope().is_repl_mode_scope() {
            return;
        }
        let mut scope = self.p();
        while !scope.is_null() {
            let mut p = scope.variables.start();
            while !p.is_null() {
                let var = p.value.cast::<Variable>();
                if var.scope().is_repl_mode_scope() {
                    var.rewrite_location_for_repl();
                }
                p = scope.variables.next(p);
            }
            scope = scope.outer_scope;
        }
    }

    /// Create a non-local variable with a given name.
    /// These variables are looked up dynamically at runtime.
    pub unsafe fn non_local(&self, name: Ptr<AstRawString>, mode: VariableMode) -> Ptr<Variable> {
        // Declare a new non-local.
        rt::dcheck!(is_dynamic_variable_mode(mode));
        let mut was_added = false;
        let var = self.variables.declare(
            self.zone(),
            self.p(),
            name,
            mode,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            IsStaticFlag::NotStatic,
            was_added.p(),
        );
        // Allocate it by giving it a dynamic lookup.
        var.allocate_to(VariableLocation::LOOKUP, -1);
        var
    }

    pub unsafe fn force_dynamic_lookup(&self, proxy: Ptr<VariableProxy>) {
        // At the moment this is only used for looking up private names dynamically
        // in debug-evaluate from top-level scope.
        rt::dcheck!(proxy.is_private_name());
        rt::dcheck!(self.is_script_scope() || self.is_module_scope() || self.is_eval_scope());
        let dynamic = self.non_local(proxy.raw_name(), VariableMode::Dynamic);
        proxy.bind_to(dynamic, BindingMode::MarkUse);
    }

    /// Variable resolution.
    /// Lookup a variable reference given by name starting with this scope, and
    /// stopping when reaching the outer_scope_end scope. If the code is executed
    /// because of a call to 'eval', the context parameter should be set to the
    /// calling context of 'eval'.
    pub unsafe fn lookup_deserialized_scope(
        proxy: Ptr<VariableProxy>,
        mut scope: Ptr<Self>,
        outer_scope_end: Ptr<Self>,
        access_position: Ptr<i32>,
        cache_scope: Ptr<Self>,
        mut force_context_allocation: bool,
    ) -> Ptr<Variable> {
        // If we have already passed the cache scope in earlier recursions, we should
        // first quickly check if the current scope uses the cache scope before
        // continuing.
        if ScopeLookupMode::DeserializedScope == ScopeLookupMode::DeserializedScope {
            let var = cache_scope.variables.lookup(proxy.raw_name());
            if !var.is_null() {
                return var;
            }
        }
        loop {
            // Try to find the variable in this scope.
            let var = scope.lookup_in_scope_info(proxy.raw_name(), cache_scope);
            // We found a variable and we are done. (Even if there is an 'eval' in this
            // scope which introduces the same variable again, the resulting variable
            // remains the same.)
            if !var.is_null() {
                return var;
            }
            if scope.outer_scope == outer_scope_end {
                break;
            }
            if scope.is_hoisted_in_context() {
                *access_position.m() = scope.outer_scope().start_position();
            } else if scope.is_eval_scope() {
                *access_position.m() = scope.as_declaration_scope_mut().eval_position();
            }
            if scope.is_dynamic_scope() {
                // DCHECK(!scope->is_script_scope());
                if scope.is_declaration_scope() && scope.as_declaration_scope_mut().sloppy_eval_can_extend_vars() {
                    return Self::lookup_sloppy_eval(
                        proxy,
                        scope,
                        outer_scope_end,
                        access_position,
                        cache_scope,
                        force_context_allocation,
                    );
                }
                if scope.is_with_scope() {
                    return Self::lookup_with(
                        proxy,
                        scope,
                        outer_scope_end,
                        access_position,
                        cache_scope,
                        force_context_allocation,
                    );
                }
                check_eq!(
                    ScopeLookupMode::DeserializedScope,
                    ScopeLookupMode::DeserializedScope,
                    c"mode == kDeserializedScope"
                );
                check!(scope.is_debug_evaluate_scope(), c"scope->is_debug_evaluate_scope()");
                return cache_scope.non_local(proxy.raw_name(), VariableMode::Dynamic);
            }
            force_context_allocation |= scope.is_function_scope();
            scope = scope.outer_scope;
            // TODO(verwaest): Separate through analyze_partially.
            if ScopeLookupMode::DeserializedScope == ScopeLookupMode::ParsedScope && !scope.scope_info.base.is_null() {
                // DCHECK_NULL(cache_scope);
                return Self::lookup_deserialized_scope(proxy, scope, outer_scope_end, access_position, scope, false);
            }
        }
        // We may just be trying to find all free variables. In that case, don't
        // declare them in the outer scope.
        // TODO(marja): Separate Lookup for preparsed scopes better.
        if ScopeLookupMode::DeserializedScope == ScopeLookupMode::ParsedScope && !scope.is_script_scope() {
            return Ptr::null();
        }
        // No binding has been found. Declare a variable on the global object.
        scope.as_declaration_scope_mut().declare_dynamic_global(
            proxy.raw_name(),
            VariableKind::NORMAL_VARIABLE,
            if ScopeLookupMode::DeserializedScope == ScopeLookupMode::DeserializedScope { cache_scope } else { scope },
        )
    }

    pub unsafe fn lookup_parsed_scope(
        proxy: Ptr<VariableProxy>,
        mut scope: Ptr<Self>,
        outer_scope_end: Ptr<Self>,
        access_position: Ptr<i32>,
        cache_scope: Ptr<Self>,
        mut force_context_allocation: bool,
    ) -> Ptr<Variable> {
        // If we have already passed the cache scope in earlier recursions, we should
        // first quickly check if the current scope uses the cache scope before
        // continuing.
        if ScopeLookupMode::ParsedScope == ScopeLookupMode::DeserializedScope {
            let var = cache_scope.variables.lookup(proxy.raw_name());
            if !var.is_null() {
                return var;
            }
        }
        loop {
            // Try to find the variable in this scope.
            let var = scope.lookup_local(proxy.raw_name());
            // We found a variable and we are done. (Even if there is an 'eval' in this
            // scope which introduces the same variable again, the resulting variable
            // remains the same.)
            if !var.is_null() {
                if force_context_allocation && !var.is_dynamic() {
                    var.force_context_allocation();
                }
                return var;
            }
            if scope.outer_scope == outer_scope_end {
                break;
            }
            if scope.is_hoisted_in_context() {
                *access_position.m() = scope.outer_scope().start_position();
            } else if scope.is_eval_scope() {
                *access_position.m() = scope.as_declaration_scope_mut().eval_position();
            }
            if scope.is_dynamic_scope() {
                // DCHECK(!scope->is_script_scope());
                if scope.is_declaration_scope() && scope.as_declaration_scope_mut().sloppy_eval_can_extend_vars() {
                    return Self::lookup_sloppy_eval(
                        proxy,
                        scope,
                        outer_scope_end,
                        access_position,
                        cache_scope,
                        force_context_allocation,
                    );
                }
                if scope.is_with_scope() {
                    return Self::lookup_with(
                        proxy,
                        scope,
                        outer_scope_end,
                        access_position,
                        cache_scope,
                        force_context_allocation,
                    );
                }
                check_eq!(
                    ScopeLookupMode::ParsedScope,
                    ScopeLookupMode::DeserializedScope,
                    c"mode == kDeserializedScope"
                );
                check!(scope.is_debug_evaluate_scope(), c"scope->is_debug_evaluate_scope()");
                return cache_scope.non_local(proxy.raw_name(), VariableMode::Dynamic);
            }
            force_context_allocation |= scope.is_function_scope();
            scope = scope.outer_scope;
            // TODO(verwaest): Separate through analyze_partially.
            if ScopeLookupMode::ParsedScope == ScopeLookupMode::ParsedScope && !scope.scope_info.base.is_null() {
                // DCHECK_NULL(cache_scope);
                return Self::lookup_deserialized_scope(proxy, scope, outer_scope_end, access_position, scope, false);
            }
        }
        // We may just be trying to find all free variables. In that case, don't
        // declare them in the outer scope.
        // TODO(marja): Separate Lookup for preparsed scopes better.
        if ScopeLookupMode::ParsedScope == ScopeLookupMode::ParsedScope && !scope.is_script_scope() {
            return Ptr::null();
        }
        // No binding has been found. Declare a variable on the global object.
        scope.as_declaration_scope_mut().declare_dynamic_global(
            proxy.raw_name(),
            VariableKind::NORMAL_VARIABLE,
            if ScopeLookupMode::ParsedScope == ScopeLookupMode::DeserializedScope { cache_scope } else { scope },
        )
    }

    pub unsafe fn lookup_with(
        proxy: Ptr<VariableProxy>,
        scope: Ptr<Self>,
        outer_scope_end: Ptr<Self>,
        access_position: Ptr<i32>,
        cache_scope: Ptr<Self>,
        force_context_allocation: bool,
    ) -> Ptr<Variable> {
        rt::dcheck!(scope.is_with_scope());
        let var: Ptr<Variable> = if scope.outer_scope.scope_info.base.is_null() {
            Self::lookup_parsed_scope(
                proxy,
                scope.outer_scope,
                outer_scope_end,
                access_position,
                Ptr::null(),
                force_context_allocation,
            )
        } else {
            Self::lookup_deserialized_scope(
                proxy,
                scope.outer_scope,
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
        if !var.is_dynamic() && var.is_unallocated() {
            // DCHECK(!scope->already_resolved);
            var.set_is_used();
            var.force_context_allocation();
            if proxy.is_assigned() {
                var.set_maybe_assigned_2();
            }
        }
        if !cache_scope.is_null() {
            cache_scope.variables.remove(var);
        }
        let target: Ptr<Self> = if cache_scope.is_null() { scope } else { cache_scope };
        let dynamic = target.non_local(proxy.raw_name(), VariableMode::Dynamic);
        dynamic.set_local_if_not_shadowed(var);
        dynamic
    }

    pub unsafe fn lookup_sloppy_eval(
        proxy: Ptr<VariableProxy>,
        scope: Ptr<Self>,
        outer_scope_end: Ptr<Self>,
        access_position: Ptr<i32>,
        cache_scope: Ptr<Self>,
        force_context_allocation: bool,
    ) -> Ptr<Variable> {
        rt::dcheck!(scope.is_declaration_scope() && scope.as_declaration_scope_mut().sloppy_eval_can_extend_vars());
        // If we're compiling eval, it's possible that the outer scope is the first
        // ScopeInfo-backed scope. We use the next declaration scope as the cache for
        // this case, to avoid complexity around sloppy block function hoisting and
        // conflict detection through catch scopes in the eval.
        let entry_cache: Ptr<Self> = if cache_scope.is_null() { scope.outer_scope() } else { cache_scope };
        let mut var: Ptr<Variable> = if scope.outer_scope.scope_info.base.is_null() {
            Self::lookup_parsed_scope(
                proxy,
                scope.outer_scope,
                outer_scope_end,
                access_position,
                Ptr::null(),
                force_context_allocation,
            )
        } else {
            Self::lookup_deserialized_scope(
                proxy,
                scope.outer_scope,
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
        if var.is_global_object_property() {
            let target: Ptr<Self> = if cache_scope.is_null() { scope } else { cache_scope };
            var = target.non_local(proxy.raw_name(), VariableMode::DynamicGlobal);
        }
        if var.is_dynamic() {
            return var;
        }
        let invalidated = var;
        if !cache_scope.is_null() {
            cache_scope.variables.remove(invalidated);
        }
        let target: Ptr<Self> = if cache_scope.is_null() { scope } else { cache_scope };
        if invalidated.is_repl_global() {
            // Top-level lexical variables in REPL mode can be redeclared across
            // scripts and are looked up globally via the ScriptContextTable rather
            // than at a fixed context slot index, so treat them as DynamicGlobal.
            return target.non_local(proxy.raw_name(), VariableMode::DynamicGlobal);
        }
        var = target.non_local(proxy.raw_name(), VariableMode::DynamicLocal);
        var.set_local_if_not_shadowed(invalidated);
        var
    }

    pub unsafe fn resolve_variable(&self, proxy: Ptr<VariableProxy>) {
        rt::dcheck!(!proxy.is_resolved());
        let mut access_position = proxy.position();
        let var: Ptr<Variable> = if proxy.is_home_object() {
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
            let scope = self.get_home_object_scope();
            rt::dcheck!(!scope.is_null());
            if scope.scope_info.base.is_null() {
                Self::lookup_parsed_scope(proxy, scope, Ptr::null(), access_position.p(), Ptr::null(), false)
            } else {
                Self::lookup_deserialized_scope(proxy, scope, Ptr::null(), access_position.p(), scope, false)
            }
        } else {
            Self::lookup_parsed_scope(proxy, self.p(), Ptr::null(), access_position.p(), Ptr::null(), false)
        };
        rt::dcheck!(!var.is_null());
        self.resolve_to(proxy, var, access_position);
    }
}

pub unsafe fn set_needs_hole_check(var: Ptr<Variable>, proxy: Ptr<VariableProxy>, flag: ForceHoleInitializationFlag) {
    proxy.set_needs_hole_check();
    if var.scope().from_scope_info() {
        var.set_hole_check_state(HoleCheckState::Force);
    }
    var.force_hole_initialization(flag);
}

pub unsafe fn update_needs_hole_check(
    var: Ptr<Variable>,
    proxy: Ptr<VariableProxy>,
    scope: Ptr<Scope>,
    access_position: i32,
) -> bool {
    match var.hole_check_state() {
        HoleCheckState::Skip => {
            // DCHECK_NE(var->scope(), scope);
            if !matches!(var.mode(), VariableMode::DynamicLocal) {}
            return false;
        }
        HoleCheckState::Force => {
            let mut target = var;
            if matches!(var.mode(), VariableMode::DynamicLocal) {
                target = var.local_if_not_shadowed();
                rt::dcheck!(!target.scope().is_outer_scope_up_to_closure_scope_of(scope));
                // DCHECK_NE(var->scope(), scope);
            }
            set_needs_hole_check(target, proxy, ForceHoleInitializationFlag::HasHoleCheckUseInDifferentClosureScope);
            return true;
        }
        HoleCheckState::Uncached => {}
    }
    if matches!(var.mode(), VariableMode::DynamicLocal) {
        // Dynamically introduced variables never need a hole check (since they're
        // VariableMode::Var bindings, either from var or function declarations),
        // but the variable they shadow might need a hole check, which we want to do
        // if we decide that no shadowing variable was dynamically introduced.
        rt::dcheck!(matches!(var.initialization_flag(), InitializationFlag::CreatedInitialized));
        let mut target = var.local_if_not_shadowed();
        if target.scope().is_outer_scope_up_to_closure_scope_of(var.scope()) {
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
            var.set_hole_check_state(HoleCheckState::Force);
        } else {
            var.set_hole_check_state(HoleCheckState::Skip);
        }
        return needs_check;
    }
    if matches!(var.mode(), VariableMode::Dynamic) {
        if var.has_local_if_not_shadowed() {
            let needs_check = update_needs_hole_check(var.local_if_not_shadowed(), proxy, scope, access_position);
            if needs_check {
                // Dynamic variables are fully handled in the runtime so don't need a
                // hole check.
                proxy.clear_needs_hole_check(var);
            }
        }
        return false;
    }
    if matches!(var.initialization_flag(), InitializationFlag::CreatedInitialized) {
        return false;
    }
    // It's impossible to eliminate module import hole checks here, because it's
    // unknown at compilation time whether the binding referred to in the
    // exporting module itself requires hole checks.
    if matches!(var.location(), VariableLocation::MODULE) && !var.is_export() {
        set_needs_hole_check(var, proxy, ForceHoleInitializationFlag::HasHoleCheckUseInUnknownScope);
        return true;
    }
    // We should always have valid source positions.
    rt::dcheck!(var.initializer_position() != NO_SOURCE_POSITION);
    rt::dcheck!(access_position != NO_SOURCE_POSITION);
    let same_closure_scope = var.scope().is_outer_scope_up_to_closure_scope_of(scope);
    if var.initializer_position() >= access_position {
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
        let start_pos = var.scope().start_position();
        rt::dcheck!(start_pos != NO_SOURCE_POSITION);
        if var.initializer_position().wrapping_sub(start_pos) >= ScopeInfo::MAX_VARIABLE_POSITION_DISTANCE {
            set_needs_hole_check(var, proxy, ForceHoleInitializationFlag::HasHoleCheckUseInDifferentClosureScope);
            return true;
        }
    }
    if var.scope().from_scope_info() {
        var.set_hole_check_state(HoleCheckState::Skip);
    }
    false
}

impl Scope {
    pub unsafe fn resolve_to(&self, proxy: Ptr<VariableProxy>, var: Ptr<Variable>, access_position: i32) {
        rt::dcheck!(!var.is_null());
        update_needs_hole_check(var, proxy, self.p(), access_position);
        proxy.bind_to(var, BindingMode::MarkUse);
    }

    pub unsafe fn resolve_preparsed_variable(proxy: Ptr<VariableProxy>, scope: Ptr<Self>, end: Ptr<Self>) {
        // Resolve the variable in all parsed scopes to force context allocation.
        let mut s = scope.outer_scope;
        while s != end {
            let var = s.lookup_local(proxy.raw_name());
            if !var.is_null() {
                var.set_is_used();
                if !var.is_dynamic() {
                    var.force_context_allocation();
                    if proxy.is_assigned() {
                        var.set_maybe_assigned_2();
                    }
                    return;
                }
            }
            s = s.outer_scope;
        }
    }

    pub unsafe fn resolve_variables_recursively(&self, mut end: Ptr<Self>) -> bool {
        // Lazy parsed declaration scopes are already partially analyzed. If there are
        // unresolved references remaining, they just need to be resolved in outer
        // scopes.
        if was_lazily_parsed(self.p()) {
            // DCHECK_EQ(variables.occupancy(), 0);
            // Resolve in all parsed scopes except for the script scope.
            if !end.is_script_scope() {
                end = end.outer_scope();
            }
            let begin = self.unresolved_list.begin_mut_variable_proxy();
            let end_2 = self.unresolved_list.end_mut();
            while !begin.eq(end_2) {
                let proxy = *begin.deref();
                Self::resolve_preparsed_variable(proxy, self.p(), end);
                begin.inc();
            }
        } else {
            // Resolve unresolved variables for this scope.
            let begin = self.unresolved_list.begin_mut_variable_proxy();
            let end_2 = self.unresolved_list.end_mut();
            while !begin.eq(end_2) {
                let proxy = *begin.deref();
                self.resolve_variable(proxy);
                begin.inc();
            }
            // Resolve unresolved variables for inner scopes.
            let mut scope = self.inner_scope;
            while !scope.is_null() {
                if !scope.resolve_variables_recursively(end) {
                    return false;
                }
                scope = scope.sibling;
            }
        }
        true
    }

    /// Mark a variable as used and maybe-assigned if it might be dynamically
    /// accessed by name (e.g. via eval(), in a catch scope, or script scope).
    pub unsafe fn mark_maybe_assigned_if_eval(&self, var: Ptr<Variable>) {
        // Give var a read/write use if there is a chance it might be accessed
        // via an eval() call.  This is only possible if the variable has a
        // visible name.
        if !var.raw_name().is_empty() && self.inner_scope_calls_eval() {
            var.set_is_used();
            if !var.is_this() {
                var.set_maybe_assigned_2();
            }
        }
    }

    /// Predicates.
    pub unsafe fn must_allocate(&self, var: Ptr<Variable>) -> bool {
        rt::dcheck!(!matches!(var.location(), VariableLocation::MODULE));
        check!(
            !var.has_forced_context_allocation() || var.is_used(),
            c"!var->has_forced_context_allocation() || var->is_used()"
        );
        // Global variables do not need to be allocated.
        !var.is_global_object_property() && var.is_used()
    }

    pub unsafe fn must_allocate_in_context(&self, var: Ptr<Variable>) -> bool {
        // If var is accessed from an inner scope, or if there is a possibility
        // that it might be accessed from the current or an inner scope (through
        // an eval() call or a runtime with lookup), it must be allocated in the
        // context.
        //
        // Temporary variables are always stack-allocated.  Catch-bound variables are
        // always context-allocated.
        let mode = var.mode();
        if matches!(mode, VariableMode::Temporary) {
            return false;
        }
        if self.is_catch_scope() {
            return true;
        }
        if self.is_script_scope() || self.is_eval_scope() {
            if is_lexical_variable_mode(mode) {
                return true;
            }
        }
        var.has_forced_context_allocation() || self.inner_scope_calls_eval()
    }

    /// Variable allocation.
    pub unsafe fn allocate_stack_slot(&self, var: Ptr<Variable>) {
        if self.is_block_scope() {
            self.outer_scope().get_declaration_scope().allocate_stack_slot(var);
        } else {
            var.allocate_to(VariableLocation::LOCAL, {
                let v = self.num_stack_slots;
                self.m().num_stack_slots = v.wrapping_add(1);
                v
            });
        }
    }

    #[inline(always)]
    pub unsafe fn allocate_heap_slot(&self, var: Ptr<Variable>) {
        var.allocate_to(
            VariableLocation::CONTEXT,
            self.context_header_length().wrapping_add({
                let v = self.num_heap_slots;
                self.m().num_heap_slots = v.wrapping_add(1);
                v
            }),
        );
    }
}

impl DeclarationScope {
    #[inline(always)]
    pub unsafe fn allocate_parameter_locals(&self) {
        rt::dcheck!(Scope::is_function_scope(self));
        let mut has_mapped_arguments = false;
        if !self.arguments.is_null() {
            rt::dcheck!(!self.is_arrow_scope());
            self.mark_maybe_assigned_if_eval(self.arguments);
            if self.must_allocate(self.arguments) && !self.has_arguments_parameter() {
                // 'arguments' is used and does not refer to a function
                // parameter of the same name. If the arguments object
                // aliases formal parameters, we conservatively allocate
                // them specially in the loop below.
                has_mapped_arguments = matches!(self.get_arguments_type(), CreateArgumentsType::MappedArguments);
            } else {
                // 'arguments' is unused. Tell the code generator that it does not need to
                // allocate the arguments object by nulling out arguments.
                self.m().arguments = Ptr::null();
            }
        }
        // The same parameter may occur multiple times in the parameters list.
        // If it does, and if it is not copied into the context object, it must
        // receive the highest parameter index for that parameter; thus iteration
        // order is relevant!
        let mut i = self.num_parameters().wrapping_sub(1);
        while i >= 0 {
            let var = *self.params.index(i);
            rt::dcheck!(!var.is_null());
            rt::dcheck!(!self.has_rest() || var != self.rest_parameter());
            rt::dcheck!(self.p().cast() == var.scope());
            // Parameter is reachable through arguments.
            if !self.arguments.is_null() {
                var.set_is_used();
                if has_mapped_arguments {
                    var.set_maybe_assigned_2();
                    var.force_context_allocation();
                }
            }
            self.allocate_parameter(var, i);
            i -= 1;
        }
        // If we have mapped arguments, do not use context cells.
        if has_mapped_arguments {
            self.set_has_context_cells(false);
        }
    }

    #[inline(always)]
    pub unsafe fn allocate_parameter(&self, var: Ptr<Variable>, index: i32) {
        self.mark_maybe_assigned_if_eval(var);
        if self.has_forced_context_allocation_for_parameters() || self.must_allocate_in_context(var) {
            rt::dcheck!(var.is_unallocated() || var.is_context_slot());
            if var.is_unallocated() {
                self.allocate_heap_slot(var);
            }
        } else if var.is_unallocated() {
            var.allocate_to(VariableLocation::PARAMETER, index);
        }
    }

    #[inline(always)]
    pub unsafe fn allocate_receiver(&self) {
        if !self.has_this_declaration() {
            return;
        }
        rt::dcheck!(!self.receiver().is_null());
        rt::dcheck!(self.receiver().scope() == self.p().cast());
        self.allocate_parameter(self.receiver(), -1);
    }
}

impl Scope {
    pub unsafe fn allocate_non_parameter_local(&self, var: Ptr<Variable>) {
        rt::dcheck!(var.scope() == self.p());
        if !var.is_unallocated() {
            return;
        }
        self.mark_maybe_assigned_if_eval(var);
        if self.must_allocate(var) {
            if self.must_allocate_in_context(var) {
                self.allocate_heap_slot(var);
                rt::dcheck!(!self.is_catch_scope() || var.index() == ContextField::THROWN_OBJECT_INDEX as i32);
            } else {
                self.allocate_stack_slot(var);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn allocate_non_parameter_locals_and_declared_globals(&self) {
        if self.is_declaration_scope() && self.as_declaration_scope_mut().is_arrow_scope() {
            // In arrow functions, allocate non-temporaries first and then all the
            // temporaries to make the local variable ordering stable when reparsing to
            // collect source positions.
            let begin = self.locals.begin_mut();
            let end = self.locals.end_mut();
            while !begin.eq(end) {
                let local = *begin.deref();
                if !matches!(local.mode(), VariableMode::Temporary) {
                    self.allocate_non_parameter_local(local);
                }
                begin.inc();
            }
            let begin_2 = self.locals.begin_mut();
            let end_2 = self.locals.end_mut();
            while !begin_2.eq(end_2) {
                let local = *begin_2.deref();
                if matches!(local.mode(), VariableMode::Temporary) {
                    self.allocate_non_parameter_local(local);
                }
                begin_2.inc();
            }
        } else {
            let begin = self.locals.begin_mut();
            let end = self.locals.end_mut();
            while !begin.eq(end) {
                let local = *begin.deref();
                self.allocate_non_parameter_local(local);
                begin.inc();
            }
        }
        if self.is_declaration_scope() {
            self.as_declaration_scope_mut().allocate_locals();
        }
    }
}

impl DeclarationScope {
    #[inline(always)]
    pub unsafe fn allocate_locals(&self) {
        // For now, function must be allocated at the very end.  If it gets
        // allocated in the context, it must be the last slot in the context,
        // because of the current ScopeInfo implementation (see
        // ScopeInfo::ScopeInfo(FunctionScope* scope) constructor).
        if !self.function.is_null() {
            self.mark_maybe_assigned_if_eval(self.function);
            if self.must_allocate(self.function) {
                self.allocate_non_parameter_local(self.function);
            } else {
                self.m().function = Ptr::null();
            }
        }
        rt::dcheck!(
            !self.has_rest()
                || !Scope::must_allocate(self, self.rest_parameter())
                || !self.rest_parameter().is_unallocated()
        );
        if !self.new_target.is_null() {
            self.mark_maybe_assigned_if_eval(self.new_target);
            if !self.must_allocate(self.new_target) {
                self.m().new_target = Ptr::null();
            }
        }
        self.nullify_rare_variable_if(RareVariable::ThisFunction, move |var: Ptr<Variable>| -> bool {
            self.mark_maybe_assigned_if_eval(var);
            !self.must_allocate(var)
        });
    }
}

impl ModuleScope {
    /// Set MODULE as VariableLocation for all variables that will live in a
    /// module's export table.
    pub unsafe fn allocate_module_variables(&self) {
        let range = self.module().regular_imports();
        let begin = range.begin();
        let end = range.end();
        while ne_tree_const_iterator(begin, end) {
            let it = begin.deref();
            let var = self.lookup_local(it.first);
            var.allocate_to(VariableLocation::MODULE, it.second.cell_index);
            rt::dcheck!(!var.is_export());
            begin.inc();
        }
        let range_2 = self.module().regular_exports();
        let begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while ne_tree_const_iterator(begin_2, end_2) {
            let it = begin_2.deref();
            let var = self.lookup_local(it.first);
            var.allocate_to(VariableLocation::MODULE, it.second.cell_index);
            rt::dcheck!(var.is_export());
            begin_2.inc();
        }
    }
}

impl Scope {
    /// An ID that uniquely identifies this scope within the script. Inner scopes
    /// have a higher ID than their outer scopes. ScopeInfo created from a scope
    /// has the same ID as the scope.
    /// Needs to be kept in sync with ScopeInfo::unique_id_in_script and
    /// SharedFunctionInfo::unique_id_in_script.
    pub unsafe fn unique_id_in_script(&self) -> i32 {
        // Script scopes start "before" the script to avoid clashing with a scope that
        // starts on character 0.
        if self.is_script_scope()
            || matches!(self.scope_type(), ScopeType::EVAL_SCOPE)
            || matches!(self.scope_type(), ScopeType::MODULE_SCOPE)
        {
            return -2;
        }
        // Wrapped functions start before the function body, but after the script
        // start, to avoid clashing with a scope starting on character 0.
        if self.is_wrapped_function() {
            return -1;
        }
        if self.is_declaration_scope() {
            // Default constructors have the same start position as their parent class
            // scope. Use the next char position to distinguish this scope.
            return self
                .start_position()
                .wrapping_add(is_default_constructor(self.as_declaration_scope().function_kind()) as i32);
        }
        self.start_position()
    }

    pub unsafe fn allocate_variables_recursively(&self) {
        self.for_each(|scope: Ptr<Self>| -> ScopeIteration {
            // DCHECK(!scope->already_resolved);
            if was_lazily_parsed(scope) {
                return ScopeIteration::Continue;
            }
            rt::dcheck!(0 == scope.num_heap_slots);
            // Allocate variables for this scope.
            // Parameters must be allocated first, if any.
            if scope.is_declaration_scope() {
                scope.as_declaration_scope_mut().allocate_receiver();
                if scope.is_function_scope() {
                    scope.as_declaration_scope_mut().allocate_parameter_locals();
                }
            }
            scope.allocate_non_parameter_locals_and_declared_globals();
            // If we need a context, ensure num_heap_slots includes space for the
            // context header.
            if scope.num_heap_slots > 0 || scope.has_context_extension_slot() || scope.force_context_for_language_mode()
            {
                scope.m().num_heap_slots = scope.num_heap_slots.wrapping_add(scope.context_header_length());
            }
            // If the number of context slots are over the function context threshold,
            // do not allocate context cells.
            if scope.is_function_scope()
                && scope.context_local_count() > V8_FLAGS.function_context_cells_max_size.to_value()
            {
                scope.set_has_context_cells(false);
            }
            ScopeIteration::Descend
        });
    }
}

pub trait Create<IsolateT>: Sized {
    unsafe fn create(
        isolate: Ptr<IsolateT>,
        zone: Ptr<Zone>,
        scope: Ptr<Scope>,
        outer_scope: MaybeDirectHandle<ScopeInfo>,
    ) -> Handle_2<ScopeInfo>;
}

impl DeclarationScope {
    /// Recalculate the private name context chain from the existing skip bit in
    /// preparation for allocate_scope_infos. Because the private name scope is
    /// implemented with a skip bit for scopes in heritage position, that bit may
    /// need to be recomputed due scopes that do not need contexts.
    pub unsafe fn recalc_private_name_context_chain(&self) {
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
        rt::dcheck!(self.needs_private_name_context_chain_recalc());
        self.for_each(|scope: Ptr<Scope>| -> ScopeIteration {
            let outer = scope.outer_scope();
            if outer.is_null() {
                return ScopeIteration::Descend;
            }
            if !outer.needs_context() {
                scope.set_private_name_lookup_skips_outer_class(outer.private_name_lookup_skips_outer_class());
            }
            if !scope.is_function_scope() || scope.as_declaration_scope_mut().should_eager_compile() {
                return ScopeIteration::Descend;
            }
            ScopeIteration::Continue
        });
    }

    pub unsafe fn record_needs_private_name_context_chain_recalc(&self) {
        rt::dcheck!(Scope::get_closure_scope_mut(self) == self.p());
        let mut scope = self.p();
        while !scope.is_null() {
            if scope.needs_private_name_context_chain_recalc() {
                return;
            }
            scope.set_needs_private_name_context_chain_recalc(true);
            scope =
                if !scope.outer_scope().is_null() { scope.outer_scope().get_closure_scope_mut() } else { Ptr::null() };
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Allocate ScopeInfos for top scope and any inner scopes that need them.
    /// Does nothing if ScopeInfo is already allocated.
    pub unsafe fn allocate_scope_infos_isolate(
        parse_info: Ptr<ParseInfo>,
        script: DirectHandle<Script>,
        isolate: Ptr<Isolate>,
    ) {
        let scope = parse_info.literal().scope();
        // No one else should have allocated a scope info for this scope yet.
        // DCHECK(scope->scope_info.is_null());
        let mut outer_scope = MaybeHandle::<ScopeInfo>::new();
        if !scope.outer_scope.is_null() {
            let outer = scope.get_outer_scope_with_context();
            if !outer.is_null() {
                // DCHECK((std::is_same_v<Isolate, v8::internal::Isolate>));
                outer_scope = MaybeHandle::<ScopeInfo>::from_handle(outer.scope_info);
                check!(!outer_scope.to_handle_checked().is_empty(), c"!outer_scope.ToHandleChecked()->IsEmpty()");
            }
        }
        let infos = script.infos();
        rt::scoped!(UnorderedMapScopeInfoHandle, scope_infos_to_reuse = UnorderedMapScopeInfoHandle::new());
        if *Ptr::to(&mut infos.ulength()).value_move() != 0 {
            let parse_info_sfi = parse_info.literal().shared_function_info().deref();
            let outer: Tagged<ScopeInfo> = if parse_info_sfi.has_outer_scope_info() {
                parse_info_sfi.get_outer_scope_info()
            } else {
                <Tagged<ScopeInfo>>::new()
            };
            // Look at all inner functions whether they have scope infos that we should
            // reuse. Also look at the compiled function itself, and reuse its function
            // scope info if it exists.
            let mut i = parse_info.literal().function_literal_id();
            while i <= parse_info.max_info_id() {
                'next: {
                    let maybe_info = infos.get_with_acquire_load_tag(i as u32, ACQUIRE_LOAD);
                    if maybe_info.is_weak_weak() {
                        let info = TaggedObject::from_tagged_impl(maybe_info.get_heap_object_assume_weak_weak().base);
                        let mut scope_info: Tagged<ScopeInfo> = if is::<
                            Object,
                            _,
                            CastTraitsImpl<SharedFunctionInfo>,
                            CastTraitsSharedFunctionInfo,
                            (),
                            _,
                            CastTraitsSharedFunctionInfo,
                            (),
                            _,
                            _,
                            _,
                            _,
                        >(info)
                        {
                            let sfi = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(info);
                            if sfi.has_scope_info() {
                                sfi.scope_info()
                            } else if sfi.has_outer_scope_info() {
                                sfi.get_outer_scope_info()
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
                            let id = scope_info.unique_id_in_script();
                            let it = scope_infos_to_reuse.find_mut_2(id.p());
                            if !eq(it, scope_infos_to_reuse.end_mut()) {
                                if it.second.deref().base.base.eq(scope_info.base.base) {
                                    break;
                                }
                                // TODO(crbug.com/401059828): remove once crashes are gone.
                                let mut last_checked_field_index: i32 = 0;
                                let equal_scopes =
                                    it.second.arrow().arrow().equals(scope_info, last_checked_field_index.p());
                                rt::scoped!(
                                    UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                                    script_name_or_url = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::new()
                                );
                                let mut script_name_or_url_length: usize = 0;
                                if is_string(script.get_name_or_source_url()) {
                                    script_name_or_url.assign_move(Ptr::to(
                                        &mut rt::scoped(
                                            cast::<String, Object, _, Tagged<String>>(script.get_name_or_source_url())
                                                .to_c_string(script_name_or_url_length.p()),
                                        )
                                        .0,
                                    ));
                                }
                                rt::scoped!(
                                    UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                                    script_source = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::new()
                                );
                                let mut script_source_length: usize = 0;
                                rt::scoped!(
                                    UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                                    function_source = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::new()
                                );
                                let mut function_source_length: usize = 0;
                                if is_string_heap_object(script.source().base) {
                                    script_source.assign_move(Ptr::to(
                                        &mut rt::scoped(
                                            cast::<String, Union<String, Undefined>, _, Tagged<String>>(
                                                script.source(),
                                            )
                                            .to_c_string(script_source_length.p()),
                                        )
                                        .0,
                                    ));
                                    function_source.assign_move(Ptr::to(
                                        &mut rt::scoped(
                                            cast::<String, Union<String, Undefined>, _, Tagged<String>>(
                                                script.source(),
                                            )
                                            .to_c_string_u32(
                                                parse_info_sfi.start_position() as u32,
                                                parse_info_sfi
                                                    .end_position()
                                                    .wrapping_sub(parse_info_sfi.start_position())
                                                    as u32,
                                                function_source_length.p(),
                                            ),
                                        )
                                        .0,
                                    ));
                                }
                                rt::scoped!(vector<usize, allocator<usize>>, data = vector::from_initializer_list(initializer_list::of(&[
                                    scope_info.ptr(),
                                    it.second.ptr(),
                                    equal_scopes as usize,
                                    last_checked_field_index as usize,
                                    parse_info_sfi.base.base.ptr(),
                                    outer.base.base.ptr(),
                                    0xcafe0000,
                                    infos.base.base.ptr(),
                                    parse_info.literal().function_literal_id() as usize,
                                    parse_info.max_info_id() as usize,
                                    i as usize,
                                    0xcafe0001,
                                    info.ptr(),
                                    id as usize,
                                    if outer_scope.is_null() { 0 } else { outer_scope.to_handle_checked().ptr() },
                                    0xcafe0002,
                                    if scope_info.has_outer_scope_info() { scope_info.outer_scope_info_2().base.base.ptr() } else { 0 },
                                    if it.second.has_outer_scope_info() { it.second.outer_scope_info_2().base.base.ptr() } else { 0 },
                                    0xcafe0003,
                                    script.ptr(),
                                    script.get_name_or_source_url().ptr(),
                                    parse_info_sfi.start_position() as usize,
                                    parse_info_sfi.end_position() as usize,
                                    0xcafe0004,
                                    script.source().base.base.ptr(),
                                    script_source.get().raw() as usize,
                                    script_source_length,
                                    script_source.get().offset(parse_info_sfi.start_position() as isize).raw() as usize,
                                    script_source.get().offset(parse_info_sfi.end_position() as isize).raw() as usize,
                                    0xcafe0005,
                                    parse_info_sfi.name().base.base.ptr(),
                                    function_source.get().raw() as usize,
                                    function_source_length,
                                    function_source.get().add(function_source_length).raw() as usize,
                                    0xcafe0006,
                                    script_name_or_url_length,
                                    script_name_or_url.get().raw() as usize,
                                    script_name_or_url.get().add(script_name_or_url_length).raw() as usize,
                                    0xcafeffff,
                                ])));
                                let main_thread_isolate = isolate.get_main_thread_isolate_unsafe();
                                let mode = StackTraceMode::IncludeStackTrace;
                                rt::local!(
                                    message = StackTraceFailureMessage::construct_usize(
                                        main_thread_isolate,
                                        mode,
                                        data.index_mut(0),
                                        data.size()
                                    )
                                );
                                message.print();
                                if equal_scopes {
                                    // Proceed execution if the scopes are structurally equal.
                                    // isolate->push_stack_trace_and_continue(...);
                                    V8::get_current_platform().dyn_dump_without_crashing();
                                    break;
                                }
                                // The scopes are different, stop here.
                                // isolate->push_stack_trace_and_die(...);
                                OS::abort();
                            }
                            *scope_infos_to_reuse.index_copy_2(id.p()).m() = handle(scope_info, isolate);
                            if !scope_info.has_outer_scope_info() {
                                break;
                            }
                            scope_info = scope_info.outer_scope_info_2();
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        scope.allocate_scope_infos_recursively::<Isolate>(isolate, outer_scope, scope_infos_to_reuse.p());
        // The debugger expects all shared function infos to contain a scope info.
        // Since the top-most scope will end up in a shared function info, make sure
        // it has one, even if it doesn't need a scope info.
        // TODO(yangguo): Remove this requirement.
        if scope.scope_info.base.is_null() {
            scope.m().scope_info = ScopeInfo::create_isolate(
                isolate,
                scope.zone(),
                scope.cast(),
                MaybeDirectHandle::from_maybe_handle(outer_scope),
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn allocate_scope_infos_local_isolate(
        parse_info: Ptr<ParseInfo>,
        script: DirectHandle<Script>,
        isolate: Ptr<LocalIsolate>,
    ) {
        let scope = parse_info.literal().scope();
        // No one else should have allocated a scope info for this scope yet.
        // DCHECK(scope->scope_info.is_null());
        let mut outer_scope = MaybeHandle::<ScopeInfo>::new();
        if !scope.outer_scope.is_null() {
            let outer = scope.get_outer_scope_with_context();
            if !outer.is_null() {
                // DCHECK((std::is_same_v<Isolate, v8::internal::Isolate>));
                outer_scope = MaybeHandle::<ScopeInfo>::from_handle(outer.scope_info);
                check!(!outer_scope.to_handle_checked().is_empty(), c"!outer_scope.ToHandleChecked()->IsEmpty()");
            }
        }
        let infos = script.infos();
        rt::scoped!(UnorderedMapScopeInfoHandle, scope_infos_to_reuse = UnorderedMapScopeInfoHandle::new());
        if *Ptr::to(&mut infos.ulength()).value_move() != 0 {
            let parse_info_sfi = parse_info.literal().shared_function_info().deref();
            let outer: Tagged<ScopeInfo> = if parse_info_sfi.has_outer_scope_info() {
                parse_info_sfi.get_outer_scope_info()
            } else {
                <Tagged<ScopeInfo>>::new()
            };
            // Look at all inner functions whether they have scope infos that we should
            // reuse. Also look at the compiled function itself, and reuse its function
            // scope info if it exists.
            let mut i = parse_info.literal().function_literal_id();
            while i <= parse_info.max_info_id() {
                'next: {
                    let maybe_info = infos.get_with_acquire_load_tag(i as u32, ACQUIRE_LOAD);
                    if maybe_info.is_weak_weak() {
                        let info = TaggedObject::from_tagged_impl(maybe_info.get_heap_object_assume_weak_weak().base);
                        let mut scope_info: Tagged<ScopeInfo> = if is::<
                            Object,
                            _,
                            CastTraitsImpl<SharedFunctionInfo>,
                            CastTraitsSharedFunctionInfo,
                            (),
                            _,
                            CastTraitsSharedFunctionInfo,
                            (),
                            _,
                            _,
                            _,
                            _,
                        >(info)
                        {
                            let sfi = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(info);
                            if sfi.has_scope_info() {
                                sfi.scope_info()
                            } else if sfi.has_outer_scope_info() {
                                sfi.get_outer_scope_info()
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
                            let id = scope_info.unique_id_in_script();
                            let it = scope_infos_to_reuse.find_mut_2(id.p());
                            if !eq(it, scope_infos_to_reuse.end_mut()) {
                                if it.second.deref().base.base.eq(scope_info.base.base) {
                                    break;
                                }
                                // TODO(crbug.com/401059828): remove once crashes are gone.
                                let mut last_checked_field_index: i32 = 0;
                                let equal_scopes =
                                    it.second.arrow().arrow().equals(scope_info, last_checked_field_index.p());
                                rt::scoped!(
                                    UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                                    script_name_or_url = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::new()
                                );
                                let mut script_name_or_url_length: usize = 0;
                                if is_string(script.get_name_or_source_url()) {
                                    script_name_or_url.assign_move(Ptr::to(
                                        &mut rt::scoped(
                                            cast::<String, Object, _, Tagged<String>>(script.get_name_or_source_url())
                                                .to_c_string(script_name_or_url_length.p()),
                                        )
                                        .0,
                                    ));
                                }
                                rt::scoped!(
                                    UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                                    script_source = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::new()
                                );
                                let mut script_source_length: usize = 0;
                                rt::scoped!(
                                    UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                                    function_source = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::new()
                                );
                                let mut function_source_length: usize = 0;
                                if is_string_heap_object(script.source().base) {
                                    script_source.assign_move(Ptr::to(
                                        &mut rt::scoped(
                                            cast::<String, Union<String, Undefined>, _, Tagged<String>>(
                                                script.source(),
                                            )
                                            .to_c_string(script_source_length.p()),
                                        )
                                        .0,
                                    ));
                                    function_source.assign_move(Ptr::to(
                                        &mut rt::scoped(
                                            cast::<String, Union<String, Undefined>, _, Tagged<String>>(
                                                script.source(),
                                            )
                                            .to_c_string_u32(
                                                parse_info_sfi.start_position() as u32,
                                                parse_info_sfi
                                                    .end_position()
                                                    .wrapping_sub(parse_info_sfi.start_position())
                                                    as u32,
                                                function_source_length.p(),
                                            ),
                                        )
                                        .0,
                                    ));
                                }
                                rt::scoped!(vector<usize, allocator<usize>>, data = vector::from_initializer_list(initializer_list::of(&[
                                    scope_info.ptr(),
                                    it.second.ptr(),
                                    equal_scopes as usize,
                                    last_checked_field_index as usize,
                                    parse_info_sfi.base.base.ptr(),
                                    outer.base.base.ptr(),
                                    0xcafe0000,
                                    infos.base.base.ptr(),
                                    parse_info.literal().function_literal_id() as usize,
                                    parse_info.max_info_id() as usize,
                                    i as usize,
                                    0xcafe0001,
                                    info.ptr(),
                                    id as usize,
                                    if outer_scope.is_null() { 0 } else { outer_scope.to_handle_checked().ptr() },
                                    0xcafe0002,
                                    if scope_info.has_outer_scope_info() { scope_info.outer_scope_info_2().base.base.ptr() } else { 0 },
                                    if it.second.has_outer_scope_info() { it.second.outer_scope_info_2().base.base.ptr() } else { 0 },
                                    0xcafe0003,
                                    script.ptr(),
                                    script.get_name_or_source_url().ptr(),
                                    parse_info_sfi.start_position() as usize,
                                    parse_info_sfi.end_position() as usize,
                                    0xcafe0004,
                                    script.source().base.base.ptr(),
                                    script_source.get().raw() as usize,
                                    script_source_length,
                                    script_source.get().offset(parse_info_sfi.start_position() as isize).raw() as usize,
                                    script_source.get().offset(parse_info_sfi.end_position() as isize).raw() as usize,
                                    0xcafe0005,
                                    parse_info_sfi.name().base.base.ptr(),
                                    function_source.get().raw() as usize,
                                    function_source_length,
                                    function_source.get().add(function_source_length).raw() as usize,
                                    0xcafe0006,
                                    script_name_or_url_length,
                                    script_name_or_url.get().raw() as usize,
                                    script_name_or_url.get().add(script_name_or_url_length).raw() as usize,
                                    0xcafeffff,
                                ])));
                                let main_thread_isolate = isolate.get_main_thread_isolate_unsafe();
                                let mode = StackTraceMode::DontIncludeStackTrace;
                                rt::local!(
                                    message = StackTraceFailureMessage::construct_usize(
                                        main_thread_isolate,
                                        mode,
                                        data.index_mut(0),
                                        data.size()
                                    )
                                );
                                message.print();
                                if equal_scopes {
                                    // Proceed execution if the scopes are structurally equal.
                                    // isolate->push_stack_trace_and_continue(...);
                                    V8::get_current_platform().dyn_dump_without_crashing();
                                    break;
                                }
                                // The scopes are different, stop here.
                                // isolate->push_stack_trace_and_die(...);
                                OS::abort();
                            }
                            *scope_infos_to_reuse.index_copy_2(id.p()).m() = handle_local_isolate(scope_info, isolate);
                            if !scope_info.has_outer_scope_info() {
                                break;
                            }
                            scope_info = scope_info.outer_scope_info_2();
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        scope.allocate_scope_infos_recursively::<LocalIsolate>(isolate, outer_scope, scope_infos_to_reuse.p());
        // The debugger expects all shared function infos to contain a scope info.
        // Since the top-most scope will end up in a shared function info, make sure
        // it has one, even if it doesn't need a scope info.
        // TODO(yangguo): Remove this requirement.
        if scope.scope_info.base.is_null() {
            scope.m().scope_info = ScopeInfo::create_local_isolate(
                isolate,
                scope.zone(),
                scope.cast(),
                MaybeDirectHandle::from_maybe_handle(outer_scope),
            );
        }
    }
}

impl Scope {
    pub unsafe fn context_local_count(&self) -> i32 {
        rt::dcheck!(!self.from_scope_info());
        if self.num_heap_slots() == 0 {
            return 0;
        }
        let function: Ptr<Variable> =
            if self.is_function_scope() { self.as_declaration_scope().function_var() } else { Ptr::null() };
        let is_function_var_in_context = !function.is_null() && function.is_context_slot();
        self.num_heap_slots().wrapping_sub(self.context_header_length()).wrapping_sub(if is_function_var_in_context {
            1
        } else {
            0
        })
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
        &self,
        name: Ptr<AstRawString>,
        mode: VariableMode,
        is_static_flag: IsStaticFlag,
        was_added: Ptr<bool>,
    ) -> Ptr<Variable> {
        let result = self.ensure_rare_data().private_name_map.declare(
            self.zone(),
            self.p().cast(),
            name,
            mode,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::NeedsInitialization,
            MaybeAssignedFlag::NotAssigned,
            is_static_flag,
            was_added,
        );
        if *was_added {
            self.locals.add(result);
            if result.is_static() && is_private_method_or_accessor_variable_mode(result.mode()) {
                self.set_has_static_private_methods(true);
            }
        } else if is_complementary_accessor_pair(result.mode(), mode) && result.is_static_flag() == is_static_flag {
            *was_added.m() = true;
            result.set_mode(VariableMode::PrivateGetterAndSetter);
        }
        result.force_context_allocation();
        result
    }

    /// Lookup a private name from the local private name map of the current
    /// scope.
    pub unsafe fn lookup_local_private_name(&self, name: Ptr<AstRawString>) -> Ptr<Variable> {
        let rare_data = self.get_rare_data();
        if rare_data.is_null() {
            return Ptr::null();
        }
        rare_data.private_name_map.lookup(name)
    }

    /// Get the current tail of unresolved private names to be used to
    /// reset the tail.
    pub unsafe fn get_unresolved_private_name_tail(&self) -> ThreadedListBaseIterator<VariableProxy, UnresolvedNext> {
        let rare_data = self.get_rare_data();
        if rare_data.is_null() {
            return ThreadedListBaseIterator::<VariableProxy, UnresolvedNext>::new();
        }
        rare_data.unresolved_private_names.end_mut()
    }

    /// Reset the tail of unresolved private names, discard everything
    /// between the tail passed into this method and the current tail.
    pub unsafe fn reset_unresolved_private_name_tail(
        &self,
        tail: ThreadedListBaseIterator<VariableProxy, UnresolvedNext>,
    ) {
        let rare_data = self.get_rare_data();
        if rare_data.is_null() || rare_data.unresolved_private_names.end_mut().eq(tail) {
            return;
        }
        let tail_is_empty = tail.eq(ThreadedListBaseIterator::<VariableProxy, UnresolvedNext>::new());
        if tail_is_empty {
            // If the saved tail is empty, the list used to be empty, so clear it.
            rare_data.unresolved_private_names.clear();
        } else {
            rare_data.unresolved_private_names.rewind(tail);
        }
    }

    /// Migrate private names added between the tail passed into this method
    /// and the current tail.
    pub unsafe fn migrate_unresolved_private_name_tail(
        &self,
        ast_node_factory: Ptr<AstNodeFactory>,
        tail: ThreadedListBaseIterator<VariableProxy, UnresolvedNext>,
    ) {
        let rare_data = self.get_rare_data();
        if rare_data.is_null() || rare_data.unresolved_private_names.end_mut().eq(tail) {
            return;
        }
        rt::local!(migrated_names = UnresolvedList::construct());
        // If the saved tail is empty, the list used to be empty, so we should
        // migrate everything after the head.
        let tail_is_empty = tail.eq(ThreadedListBaseIterator::<VariableProxy, UnresolvedNext>::new());
        let it: ThreadedListBaseIterator<VariableProxy, UnresolvedNext> =
            if tail_is_empty { rare_data.unresolved_private_names.begin_mut_variable_proxy() } else { tail };
        while !{
            let a = rare_data.unresolved_private_names.end_mut();
            it.eq(a)
        } {
            let proxy = *it.deref();
            let copy = ast_node_factory.copy_variable_proxy(proxy);
            (*migrated_names).add(copy);
            it.inc();
        }
        // Replace with the migrated copies.
        if tail_is_empty {
            rare_data.unresolved_private_names.clear();
        } else {
            rare_data.unresolved_private_names.rewind(tail);
        }
        rare_data.unresolved_private_names.append(migrated_names);
    }

    /// Lookup a private name from the scope info of the current scope.
    pub unsafe fn lookup_private_name_in_scope_info(&self, name: Ptr<AstRawString>) -> Ptr<Variable> {
        rt::dcheck!(!self.scope_info.base.is_null());
        rt::dcheck!(self.lookup_local_private_name(name).is_null());
        let mut lookup_result = rt::room!(VariableLookupResult);
        let index = self
            .scope_info
            .context_slot_index_with_lookup_result(Tagged::from_tagged(name.string().deref()), lookup_result.p());
        if index < 0 {
            return Ptr::null();
        }
        rt::dcheck!(is_immutable_lexical_or_private_variable_mode(lookup_result.mode));
        rt::dcheck!(matches!(lookup_result.init_flag, InitializationFlag::NeedsInitialization));
        rt::dcheck!(matches!(lookup_result.maybe_assigned_flag, MaybeAssignedFlag::NotAssigned));
        // Add the found private name to the map to speed up subsequent
        // lookups for the same name.
        let mut was_added = false;
        let var = self.declare_private_name(name, lookup_result.mode, lookup_result.is_static_flag, was_added.p());
        rt::dcheck!(was_added);
        var.allocate_to(VariableLocation::CONTEXT, index);
        var
    }

    /// Find the private name declared in the private name map first,
    /// if it cannot be found there, try scope info if there is any.
    /// Returns nullptr if it cannot be found.
    pub unsafe fn lookup_private_name(&self, proxy: Ptr<VariableProxy>) -> Ptr<Variable> {
        rt::dcheck!(!proxy.is_resolved());
        {
            rt::local!(scope_iter = PrivateNameScopeIterator::construct(self.p().cast()));
            while !scope_iter.done() {
                let scope = scope_iter.get_scope();
                // Try finding it in the private name map first, if it can't be found,
                // try the deserialized scope info.
                let mut var = scope.lookup_local_private_name(proxy.raw_name());
                if var.is_null() && !scope.scope_info.base.is_null() {
                    var = scope.lookup_private_name_in_scope_info(proxy.raw_name());
                }
                if !var.is_null() {
                    return var;
                }
                scope_iter.next();
            }
        }
        Ptr::null()
    }

    /// Try resolving all unresolved private names found in the current scope.
    /// Called from DeclarationScope::allocate_variables() when reparsing a
    /// method to generate code or when eval() is called to access private names.
    /// If there are any private names that cannot be resolved, returns false.
    pub unsafe fn resolve_private_names(&self, info: Ptr<ParseInfo>) -> bool {
        let rare_data = self.get_rare_data();
        if rare_data.is_null() || rare_data.unresolved_private_names.is_empty() {
            return true;
        }
        let list = rare_data.unresolved_private_names.p();
        let begin = list.begin_mut_variable_proxy();
        let end = list.end_mut();
        while !begin.eq(end) {
            let proxy = *begin.deref();
            let var = self.lookup_private_name(proxy);
            if var.is_null() {
                // It's only possible to fail to resolve private names here if
                // this is at the top level or the private name is accessed through eval.
                rt::dcheck!(info.flags().is_eval() || self.outer_scope.is_script_scope());
                let loc = proxy.location();
                info.pending_error_handler().report_message_at_ast_raw_string(
                    loc.beg_pos,
                    loc.end_pos,
                    MessageTemplate::InvalidPrivateFieldResolution,
                    proxy.raw_name(),
                );
                return false;
            } else {
                proxy.bind_to(var, BindingMode::MarkUse);
            }
            begin.inc();
        }
        // By now all unresolved private names should be resolved so
        // clear the list.
        list.clear();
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
    pub unsafe fn resolve_private_names_partially(&self) -> Ptr<VariableProxy> {
        let rare_data = self.get_rare_data();
        if rare_data.is_null() || rare_data.unresolved_private_names.is_empty() {
            return Ptr::null();
        }
        rt::local!(private_name_scope_iter = PrivateNameScopeIterator::construct(self.p().cast()));
        private_name_scope_iter.next();
        let unresolved = rare_data.unresolved_private_names.p();
        let has_private_names = rare_data.private_name_map.capacity() > 0;
        // If the class itself does not have private names, nor does it have
        // an outer private name scope, then we are certain any private name access
        // inside cannot be resolved.
        if !has_private_names && private_name_scope_iter.done() && !unresolved.is_empty() {
            return unresolved.first();
        }
        let mut proxy = unresolved.first();
        while !proxy.is_null() {
            rt::dcheck!(proxy.is_private_name());
            let next = proxy.next_unresolved();
            unresolved.remove(proxy);
            let mut var: Ptr<Variable> = Ptr::null();
            // If we can find private name in the current class scope, we can bind
            // them immediately because it's going to shadow any outer private names.
            if has_private_names {
                var = self.lookup_local_private_name(proxy.raw_name());
                if !var.is_null() {
                    var.set_is_used();
                    proxy.bind_to(var, BindingMode::MarkUse);
                    // If the variable being accessed is a static private method, we need to
                    // save the class variable in the context to check that the receiver is
                    // the class during runtime.
                    if var.is_static() && is_private_method_or_accessor_variable_mode(var.mode()) {
                        self.set_has_explicit_static_private_methods_access(true);
                    }
                }
            }
            // If the current scope does not have declared private names,
            // try looking from the outer class scope later.
            if var.is_null() {
                // There's no outer private name scope so we are certain that the variable
                // cannot be resolved later.
                if private_name_scope_iter.done() {
                    return proxy;
                }
                // The private name may be found later in the outer private name scope, so
                // push it to the outer scope.
                private_name_scope_iter.add_unresolved_private_name(proxy);
            }
            proxy = next;
        }
        // DCHECK(unresolved.is_empty());
        Ptr::null()
    }

    pub unsafe fn declare_brand_variable(
        &self,
        ast_value_factory: Ptr<AstValueFactory>,
        is_static_flag: IsStaticFlag,
        class_token_pos: i32,
    ) -> Ptr<Variable> {
        rt::dcheck!(!!self.get_rare_data().is_null() || self.get_rare_data().brand.is_null());
        let mut was_added = false;
        let brand = self.declare(
            self.zone(),
            ast_value_factory.dot_brand_string(),
            VariableMode::Const,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::NeedsInitialization,
            MaybeAssignedFlag::NotAssigned,
            was_added.p(),
        );
        rt::dcheck!(was_added);
        brand.set_is_static_flag(is_static_flag);
        brand.force_context_allocation();
        brand.set_is_used();
        self.ensure_rare_data().m().brand = brand;
        brand.set_initializer_position(class_token_pos);
        brand
    }

    pub unsafe fn declare_class_variable(
        &self,
        ast_value_factory: Ptr<AstValueFactory>,
        name: Ptr<AstRawString>,
        class_token_pos: i32,
    ) -> Ptr<Variable> {
        rt::dcheck!(self.class_variable.is_null());
        rt::dcheck!(!name.is_null());
        let mut was_added = false;
        self.m().class_variable = self.declare(
            self.zone(),
            if name.is_empty() { ast_value_factory.dot_string() } else { name },
            VariableMode::Const,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::NeedsInitialization,
            MaybeAssignedFlag::NotAssigned,
            was_added.p(),
        );
        rt::dcheck!(was_added);
        self.class_variable.set_initializer_position(class_token_pos);
        self.class_variable
    }
}

impl PrivateNameScopeIterator {
    pub unsafe fn construct(&self, start: Ptr<Scope>) {
        self.m().skipped_any_scopes = false;
        self.m().start_scope = start;
        self.m().current_scope = start;
        if !start.is_class_scope() || start.as_class_scope_mut().is_parsing_heritage() {
            self.next();
        }
    }

    pub unsafe fn next(&self) {
        rt::dcheck!(!self.done());
        let mut inner = self.current_scope;
        let mut scope = inner.outer_scope();
        while !scope.is_null() {
            if scope.is_class_scope() {
                if !inner.private_name_lookup_skips_outer_class() {
                    self.m().current_scope = scope;
                    return;
                }
                self.m().skipped_any_scopes = true;
            }
            inner = scope;
            scope = scope.outer_scope();
        }
        self.m().current_scope = Ptr::null();
    }

    /// Add an unresolved private name to the current scope.
    pub unsafe fn add_unresolved_private_name(&self, proxy: Ptr<VariableProxy>) {
        // During a reparse, current_scope->already_resolved may be true here,
        // because the class scope is deserialized while the function scope inside may
        // be new.
        rt::dcheck!(!proxy.is_resolved());
        rt::dcheck!(proxy.is_private_name());
        // Use dynamic lookup for top-level scopes in debug-evaluate.
        if self.done() {
            self.start_scope.force_dynamic_lookup(proxy);
            return;
        }
        self.get_scope().ensure_rare_data().unresolved_private_names.add(proxy);
        // Any closure scope that contain uses of private names that skips over a
        // class scope due to heritage expressions need private name context chain
        // recalculation, since not all scopes require a Context or ScopeInfo. See
        // comment in DeclarationScope::recalc_private_name_context_chain.
        if self.skipped_any_scopes {
            self.start_scope.get_closure_scope_mut().record_needs_private_name_context_chain_recalc();
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/ast/scopes.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
