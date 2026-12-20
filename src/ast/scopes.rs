// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/scopes.cc, src/ast/scopes.h

use crate::include::v8_platform::Platform_vtable;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__optional::optional::optional_AllowHandleDereference;
use crate::lib::__tree::{__tree_const_iterator_ff28, __tree_node_a337};
use crate::lib::__vector::vector::vector_ElementOfImplCorpusType;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{__Cr_op_ne_T_T_02a41, __map_const_iterator, map_7e33, multimap_c7b2};
use crate::lib::tuple::tuple_Tagged_String__ref_i32_ref;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_i32_Handle_ScopeInfo};
use crate::opaque::HeapObjectSizeTag;
use crate::src::ast::ast::{
    Assignment, AstNode, AstNodeFactory, Declaration, Expression, FunctionLiteral, NestedVariableDeclaration,
    SloppyBlockFunctionStatement, Statement, VariableDeclaration, VariableProxy, VariableProxy_UnresolvedNext,
    variable_proxy_binding_mode,
};
use crate::src::ast::ast_value_factory::{AstRawString, AstValueFactory};
use crate::src::ast::modules::{SourceTextModuleDescriptor, SourceTextModuleDescriptor_Entry};
use crate::src::ast::variables::{Variable, Variable_ForceHoleInitializationFlag, variable_hole_check_state};
use crate::src::base::bit_field::{
    BitField_bool_0_1, BitField_bool_10_1, BitField_bool_11_1, BitField_bool_12_1, BitField_bool_13_1,
    BitField_bool_14_1, BitField_bool_15_1, BitField_bool_16_1, BitField_bool_17_1, BitField_bool_18_1,
    BitField_bool_19_1, BitField_bool_1_1, BitField_bool_20_1, BitField_bool_21_1, BitField_bool_22_1,
    BitField_bool_23_1, BitField_bool_24_1, BitField_bool_25_1, BitField_bool_26_1, BitField_bool_27_1,
    BitField_bool_28_1, BitField_bool_29_1, BitField_bool_2_1, BitField_bool_30_1, BitField_bool_31_1,
    BitField_bool_3_1, BitField_bool_4_1, BitField_bool_5_1, BitField_bool_6_1, BitField_bool_7_1, BitField_bool_8_1,
    BitField_bool_9_1, base_kShift_0b8df, base_kShift_148a0, base_kShift_185f4, base_kShift_195f7, base_kShift_1b599,
    base_kShift_20d63, base_kShift_21828, base_kShift_26d4c, base_kShift_28f21, base_kShift_2d3a5, base_kShift_39a91,
    base_kShift_41d33, base_kShift_445f6, base_kShift_45334, base_kShift_46c08, base_kShift_55e82, base_kShift_59609,
    base_kShift_5b854, base_kShift_65137, base_kShift_6949d, base_kShift_a1b38, base_kShift_aba77, base_kShift_ac8b2,
    base_kShift_af837, base_kShift_b0fcb, base_kShift_c1c55, base_kShift_c9e3a, base_kShift_caed2, base_kShift_e82a8,
    base_kShift_ef6c2, base_kShift_f0bc7, base_kShift_f2d60,
};
use crate::src::base::hashmap::{
    PointerTemplateHashMapImpl, TemplateHashMapImpl_void_ptr_3292, TemplateHashMapImpl_void_ptr_3292_Impl,
};
use crate::src::base::hashmap_entry::TemplateHashMapEntry;
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, V8_Fatal, base_CmpEQImpl_T_T_424_3247d, base_CmpEQImpl_T_T_424_52daf,
    base_CmpEQImpl_T_T_424_cba87,
};
use crate::src::base::platform::platform::OS;
use crate::src::base::pointer_with_payload::PointerWithPayload_RareData_bool_1;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::threaded_list::{
    ThreadedListBase, ThreadedListBase_7bb2, ThreadedListBase_7bb2_Iterator_, ThreadedListBase_Declaration_EmptyBase,
    ThreadedListBase_Declaration_EmptyBase_Iterator_, ThreadedListBase_Iterator_, ThreadedListBase_Variable_EmptyBase,
    ThreadedListBase_Variable_EmptyBase_Iterator_,
};
use crate::src::common::globals::{
    BLOCK_SCOPE, CATCH_SCOPE, CLASS_SCOPE, CONTEXT, CreateArgumentsType, EVAL_SCOPE, FUNCTION_SCOPE,
    InitializationFlag, IsLexicalVariableMode, IsPrivateMethodOrAccessorVariableMode, IsStaticFlag, LOCAL, LOOKUP,
    LanguageMode, MODULE, MODULE_SCOPE, MaybeAssignedFlag, NORMAL_VARIABLE, PARAMETER, REPLMode, REPL_MODE_SCOPE,
    SCRIPT_SCOPE, SLOPPY_BLOCK_FUNCTION_VARIABLE, SLOPPY_FUNCTION_NAME_VARIABLE, ScopeType, THIS_VARIABLE,
    VariableKind, VariableMode, WITH_SCOPE, create_arguments_type, is_sloppy, is_static_flag, is_strict, kAcquireLoad,
    kCreatedInitialized, kMaybeAssigned, kNeedsInitialization, kNoSourcePosition, kNotAssigned, language_mode,
    lookup_hoisting_mode, repl_mode, variable_mode,
};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::tuple::tie_Tagged_String__i32;
use crate::src::execution::isolate::{Isolate, StackTraceFailureMessage};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, Handle, handle_T_LocalIsolate_ptr_77, internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::init::v8::V8;
use crate::src::objects::casting::{
    Is_SharedFunctionInfo_Object, internal_Cast_T_SourceLocation_520_31341,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::TaggedArrayBase_WeakFixedArray_MaybeObject;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::{
    BindsSuper, FunctionKind, IsAccessorFunction, IsArrowFunction, IsClassConstructor, IsClassInitializerFunction,
    IsConciseMethod, IsDefaultConstructor, IsDerivedConstructor, function_kind,
};
use crate::src::objects::heap_object::{HeapObject, IsString, IsString_Tagged_HeapObject};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::scope_info::{ScopeInfo, VariableLookupResult};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{InternalizedString, SharedStringAccessGuardIfNeeded, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::parsing::parse_info::ParseInfo;
use crate::src::parsing::parser::Parser;
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler;
use crate::src::parsing::preparse_data::{ConsumedPreparseData_vtable, PreparseDataBuilder};
use crate::src::parsing::token::Token;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use crate::src::zone::zone_list::ZoneList;

impl VariableMap {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        PointerTemplateHashMapImpl::<ZoneAllocationPolicy, TemplateHashMapImpl_void_ptr_3292_Impl>::ctor(
            this as *mut PointerTemplateHashMapImpl<ZoneAllocationPolicy, TemplateHashMapImpl_void_ptr_3292_Impl>,
            8,
            ZoneAllocationPolicy::new_Zone_ptr(zone),
        );
    }

    pub unsafe fn ctor_VariableMap_ref(this: *mut Self, other: *const Self, zone: *mut Zone) {
        PointerTemplateHashMapImpl::<ZoneAllocationPolicy, TemplateHashMapImpl_void_ptr_3292_Impl>::ctor_PointerTemplateHashMapImpl_ZoneAllocationPolicy_ref(this as *mut PointerTemplateHashMapImpl<ZoneAllocationPolicy, TemplateHashMapImpl_void_ptr_3292_Impl>, other as *const PointerTemplateHashMapImpl<ZoneAllocationPolicy, TemplateHashMapImpl_void_ptr_3292_Impl>, ZoneAllocationPolicy::new_Zone_ptr(zone));
    }

    pub unsafe fn Declare(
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
        // AstRawStrings are unambiguous, i.e., the same string is always represented
        // by the same AstRawString*.
        // FIXME(marja): fix the type of Lookup.
        let p = TemplateHashMapImpl_void_ptr_3292::base_LookupOrInsert_void_ptr_ref_u32_57caf(
            this as *mut TemplateHashMapImpl_void_ptr_3292,
            &(name as *mut rt::c_void),
            AstRawString::Hash(name),
        );
        *was_added = (*p).value.is_null();
        if *was_added {
            // The variable has not been declared yet -> insert it.
            let variable = Zone::internal_New_T_102_41a51::<Variable>(
                zone,
                Variable::new(scope, name, mode, kind, initialization_flag, maybe_assigned_flag, is_static_flag),
            );
            (*p).value = variable as *mut rt::c_void;
        }
        (*p).value as *mut Variable
    }

    pub unsafe fn Remove(this: *mut Self, var: *mut Variable) {
        let name = Variable::raw_name(var);
        TemplateHashMapImpl_void_ptr_3292::base_Remove_void_ptr_ref_u32_7b418(
            this as *mut TemplateHashMapImpl_void_ptr_3292,
            &(name as *mut rt::c_void),
            AstRawString::Hash(name),
        );
    }

    pub unsafe fn RemoveDynamic(this: *mut Self) {
        let mut current =
            TemplateHashMapImpl_void_ptr_3292::base_Start_const_fff4b(this as *const TemplateHashMapImpl_void_ptr_3292);
        while !current.is_null() {
            let var = (*current).value as *mut Variable;
            if Variable::is_dynamic(var) {
                TemplateHashMapImpl_void_ptr_3292::Remove(this as *mut TemplateHashMapImpl_void_ptr_3292, current);
                if TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_exists_const_bc8f1(current) {
                    continue;
                }
            }
            current =
                TemplateHashMapImpl_void_ptr_3292::base_Next_TemplateHashMapEntry_void_ptr_void_ptr_ptr_cons_c9a6b(
                    this as *const TemplateHashMapImpl_void_ptr_3292,
                    current,
                );
        }
    }

    pub unsafe fn Add(this: *mut Self, var: *mut Variable) {
        let name = Variable::raw_name(var);
        let p = TemplateHashMapImpl_void_ptr_3292::base_LookupOrInsert_void_ptr_ref_u32_57caf(
            this as *mut TemplateHashMapImpl_void_ptr_3292,
            &(name as *mut rt::c_void),
            AstRawString::Hash(name),
        );
        (*p).value = var as *mut rt::c_void;
    }

    pub unsafe fn Lookup(this: *mut Self, name: *const AstRawString) -> *mut Variable {
        let p = TemplateHashMapImpl_void_ptr_3292::base_Lookup_void_ptr_ref_u32_const_ad8cd(
            this as *const TemplateHashMapImpl_void_ptr_3292,
            &(name as *mut rt::c_void),
            AstRawString::Hash(name),
        );
        if !p.is_null() {
            return (*p).value as *mut Variable;
        }
        std::ptr::null_mut::<Variable>()
    }
}

impl Scope {
    // ----------------------------------------------------------------------------
    // Implementation of Scope

    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, scope_type: ScopeType) {
        (*this).outer_scope_ = std::ptr::null_mut::<Self>();
        VariableMap::ctor(&raw mut (*this).variables_, zone);
        ThreadedListBase_Variable_EmptyBase::ctor(&raw mut (*this).locals_);
        ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::ctor(&raw mut (*this).unresolved_list_);
        ThreadedListBase_Declaration_EmptyBase::ctor(&raw mut (*this).decls_);
        (*this).scope_info_ = Handle::<ScopeInfo>::new();
        (*this).scope_type_ = scope_type;
        Self::SetDefaults(this);
    }

    // ---------------------------------------------------------------------------
    // Construction

    pub unsafe fn ctor_Scope_ptr(this: *mut Self, zone: *mut Zone, outer_scope: *mut Self, scope_type: ScopeType) {
        (*this).outer_scope_ = outer_scope;
        VariableMap::ctor(&raw mut (*this).variables_, zone);
        ThreadedListBase_Variable_EmptyBase::ctor(&raw mut (*this).locals_);
        ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::ctor(&raw mut (*this).unresolved_list_);
        ThreadedListBase_Declaration_EmptyBase::ctor(&raw mut (*this).decls_);
        (*this).scope_info_ = Handle::<ScopeInfo>::new();
        (*this).scope_type_ = scope_type;
        Self::SetDefaults(this);
        Self::set_language_mode(this, Self::language_mode(outer_scope));
        if Self::is_class_scope(outer_scope) && ClassScope::IsParsingHeritage(Self::AsClassScope(outer_scope)) {
            Self::set_private_name_lookup_skips_outer_class(this, true);
            DeclarationScope::RecordNeedsPrivateNameContextChainRecalc(Self::GetClosureScope(outer_scope));
        }
        Self::AddInnerScope((*this).outer_scope_, this);
    }

    pub unsafe fn DeclareHomeObjectVariable(this: *mut Self, ast_value_factory: *mut AstValueFactory) -> *mut Variable {
        let mut was_added = false;
        let home_object_variable = Self::Declare(
            this,
            Self::zone(this),
            AstValueFactory::dot_home_object_string(ast_value_factory),
            variable_mode::kConst,
            NORMAL_VARIABLE,
            kCreatedInitialized,
            kNotAssigned,
            &raw mut was_added,
        );
        Variable::set_is_used(home_object_variable);
        Variable::ForceContextAllocation(home_object_variable);
        home_object_variable
    }

    pub unsafe fn DeclareStaticHomeObjectVariable(
        this: *mut Self,
        ast_value_factory: *mut AstValueFactory,
    ) -> *mut Variable {
        let mut was_added = false;
        let static_home_object_variable = Self::Declare(
            this,
            Self::zone(this),
            AstValueFactory::dot_static_home_object_string(ast_value_factory),
            variable_mode::kConst,
            NORMAL_VARIABLE,
            kCreatedInitialized,
            kNotAssigned,
            &raw mut was_added,
        );
        Variable::set_is_used(static_home_object_variable);
        Variable::ForceContextAllocation(static_home_object_variable);
        static_home_object_variable
    }
}

impl DeclarationScope {
    /// Creates a script scope.
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, ast_value_factory: *mut AstValueFactory, repl_mode: REPLMode) {
        Scope::ctor(
            this as *mut Scope,
            zone,
            if repl_mode == repl_mode::kYes { REPL_MODE_SCOPE } else { SCRIPT_SCOPE },
        );
        (*this).function_kind_ =
            if repl_mode == repl_mode::kYes { function_kind::kAsyncFunction } else { function_kind::kNormalFunction };
        (*this).num_parameters_ = 0;
        (*this).eval_position_ = kNoSourcePosition;
        (*this).params_ = ZoneList::<*mut Variable>::new_i32(4, zone);
        ThreadedListBase_7bb2::ctor(&raw mut (*this).sloppy_block_functions_);
        (*this).rare_data_ = std::ptr::null_mut::<DeclarationScope_RareData>();
        Self::SetDefaults(this);
        (*this).receiver_ = Self::DeclareDynamicGlobal(
            this,
            AstValueFactory::this_string(ast_value_factory),
            THIS_VARIABLE,
            this as *mut Scope,
        );
    }

    pub unsafe fn SwitchScriptScopeToREPLMode(this: *mut Self) {
        if (*this).base.scope_type_ == REPL_MODE_SCOPE {
            return;
        }
        Scope::set_scope_type(this as *mut Scope, REPL_MODE_SCOPE);
        (*this).function_kind_ = function_kind::kAsyncFunction;
    }

    pub unsafe fn ctor_Scope_ptr(
        this: *mut Self,
        zone: *mut Zone,
        outer_scope: *mut Scope,
        scope_type: ScopeType,
        function_kind: FunctionKind,
    ) {
        Scope::ctor_Scope_ptr(this as *mut Scope, zone, outer_scope, scope_type);
        (*this).function_kind_ = function_kind;
        (*this).num_parameters_ = 0;
        (*this).eval_position_ = kNoSourcePosition;
        (*this).params_ = ZoneList::<*mut Variable>::new_i32(4, zone);
        ThreadedListBase_7bb2::ctor(&raw mut (*this).sloppy_block_functions_);
        (*this).rare_data_ = std::ptr::null_mut::<DeclarationScope_RareData>();
        Self::SetDefaults(this);
        if Scope::private_name_lookup_skips_outer_class(this as *const Scope) {
            Self::RecordNeedsPrivateNameContextChainRecalc(this);
        }
    }
}

impl ModuleScope {
    pub unsafe fn ctor_DeclarationScope_ptr(
        this: *mut Self,
        script_scope: *mut DeclarationScope,
        avfactory: *mut AstValueFactory,
    ) {
        DeclarationScope::ctor_Scope_ptr(
            this as *mut DeclarationScope,
            AstValueFactory::single_parse_zone(avfactory),
            script_scope as *mut Scope,
            MODULE_SCOPE,
            function_kind::kModule,
        );
        (*this).module_descriptor_ = Zone::New_SourceTextModuleDescriptor(
            AstValueFactory::single_parse_zone(avfactory),
            AstValueFactory::single_parse_zone(avfactory),
        );
        Scope::set_language_mode(this as *mut Scope, language_mode::kStrict);
        DeclarationScope::DeclareThis(this as *mut DeclarationScope, avfactory);
    }

    /// Deserialization. Does not restore the module descriptor.
    pub unsafe fn ctor(this: *mut Self, scope_info: Handle<ScopeInfo>, avfactory: *mut AstValueFactory) {
        DeclarationScope::ctor_ScopeType(
            this as *mut DeclarationScope,
            AstValueFactory::single_parse_zone(avfactory),
            MODULE_SCOPE,
            avfactory,
            scope_info,
        );
        (*this).module_descriptor_ = std::ptr::null_mut::<SourceTextModuleDescriptor>();
        Scope::set_language_mode(this as *mut Scope, language_mode::kStrict);
    }
}

impl ClassScope {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, outer_scope: *mut Scope, is_anonymous: bool) {
        Scope::ctor_Scope_ptr(this as *mut Scope, zone, outer_scope, CLASS_SCOPE);
        (*this).rare_data_and_is_parsing_heritage_ =
            PointerWithPayload_RareData_bool_1::base_new_T_4e3cd(std::ptr::null_mut::<ClassScope_RareData>());
        (*this).class_variable_ = std::ptr::null_mut::<Variable>();
        Scope::set_language_mode(this as *mut Scope, language_mode::kStrict);
        Self::set_is_anonymous_class(this, is_anonymous);
    }

    /// Deserialization.
    pub unsafe fn ctor_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        ast_value_factory: *mut AstValueFactory,
        scope_info: Handle<ScopeInfo>,
    ) {
        Scope::ctor_AstValueFactory_ptr(this as *mut Scope, zone, CLASS_SCOPE, ast_value_factory, scope_info);
        (*this).rare_data_and_is_parsing_heritage_ =
            PointerWithPayload_RareData_bool_1::base_new_T_4e3cd(std::ptr::null_mut::<ClassScope_RareData>());
        (*this).class_variable_ = std::ptr::null_mut::<Variable>();
        Scope::set_language_mode(this as *mut Scope, language_mode::kStrict);
        if ScopeInfo::ClassScopeHasPrivateBrand(scope_info.internal_op_arrow_const_e867b().op_arrow()) {
            let brand = Scope::LookupInScopeInfo(
                this as *mut Scope,
                AstValueFactory::dot_brand_string(ast_value_factory),
                this as *mut Scope,
            );
            (*Self::EnsureRareData(this)).brand = brand;
        }
        // If the class variable is context-allocated and its index is
        // saved for deserialization, deserialize it.
        if ScopeInfo::HasSavedClassVariable(scope_info.internal_op_arrow_const_e867b().op_arrow()) {
            let mut name = internal_Tagged_c3d49::<String_, Tagged_HeapObject>::new();
            let mut index: i32 = 0;
            let mut t_2 = ScopeInfo::SavedClassVariable(scope_info.internal_op_arrow_const_e867b().op_arrow());
            tuple_Tagged_String__ref_i32_ref::op_assign_Tagged_String__i32_0(
                &mut tie_Tagged_String__i32(&raw mut name, &raw mut index),
                &raw mut t_2,
            );
            let var = Self::DeclareClassVariable(
                this,
                ast_value_factory,
                AstValueFactory::GetString(
                    ast_value_factory,
                    name,
                    &rt::scoped(SharedStringAccessGuardIfNeeded::new_Isolate_ptr(isolate)).0,
                ),
                ScopeInfo::EndPosition(scope_info.internal_op_arrow_const_e867b().op_arrow()),
            );
            Variable::set_maybe_assigned(var);
            Variable::AllocateTo(var, CONTEXT, (Context::MIN_CONTEXT_SLOTS as i32).wrapping_add(index));
        }
        Scope::set_start_position(
            this as *mut Scope,
            ScopeInfo::StartPosition(scope_info.internal_op_arrow_const_e867b().op_arrow()),
        );
        Scope::set_end_position(
            this as *mut Scope,
            ScopeInfo::EndPosition(scope_info.internal_op_arrow_const_e867b().op_arrow()),
        );
    }

    pub unsafe fn ctor_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        zone: *mut Zone,
        ast_value_factory: *mut AstValueFactory,
        scope_info: Handle<ScopeInfo>,
    ) {
        Scope::ctor_AstValueFactory_ptr(this as *mut Scope, zone, CLASS_SCOPE, ast_value_factory, scope_info);
        (*this).rare_data_and_is_parsing_heritage_ =
            PointerWithPayload_RareData_bool_1::base_new_T_4e3cd(std::ptr::null_mut::<ClassScope_RareData>());
        (*this).class_variable_ = std::ptr::null_mut::<Variable>();
        Scope::set_language_mode(this as *mut Scope, language_mode::kStrict);
        if ScopeInfo::ClassScopeHasPrivateBrand(scope_info.internal_op_arrow_const_e867b().op_arrow()) {
            let brand = Scope::LookupInScopeInfo(
                this as *mut Scope,
                AstValueFactory::dot_brand_string(ast_value_factory),
                this as *mut Scope,
            );
            (*Self::EnsureRareData(this)).brand = brand;
        }
        // If the class variable is context-allocated and its index is
        // saved for deserialization, deserialize it.
        if ScopeInfo::HasSavedClassVariable(scope_info.internal_op_arrow_const_e867b().op_arrow()) {
            let mut name = internal_Tagged_c3d49::<String_, Tagged_HeapObject>::new();
            let mut index: i32 = 0;
            let mut t_2 = ScopeInfo::SavedClassVariable(scope_info.internal_op_arrow_const_e867b().op_arrow());
            tuple_Tagged_String__ref_i32_ref::op_assign_Tagged_String__i32_0(
                &mut tie_Tagged_String__i32(&raw mut name, &raw mut index),
                &raw mut t_2,
            );
            let var: *mut Variable = {
                rt::temp!(t_3, SharedStringAccessGuardIfNeeded);
                Self::DeclareClassVariable(
                    this,
                    ast_value_factory,
                    AstValueFactory::GetString(ast_value_factory, name, {
                        SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(t_3.p(), isolate);
                        t_3.live()
                    }),
                    ScopeInfo::EndPosition(scope_info.internal_op_arrow_const_e867b().op_arrow()),
                )
            };
            Variable::set_maybe_assigned(var);
            Variable::AllocateTo(var, CONTEXT, (Context::MIN_CONTEXT_SLOTS as i32).wrapping_add(index));
        }
        Scope::set_start_position(
            this as *mut Scope,
            ScopeInfo::StartPosition(scope_info.internal_op_arrow_const_e867b().op_arrow()),
        );
        Scope::set_end_position(
            this as *mut Scope,
            ScopeInfo::EndPosition(scope_info.internal_op_arrow_const_e867b().op_arrow()),
        );
    }
}

impl Scope {
    /// Construct a scope based on the scope info.
    pub unsafe fn ctor_AstValueFactory_ptr(
        this: *mut Self,
        zone: *mut Zone,
        scope_type: ScopeType,
        ast_value_factory: *mut AstValueFactory,
        scope_info: Handle<ScopeInfo>,
    ) {
        (*this).outer_scope_ = std::ptr::null_mut::<Self>();
        VariableMap::ctor(&raw mut (*this).variables_, zone);
        ThreadedListBase_Variable_EmptyBase::ctor(&raw mut (*this).locals_);
        ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::ctor(&raw mut (*this).unresolved_list_);
        ThreadedListBase_Declaration_EmptyBase::ctor(&raw mut (*this).decls_);
        (*this).scope_info_ = scope_info;
        (*this).scope_type_ = scope_type;
        Self::SetDefaults(this);
        Self::set_language_mode(this, ScopeInfo::language_mode(scope_info.internal_op_arrow_const_e867b().op_arrow()));
        Self::set_private_name_lookup_skips_outer_class(
            this,
            ScopeInfo::PrivateNameLookupSkipsOuterClass(scope_info.internal_op_arrow_const_e867b().op_arrow()),
        );
        // We don't really need to use the preparsed scope data; this is just to
        // shorten the recursion in SetMustUsePreparseData.
        Self::set_must_use_preparsed_scope_data(this, true);
        if scope_type == BLOCK_SCOPE {
            // Set is_block_scope_for_object_literal_ based on the existence of the home
            // object variable (we don't store it explicitly).
            let home_object_index = ScopeInfo::ContextSlotIndex(
                scope_info.internal_op_arrow_const_e867b().op_arrow(),
                internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<InternalizedString>(
                    AstRawString::string(AstValueFactory::dot_home_object_string(ast_value_factory))
                        .internal_op_deref_const_a21ff(),
                ),
            );
            if home_object_index >= 0 {
                Self::set_is_block_scope_for_object_literal_bool(this, true);
            }
        }
        Self::set_has_context_cells(
            this,
            ScopeInfo::HasContextCells(scope_info.internal_op_arrow_const_e867b().op_arrow()),
        );
        Self::set_is_hoisted_in_context(
            this,
            ScopeInfo::is_hoisted_in_context(scope_info.internal_op_arrow_const_e867b().op_arrow()),
        );
    }
}

impl DeclarationScope {
    pub unsafe fn ctor_ScopeType(
        this: *mut Self,
        zone: *mut Zone,
        scope_type: ScopeType,
        ast_value_factory: *mut AstValueFactory,
        scope_info: Handle<ScopeInfo>,
    ) {
        Scope::ctor_AstValueFactory_ptr(this as *mut Scope, zone, scope_type, ast_value_factory, scope_info);
        (*this).function_kind_ = ScopeInfo::function_kind(scope_info.internal_op_arrow_const_e867b().op_arrow());
        (*this).num_parameters_ = 0;
        (*this).eval_position_ = kNoSourcePosition;
        (*this).params_ = ZoneList::<*mut Variable>::new_i32(0, zone);
        ThreadedListBase_7bb2::ctor(&raw mut (*this).sloppy_block_functions_);
        (*this).rare_data_ = std::ptr::null_mut::<DeclarationScope_RareData>();
        Self::SetDefaults(this);
        if ScopeInfo::SloppyEvalCanExtendVars(scope_info.internal_op_arrow_const_e867b().op_arrow()) {
            Scope::set_sloppy_eval_can_extend_vars(this as *mut Scope, true);
            Scope::set_is_dynamic_scope(this as *mut Scope, true);
        }
        if ScopeInfo::ClassScopeHasPrivateBrand(scope_info.internal_op_arrow_const_e867b().op_arrow()) {
            Self::set_class_scope_has_private_brand(this, true);
        }
        if Scope::is_function_scope(this as *const Scope)
            && !ScopeInfo::HasSimpleParameters(scope_info.internal_op_arrow_const_e867b().op_arrow())
        {
            Self::SetHasNonSimpleParameters(this);
        }
        if Scope::private_name_lookup_skips_outer_class(this as *const Scope) {
            Self::RecordNeedsPrivateNameContextChainRecalc(this);
        }
    }
}

impl Scope {
    /// Construct a catch scope with a binding for the name.
    pub unsafe fn ctor_AstRawString_ptr(
        this: *mut Self,
        zone: *mut Zone,
        catch_variable_name: *const AstRawString,
        maybe_assigned: MaybeAssignedFlag,
        scope_info: Handle<ScopeInfo>,
    ) {
        Self::ctor_AstValueFactory_ptr(this, zone, CATCH_SCOPE, std::ptr::null_mut::<AstValueFactory>(), scope_info);
        // Cache the catch variable, even though it's also available via the
        // scope_info, as the parser expects that a catch scope always has the catch
        // variable as first and only variable.
        let mut was_added = false;
        let variable = Self::Declare(
            this,
            zone,
            catch_variable_name,
            variable_mode::kVar,
            NORMAL_VARIABLE,
            kCreatedInitialized,
            maybe_assigned,
            &raw mut was_added,
        );
        Self::AllocateHeapSlot(this, variable);
    }
}

impl DeclarationScope {
    pub unsafe fn SetDefaults(this: *mut Self) {
        Scope::set_is_declaration_scope(this as *mut Scope, true);
        Self::set_has_simple_parameters(this, true);
        Self::set_force_eager_compilation(this, false);
        Self::set_has_rest(this, false);
        Self::set_has_arguments_parameter(this, false);
        Self::set_uses_super_property(this, false);
        Self::set_should_eager_compile_bool(this, false);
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
        (*this).receiver_ = std::ptr::null_mut::<Variable>();
        (*this).new_target_ = std::ptr::null_mut::<Variable>();
        (*this).function_ = std::ptr::null_mut::<Variable>();
        (*this).arguments_ = std::ptr::null_mut::<Variable>();
        (*this).rare_data_ = std::ptr::null_mut::<DeclarationScope_RareData>();
        (*this).preparse_data_builder_ = std::ptr::null_mut::<PreparseDataBuilder>();
    }
}

impl Scope {
    pub unsafe fn SetDefaults(this: *mut Self) {
        (*this).inner_scope_ = std::ptr::null_mut::<Self>();
        (*this).sibling_ = std::ptr::null_mut::<Self>();
        ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::Clear(&raw mut (*this).unresolved_list_);
        (*this).start_position_ = kNoSourcePosition;
        (*this).end_position_ = kNoSourcePosition;
        let is_dynamic_scope = (*this).scope_type_ == WITH_SCOPE;
        let has_context_cells = (Self::is_script_scope(this) && (*v8_flags.p()).script_context_cells.to_bool())
            || (Self::is_function_scope(this) && (*v8_flags.p()).function_context_cells.to_bool());
        (*this).flags_ = BitField_bool_0_1::base_encode_bool_2f93b::<{ base_kShift_185f4 }>(false)
            | BitField_bool_1_1::base_encode_bool_2f93b::<{ base_kShift_41d33 }>(false)
            | BitField_bool_2_1::base_encode_bool_2f93b::<{ base_kShift_e82a8 }>(false)
            | BitField_bool_3_1::base_encode_bool_2f93b::<{ base_kShift_26d4c }>(false)
            | BitField_bool_4_1::base_encode_bool_2f93b::<{ base_kShift_148a0 }>(false)
            | BitField_bool_5_1::base_encode_bool_2f93b::<{ base_kShift_aba77 }>(is_dynamic_scope)
            | BitField_bool_6_1::base_encode_bool_2f93b::<{ base_kShift_1b599 }>(false)
            | BitField_bool_7_1::base_encode_bool_2f93b::<{ base_kShift_0b8df }>(false)
            | BitField_bool_8_1::base_encode_bool_2f93b::<{ base_kShift_20d63 }>(false)
            | BitField_bool_9_1::base_encode_bool_2f93b::<{ base_kShift_2d3a5 }>(false)
            | BitField_bool_10_1::base_encode_bool_2f93b::<{ base_kShift_f0bc7 }>(false)
            | BitField_bool_11_1::base_encode_bool_2f93b::<{ base_kShift_59609 }>(false)
            | BitField_bool_12_1::base_encode_bool_2f93b::<{ base_kShift_46c08 }>(false)
            | BitField_bool_13_1::base_encode_bool_2f93b::<{ base_kShift_6949d }>(false)
            | BitField_bool_14_1::base_encode_bool_2f93b::<{ base_kShift_af837 }>(false)
            | BitField_bool_12_1::base_encode_bool_2f93b::<{ base_kShift_46c08 }>(false)
            | BitField_bool_15_1::base_encode_bool_2f93b::<{ base_kShift_c9e3a }>(has_context_cells)
            | BitField_bool_16_1::base_encode_bool_2f93b::<{ base_kShift_21828 }>(false);
        (*this).num_stack_slots_ = 0;
        (*this).num_heap_slots_ = 0;
        Self::set_language_mode(this, language_mode::kSloppy);
    }

    /// Retrieve `IsSimpleParameterList` of current or outer function.
    pub unsafe fn HasSimpleParameters(this: *mut Self) -> bool {
        let scope = Self::GetClosureScope(this);
        !Self::is_function_scope(scope as *const Self) || DeclarationScope::has_simple_parameters(scope)
    }
}

impl DeclarationScope {
    pub unsafe fn set_should_eager_compile(this: *mut Self) {
        Self::set_should_eager_compile_bool(this, !Self::was_lazily_parsed(this));
    }
}

impl Scope {
    pub unsafe fn is_debug_evaluate_scope(this: *const Self) -> bool {
        BitField_bool_5_1::base_decode_u32_37bc9::<{ BitField_bool_5_1::base_kMask_1b288 }>((*this).flags_)
            && ScopeInfo::IsDebugEvaluateScope((*this).scope_info_.internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn DeserializeScopeChain_Isolate(
        isolate: *mut Isolate,
        zone: *mut Zone,
        mut scope_info: internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject>,
        script_scope: *mut DeclarationScope,
        ast_value_factory: *mut AstValueFactory,
        deserialization_mode: Scope_DeserializationMode,
        mut script: internal_Tagged_c3d49<Script, Tagged_HeapObject>,
        mut eval_outer_info: internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject>,
        parse_info: *mut ParseInfo,
    ) -> *mut Self {
        rt::check!(
            !(!parse_info.is_null() && (*ParseInfo::flags(parse_info)).is_toplevel())
                || (*ParseInfo::flags(parse_info)).is_eval(),
            V8_Fatal,
            c"parse_info != nullptr && parse_info->flags().is_toplevel() implies parse_info->flags().is_eval()"
        );
        // Reconstruct the outer scope chain from a closure's context chain.
        let mut current_scope: *mut Self = std::ptr::null_mut::<Self>();
        let mut innermost_scope: *mut Self = std::ptr::null_mut::<Self>();
        let mut outer_scope: *mut Self = std::ptr::null_mut::<Self>();
        let mut has_debug_evaluate_scope = false;
        while !scope_info.base.is_null() {
            if scope_info.base.base.op_eq::<1>(eval_outer_info.base.base) {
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
                let eval_scope = Zone::New_DeclarationScope_ScopeType(
                    zone,
                    zone,
                    EVAL_SCOPE,
                    ast_value_factory,
                    FactoryBase::<Factory>::internal_empty_scope_info_362dc(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
                let position = Script::eval_from_position(script.op_arrow());
                Self::set_start_position(eval_scope as *mut Self, position);
                Self::set_end_position(eval_scope as *mut Self, position);
                DeclarationScope::set_eval_position(eval_scope, position);
                if !current_scope.is_null() {
                    Self::set_private_name_lookup_skips_outer_class(
                        eval_scope as *mut Self,
                        Self::private_name_lookup_skips_outer_class(current_scope),
                    );
                    Self::set_private_name_lookup_skips_outer_class(current_scope, false);
                    Self::AddInnerScope(eval_scope as *mut Self, current_scope);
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
                if Script::has_eval_from_shared(script.op_arrow()) {
                    script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                        SharedFunctionInfo::script(Script::eval_from_shared(script.op_arrow()).op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    );
                    eval_outer_info = if Script::has_eval_from_scope_info(script.op_arrow()) {
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<ScopeInfo>(
                            Script::eval_from_scope_info(script.op_arrow()),
                            SourceLocation::CurrentIfDebug(),
                        )
                    } else {
                        internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::new()
                    };
                } else {
                    script = internal_Tagged_c3d49::<Script, Tagged_HeapObject>::new();
                    eval_outer_info = internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::new();
                }
                continue;
            }
            if ScopeInfo::scope_type(scope_info.op_arrow()) == FUNCTION_SCOPE {
                outer_scope = Zone::New_DeclarationScope_ScopeType(
                    zone,
                    zone,
                    FUNCTION_SCOPE,
                    ast_value_factory,
                    internal_handle_T_Isolate_ptr_72_3c72b::<ScopeInfo>(scope_info, isolate),
                ) as *mut Self;
            } else if ScopeInfo::scope_type(scope_info.op_arrow()) == CLASS_SCOPE {
                outer_scope = Zone::New_ClassScope_Isolate_ptr(
                    zone,
                    isolate,
                    zone,
                    ast_value_factory,
                    internal_handle_T_Isolate_ptr_72_3c72b::<ScopeInfo>(scope_info, isolate),
                ) as *mut Self;
            } else if ScopeInfo::scope_type(scope_info.op_arrow()) == BLOCK_SCOPE {
                if ScopeInfo::is_declaration_scope(scope_info.op_arrow()) {
                    outer_scope = Zone::New_DeclarationScope_ScopeType(
                        zone,
                        zone,
                        BLOCK_SCOPE,
                        ast_value_factory,
                        internal_handle_T_Isolate_ptr_72_3c72b::<ScopeInfo>(scope_info, isolate),
                    ) as *mut Self;
                } else {
                    outer_scope = Zone::New_Scope_ScopeType(
                        zone,
                        zone,
                        BLOCK_SCOPE,
                        ast_value_factory,
                        internal_handle_T_Isolate_ptr_72_3c72b::<ScopeInfo>(scope_info, isolate),
                    );
                }
            } else if ScopeInfo::is_script_scope(scope_info.op_arrow()) {
                // If we reach a script scope, it's the outermost scope. Install the
                // scope info of this script context onto the existing script scope to
                // avoid nesting script scopes.
                if ScopeInfo::scope_type(scope_info.op_arrow()) == REPL_MODE_SCOPE {
                    DeclarationScope::SwitchScriptScopeToREPLMode(script_scope);
                }
                if deserialization_mode == scope_deserialization_mode::kIncludingVariables {
                    DeclarationScope::SetScriptScopeInfo(
                        script_scope,
                        internal_handle_T_Isolate_ptr_72_3c72b::<ScopeInfo>(scope_info, isolate),
                    );
                }
                Self::set_has_context_cells(
                    script_scope as *mut Self,
                    ScopeInfo::HasContextCells(scope_info.op_arrow()),
                );
                Self::set_is_hoisted_in_context(
                    script_scope as *mut Self,
                    ScopeInfo::is_hoisted_in_context(scope_info.op_arrow()),
                );
                (*script_scope).base.num_heap_slots_ = ScopeInfo::ContextLength(scope_info.op_arrow());
                Self::set_start_position(script_scope as *mut Self, ScopeInfo::StartPosition(scope_info.op_arrow()));
                Self::set_end_position(script_scope as *mut Self, ScopeInfo::EndPosition(scope_info.op_arrow()));
                break;
            } else if ScopeInfo::scope_type(scope_info.op_arrow()) == EVAL_SCOPE {
                outer_scope = Zone::New_DeclarationScope_ScopeType(
                    zone,
                    zone,
                    EVAL_SCOPE,
                    ast_value_factory,
                    internal_handle_T_Isolate_ptr_72_3c72b::<ScopeInfo>(scope_info, isolate),
                ) as *mut Self;
                if !script.base.is_null() && Script::has_eval_from_shared(script.op_arrow()) {
                    DeclarationScope::set_eval_position(
                        Self::AsDeclarationScope(outer_scope),
                        Script::eval_from_position(script.op_arrow()),
                    );
                    script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                        SharedFunctionInfo::script(Script::eval_from_shared(script.op_arrow()).op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    );
                    eval_outer_info = if Script::has_eval_from_scope_info(script.op_arrow()) {
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<ScopeInfo>(
                            Script::eval_from_scope_info(script.op_arrow()),
                            SourceLocation::CurrentIfDebug(),
                        )
                    } else {
                        internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::new()
                    };
                } else {
                    script = internal_Tagged_c3d49::<Script, Tagged_HeapObject>::new();
                    eval_outer_info = internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::new();
                }
            } else if ScopeInfo::scope_type(scope_info.op_arrow()) == WITH_SCOPE {
                if ScopeInfo::IsDebugEvaluateScope(scope_info.op_arrow()) {
                    outer_scope = Zone::New_DeclarationScope_ScopeType(
                        zone,
                        zone,
                        FUNCTION_SCOPE,
                        ast_value_factory,
                        internal_handle_T_Isolate_ptr_72_3c72b::<ScopeInfo>(scope_info, isolate),
                    ) as *mut Self;
                    Self::set_is_dynamic_scope(outer_scope, true);
                    has_debug_evaluate_scope = true;
                } else {
                    // For scope analysis, debug-evaluate is equivalent to a with scope.
                    outer_scope = Zone::New_Scope_ScopeType(
                        zone,
                        zone,
                        WITH_SCOPE,
                        ast_value_factory,
                        internal_handle_T_Isolate_ptr_72_3c72b::<ScopeInfo>(scope_info, isolate),
                    );
                }
            } else if ScopeInfo::scope_type(scope_info.op_arrow()) == MODULE_SCOPE {
                outer_scope = Zone::New_ModuleScope(
                    zone,
                    internal_handle_T_Isolate_ptr_72_3c72b::<ScopeInfo>(scope_info, isolate),
                    ast_value_factory,
                ) as *mut Self;
                if !parse_info.is_null() && has_debug_evaluate_scope {
                    ParseInfo::set_has_module_in_scope_chain(parse_info);
                }
            } else {
                let name = ScopeInfo::ContextInlinedLocalName(scope_info.op_arrow(), 0);
                let maybe_assigned = ScopeInfo::ContextLocalMaybeAssignedFlag(scope_info.op_arrow(), 0);
                outer_scope = Zone::New_Scope_AstRawString_ptr(
                    zone,
                    zone,
                    AstValueFactory::GetString(
                        ast_value_factory,
                        name,
                        &rt::scoped(SharedStringAccessGuardIfNeeded::new_Isolate_ptr(isolate)).0,
                    ),
                    maybe_assigned,
                    internal_handle_T_Isolate_ptr_72_3c72b::<ScopeInfo>(scope_info, isolate),
                );
            }
            if deserialization_mode == scope_deserialization_mode::kScopesOnly {
                (*outer_scope).scope_info_ = Handle::<ScopeInfo>::null();
            }
            if !current_scope.is_null() {
                Self::AddInnerScope(outer_scope, current_scope);
            }
            (*outer_scope).num_heap_slots_ = ScopeInfo::ContextLength(scope_info.op_arrow());
            Self::set_start_position(outer_scope, ScopeInfo::StartPosition(scope_info.op_arrow()));
            Self::set_end_position(outer_scope, ScopeInfo::EndPosition(scope_info.op_arrow()));
            current_scope = outer_scope;
            if innermost_scope.is_null() {
                innermost_scope = current_scope;
            }
            scope_info = if ScopeInfo::HasOuterScopeInfo(scope_info.op_arrow()) {
                ScopeInfo::OuterScopeInfo(scope_info.op_arrow())
            } else {
                internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::new()
            };
        }
        if deserialization_mode == scope_deserialization_mode::kIncludingVariables {
            Self::SetScriptScopeInfo_Isolate(isolate, script_scope);
        }
        if innermost_scope.is_null() {
            return script_scope as *mut Self;
        }
        Self::AddInnerScope(script_scope as *mut Self, current_scope);
        innermost_scope
    }

    pub unsafe fn DeserializeScopeChain_LocalIsolate(
        isolate: *mut LocalIsolate,
        zone: *mut Zone,
        mut scope_info: internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject>,
        script_scope: *mut DeclarationScope,
        ast_value_factory: *mut AstValueFactory,
        deserialization_mode: Scope_DeserializationMode,
        mut script: internal_Tagged_c3d49<Script, Tagged_HeapObject>,
        mut eval_outer_info: internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject>,
        parse_info: *mut ParseInfo,
    ) -> *mut Self {
        rt::check!(
            !(!parse_info.is_null() && (*ParseInfo::flags(parse_info)).is_toplevel())
                || (*ParseInfo::flags(parse_info)).is_eval(),
            V8_Fatal,
            c"parse_info != nullptr && parse_info->flags().is_toplevel() implies parse_info->flags().is_eval()"
        );
        // Reconstruct the outer scope chain from a closure's context chain.
        let mut current_scope: *mut Self = std::ptr::null_mut::<Self>();
        let mut innermost_scope: *mut Self = std::ptr::null_mut::<Self>();
        let mut outer_scope: *mut Self = std::ptr::null_mut::<Self>();
        let mut has_debug_evaluate_scope = false;
        while !scope_info.base.is_null() {
            if scope_info.base.base.op_eq::<1>(eval_outer_info.base.base) {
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
                let eval_scope = Zone::New_DeclarationScope_ScopeType(
                    zone,
                    zone,
                    EVAL_SCOPE,
                    ast_value_factory,
                    FactoryBase::<LocalFactory>::internal_empty_scope_info_50272(
                        LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
                    ),
                );
                let position = Script::eval_from_position(script.op_arrow());
                Self::set_start_position(eval_scope as *mut Self, position);
                Self::set_end_position(eval_scope as *mut Self, position);
                DeclarationScope::set_eval_position(eval_scope, position);
                if !current_scope.is_null() {
                    Self::set_private_name_lookup_skips_outer_class(
                        eval_scope as *mut Self,
                        Self::private_name_lookup_skips_outer_class(current_scope),
                    );
                    Self::set_private_name_lookup_skips_outer_class(current_scope, false);
                    Self::AddInnerScope(eval_scope as *mut Self, current_scope);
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
                if Script::has_eval_from_shared(script.op_arrow()) {
                    script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                        SharedFunctionInfo::script(Script::eval_from_shared(script.op_arrow()).op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    );
                    eval_outer_info = if Script::has_eval_from_scope_info(script.op_arrow()) {
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<ScopeInfo>(
                            Script::eval_from_scope_info(script.op_arrow()),
                            SourceLocation::CurrentIfDebug(),
                        )
                    } else {
                        internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::new()
                    };
                } else {
                    script = internal_Tagged_c3d49::<Script, Tagged_HeapObject>::new();
                    eval_outer_info = internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::new();
                }
                continue;
            }
            if ScopeInfo::scope_type(scope_info.op_arrow()) == FUNCTION_SCOPE {
                outer_scope = Zone::New_DeclarationScope_ScopeType(
                    zone,
                    zone,
                    FUNCTION_SCOPE,
                    ast_value_factory,
                    handle_T_LocalIsolate_ptr_77::<ScopeInfo>(scope_info, isolate),
                ) as *mut Self;
            } else if ScopeInfo::scope_type(scope_info.op_arrow()) == CLASS_SCOPE {
                outer_scope = Zone::New_ClassScope_LocalIsolate_ptr(
                    zone,
                    isolate,
                    zone,
                    ast_value_factory,
                    handle_T_LocalIsolate_ptr_77::<ScopeInfo>(scope_info, isolate),
                ) as *mut Self;
            } else if ScopeInfo::scope_type(scope_info.op_arrow()) == BLOCK_SCOPE {
                if ScopeInfo::is_declaration_scope(scope_info.op_arrow()) {
                    outer_scope = Zone::New_DeclarationScope_ScopeType(
                        zone,
                        zone,
                        BLOCK_SCOPE,
                        ast_value_factory,
                        handle_T_LocalIsolate_ptr_77::<ScopeInfo>(scope_info, isolate),
                    ) as *mut Self;
                } else {
                    outer_scope = Zone::New_Scope_ScopeType(
                        zone,
                        zone,
                        BLOCK_SCOPE,
                        ast_value_factory,
                        handle_T_LocalIsolate_ptr_77::<ScopeInfo>(scope_info, isolate),
                    );
                }
            } else if ScopeInfo::is_script_scope(scope_info.op_arrow()) {
                // If we reach a script scope, it's the outermost scope. Install the
                // scope info of this script context onto the existing script scope to
                // avoid nesting script scopes.
                if ScopeInfo::scope_type(scope_info.op_arrow()) == REPL_MODE_SCOPE {
                    DeclarationScope::SwitchScriptScopeToREPLMode(script_scope);
                }
                if deserialization_mode == scope_deserialization_mode::kIncludingVariables {
                    DeclarationScope::SetScriptScopeInfo(
                        script_scope,
                        handle_T_LocalIsolate_ptr_77::<ScopeInfo>(scope_info, isolate),
                    );
                }
                Self::set_has_context_cells(
                    script_scope as *mut Self,
                    ScopeInfo::HasContextCells(scope_info.op_arrow()),
                );
                Self::set_is_hoisted_in_context(
                    script_scope as *mut Self,
                    ScopeInfo::is_hoisted_in_context(scope_info.op_arrow()),
                );
                (*script_scope).base.num_heap_slots_ = ScopeInfo::ContextLength(scope_info.op_arrow());
                Self::set_start_position(script_scope as *mut Self, ScopeInfo::StartPosition(scope_info.op_arrow()));
                Self::set_end_position(script_scope as *mut Self, ScopeInfo::EndPosition(scope_info.op_arrow()));
                break;
            } else if ScopeInfo::scope_type(scope_info.op_arrow()) == EVAL_SCOPE {
                outer_scope = Zone::New_DeclarationScope_ScopeType(
                    zone,
                    zone,
                    EVAL_SCOPE,
                    ast_value_factory,
                    handle_T_LocalIsolate_ptr_77::<ScopeInfo>(scope_info, isolate),
                ) as *mut Self;
                if !script.base.is_null() && Script::has_eval_from_shared(script.op_arrow()) {
                    DeclarationScope::set_eval_position(
                        Self::AsDeclarationScope(outer_scope),
                        Script::eval_from_position(script.op_arrow()),
                    );
                    script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                        SharedFunctionInfo::script(Script::eval_from_shared(script.op_arrow()).op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    );
                    eval_outer_info = if Script::has_eval_from_scope_info(script.op_arrow()) {
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<ScopeInfo>(
                            Script::eval_from_scope_info(script.op_arrow()),
                            SourceLocation::CurrentIfDebug(),
                        )
                    } else {
                        internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::new()
                    };
                } else {
                    script = internal_Tagged_c3d49::<Script, Tagged_HeapObject>::new();
                    eval_outer_info = internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::new();
                }
            } else if ScopeInfo::scope_type(scope_info.op_arrow()) == WITH_SCOPE {
                if ScopeInfo::IsDebugEvaluateScope(scope_info.op_arrow()) {
                    outer_scope = Zone::New_DeclarationScope_ScopeType(
                        zone,
                        zone,
                        FUNCTION_SCOPE,
                        ast_value_factory,
                        handle_T_LocalIsolate_ptr_77::<ScopeInfo>(scope_info, isolate),
                    ) as *mut Self;
                    Self::set_is_dynamic_scope(outer_scope, true);
                    has_debug_evaluate_scope = true;
                } else {
                    // For scope analysis, debug-evaluate is equivalent to a with scope.
                    outer_scope = Zone::New_Scope_ScopeType(
                        zone,
                        zone,
                        WITH_SCOPE,
                        ast_value_factory,
                        handle_T_LocalIsolate_ptr_77::<ScopeInfo>(scope_info, isolate),
                    );
                }
            } else if ScopeInfo::scope_type(scope_info.op_arrow()) == MODULE_SCOPE {
                outer_scope = Zone::New_ModuleScope(
                    zone,
                    handle_T_LocalIsolate_ptr_77::<ScopeInfo>(scope_info, isolate),
                    ast_value_factory,
                ) as *mut Self;
                if !parse_info.is_null() && has_debug_evaluate_scope {
                    ParseInfo::set_has_module_in_scope_chain(parse_info);
                }
            } else {
                let name = ScopeInfo::ContextInlinedLocalName(scope_info.op_arrow(), 0);
                let maybe_assigned = ScopeInfo::ContextLocalMaybeAssignedFlag(scope_info.op_arrow(), 0);
                {
                    rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
                    SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(t_1.p(), isolate);
                    outer_scope = Zone::New_Scope_AstRawString_ptr(
                        zone,
                        zone,
                        AstValueFactory::GetString(ast_value_factory, name, t_1.live()),
                        maybe_assigned,
                        handle_T_LocalIsolate_ptr_77::<ScopeInfo>(scope_info, isolate),
                    );
                }
            }
            if deserialization_mode == scope_deserialization_mode::kScopesOnly {
                (*outer_scope).scope_info_ = Handle::<ScopeInfo>::null();
            }
            if !current_scope.is_null() {
                Self::AddInnerScope(outer_scope, current_scope);
            }
            (*outer_scope).num_heap_slots_ = ScopeInfo::ContextLength(scope_info.op_arrow());
            Self::set_start_position(outer_scope, ScopeInfo::StartPosition(scope_info.op_arrow()));
            Self::set_end_position(outer_scope, ScopeInfo::EndPosition(scope_info.op_arrow()));
            current_scope = outer_scope;
            if innermost_scope.is_null() {
                innermost_scope = current_scope;
            }
            scope_info = if ScopeInfo::HasOuterScopeInfo(scope_info.op_arrow()) {
                ScopeInfo::OuterScopeInfo(scope_info.op_arrow())
            } else {
                internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::new()
            };
        }
        if deserialization_mode == scope_deserialization_mode::kIncludingVariables {
            Self::SetScriptScopeInfo_LocalIsolate(isolate, script_scope);
        }
        if innermost_scope.is_null() {
            return script_scope as *mut Self;
        }
        Self::AddInnerScope(script_scope as *mut Self, current_scope);
        innermost_scope
    }

    pub unsafe fn SetScriptScopeInfo_Isolate(isolate: *mut Isolate, script_scope: *mut DeclarationScope) {
        if (*script_scope).base.scope_info_.base.is_null() {
            DeclarationScope::SetScriptScopeInfo(
                script_scope,
                FactoryBase::<Factory>::internal_global_this_binding_scope_info_9a825(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
    }

    pub unsafe fn SetScriptScopeInfo_LocalIsolate(isolate: *mut LocalIsolate, script_scope: *mut DeclarationScope) {
        if (*script_scope).base.scope_info_.base.is_null() {
            DeclarationScope::SetScriptScopeInfo(
                script_scope,
                FactoryBase::<LocalFactory>::internal_global_this_binding_scope_info_f33eb(LocalIsolate::factory(
                    isolate,
                )
                    as *mut FactoryBase<LocalFactory>),
            );
        }
    }

    pub unsafe fn AsDeclarationScope(this: *mut Self) -> *mut DeclarationScope {
        // Here and below: if an attacker corrupts the in-sandox SFI::unique_id or
        // fields of a Script object, we can get confused about which type of scope
        // we're operating on. These CHECKs defend against that.
        rt::check!(Self::is_declaration_scope(this), V8_Fatal, c"is_declaration_scope()");
        this as *mut DeclarationScope
    }

    pub unsafe fn AsDeclarationScope_const(this: *const Self) -> *const DeclarationScope {
        rt::check!(Self::is_declaration_scope(this), V8_Fatal, c"is_declaration_scope()");
        this as *const DeclarationScope
    }

    pub unsafe fn AsModuleScope(this: *mut Self) -> *mut ModuleScope {
        rt::check!(Self::is_module_scope(this), V8_Fatal, c"is_module_scope()");
        this as *mut ModuleScope
    }

    pub unsafe fn AsModuleScope_const(this: *const Self) -> *const ModuleScope {
        rt::check!(Self::is_module_scope(this), V8_Fatal, c"is_module_scope()");
        this as *const ModuleScope
    }

    pub unsafe fn AsClassScope(this: *mut Self) -> *mut ClassScope {
        rt::check!(Self::is_class_scope(this), V8_Fatal, c"is_class_scope()");
        this as *mut ClassScope
    }

    pub unsafe fn AsClassScope_const(this: *const Self) -> *const ClassScope {
        rt::check!(Self::is_class_scope(this), V8_Fatal, c"is_class_scope()");
        this as *const ClassScope
    }
}

impl DeclarationScope {
    pub unsafe fn DeclareSloppyBlockFunction(
        this: *mut Self,
        sloppy_block_function: *mut SloppyBlockFunctionStatement,
    ) {
        ThreadedListBase_7bb2::Add_SloppyBlockFunctionStatement_ptr(
            &raw mut (*this).sloppy_block_functions_,
            sloppy_block_function,
        );
    }
}

/// Whether {var}, a binding in {scope}, conflicts with a var declaration of the
/// same name in {scope} or an inner scope. Besides lexical bindings, this is the
/// case for the implicit 'arguments' binding in the parameter scope of a
/// function with non-simple parameters: it has kVar mode, but var declarations
/// in direct eval inside parameter initializers conflict with it.
pub unsafe fn ConflictsWithVarDeclaration(scope: *mut Scope, var: *mut Variable) -> bool {
    if IsLexicalVariableMode(Variable::mode(var)) {
        return true;
    }
    if Variable::mode(var) == variable_mode::kVar
        && Scope::is_function_scope(scope)
        && !DeclarationScope::has_simple_parameters(Scope::AsDeclarationScope(scope))
    {
        // Formal parameters were made lexical by MakeParametersNonSimple and
        // body-level vars live in the inner var block scope.
        return true;
    }
    false
}

impl DeclarationScope {
    /// Go through sloppy_block_functions_ and hoist those (into this scope)
    /// which should be hoisted.
    pub unsafe fn HoistSloppyBlockFunctions(this: *mut Self, factory: *mut AstNodeFactory) {
        if ThreadedListBase_7bb2::is_empty(&raw const (*this).sloppy_block_functions_) {
            return;
        }
        // In case of complex parameters the current scope is the body scope and the
        // parameters are stored in the outer scope.
        let parameter_scope: *mut Scope =
            if Scope::HasSimpleParameters(this as *mut Scope) { this as *mut Scope } else { (*this).base.outer_scope_ };
        let decl_scope = Scope::GetNonEvalDeclarationScope(this as *mut Scope);
        let outer_scope = Scope::outer_scope(decl_scope as *const Scope);
        // For each variable which is used as a function declaration in a sloppy
        // block,
        let mut begin_1 = ThreadedListBase_7bb2::base_begin_1acd5(&raw mut (*this).sloppy_block_functions_);
        let end_1 = ThreadedListBase_7bb2::end(&raw mut (*this).sloppy_block_functions_);
        while !begin_1.op_eq(end_1) {
            'next: {
                let sloppy_block_function = *ThreadedListBase_7bb2_Iterator_::op_deref(&raw mut begin_1);
                let name = SloppyBlockFunctionStatement::name(sloppy_block_function);
                // If the variable wouldn't conflict with a lexical declaration
                // or parameter,

                // Check if there's a conflict with a parameter.
                let maybe_parameter = Scope::LookupLocal(parameter_scope, name);
                if !maybe_parameter.is_null() && Variable::is_parameter(maybe_parameter) {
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
                    let mut var = Scope::LookupInScopeOrScopeInfo(query_scope, name, query_scope);
                    if !var.is_null()
                        && ConflictsWithVarDeclaration(query_scope, var)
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
                    let pos = (*sloppy_block_function).base.base.position();
                    let mut ok = true;
                    let mut was_added = false;
                    let declaration = AstNodeFactory::NewVariableDeclaration(factory, pos);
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
                    var = Scope::DeclareVariable(
                        this as *mut Scope,
                        declaration as *mut Declaration,
                        name,
                        pos,
                        variable_mode::kVar,
                        NORMAL_VARIABLE,
                        Variable::DefaultInitializationFlag(variable_mode::kVar),
                        &raw mut was_added,
                        std::ptr::null_mut::<bool>(),
                        &raw mut ok,
                    );
                    let source = AstNodeFactory::NewVariableProxy(
                        factory,
                        SloppyBlockFunctionStatement::var(sloppy_block_function),
                        kNoSourcePosition,
                    );
                    let target = AstNodeFactory::NewVariableProxy(factory, var, kNoSourcePosition);
                    let assignment = AstNodeFactory::NewAssignment(
                        factory,
                        SloppyBlockFunctionStatement::init(sloppy_block_function),
                        target as *mut Expression,
                        source as *mut Expression,
                        pos,
                    );
                    Assignment::set_lookup_hoisting_mode(assignment, lookup_hoisting_mode::kLegacySloppy);
                    let statement = AstNodeFactory::NewExpressionStatement(factory, assignment as *mut Expression, pos)
                        as *mut Statement;
                    SloppyBlockFunctionStatement::set_statement(sloppy_block_function, statement);
                } else {
                    let mut was_added = false;
                    var = Scope::DeclareVariableName(
                        this as *mut Scope,
                        name,
                        variable_mode::kVar,
                        &raw mut was_added,
                        NORMAL_VARIABLE,
                    );
                }
                if SloppyBlockFunctionStatement::init(sloppy_block_function) == Token::kAssign {
                    Variable::SetMaybeAssigned(var);
                }
            }
            ThreadedListBase_7bb2_Iterator_::base_op_inc_7ca80(&raw mut begin_1);
        }
    }

    /// Compute top scope and allocate variables. For lazy compilation the top
    /// scope only contains the single lazily compiled function, so this
    /// doesn't re-allocate variables repeatedly.
    ///
    /// Returns false if private names can not be resolved and
    /// ParseInfo's pending_error_handler will be populated with an
    /// error. Otherwise, returns true.
    pub unsafe fn Analyze(info: *mut ParseInfo) -> bool {
        let scope = FunctionLiteral::scope(ParseInfo::literal(info));
        let mut allow_deref = optional_AllowHandleDereference::__Cr_new_0c043();
        if Scope::is_eval_scope(scope as *const Scope) && is_sloppy(Scope::language_mode(scope as *const Scope)) {
            let mut factory = AstNodeFactory::new(ParseInfo::ast_value_factory(info), ParseInfo::zone(info));
            Self::HoistSloppyBlockFunctions(scope, &raw mut factory);
            Scope::RemoveDynamic(scope as *mut Scope);
        }
        // We are compiling one of four cases:
        // 1) top-level code,
        // 2) a function/eval/module on the top-level
        // 4) a class member initializer function scope
        // 3) 4 function/eval in a scope that was already resolved.
        // The outer scope is never lazy.
        Self::set_should_eager_compile(scope);
        if Scope::must_use_preparsed_scope_data(scope as *const Scope) {
            optional_AllowHandleDereference::__Cr_emplace_0_467_7c8f6(&raw mut allow_deref);
            let this_1 = ParseInfo::consumed_preparse_data(info);
            ((**(this_1 as *const *const ConsumedPreparseData_vtable)).RestoreScopeAllocationData)(
                this_1,
                scope,
                ParseInfo::ast_value_factory(info),
                ParseInfo::zone(info),
            );
        }
        if !Self::AllocateVariables(scope, info) {
            return false;
        }
        Scope::RewriteReplGlobalVariables(scope as *mut Scope);
        true
    }

    pub unsafe fn DeclareThis(this: *mut Self, ast_value_factory: *mut AstValueFactory) {
        let derived_constructor = IsDerivedConstructor((*this).function_kind_);
        (*this).receiver_ = Zone::internal_New_T_102_41a51::<Variable>(
            Scope::zone(this as *const Scope),
            Variable::new(
                this as *mut Scope,
                AstValueFactory::this_string(ast_value_factory),
                if derived_constructor { variable_mode::kConst } else { variable_mode::kVar },
                THIS_VARIABLE,
                if derived_constructor { kNeedsInitialization } else { kCreatedInitialized },
                kNotAssigned,
                is_static_flag::kNotStatic,
            ),
        );
        // Derived constructors have hole checks when calling super. Mark the 'this'
        // variable as having hole initialization forced so that TDZ elision analysis
        // applies and numbers the variable.
        if derived_constructor {
            Variable::ForceHoleInitialization((*this).receiver_, Variable::kHasHoleCheckUseInUnknownScope);
        }
        ThreadedListBase_Variable_EmptyBase::Add_Variable_ptr(&raw mut (*this).base.locals_, (*this).receiver_);
    }

    pub unsafe fn DeclareArguments(this: *mut Self, ast_value_factory: *mut AstValueFactory) {
        // Because when arguments_ is not nullptr, we already declared
        // "arguments exotic object" to add it into parameters before
        // impl()->InsertShadowingVarBindingInitializers, so here
        // only declare "arguments exotic object" when arguments_
        // is nullptr
        if !(*this).arguments_.is_null() {
            return;
        }
        // Declare 'arguments' variable which exists in all non arrow functions.  Note
        // that it might never be accessed, in which case it won't be allocated during
        // variable allocation.
        let mut was_added = false;
        (*this).arguments_ = Scope::Declare(
            this as *mut Scope,
            Scope::zone(this as *const Scope),
            AstValueFactory::arguments_string(ast_value_factory),
            variable_mode::kVar,
            NORMAL_VARIABLE,
            kCreatedInitialized,
            kNotAssigned,
            &raw mut was_added,
        );
        // According to https://tc39.es/ecma262/#sec-functiondeclarationinstantiation
        // step 18 we should set argumentsObjectNeeded to false if has lexical
        // declared arguments only when hasParameterExpressions is false
        if !was_added {
            if IsLexicalVariableMode(Variable::mode((*this).arguments_)) && Self::has_simple_parameters(this) {
                // Check if there's lexically declared variable named arguments to avoid
                // redeclaration. See
                // https://tc39.es/ecma262/#sec-functiondeclarationinstantiation, step 20.
                (*this).arguments_ = std::ptr::null_mut::<Variable>();
            } else {
                Variable::SetMaybeAssigned((*this).arguments_);
            }
        }
    }

    pub unsafe fn DeclareDefaultFunctionVariables(this: *mut Self, ast_value_factory: *mut AstValueFactory) {
        Self::DeclareThis(this, ast_value_factory);
        let mut was_added = false;
        (*this).new_target_ = Scope::Declare(
            this as *mut Scope,
            Scope::zone(this as *const Scope),
            AstValueFactory::dot_new_target_string(ast_value_factory),
            variable_mode::kConst,
            NORMAL_VARIABLE,
            kCreatedInitialized,
            kNotAssigned,
            &raw mut was_added,
        );
        if IsConciseMethod((*this).function_kind_)
            || IsClassConstructor((*this).function_kind_)
            || IsAccessorFunction((*this).function_kind_)
        {
            (*Self::EnsureRareData(this)).this_function = Scope::Declare(
                this as *mut Scope,
                Scope::zone(this as *const Scope),
                AstValueFactory::dot_this_function_string(ast_value_factory),
                variable_mode::kConst,
                NORMAL_VARIABLE,
                kCreatedInitialized,
                kNotAssigned,
                &raw mut was_added,
            );
        }
    }

    /// Declare the function variable for a function literal. This variable
    /// is in an intermediate scope between this function scope and the
    /// outer scope. Only possible for function scopes; at most one variable.
    ///
    /// This function needs to be called after all other variables have been
    /// declared in the scope. It will add a variable for {name} to {variables_};
    /// either the function variable itself, or a non-local in case the function
    /// calls sloppy eval.
    pub unsafe fn DeclareFunctionVar(
        this: *mut Self,
        name: *const AstRawString,
        mut cache: *mut Scope,
    ) -> *mut Variable {
        if cache.is_null() {
            cache = this as *mut Scope;
        }
        if (*this).function_.is_null() {
            let kind: VariableKind = if is_sloppy(Scope::language_mode(this as *const Scope)) {
                SLOPPY_FUNCTION_NAME_VARIABLE
            } else {
                NORMAL_VARIABLE
            };
            (*this).function_ = Zone::internal_New_T_102_41a51::<Variable>(
                Scope::zone(this as *const Scope),
                Variable::new(
                    this as *mut Scope,
                    name,
                    variable_mode::kConst,
                    kind,
                    kCreatedInitialized,
                    kNotAssigned,
                    is_static_flag::kNotStatic,
                ),
            );
        }
        if Self::sloppy_eval_can_extend_vars(this) {
            Scope::NonLocal(cache, name, variable_mode::kDynamic);
        } else {
            VariableMap::Add(&raw mut (*cache).variables_, (*this).function_);
        }
        (*this).function_
    }

    /// Declare some special internal variables which must be accessible to
    /// Ignition without ScopeInfo.
    pub unsafe fn DeclareGeneratorObjectVar(this: *mut Self, name: *const AstRawString) -> *mut Variable {
        let v_1 = Scope::NewTemporary_MaybeAssignedFlag(this as *mut Scope, name, kNotAssigned);
        let p_2 = &raw mut (*Self::EnsureRareData(this)).generator_object;
        *p_2 = v_1;
        let result = *p_2;
        Variable::set_is_used(result);
        result
    }
}

impl Scope {
    /// Checks if the block scope is redundant, i.e. it does not contain any
    /// block scoped declarations. In that case it is removed from the scope
    /// tree and its children are reparented.
    pub unsafe fn FinalizeBlockScope(this: *mut Self) -> *mut Self {
        if TemplateHashMapImpl_void_ptr_3292::base_occupancy_const_bf17b(&raw const (*this).variables_.base.base) > 0
            || (Self::is_declaration_scope(this)
                && DeclarationScope::sloppy_eval_can_extend_vars(Self::AsDeclarationScope(this)))
        {
            return this;
        }
        // Remove this scope from outer scope.
        Self::RemoveInnerScope(Self::outer_scope(this), this);
        // Reparent inner scopes.
        if !(*this).inner_scope_.is_null() {
            let mut scope = (*this).inner_scope_;
            loop {
                (*scope).outer_scope_ = Self::outer_scope(this);
                if Self::private_name_lookup_skips_outer_class(this) {
                    Self::set_private_name_lookup_skips_outer_class(scope, true);
                    DeclarationScope::RecordNeedsPrivateNameContextChainRecalc(Self::GetClosureScope(scope));
                }
                if Self::is_function_scope(scope) {
                    Self::set_is_hoisted_in_context(scope, false);
                }
                if (*scope).sibling_.is_null() {
                    break;
                }
                scope = (*scope).sibling_;
            }
            (*scope).sibling_ = (*Self::outer_scope(this)).inner_scope_;
            (*Self::outer_scope(this)).inner_scope_ = (*this).inner_scope_;
            (*this).inner_scope_ = std::ptr::null_mut::<Self>();
        }
        // Move unresolved variables
        if !ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::is_empty(
            &raw const (*this).unresolved_list_,
        ) {
            ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::Append(
                &raw mut (*Self::outer_scope(this)).unresolved_list_,
                &raw mut (*this).unresolved_list_,
            );
            ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::Clear(&raw mut (*this).unresolved_list_);
        }
        if Self::inner_scope_calls_eval(this) {
            Self::set_inner_scope_calls_eval(Self::outer_scope(this), true);
        }
        // No need to propagate sloppy_eval_can_extend_vars_, since if it was relevant
        // to this scope we would have had to bail out at the top.
        // This block does not need a context.
        std::ptr::null_mut::<Self>()
    }
}

impl DeclarationScope {
    /// Adds a local variable in this scope's locals list. This is for adjusting
    /// the scope of temporaries and do-expression vars when desugaring parameter
    /// initializers.
    pub unsafe fn AddLocal(this: *mut Self, var: *mut Variable) {
        // Temporaries are only placed in ClosureScopes.
        ThreadedListBase_Variable_EmptyBase::Add_Variable_ptr(&raw mut (*this).base.locals_, var);
    }
}

impl Scope_Snapshot {
    pub unsafe fn Reparent(this: *mut Self, new_parent: *mut DeclarationScope) {
        let mut inner_scope = (*new_parent).base.sibling_;
        if inner_scope != (*this).top_inner_scope_ {
            while Scope::sibling(inner_scope) != (*this).top_inner_scope_ {
                (*inner_scope).outer_scope_ = new_parent as *mut Scope;
                Scope::set_private_name_lookup_skips_outer_class(inner_scope, false);
                if Scope::inner_scope_calls_eval(inner_scope) {
                    Scope::set_inner_scope_calls_eval(new_parent as *mut Scope, true);
                }
                inner_scope = Scope::sibling(inner_scope);
            }
            (*inner_scope).outer_scope_ = new_parent as *mut Scope;
            Scope::set_private_name_lookup_skips_outer_class(inner_scope, false);
            if Scope::inner_scope_calls_eval(inner_scope) {
                Scope::set_inner_scope_calls_eval(new_parent as *mut Scope, true);
            }
            (*new_parent).base.inner_scope_ = (*new_parent).base.sibling_;
            (*inner_scope).sibling_ = std::ptr::null_mut::<Scope>();
            // Reset the sibling rather than the inner_scope_ since we
            // want to keep new_parent there.
            (*new_parent).base.sibling_ = (*this).top_inner_scope_;
        }
        ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::MoveTail(
            &raw mut (*new_parent).base.unresolved_list_,
            &raw mut (*(*this).outer_scope_).unresolved_list_,
            (*this).top_unresolved_,
        );
        // Move temporaries allocated for complex parameter initializers.
        let outer_closure = Scope::GetClosureScope((*this).outer_scope_);
        let mut it = (*this).top_local_;
        while !{
            let a_1 = ThreadedListBase_Variable_EmptyBase::end(Scope::locals(outer_closure as *mut Scope));
            it.op_eq(a_1)
        } {
            let local = *ThreadedListBase_Variable_EmptyBase_Iterator_::op_deref(&raw mut it);
            Variable::set_scope(local, new_parent as *mut Scope);
            ThreadedListBase_Variable_EmptyBase_Iterator_::base_op_inc_b3c1c(&raw mut it);
        }
        ThreadedListBase_Variable_EmptyBase::MoveTail(
            &raw mut (*new_parent).base.locals_,
            Scope::locals(outer_closure as *mut Scope),
            (*this).top_local_,
        );
        ThreadedListBase_Variable_EmptyBase::Rewind(&raw mut (*outer_closure).base.locals_, (*this).top_local_);
        // Move eval calls since Snapshot's creation into new_parent.
        if Scope::calls_eval((*this).outer_scope_) {
            Scope::RecordEvalCall(new_parent as *mut Scope);
            Scope::set_calls_eval((*this).outer_scope_, false);
            Scope::set_calls_eval((*this).declaration_scope_, false);
            Scope::set_sloppy_eval_can_extend_vars((*this).declaration_scope_, false);
            Scope::set_is_dynamic_scope((*this).declaration_scope_, false);
        }
    }
}

impl Scope {
    pub unsafe fn LookupInScopeInfo(this: *mut Self, name: *const AstRawString, cache: *mut Self) -> *mut Variable {
        let tagged_name = internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<
            InternalizedString,
        >(AstRawString::string(name).internal_op_deref_const_a21ff());
        let scope_info = (*this).scope_info_.internal_op_deref_const_a21ff();
        // The Scope is backed up by ScopeInfo. This means it cannot operate in a
        // heap-independent mode, and all strings must be internalized immediately. So
        // it's ok to get the Handle<String> here.
        let mut lookup_result = rt::room!(VariableLookupResult);
        lookup_result.initializer_position = kNoSourcePosition;
        let mut location = CONTEXT;
        let mut index = ScopeInfo::ContextSlotIndex_VariableLookupResult_ptr(
            scope_info.op_arrow(),
            tagged_name,
            &raw mut lookup_result,
        );
        let mut found = index >= 0;
        if !found && Self::is_module_scope(this) {
            location = MODULE;
            index = ScopeInfo::ModuleIndex(
                scope_info.op_arrow(),
                tagged_name,
                &raw mut lookup_result.mode,
                &raw mut lookup_result.init_flag,
                &raw mut lookup_result.maybe_assigned_flag,
                &raw mut lookup_result.initializer_position,
            );
            found = index != 0;
        }
        if !found {
            index = ScopeInfo::FunctionContextSlotIndex_Tagged_String_(scope_info.op_arrow(), tagged_name);
            if index < 0 {
                // Nowhere found.
                return std::ptr::null_mut::<Variable>();
            }
            let var = DeclarationScope::DeclareFunctionVar(Self::AsDeclarationScope(this), name, cache);
            Variable::AllocateTo(var, CONTEXT, index);
            return VariableMap::Lookup(&raw mut (*cache).variables_, name);
        }
        if !Self::is_module_scope(this) {}
        if Self::is_class_scope(this) && ScopeInfo::HasSavedClassVariable(scope_info.op_arrow()) {
            let mut class_name = internal_Tagged_c3d49::<String_, Tagged_HeapObject>::new();
            let mut class_index: i32 = 0;
            let mut t_2 = ScopeInfo::SavedClassVariable(scope_info.op_arrow());
            tuple_Tagged_String__ref_i32_ref::op_assign_Tagged_String__i32_0(
                &mut tie_Tagged_String__i32(&raw mut class_name, &raw mut class_index),
                &raw mut t_2,
            );
            if class_name.base.base.op_eq::<1>(tagged_name.base.base) {
                VariableMap::Add(&raw mut (*cache).variables_, ClassScope::class_variable(Self::AsClassScope(this)));
                return ClassScope::class_variable(Self::AsClassScope(this));
            }
        }
        let mut was_added = false;
        let var = VariableMap::Declare(
            &raw mut (*cache).variables_,
            Self::zone(this),
            this,
            name,
            lookup_result.mode,
            NORMAL_VARIABLE,
            lookup_result.init_flag,
            lookup_result.maybe_assigned_flag,
            is_static_flag::kNotStatic,
            &raw mut was_added,
        );
        Variable::AllocateTo(var, location, index);
        Variable::set_initializer_position(var, lookup_result.initializer_position);
        var
    }
}

impl DeclarationScope {
    /// Declare a parameter in this scope.  When there are duplicated
    /// parameters the rightmost one 'wins'.  However, the implementation
    /// expects all parameters to be declared and from left to right.
    pub unsafe fn DeclareParameter(
        this: *mut Self,
        name: *const AstRawString,
        mode: VariableMode,
        is_optional: bool,
        is_rest: bool,
        ast_value_factory: *mut AstValueFactory,
        position: i32,
    ) -> *mut Variable {
        let var: *mut Variable = if mode == variable_mode::kTemporary {
            Scope::NewTemporary(this as *mut Scope, name)
        } else {
            Scope::LookupLocal(this as *mut Scope, name)
        };
        Self::set_has_rest(this, is_rest);
        Variable::set_initializer_position(var, position);
        ZoneList::<*mut Variable>::internal_Add_T_Zone_ptr_6ae47(
            &raw mut (*this).params_,
            var,
            Scope::zone(this as *const Scope),
        );
        if !is_rest {
            (*this).num_parameters_ = (*this).num_parameters_.wrapping_add(1);
        }
        if name == AstValueFactory::arguments_string(ast_value_factory) {
            Self::set_has_arguments_parameter(this, true);
        }
        var
    }

    /// Makes sure that num_parameters_ and has_rest is correct for the preparser.
    pub unsafe fn RecordParameter(this: *mut Self, is_rest: bool) {
        Self::set_has_rest(this, is_rest);
        if !is_rest {
            (*this).num_parameters_ = (*this).num_parameters_.wrapping_add(1);
        }
    }
}

impl Scope {
    /// Declare a local variable in this scope. If the variable has been
    /// declared before, the previously declared variable is returned.
    pub unsafe fn DeclareLocal(
        this: *mut Self,
        name: *const AstRawString,
        mode: VariableMode,
        kind: VariableKind,
        was_added: *mut bool,
        init_flag: InitializationFlag,
    ) -> *mut Variable {
        // Private methods should be declared with ClassScope::DeclarePrivateName()
        // This function handles VariableMode::kVar, VariableMode::kLet,
        // VariableMode::kConst, VariableMode::kUsing, and VariableMode::kAwaitUsing
        // modes. VariableMode::kDynamic variables are introduced during variable
        // allocation, and VariableMode::kTemporary variables are allocated via
        // NewTemporary().
        let var = Self::Declare(this, Self::zone(this), name, mode, kind, init_flag, kNotAssigned, was_added);
        var
    }

    pub unsafe fn DeclareVariable(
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
        // Private methods should be declared with ClassScope::DeclarePrivateName()
        if mode == variable_mode::kVar && !Self::is_declaration_scope(this) {
            return Self::DeclareVariable(
                Self::GetDeclarationScope(this) as *mut Self,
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
        let mut var = Self::LookupLocal(this, name);
        // Declare the variable in the declaration scope.
        *was_added = var.is_null();
        if *was_added {
            if Self::is_eval_scope(this) && is_sloppy(Self::language_mode(this)) && mode == variable_mode::kVar {
                // In a var binding in a sloppy direct eval, pollute the enclosing scope
                // with this new binding by doing the following:
                // The proxy is bound to a lookup variable to force a dynamic declaration
                // using the DeclareEvalVar or DeclareEvalFunction runtime functions.
                var = Self::NonLocal(this, name, variable_mode::kDynamic);
                // Mark the var as used in case anyone outside the eval wants to use it.
                Variable::set_is_used(var);
            } else {
                // Declare the name.
                var = Self::DeclareLocal(this, name, mode, kind, was_added, init);
            }
        } else {
            Variable::SetMaybeAssigned(var);
            if IsLexicalVariableMode(mode) || IsLexicalVariableMode(Variable::mode(var)) {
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
                *ok = Variable::is_sloppy_block_function(var) && kind == SLOPPY_BLOCK_FUNCTION_VARIABLE;
                *sloppy_mode_block_scope_function_redefinition = *ok;
            }
        }
        // We add a declaration node for every declaration. The compiler
        // will only generate code if necessary. In particular, declarations
        // for inner local variables that do not represent functions won't
        // result in any generated code.
        //
        // This will lead to multiple declaration nodes for the
        // same variable if it is declared several times. This is not a
        // semantic issue, but it may be a performance issue since it may
        // lead to repeated DeclareEvalVar or DeclareEvalFunction calls.
        ThreadedListBase_Declaration_EmptyBase::Add_Declaration_ptr(&raw mut (*this).decls_, declaration);
        Declaration::set_var(declaration, var);
        var
    }

    /// Returns nullptr if there was a declaration conflict.
    pub unsafe fn DeclareVariableName(
        this: *mut Self,
        name: *const AstRawString,
        mode: VariableMode,
        was_added: *mut bool,
        kind: VariableKind,
    ) -> *mut Variable {
        // Private methods should be declared with ClassScope::DeclarePrivateName()
        if mode == variable_mode::kVar && !Self::is_declaration_scope(this) {
            return Self::DeclareVariableName(
                Self::GetDeclarationScope(this) as *mut Self,
                name,
                mode,
                was_added,
                kind,
            );
        }
        // Declare the variable in the declaration scope.
        let var = Self::DeclareLocal(this, name, mode, kind, was_added, kCreatedInitialized);
        if !*was_added {
            if IsLexicalVariableMode(mode) || IsLexicalVariableMode(Variable::mode(var)) {
                if !Variable::is_sloppy_block_function(var) || kind != SLOPPY_BLOCK_FUNCTION_VARIABLE {
                    // Duplicate functions are allowed in the sloppy mode, but if this is
                    // not a function declaration, it's an error. This is an error PreParser
                    // hasn't previously detected.
                    return std::ptr::null_mut::<Variable>();
                }
                // Sloppy block function redefinition.
            }
            Variable::SetMaybeAssigned(var);
        }
        Variable::set_is_used(var);
        var
    }

    pub unsafe fn DeclareCatchVariableName(this: *mut Self, name: *const AstRawString) -> *mut Variable {
        let mut was_added = false;
        let result = Self::Declare(
            this,
            Self::zone(this),
            name,
            variable_mode::kVar,
            NORMAL_VARIABLE,
            kCreatedInitialized,
            kNotAssigned,
            &raw mut was_added,
        );
        Variable::set_is_used(result);
        result
    }

    pub unsafe fn AddUnresolved(this: *mut Self, proxy: *mut VariableProxy) {
        // The scope is only allowed to already be resolved if we're reparsing a class
        // initializer. Class initializers will manually resolve these references
        // separate from regular variable resolution.
        ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::Add_VariableProxy_ptr(
            &raw mut (*this).unresolved_list_,
            proxy,
        );
    }
}

impl DeclarationScope {
    /// Declare an implicit global variable in this scope which must be a
    /// script scope.  The variable was introduced (possibly from an inner
    /// scope) by a reference to an unresolved variable with no intervening
    /// with statements or eval calls.
    pub unsafe fn DeclareDynamicGlobal(
        this: *mut Self,
        name: *const AstRawString,
        kind: VariableKind,
        cache: *mut Scope,
    ) -> *mut Variable {
        let mut was_added = false;
        VariableMap::Declare(
            &raw mut (*cache).variables_,
            Scope::zone(this as *const Scope),
            this as *mut Scope,
            name,
            variable_mode::kDynamicGlobal,
            kind,
            kCreatedInitialized,
            kNotAssigned,
            is_static_flag::kNotStatic,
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
    /// up being allocated globally as a "ghost" variable. DeleteUnresolved removes
    /// such a variable again if it was added; otherwise this is a no-op.
    pub unsafe fn DeleteUnresolved(this: *mut Self, var: *mut VariableProxy) {
        VariableProxy::mark_removed_from_unresolved(var);
    }

    /// Creates a new temporary variable in this scope's TemporaryScope.  The
    /// name is only used for printing and cannot be used to find the variable.
    /// In particular, the only way to get hold of the temporary is by keeping the
    /// Variable* around.  The name should not clash with a legitimate variable
    /// names.
    /// TODO(verwaest): Move to DeclarationScope?
    pub unsafe fn NewTemporary(this: *mut Self, name: *const AstRawString) -> *mut Variable {
        Self::NewTemporary_MaybeAssignedFlag(this, name, kMaybeAssigned)
    }

    pub unsafe fn NewTemporary_MaybeAssignedFlag(
        this: *mut Self,
        name: *const AstRawString,
        maybe_assigned: MaybeAssignedFlag,
    ) -> *mut Variable {
        let scope = Self::GetClosureScope(this);
        let var = Zone::internal_New_T_102_41a51::<Variable>(
            Self::zone(this),
            Variable::new(
                scope as *mut Self,
                name,
                variable_mode::kTemporary,
                NORMAL_VARIABLE,
                kCreatedInitialized,
                kNotAssigned,
                is_static_flag::kNotStatic,
            ),
        );
        DeclarationScope::AddLocal(scope, var);
        if maybe_assigned == kMaybeAssigned {
            Variable::SetMaybeAssigned(var);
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
    pub unsafe fn CheckConflictingVarDeclarations(
        this: *mut Self,
        allowed_catch_binding_var_redeclaration: *mut bool,
    ) -> *mut Declaration {
        if Self::has_checked_syntax(this) {
            return std::ptr::null_mut::<Declaration>();
        }
        let mut begin_1 = ThreadedListBase_Declaration_EmptyBase::base_begin_1acd5(&raw mut (*this).base.decls_);
        let end_1 = ThreadedListBase_Declaration_EmptyBase::end(&raw mut (*this).base.decls_);
        while !begin_1.op_eq(end_1) {
            'next: {
                let decl = *ThreadedListBase_Declaration_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
                // Lexical vs lexical conflicts within the same scope have already been
                // captured in Parser::Declare. The only conflicts we still need to check
                // are lexical vs nested var.
                if (*decl).base.IsVariableDeclaration()
                    && !VariableDeclaration::AsNested(AstNode::AsVariableDeclaration(decl as *mut AstNode)).is_null()
                {
                    let mut current = NestedVariableDeclaration::scope(VariableDeclaration::AsNested(
                        AstNode::AsVariableDeclaration(decl as *mut AstNode),
                    ));
                    if Variable::mode(Declaration::var(decl)) != variable_mode::kVar
                        && Variable::mode(Declaration::var(decl)) != variable_mode::kDynamic
                    {
                        break 'next;
                    }
                    // Iterate through all scopes until the declaration scope.
                    loop {
                        'next2: {
                            // There is a conflict if there exists a non-VAR binding.
                            let other_var = Scope::LookupLocal(current, Variable::raw_name(Declaration::var(decl)));
                            if Scope::is_catch_scope(current) {
                                *allowed_catch_binding_var_redeclaration |= !other_var.is_null();
                                current = Scope::outer_scope(current);
                                break 'next2;
                            }
                            if !other_var.is_null() {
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
            ThreadedListBase_Declaration_EmptyBase_Iterator_::base_op_inc_7d594(&raw mut begin_1);
        }
        if !Scope::is_eval_scope(this as *const Scope) {
            return std::ptr::null_mut::<Declaration>();
        }
        if !is_sloppy(Scope::language_mode(this as *const Scope)) {
            return std::ptr::null_mut::<Declaration>();
        }
        // Var declarations in sloppy eval are hoisted to the first non-eval
        // declaration scope. Check for conflicts between the eval scope that
        // declaration scope.
        let end = Scope::outer_scope(
            Scope::GetNonEvalDeclarationScope(Scope::outer_scope(this as *const Scope)) as *const Scope
        );
        let mut begin_2 = ThreadedListBase_Declaration_EmptyBase::base_begin_1acd5(&raw mut (*this).base.decls_);
        let end_2 = ThreadedListBase_Declaration_EmptyBase::end(&raw mut (*this).base.decls_);
        while !begin_2.op_eq(end_2) {
            'next: {
                let decl = *ThreadedListBase_Declaration_EmptyBase_Iterator_::op_deref(&raw mut begin_2);
                if IsLexicalVariableMode(Variable::mode(Declaration::var(decl))) {
                    break 'next;
                }
                let mut current = (*this).base.outer_scope_;
                // Iterate through all scopes until and including the declaration scope.
                loop {
                    // There is a conflict if there exists a non-VAR binding up to the
                    // declaration scope in which this sloppy-eval runs.
                    //
                    // Use the current scope as the cache. We can't use the regular cache
                    // since catch scope vars don't result in conflicts, but they will mask
                    // variables for regular scope resolution. We have to make sure to not put
                    // masked variables in the cache used for regular lookup.
                    let other_var =
                        Scope::LookupInScopeOrScopeInfo(current, Variable::raw_name(Declaration::var(decl)), current);
                    if !other_var.is_null() && !Scope::is_catch_scope(current) {
                        if ConflictsWithVarDeclaration(current, other_var) {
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
            ThreadedListBase_Declaration_EmptyBase_Iterator_::base_op_inc_7d594(&raw mut begin_2);
        }
        std::ptr::null_mut::<Declaration>()
    }
}

impl Scope {
    /// Find variable with (variable->mode() <= |mode_limit|) that was declared in
    /// |scope|. This is used to catch patterns like `try{}catch(e){let e;}` and
    /// function([e]) { let e }, which are errors even though the two 'e's are each
    /// time declared in different scopes. Returns the first duplicate variable
    /// name if there is one, nullptr otherwise.
    pub unsafe fn FindVariableDeclaredIn(
        this: *mut Self,
        scope: *mut Self,
        mode_limit: VariableMode,
    ) -> *const AstRawString {
        let variables = &raw const (*scope).variables_;
        let mut p = TemplateHashMapImpl_void_ptr_3292::base_Start_const_fff4b(&raw const (*variables).base.base);
        while !p.is_null() {
            let name = (*p).key as *const AstRawString;
            let var = Self::LookupLocal(this, name);
            if !var.is_null() && Variable::mode(var) <= mode_limit {
                return name;
            }
            p = TemplateHashMapImpl_void_ptr_3292::base_Next_TemplateHashMapEntry_void_ptr_void_ptr_ptr_cons_c9a6b(
                &raw const (*variables).base.base,
                p,
            );
        }
        std::ptr::null::<AstRawString>()
    }
}

impl DeclarationScope {
    pub unsafe fn DeserializeReceiver(this: *mut Self, ast_value_factory: *mut AstValueFactory) {
        if Scope::is_script_scope(this as *const Scope) {
            return;
        }
        Self::DeclareThis(this, ast_value_factory);
        if Scope::is_debug_evaluate_scope(this as *const Scope) {
            Variable::AllocateTo((*this).receiver_, LOOKUP, -1);
        } else {
            Variable::AllocateTo(
                (*this).receiver_,
                CONTEXT,
                ScopeInfo::ReceiverContextSlotIndex(
                    (*this).base.scope_info_.internal_op_arrow_const_e867b().op_arrow(),
                ),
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
    pub unsafe fn AllocateVariables(this: *mut Self, info: *mut ParseInfo) -> bool {
        // Module variables must be allocated before variable resolution
        // to ensure that UpdateNeedsHoleCheck() can detect import variables.
        if Scope::is_module_scope(this as *const Scope) {
            ModuleScope::AllocateModuleVariables(Scope::AsModuleScope(this as *mut Scope));
        }
        rt::local!(private_name_scope_iter, PrivateNameScopeIterator);
        PrivateNameScopeIterator::ctor(private_name_scope_iter, this as *mut Scope);
        if !PrivateNameScopeIterator::Done(private_name_scope_iter)
            && !ClassScope::ResolvePrivateNames(PrivateNameScopeIterator::GetScope(private_name_scope_iter), info)
        {
            return false;
        }
        if !Scope::ResolveVariablesRecursively(this as *mut Scope, ParseInfo::scope(info) as *mut Scope) {
            return false;
        }
        // Don't allocate variables of preparsed scopes.
        if !Self::was_lazily_parsed(this) {
            Scope::AllocateVariablesRecursively(this as *mut Scope);
            if Self::needs_private_name_context_chain_recalc(this) {
                Self::RecalcPrivateNameContextChain(this);
            }
        }
        true
    }
}

impl Scope {
    pub unsafe fn HasReceiverToDeserialize(this: *const Self) -> bool {
        !(*this).scope_info_.base.is_null()
            && ScopeInfo::HasAllocatedReceiver((*this).scope_info_.internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn HasThisReference(this: *const Self) -> bool {
        if Self::is_declaration_scope(this)
            && DeclarationScope::has_this_reference(Self::AsDeclarationScope_const(this))
        {
            return true;
        }
        let mut scope = (*this).inner_scope_;
        while !scope.is_null() {
            if !Self::is_declaration_scope(scope)
                || !DeclarationScope::has_this_declaration(Self::AsDeclarationScope(scope))
            {
                if Self::HasThisReference(scope) {
                    return true;
                }
            }
            scope = (*scope).sibling_;
        }
        false
    }

    /// Determine if we can parse a function literal in this scope lazily without
    /// caring about the unresolved variables within.
    pub unsafe fn AllowsLazyParsingWithoutUnresolvedVariables(this: *const Self, outer: *const Self) -> bool {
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
                return false;
            }
            s = (*s).outer_scope_;
        }
        true
    }
}

impl DeclarationScope {
    /// Determine if we can use lazy compilation for this scope.
    pub unsafe fn AllowsLazyCompilation(this: *const Self) -> bool {
        // Functions which force eager compilation and class member initializer
        // functions are not lazily compilable.
        !Self::force_eager_compilation(this) && !IsClassInitializerFunction(Self::function_kind(this))
    }
}

impl Scope {
    /// The number of contexts between this and scope; zero if this == scope.
    pub unsafe fn ContextChainLength(this: *const Self, scope: *mut Self) -> i32 {
        let mut n: i32 = 0;
        let mut s = this;
        while s != scope as *const Self {
            if Self::NeedsContext(s) {
                n = n.wrapping_add(1);
            }
            s = (*s).outer_scope_;
        }
        n
    }

    /// The number of contexts between this and the outermost context that has a
    /// sloppy eval call. One if this->sloppy_eval_can_extend_vars().
    pub unsafe fn ContextChainLengthUntilOutermostSloppyEval(this: *const Self) -> i32 {
        let mut result: i32 = 0;
        let mut length: i32 = 0;
        let mut s = this;
        while !s.is_null() {
            'next: {
                if !Self::NeedsContext(s) {
                    break 'next;
                }
                length = length.wrapping_add(1);
                if Self::is_declaration_scope(s)
                    && DeclarationScope::sloppy_eval_can_extend_vars(Self::AsDeclarationScope_const(s))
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
    pub unsafe fn GetDeclarationScope(this: *mut Self) -> *mut DeclarationScope {
        let mut scope = this;
        while !Self::is_declaration_scope(scope) {
            scope = Self::outer_scope(scope);
        }
        Self::AsDeclarationScope(scope)
    }

    /// Find the first function, script, or (declaration) block scope.
    /// This is the scope where var declarations will be hoisted to in the
    /// implementation, including vars in direct sloppy eval calls.
    ///
    /// TODO(leszeks): Check how often we skip eval scopes in GetDeclarationScope,
    /// and possibly merge this with GetDeclarationScope.
    pub unsafe fn GetNonEvalDeclarationScope(this: *mut Self) -> *mut DeclarationScope {
        let mut scope = this;
        while !Self::is_declaration_scope(scope) || Self::is_eval_scope(scope) {
            scope = Self::outer_scope(scope);
        }
        Self::AsDeclarationScope(scope)
    }

    pub unsafe fn GetClosureScope_const(this: *const Self) -> *const DeclarationScope {
        let mut scope = this;
        while !Self::is_closure_scope(scope) {
            scope = Self::outer_scope(scope);
        }
        Self::AsDeclarationScope_const(scope)
    }

    /// Find the first non-block declaration scope. This should be either a script,
    /// function, or eval scope. Same as DeclarationScope(), but skips declaration
    /// "block" scopes. Used for differentiating associated function objects (i.e.,
    /// the scope for which a function prologue allocates a context) or declaring
    /// temporaries.
    pub unsafe fn GetClosureScope(this: *mut Self) -> *mut DeclarationScope {
        let mut scope = this;
        while !Self::is_closure_scope(scope) {
            scope = Self::outer_scope(scope);
        }
        Self::AsDeclarationScope(scope)
    }

    /// This method should only be invoked on scopes created during parsing (i.e.,
    /// not deserialized from a context). Also, since NeedsContext() is only
    /// returning a valid result after variables are resolved, NeedsScopeInfo()
    /// should also be invoked after resolution.
    pub unsafe fn NeedsScopeInfo(this: *const Self) -> bool {
        // The debugger expects all functions to have scope infos.
        // TODO(yangguo): Remove this requirement.
        if Self::is_function_scope(this) {
            return true;
        }
        Self::NeedsContext(this)
    }

    pub unsafe fn ShouldBanArguments(this: *mut Self) -> bool {
        DeclarationScope::should_ban_arguments(Self::GetReceiverScope(this))
            && !Self::from_scope_info(Self::GetClosureScope(this) as *const Self)
    }

    /// Find the first (non-arrow) function or script scope.  This is where
    /// 'this' is bound, and what determines the function kind.
    pub unsafe fn GetReceiverScope(this: *mut Self) -> *mut DeclarationScope {
        let mut scope = this;
        while !Self::is_declaration_scope(scope)
            || (!Self::is_script_scope(scope)
                && !DeclarationScope::has_this_declaration(Self::AsDeclarationScope(scope)))
        {
            scope = Self::outer_scope(scope);
        }
        Self::AsDeclarationScope(scope)
    }

    /// Find the first constructor scope. Its outer scope is where the instance
    /// members that should be initialized right after super() is called
    /// are declared.
    pub unsafe fn GetConstructorScope(this: *mut Self) -> *mut DeclarationScope {
        let mut scope = this;
        while !scope.is_null() && !Self::IsConstructorScope(scope) {
            scope = Self::outer_scope(scope);
        }
        if scope.is_null() {
            return std::ptr::null_mut::<DeclarationScope>();
        }
        Self::AsDeclarationScope(scope)
    }

    /// Find the first class scope or object literal block scope. This is where
    /// 'super' is bound.
    pub unsafe fn GetHomeObjectScope(this: *mut Self) -> *mut Self {
        let scope = Self::GetReceiverScope(this) as *mut Self;
        let kind = DeclarationScope::function_kind(Self::AsDeclarationScope(scope));
        // "super" in arrow functions binds outside the arrow function. Arrow
        // functions are also never receiver scopes since they close over the
        // receiver.
        // If we find a function which doesn't bind "super" (is not a method etc.), we
        // know "super" here doesn't bind anywhere and we can return nullptr.
        if !BindsSuper(kind) {
            return std::ptr::null_mut::<Self>();
        }
        // Functions that bind "super" can only syntactically occur nested inside home
        // object scopes (i.e. class scopes and object literal scopes), so directly
        // return the outer scope.
        let outer_scope = Self::outer_scope(scope);
        rt::check!(Self::is_home_object_scope(outer_scope), V8_Fatal, c"outer_scope->is_home_object_scope()");
        outer_scope
    }

    pub unsafe fn GetScriptScope(this: *mut Self) -> *mut DeclarationScope {
        let mut scope = this;
        while !Self::is_script_scope(scope) {
            scope = Self::outer_scope(scope);
        }
        Self::AsDeclarationScope(scope)
    }

    /// Find the innermost outer scope that needs a context.
    pub unsafe fn GetOuterScopeWithContext(this: *mut Self) -> *mut Self {
        let mut scope = (*this).outer_scope_;
        while !scope.is_null() && !Self::NeedsContext(scope) {
            scope = Self::outer_scope(scope);
        }
        scope
    }
}

pub unsafe fn WasLazilyParsed(scope: *mut Scope) -> bool {
    Scope::is_declaration_scope(scope) && DeclarationScope::was_lazily_parsed(Scope::AsDeclarationScope(scope))
}

impl Scope {
    /// Use Scope::ForEach for depth first traversal of scopes.
    /// Before:
    /// void Scope::VisitRecursively() {
    ///   DoSomething();
    ///   for (Scope* s = inner_scope_; s != nullptr; s = s->sibling_) {
    ///     if (s->ShouldContinue()) continue;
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
    pub unsafe fn internal_ForEach_Lambda_Lambda_1689_e6b27(this: *mut Self, callback: Scope_AnalyzePartially_Lambda) {
        let mut scope = this;
        loop {
            let iteration = Scope_AnalyzePartially_Lambda::call(&raw const callback, scope);
            // Try to descend into inner scopes first.
            if iteration == Self::kDescend && !(*scope).inner_scope_.is_null() {
                scope = (*scope).inner_scope_;
            } else {
                // Find the next outer scope with a sibling.
                while (*scope).sibling_.is_null() {
                    if scope == this {
                        return;
                    }
                    scope = (*scope).outer_scope_;
                }
                if scope == this {
                    return;
                }
                scope = (*scope).sibling_;
            }
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ForEach_Lambda_Lambda_1689_104a0(this: *mut Self, callback: Scope_SavePreparseData_Lambda) {
        let mut scope = this;
        loop {
            let iteration = Scope_SavePreparseData_Lambda::call(&raw const callback, scope);
            // Try to descend into inner scopes first.
            if iteration == Self::kDescend && !(*scope).inner_scope_.is_null() {
                scope = (*scope).inner_scope_;
            } else {
                // Find the next outer scope with a sibling.
                while (*scope).sibling_.is_null() {
                    if scope == this {
                        return;
                    }
                    scope = (*scope).outer_scope_;
                }
                if scope == this {
                    return;
                }
                scope = (*scope).sibling_;
            }
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ForEach_Lambda_Lambda_1689_2f95a(
        this: *mut Self,
        callback: Scope_AllocateVariablesRecursively_Lambda,
    ) {
        let mut scope = this;
        loop {
            let iteration = Scope_AllocateVariablesRecursively_Lambda::call(&raw const callback, scope);
            // Try to descend into inner scopes first.
            if iteration == Self::kDescend && !(*scope).inner_scope_.is_null() {
                scope = (*scope).inner_scope_;
            } else {
                // Find the next outer scope with a sibling.
                while (*scope).sibling_.is_null() {
                    if scope == this {
                        return;
                    }
                    scope = (*scope).outer_scope_;
                }
                if scope == this {
                    return;
                }
                scope = (*scope).sibling_;
            }
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ForEach_Lambda_Lambda_1689_e285a(
        this: *mut Self,
        callback: DeclarationScope_RecalcPrivateNameContextChain_Lambda,
    ) {
        let mut scope = this;
        loop {
            let iteration = DeclarationScope_RecalcPrivateNameContextChain_Lambda::call(&raw const callback, scope);
            // Try to descend into inner scopes first.
            if iteration == Self::kDescend && !(*scope).inner_scope_.is_null() {
                scope = (*scope).inner_scope_;
            } else {
                // Find the next outer scope with a sibling.
                while (*scope).sibling_.is_null() {
                    if scope == this {
                        return;
                    }
                    scope = (*scope).outer_scope_;
                }
                if scope == this {
                    return;
                }
                scope = (*scope).sibling_;
            }
        }
    }

    pub unsafe fn IsConstructorScope(this: *const Self) -> bool {
        Self::is_declaration_scope(this)
            && IsClassConstructor(DeclarationScope::function_kind(Self::AsDeclarationScope_const(this)))
    }

    /// Check is this scope is an outer scope of the given scope.
    pub unsafe fn IsOuterScopeOf(this: *const Self, other: *mut Self) -> bool {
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
    pub unsafe fn IsOuterScopeUpToClosureScopeOf(this: *const Self, scope: *mut Self) -> bool {
        let mut s = scope;
        loop {
            if s as *const Self == this {
                return true;
            }
            if Self::is_declaration_scope(s) && Self::is_closure_scope(Self::AsDeclarationScope(s) as *const Self) {
                return false;
            }
            s = Self::outer_scope(s);
        }
    }

    /// Finds free variables of this scope. This mutates the unresolved variables
    /// list along the way, so full resolution cannot be done afterwards.
    pub unsafe fn AnalyzePartially(
        this: *mut Self,
        max_outer_scope: *mut DeclarationScope,
        ast_node_factory: *mut AstNodeFactory,
        new_unresolved_list: *mut ThreadedListBase<VariableProxy, VariableProxy_UnresolvedNext>,
        maybe_in_arrowhead: bool,
    ) {
        Self::internal_ForEach_Lambda_Lambda_1689_e6b27(
            this,
            Scope_AnalyzePartially_Lambda {
                max_outer_scope,
                ast_node_factory,
                new_unresolved_list,
                maybe_in_arrowhead,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scope_AnalyzePartially_Lambda {
    pub max_outer_scope: *mut DeclarationScope,
    pub ast_node_factory: *mut AstNodeFactory,
    pub new_unresolved_list: *mut ThreadedListBase<VariableProxy, VariableProxy_UnresolvedNext>,
    pub maybe_in_arrowhead: bool,
}

impl Scope_AnalyzePartially_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, scope: *mut Scope) -> Scope_Iteration {
        // Functions inside arrowheads may have already been lazily parsed. Their
        // unresolved variables were already resolved against their own scope, so
        // continue resolving them from their outer scope.
        let was_lazily_parsed = WasLazilyParsed(scope);
        let lookup_scope: *mut Scope = if was_lazily_parsed { Scope::outer_scope(scope) } else { scope };
        let mut proxy = ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::first(
            &raw const (*scope).unresolved_list_,
        );
        while !proxy.is_null() {
            'next: {
                if VariableProxy::is_removed_from_unresolved(proxy) {
                    break 'next;
                }
                let mut access_position = (*proxy).base.base.position();
                let var = Scope::Lookup_0(
                    proxy,
                    lookup_scope,
                    Scope::outer_scope((*this).max_outer_scope as *const Scope),
                    &raw mut access_position,
                    std::ptr::null_mut::<Scope>(),
                    false,
                );
                if var.is_null() {
                    // Don't copy unresolved references to the script scope, unless it's a
                    // reference to a private name or method. In that case keep it so we
                    // can fail later.
                    if !Scope::is_script_scope(Scope::outer_scope((*this).max_outer_scope as *const Scope))
                        || (*this).maybe_in_arrowhead
                    {
                        let copy = AstNodeFactory::CopyVariableProxy((*this).ast_node_factory, proxy);
                        ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::Add_VariableProxy_ptr(
                            (*this).new_unresolved_list,
                            copy,
                        );
                    }
                } else {
                    Variable::set_is_used(var);
                    if VariableProxy::is_assigned(proxy) {
                        Variable::SetMaybeAssigned(var);
                    }
                }
            }
            proxy = VariableProxy::next_unresolved(proxy);
        }
        // Clear unresolved_list_ as it's in an inconsistent state.
        ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::Clear(&raw mut (*scope).unresolved_list_);
        if was_lazily_parsed { Scope::kContinue } else { Scope::kDescend }
    }
}

impl DeclarationScope {
    pub unsafe fn ResetAfterPreparsing(this: *mut Self, ast_value_factory: *mut AstValueFactory, aborted: bool) {
        // Reset all non-trivial members.
        ZoneList::<*mut Variable>::DropAndClear(&raw mut (*this).params_);
        (*this).num_parameters_ = 0;
        ThreadedListBase_Declaration_EmptyBase::Clear(&raw mut (*this).base.decls_);
        ThreadedListBase_Variable_EmptyBase::Clear(&raw mut (*this).base.locals_);
        (*this).base.inner_scope_ = std::ptr::null_mut::<Scope>();
        ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::Clear(&raw mut (*this).base.unresolved_list_);
        ThreadedListBase_7bb2::Clear(&raw mut (*this).sloppy_block_functions_);
        (*this).rare_data_ = std::ptr::null_mut::<DeclarationScope_RareData>();
        Self::set_has_rest(this, false);
        Scope::set_has_using_declaration(this as *mut Scope, false);
        Scope::set_has_await_using_declaration(this as *mut Scope, false);
        (*this).function_ = std::ptr::null_mut::<Variable>();
        // Make sure this scope and zone aren't used for allocation anymore.
        // Get the zone, while variables_ is still valid
        let zone = Scope::zone(this as *const Scope);
        TemplateHashMapImpl_void_ptr_3292::Invalidate(&raw mut (*this).base.variables_.base.base);
        Zone::Reset(zone);
        if aborted {
            // Prepare scope for use in the outer zone.
            {
                let mut t_1 = rt::room!(VariableMap);
                VariableMap::ctor(&raw mut t_1, AstValueFactory::single_parse_zone(ast_value_factory));
                VariableMap::op_assign(&raw mut (*this).base.variables_, &raw mut t_1);
            }
            if !IsArrowFunction((*this).function_kind_) {
                Self::set_has_simple_parameters(this, true);
                Self::DeclareDefaultFunctionVariables(this, ast_value_factory);
            }
        }
        Self::set_was_lazily_parsed(this, !aborted);
    }
}

impl Scope {
    pub unsafe fn IsSkippableFunctionScope(this: *mut Self) -> bool {
        // Lazy non-arrow function scopes are skippable. Lazy functions are exactly
        // those Scopes which have their own PreparseDataBuilder object. This
        // logic ensures that the scope allocation data is consistent with the
        // skippable function data (both agree on where the lazy function boundaries
        // are).
        if !Self::is_function_scope(this) {
            return false;
        }
        let declaration_scope = Self::AsDeclarationScope(this);
        !DeclarationScope::is_arrow_scope(declaration_scope)
            && !DeclarationScope::preparse_data_builder(declaration_scope).is_null()
    }

    /// Walk the scope chain to find DeclarationScopes; call
    /// SavePreparseDataForDeclarationScope for each.
    pub unsafe fn SavePreparseData(this: *mut Self, parser: *mut Parser) {
        Self::internal_ForEach_Lambda_Lambda_1689_104a0(this, Scope_SavePreparseData_Lambda { parser });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scope_SavePreparseData_Lambda {
    pub parser: *mut Parser,
}

impl Scope_SavePreparseData_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, scope: *mut Scope) -> Scope_Iteration {
        // Save preparse data for every skippable scope, unless it was already
        // previously saved (this can happen with functions inside arrowheads).
        if Scope::IsSkippableFunctionScope(scope)
            && !DeclarationScope::was_lazily_parsed(Scope::AsDeclarationScope(scope))
        {
            DeclarationScope::SavePreparseDataForDeclarationScope(Scope::AsDeclarationScope(scope), (*this).parser);
        }
        Scope::kDescend
    }
}

impl DeclarationScope {
    /// Save data describing the context allocation of the variables in this scope
    /// and its subscopes (except scopes at the laziness boundary). The data is
    /// saved in produced_preparse_data_.
    pub unsafe fn SavePreparseDataForDeclarationScope(this: *mut Self, parser: *mut Parser) {
        if (*this).preparse_data_builder_.is_null() {
            return;
        }
        PreparseDataBuilder::SaveScopeAllocationData((*this).preparse_data_builder_, this, parser);
    }

    /// To be called during parsing. Do just enough scope analysis that we can
    /// discard the Scope contents for lazily compiled functions. In particular,
    /// this records variables which cannot be resolved inside the Scope (we don't
    /// yet know what they will resolve to since the outer Scopes are incomplete)
    /// and recreates them with the correct Zone with ast_node_factory.
    pub unsafe fn AnalyzePartially(
        this: *mut Self,
        parser: *mut Parser,
        ast_node_factory: *mut AstNodeFactory,
        maybe_in_arrowhead: bool,
    ) {
        rt::local!(new_unresolved_list, ThreadedListBase<VariableProxy, VariableProxy_UnresolvedNext>);
        ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::ctor(new_unresolved_list);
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
        let is_top_level_function = Scope::is_script_scope((*this).base.outer_scope_);
        let has_inner_functions = !(*this).preparse_data_builder_.is_null()
            && PreparseDataBuilder::HasInnerFunctions((*this).preparse_data_builder_);
        if maybe_in_arrowhead || !is_top_level_function || has_inner_functions {
            // Try to resolve unresolved variables for this Scope and migrate those
            // which cannot be resolved inside. It doesn't make sense to try to resolve
            // them in the outer Scopes here, because they are incomplete.
            Scope::AnalyzePartially(
                this as *mut Scope,
                this,
                ast_node_factory,
                new_unresolved_list,
                maybe_in_arrowhead,
            );
            // Migrate function_ to the right Zone.
            if !(*this).function_.is_null() {
                (*this).function_ = AstNodeFactory::CopyVariable(ast_node_factory, (*this).function_);
            }
            Scope::SavePreparseData(this as *mut Scope, parser);
        }
        Self::ResetAfterPreparsing(this, AstNodeFactory::ast_value_factory(ast_node_factory), false);
        ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::op_assign(
            &raw mut (*this).base.unresolved_list_,
            new_unresolved_list,
        );
    }
}

impl Scope {
    /// Re-writes the {VariableLocation} of top-level 'let' bindings from CONTEXT
    /// to REPL_GLOBAL. Should only be called on REPL scripts.
    pub unsafe fn RewriteReplGlobalVariables(this: *mut Self) {
        if !Self::is_repl_mode_scope(Self::GetScriptScope(this) as *const Self) {
            return;
        }
        let mut scope = this;
        while !scope.is_null() {
            let mut p =
                TemplateHashMapImpl_void_ptr_3292::base_Start_const_fff4b(&raw const (*scope).variables_.base.base);
            while !p.is_null() {
                let var = (*p).value as *mut Variable;
                if Self::is_repl_mode_scope(Variable::scope(var)) {
                    Variable::RewriteLocationForRepl(var);
                }
                p = TemplateHashMapImpl_void_ptr_3292::base_Next_TemplateHashMapEntry_void_ptr_void_ptr_ptr_cons_c9a6b(
                    &raw const (*scope).variables_.base.base,
                    p,
                );
            }
            scope = (*scope).outer_scope_;
        }
    }

    /// Create a non-local variable with a given name.
    /// These variables are looked up dynamically at runtime.
    pub unsafe fn NonLocal(this: *mut Self, name: *const AstRawString, mode: VariableMode) -> *mut Variable {
        // Declare a new non-local.
        let mut was_added = false;
        let var = VariableMap::Declare(
            &raw mut (*this).variables_,
            Self::zone(this),
            this,
            name,
            mode,
            NORMAL_VARIABLE,
            kCreatedInitialized,
            kNotAssigned,
            is_static_flag::kNotStatic,
            &raw mut was_added,
        );
        // Allocate it by giving it a dynamic lookup.
        Variable::AllocateTo(var, LOOKUP, -1);
        var
    }

    pub unsafe fn ForceDynamicLookup(this: *mut Self, proxy: *mut VariableProxy) {
        // At the moment this is only used for looking up private names dynamically
        // in debug-evaluate from top-level scope.
        let dynamic = Self::NonLocal(this, VariableProxy::raw_name(proxy), variable_mode::kDynamic);
        VariableProxy::BindTo(proxy, dynamic, variable_proxy_binding_mode::kMarkUse);
    }

    /// Variable resolution.
    /// Lookup a variable reference given by name starting with this scope, and
    /// stopping when reaching the outer_scope_end scope. If the code is executed
    /// because of a call to 'eval', the context parameter should be set to the
    /// calling context of 'eval'.
    pub unsafe fn Lookup_1(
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
        if 1 == Self::kDeserializedScope {
            let var = VariableMap::Lookup(&raw mut (*cache_scope).variables_, VariableProxy::raw_name(proxy));
            if !var.is_null() {
                return var;
            }
        }
        loop {
            // Try to find the variable in this scope.
            let var = Self::LookupInScopeInfo(scope, VariableProxy::raw_name(proxy), cache_scope);
            // We found a variable and we are done. (Even if there is an 'eval' in this
            // scope which introduces the same variable again, the resulting variable
            // remains the same.)
            if !var.is_null() {
                return var;
            }
            if (*scope).outer_scope_ == outer_scope_end {
                break;
            }
            if Self::is_hoisted_in_context(scope) {
                *access_position = Self::start_position(Self::outer_scope(scope));
            } else if Self::is_eval_scope(scope) {
                *access_position = DeclarationScope::eval_position(Self::AsDeclarationScope(scope));
            }
            if Self::is_dynamic_scope(scope) {
                if Self::is_declaration_scope(scope)
                    && DeclarationScope::sloppy_eval_can_extend_vars(Self::AsDeclarationScope(scope))
                {
                    return Self::LookupSloppyEval(
                        proxy,
                        scope,
                        outer_scope_end,
                        access_position,
                        cache_scope,
                        force_context_allocation,
                    );
                }
                if Self::is_with_scope(scope) {
                    return Self::LookupWith(
                        proxy,
                        scope,
                        outer_scope_end,
                        access_position,
                        cache_scope,
                        force_context_allocation,
                    );
                }
                let _cmp = base_CmpEQImpl_T_T_424_cba87(1, Self::kDeserializedScope);
                rt::check!(_cmp, V8_Fatal, c"mode == kDeserializedScope");
                rt::check!(Self::is_debug_evaluate_scope(scope), V8_Fatal, c"scope->is_debug_evaluate_scope()");
                return Self::NonLocal(cache_scope, VariableProxy::raw_name(proxy), variable_mode::kDynamic);
            }
            force_context_allocation |= Self::is_function_scope(scope);
            scope = (*scope).outer_scope_;
            // TODO(verwaest): Separate through AnalyzePartially.
            if 1 == Self::kParsedScope && !(*scope).scope_info_.base.is_null() {
                return Self::Lookup_1(proxy, scope, outer_scope_end, access_position, scope, false);
            }
        }
        // We may just be trying to find all free variables. In that case, don't
        // declare them in the outer scope.
        // TODO(marja): Separate Lookup for preparsed scopes better.
        if 1 == Self::kParsedScope && !Self::is_script_scope(scope) {
            return std::ptr::null_mut::<Variable>();
        }
        // No binding has been found. Declare a variable on the global object.
        DeclarationScope::DeclareDynamicGlobal(
            Self::AsDeclarationScope(scope),
            VariableProxy::raw_name(proxy),
            NORMAL_VARIABLE,
            if 1 == Self::kDeserializedScope { cache_scope } else { scope },
        )
    }

    pub unsafe fn Lookup_0(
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
        if 0 == Self::kDeserializedScope {
            let var = VariableMap::Lookup(&raw mut (*cache_scope).variables_, VariableProxy::raw_name(proxy));
            if !var.is_null() {
                return var;
            }
        }
        loop {
            // Try to find the variable in this scope.
            let var = Self::LookupLocal(scope, VariableProxy::raw_name(proxy));
            // We found a variable and we are done. (Even if there is an 'eval' in this
            // scope which introduces the same variable again, the resulting variable
            // remains the same.)
            if !var.is_null() {
                if force_context_allocation && !Variable::is_dynamic(var) {
                    Variable::ForceContextAllocation(var);
                }
                return var;
            }
            if (*scope).outer_scope_ == outer_scope_end {
                break;
            }
            if Self::is_hoisted_in_context(scope) {
                *access_position = Self::start_position(Self::outer_scope(scope));
            } else if Self::is_eval_scope(scope) {
                *access_position = DeclarationScope::eval_position(Self::AsDeclarationScope(scope));
            }
            if Self::is_dynamic_scope(scope) {
                if Self::is_declaration_scope(scope)
                    && DeclarationScope::sloppy_eval_can_extend_vars(Self::AsDeclarationScope(scope))
                {
                    return Self::LookupSloppyEval(
                        proxy,
                        scope,
                        outer_scope_end,
                        access_position,
                        cache_scope,
                        force_context_allocation,
                    );
                }
                if Self::is_with_scope(scope) {
                    return Self::LookupWith(
                        proxy,
                        scope,
                        outer_scope_end,
                        access_position,
                        cache_scope,
                        force_context_allocation,
                    );
                }
                let _cmp = base_CmpEQImpl_T_T_424_cba87(0, Self::kDeserializedScope);
                rt::check!(_cmp, V8_Fatal, c"mode == kDeserializedScope");
                rt::check!(Self::is_debug_evaluate_scope(scope), V8_Fatal, c"scope->is_debug_evaluate_scope()");
                return Self::NonLocal(cache_scope, VariableProxy::raw_name(proxy), variable_mode::kDynamic);
            }
            force_context_allocation |= Self::is_function_scope(scope);
            scope = (*scope).outer_scope_;
            // TODO(verwaest): Separate through AnalyzePartially.
            if 0 == Self::kParsedScope && !(*scope).scope_info_.base.is_null() {
                return Self::Lookup_1(proxy, scope, outer_scope_end, access_position, scope, false);
            }
        }
        // We may just be trying to find all free variables. In that case, don't
        // declare them in the outer scope.
        // TODO(marja): Separate Lookup for preparsed scopes better.
        if 0 == Self::kParsedScope && !Self::is_script_scope(scope) {
            return std::ptr::null_mut::<Variable>();
        }
        // No binding has been found. Declare a variable on the global object.
        DeclarationScope::DeclareDynamicGlobal(
            Self::AsDeclarationScope(scope),
            VariableProxy::raw_name(proxy),
            NORMAL_VARIABLE,
            if 0 == Self::kDeserializedScope { cache_scope } else { scope },
        )
    }

    pub unsafe fn LookupWith(
        proxy: *mut VariableProxy,
        scope: *mut Self,
        outer_scope_end: *mut Self,
        access_position: *mut i32,
        cache_scope: *mut Self,
        force_context_allocation: bool,
    ) -> *mut Variable {
        let var: *mut Variable = if (*(*scope).outer_scope_).scope_info_.base.is_null() {
            Self::Lookup_0(
                proxy,
                (*scope).outer_scope_,
                outer_scope_end,
                access_position,
                std::ptr::null_mut::<Self>(),
                force_context_allocation,
            )
        } else {
            Self::Lookup_1(proxy, (*scope).outer_scope_, outer_scope_end, access_position, cache_scope, false)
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
        if !Variable::is_dynamic(var) && Variable::IsUnallocated(var) {
            Variable::set_is_used(var);
            Variable::ForceContextAllocation(var);
            if VariableProxy::is_assigned(proxy) {
                Variable::SetMaybeAssigned(var);
            }
        }
        if !cache_scope.is_null() {
            VariableMap::Remove(&raw mut (*cache_scope).variables_, var);
        }
        let target: *mut Self = if cache_scope.is_null() { scope } else { cache_scope };
        let dynamic = Self::NonLocal(target, VariableProxy::raw_name(proxy), variable_mode::kDynamic);
        Variable::set_local_if_not_shadowed(dynamic, var);
        dynamic
    }

    pub unsafe fn LookupSloppyEval(
        proxy: *mut VariableProxy,
        scope: *mut Self,
        outer_scope_end: *mut Self,
        access_position: *mut i32,
        cache_scope: *mut Self,
        force_context_allocation: bool,
    ) -> *mut Variable {
        // If we're compiling eval, it's possible that the outer scope is the first
        // ScopeInfo-backed scope. We use the next declaration scope as the cache for
        // this case, to avoid complexity around sloppy block function hoisting and
        // conflict detection through catch scopes in the eval.
        let entry_cache: *mut Self = if cache_scope.is_null() { Self::outer_scope(scope) } else { cache_scope };
        let mut var: *mut Variable = if (*(*scope).outer_scope_).scope_info_.base.is_null() {
            Self::Lookup_0(
                proxy,
                (*scope).outer_scope_,
                outer_scope_end,
                access_position,
                std::ptr::null_mut::<Self>(),
                force_context_allocation,
            )
        } else {
            Self::Lookup_1(proxy, (*scope).outer_scope_, outer_scope_end, access_position, entry_cache, false)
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
        if Variable::IsGlobalObjectProperty(var) {
            let target: *mut Self = if cache_scope.is_null() { scope } else { cache_scope };
            var = Self::NonLocal(target, VariableProxy::raw_name(proxy), variable_mode::kDynamicGlobal);
        }
        if Variable::is_dynamic(var) {
            return var;
        }
        let invalidated = var;
        if !cache_scope.is_null() {
            VariableMap::Remove(&raw mut (*cache_scope).variables_, invalidated);
        }
        let target: *mut Self = if cache_scope.is_null() { scope } else { cache_scope };
        if Variable::IsReplGlobal(invalidated) {
            // Top-level lexical variables in REPL mode can be redeclared across
            // scripts and are looked up globally via the ScriptContextTable rather
            // than at a fixed context slot index, so treat them as kDynamicGlobal.
            return Self::NonLocal(target, VariableProxy::raw_name(proxy), variable_mode::kDynamicGlobal);
        }
        var = Self::NonLocal(target, VariableProxy::raw_name(proxy), variable_mode::kDynamicLocal);
        Variable::set_local_if_not_shadowed(var, invalidated);
        var
    }

    pub unsafe fn ResolveVariable(this: *mut Self, proxy: *mut VariableProxy) {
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
            let scope = Self::GetHomeObjectScope(this);
            if (*scope).scope_info_.base.is_null() {
                Self::Lookup_0(
                    proxy,
                    scope,
                    std::ptr::null_mut::<Self>(),
                    &raw mut access_position,
                    std::ptr::null_mut::<Self>(),
                    false,
                )
            } else {
                Self::Lookup_1(proxy, scope, std::ptr::null_mut::<Self>(), &raw mut access_position, scope, false)
            }
        } else {
            Self::Lookup_0(
                proxy,
                this,
                std::ptr::null_mut::<Self>(),
                &raw mut access_position,
                std::ptr::null_mut::<Self>(),
                false,
            )
        };
        Self::ResolveTo(this, proxy, var, access_position);
    }
}

pub unsafe fn SetNeedsHoleCheck(
    var: *mut Variable,
    proxy: *mut VariableProxy,
    flag: Variable_ForceHoleInitializationFlag,
) {
    VariableProxy::set_needs_hole_check(proxy);
    if Scope::from_scope_info(Variable::scope(var)) {
        Variable::set_hole_check_state(var, variable_hole_check_state::kForce);
    }
    Variable::ForceHoleInitialization(var, flag);
}

pub unsafe fn UpdateNeedsHoleCheck(
    var: *mut Variable,
    proxy: *mut VariableProxy,
    scope: *mut Scope,
    access_position: i32,
) -> bool {
    match Variable::hole_check_state(var) {
        variable_hole_check_state::kSkip => {
            if Variable::mode(var) != variable_mode::kDynamicLocal {}
            return false;
        }
        variable_hole_check_state::kForce => {
            let mut target = var;
            if Variable::mode(var) == variable_mode::kDynamicLocal {
                target = Variable::local_if_not_shadowed(var);
            }
            SetNeedsHoleCheck(target, proxy, Variable::kHasHoleCheckUseInDifferentClosureScope);
            return true;
        }
        variable_hole_check_state::kUncached => {}
        _ => {}
    }
    if Variable::mode(var) == variable_mode::kDynamicLocal {
        // Dynamically introduced variables never need a hole check (since they're
        // VariableMode::kVar bindings, either from var or function declarations),
        // but the variable they shadow might need a hole check, which we want to do
        // if we decide that no shadowing variable was dynamically introduced.
        let mut target = Variable::local_if_not_shadowed(var);
        if Scope::IsOuterScopeUpToClosureScopeOf(Variable::scope(target), Variable::scope(var)) {
            // When the shadowed variable is in the same closure scope as the
            // kDynamicLocal variable (e.g., a non-simple parameter in FUNCTION_SCOPE
            // shadowed by a kDynamicLocal in the body's VarBlock), HoleCheckState is
            // not scope-independent because the kDynamicLocal variable can be shared
            // across references in the body and references in inner closures.
            return UpdateNeedsHoleCheck(target, proxy, scope, access_position);
        }
        // The access_position passed to the recursive call is the closest access
        // position to the underlying variable (since it was updated during the
        // lookup traversal).
        let needs_check = UpdateNeedsHoleCheck(target, proxy, scope, access_position);
        if needs_check {
            Variable::set_hole_check_state(var, variable_hole_check_state::kForce);
        } else {
            Variable::set_hole_check_state(var, variable_hole_check_state::kSkip);
        }
        return needs_check;
    }
    if Variable::mode(var) == variable_mode::kDynamic {
        if Variable::has_local_if_not_shadowed(var) {
            let needs_check = UpdateNeedsHoleCheck(Variable::local_if_not_shadowed(var), proxy, scope, access_position);
            if needs_check {
                // Dynamic variables are fully handled in the runtime so don't need a
                // hole check.
                VariableProxy::clear_needs_hole_check(proxy, var);
            }
        }
        return false;
    }
    if Variable::initialization_flag(var) == kCreatedInitialized {
        return false;
    }
    // It's impossible to eliminate module import hole checks here, because it's
    // unknown at compilation time whether the binding referred to in the
    // exporting module itself requires hole checks.
    if Variable::location(var) == MODULE && !Variable::IsExport(var) {
        SetNeedsHoleCheck(var, proxy, Variable::kHasHoleCheckUseInUnknownScope);
        return true;
    }
    // We should always have valid source positions.
    let same_closure_scope = Scope::IsOuterScopeUpToClosureScopeOf(Variable::scope(var), scope);
    if Variable::initializer_position(var) >= access_position {
        SetNeedsHoleCheck(
            var,
            proxy,
            if same_closure_scope {
                Variable::kHasHoleCheckUseInSameClosureScope
            } else {
                Variable::kHasHoleCheckUseInDifferentClosureScope
            },
        );
        return true;
    }
    if !same_closure_scope {
        let start_pos = Scope::start_position(Variable::scope(var));
        if Variable::initializer_position(var).wrapping_sub(start_pos) >= ScopeInfo::kMaxVariablePositionDistance {
            SetNeedsHoleCheck(var, proxy, Variable::kHasHoleCheckUseInDifferentClosureScope);
            return true;
        }
    }
    if Scope::from_scope_info(Variable::scope(var)) {
        Variable::set_hole_check_state(var, variable_hole_check_state::kSkip);
    }
    false
}

impl Scope {
    pub unsafe fn ResolveTo(this: *mut Self, proxy: *mut VariableProxy, var: *mut Variable, access_position: i32) {
        UpdateNeedsHoleCheck(var, proxy, this, access_position);
        VariableProxy::BindTo(proxy, var, variable_proxy_binding_mode::kMarkUse);
    }

    pub unsafe fn ResolvePreparsedVariable(proxy: *mut VariableProxy, scope: *mut Self, end: *mut Self) {
        // Resolve the variable in all parsed scopes to force context allocation.
        let mut s = (*scope).outer_scope_;
        while s != end {
            let var = Self::LookupLocal(s, VariableProxy::raw_name(proxy));
            if !var.is_null() {
                Variable::set_is_used(var);
                if !Variable::is_dynamic(var) {
                    Variable::ForceContextAllocation(var);
                    if VariableProxy::is_assigned(proxy) {
                        Variable::SetMaybeAssigned(var);
                    }
                    return;
                }
            }
            s = (*s).outer_scope_;
        }
    }

    pub unsafe fn ResolveVariablesRecursively(this: *mut Self, mut end: *mut Self) -> bool {
        // Lazy parsed declaration scopes are already partially analyzed. If there are
        // unresolved references remaining, they just need to be resolved in outer
        // scopes.
        if WasLazilyParsed(this) {
            // Resolve in all parsed scopes except for the script scope.
            if !Self::is_script_scope(end) {
                end = Self::outer_scope(end);
            }
            let mut begin_1 = ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::base_begin_b5bb6(
                &raw mut (*this).unresolved_list_,
            );
            let end_1 =
                ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::end(&raw mut (*this).unresolved_list_);
            while !begin_1.op_eq(end_1) {
                let proxy = *ThreadedListBase_Iterator_::<VariableProxy, VariableProxy_UnresolvedNext>::op_deref(
                    &raw mut begin_1,
                );
                Self::ResolvePreparsedVariable(proxy, this, end);
                ThreadedListBase_Iterator_::<VariableProxy, VariableProxy_UnresolvedNext>::base_op_inc_9b730(
                    &raw mut begin_1,
                );
            }
        } else {
            // Resolve unresolved variables for this scope.
            let mut begin_2 = ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::base_begin_b5bb6(
                &raw mut (*this).unresolved_list_,
            );
            let end_2 =
                ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::end(&raw mut (*this).unresolved_list_);
            while !begin_2.op_eq(end_2) {
                let proxy = *ThreadedListBase_Iterator_::<VariableProxy, VariableProxy_UnresolvedNext>::op_deref(
                    &raw mut begin_2,
                );
                Self::ResolveVariable(this, proxy);
                ThreadedListBase_Iterator_::<VariableProxy, VariableProxy_UnresolvedNext>::base_op_inc_9b730(
                    &raw mut begin_2,
                );
            }
            // Resolve unresolved variables for inner scopes.
            let mut scope = (*this).inner_scope_;
            while !scope.is_null() {
                if !Self::ResolveVariablesRecursively(scope, end) {
                    return false;
                }
                scope = (*scope).sibling_;
            }
        }
        true
    }

    /// Mark a variable as used and maybe-assigned if it might be dynamically
    /// accessed by name (e.g. via eval(), in a catch scope, or script scope).
    pub unsafe fn MarkMaybeAssignedIfEval(this: *mut Self, var: *mut Variable) {
        // Give var a read/write use if there is a chance it might be accessed
        // via an eval() call.  This is only possible if the variable has a
        // visible name.
        if !AstRawString::IsEmpty(Variable::raw_name(var)) && Self::inner_scope_calls_eval(this) {
            Variable::set_is_used(var);
            if !Variable::is_this(var) {
                Variable::SetMaybeAssigned(var);
            }
        }
    }

    /// Predicates.
    pub unsafe fn MustAllocate(this: *mut Self, var: *mut Variable) -> bool {
        rt::check!(
            !Variable::has_forced_context_allocation(var) || Variable::is_used(var),
            V8_Fatal,
            c"!var->has_forced_context_allocation() || var->is_used()"
        );
        // Global variables do not need to be allocated.
        !Variable::IsGlobalObjectProperty(var) && Variable::is_used(var)
    }

    pub unsafe fn MustAllocateInContext(this: *mut Self, var: *mut Variable) -> bool {
        // If var is accessed from an inner scope, or if there is a possibility
        // that it might be accessed from the current or an inner scope (through
        // an eval() call or a runtime with lookup), it must be allocated in the
        // context.
        //
        // Temporary variables are always stack-allocated.  Catch-bound variables are
        // always context-allocated.
        let mode = Variable::mode(var);
        if mode == variable_mode::kTemporary {
            return false;
        }
        if Self::is_catch_scope(this) {
            return true;
        }
        if Self::is_script_scope(this) || Self::is_eval_scope(this) {
            if IsLexicalVariableMode(mode) {
                return true;
            }
        }
        Variable::has_forced_context_allocation(var) || Self::inner_scope_calls_eval(this)
    }

    /// Variable allocation.
    pub unsafe fn AllocateStackSlot(this: *mut Self, var: *mut Variable) {
        if Self::is_block_scope(this) {
            Self::AllocateStackSlot(Self::GetDeclarationScope(Self::outer_scope(this)) as *mut Self, var);
        } else {
            let v_1 = (*this).num_stack_slots_;
            (*this).num_stack_slots_ = v_1.wrapping_add(1);
            Variable::AllocateTo(var, LOCAL, v_1);
        }
    }

    #[inline(always)]
    pub unsafe fn AllocateHeapSlot(this: *mut Self, var: *mut Variable) {
        Variable::AllocateTo(
            var,
            CONTEXT,
            Self::ContextHeaderLength(this).wrapping_add({
                let v_1 = (*this).num_heap_slots_;
                (*this).num_heap_slots_ = v_1.wrapping_add(1);
                v_1
            }),
        );
    }
}

impl DeclarationScope {
    #[inline(always)]
    pub unsafe fn AllocateParameterLocals(this: *mut Self) {
        let mut has_mapped_arguments = false;
        if !(*this).arguments_.is_null() {
            Scope::MarkMaybeAssignedIfEval(this as *mut Scope, (*this).arguments_);
            if Scope::MustAllocate(this as *mut Scope, (*this).arguments_) && !Self::has_arguments_parameter(this) {
                // 'arguments' is used and does not refer to a function
                // parameter of the same name. If the arguments object
                // aliases formal parameters, we conservatively allocate
                // them specially in the loop below.
                has_mapped_arguments = Self::GetArgumentsType(this) == create_arguments_type::kMappedArguments;
            } else {
                // 'arguments' is unused. Tell the code generator that it does not need to
                // allocate the arguments object by nulling out arguments_.
                (*this).arguments_ = std::ptr::null_mut::<Variable>();
            }
        }
        // The same parameter may occur multiple times in the parameters_ list.
        // If it does, and if it is not copied into the context object, it must
        // receive the highest parameter index for that parameter; thus iteration
        // order is relevant!
        let mut i = Self::num_parameters(this).wrapping_sub(1);
        while i >= 0 {
            let var = *ZoneList::<*mut Variable>::op_index(&raw const (*this).params_, i);
            // Parameter is reachable through arguments.
            if !(*this).arguments_.is_null() {
                Variable::set_is_used(var);
                if has_mapped_arguments {
                    Variable::SetMaybeAssigned(var);
                    Variable::ForceContextAllocation(var);
                }
            }
            Self::AllocateParameter(this, var, i);
            i = i.wrapping_sub(1);
        }
        // If we have mapped arguments, do not use context cells.
        if has_mapped_arguments {
            Scope::set_has_context_cells(this as *mut Scope, false);
        }
    }

    #[inline(always)]
    pub unsafe fn AllocateParameter(this: *mut Self, var: *mut Variable, index: i32) {
        Scope::MarkMaybeAssignedIfEval(this as *mut Scope, var);
        if Scope::has_forced_context_allocation_for_parameters(this as *const Scope)
            || Scope::MustAllocateInContext(this as *mut Scope, var)
        {
            if Variable::IsUnallocated(var) {
                Scope::AllocateHeapSlot(this as *mut Scope, var);
            }
        } else if Variable::IsUnallocated(var) {
            Variable::AllocateTo(var, PARAMETER, index);
        }
    }

    #[inline(always)]
    pub unsafe fn AllocateReceiver(this: *mut Self) {
        if !Self::has_this_declaration(this) {
            return;
        }
        Self::AllocateParameter(this, Self::receiver(this), -1);
    }
}

impl Scope {
    pub unsafe fn AllocateNonParameterLocal(this: *mut Self, var: *mut Variable) {
        if !Variable::IsUnallocated(var) {
            return;
        }
        Self::MarkMaybeAssignedIfEval(this, var);
        if Self::MustAllocate(this, var) {
            if Self::MustAllocateInContext(this, var) {
                Self::AllocateHeapSlot(this, var);
            } else {
                Self::AllocateStackSlot(this, var);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn AllocateNonParameterLocalsAndDeclaredGlobals(this: *mut Self) {
        if Self::is_declaration_scope(this) && DeclarationScope::is_arrow_scope(Self::AsDeclarationScope(this)) {
            // In arrow functions, allocate non-temporaries first and then all the
            // temporaries to make the local variable ordering stable when reparsing to
            // collect source positions.
            let mut begin_1 = ThreadedListBase_Variable_EmptyBase::base_begin_1acd5(&raw mut (*this).locals_);
            let end_1 = ThreadedListBase_Variable_EmptyBase::end(&raw mut (*this).locals_);
            while !begin_1.op_eq(end_1) {
                let local = *ThreadedListBase_Variable_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
                if Variable::mode(local) != variable_mode::kTemporary {
                    Self::AllocateNonParameterLocal(this, local);
                }
                ThreadedListBase_Variable_EmptyBase_Iterator_::base_op_inc_b3c1c(&raw mut begin_1);
            }
            let mut begin_2 = ThreadedListBase_Variable_EmptyBase::base_begin_1acd5(&raw mut (*this).locals_);
            let end_2 = ThreadedListBase_Variable_EmptyBase::end(&raw mut (*this).locals_);
            while !begin_2.op_eq(end_2) {
                let local = *ThreadedListBase_Variable_EmptyBase_Iterator_::op_deref(&raw mut begin_2);
                if Variable::mode(local) == variable_mode::kTemporary {
                    Self::AllocateNonParameterLocal(this, local);
                }
                ThreadedListBase_Variable_EmptyBase_Iterator_::base_op_inc_b3c1c(&raw mut begin_2);
            }
        } else {
            let mut begin_3 = ThreadedListBase_Variable_EmptyBase::base_begin_1acd5(&raw mut (*this).locals_);
            let end_3 = ThreadedListBase_Variable_EmptyBase::end(&raw mut (*this).locals_);
            while !begin_3.op_eq(end_3) {
                let local = *ThreadedListBase_Variable_EmptyBase_Iterator_::op_deref(&raw mut begin_3);
                Self::AllocateNonParameterLocal(this, local);
                ThreadedListBase_Variable_EmptyBase_Iterator_::base_op_inc_b3c1c(&raw mut begin_3);
            }
        }
        if Self::is_declaration_scope(this) {
            DeclarationScope::AllocateLocals(Self::AsDeclarationScope(this));
        }
    }
}

impl DeclarationScope {
    #[inline(always)]
    pub unsafe fn AllocateLocals(this: *mut Self) {
        // For now, function_ must be allocated at the very end.  If it gets
        // allocated in the context, it must be the last slot in the context,
        // because of the current ScopeInfo implementation (see
        // ScopeInfo::ScopeInfo(FunctionScope* scope) constructor).
        if !(*this).function_.is_null() {
            Scope::MarkMaybeAssignedIfEval(this as *mut Scope, (*this).function_);
            if Scope::MustAllocate(this as *mut Scope, (*this).function_) {
                Scope::AllocateNonParameterLocal(this as *mut Scope, (*this).function_);
            } else {
                (*this).function_ = std::ptr::null_mut::<Variable>();
            }
        }
        if !(*this).new_target_.is_null() {
            Scope::MarkMaybeAssignedIfEval(this as *mut Scope, (*this).new_target_);
            if !Scope::MustAllocate(this as *mut Scope, (*this).new_target_) {
                (*this).new_target_ = std::ptr::null_mut::<Variable>();
            }
        }
        Self::NullifyRareVariableIf_Lambda(
            this,
            declaration_scope_rare_variable::kThisFunction,
            DeclarationScope_AllocateLocals_Lambda { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclarationScope_AllocateLocals_Lambda {
    pub this_: *mut DeclarationScope,
}

impl DeclarationScope_AllocateLocals_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, var: *mut Variable) -> bool {
        Scope::MarkMaybeAssignedIfEval((*this).this_ as *mut Scope, var);
        !Scope::MustAllocate((*this).this_ as *mut Scope, var)
    }
}

impl ModuleScope {
    /// Set MODULE as VariableLocation for all variables that will live in a
    /// module's export table.
    pub unsafe fn AllocateModuleVariables(this: *mut Self) {
        let range_1 = SourceTextModuleDescriptor::regular_imports(Self::module(this));
        let mut begin_1 = map_7e33::begin_const(range_1 as *const map_7e33);
        let end_1 = map_7e33::end_const(range_1 as *const map_7e33);
        while __Cr_op_ne_T_T_02a41::<*const AstRawString, *mut SourceTextModuleDescriptor_Entry, __tree_node_a337>(
            begin_1, end_1,
        ) {
            let it = __map_const_iterator::<__tree_const_iterator_ff28>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
            let var = Scope::LookupLocal(this as *mut Scope, (*it).first);
            Variable::AllocateTo(var, MODULE, (*(*it).second).cell_index);
            __map_const_iterator::<__tree_const_iterator_ff28>::op_inc(&raw mut begin_1);
        }
        let range_2 = SourceTextModuleDescriptor::regular_exports(Self::module(this));
        let mut begin_2 = multimap_c7b2::__Cr_begin_const_8918a(range_2 as *const multimap_c7b2);
        let end_2 = multimap_c7b2::__Cr_end_const_fa16b(range_2 as *const multimap_c7b2);
        while __Cr_op_ne_T_T_02a41::<*const AstRawString, *mut SourceTextModuleDescriptor_Entry, __tree_node_a337>(
            begin_2, end_2,
        ) {
            let it = __map_const_iterator::<__tree_const_iterator_ff28>::__Cr_op_deref_const_ff0ab(&raw const begin_2);
            let var = Scope::LookupLocal(this as *mut Scope, (*it).first);
            Variable::AllocateTo(var, MODULE, (*(*it).second).cell_index);
            __map_const_iterator::<__tree_const_iterator_ff28>::op_inc(&raw mut begin_2);
        }
    }
}

impl Scope {
    /// An ID that uniquely identifies this scope within the script. Inner scopes
    /// have a higher ID than their outer scopes. ScopeInfo created from a scope
    /// has the same ID as the scope.
    /// Needs to be kept in sync with ScopeInfo::UniqueIdInScript and
    /// SharedFunctionInfo::UniqueIdInScript.
    pub unsafe fn UniqueIdInScript(this: *const Self) -> i32 {
        // Script scopes start "before" the script to avoid clashing with a scope that
        // starts on character 0.
        if Self::is_script_scope(this) || Self::scope_type(this) == EVAL_SCOPE || Self::scope_type(this) == MODULE_SCOPE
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
            return Self::start_position(this).wrapping_add(IsDefaultConstructor(DeclarationScope::function_kind(
                Self::AsDeclarationScope_const(this),
            )) as i32);
        }
        Self::start_position(this)
    }

    pub unsafe fn AllocateVariablesRecursively(this: *mut Self) {
        Self::internal_ForEach_Lambda_Lambda_1689_2f95a(this, Scope_AllocateVariablesRecursively_Lambda { _empty: 0 });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scope_AllocateVariablesRecursively_Lambda {
    pub _empty: u8,
}

impl Scope_AllocateVariablesRecursively_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, scope: *mut Scope) -> Scope_Iteration {
        if WasLazilyParsed(scope) {
            return Scope::kContinue;
        }
        // Allocate variables for this scope.
        // Parameters must be allocated first, if any.
        if Scope::is_declaration_scope(scope) {
            DeclarationScope::AllocateReceiver(Scope::AsDeclarationScope(scope));
            if Scope::is_function_scope(scope) {
                DeclarationScope::AllocateParameterLocals(Scope::AsDeclarationScope(scope));
            }
        }
        Scope::AllocateNonParameterLocalsAndDeclaredGlobals(scope);
        // If we need a context, ensure num_heap_slots_ includes space for the
        // context header.
        if (*scope).num_heap_slots_ > 0
            || Scope::HasContextExtensionSlot(scope)
            || Scope::ForceContextForLanguageMode(scope)
        {
            (*scope).num_heap_slots_ = (*scope).num_heap_slots_.wrapping_add(Scope::ContextHeaderLength(scope));
        }
        // If the number of context slots are over the function context threshold,
        // do not allocate context cells.
        if Scope::is_function_scope(scope)
            && Scope::ContextLocalCount(scope) > (*v8_flags.p()).function_context_cells_max_size.to_i32()
        {
            Scope::set_has_context_cells(scope, false);
        }
        Scope::kDescend
    }
}

impl Scope {
    pub unsafe fn AllocateScopeInfosRecursively_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        outer_scope: MaybeHandle<ScopeInfo>,
        scope_infos_to_reuse: *mut unordered_map_i32_Handle_ScopeInfo,
    ) {
        let mut next_outer_scope = outer_scope;
        let it = unordered_map_i32_Handle_ScopeInfo::__Cr_find_i32_ref_d55e1(
            scope_infos_to_reuse,
            &Self::UniqueIdInScript(this),
        );
        if !__Cr_op_eq_T_T_95895::<i32, Handle<ScopeInfo>>(
            it,
            unordered_map_i32_Handle_ScopeInfo::end(scope_infos_to_reuse),
        ) {
            (*this).scope_info_ = (*it.op_arrow()).second;
            let _cmp = base_CmpEQImpl_T_T_424_3247d(
                ScopeInfo::scope_type((*this).scope_info_.internal_op_arrow_const_e867b().op_arrow()),
                (*this).scope_type_,
            );
            rt::check!(_cmp, V8_Fatal, c"scope_info_->scope_type() == scope_type_");
            let _cmp = CmpEQImpl_bool_bool(
                ScopeInfo::HasContext((*this).scope_info_.internal_op_arrow_const_e867b().op_arrow()),
                Self::NeedsContext(this),
            );
            rt::check!(_cmp, V8_Fatal, c"scope_info_->HasContext() == NeedsContext()");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                ScopeInfo::ContextLength((*this).scope_info_.internal_op_arrow_const_e867b().op_arrow()),
                (*this).num_heap_slots_,
            );
            rt::check!(_cmp, V8_Fatal, c"scope_info_->ContextLength() == num_heap_slots_");
            if Self::is_function_scope(this) {
                let function_scope = Self::AsDeclarationScope(this);
                let _cmp = CmpEQImpl_bool_bool(
                    ScopeInfo::HasSimpleParameters((*this).scope_info_.internal_op_arrow_const_e867b().op_arrow()),
                    DeclarationScope::has_simple_parameters(function_scope),
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"scope_info_->HasSimpleParameters() == function_scope->has_simple_parameters()"
                );
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    ScopeInfo::ParameterCount((*this).scope_info_.internal_op_arrow_const_e867b().op_arrow()),
                    DeclarationScope::num_parameters(function_scope),
                );
                rt::check!(_cmp, V8_Fatal, c"scope_info_->ParameterCount() == function_scope->num_parameters()");
            }
        } else if Self::NeedsScopeInfo(this) {
            (*this).scope_info_ = ScopeInfo::Create_Isolate(
                isolate,
                Self::zone(this),
                this,
                MaybeDirectHandle::<ScopeInfo>::internal_new_T_271_1b3f5(outer_scope),
            );
        }
        // The ScopeInfo chain mirrors the context chain, so we only link to the
        // next outer scope that needs a context.
        if Self::NeedsContext(this) {
            next_outer_scope = MaybeHandle::<ScopeInfo>::new_T_39::<ScopeInfo>((*this).scope_info_);
        }
        // Allocate ScopeInfos for inner scopes.
        let mut scope = (*this).inner_scope_;
        while !scope.is_null() {
            if !Self::NeedsContext(this) {
                Self::set_is_hoisted_in_context(scope, Self::is_hoisted_in_context(this));
            }
            if !Self::is_function_scope(scope) || DeclarationScope::ShouldEagerCompile(Self::AsDeclarationScope(scope))
            {
                Self::AllocateScopeInfosRecursively_Isolate(scope, isolate, next_outer_scope, scope_infos_to_reuse);
            } else {
                let scope_it = unordered_map_i32_Handle_ScopeInfo::__Cr_find_i32_ref_d55e1(
                    scope_infos_to_reuse,
                    &Self::UniqueIdInScript(scope),
                );
                if !__Cr_op_eq_T_T_95895::<i32, Handle<ScopeInfo>>(
                    scope_it,
                    unordered_map_i32_Handle_ScopeInfo::end(scope_infos_to_reuse),
                ) {
                    (*scope).scope_info_ = (*scope_it.op_arrow()).second;
                }
            }
            scope = (*scope).sibling_;
        }
    }

    pub unsafe fn AllocateScopeInfosRecursively_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        outer_scope: MaybeHandle<ScopeInfo>,
        scope_infos_to_reuse: *mut unordered_map_i32_Handle_ScopeInfo,
    ) {
        let mut next_outer_scope = outer_scope;
        let it = unordered_map_i32_Handle_ScopeInfo::__Cr_find_i32_ref_d55e1(
            scope_infos_to_reuse,
            &Self::UniqueIdInScript(this),
        );
        if !__Cr_op_eq_T_T_95895::<i32, Handle<ScopeInfo>>(
            it,
            unordered_map_i32_Handle_ScopeInfo::end(scope_infos_to_reuse),
        ) {
            (*this).scope_info_ = (*it.op_arrow()).second;
            let _cmp = base_CmpEQImpl_T_T_424_3247d(
                ScopeInfo::scope_type((*this).scope_info_.internal_op_arrow_const_e867b().op_arrow()),
                (*this).scope_type_,
            );
            rt::check!(_cmp, V8_Fatal, c"scope_info_->scope_type() == scope_type_");
            let _cmp = CmpEQImpl_bool_bool(
                ScopeInfo::HasContext((*this).scope_info_.internal_op_arrow_const_e867b().op_arrow()),
                Self::NeedsContext(this),
            );
            rt::check!(_cmp, V8_Fatal, c"scope_info_->HasContext() == NeedsContext()");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                ScopeInfo::ContextLength((*this).scope_info_.internal_op_arrow_const_e867b().op_arrow()),
                (*this).num_heap_slots_,
            );
            rt::check!(_cmp, V8_Fatal, c"scope_info_->ContextLength() == num_heap_slots_");
            if Self::is_function_scope(this) {
                let function_scope = Self::AsDeclarationScope(this);
                let _cmp = CmpEQImpl_bool_bool(
                    ScopeInfo::HasSimpleParameters((*this).scope_info_.internal_op_arrow_const_e867b().op_arrow()),
                    DeclarationScope::has_simple_parameters(function_scope),
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"scope_info_->HasSimpleParameters() == function_scope->has_simple_parameters()"
                );
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    ScopeInfo::ParameterCount((*this).scope_info_.internal_op_arrow_const_e867b().op_arrow()),
                    DeclarationScope::num_parameters(function_scope),
                );
                rt::check!(_cmp, V8_Fatal, c"scope_info_->ParameterCount() == function_scope->num_parameters()");
            }
        } else if Self::NeedsScopeInfo(this) {
            (*this).scope_info_ = ScopeInfo::Create_LocalIsolate(
                isolate,
                Self::zone(this),
                this,
                MaybeDirectHandle::<ScopeInfo>::internal_new_T_271_1b3f5(outer_scope),
            );
        }
        // The ScopeInfo chain mirrors the context chain, so we only link to the
        // next outer scope that needs a context.
        if Self::NeedsContext(this) {
            next_outer_scope = MaybeHandle::<ScopeInfo>::new_T_39::<ScopeInfo>((*this).scope_info_);
        }
        // Allocate ScopeInfos for inner scopes.
        let mut scope = (*this).inner_scope_;
        while !scope.is_null() {
            if !Self::NeedsContext(this) {
                Self::set_is_hoisted_in_context(scope, Self::is_hoisted_in_context(this));
            }
            if !Self::is_function_scope(scope) || DeclarationScope::ShouldEagerCompile(Self::AsDeclarationScope(scope))
            {
                Self::AllocateScopeInfosRecursively_LocalIsolate(
                    scope,
                    isolate,
                    next_outer_scope,
                    scope_infos_to_reuse,
                );
            } else {
                let scope_it = unordered_map_i32_Handle_ScopeInfo::__Cr_find_i32_ref_d55e1(
                    scope_infos_to_reuse,
                    &Self::UniqueIdInScript(scope),
                );
                if !__Cr_op_eq_T_T_95895::<i32, Handle<ScopeInfo>>(
                    scope_it,
                    unordered_map_i32_Handle_ScopeInfo::end(scope_infos_to_reuse),
                ) {
                    (*scope).scope_info_ = (*scope_it.op_arrow()).second;
                }
            }
            scope = (*scope).sibling_;
        }
    }
}

impl DeclarationScope {
    /// Recalculate the private name context chain from the existing skip bit in
    /// preparation for AllocateScopeInfos. Because the private name scope is
    /// implemented with a skip bit for scopes in heritage position, that bit may
    /// need to be recomputed due scopes that do not need contexts.
    pub unsafe fn RecalcPrivateNameContextChain(this: *mut Self) {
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
        Scope::internal_ForEach_Lambda_Lambda_1689_e285a(
            this as *mut Scope,
            DeclarationScope_RecalcPrivateNameContextChain_Lambda { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclarationScope_RecalcPrivateNameContextChain_Lambda {
    pub _empty: u8,
}

impl DeclarationScope_RecalcPrivateNameContextChain_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, scope: *mut Scope) -> Scope_Iteration {
        let outer = Scope::outer_scope(scope);
        if outer.is_null() {
            return Scope::kDescend;
        }
        if !Scope::NeedsContext(outer) {
            Scope::set_private_name_lookup_skips_outer_class(
                scope,
                Scope::private_name_lookup_skips_outer_class(outer),
            );
        }
        if !Scope::is_function_scope(scope) || DeclarationScope::ShouldEagerCompile(Scope::AsDeclarationScope(scope)) {
            return Scope::kDescend;
        }
        Scope::kContinue
    }
}

impl DeclarationScope {
    pub unsafe fn RecordNeedsPrivateNameContextChainRecalc(this: *mut Self) {
        let mut scope = this;
        while !scope.is_null() {
            if Self::needs_private_name_context_chain_recalc(scope) {
                return;
            }
            Self::set_needs_private_name_context_chain_recalc(scope, true);
            scope = if !Scope::outer_scope(scope as *const Scope).is_null() {
                Scope::GetClosureScope(Scope::outer_scope(scope as *const Scope))
            } else {
                std::ptr::null_mut::<Self>()
            };
        }
    }

    /// Allocate ScopeInfos for top scope and any inner scopes that need them.
    /// Does nothing if ScopeInfo is already allocated.
    pub unsafe fn AllocateScopeInfos_Isolate(
        parse_info: *mut ParseInfo,
        script: DirectHandle<Script>,
        isolate: *mut Isolate,
    ) {
        let scope = FunctionLiteral::scope(ParseInfo::literal(parse_info));
        // No one else should have allocated a scope info for this scope yet.
        let mut outer_scope = MaybeHandle::<ScopeInfo>::new();
        if !(*scope).base.outer_scope_.is_null() {
            let outer = Scope::GetOuterScopeWithContext(scope as *mut Scope);
            if !outer.is_null() {
                outer_scope = MaybeHandle::<ScopeInfo>::new_T_39::<ScopeInfo>((*outer).scope_info_);
                rt::check!(
                    !ScopeInfo::IsEmpty(outer_scope.ToHandleChecked().internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!outer_scope.ToHandleChecked()->IsEmpty()"
                );
            }
        }
        let infos = Script::infos(script.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let mut scope_infos_to_reuse = unordered_map_i32_Handle_ScopeInfo::new();
        let _scope_infos_to_reuse = rt::guard(&raw mut scope_infos_to_reuse);
        if *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            infos.op_arrow() as *const FixedArrayBase
        )) != 0
        {
            let parse_info_sfi =
                FunctionLiteral::shared_function_info(ParseInfo::literal(parse_info)).internal_op_deref_const_a21ff();
            let outer: internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject> =
                if SharedFunctionInfo::HasOuterScopeInfo(parse_info_sfi.op_arrow()) {
                    SharedFunctionInfo::GetOuterScopeInfo(parse_info_sfi.op_arrow())
                } else {
                    internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::new()
                };
            // Look at all inner functions whether they have scope infos that we should
            // reuse. Also look at the compiled function itself, and reuse its function
            // scope info if it exists.
            let mut i = FunctionLiteral::function_literal_id(ParseInfo::literal(parse_info));
            while i <= ParseInfo::max_info_id(parse_info) {
                'next: {
                    let maybe_info =
                        TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_AcquireLoadTag_const_546b8(
                            infos.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                            i as u32,
                            kAcquireLoad,
                        );
                    if maybe_info.base.IsWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
                        let info = Tagged_Object::new_TaggedImpl_1_usize(
                            maybe_info
                                .base
                                .GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
                                .base,
                        );
                        let mut scope_info: internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject> =
                            if Is_SharedFunctionInfo_Object(info) {
                                let sfi = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                                    info,
                                    SourceLocation::CurrentIfDebug(),
                                );
                                if SharedFunctionInfo::HasScopeInfo(sfi.op_arrow()) {
                                    SharedFunctionInfo::scope_info(sfi.op_arrow())
                                } else if SharedFunctionInfo::HasOuterScopeInfo(sfi.op_arrow()) {
                                    SharedFunctionInfo::GetOuterScopeInfo(sfi.op_arrow())
                                } else {
                                    break 'next;
                                }
                            } else {
                                internal_Cast_Tagged_Object_SourceLocation_520_19179::<ScopeInfo>(
                                    info,
                                    SourceLocation::CurrentIfDebug(),
                                )
                            };
                        loop {
                            if scope_info.base.base.op_eq::<1>(outer.base.base) {
                                break;
                            }
                            let id = ScopeInfo::UniqueIdInScript(scope_info.op_arrow());
                            let it = unordered_map_i32_Handle_ScopeInfo::__Cr_find_i32_ref_d55e1(
                                &raw mut scope_infos_to_reuse,
                                &raw const id,
                            );
                            if !__Cr_op_eq_T_T_95895::<i32, Handle<ScopeInfo>>(
                                it,
                                unordered_map_i32_Handle_ScopeInfo::end(&raw mut scope_infos_to_reuse),
                            ) {
                                if (*it.op_arrow())
                                    .second
                                    .internal_op_deref_const_a21ff()
                                    .base
                                    .base
                                    .op_eq::<1>(scope_info.base.base)
                                {
                                    break;
                                }
                                // TODO(crbug.com/401059828): remove once crashes are gone.
                                let mut last_checked_field_index: i32 = 0;
                                let equal_scopes = ScopeInfo::Equals(
                                    (*it.op_arrow()).second.internal_op_arrow_const_e867b().op_arrow(),
                                    scope_info,
                                    &raw mut last_checked_field_index,
                                );
                                let mut script_name_or_url = unique_ptr_i8_array::__Cr_new_435_2f58f();
                                let _script_name_or_url = rt::guard(&raw mut script_name_or_url);
                                let mut script_name_or_url_length: usize = 0;
                                if IsString(Script::GetNameOrSourceURL(
                                    script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                )) {
                                    unique_ptr_i8_array::__Cr_op_assign_T_2ad63(
                                        &raw mut script_name_or_url,
                                        &mut rt::scoped(String_::ToCString(
                                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                                                Script::GetNameOrSourceURL(
                                                    script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                                ),
                                                SourceLocation::CurrentIfDebug(),
                                            )
                                            .op_arrow(),
                                            &raw mut script_name_or_url_length,
                                        ))
                                        .0,
                                    );
                                }
                                let mut script_source = unique_ptr_i8_array::__Cr_new_435_2f58f();
                                let _script_source = rt::guard(&raw mut script_source);
                                let mut script_source_length: usize = 0;
                                let mut function_source = unique_ptr_i8_array::__Cr_new_435_2f58f();
                                let _function_source = rt::guard(&raw mut function_source);
                                let mut function_source_length: usize = 0;
                                if IsString_Tagged_HeapObject(
                                    Script::source(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
                                ) {
                                    unique_ptr_i8_array::__Cr_op_assign_T_2ad63(
                                        &raw mut script_source,
                                        &mut rt::scoped(String_::ToCString(
                                            internal_Cast_T_SourceLocation_520_31341::<
                                                internal_Union_e13b5<String_, Undefined>,
                                                String_,
                                            >(
                                                Script::source(
                                                    script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                                ),
                                                SourceLocation::CurrentIfDebug(),
                                            )
                                            .op_arrow(),
                                            &raw mut script_source_length,
                                        ))
                                        .0,
                                    );
                                    unique_ptr_i8_array::__Cr_op_assign_T_2ad63(
                                        &raw mut function_source,
                                        &mut rt::scoped(String_::ToCString_u32(
                                            internal_Cast_T_SourceLocation_520_31341::<
                                                internal_Union_e13b5<String_, Undefined>,
                                                String_,
                                            >(
                                                Script::source(
                                                    script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                                ),
                                                SourceLocation::CurrentIfDebug(),
                                            )
                                            .op_arrow(),
                                            SharedFunctionInfo::StartPosition(parse_info_sfi.op_arrow()) as u32,
                                            SharedFunctionInfo::EndPosition(parse_info_sfi.op_arrow()).wrapping_sub(
                                                SharedFunctionInfo::StartPosition(parse_info_sfi.op_arrow()),
                                            ) as u32,
                                            &raw mut function_source_length,
                                        ))
                                        .0,
                                    );
                                }
                                rt::local!(data, vector_ElementOfImplCorpusType);
                                vector_ElementOfImplCorpusType::__Cr_ctor_T_494ed(
                                    data,
                                    initializer_list::<usize> {
                                        __begin_: &[
                                            HeapObject::ptr(scope_info.op_arrow() as *const HeapObject),
                                            HeapObject::ptr(
                                                (*it.op_arrow()).second.internal_op_arrow_const_e867b().op_arrow()
                                                    as *const HeapObject,
                                            ),
                                            equal_scopes as usize,
                                            last_checked_field_index as usize,
                                            parse_info_sfi.base.base.ptr(),
                                            outer.base.base.ptr(),
                                            0xcafe0000usize,
                                            infos.base.base.ptr(),
                                            FunctionLiteral::function_literal_id(ParseInfo::literal(parse_info))
                                                as usize,
                                            ParseInfo::max_info_id(parse_info) as usize,
                                            i as usize,
                                            0xcafe0001usize,
                                            info.base.ptr(),
                                            id as usize,
                                            if outer_scope.base.is_null() {
                                                0usize
                                            } else {
                                                HeapObject::ptr(
                                                    outer_scope
                                                        .ToHandleChecked()
                                                        .internal_op_arrow_const_e867b()
                                                        .op_arrow()
                                                        as *const HeapObject,
                                                )
                                            },
                                            0xcafe0002usize,
                                            if ScopeInfo::HasOuterScopeInfo(scope_info.op_arrow()) {
                                                ScopeInfo::OuterScopeInfo(scope_info.op_arrow()).base.base.ptr()
                                            } else {
                                                0usize
                                            },
                                            if ScopeInfo::HasOuterScopeInfo(
                                                (*it.op_arrow()).second.internal_op_arrow_const_e867b().op_arrow(),
                                            ) {
                                                ScopeInfo::OuterScopeInfo(
                                                    (*it.op_arrow()).second.internal_op_arrow_const_e867b().op_arrow(),
                                                )
                                                .base
                                                .base
                                                .ptr()
                                            } else {
                                                0usize
                                            },
                                            0xcafe0003usize,
                                            HeapObject::ptr(
                                                script.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                                    as *const HeapObject,
                                            ),
                                            Script::GetNameOrSourceURL(
                                                script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                            )
                                            .base
                                            .ptr(),
                                            SharedFunctionInfo::StartPosition(parse_info_sfi.op_arrow()) as usize,
                                            SharedFunctionInfo::EndPosition(parse_info_sfi.op_arrow()) as usize,
                                            0xcafe0004usize,
                                            Script::source(
                                                script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                            )
                                            .base
                                            .base
                                            .ptr(),
                                            script_source.get() as usize,
                                            script_source_length,
                                            script_source
                                                .get()
                                                .offset(SharedFunctionInfo::StartPosition(parse_info_sfi.op_arrow())
                                                    as isize) as usize,
                                            script_source
                                                .get()
                                                .offset(
                                                    SharedFunctionInfo::EndPosition(parse_info_sfi.op_arrow()) as isize
                                                ) as usize,
                                            0xcafe0005usize,
                                            SharedFunctionInfo::Name(parse_info_sfi.op_arrow()).base.base.ptr(),
                                            function_source.get() as usize,
                                            function_source_length,
                                            function_source.get().add(function_source_length) as usize,
                                            0xcafe0006usize,
                                            script_name_or_url_length,
                                            script_name_or_url.get() as usize,
                                            script_name_or_url.get().add(script_name_or_url_length) as usize,
                                            0xcafeffffusize,
                                        ] as *const [usize; 39]
                                            as *const usize,
                                        __size_: 39,
                                    },
                                );
                                let _data = rt::guard(data);
                                let main_thread_isolate = Isolate::GetMainThreadIsolateUnsafe(isolate);
                                let mode = StackTraceFailureMessage::kIncludeStackTrace;
                                rt::local!(message, StackTraceFailureMessage);
                                StackTraceFailureMessage::ctor_usize_ptr(
                                    message,
                                    main_thread_isolate,
                                    mode,
                                    vector_ElementOfImplCorpusType::op_index(data, 0),
                                    vector_ElementOfImplCorpusType::size(data),
                                );
                                StackTraceFailureMessage::Print(message);
                                if equal_scopes {
                                    // Proceed execution if the scopes are structurally equal.
                                    // isolate->PushStackTraceAndContinue(...);
                                    let this_1 = V8::GetCurrentPlatform();
                                    ((**(this_1 as *const *const Platform_vtable)).DumpWithoutCrashing)(this_1);
                                    break;
                                }
                                // The scopes are different, stop here.
                                // isolate->PushStackTraceAndDie(...);
                                OS::Abort();
                            }
                            *unordered_map_i32_Handle_ScopeInfo::__Cr_op_index_i32_ref_891ba(
                                &raw mut scope_infos_to_reuse,
                                &raw const id,
                            ) = internal_handle_T_Isolate_ptr_72_3c72b::<ScopeInfo>(scope_info, isolate);
                            if !ScopeInfo::HasOuterScopeInfo(scope_info.op_arrow()) {
                                break;
                            }
                            scope_info = ScopeInfo::OuterScopeInfo(scope_info.op_arrow());
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        Scope::AllocateScopeInfosRecursively_Isolate(
            scope as *mut Scope,
            isolate,
            outer_scope,
            &raw mut scope_infos_to_reuse,
        );
        // The debugger expects all shared function infos to contain a scope info.
        // Since the top-most scope will end up in a shared function info, make sure
        // it has one, even if it doesn't need a scope info.
        // TODO(yangguo): Remove this requirement.
        if (*scope).base.scope_info_.base.is_null() {
            (*scope).base.scope_info_ = ScopeInfo::Create_Isolate(
                isolate,
                Scope::zone(scope as *const Scope),
                scope as *mut Scope,
                MaybeDirectHandle::<ScopeInfo>::internal_new_T_271_1b3f5(outer_scope),
            );
        }
    }

    pub unsafe fn AllocateScopeInfos_LocalIsolate(
        parse_info: *mut ParseInfo,
        script: DirectHandle<Script>,
        isolate: *mut LocalIsolate,
    ) {
        let scope = FunctionLiteral::scope(ParseInfo::literal(parse_info));
        // No one else should have allocated a scope info for this scope yet.
        let mut outer_scope = MaybeHandle::<ScopeInfo>::new();
        if !(*scope).base.outer_scope_.is_null() {
            let outer = Scope::GetOuterScopeWithContext(scope as *mut Scope);
            if !outer.is_null() {
                outer_scope = MaybeHandle::<ScopeInfo>::new_T_39::<ScopeInfo>((*outer).scope_info_);
                rt::check!(
                    !ScopeInfo::IsEmpty(outer_scope.ToHandleChecked().internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!outer_scope.ToHandleChecked()->IsEmpty()"
                );
            }
        }
        let infos = Script::infos(script.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let mut scope_infos_to_reuse = unordered_map_i32_Handle_ScopeInfo::new();
        let _scope_infos_to_reuse = rt::guard(&raw mut scope_infos_to_reuse);
        if *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            infos.op_arrow() as *const FixedArrayBase
        )) != 0
        {
            let parse_info_sfi =
                FunctionLiteral::shared_function_info(ParseInfo::literal(parse_info)).internal_op_deref_const_a21ff();
            let outer: internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject> =
                if SharedFunctionInfo::HasOuterScopeInfo(parse_info_sfi.op_arrow()) {
                    SharedFunctionInfo::GetOuterScopeInfo(parse_info_sfi.op_arrow())
                } else {
                    internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::new()
                };
            // Look at all inner functions whether they have scope infos that we should
            // reuse. Also look at the compiled function itself, and reuse its function
            // scope info if it exists.
            let mut i = FunctionLiteral::function_literal_id(ParseInfo::literal(parse_info));
            while i <= ParseInfo::max_info_id(parse_info) {
                'next: {
                    let maybe_info =
                        TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_AcquireLoadTag_const_546b8(
                            infos.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                            i as u32,
                            kAcquireLoad,
                        );
                    if maybe_info.base.IsWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
                        let info = Tagged_Object::new_TaggedImpl_1_usize(
                            maybe_info
                                .base
                                .GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
                                .base,
                        );
                        let mut scope_info: internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject> =
                            if Is_SharedFunctionInfo_Object(info) {
                                let sfi = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                                    info,
                                    SourceLocation::CurrentIfDebug(),
                                );
                                if SharedFunctionInfo::HasScopeInfo(sfi.op_arrow()) {
                                    SharedFunctionInfo::scope_info(sfi.op_arrow())
                                } else if SharedFunctionInfo::HasOuterScopeInfo(sfi.op_arrow()) {
                                    SharedFunctionInfo::GetOuterScopeInfo(sfi.op_arrow())
                                } else {
                                    break 'next;
                                }
                            } else {
                                internal_Cast_Tagged_Object_SourceLocation_520_19179::<ScopeInfo>(
                                    info,
                                    SourceLocation::CurrentIfDebug(),
                                )
                            };
                        loop {
                            if scope_info.base.base.op_eq::<1>(outer.base.base) {
                                break;
                            }
                            let id = ScopeInfo::UniqueIdInScript(scope_info.op_arrow());
                            let it = unordered_map_i32_Handle_ScopeInfo::__Cr_find_i32_ref_d55e1(
                                &raw mut scope_infos_to_reuse,
                                &raw const id,
                            );
                            if !__Cr_op_eq_T_T_95895::<i32, Handle<ScopeInfo>>(
                                it,
                                unordered_map_i32_Handle_ScopeInfo::end(&raw mut scope_infos_to_reuse),
                            ) {
                                if (*it.op_arrow())
                                    .second
                                    .internal_op_deref_const_a21ff()
                                    .base
                                    .base
                                    .op_eq::<1>(scope_info.base.base)
                                {
                                    break;
                                }
                                // TODO(crbug.com/401059828): remove once crashes are gone.
                                let mut last_checked_field_index: i32 = 0;
                                let equal_scopes = ScopeInfo::Equals(
                                    (*it.op_arrow()).second.internal_op_arrow_const_e867b().op_arrow(),
                                    scope_info,
                                    &raw mut last_checked_field_index,
                                );
                                let mut script_name_or_url = unique_ptr_i8_array::__Cr_new_435_2f58f();
                                let _script_name_or_url = rt::guard(&raw mut script_name_or_url);
                                let mut script_name_or_url_length: usize = 0;
                                if IsString(Script::GetNameOrSourceURL(
                                    script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                )) {
                                    unique_ptr_i8_array::__Cr_op_assign_T_2ad63(
                                        &raw mut script_name_or_url,
                                        &mut rt::scoped(String_::ToCString(
                                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                                                Script::GetNameOrSourceURL(
                                                    script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                                ),
                                                SourceLocation::CurrentIfDebug(),
                                            )
                                            .op_arrow(),
                                            &raw mut script_name_or_url_length,
                                        ))
                                        .0,
                                    );
                                }
                                let mut script_source = unique_ptr_i8_array::__Cr_new_435_2f58f();
                                let _script_source = rt::guard(&raw mut script_source);
                                let mut script_source_length: usize = 0;
                                let mut function_source = unique_ptr_i8_array::__Cr_new_435_2f58f();
                                let _function_source = rt::guard(&raw mut function_source);
                                let mut function_source_length: usize = 0;
                                if IsString_Tagged_HeapObject(
                                    Script::source(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
                                ) {
                                    unique_ptr_i8_array::__Cr_op_assign_T_2ad63(
                                        &raw mut script_source,
                                        &mut rt::scoped(String_::ToCString(
                                            internal_Cast_T_SourceLocation_520_31341::<
                                                internal_Union_e13b5<String_, Undefined>,
                                                String_,
                                            >(
                                                Script::source(
                                                    script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                                ),
                                                SourceLocation::CurrentIfDebug(),
                                            )
                                            .op_arrow(),
                                            &raw mut script_source_length,
                                        ))
                                        .0,
                                    );
                                    unique_ptr_i8_array::__Cr_op_assign_T_2ad63(
                                        &raw mut function_source,
                                        &mut rt::scoped(String_::ToCString_u32(
                                            internal_Cast_T_SourceLocation_520_31341::<
                                                internal_Union_e13b5<String_, Undefined>,
                                                String_,
                                            >(
                                                Script::source(
                                                    script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                                ),
                                                SourceLocation::CurrentIfDebug(),
                                            )
                                            .op_arrow(),
                                            SharedFunctionInfo::StartPosition(parse_info_sfi.op_arrow()) as u32,
                                            SharedFunctionInfo::EndPosition(parse_info_sfi.op_arrow()).wrapping_sub(
                                                SharedFunctionInfo::StartPosition(parse_info_sfi.op_arrow()),
                                            ) as u32,
                                            &raw mut function_source_length,
                                        ))
                                        .0,
                                    );
                                }
                                rt::local!(data, vector_ElementOfImplCorpusType);
                                vector_ElementOfImplCorpusType::__Cr_ctor_T_494ed(
                                    data,
                                    initializer_list::<usize> {
                                        __begin_: &[
                                            HeapObject::ptr(scope_info.op_arrow() as *const HeapObject),
                                            HeapObject::ptr(
                                                (*it.op_arrow()).second.internal_op_arrow_const_e867b().op_arrow()
                                                    as *const HeapObject,
                                            ),
                                            equal_scopes as usize,
                                            last_checked_field_index as usize,
                                            parse_info_sfi.base.base.ptr(),
                                            outer.base.base.ptr(),
                                            0xcafe0000usize,
                                            infos.base.base.ptr(),
                                            FunctionLiteral::function_literal_id(ParseInfo::literal(parse_info))
                                                as usize,
                                            ParseInfo::max_info_id(parse_info) as usize,
                                            i as usize,
                                            0xcafe0001usize,
                                            info.base.ptr(),
                                            id as usize,
                                            if outer_scope.base.is_null() {
                                                0usize
                                            } else {
                                                HeapObject::ptr(
                                                    outer_scope
                                                        .ToHandleChecked()
                                                        .internal_op_arrow_const_e867b()
                                                        .op_arrow()
                                                        as *const HeapObject,
                                                )
                                            },
                                            0xcafe0002usize,
                                            if ScopeInfo::HasOuterScopeInfo(scope_info.op_arrow()) {
                                                ScopeInfo::OuterScopeInfo(scope_info.op_arrow()).base.base.ptr()
                                            } else {
                                                0usize
                                            },
                                            if ScopeInfo::HasOuterScopeInfo(
                                                (*it.op_arrow()).second.internal_op_arrow_const_e867b().op_arrow(),
                                            ) {
                                                ScopeInfo::OuterScopeInfo(
                                                    (*it.op_arrow()).second.internal_op_arrow_const_e867b().op_arrow(),
                                                )
                                                .base
                                                .base
                                                .ptr()
                                            } else {
                                                0usize
                                            },
                                            0xcafe0003usize,
                                            HeapObject::ptr(
                                                script.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                                    as *const HeapObject,
                                            ),
                                            Script::GetNameOrSourceURL(
                                                script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                            )
                                            .base
                                            .ptr(),
                                            SharedFunctionInfo::StartPosition(parse_info_sfi.op_arrow()) as usize,
                                            SharedFunctionInfo::EndPosition(parse_info_sfi.op_arrow()) as usize,
                                            0xcafe0004usize,
                                            Script::source(
                                                script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                            )
                                            .base
                                            .base
                                            .ptr(),
                                            script_source.get() as usize,
                                            script_source_length,
                                            script_source
                                                .get()
                                                .offset(SharedFunctionInfo::StartPosition(parse_info_sfi.op_arrow())
                                                    as isize) as usize,
                                            script_source
                                                .get()
                                                .offset(
                                                    SharedFunctionInfo::EndPosition(parse_info_sfi.op_arrow()) as isize
                                                ) as usize,
                                            0xcafe0005usize,
                                            SharedFunctionInfo::Name(parse_info_sfi.op_arrow()).base.base.ptr(),
                                            function_source.get() as usize,
                                            function_source_length,
                                            function_source.get().add(function_source_length) as usize,
                                            0xcafe0006usize,
                                            script_name_or_url_length,
                                            script_name_or_url.get() as usize,
                                            script_name_or_url.get().add(script_name_or_url_length) as usize,
                                            0xcafeffffusize,
                                        ] as *const [usize; 39]
                                            as *const usize,
                                        __size_: 39,
                                    },
                                );
                                let _data = rt::guard(data);
                                let main_thread_isolate = LocalIsolate::GetMainThreadIsolateUnsafe(isolate);
                                let mode = StackTraceFailureMessage::kDontIncludeStackTrace;
                                rt::local!(message, StackTraceFailureMessage);
                                StackTraceFailureMessage::ctor_usize_ptr(
                                    message,
                                    main_thread_isolate,
                                    mode,
                                    vector_ElementOfImplCorpusType::op_index(data, 0),
                                    vector_ElementOfImplCorpusType::size(data),
                                );
                                StackTraceFailureMessage::Print(message);
                                if equal_scopes {
                                    // Proceed execution if the scopes are structurally equal.
                                    // isolate->PushStackTraceAndContinue(...);
                                    let this_1 = V8::GetCurrentPlatform();
                                    ((**(this_1 as *const *const Platform_vtable)).DumpWithoutCrashing)(this_1);
                                    break;
                                }
                                // The scopes are different, stop here.
                                // isolate->PushStackTraceAndDie(...);
                                OS::Abort();
                            }
                            *unordered_map_i32_Handle_ScopeInfo::__Cr_op_index_i32_ref_891ba(
                                &raw mut scope_infos_to_reuse,
                                &raw const id,
                            ) = handle_T_LocalIsolate_ptr_77::<ScopeInfo>(scope_info, isolate);
                            if !ScopeInfo::HasOuterScopeInfo(scope_info.op_arrow()) {
                                break;
                            }
                            scope_info = ScopeInfo::OuterScopeInfo(scope_info.op_arrow());
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        Scope::AllocateScopeInfosRecursively_LocalIsolate(
            scope as *mut Scope,
            isolate,
            outer_scope,
            &raw mut scope_infos_to_reuse,
        );
        // The debugger expects all shared function infos to contain a scope info.
        // Since the top-most scope will end up in a shared function info, make sure
        // it has one, even if it doesn't need a scope info.
        // TODO(yangguo): Remove this requirement.
        if (*scope).base.scope_info_.base.is_null() {
            (*scope).base.scope_info_ = ScopeInfo::Create_LocalIsolate(
                isolate,
                Scope::zone(scope as *const Scope),
                scope as *mut Scope,
                MaybeDirectHandle::<ScopeInfo>::internal_new_T_271_1b3f5(outer_scope),
            );
        }
    }
}

impl Scope {
    pub unsafe fn ContextLocalCount(this: *const Self) -> i32 {
        if Self::num_heap_slots(this) == 0 {
            return 0;
        }
        let function: *mut Variable = if Self::is_function_scope(this) {
            DeclarationScope::function_var(Self::AsDeclarationScope_const(this))
        } else {
            std::ptr::null_mut::<Variable>()
        };
        let is_function_var_in_context = !function.is_null() && Variable::IsContextSlot(function);
        Self::num_heap_slots(this)
            .wrapping_sub(Self::ContextHeaderLength(this))
            .wrapping_sub(if is_function_var_in_context { 1 } else { 0 })
    }
}

pub unsafe fn IsComplementaryAccessorPair(a: VariableMode, b: VariableMode) -> bool {
    match a {
        variable_mode::kPrivateGetterOnly => b == variable_mode::kPrivateSetterOnly,
        variable_mode::kPrivateSetterOnly => b == variable_mode::kPrivateGetterOnly,
        _ => false,
    }
}

impl ClassScope {
    /// Declare a private name in the private name map and add it to the
    /// local variables of this scope.
    pub unsafe fn DeclarePrivateName(
        this: *mut Self,
        name: *const AstRawString,
        mode: VariableMode,
        is_static_flag: IsStaticFlag,
        was_added: *mut bool,
    ) -> *mut Variable {
        let result = VariableMap::Declare(
            &raw mut (*Self::EnsureRareData(this)).private_name_map,
            Scope::zone(this as *const Scope),
            this as *mut Scope,
            name,
            mode,
            NORMAL_VARIABLE,
            kNeedsInitialization,
            kNotAssigned,
            is_static_flag,
            was_added,
        );
        if *was_added {
            ThreadedListBase_Variable_EmptyBase::Add_Variable_ptr(&raw mut (*this).base.locals_, result);
            if Variable::is_static(result) && IsPrivateMethodOrAccessorVariableMode(Variable::mode(result)) {
                Self::set_has_static_private_methods(this, true);
            }
        } else if IsComplementaryAccessorPair(Variable::mode(result), mode)
            && Variable::is_static_flag(result) == is_static_flag
        {
            *was_added = true;
            Variable::set_mode(result, variable_mode::kPrivateGetterAndSetter);
        }
        Variable::ForceContextAllocation(result);
        result
    }

    /// Lookup a private name from the local private name map of the current
    /// scope.
    pub unsafe fn LookupLocalPrivateName(this: *mut Self, name: *const AstRawString) -> *mut Variable {
        let rare_data = Self::GetRareData(this);
        if rare_data.is_null() {
            return std::ptr::null_mut::<Variable>();
        }
        VariableMap::Lookup(&raw mut (*rare_data).private_name_map, name)
    }

    /// Get the current tail of unresolved private names to be used to
    /// reset the tail.
    pub unsafe fn GetUnresolvedPrivateNameTail(
        this: *mut Self,
    ) -> ThreadedListBase_Iterator_<VariableProxy, VariableProxy_UnresolvedNext> {
        let rare_data = Self::GetRareData(this);
        if rare_data.is_null() {
            return ThreadedListBase_Iterator_::<VariableProxy, VariableProxy_UnresolvedNext>::new();
        }
        ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::end(
            &raw mut (*rare_data).unresolved_private_names,
        )
    }

    /// Reset the tail of unresolved private names, discard everything
    /// between the tail passed into this method and the current tail.
    pub unsafe fn ResetUnresolvedPrivateNameTail(
        this: *mut Self,
        tail: ThreadedListBase_Iterator_<VariableProxy, VariableProxy_UnresolvedNext>,
    ) {
        let rare_data = Self::GetRareData(this);
        if rare_data.is_null()
            || ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::end(
                &raw mut (*rare_data).unresolved_private_names,
            )
            .op_eq(tail)
        {
            return;
        }
        let tail_is_empty =
            tail.op_eq(ThreadedListBase_Iterator_::<VariableProxy, VariableProxy_UnresolvedNext>::new());
        if tail_is_empty {
            // If the saved tail is empty, the list used to be empty, so clear it.
            ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::Clear(
                &raw mut (*rare_data).unresolved_private_names,
            );
        } else {
            ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::Rewind(
                &raw mut (*rare_data).unresolved_private_names,
                tail,
            );
        }
    }

    /// Migrate private names added between the tail passed into this method
    /// and the current tail.
    pub unsafe fn MigrateUnresolvedPrivateNameTail(
        this: *mut Self,
        ast_node_factory: *mut AstNodeFactory,
        tail: ThreadedListBase_Iterator_<VariableProxy, VariableProxy_UnresolvedNext>,
    ) {
        let rare_data = Self::GetRareData(this);
        if rare_data.is_null()
            || ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::end(
                &raw mut (*rare_data).unresolved_private_names,
            )
            .op_eq(tail)
        {
            return;
        }
        rt::local!(migrated_names, ThreadedListBase<VariableProxy, VariableProxy_UnresolvedNext>);
        ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::ctor(migrated_names);
        // If the saved tail is empty, the list used to be empty, so we should
        // migrate everything after the head.
        let tail_is_empty =
            tail.op_eq(ThreadedListBase_Iterator_::<VariableProxy, VariableProxy_UnresolvedNext>::new());
        let mut it: ThreadedListBase_Iterator_<VariableProxy, VariableProxy_UnresolvedNext> = if tail_is_empty {
            ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::base_begin_b5bb6(
                &raw mut (*rare_data).unresolved_private_names,
            )
        } else {
            tail
        };
        while !{
            let a_1 = ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::end(
                &raw mut (*rare_data).unresolved_private_names,
            );
            it.op_eq(a_1)
        } {
            let proxy =
                *ThreadedListBase_Iterator_::<VariableProxy, VariableProxy_UnresolvedNext>::op_deref(&raw mut it);
            let copy = AstNodeFactory::CopyVariableProxy(ast_node_factory, proxy);
            ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::Add_VariableProxy_ptr(
                migrated_names,
                copy,
            );
            ThreadedListBase_Iterator_::<VariableProxy, VariableProxy_UnresolvedNext>::base_op_inc_9b730(&raw mut it);
        }
        // Replace with the migrated copies.
        if tail_is_empty {
            ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::Clear(
                &raw mut (*rare_data).unresolved_private_names,
            );
        } else {
            ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::Rewind(
                &raw mut (*rare_data).unresolved_private_names,
                tail,
            );
        }
        ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::Append(
            &raw mut (*rare_data).unresolved_private_names,
            migrated_names,
        );
    }

    /// Lookup a private name from the scope info of the current scope.
    pub unsafe fn LookupPrivateNameInScopeInfo(this: *mut Self, name: *const AstRawString) -> *mut Variable {
        let mut lookup_result = rt::room!(VariableLookupResult);
        let index = ScopeInfo::ContextSlotIndex_VariableLookupResult_ptr(
            (*this).base.scope_info_.internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<InternalizedString>(
                AstRawString::string(name).internal_op_deref_const_a21ff(),
            ),
            &raw mut lookup_result,
        );
        if index < 0 {
            return std::ptr::null_mut::<Variable>();
        }
        // Add the found private name to the map to speed up subsequent
        // lookups for the same name.
        let mut was_added = false;
        let var =
            Self::DeclarePrivateName(this, name, lookup_result.mode, lookup_result.is_static_flag, &raw mut was_added);
        Variable::AllocateTo(var, CONTEXT, index);
        var
    }

    /// Find the private name declared in the private name map first,
    /// if it cannot be found there, try scope info if there is any.
    /// Returns nullptr if it cannot be found.
    pub unsafe fn LookupPrivateName(this: *mut Self, proxy: *mut VariableProxy) -> *mut Variable {
        {
            rt::local!(scope_iter, PrivateNameScopeIterator);
            PrivateNameScopeIterator::ctor(scope_iter, this as *mut Scope);
            while !PrivateNameScopeIterator::Done(scope_iter) {
                let scope = PrivateNameScopeIterator::GetScope(scope_iter);
                // Try finding it in the private name map first, if it can't be found,
                // try the deserialized scope info.
                let mut var = Self::LookupLocalPrivateName(scope, VariableProxy::raw_name(proxy));
                if var.is_null() && !(*scope).base.scope_info_.base.is_null() {
                    var = Self::LookupPrivateNameInScopeInfo(scope, VariableProxy::raw_name(proxy));
                }
                if !var.is_null() {
                    return var;
                }
                PrivateNameScopeIterator::Next(scope_iter);
            }
        }
        std::ptr::null_mut::<Variable>()
    }

    /// Try resolving all unresolved private names found in the current scope.
    /// Called from DeclarationScope::AllocateVariables() when reparsing a
    /// method to generate code or when eval() is called to access private names.
    /// If there are any private names that cannot be resolved, returns false.
    pub unsafe fn ResolvePrivateNames(this: *mut Self, info: *mut ParseInfo) -> bool {
        let rare_data = Self::GetRareData(this);
        if rare_data.is_null()
            || ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::is_empty(
                &raw const (*rare_data).unresolved_private_names,
            )
        {
            return true;
        }
        let list = &raw mut (*rare_data).unresolved_private_names;
        let mut begin_1 = ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::base_begin_b5bb6(list);
        let end_1 = ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::end(list);
        while !begin_1.op_eq(end_1) {
            let proxy =
                *ThreadedListBase_Iterator_::<VariableProxy, VariableProxy_UnresolvedNext>::op_deref(&raw mut begin_1);
            let var = Self::LookupPrivateName(this, proxy);
            if var.is_null() {
                // It's only possible to fail to resolve private names here if
                // this is at the top level or the private name is accessed through eval.
                let loc = VariableProxy::location(proxy);
                PendingCompilationErrorHandler::ReportMessageAt_i32_i32_MessageTemplate_AstRawString_ptr(
                    ParseInfo::pending_error_handler(info),
                    loc.beg_pos,
                    loc.end_pos,
                    message_template::kInvalidPrivateFieldResolution,
                    VariableProxy::raw_name(proxy),
                );
                return false;
            } else {
                VariableProxy::BindTo(proxy, var, variable_proxy_binding_mode::kMarkUse);
            }
            ThreadedListBase_Iterator_::<VariableProxy, VariableProxy_UnresolvedNext>::base_op_inc_9b730(
                &raw mut begin_1,
            );
        }
        // By now all unresolved private names should be resolved so
        // clear the list.
        ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::Clear(list);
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
    pub unsafe fn ResolvePrivateNamesPartially(this: *mut Self) -> *mut VariableProxy {
        let rare_data = Self::GetRareData(this);
        if rare_data.is_null()
            || ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::is_empty(
                &raw const (*rare_data).unresolved_private_names,
            )
        {
            return std::ptr::null_mut::<VariableProxy>();
        }
        rt::local!(private_name_scope_iter, PrivateNameScopeIterator);
        PrivateNameScopeIterator::ctor(private_name_scope_iter, this as *mut Scope);
        PrivateNameScopeIterator::Next(private_name_scope_iter);
        let unresolved = &raw mut (*rare_data).unresolved_private_names;
        let has_private_names = TemplateHashMapImpl_void_ptr_3292::base_capacity_const_bdf93(
            &raw const (*rare_data).private_name_map.base.base,
        ) > 0;
        // If the class itself does not have private names, nor does it have
        // an outer private name scope, then we are certain any private name access
        // inside cannot be resolved.
        if !has_private_names
            && PrivateNameScopeIterator::Done(private_name_scope_iter)
            && !ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::is_empty(unresolved)
        {
            return ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::first(unresolved);
        }
        let mut proxy = ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::first(unresolved);
        while !proxy.is_null() {
            let next = VariableProxy::next_unresolved(proxy);
            ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::Remove(unresolved, proxy);
            let mut var: *mut Variable = std::ptr::null_mut::<Variable>();
            // If we can find private name in the current class scope, we can bind
            // them immediately because it's going to shadow any outer private names.
            if has_private_names {
                var = Self::LookupLocalPrivateName(this, VariableProxy::raw_name(proxy));
                if !var.is_null() {
                    Variable::set_is_used(var);
                    VariableProxy::BindTo(proxy, var, variable_proxy_binding_mode::kMarkUse);
                    // If the variable being accessed is a static private method, we need to
                    // save the class variable in the context to check that the receiver is
                    // the class during runtime.
                    if Variable::is_static(var) && IsPrivateMethodOrAccessorVariableMode(Variable::mode(var)) {
                        Self::set_has_explicit_static_private_methods_access(this, true);
                    }
                }
            }
            // If the current scope does not have declared private names,
            // try looking from the outer class scope later.
            if var.is_null() {
                // There's no outer private name scope so we are certain that the variable
                // cannot be resolved later.
                if PrivateNameScopeIterator::Done(private_name_scope_iter) {
                    return proxy;
                }
                // The private name may be found later in the outer private name scope, so
                // push it to the outer scope.
                PrivateNameScopeIterator::AddUnresolvedPrivateName(private_name_scope_iter, proxy);
            }
            proxy = next;
        }
        std::ptr::null_mut::<VariableProxy>()
    }

    pub unsafe fn DeclareBrandVariable(
        this: *mut Self,
        ast_value_factory: *mut AstValueFactory,
        is_static_flag: IsStaticFlag,
        class_token_pos: i32,
    ) -> *mut Variable {
        let mut was_added = false;
        let brand = Scope::Declare(
            this as *mut Scope,
            Scope::zone(this as *const Scope),
            AstValueFactory::dot_brand_string(ast_value_factory),
            variable_mode::kConst,
            NORMAL_VARIABLE,
            kNeedsInitialization,
            kNotAssigned,
            &raw mut was_added,
        );
        Variable::set_is_static_flag(brand, is_static_flag);
        Variable::ForceContextAllocation(brand);
        Variable::set_is_used(brand);
        (*Self::EnsureRareData(this)).brand = brand;
        Variable::set_initializer_position(brand, class_token_pos);
        brand
    }

    pub unsafe fn DeclareClassVariable(
        this: *mut Self,
        ast_value_factory: *mut AstValueFactory,
        name: *const AstRawString,
        class_token_pos: i32,
    ) -> *mut Variable {
        let mut was_added = false;
        (*this).class_variable_ = Scope::Declare(
            this as *mut Scope,
            Scope::zone(this as *const Scope),
            if AstRawString::IsEmpty(name) { AstValueFactory::dot_string(ast_value_factory) } else { name },
            variable_mode::kConst,
            NORMAL_VARIABLE,
            kNeedsInitialization,
            kNotAssigned,
            &raw mut was_added,
        );
        Variable::set_initializer_position((*this).class_variable_, class_token_pos);
        (*this).class_variable_
    }
}

impl PrivateNameScopeIterator {
    pub unsafe fn ctor(this: *mut Self, start: *mut Scope) {
        (*this).skipped_any_scopes_ = false;
        (*this).start_scope_ = start;
        (*this).current_scope_ = start;
        if !Scope::is_class_scope(start) || ClassScope::IsParsingHeritage(Scope::AsClassScope(start)) {
            Self::Next(this);
        }
    }

    pub unsafe fn Next(this: *mut Self) {
        let mut inner = (*this).current_scope_;
        let mut scope = Scope::outer_scope(inner);
        while !scope.is_null() {
            if Scope::is_class_scope(scope) {
                if !Scope::private_name_lookup_skips_outer_class(inner) {
                    (*this).current_scope_ = scope;
                    return;
                }
                (*this).skipped_any_scopes_ = true;
            }
            inner = scope;
            scope = Scope::outer_scope(scope);
        }
        (*this).current_scope_ = std::ptr::null_mut::<Scope>();
    }

    /// Add an unresolved private name to the current scope.
    pub unsafe fn AddUnresolvedPrivateName(this: *mut Self, proxy: *mut VariableProxy) {
        // During a reparse, current_scope_->already_resolved_ may be true here,
        // because the class scope is deserialized while the function scope inside may
        // be new.
        // Use dynamic lookup for top-level scopes in debug-evaluate.
        if Self::Done(this) {
            Scope::ForceDynamicLookup((*this).start_scope_, proxy);
            return;
        }
        ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::Add_VariableProxy_ptr(
            &raw mut (*ClassScope::EnsureRareData(Self::GetScope(this))).unresolved_private_names,
            proxy,
        );
        // Any closure scope that contain uses of private names that skips over a
        // class scope due to heritage expressions need private name context chain
        // recalculation, since not all scopes require a Context or ScopeInfo. See
        // comment in DeclarationScope::RecalcPrivateNameContextChain.
        if (*this).skipped_any_scopes_ {
            DeclarationScope::RecordNeedsPrivateNameContextChainRecalc(Scope::GetClosureScope((*this).start_scope_));
        }
    }
}

/// A hash map to support fast variable declaration and lookup.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableMap {
    pub base: PointerTemplateHashMapImpl<ZoneAllocationPolicy, TemplateHashMapImpl_void_ptr_3292_Impl>,
}

impl VariableMap {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        PointerTemplateHashMapImpl::<ZoneAllocationPolicy, TemplateHashMapImpl_void_ptr_3292_Impl>::op_assign(
            &raw mut (*this).base,
            other as *mut PointerTemplateHashMapImpl<ZoneAllocationPolicy, TemplateHashMapImpl_void_ptr_3292_Impl>,
        );
        this
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone {
        TemplateHashMapImpl_void_ptr_3292::allocator(&raw const (*this).base.base).zone()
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
    pub outer_scope_: *mut Scope,
    /// an inner scope of this scope
    pub inner_scope_: *mut Scope,
    /// a sibling inner scope of the outer scope of this scope.
    pub sibling_: *mut Scope,
    /// The variables declared in this scope:
    ///
    /// All user-declared variables (incl. parameters).  For script scopes
    /// variables may be implicitly 'declared' by being used (possibly in
    /// an inner scope) with no intervening with statements or eval calls.
    pub variables_: VariableMap,
    /// In case of non-scopeinfo-backed scopes, this contains the variables of the
    /// map above in order of addition.
    pub locals_: ThreadedListBase_Variable_EmptyBase,
    /// Unresolved variables referred to from this scope. The proxies themselves
    /// form a linked list of all unresolved proxies.
    pub unresolved_list_: ThreadedListBase<VariableProxy, VariableProxy_UnresolvedNext>,
    /// Declarations.
    pub decls_: ThreadedListBase_Declaration_EmptyBase,
    /// Serialized scope info support.
    pub scope_info_: Handle<ScopeInfo>,
    /// Source positions.
    pub start_position_: i32,
    pub end_position_: i32,
    /// Computed via AllocateVariables.
    pub num_stack_slots_: i32,
    pub num_heap_slots_: i32,
    /// The scope type.
    pub scope_type_: ScopeType,
    pub flags_: u32,
}

impl Scope {
    #[inline]
    pub unsafe fn from_scope_info(this: *const Self) -> bool { !(*this).scope_info_.base.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scope_Snapshot {
    pub outer_scope_: *mut Scope,
    pub declaration_scope_: *mut Scope,
    pub top_inner_scope_: *mut Scope,
    pub top_unresolved_: ThreadedListBase_Iterator_<VariableProxy, VariableProxy_UnresolvedNext>,
    pub top_local_: ThreadedListBase_Variable_EmptyBase_Iterator_,
    /// While the scope is active, the scope caches the flag values for
    /// outer_scope_ / declaration_scope_ they can be used to know what happened
    /// while parsing the arrow head. If this turns out to be an arrow head, new
    /// values on the respective scopes will be cleared and moved to the inner
    /// scope. Otherwise the cached flags will be merged with the flags from the
    /// arrow head.
    pub calls_eval_: bool,
    pub declaration_scope_calls_eval_: bool,
    pub sloppy_eval_can_extend_vars_: bool,
}

impl rt::Destroy for Scope_Snapshot {
    #[inline(always)]
    unsafe fn destroy(this: *mut Scope_Snapshot) { Scope_Snapshot::dtor(this) }
}

impl Scope_Snapshot {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // Restore eval flags from before the scope was active.
        if (*this).sloppy_eval_can_extend_vars_ {
            Scope::set_is_dynamic_scope((*this).declaration_scope_, true);
            Scope::set_sloppy_eval_can_extend_vars((*this).declaration_scope_, true);
        }
        if (*this).declaration_scope_calls_eval_ {
            Scope::set_calls_eval((*this).declaration_scope_, true);
        }
        if (*this).calls_eval_ {
            Scope::set_calls_eval((*this).outer_scope_, true);
        }
    }
}

pub type Scope_DeserializationMode = i32;
pub mod scope_deserialization_mode {
    pub const kIncludingVariables: i32 = 0;
    pub const kScopesOnly: i32 = 1;
}

impl Scope {
    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { VariableMap::zone(&raw const (*this).variables_) }

    #[inline]
    pub unsafe fn SetMustUsePreparseData(this: *mut Self) {
        if Self::must_use_preparsed_scope_data(this) {
            return;
        }
        Self::set_must_use_preparsed_scope_data(this, true);
        if !(*this).outer_scope_.is_null() {
            Self::SetMustUsePreparseData((*this).outer_scope_);
        }
    }

    #[inline]
    pub unsafe fn must_use_preparsed_scope_data(this: *const Self) -> bool {
        BitField_bool_10_1::base_decode_u32_37bc9::<{ BitField_bool_10_1::base_kMask_687a2 }>((*this).flags_)
    }

    // ---------------------------------------------------------------------------
    // Declarations

    /// Lookup a variable in this scope. Returns the variable or nullptr if not
    /// found.
    #[inline]
    pub unsafe fn LookupLocal(this: *mut Self, name: *const AstRawString) -> *mut Variable {
        VariableMap::Lookup(&raw mut (*this).variables_, name)
    }

    /// Declarations list.
    #[inline]
    pub unsafe fn declarations(this: *mut Self) -> *mut ThreadedListBase_Declaration_EmptyBase {
        &raw mut (*this).decls_
    }

    #[inline]
    pub unsafe fn locals(this: *mut Self) -> *mut ThreadedListBase_Variable_EmptyBase { &raw mut (*this).locals_ }

    /// Create a new unresolved variable.
    #[inline]
    pub unsafe fn NewUnresolved(
        this: *mut Self,
        factory: *mut AstNodeFactory,
        name: *const AstRawString,
        start_pos: i32,
        kind: VariableKind,
    ) -> *mut VariableProxy {
        let proxy = AstNodeFactory::NewVariableProxy_AstRawString_ptr(factory, name, kind, start_pos);
        Self::AddUnresolved(this, proxy);
        proxy
    }

    #[inline]
    pub unsafe fn RecordInnerScopeEvalCall(this: *mut Self) {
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
    pub unsafe fn SetLanguageMode(this: *mut Self, language_mode: LanguageMode) {
        Self::set_language_mode(this, language_mode);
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
    pub unsafe fn SetNonlinear(this: *mut Self) { Self::set_scope_nonlinear(this, true); }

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
    pub unsafe fn start_position(this: *const Self) -> i32 { (*this).start_position_ }

    #[inline]
    pub unsafe fn set_start_position(this: *mut Self, statement_pos: i32) { (*this).start_position_ = statement_pos; }

    #[inline]
    pub unsafe fn end_position(this: *const Self) -> i32 { (*this).end_position_ }

    #[inline]
    pub unsafe fn set_end_position(this: *mut Self, statement_pos: i32) { (*this).end_position_ = statement_pos; }

    /// Scopes created for desugaring are hidden. I.e. not visible to the debugger.
    #[inline]
    pub unsafe fn is_hidden(this: *const Self) -> bool {
        BitField_bool_4_1::base_decode_u32_37bc9::<{ BitField_bool_4_1::base_kMask_3af7d }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn set_is_hidden(this: *mut Self) {
        (*this).flags_ = BitField_bool_4_1::update_u32_bool::<
            { BitField_bool_4_1::base_kMask_3af7d },
            { base_kShift_148a0 },
        >((*this).flags_, true);
    }

    #[inline]
    pub unsafe fn has_forced_context_allocation_for_parameters(this: *const Self) -> bool {
        BitField_bool_7_1::base_decode_u32_37bc9::<{ BitField_bool_7_1::base_kMask_b92b5 }>((*this).flags_)
    }

    // ---------------------------------------------------------------------------
    // Predicates.

    /// Specific scope types.
    #[inline]
    pub unsafe fn is_eval_scope(this: *const Self) -> bool { (*this).scope_type_ == EVAL_SCOPE }

    #[inline]
    pub unsafe fn is_function_scope(this: *const Self) -> bool { (*this).scope_type_ == FUNCTION_SCOPE }

    #[inline]
    pub unsafe fn is_module_scope(this: *const Self) -> bool { (*this).scope_type_ == MODULE_SCOPE }

    #[inline]
    pub unsafe fn is_script_scope(this: *const Self) -> bool {
        (*this).scope_type_ == SCRIPT_SCOPE || (*this).scope_type_ == REPL_MODE_SCOPE
    }

    #[inline]
    pub unsafe fn is_catch_scope(this: *const Self) -> bool { (*this).scope_type_ == CATCH_SCOPE }

    #[inline]
    pub unsafe fn is_block_scope(this: *const Self) -> bool {
        (*this).scope_type_ == BLOCK_SCOPE || (*this).scope_type_ == CLASS_SCOPE
    }

    #[inline]
    pub unsafe fn is_with_scope(this: *const Self) -> bool { (*this).scope_type_ == WITH_SCOPE }

    #[inline]
    pub unsafe fn is_declaration_scope(this: *const Self) -> bool {
        BitField_bool_8_1::base_decode_u32_37bc9::<{ BitField_bool_8_1::base_kMask_60a10 }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn is_closure_scope(this: *const Self) -> bool {
        Self::is_declaration_scope(this) && !Self::is_block_scope(this)
    }

    #[inline]
    pub unsafe fn is_class_scope(this: *const Self) -> bool { (*this).scope_type_ == CLASS_SCOPE }

    #[inline]
    pub unsafe fn is_home_object_scope(this: *const Self) -> bool {
        Self::is_class_scope(this) || (Self::is_block_scope(this) && Self::is_block_scope_for_object_literal(this))
    }

    #[inline]
    pub unsafe fn is_block_scope_for_object_literal(this: *const Self) -> bool {
        Self::is_block_scope(this)
            && BitField_bool_12_1::base_decode_u32_37bc9::<{ BitField_bool_12_1::base_kMask_30aef }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn set_is_block_scope_for_object_literal(this: *mut Self) {
        (*this).flags_ = BitField_bool_12_1::update_u32_bool::<
            { BitField_bool_12_1::base_kMask_30aef },
            { base_kShift_46c08 },
        >((*this).flags_, true);
    }

    #[inline]
    pub unsafe fn inner_scope_calls_eval(this: *const Self) -> bool {
        BitField_bool_6_1::base_decode_u32_37bc9::<{ BitField_bool_6_1::base_kMask_f0941 }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn private_name_lookup_skips_outer_class(this: *const Self) -> bool {
        BitField_bool_9_1::base_decode_u32_37bc9::<{ BitField_bool_9_1::base_kMask_fa0a0 }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn has_using_declaration(this: *const Self) -> bool {
        BitField_bool_13_1::base_decode_u32_37bc9::<{ BitField_bool_13_1::base_kMask_b12a8 }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn has_await_using_declaration(this: *const Self) -> bool {
        BitField_bool_14_1::base_decode_u32_37bc9::<{ BitField_bool_14_1::base_kMask_c30cd }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn has_context_cells(this: *const Self) -> bool {
        BitField_bool_15_1::base_decode_u32_37bc9::<{ BitField_bool_15_1::base_kMask_bceab }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn is_wrapped_function(this: *const Self) -> bool {
        Self::is_function_scope(this)
            && BitField_bool_12_1::base_decode_u32_37bc9::<{ BitField_bool_12_1::base_kMask_30aef }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn set_is_wrapped_function(this: *mut Self) {
        (*this).flags_ = BitField_bool_12_1::update_u32_bool::<
            { BitField_bool_12_1::base_kMask_30aef },
            { base_kShift_46c08 },
        >((*this).flags_, true);
    }

    #[inline]
    pub unsafe fn is_hoisted_in_context(this: *const Self) -> bool {
        BitField_bool_16_1::base_decode_u32_37bc9::<{ BitField_bool_16_1::base_kMask_9e95b }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn set_is_hoisted_in_context(this: *mut Self, value: bool) {
        (*this).flags_ = BitField_bool_16_1::update_u32_bool::<
            { BitField_bool_16_1::base_kMask_9e95b },
            { base_kShift_21828 },
        >((*this).flags_, value);
    }

    /// Does this scope have the potential to execute declarations non-linearly?
    #[inline]
    pub unsafe fn is_nonlinear(this: *const Self) -> bool {
        BitField_bool_3_1::base_decode_u32_37bc9::<{ BitField_bool_3_1::base_kMask_5ca20 }>((*this).flags_)
    }

    /// Returns if we need to force a context because the current scope is stricter
    /// than the outerscope. We need this to properly track the language mode using
    /// the context. This is required in ICs where we lookup the language mode
    /// from the context.
    #[inline]
    pub unsafe fn ForceContextForLanguageMode(this: *const Self) -> bool {
        // For function scopes we need not force a context since the language mode
        // can be obtained from the closure. Script scopes always have a context.
        if (*this).scope_type_ == FUNCTION_SCOPE || Self::is_script_scope(this) {
            return false;
        }
        Self::language_mode(this) > Self::language_mode((*this).outer_scope_)
    }

    /// Whether this needs to be represented by a runtime context.
    #[inline]
    pub unsafe fn NeedsContext(this: *const Self) -> bool {
        // Catch scopes always have heap slots.
        Self::num_heap_slots(this) > 0
    }
}

pub type Scope_Iteration = u32;
impl Scope {
    /// Continue the iteration on the same level, do not recurse/descent into
    /// inner scopes.
    pub const kContinue: Scope_Iteration = 0;
    /// Recurse/descend into inner scopes.
    pub const kDescend: Scope_Iteration = 1;

    // ---------------------------------------------------------------------------
    // Accessors.

    /// The type of this scope.
    #[inline]
    pub unsafe fn scope_type(this: *const Self) -> ScopeType { (*this).scope_type_ }

    /// The language mode of this scope.
    #[inline]
    pub unsafe fn language_mode(this: *const Self) -> LanguageMode {
        if BitField_bool_0_1::base_decode_u32_37bc9::<{ BitField_bool_0_1::base_kMask_7f9bd }>((*this).flags_) {
            language_mode::kStrict
        } else {
            language_mode::kSloppy
        }
    }

    /// inner_scope() and sibling() together implement the inner scope list of a
    /// scope. Inner scope points to the an inner scope of the function, and
    /// "sibling" points to a next inner scope of the outer scope of this scope.
    #[inline]
    pub unsafe fn inner_scope(this: *const Self) -> *mut Self { (*this).inner_scope_ }

    #[inline]
    pub unsafe fn sibling(this: *const Self) -> *mut Self { (*this).sibling_ }

    /// The scope immediately surrounding this scope, or nullptr.
    #[inline]
    pub unsafe fn outer_scope(this: *const Self) -> *mut Self { (*this).outer_scope_ }

    // ---------------------------------------------------------------------------
    // Variable allocation.

    /// Result of variable allocation.
    #[inline]
    pub unsafe fn num_stack_slots(this: *const Self) -> i32 { (*this).num_stack_slots_ }

    #[inline]
    pub unsafe fn num_heap_slots(this: *const Self) -> i32 { (*this).num_heap_slots_ }

    #[inline]
    pub unsafe fn HasContextExtensionSlot(this: *const Self) -> bool {
        match (*this).scope_type_ {
            // DebugEvaluateContext as well
            MODULE_SCOPE | WITH_SCOPE => true,
            _ => Self::sloppy_eval_can_extend_vars(this),
        }
    }

    #[inline]
    pub unsafe fn ContextHeaderLength(this: *const Self) -> i32 {
        (if Self::HasContextExtensionSlot(this) {
            Context::MIN_CONTEXT_EXTENDED_SLOTS
        } else {
            Context::MIN_CONTEXT_SLOTS
        }) as i32
    }

    /// Analyze() must have been called once to create the ScopeInfo.
    #[inline]
    pub unsafe fn scope_info(this: *const Self) -> Handle<ScopeInfo> { (*this).scope_info_ }

    #[inline]
    pub unsafe fn num_var(this: *const Self) -> i32 {
        TemplateHashMapImpl_void_ptr_3292::base_occupancy_const_bf17b(&raw const (*this).variables_.base.base) as i32
    }

    #[inline]
    pub unsafe fn unresolved_list(
        this: *mut Self,
    ) -> *mut ThreadedListBase<VariableProxy, VariableProxy_UnresolvedNext> {
        &raw mut (*this).unresolved_list_
    }

    #[inline]
    pub unsafe fn set_is_dynamic_scope(this: *mut Self, value: bool) {
        (*this).flags_ = BitField_bool_5_1::update_u32_bool::<
            { BitField_bool_5_1::base_kMask_1b288 },
            { base_kShift_aba77 },
        >((*this).flags_, value);
    }

    #[inline]
    pub unsafe fn is_dynamic_scope(this: *const Self) -> bool {
        BitField_bool_5_1::base_decode_u32_37bc9::<{ BitField_bool_5_1::base_kMask_1b288 }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn sloppy_eval_can_extend_vars(this: *const Self) -> bool {
        BitField_bool_2_1::base_decode_u32_37bc9::<{ BitField_bool_2_1::base_kMask_79836 }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn is_repl_mode_scope(this: *const Self) -> bool { (*this).scope_type_ == REPL_MODE_SCOPE }

    #[inline]
    pub unsafe fn needs_home_object(this: *const Self) -> bool {
        BitField_bool_11_1::base_decode_u32_37bc9::<{ BitField_bool_11_1::base_kMask_6d536 }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn set_needs_home_object(this: *mut Self) {
        (*this).flags_ = BitField_bool_11_1::update_u32_bool::<
            { BitField_bool_11_1::base_kMask_6d536 },
            { base_kShift_59609 },
        >((*this).flags_, true);
    }

    #[inline]
    pub unsafe fn RemoveInnerScope(this: *mut Self, inner_scope: *mut Self) -> bool {
        if inner_scope == (*this).inner_scope_ {
            (*this).inner_scope_ = (*(*this).inner_scope_).sibling_;
            return true;
        }
        let mut scope = (*this).inner_scope_;
        while !scope.is_null() {
            if (*scope).sibling_ == inner_scope {
                (*scope).sibling_ = (*(*scope).sibling_).sibling_;
                return true;
            }
            scope = (*scope).sibling_;
        }
        false
    }

    #[inline]
    pub unsafe fn LookupInScopeOrScopeInfo(
        this: *mut Self,
        name: *const AstRawString,
        cache: *mut Self,
    ) -> *mut Variable {
        let var = VariableMap::Lookup(&raw mut (*this).variables_, name);
        if !var.is_null() || (*this).scope_info_.base.is_null() {
            return var;
        }
        Self::LookupInScopeInfo(this, name, cache)
    }

    #[inline]
    pub unsafe fn LookupForTesting(this: *mut Self, name: *const AstRawString) -> *mut Variable {
        let mut scope = this;
        while !scope.is_null() {
            let var = Self::LookupInScopeOrScopeInfo(scope, name, scope);
            if !var.is_null() {
                return var;
            }
            scope = Self::outer_scope(scope);
        }
        std::ptr::null_mut::<Variable>()
    }

    #[inline]
    pub unsafe fn RemoveDynamic(this: *mut Self) { VariableMap::RemoveDynamic(&raw mut (*this).variables_); }

    #[inline]
    pub unsafe fn set_scope_type(this: *mut Self, type_: ScopeType) {
        // The only case when a scope type is allowed to change is
        // SCRIPT_SCOPE->REPL_MODE_SCOPE update.
        (*this).scope_type_ = type_;
    }

    #[inline]
    pub unsafe fn set_language_mode(this: *mut Self, language_mode: LanguageMode) {
        (*this).flags_ = BitField_bool_0_1::update_u32_bool::<
            { BitField_bool_0_1::base_kMask_7f9bd },
            { base_kShift_185f4 },
        >((*this).flags_, is_strict(language_mode));
    }

    #[inline]
    pub unsafe fn calls_eval(this: *const Self) -> bool {
        BitField_bool_1_1::base_decode_u32_37bc9::<{ BitField_bool_1_1::base_kMask_abb4b }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn set_calls_eval(this: *mut Self, value: bool) {
        (*this).flags_ = BitField_bool_1_1::update_u32_bool::<
            { BitField_bool_1_1::base_kMask_abb4b },
            { base_kShift_41d33 },
        >((*this).flags_, value);
    }

    #[inline]
    pub unsafe fn set_sloppy_eval_can_extend_vars(this: *mut Self, value: bool) {
        (*this).flags_ = BitField_bool_2_1::update_u32_bool::<
            { BitField_bool_2_1::base_kMask_79836 },
            { base_kShift_e82a8 },
        >((*this).flags_, value);
    }

    #[inline]
    pub unsafe fn set_inner_scope_calls_eval(this: *mut Self, value: bool) {
        (*this).flags_ = BitField_bool_6_1::update_u32_bool::<
            { BitField_bool_6_1::base_kMask_f0941 },
            { base_kShift_1b599 },
        >((*this).flags_, value);
    }

    #[inline]
    pub unsafe fn set_is_declaration_scope(this: *mut Self, value: bool) {
        (*this).flags_ = BitField_bool_8_1::update_u32_bool::<
            { BitField_bool_8_1::base_kMask_60a10 },
            { base_kShift_20d63 },
        >((*this).flags_, value);
    }

    #[inline]
    pub unsafe fn set_private_name_lookup_skips_outer_class(this: *mut Self, value: bool) {
        (*this).flags_ = BitField_bool_9_1::update_u32_bool::<
            { BitField_bool_9_1::base_kMask_fa0a0 },
            { base_kShift_2d3a5 },
        >((*this).flags_, value);
    }

    #[inline]
    pub unsafe fn set_is_block_scope_for_object_literal_bool(this: *mut Self, value: bool) {
        (*this).flags_ = BitField_bool_12_1::update_u32_bool::<
            { BitField_bool_12_1::base_kMask_30aef },
            { base_kShift_46c08 },
        >((*this).flags_, value);
    }

    #[inline]
    pub unsafe fn set_has_using_declaration(this: *mut Self, value: bool) {
        (*this).flags_ = BitField_bool_13_1::update_u32_bool::<
            { BitField_bool_13_1::base_kMask_b12a8 },
            { base_kShift_6949d },
        >((*this).flags_, value);
    }

    #[inline]
    pub unsafe fn set_has_await_using_declaration(this: *mut Self, value: bool) {
        (*this).flags_ = BitField_bool_14_1::update_u32_bool::<
            { BitField_bool_14_1::base_kMask_c30cd },
            { base_kShift_af837 },
        >((*this).flags_, value);
    }

    #[inline]
    pub unsafe fn set_has_context_cells(this: *mut Self, value: bool) {
        (*this).flags_ = BitField_bool_15_1::update_u32_bool::<
            { BitField_bool_15_1::base_kMask_bceab },
            { base_kShift_c9e3a },
        >((*this).flags_, value);
    }

    #[inline]
    pub unsafe fn set_must_use_preparsed_scope_data(this: *mut Self, value: bool) {
        (*this).flags_ = BitField_bool_10_1::update_u32_bool::<
            { BitField_bool_10_1::base_kMask_687a2 },
            { base_kShift_f0bc7 },
        >((*this).flags_, value);
    }

    #[inline]
    pub unsafe fn set_scope_nonlinear(this: *mut Self, value: bool) {
        (*this).flags_ = BitField_bool_3_1::update_u32_bool::<
            { BitField_bool_3_1::base_kMask_5ca20 },
            { base_kShift_26d4c },
        >((*this).flags_, value);
    }

    #[inline]
    pub unsafe fn Declare(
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
        let result = VariableMap::Declare(
            &raw mut (*this).variables_,
            zone,
            this,
            name,
            mode,
            kind,
            initialization_flag,
            maybe_assigned_flag,
            is_static_flag::kNotStatic,
            was_added,
        );
        if mode == variable_mode::kUsing {
            Self::set_has_using_declaration(this, true);
        }
        if mode == variable_mode::kAwaitUsing {
            Self::set_has_await_using_declaration(this, true);
        }
        if *was_added {
            ThreadedListBase_Variable_EmptyBase::Add_Variable_ptr(&raw mut (*this).locals_, result);
        }
        result
    }
}

pub type Scope_ScopeLookupMode = u32;
impl Scope {
    pub const kParsedScope: Scope_ScopeLookupMode = 0;
    pub const kDeserializedScope: Scope_ScopeLookupMode = 1;

    #[inline]
    pub unsafe fn AddInnerScope(this: *mut Self, inner_scope: *mut Self) {
        (*inner_scope).sibling_ = (*this).inner_scope_;
        (*this).inner_scope_ = inner_scope;
        (*inner_scope).outer_scope_ = this;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclarationScope {
    pub base: Scope,
    /// If the scope is a function scope, this is the function kind.
    pub function_kind_: FunctionKind,
    pub num_parameters_: i32,
    pub eval_position_: i32,
    /// Parameter list in source order.
    pub params_: ZoneList<*mut Variable>,
    /// Map of function names to lists of functions defined in sloppy blocks
    pub sloppy_block_functions_: ThreadedListBase_7bb2,
    /// Convenience variable.
    pub receiver_: *mut Variable,
    /// Function variable, if any; function scopes only.
    pub function_: *mut Variable,
    /// new.target variable, function scopes only.
    pub new_target_: *mut Variable,
    /// Convenience variable; function scopes only.
    pub arguments_: *mut Variable,
    /// For producing the scope allocation data during preparsing.
    pub preparse_data_builder_: *mut PreparseDataBuilder,
    pub rare_data_: *mut DeclarationScope_RareData,
}

impl DeclarationScope {
    #[inline]
    pub unsafe fn function_kind(this: *const Self) -> FunctionKind { (*this).function_kind_ }

    /// Inform the scope that the corresponding code uses "super".
    #[inline]
    pub unsafe fn RecordSuperPropertyUsage(this: *mut Self) {
        Self::set_uses_super_property(this, true);
        Scope::set_needs_home_object((*this).base.outer_scope_);
    }

    #[inline]
    pub unsafe fn uses_super_property(this: *const Self) -> bool {
        BitField_bool_21_1::base_decode_u32_37bc9::<{ BitField_bool_21_1::base_kMask_2f521 }>((*this).base.flags_)
    }

    #[inline]
    pub unsafe fn set_uses_super_property(this: *mut Self, value: bool) {
        (*this).base.flags_ = BitField_bool_21_1::update_u32_bool::<
            { BitField_bool_21_1::base_kMask_2f521 },
            { base_kShift_f2d60 },
        >((*this).base.flags_, value);
    }

    #[inline]
    pub unsafe fn is_arrow_scope(this: *const Self) -> bool {
        Scope::is_function_scope(this as *const Scope) && IsArrowFunction((*this).function_kind_)
    }

    /// Inform the scope and outer scopes that the corresponding code contains an
    /// eval call.
    #[inline]
    pub unsafe fn RecordDeclarationScopeEvalCall(this: *mut Self) {
        Scope::set_calls_eval(this as *mut Scope, true);
        // The caller already checked whether we're in sloppy mode.
        rt::check!(is_sloppy(Scope::language_mode(this as *const Scope)), V8_Fatal, c"is_sloppy(language_mode())");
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
        BitField_bool_2_1::base_decode_u32_37bc9::<{ BitField_bool_2_1::base_kMask_79836 }>((*this).base.flags_)
    }

    #[inline]
    pub unsafe fn was_lazily_parsed(this: *const Self) -> bool {
        BitField_bool_23_1::base_decode_u32_37bc9::<{ BitField_bool_23_1::base_kMask_d28f5 }>((*this).base.flags_)
    }

    #[inline]
    pub unsafe fn set_was_lazily_parsed(this: *mut Self, value: bool) {
        (*this).base.flags_ = BitField_bool_23_1::update_u32_bool::<
            { BitField_bool_23_1::base_kMask_d28f5 },
            { base_kShift_ac8b2 },
        >((*this).base.flags_, value);
    }

    #[inline]
    pub unsafe fn LookupInModule(this: *mut Self, name: *const AstRawString) -> *mut Variable {
        let var = VariableMap::Lookup(&raw mut (*this).base.variables_, name);
        var
    }

    #[inline]
    pub unsafe fn set_zone(this: *mut Self, zone: *mut Zone) {
        // Migrate variables_' backing store to new zone.
        {
            rt::local!(t_1, VariableMap);
            VariableMap::ctor_VariableMap_ref(t_1, &raw const (*this).base.variables_, zone);
            VariableMap::op_assign(&raw mut (*this).base.variables_, t_1);
        }
    }

    #[inline]
    pub unsafe fn set_has_checked_syntax(this: *mut Self, value: bool) {
        (*this).base.flags_ = BitField_bool_26_1::update_u32_bool::<
            { BitField_bool_26_1::base_kMask_f0dde },
            { base_kShift_39a91 },
        >((*this).base.flags_, value);
    }

    #[inline]
    pub unsafe fn has_checked_syntax(this: *const Self) -> bool {
        BitField_bool_26_1::base_decode_u32_37bc9::<{ BitField_bool_26_1::base_kMask_f0dde }>((*this).base.flags_)
    }

    #[inline]
    pub unsafe fn ShouldEagerCompile(this: *const Self) -> bool {
        Self::force_eager_compilation(this) || Self::should_eager_compile(this)
    }

    #[inline]
    pub unsafe fn force_eager_compilation(this: *const Self) -> bool {
        BitField_bool_18_1::base_decode_u32_37bc9::<{ BitField_bool_18_1::base_kMask_2aca7 }>((*this).base.flags_)
    }

    #[inline]
    pub unsafe fn set_force_eager_compilation(this: *mut Self, value: bool) {
        (*this).base.flags_ = BitField_bool_18_1::update_u32_bool::<
            { BitField_bool_18_1::base_kMask_2aca7 },
            { base_kShift_28f21 },
        >((*this).base.flags_, value);
    }

    #[inline]
    pub unsafe fn should_eager_compile(this: *const Self) -> bool {
        BitField_bool_22_1::base_decode_u32_37bc9::<{ BitField_bool_22_1::base_kMask_ff123 }>((*this).base.flags_)
    }

    #[inline]
    pub unsafe fn set_should_eager_compile_bool(this: *mut Self, value: bool) {
        (*this).base.flags_ = BitField_bool_22_1::update_u32_bool::<
            { BitField_bool_22_1::base_kMask_ff123 },
            { base_kShift_a1b38 },
        >((*this).base.flags_, value);
    }

    #[inline]
    pub unsafe fn has_rest(this: *const Self) -> bool {
        BitField_bool_19_1::base_decode_u32_37bc9::<{ BitField_bool_19_1::base_kMask_01560 }>((*this).base.flags_)
    }

    #[inline]
    pub unsafe fn set_has_rest(this: *mut Self, value: bool) {
        (*this).base.flags_ = BitField_bool_19_1::update_u32_bool::<
            { BitField_bool_19_1::base_kMask_01560 },
            { base_kShift_55e82 },
        >((*this).base.flags_, value);
    }

    #[inline]
    pub unsafe fn has_arguments_parameter(this: *const Self) -> bool {
        BitField_bool_20_1::base_decode_u32_37bc9::<{ BitField_bool_20_1::base_kMask_411ae }>((*this).base.flags_)
    }

    #[inline]
    pub unsafe fn set_has_arguments_parameter(this: *mut Self, value: bool) {
        (*this).base.flags_ = BitField_bool_20_1::update_u32_bool::<
            { BitField_bool_20_1::base_kMask_411ae },
            { base_kShift_195f7 },
        >((*this).base.flags_, value);
    }

    #[inline]
    pub unsafe fn SetScriptScopeInfo(this: *mut Self, scope_info: Handle<ScopeInfo>) {
        (*this).base.scope_info_ = scope_info;
    }

    #[inline]
    pub unsafe fn should_ban_arguments(this: *const Self) -> bool {
        IsClassInitializerFunction(Self::function_kind(this))
    }

    #[inline]
    pub unsafe fn set_module_has_toplevel_await(this: *mut Self) {
        (*this).function_kind_ = function_kind::kModuleWithTopLevelAwait;
    }

    /// The variable corresponding to the 'this' value.
    #[inline]
    pub unsafe fn receiver(this: *mut Self) -> *mut Variable { (*this).receiver_ }

    #[inline]
    pub unsafe fn has_this_declaration(this: *const Self) -> bool {
        BitField_bool_28_1::base_decode_u32_37bc9::<{ BitField_bool_28_1::base_kMask_687a3 }>((*this).base.flags_)
    }

    #[inline]
    pub unsafe fn set_has_this_declaration(this: *mut Self, value: bool) {
        (*this).base.flags_ = BitField_bool_28_1::update_u32_bool::<
            { BitField_bool_28_1::base_kMask_687a3 },
            { base_kShift_c1c55 },
        >((*this).base.flags_, value);
    }

    /// The variable corresponding to the 'new.target' value.
    #[inline]
    pub unsafe fn new_target_var(this: *mut Self) -> *mut Variable { (*this).new_target_ }

    /// The variable holding the function literal for named function
    /// literals, or nullptr.  Only valid for function scopes.
    #[inline]
    pub unsafe fn function_var(this: *const Self) -> *mut Variable { (*this).function_ }

    /// The variable holding the JSGeneratorObject for generator, async
    /// and async generator functions, and modules. Only valid for
    /// function, module and REPL mode script scopes.
    #[inline]
    pub unsafe fn generator_object_var(this: *const Self) -> *mut Variable {
        Self::GetRareVariable(this, declaration_scope_rare_variable::kGeneratorObject)
    }

    /// Parameters. The left-most parameter has index 0.
    /// Only valid for function and module scopes.
    #[inline]
    pub unsafe fn parameter(this: *const Self, index: i32) -> *mut Variable {
        *ZoneList::<*mut Variable>::op_index(&raw const (*this).params_, index)
    }

    /// Returns the number of formal parameters, excluding a possible rest
    /// parameter.  Examples:
    ///   function foo(a, b) {}         ==> 2
    ///   function foo(a, b, ...c) {}   ==> 2
    ///   function foo(a, b, c = 1) {}  ==> 3
    #[inline]
    pub unsafe fn num_parameters(this: *const Self) -> i32 { (*this).num_parameters_ }

    #[inline]
    pub unsafe fn eval_position(this: *const Self) -> i32 { (*this).eval_position_ }

    #[inline]
    pub unsafe fn set_eval_position(this: *mut Self, eval_position: i32) { (*this).eval_position_ = eval_position; }

    /// The function's rest parameter (nullptr if there is none).
    #[inline]
    pub unsafe fn rest_parameter(this: *const Self) -> *mut Variable {
        if Self::has_rest(this) {
            *ZoneList::<*mut Variable>::op_index(
                &raw const (*this).params_,
                ZoneList::<*mut Variable>::length(&raw const (*this).params_).wrapping_sub(1),
            )
        } else {
            std::ptr::null_mut::<Variable>()
        }
    }

    #[inline]
    pub unsafe fn has_simple_parameters(this: *const Self) -> bool {
        BitField_bool_17_1::base_decode_u32_37bc9::<{ BitField_bool_17_1::base_kMask_11d7b }>((*this).base.flags_)
    }

    #[inline]
    pub unsafe fn set_has_simple_parameters(this: *mut Self, value: bool) {
        (*this).base.flags_ = BitField_bool_17_1::update_u32_bool::<
            { BitField_bool_17_1::base_kMask_11d7b },
            { base_kShift_45334 },
        >((*this).base.flags_, value);
    }

    /// TODO(caitp): manage this state in a better way. PreParser must be able to
    /// communicate that the scope is non-simple, without allocating any parameters
    /// as the Parser does. This is necessary to ensure that TC39's proposed early
    /// error can be reported consistently regardless of whether lazily parsed or
    /// not.
    #[inline]
    pub unsafe fn SetHasNonSimpleParameters(this: *mut Self) { Self::set_has_simple_parameters(this, false); }

    #[inline]
    pub unsafe fn MakeParametersNonSimple(this: *mut Self) {
        Self::SetHasNonSimpleParameters(this);
        let mut p =
            TemplateHashMapImpl_void_ptr_3292::base_Start_const_fff4b(&raw const (*this).base.variables_.base.base);
        while !p.is_null() {
            let var = (*p).value as *mut Variable;
            if Variable::is_parameter(var) {
                Variable::MakeParameterNonSimple(var);
            }
            p = TemplateHashMapImpl_void_ptr_3292::base_Next_TemplateHashMapEntry_void_ptr_void_ptr_ptr_cons_c9a6b(
                &raw const (*this).base.variables_.base.base,
                p,
            );
        }
    }

    /// Returns whether the arguments object aliases formal parameters.
    #[inline]
    pub unsafe fn GetArgumentsType(this: *const Self) -> CreateArgumentsType {
        if is_sloppy(Scope::language_mode(this as *const Scope)) && Self::has_simple_parameters(this) {
            create_arguments_type::kMappedArguments
        } else {
            create_arguments_type::kUnmappedArguments
        }
    }

    /// The local variable 'arguments' if we need to allocate it; nullptr
    /// otherwise.
    #[inline]
    pub unsafe fn arguments(this: *const Self) -> *mut Variable { (*this).arguments_ }

    #[inline]
    pub unsafe fn this_function_var(this: *const Self) -> *mut Variable {
        let this_function = Self::GetRareVariable(this, declaration_scope_rare_variable::kThisFunction);
        // This is only used in derived constructors atm.
        this_function
    }

    /// Make sure this closure and all outer closures are eagerly compiled.
    #[inline]
    pub unsafe fn ForceEagerCompilation(this: *mut Self) {
        let mut s = this;
        while !Scope::is_script_scope(s as *const Scope) {
            Self::set_force_eager_compilation(s, true);
            s = Scope::GetClosureScope(Scope::outer_scope(s as *const Scope));
        }
        Self::set_force_eager_compilation(s, true);
    }

    #[inline]
    pub unsafe fn is_skipped_function(this: *const Self) -> bool {
        BitField_bool_24_1::base_decode_u32_37bc9::<{ BitField_bool_24_1::base_kMask_19afd }>((*this).base.flags_)
    }

    #[inline]
    pub unsafe fn set_is_skipped_function(this: *mut Self, value: bool) {
        (*this).base.flags_ = BitField_bool_24_1::update_u32_bool::<
            { BitField_bool_24_1::base_kMask_19afd },
            { base_kShift_caed2 },
        >((*this).base.flags_, value);
    }

    #[inline]
    pub unsafe fn set_has_inferred_function_name(this: *mut Self, value: bool) {
        (*this).base.flags_ = BitField_bool_25_1::update_u32_bool::<
            { BitField_bool_25_1::base_kMask_c768b },
            { base_kShift_65137 },
        >((*this).base.flags_, value);
    }

    #[inline]
    pub unsafe fn set_preparse_data_builder(this: *mut Self, preparse_data_builder: *mut PreparseDataBuilder) {
        (*this).preparse_data_builder_ = preparse_data_builder;
    }

    #[inline]
    pub unsafe fn preparse_data_builder(this: *const Self) -> *mut PreparseDataBuilder {
        (*this).preparse_data_builder_
    }

    #[inline]
    pub unsafe fn set_has_this_reference(this: *mut Self, value: bool) {
        (*this).base.flags_ = BitField_bool_27_1::update_u32_bool::<
            { BitField_bool_27_1::base_kMask_d522e },
            { base_kShift_5b854 },
        >((*this).base.flags_, value);
    }

    #[inline]
    pub unsafe fn has_this_reference(this: *const Self) -> bool {
        BitField_bool_27_1::base_decode_u32_37bc9::<{ BitField_bool_27_1::base_kMask_d522e }>((*this).base.flags_)
    }

    #[inline]
    pub unsafe fn UsesThis(this: *mut Self) {
        Self::set_has_this_reference(this, true);
        Variable::ForceContextAllocation(Self::receiver(Scope::GetReceiverScope(this as *mut Scope)));
    }

    #[inline]
    pub unsafe fn needs_private_name_context_chain_recalc(this: *const Self) -> bool {
        BitField_bool_29_1::base_decode_u32_37bc9::<{ BitField_bool_29_1::base_kMask_1d1c1 }>((*this).base.flags_)
    }

    #[inline]
    pub unsafe fn set_needs_private_name_context_chain_recalc(this: *mut Self, value: bool) {
        (*this).base.flags_ = BitField_bool_29_1::update_u32_bool::<
            { BitField_bool_29_1::base_kMask_1d1c1 },
            { base_kShift_445f6 },
        >((*this).base.flags_, value);
    }

    #[inline]
    pub unsafe fn set_class_scope_has_private_brand(this: *mut Self, value: bool) {
        (*this).base.flags_ = BitField_bool_30_1::update_u32_bool::<
            { BitField_bool_30_1::base_kMask_4f662 },
            { base_kShift_ef6c2 },
        >((*this).base.flags_, value);
    }

    #[inline]
    pub unsafe fn class_scope_has_private_brand(this: *const Self) -> bool {
        BitField_bool_30_1::base_decode_u32_37bc9::<{ BitField_bool_30_1::base_kMask_4f662 }>((*this).base.flags_)
    }

    #[inline]
    pub unsafe fn class_initializer_allows_await(this: *const Self) -> bool {
        BitField_bool_31_1::base_decode_u32_37bc9::<{ BitField_bool_31_1::base_kMask_689f1 }>((*this).base.flags_)
    }

    #[inline]
    pub unsafe fn set_class_initializer_allows_await(this: *mut Self, value: bool) {
        (*this).base.flags_ = BitField_bool_31_1::update_u32_bool::<
            { BitField_bool_31_1::base_kMask_689f1 },
            { base_kShift_b0fcb },
        >((*this).base.flags_, value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclarationScope_RareData {
    /// Convenience variable; Subclass constructor only
    pub this_function: *mut Variable,
    /// Generator object, if any; generator function scopes and module scopes
    /// only.
    pub generator_object: *mut Variable,
}

impl DeclarationScope_RareData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { this_function: std::ptr::null_mut::<Variable>(), generator_object: std::ptr::null_mut::<Variable>() }
    }
}

pub type DeclarationScope_RareVariable = i32;
pub mod declaration_scope_rare_variable {
    pub const kThisFunction: i32 = 0;
    pub const kGeneratorObject: i32 = 8;
}

impl DeclarationScope {
    #[inline(always)]
    pub unsafe fn EnsureRareData(this: *mut Self) -> *mut DeclarationScope_RareData {
        if (*this).rare_data_.is_null() {
            (*this).rare_data_ = Zone::internal_New_T_102_41a51::<DeclarationScope_RareData>(
                Scope::zone(this as *const Scope),
                DeclarationScope_RareData::new(),
            );
        }
        (*this).rare_data_
    }

    #[inline(always)]
    pub unsafe fn GetRareVariable(this: *const Self, id: DeclarationScope_RareVariable) -> *mut Variable {
        if (*this).rare_data_.is_null() {
            return std::ptr::null_mut::<Variable>();
        }
        *(((*this).rare_data_ as *mut u8).offset(id as isize) as *mut *mut Variable)
    }

    /// Set `var` to null if it's non-null and Predicate (Variable*) -> bool
    /// returns true.
    #[inline(always)]
    pub unsafe fn NullifyRareVariableIf_Lambda(
        this: *mut Self,
        id: DeclarationScope_RareVariable,
        predicate: DeclarationScope_AllocateLocals_Lambda,
    ) {
        if (*this).rare_data_.is_null() {
            return;
        }
        let var = ((*this).rare_data_ as *mut u8).offset(id as isize) as *mut *mut Variable;
        if !(*var).is_null() && DeclarationScope_AllocateLocals_Lambda::call(&raw const predicate, *var) {
            *var = std::ptr::null_mut::<Variable>();
        }
    }
}

impl Scope {
    // ---------------------------------------------------------------------------
    // Scope-specific info.

    /// Inform the scope and outer scopes that the corresponding code contains an
    /// eval call.
    #[inline]
    pub unsafe fn RecordEvalCall(this: *mut Self) {
        Self::set_calls_eval(this, true);
        if is_sloppy(Self::language_mode(this)) {
            DeclarationScope::RecordDeclarationScopeEvalCall(Self::GetDeclarationScope(this));
        }
        Self::RecordInnerScopeEvalCall(this);
        DeclarationScope::RecordNeedsPrivateNameContextChainRecalc(Self::GetClosureScope(this));
        // The eval contents might access "super" (if it's inside a function that
        // binds super).
        let receiver_scope = Self::GetReceiverScope(this);
        let function_kind = DeclarationScope::function_kind(receiver_scope);
        if BindsSuper(function_kind) {
            DeclarationScope::RecordSuperPropertyUsage(receiver_scope);
        }
    }
}

impl Scope_Snapshot {
    #[inline]
    pub unsafe fn new(scope: *mut Scope) -> Self {
        let mut this = Self {
            outer_scope_: scope,
            declaration_scope_: Scope::GetDeclarationScope(scope) as *mut Scope,
            top_inner_scope_: (*scope).inner_scope_,
            top_unresolved_: ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::end(
                &raw mut (*scope).unresolved_list_,
            ),
            top_local_: ThreadedListBase_Variable_EmptyBase::end(
                &raw mut (*Scope::GetClosureScope(scope)).base.locals_,
            ),
            calls_eval_: false,
            declaration_scope_calls_eval_: false,
            sloppy_eval_can_extend_vars_: false,
        };
        this.calls_eval_ = Scope::calls_eval(this.outer_scope_);
        this.declaration_scope_calls_eval_ = Scope::calls_eval(this.declaration_scope_);
        this.sloppy_eval_can_extend_vars_ = Scope::sloppy_eval_can_extend_vars(this.declaration_scope_);
        // Reset in order to record (sloppy) eval calls during this Snapshot's
        // lifetime.
        Scope::set_calls_eval(this.outer_scope_, false);
        Scope::set_calls_eval(this.declaration_scope_, false);
        Scope::set_sloppy_eval_can_extend_vars(this.declaration_scope_, false);
        Scope::set_is_dynamic_scope(this.declaration_scope_, false);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleScope {
    pub base: DeclarationScope,
    pub module_descriptor_: *mut SourceTextModuleDescriptor,
}

impl ModuleScope {
    /// Returns nullptr in a deserialized scope.
    #[inline]
    pub unsafe fn module(this: *const Self) -> *mut SourceTextModuleDescriptor { (*this).module_descriptor_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassScope {
    pub base: Scope,
    pub rare_data_and_is_parsing_heritage_: PointerWithPayload_RareData_bool_1,
    pub class_variable_: *mut Variable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassScope_HeritageParsingScope {
    pub class_scope_: *mut ClassScope,
}

impl rt::Destroy for ClassScope_HeritageParsingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClassScope_HeritageParsingScope) { ClassScope_HeritageParsingScope::dtor(this) }
}

impl ClassScope_HeritageParsingScope {
    #[inline]
    pub unsafe fn new(class_scope: *mut ClassScope) -> Self {
        let this = Self { class_scope_: class_scope };
        ClassScope::SetIsParsingHeritage(this.class_scope_, true);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ClassScope::SetIsParsingHeritage((*this).class_scope_, false); }
}

impl ClassScope {
    #[inline]
    pub unsafe fn brand(this: *mut Self) -> *mut Variable {
        if Self::GetRareData(this).is_null() {
            std::ptr::null_mut::<Variable>()
        } else {
            (*Self::GetRareData(this)).brand
        }
    }

    #[inline]
    pub unsafe fn class_variable(this: *mut Self) -> *mut Variable { (*this).class_variable_ }

    #[inline(always)]
    pub unsafe fn IsParsingHeritage(this: *mut Self) -> bool {
        (*this).rare_data_and_is_parsing_heritage_.base_GetPayload_const_90605()
    }

    /// Only maintained when the scope is parsed, not when the scope is
    /// deserialized.
    #[inline]
    pub unsafe fn has_static_private_methods(this: *const Self) -> bool {
        BitField_bool_17_1::base_decode_u32_37bc9::<{ BitField_bool_17_1::base_kMask_11d7b }>((*this).base.flags_)
    }

    #[inline]
    pub unsafe fn set_has_static_private_methods(this: *mut Self, value: bool) {
        (*this).base.flags_ = BitField_bool_17_1::update_u32_bool::<
            { BitField_bool_17_1::base_kMask_11d7b },
            { base_kShift_45334 },
        >((*this).base.flags_, value);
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
        BitField_bool_20_1::base_decode_u32_37bc9::<{ BitField_bool_20_1::base_kMask_411ae }>((*this).base.flags_)
            || BitField_bool_18_1::base_decode_u32_37bc9::<{ BitField_bool_18_1::base_kMask_2aca7 }>(
                (*this).base.flags_,
            )
            || (Self::has_static_private_methods(this) && Scope::inner_scope_calls_eval(this as *const Scope))
    }

    /// Overriden during reparsing
    #[inline]
    pub unsafe fn set_should_save_class_variable(this: *mut Self) {
        (*this).base.flags_ = BitField_bool_20_1::update_u32_bool::<
            { BitField_bool_20_1::base_kMask_411ae },
            { base_kShift_195f7 },
        >((*this).base.flags_, true);
    }

    #[inline]
    pub unsafe fn set_has_explicit_static_private_methods_access(this: *mut Self, value: bool) {
        (*this).base.flags_ = BitField_bool_18_1::update_u32_bool::<
            { BitField_bool_18_1::base_kMask_2aca7 },
            { base_kShift_28f21 },
        >((*this).base.flags_, value);
    }

    #[inline]
    pub unsafe fn set_is_anonymous_class(this: *mut Self, value: bool) {
        (*this).base.flags_ = BitField_bool_19_1::update_u32_bool::<
            { BitField_bool_19_1::base_kMask_01560 },
            { base_kShift_55e82 },
        >((*this).base.flags_, value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassScope_RareData {
    pub unresolved_private_names: ThreadedListBase<VariableProxy, VariableProxy_UnresolvedNext>,
    pub private_name_map: VariableMap,
    pub brand: *mut Variable,
}

impl ClassScope_RareData {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ThreadedListBase::<VariableProxy, VariableProxy_UnresolvedNext>::ctor(
            &raw mut (*this).unresolved_private_names,
        );
        VariableMap::ctor(&raw mut (*this).private_name_map, zone);
        (*this).brand = std::ptr::null_mut::<Variable>();
    }
}

impl ClassScope {
    #[inline(always)]
    pub unsafe fn GetRareData(this: *mut Self) -> *mut ClassScope_RareData {
        (*this).rare_data_and_is_parsing_heritage_.base_GetPointer_const_a1739::<ClassScope_RareData, { PointerWithPayload_RareData_bool_1::base_kPointerMask_c2085 }>()
    }

    #[inline(always)]
    pub unsafe fn EnsureRareData(this: *mut Self) -> *mut ClassScope_RareData {
        if Self::GetRareData(this).is_null() {
            PointerWithPayload_RareData_bool_1::SetPointer(
                &raw mut (*this).rare_data_and_is_parsing_heritage_,
                Zone::New_RareData(Scope::zone(this as *const Scope), Scope::zone(this as *const Scope)),
            );
        }
        Self::GetRareData(this)
    }

    #[inline(always)]
    pub unsafe fn SetIsParsingHeritage(this: *mut Self, v: bool) {
        PointerWithPayload_RareData_bool_1::SetPayload(&raw mut (*this).rare_data_and_is_parsing_heritage_, v);
    }
}

/// Iterate over the private name scope chain. The iteration proceeds from the
/// innermost private name scope outwards.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivateNameScopeIterator {
    pub skipped_any_scopes_: bool,
    pub start_scope_: *mut Scope,
    pub current_scope_: *mut Scope,
}

impl PrivateNameScopeIterator {
    #[inline]
    pub unsafe fn Done(this: *const Self) -> bool { (*this).current_scope_.is_null() }

    #[inline]
    pub unsafe fn GetScope(this: *const Self) -> *mut ClassScope { Scope::AsClassScope((*this).current_scope_) }
}
